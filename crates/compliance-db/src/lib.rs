//! Fondasi SQLite MineComply dan runner migrasi skema v1.
//!
//! Menggunakan SQLite biasa (`bundled`) selama v1; data asli perusahaan
//! tidak boleh disimpan sebelum SQLCipher aktif di M1.
#![forbid(unsafe_code)]

use std::path::Path;

use rusqlite::Connection;
use thiserror::Error;

/// Satu file migrasi SQL berurutan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Migration {
    pub version: &'static str,
    pub sql: &'static str,
}

/// Migrasi skema v1 (`0001`–`0009`).
///
/// Migrasi dianggap dirilis (tidak boleh diubah lagi) sejak *installer*
/// pertama yang dipakai dengan data asli.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: "0001_identitas",
        sql: include_str!("../migrations/0001_identitas.sql"),
    },
    Migration {
        version: "0002_rbac",
        sql: include_str!("../migrations/0002_rbac.sql"),
    },
    Migration {
        version: "0003_vault",
        sql: include_str!("../migrations/0003_vault.sql"),
    },
    Migration {
        version: "0004_izin",
        sql: include_str!("../migrations/0004_izin.sql"),
    },
    Migration {
        version: "0005_dokumen",
        sql: include_str!("../migrations/0005_dokumen.sql"),
    },
    Migration {
        version: "0006_approval",
        sql: include_str!("../migrations/0006_approval.sql"),
    },
    Migration {
        version: "0007_spasial",
        sql: include_str!("../migrations/0007_spasial.sql"),
    },
    Migration {
        version: "0008_k2a",
        sql: include_str!("../migrations/0008_k2a.sql"),
    },
    Migration {
        version: "0009_audit_sync",
        sql: include_str!("../migrations/0009_audit_sync.sql"),
    },
];

#[derive(Debug, Error)]
pub enum DbError {
    #[error("kesalahan SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("teks migrasi '{version}' berbeda dari yang sudah diterapkan")]
    MigrationMismatch { version: String },
    #[error("migrasi '{version}' tercatat di database tetapi tidak dikenal oleh aplikasi")]
    UnknownAppliedMigration { version: String },
}

/// Membuka koneksi SQLite pada path file dengan PRAGMA wajib aktif.
pub fn open_file(path: impl AsRef<Path>) -> Result<Connection, DbError> {
    let conn = Connection::open(path)?;
    configure_connection(&conn)?;
    Ok(conn)
}

/// Membuka koneksi SQLite di memori dengan PRAGMA wajib aktif.
pub fn open_in_memory() -> Result<Connection, DbError> {
    let conn = Connection::open_in_memory()?;
    configure_connection(&conn)?;
    Ok(conn)
}

/// Mengaktifkan PRAGMA wajib pada setiap koneksi.
pub fn configure_connection(conn: &Connection) -> Result<(), DbError> {
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;\n\
         PRAGMA recursive_triggers = ON;",
    )?;
    Ok(())
}

/// Menerapkan daftar migrasi bawaan (`MIGRATIONS`) secara aman dan idempoten.
pub fn migrate(conn: &mut Connection, applied_at_ms: i64) -> Result<(), DbError> {
    migrate_with(conn, MIGRATIONS, applied_at_ms)
}

/// Menerapkan daftar migrasi yang diberikan: setiap migrasi berjalan dalam satu
/// transaksi, dan migrasi yang sudah diterapkan wajib memiliki teks SQL yang sama persis.
pub fn migrate_with(
    conn: &mut Connection,
    migrations: &[Migration],
    applied_at_ms: i64,
) -> Result<(), DbError> {
    configure_connection(conn)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (\n\
             version TEXT PRIMARY KEY CHECK (length(trim(version)) > 0),\n\
             sql_text TEXT NOT NULL,\n\
             applied_at_ms INTEGER NOT NULL\n\
         );",
    )?;

    let mut applied = Vec::new();
    {
        let mut stmt =
            conn.prepare("SELECT version, sql_text FROM schema_migrations ORDER BY version ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            applied.push(row?);
        }
    }

    for (version, sql_text) in &applied {
        match migrations.iter().find(|m| m.version == version) {
            Some(expected) if expected.sql == sql_text => {}
            Some(_) => {
                return Err(DbError::MigrationMismatch {
                    version: version.clone(),
                });
            }
            None => {
                return Err(DbError::UnknownAppliedMigration {
                    version: version.clone(),
                });
            }
        }
    }

    for migration in migrations {
        if applied.iter().any(|(v, _)| v == migration.version) {
            continue;
        }
        let tx = conn.transaction()?;
        tx.execute_batch(migration.sql)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, sql_text, applied_at_ms) VALUES (?1, ?2, ?3)",
            (migration.version, migration.sql, applied_at_ms),
        )?;
        tx.commit()?;
    }

    Ok(())
}
