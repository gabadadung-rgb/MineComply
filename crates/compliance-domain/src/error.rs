use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("ID harus berupa UUIDv7")]
    InvalidId,
    #[error("transisi status tidak diizinkan")]
    InvalidTransition,
    #[error("verifikator tidak boleh sama dengan PIC")]
    VerifierIsPic,
    #[error("verifikator tidak boleh sama dengan pengaju")]
    VerifierIsSubmitter,
    #[error("pemeriksaan wajib belum terpenuhi sebelum pekerjaan dimulai")]
    ClearanceNotMet,
    #[error("bukti pemberi izin wajib dilampirkan")]
    MissingAuthorizationEvidence,
    #[error("keputusan merujuk revisi atau isi yang sudah usang")]
    StaleDecision,
    #[error("hanya otoritas yang boleh menetapkan status final")]
    NotAuthority,
    #[error("rentang tanggal atau waktu tidak sah")]
    InvalidPeriod,
    #[error("nomor revisi melampaui batas")]
    RevisionOverflow,
    #[error("isian wajib tidak boleh kosong")]
    EmptyField,
    #[error("relasi lintas tenant ditolak")]
    CrossTenant,
    #[error("simpul tidak ditemukan")]
    UnknownNode,
    #[error("dependensi membentuk siklus")]
    DependencyCycle,
}
