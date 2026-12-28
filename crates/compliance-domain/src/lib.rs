//! Aturan domain MineComply. Tidak melakukan I/O dan tidak membaca jam:
//! tanggal "hari ini" selalu diberikan oleh pemanggil.
#![forbid(unsafe_code)]

pub mod blocker;
pub mod error;
pub mod ids;
pub mod state;

pub use error::DomainError;
