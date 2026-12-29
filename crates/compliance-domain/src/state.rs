//! State machine. Setiap transisi yang gagal tidak mengubah objek.

use std::collections::BTreeSet;

use crate::DomainError;
use crate::ids::{UserId, VaultFileId};

/// Tanggal kalender sebagai jumlah hari sejak 1970-01-01, menurut zona waktu site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(pub i32);

/// Waktu UTC dalam milidetik sejak 1970-01-01.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp(pub i64);

/// Zona waktu site. Indonesia tidak memakai *daylight saving*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteTimezone {
    Wib,
    Wita,
    Wit,
}

impl SiteTimezone {
    /// Tanggal kalender di site pada saat `at`.
    pub fn day_of(self, at: Timestamp) -> Result<Day, DomainError> {
        const HOUR_MS: i64 = 3_600_000;
        let offset_hours = match self {
            Self::Wib => 7,
            Self::Wita => 8,
            Self::Wit => 9,
        };
        let local =
            at.0.checked_add(offset_hours * HOUR_MS)
                .ok_or(DomainError::InvalidPeriod)?;
        i32::try_from(local.div_euclid(24 * HOUR_MS))
            .map(Day)
            .map_err(|_| DomainError::InvalidPeriod)
    }
}

// ---------- Dokumen ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentState {
    Draft,
    InReview,
    Approved,
    Dispatched,
    Acknowledged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentAction {
    Submit,
    Approve,
    Reject,
    Dispatch,
    Acknowledge,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    state: DocumentState,
    revision_no: u32,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: DocumentState::Draft,
            revision_no: 1,
        }
    }

    #[must_use]
    pub fn state(&self) -> DocumentState {
        self.state
    }

    #[must_use]
    pub fn revision_no(&self) -> u32 {
        self.revision_no
    }

    /// Penolakan mengembalikan dokumen ke `Draft` dan menaikkan `revision_no`.
    pub fn apply(&mut self, action: DocumentAction) -> Result<(), DomainError> {
        use DocumentAction as A;
        use DocumentState as S;

        let next = match (self.state, action) {
            (S::Draft, A::Submit) => S::InReview,
            (S::InReview, A::Approve) => S::Approved,
            (S::InReview, A::Reject) => {
                self.revision_no = self
                    .revision_no
                    .checked_add(1)
                    .ok_or(DomainError::RevisionOverflow)?;
                S::Draft
            }
            (S::Approved, A::Dispatch) => S::Dispatched,
            (S::Dispatched, A::Acknowledge) => S::Acknowledged,
            _ => return Err(DomainError::InvalidTransition),
        };
        self.state = next;
        Ok(())
    }
}

// ---------- Approval (K2, K3) ----------

/// Isi yang diikat oleh sebuah keputusan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub revision_no: u32,
    pub content_hash: [u8; 32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Authority {
    /// Cell, atau perangkat lokal pada fase satu perangkat.
    Final,
    /// Perangkat offline atau Site Relay.
    NonFinal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalState {
    Pending,
    Sementara,
    Disetujui,
    Ditolak,
    ConflictReview,
    Usang,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Approve,
    Reject,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    state: ApprovalState,
    binding: Binding,
}

impl Approval {
    #[must_use]
    pub fn new(binding: Binding) -> Self {
        Self {
            state: ApprovalState::Pending,
            binding,
        }
    }

    #[must_use]
    pub fn state(&self) -> ApprovalState {
        self.state
    }

    /// Mencatat keputusan yang belum diverifikasi otoritas.
    pub fn mark_provisional(&mut self, decided_on: Binding) -> Result<(), DomainError> {
        self.check_binding(decided_on)?;
        if self.state != ApprovalState::Pending {
            return Err(DomainError::InvalidTransition);
        }
        self.state = ApprovalState::Sementara;
        Ok(())
    }

    /// Menetapkan hasil. `Sementara` tidak wajib dilalui.
    pub fn decide(
        &mut self,
        authority: Authority,
        decided_on: Binding,
        verdict: Verdict,
    ) -> Result<(), DomainError> {
        use ApprovalState as S;

        if authority != Authority::Final {
            return Err(DomainError::NotAuthority);
        }
        self.check_binding(decided_on)?;
        self.state = match (self.state, verdict) {
            (S::Pending | S::Sementara | S::ConflictReview, Verdict::Approve) => S::Disetujui,
            (S::Pending | S::Sementara | S::ConflictReview, Verdict::Reject) => S::Ditolak,
            (S::Pending | S::Sementara, Verdict::Conflict) => S::ConflictReview,
            _ => return Err(DomainError::InvalidTransition),
        };
        Ok(())
    }

    /// Dipanggil dengan isi terkini. Perubahan apa pun membuat approval `Usang`
    /// secara permanen, termasuk yang sudah disetujui atau ditolak.
    pub fn observe_content(&mut self, current: Binding) {
        if current != self.binding {
            self.state = ApprovalState::Usang;
        }
    }

    fn check_binding(&self, decided_on: Binding) -> Result<(), DomainError> {
        if self.state == ApprovalState::Usang || decided_on != self.binding {
            return Err(DomainError::StaleDecision);
        }
        Ok(())
    }
}

// ---------- Jalan mendahului persetujuan (K2A) ----------

/// Sengaja tidak memiliki status "Approved".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpeditedState {
    Berjalan,
    Diajukan,
    Diformalkan,
    Dihentikan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckResult {
    Terpenuhi,
    TidakTerpenuhi,
    BelumBisaDiverifikasi,
}

/// Bukti satu pemeriksaan: siapa, kapan, dokumen buktinya, dan hasilnya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckProof {
    pub checked_by: UserId,
    pub checked_at: Timestamp,
    pub evidence: VaultFileId,
    pub result: CheckResult,
}

/// Dampak pekerjaan terhadap lahan. Membuka atau mengganggu lahan tidak bisa
/// dinyatakan tanpa bukti gerbang spasial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandImpact {
    None,
    Disturbs { spatial_gate: CheckProof },
}

/// Teks wajib: tidak boleh kosong atau hanya spasi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequiredText(String);

impl RequiredText {
    pub fn new(text: &str) -> Result<Self, DomainError> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err(DomainError::EmptyField);
        }
        Ok(Self(trimmed.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Bentuk izin dari pemberi izin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorizationForm {
    Lisan,
    Tertulis,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpeditedStart {
    pub requester: UserId,
    pub reason: RequiredText,
    pub authorized_by: UserId,
    pub authorization_form: AuthorizationForm,
    pub authorization_evidence: Option<VaultFileId>,
    pub area: RequiredText,
    pub actual_start_at: Timestamp,
    pub recorded_at: Timestamp,
    pub timezone: SiteTimezone,
    pub deadline_days: u16,
    pub permit_check: CheckProof,
    pub land_impact: LandImpact,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpeditedWork {
    state: ExpeditedState,
    start: ExpeditedStart,
    due: Day,
    submitted_on: Option<Day>,
    stopped_on: Option<Day>,
}

impl ExpeditedWork {
    /// Tenggat bawaan pengajuan formal, dalam hari.
    pub const DEFAULT_DEADLINE_DAYS: u16 = 7;

    /// Setiap pemeriksaan harus `Terpenuhi` dan dilakukan paling lambat saat
    /// pekerjaan mulai. Izin `Tertulis` wajib membawa bukti saat mulai.
    pub fn start(start: ExpeditedStart) -> Result<Self, DomainError> {
        if start.actual_start_at > start.recorded_at || start.deadline_days == 0 {
            return Err(DomainError::InvalidPeriod);
        }
        if start.authorization_form == AuthorizationForm::Tertulis
            && start.authorization_evidence.is_none()
        {
            return Err(DomainError::MissingAuthorizationEvidence);
        }
        let spatial = match start.land_impact {
            LandImpact::None => None,
            LandImpact::Disturbs { spatial_gate } => Some(spatial_gate),
        };
        for proof in std::iter::once(start.permit_check).chain(spatial) {
            if proof.result != CheckResult::Terpenuhi || proof.checked_at > start.actual_start_at {
                return Err(DomainError::ClearanceNotMet);
            }
        }
        let due = start
            .timezone
            .day_of(start.actual_start_at)?
            .0
            .checked_add(i32::from(start.deadline_days))
            .ok_or(DomainError::InvalidPeriod)?;
        Ok(Self {
            state: ExpeditedState::Berjalan,
            start,
            due: Day(due),
            submitted_on: None,
            stopped_on: None,
        })
    }

    #[must_use]
    pub fn state(&self) -> ExpeditedState {
        self.state
    }

    /// Fakta saat mulai, termasuk bukti. Bukti lisan yang awalnya kosong boleh
    /// dilengkapi satu kali lewat [`Self::attach_authorization_evidence`].
    #[must_use]
    pub fn facts(&self) -> &ExpeditedStart {
        &self.start
    }

    #[must_use]
    pub fn authorization_evidence(&self) -> Option<VaultFileId> {
        self.start.authorization_evidence
    }

    /// Melampirkan bukti pemberi izin susulan (misalnya izin lisan).
    /// Boleh saat `Berjalan` atau `Dihentikan`, selama bukti masih kosong.
    pub fn attach_authorization_evidence(
        &mut self,
        evidence: VaultFileId,
    ) -> Result<(), DomainError> {
        if !matches!(
            self.state,
            ExpeditedState::Berjalan | ExpeditedState::Dihentikan
        ) || self.start.authorization_evidence.is_some()
        {
            return Err(DomainError::InvalidTransition);
        }
        self.start.authorization_evidence = Some(evidence);
        Ok(())
    }

    pub fn submit(&mut self, on: Day) -> Result<(), DomainError> {
        if self.state != ExpeditedState::Berjalan {
            return Err(DomainError::InvalidTransition);
        }
        if self.start.authorization_evidence.is_none() {
            return Err(DomainError::MissingAuthorizationEvidence);
        }
        if on < self.start_day()? {
            return Err(DomainError::InvalidPeriod);
        }
        self.state = ExpeditedState::Diajukan;
        self.submitted_on = Some(on);
        Ok(())
    }

    /// Hanya otoritas final (K2) yang boleh meresmikan.
    pub fn formalize(&mut self, authority: Authority) -> Result<(), DomainError> {
        if authority != Authority::Final {
            return Err(DomainError::NotAuthority);
        }
        if self.state != ExpeditedState::Diajukan {
            return Err(DomainError::InvalidTransition);
        }
        self.state = ExpeditedState::Diformalkan;
        Ok(())
    }

    pub fn stop(&mut self, on: Day) -> Result<(), DomainError> {
        if !matches!(
            self.state,
            ExpeditedState::Berjalan | ExpeditedState::Diajukan
        ) {
            return Err(DomainError::InvalidTransition);
        }
        if on < self.start_day()? {
            return Err(DomainError::InvalidPeriod);
        }
        self.state = ExpeditedState::Dihentikan;
        self.stopped_on = Some(on);
        Ok(())
    }

    /// Terlambat bila pengajuan (atau penghentian tanpa pengajuan, atau hari ini)
    /// melewati tenggat.
    #[must_use]
    pub fn is_late(&self, today: Day) -> bool {
        self.submitted_on.or(self.stopped_on).unwrap_or(today) > self.due
    }

    fn start_day(&self) -> Result<Day, DomainError> {
        self.start.timezone.day_of(self.start.actual_start_at)
    }
}

// ---------- Izin ----------

/// Status yang disimpan. `Expired` dan `BelumBerlaku` dihitung, tidak disimpan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermitState {
    Draft,
    Active,
    Revoked,
    Replaced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermitStatus {
    Draft,
    /// Sudah diaktifkan, tetapi `valid_from` belum tiba.
    BelumBerlaku,
    Active,
    Expired,
    Revoked,
    Replaced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermitAction {
    Activate,
    Revoke,
    Replace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permit {
    state: PermitState,
    valid_from: Day,
    valid_until: Option<Day>,
}

impl Permit {
    /// `valid_until` bersifat inklusif; `None` berarti tanpa tanggal akhir.
    pub fn new(valid_from: Day, valid_until: Option<Day>) -> Result<Self, DomainError> {
        if valid_until.is_some_and(|until| until < valid_from) {
            return Err(DomainError::InvalidPeriod);
        }
        Ok(Self {
            state: PermitState::Draft,
            valid_from,
            valid_until,
        })
    }

    #[must_use]
    pub fn valid_from(&self) -> Day {
        self.valid_from
    }

    #[must_use]
    pub fn status(&self, today: Day) -> PermitStatus {
        match self.state {
            PermitState::Draft => PermitStatus::Draft,
            PermitState::Active if today < self.valid_from => PermitStatus::BelumBerlaku,
            PermitState::Active if self.valid_until.is_some_and(|until| today > until) => {
                PermitStatus::Expired
            }
            PermitState::Active => PermitStatus::Active,
            PermitState::Revoked => PermitStatus::Revoked,
            PermitState::Replaced => PermitStatus::Replaced,
        }
    }

    /// Status pada saat `now`; tanggal akhir berlaku sampai habis hari di site.
    pub fn status_at(
        &self,
        now: Timestamp,
        timezone: SiteTimezone,
    ) -> Result<PermitStatus, DomainError> {
        Ok(self.status(timezone.day_of(now)?))
    }

    pub fn apply(&mut self, action: PermitAction) -> Result<(), DomainError> {
        use PermitAction as A;
        use PermitState as S;

        self.state = match (self.state, action) {
            (S::Draft, A::Activate) => S::Active,
            (S::Active, A::Revoke) => S::Revoked,
            (S::Active, A::Replace) => S::Replaced,
            _ => return Err(DomainError::InvalidTransition),
        };
        Ok(())
    }
}

// ---------- Siklus kewajiban ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleState {
    Open,
    Submitted,
    Verified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObligationCycle {
    state: CycleState,
    pic: UserId,
    due: Day,
    submitted_on: Option<Day>,
    /// Semua yang pernah mengajukan siklus ini.
    submitters: BTreeSet<UserId>,
}

impl ObligationCycle {
    #[must_use]
    pub fn new(pic: UserId, due: Day) -> Self {
        Self {
            state: CycleState::Open,
            pic,
            due,
            submitted_on: None,
            submitters: BTreeSet::new(),
        }
    }

    #[must_use]
    pub fn state(&self) -> CycleState {
        self.state
    }

    pub fn submit(&mut self, submitter: UserId, on: Day) -> Result<(), DomainError> {
        if self.state != CycleState::Open {
            return Err(DomainError::InvalidTransition);
        }
        self.state = CycleState::Submitted;
        self.submitters.insert(submitter);
        self.submitted_on = Some(on);
        Ok(())
    }

    pub fn verify(&mut self, verifier: UserId) -> Result<(), DomainError> {
        self.check_review(verifier)?;
        self.state = CycleState::Verified;
        Ok(())
    }

    /// Mengembalikan siklus ke `Open` untuk diperbaiki.
    pub fn send_back(&mut self, verifier: UserId) -> Result<(), DomainError> {
        self.check_review(verifier)?;
        self.state = CycleState::Open;
        self.submitted_on = None;
        Ok(())
    }

    #[must_use]
    pub fn is_late(&self, today: Day) -> bool {
        self.submitted_on.unwrap_or(today) > self.due
    }

    fn check_review(&self, verifier: UserId) -> Result<(), DomainError> {
        if self.state != CycleState::Submitted {
            return Err(DomainError::InvalidTransition);
        }
        if verifier == self.pic {
            return Err(DomainError::VerifierIsPic);
        }
        if self.submitters.contains(&verifier) {
            return Err(DomainError::VerifierIsSubmitter);
        }
        Ok(())
    }
}

// ---------- Pengurusan izin ----------

/// Tahapan per jenis izin dan `ball_in_court` dicatat terpisah dari status ini.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationState {
    Draft,
    Berjalan,
    Terbit,
    Ditolak,
    Dibatalkan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationAction {
    Start,
    Issue,
    Reject,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Application {
    state: ApplicationState,
}

impl Default for Application {
    fn default() -> Self {
        Self::new()
    }
}

impl Application {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: ApplicationState::Draft,
        }
    }

    #[must_use]
    pub fn state(&self) -> ApplicationState {
        self.state
    }

    /// Hanya `Terbit` yang menyelesaikan *blocker*.
    #[must_use]
    pub fn resolves_blocker(&self) -> bool {
        self.state == ApplicationState::Terbit
    }

    pub fn apply(&mut self, action: ApplicationAction) -> Result<(), DomainError> {
        use ApplicationAction as A;
        use ApplicationState as S;

        self.state = match (self.state, action) {
            (S::Draft, A::Start) => S::Berjalan,
            (S::Berjalan, A::Issue) => S::Terbit,
            (S::Berjalan, A::Reject) => S::Ditolak,
            (S::Draft | S::Berjalan, A::Cancel) => S::Dibatalkan,
            _ => return Err(DomainError::InvalidTransition),
        };
        Ok(())
    }
}
