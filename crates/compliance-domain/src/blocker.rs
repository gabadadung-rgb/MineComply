//! Graf dependensi satu tenant. Sisi mengarah dari yang terhambat ke penghambat.

use std::collections::{BTreeSet, HashSet};

use petgraph::Direction;
use petgraph::algo::has_path_connecting;
use petgraph::graphmap::DiGraphMap;
use petgraph::visit::{Dfs, Walker};

use crate::DomainError;
use crate::ids::{ApplicationId, ObligationId, PermitId, TenantId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Node {
    Permit(PermitId),
    Obligation(ObligationId),
    Application(ApplicationId),
}

#[derive(Debug, Clone)]
pub struct BlockerGraph {
    tenant: TenantId,
    graph: DiGraphMap<Node, ()>,
}

impl BlockerGraph {
    #[must_use]
    pub fn new(tenant: TenantId) -> Self {
        Self {
            tenant,
            graph: DiGraphMap::new(),
        }
    }

    pub fn add_node(&mut self, tenant: TenantId, node: Node) -> Result<(), DomainError> {
        if tenant != self.tenant {
            return Err(DomainError::CrossTenant);
        }
        self.graph.add_node(node);
        Ok(())
    }

    /// Menyatakan bahwa `blocked` menunggu `blocker`.
    pub fn add_dependency(&mut self, blocked: Node, blocker: Node) -> Result<(), DomainError> {
        self.require(blocked)?;
        self.require(blocker)?;
        if has_path_connecting(&self.graph, blocker, blocked, None) {
            return Err(DomainError::DependencyCycle);
        }
        self.graph.add_edge(blocked, blocker, ());
        Ok(())
    }

    /// Penghambat langsung yang belum selesai.
    pub fn direct_blockers(
        &self,
        node: Node,
        resolved: &HashSet<Node>,
    ) -> Result<BTreeSet<Node>, DomainError> {
        self.require(node)?;
        Ok(self
            .graph
            .neighbors_directed(node, Direction::Outgoing)
            .filter(|n| !resolved.contains(n))
            .collect())
    }

    /// Semua penghambat belum selesai yang terjangkau, termasuk yang berada
    /// di balik simpul yang sudah selesai.
    pub fn transitive_blockers(
        &self,
        node: Node,
        resolved: &HashSet<Node>,
    ) -> Result<BTreeSet<Node>, DomainError> {
        self.require(node)?;
        Ok(Dfs::new(&self.graph, node)
            .iter(&self.graph)
            .filter(|n| *n != node && !resolved.contains(n))
            .collect())
    }

    fn require(&self, node: Node) -> Result<(), DomainError> {
        if self.graph.contains_node(node) {
            Ok(())
        } else {
            Err(DomainError::UnknownNode)
        }
    }
}
