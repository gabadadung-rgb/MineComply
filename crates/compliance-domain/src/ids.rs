//! ID bertipe berbasis UUIDv7.

use std::fmt;
use std::str::FromStr;

use uuid::{Uuid, Variant};

use crate::DomainError;

macro_rules! id_type {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(Uuid);

        impl $name {
            /// Membuat ID baru.
            #[must_use]
            pub fn generate() -> Self {
                Self(Uuid::now_v7())
            }

            #[must_use]
            pub fn as_uuid(self) -> Uuid {
                self.0
            }
        }

        impl TryFrom<Uuid> for $name {
            type Error = DomainError;

            fn try_from(value: Uuid) -> Result<Self, Self::Error> {
                if value.get_version_num() == 7 && value.get_variant() == Variant::RFC4122 {
                    Ok(Self(value))
                } else {
                    Err(DomainError::InvalidId)
                }
            }
        }

        impl FromStr for $name {
            type Err = DomainError;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                let value = Uuid::parse_str(text).map_err(|_| DomainError::InvalidId)?;
                Self::try_from(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    )+};
}

id_type!(
    TenantId,
    SiteId,
    UserId,
    DeviceId,
    PermitId,
    ObligationId,
    ApplicationId,
    DocumentId,
    VaultFileId,
);
