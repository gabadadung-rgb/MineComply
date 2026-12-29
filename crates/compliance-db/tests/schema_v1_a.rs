use compliance_db::{DbError, MIGRATIONS, Migration, migrate, migrate_with, open_in_memory};
use rusqlite::Connection;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const T1: &str = "01940000-0000-7000-8000-000000000001";
const T2: &str = "01940000-0000-7000-8000-000000000002";
const S1: &str = "01940000-0000-7000-8000-000000000011";
const S2: &str = "01940000-0000-7000-8000-000000000012";
const U1: &str = "01940000-0000-7000-8000-000000000021";
const U2: &str = "01940000-0000-7000-8000-000000000022";
const D1: &str = "01940000-0000-7000-8000-000000000031";
const D2: &str = "01940000-0000-7000-8000-000000000032";
const RK1: &str = "01940000-0000-7000-8000-000000000041";
const R1: &str = "01940000-0000-7000-8000-000000000051";
const B1: &str = "01940000-0000-7000-8000-000000000061";
const C1: &str = "01940000-0000-7000-8000-000000000071";
const C2: &str = "01940000-0000-7000-8000-000000000072";
const W1: &str = "01940000-0000-7000-8000-000000000081";
const W2: &str = "01940000-0000-7000-8000-000000000082";
const W3: &str = "01940000-0000-7000-8000-000000000083";
const VF1: &str = "01940000-0000-7000-8000-000000000091";
const VF2: &str = "01940000-0000-7000-8000-000000000092";
const HLC: &str = "0000000000001000-0000-019400000031";

fn setup() -> Result<Connection, DbError> {
    let mut conn = open_in_memory()?;
    migrate(&mut conn, 1_700_000_000_000)?;
    Ok(conn)
}

fn seed_base(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO tenants (tenant_id, name, origin_device_id, hlc_updated_at) VALUES (?1, 'Tenant A', ?2, ?3)",
        (T1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO tenants (tenant_id, name, origin_device_id, hlc_updated_at) VALUES (?1, 'Tenant B', ?2, ?3)",
        (T2, D2, HLC),
    )?;
    conn.execute(
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Site 1', 'Wib', ?3, ?4)",
        (T1, S1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Site 2', 'Wita', ?3, ?4)",
        (T1, S2, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'User 1', ?3, ?4)",
        (T1, U1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'User 2', ?3, ?4)",
        (T2, U2, D2, HLC),
    )?;
    conn.execute(
        "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Laptop 1', 'ed25519+ml-dsa-65', X'0102', 'x25519+ml-kem-768', X'0304', ?2, ?4)",
        (T1, D1, U1, HLC),
    )?;
    conn.execute(
        "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Laptop 2', 'ed25519+ml-dsa-65', X'0506', 'x25519+ml-kem-768', X'0708', ?2, ?4)",
        (T2, D2, U2, HLC),
    )?;
    conn.execute(
        "INSERT INTO recovery_kits (tenant_id, recovery_kit_id, label, kem_algorithm_id, kem_public_key, created_by_user_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'Brankas HO', 'x25519+ml-kem-768', X'090A', ?3, ?4, ?5)",
        (T1, RK1, U1, D1, HLC),
    )?;
    Ok(())
}

fn seed_active_compartment(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO vault_compartments (tenant_id, site_id, compartment_id, code, dedup_key_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'STANDARD', 'dedup-1', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO compartment_key_holders (tenant_id, site_id, compartment_id, user_id, assigned_at_ms, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 1700000000000, ?5, ?6)",
        (T1, S1, C1, U1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 1, 'xchacha20-poly1305', 'Pending', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 1, ?4, 'Device', ?5, NULL, 'x25519+ml-kem-768', X'AABB', ?6, 'ed25519+ml-dsa-65', X'CCDD', ?5, ?7)",
        (T1, S1, C1, W1, D1, U1, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 1, ?4, 'RecoveryKit', NULL, ?5, 'x25519+ml-kem-768', X'EEFF', ?6, 'ed25519+ml-dsa-65', X'1122', ?7, ?8)",
        (T1, S1, C1, W2, RK1, U1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE vault_key_versions SET status = 'Active', activated_at_ms = 1700000000001 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
        (T1, S1, C1),
    )?;
    conn.execute(
        "UPDATE vault_compartments SET active_key_version = 1 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
        (T1, S1, C1),
    )?;
    Ok(())
}

#[test]
fn pragma_wajib_aktif_dan_migrasi_idempoten() -> TestResult {
    let mut conn = setup()?;
    let fk: i64 = conn.query_row("PRAGMA foreign_keys;", [], |r| r.get(0))?;
    let rec: i64 = conn.query_row("PRAGMA recursive_triggers;", [], |r| r.get(0))?;
    assert_eq!(fk, 1);
    assert_eq!(rec, 1);

    // Menjalankan migrasi kedua kali harus tetap berhasil tanpa perubahan.
    migrate(&mut conn, 1_700_000_000_123)?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))?;
    assert_eq!(count, MIGRATIONS.len() as i64);

    // Perubahan teks SQL pada migrasi yang sudah diterapkan wajib ditolak.
    let changed = [Migration {
        version: "0001_identitas",
        sql: "-- diubah",
    }];
    let err = migrate_with(&mut conn, &changed, 1_700_000_000_200);
    assert!(matches!(err, Err(DbError::MigrationMismatch { .. })));

    // Rollback transaksi bila migrasi gagal di tengah jalan.
    let mut fresh = open_in_memory()?;
    let broken = [
        MIGRATIONS[0],
        Migration {
            version: "0002_rusak",
            sql: "CREATE TABLE sebagian (id TEXT PRIMARY KEY); SYNTAX ERROR;",
        },
    ];
    assert!(migrate_with(&mut fresh, &broken, 1_700_000_000_000).is_err());
    let exists: i64 = fresh.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'sebagian'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(exists, 0);
    let recorded: i64 = fresh.query_row(
        "SELECT COUNT(*) FROM schema_migrations WHERE version = '0002_rusak'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(recorded, 0);
    Ok(())
}

#[test]
fn validasi_tenant_tenggat_dan_timezone() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    let bad_deadline = conn.execute(
        "INSERT INTO tenants (tenant_id, name, expedited_deadline_days, origin_device_id, hlc_updated_at) VALUES ('t-bad', 'Bad', 0, ?1, ?2)",
        (D1, HLC),
    );
    assert!(bad_deadline.is_err());

    let bad_tz = conn.execute(
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, 's-bad', 'Bad', 'UTC', ?2, ?3)",
        (T1, D1, HLC),
    );
    assert!(bad_tz.is_err());

    // Lintas tenant pada device_keys ditolak.
    let cross_tenant_device = conn.execute(
        "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'd-cross', ?2, 'Cross', 'ed25519', X'01', 'x25519', X'02', ?3, ?4)",
        (T1, U2, D1, HLC),
    );
    assert!(cross_tenant_device.is_err());

    // Panjang byte kunci tidak dikunci di DDL (K8).
    conn.execute(
        "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'd-pqc', ?2, 'PQC', 'alg-masa-depan', X'010203', 'kem-masa-depan', X'0405060708', ?3, ?4)",
        (T1, U1, D1, HLC),
    )?;
    Ok(())
}

#[test]
fn semua_tabel_append_only_menolak_update_delete_dan_replace() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;
    seed_active_compartment(&conn)?;

    conn.execute(
        "INSERT INTO role_grant_bundles (tenant_id, bundle_id, user_id, device_id, issued_at_ms, valid_until_ms, payload_cbor, issuer_key_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, 1700000000000, 1703888000000, X'A1', 'cell-k1', 'ed25519+ml-dsa-65', X'99', ?4, ?5)",
        (T1, B1, U1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO revoked_device_keys (tenant_id, device_id, revoked_by_user_id, revoked_at_ms, reason, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 1700000000010, 'Hilang', ?2, ?4)",
        (T1, D1, U1, HLC),
    )?;
    conn.execute(
        "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, 1, X'DEAD', 'xchacha20-poly1305', '/t1/s1/c1/dead.enc', 128, ?5, ?6, ?7)",
        (T1, S1, VF1, C1, U1, D1, HLC),
    )?;

    // revoked_device_keys
    assert!(
        conn.execute(
            "UPDATE revoked_device_keys SET reason = 'Ubah' WHERE tenant_id = ?1 AND device_id = ?2",
            (T1, D1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM revoked_device_keys WHERE tenant_id = ?1 AND device_id = ?2",
            (T1, D1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO revoked_device_keys (tenant_id, device_id, revoked_by_user_id, revoked_at_ms, reason, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, 1700000000020, 'Timpa', ?2, ?4)",
            (T1, D1, U1, HLC),
        )
        .is_err()
    );

    // role_grant_bundles
    assert!(
        conn.execute(
            "UPDATE role_grant_bundles SET issuer_key_id = 'lain' WHERE tenant_id = ?1 AND bundle_id = ?2",
            (T1, B1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM role_grant_bundles WHERE tenant_id = ?1 AND bundle_id = ?2",
            (T1, B1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO role_grant_bundles (tenant_id, bundle_id, user_id, device_id, issued_at_ms, valid_until_ms, payload_cbor, issuer_key_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, 1700000000000, 1703888000000, X'A2', 'cell-k2', 'ed25519+ml-dsa-65', X'88', ?4, ?5)",
            (T1, B1, U1, D1, HLC),
        )
        .is_err()
    );

    // vault_wrapped_keys
    assert!(
        conn.execute(
            "UPDATE vault_wrapped_keys SET wrapped_key = X'00' WHERE tenant_id = ?1 AND site_id = ?2 AND wrapped_key_id = ?3",
            (T1, S1, W1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM vault_wrapped_keys WHERE tenant_id = ?1 AND site_id = ?2 AND wrapped_key_id = ?3",
            (T1, S1, W1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, 1, ?4, 'Device', ?5, NULL, 'x25519+ml-kem-768', X'0000', ?6, 'ed25519+ml-dsa-65', X'1111', ?5, ?7)",
            (T1, S1, C1, W1, D1, U1, HLC),
        )
        .is_err()
    );

    // document_vault
    assert!(
        conn.execute(
            "UPDATE document_vault SET byte_size = 999 WHERE tenant_id = ?1 AND site_id = ?2 AND vault_file_id = ?3",
            (T1, S1, VF1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM document_vault WHERE tenant_id = ?1 AND site_id = ?2 AND vault_file_id = ?3",
            (T1, S1, VF1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, 1, X'DEAD', 'xchacha20-poly1305', '/t1/s1/c1/dead.enc', 999, ?5, ?6, ?7)",
            (T1, S1, VF1, C1, U1, D1, HLC),
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn rbac_validasi_peran_dan_lintas_tenant() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    conn.execute(
        "INSERT INTO roles (tenant_id, role_id, name, permissions_json, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'KTT', '[\"permit:activate\"]', ?3, ?4)",
        (T1, R1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO user_role_assignments (tenant_id, assignment_id, user_id, role_id, site_id, category_scope, valid_from_day, valid_until_day, delegated_from_user_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'a1', ?2, ?3, ?4, 'ALL', 10, 20, NULL, ?5, ?6)",
        (T1, U1, R1, S1, D1, HLC),
    )?;

    let bad_period = conn.execute(
        "INSERT INTO user_role_assignments (tenant_id, assignment_id, user_id, role_id, site_id, category_scope, valid_from_day, valid_until_day, delegated_from_user_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'a2', ?2, ?3, ?4, 'ALL', 20, 10, NULL, ?5, ?6)",
        (T1, U1, R1, S1, D1, HLC),
    );
    assert!(bad_period.is_err());

    let cross_tenant_bundle = conn.execute(
        "INSERT INTO role_grant_bundles (tenant_id, bundle_id, user_id, device_id, issued_at_ms, valid_until_ms, payload_cbor, issuer_key_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, 'b-cross', ?2, ?3, 1700000000000, 1703888000000, X'A1', 'cell-k1', 'ed25519', X'99', ?4, ?5)",
        (T1, U1, D2, D1, HLC),
    );
    assert!(cross_tenant_bundle.is_err());
    Ok(())
}

#[test]
fn vault_siklus_kunci_pemegang_dan_rotasi() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    // INSERT vault_compartments dengan active_key_version terisi harus ditolak.
    let active_on_insert = conn.execute(
        "INSERT INTO vault_compartments (tenant_id, site_id, compartment_id, code, dedup_key_id, active_key_version, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'BAD', 'dedup-bad', 1, ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    );
    assert!(active_on_insert.is_err());

    // Buat kompartemen valid (active_key_version NULL).
    conn.execute(
        "INSERT INTO vault_compartments (tenant_id, site_id, compartment_id, code, dedup_key_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'LEGAL', 'dedup-l', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;

    // Pemegang kunci lintas tenant ditolak.
    assert!(
        conn.execute(
            "INSERT INTO compartment_key_holders (tenant_id, site_id, compartment_id, user_id, assigned_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, ?4, 1700000000000, ?5, ?6)",
            (T1, S1, C1, U2, D1, HLC),
        )
        .is_err()
    );
    // Pemegang kunci lintas site ditolak.
    assert!(
        conn.execute(
            "INSERT INTO compartment_key_holders (tenant_id, site_id, compartment_id, user_id, assigned_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, ?4, 1700000000000, ?5, ?6)",
            (T1, S2, C1, U1, D1, HLC),
        )
        .is_err()
    );

    // INSERT versi kunci langsung Active ditolak.
    assert!(
        conn.execute(
            "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 1, 'xchacha20-poly1305', 'Active', ?4, ?5)",
            (T1, S1, C1, D1, HLC),
        )
        .is_err()
    );

    // Insert versi 1 sebagai Pending.
    conn.execute(
        "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 1, 'xchacha20-poly1305', 'Pending', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;

    // Aktivasi tanpa kunci terbungkus ditolak.
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE vault_compartments SET active_key_version = 1 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
            (T1, S1, C1),
        )
        .is_err()
    );

    // Penerima tidak konsisten (keduanya terisi atau keduanya kosong) ditolak.
    assert!(
        conn.execute(
            "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, 1, 'w-bad1', 'Device', ?4, ?5, 'x25519', X'01', ?6, 'ed25519', X'02', ?4, ?7)",
            (T1, S1, C1, D1, RK1, U1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, 1, 'w-bad2', 'RecoveryKit', NULL, NULL, 'x25519', X'01', ?4, 'ed25519', X'02', ?5, ?6)",
            (T1, S1, C1, U1, D1, HLC),
        )
        .is_err()
    );

    // Tambah pemegang kunci valid untuk C1.
    conn.execute(
        "INSERT INTO compartment_key_holders (tenant_id, site_id, compartment_id, user_id, assigned_at_ms, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 1700000000000, ?5, ?6)",
        (T1, S1, C1, U1, D1, HLC),
    )?;

    // Tambah kunci terbungkus valid lalu aktifkan versi 1.
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 1, ?4, 'RecoveryKit', NULL, ?5, 'x25519+ml-kem-768', X'01', ?6, 'ed25519+ml-dsa-65', X'02', ?7, ?8)",
        (T1, S1, C1, W1, RK1, U1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
        (T1, S1, C1),
    )?;
    conn.execute(
        "UPDATE vault_compartments SET active_key_version = 1 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
        (T1, S1, C1),
    )?;

    // File baru pada versi aktif diterima.
    conn.execute(
        "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, 1, X'AAAA', 'xchacha20-poly1305', '/t1/s1/c1/aaaa.enc', 10, ?5, ?6, ?7)",
        (T1, S1, VF1, C1, U1, D1, HLC),
    )?;

    // Duplikat dedup_hash di kompartemen sama ditolak (K7).
    assert!(
        conn.execute(
            "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, 1, X'AAAA', 'xchacha20-poly1305', '/t1/s1/c1/aaaa.enc', 10, ?5, ?6, ?7)",
            (T1, S1, VF2, C1, U1, D1, HLC),
        )
        .is_err()
    );

    // Tautan lintas site ditolak (document_vault di S2 menunjuk kompartemen S1).
    assert!(
        conn.execute(
            "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, 1, X'BBBB', 'xchacha20-poly1305', '/t1/s2/c1/bbbb.enc', 10, ?5, ?6, ?7)",
            (T1, S2, VF2, C1, U1, D1, HLC),
        )
        .is_err()
    );

    // Tambah versi 2 sebagai Pending: file baru ke versi 1 maupun 2 harus ditolak.
    conn.execute(
        "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 2, 'xchacha20-poly1305', 'Pending', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;
    assert!(
        conn.execute(
            "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, 1, X'CCCC', 'xchacha20-poly1305', '/t1/s1/c1/cccc.enc', 10, ?5, ?6, ?7)",
            (T1, S1, VF2, C1, U1, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 2, ?4, 'Device', ?5, NULL, 'x25519+ml-kem-768', X'03', ?6, 'ed25519+ml-dsa-65', X'04', ?5, ?7)",
        (T1, S1, C1, W3, D1, U1, HLC),
    )?;

    // Tidak boleh ada dua versi Active sekaligus.
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 2",
            (T1, S1, C1),
        )
        .is_err()
    );

    // Versi 2 belum punya RecoveryKit aktif: aktivasi harus ditolak walau versi 1 Retired.
    conn.execute(
        "UPDATE vault_key_versions SET status = 'Retired' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
        (T1, S1, C1),
    )?;
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 2",
            (T1, S1, C1),
        )
        .is_err()
    );

    // Tambah RecoveryKit aktif untuk versi 2, lalu aktifkan versi 2.
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 2, 'w-v2-rk', 'RecoveryKit', NULL, ?4, 'x25519+ml-kem-768', X'07', ?5, 'ed25519+ml-dsa-65', X'08', ?6, ?7)",
        (T1, S1, C1, RK1, U1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 2",
        (T1, S1, C1),
    )?;
    conn.execute(
        "UPDATE vault_compartments SET active_key_version = 2 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
        (T1, S1, C1),
    )?;

    // Versi Retired tidak boleh diaktifkan kembali atau kembali ke Pending.
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET status = 'Pending' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
            (T1, S1, C1),
        )
        .is_err()
    );
    // Versi Active tidak boleh mundur ke Pending.
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET status = 'Pending' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 2",
            (T1, S1, C1),
        )
        .is_err()
    );

    // File baru dengan versi 1 (Retired) ditolak, dengan versi 2 (Active) diterima.
    assert!(
        conn.execute(
            "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, 1, X'DDDD', 'xchacha20-poly1305', '/t1/s1/c1/dddd.enc', 10, ?5, ?6, ?7)",
            (T1, S1, VF2, C1, U1, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, 2, X'DDDD', 'xchacha20-poly1305', '/t1/s1/c1/dddd.enc', 10, ?5, ?6, ?7)",
        (T1, S1, VF2, C1, U1, D1, HLC),
    )?;

    // dedup_hash yang sama boleh ada di kompartemen berbeda di site yang sama.
    conn.execute(
        "INSERT INTO vault_compartments (tenant_id, site_id, compartment_id, code, dedup_key_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'FINANCE', 'dedup-f', ?4, ?5)",
        (T1, S1, C2, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO compartment_key_holders (tenant_id, site_id, compartment_id, user_id, assigned_at_ms, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 1700000000000, ?5, ?6)",
        (T1, S1, C2, U1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 1, 'xchacha20-poly1305', 'Pending', ?4, ?5)",
        (T1, S1, C2, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 1, 'w-c2', 'RecoveryKit', NULL, ?4, 'x25519+ml-kem-768', X'05', ?5, 'ed25519+ml-dsa-65', X'06', ?6, ?7)",
        (T1, S1, C2, RK1, U1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
        (T1, S1, C2),
    )?;
    conn.execute(
        "UPDATE vault_compartments SET active_key_version = 1 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
        (T1, S1, C2),
    )?;
    conn.execute(
        "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'vf-c2', ?3, 1, X'AAAA', 'xchacha20-poly1305', '/t1/s1/c2/aaaa.enc', 10, ?4, ?5, ?6)",
        (T1, S1, C2, U1, D1, HLC),
    )?;
    Ok(())
}

#[test]
fn penegakan_review_pr4_immutability_pemegang_recovery_dan_kepemilikan() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;
    seed_active_compartment(&conn)?;

    // User kedua di tenant 1 (bukan pemegang kunci C1) + perangkat milik user kedua.
    let u1_b = "01940000-0000-7000-8000-000000000023";
    let d1_b = "01940000-0000-7000-8000-000000000033";
    let d1_off = "01940000-0000-7000-8000-000000000034";
    let rk_off = "01940000-0000-7000-8000-000000000042";
    conn.execute(
        "INSERT INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'User 1B', ?3, ?4)",
        (T1, u1_b, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Laptop 1B', 'ed25519', X'11', 'x25519', X'22', ?4, ?5)",
        (T1, d1_b, u1_b, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, is_active, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Laptop Nonaktif', 'ed25519', X'33', 'x25519', X'44', 0, ?4, ?5)",
        (T1, d1_off, U1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO recovery_kits (tenant_id, recovery_kit_id, label, kem_algorithm_id, kem_public_key, created_by_user_id, is_active, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'RK Nonaktif', 'x25519', X'55', ?3, 0, ?4, ?5)",
        (T1, rk_off, U1, D1, HLC),
    )?;

    // 1. vault_compartments & vault_key_versions: tidak bisa dihapus, ditimpa REPLACE, atau diubah kolom identitas/kunci.
    assert!(
        conn.execute(
            "UPDATE vault_compartments SET dedup_key_id = 'ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE vault_compartments SET compartment_id = 'c-ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM vault_compartments WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO vault_compartments (tenant_id, site_id, compartment_id, code, dedup_key_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'TIMPA', 'dedup-timpa', ?4, ?5)",
            (T1, S1, C1, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET cipher_algorithm_id = 'ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET key_version = 99 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET activated_at_ms = 1700000099999 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET activated_at_ms = NULL WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM vault_key_versions WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
            (T1, S1, C1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 1, 'ubah', 'Pending', ?4, ?5)",
            (T1, S1, C1, D1, HLC),
        )
        .is_err()
    );

    // 2. Pending -> Retired diizinkan.
    conn.execute(
        "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 2, 'xchacha20-poly1305', 'Pending', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE vault_key_versions SET status = 'Retired' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 2",
        (T1, S1, C1),
    )?;
    let status_v2: String = conn.query_row(
        "SELECT status FROM vault_key_versions WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 2",
        (T1, S1, C1),
        |r| r.get(0),
    )?;
    assert_eq!(status_v2, "Retired");

    // 3 & 4. Siapkan versi 3 Pending untuk uji vault_wrapped_keys & RecoveryKit nonaktif.
    conn.execute(
        "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 3, 'xchacha20-poly1305', 'Pending', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;
    // Pembungkus bukan pemegang kunci ditolak.
    assert!(
        conn.execute(
            "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, 3, 'w-bukan-holder', 'Device', ?4, NULL, 'x25519', X'01', ?5, 'ed25519', X'02', ?4, ?6)",
            (T1, S1, C1, d1_b, u1_b, HLC),
        )
        .is_err()
    );
    // Perangkat penerima nonaktif ditolak.
    assert!(
        conn.execute(
            "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, 3, 'w-dev-off', 'Device', ?4, NULL, 'x25519', X'01', ?5, 'ed25519', X'02', ?6, ?7)",
            (T1, S1, C1, d1_off, U1, D1, HLC),
        )
        .is_err()
    );
    // Hanya RecoveryKit nonaktif: aktivasi versi 3 ditolak.
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 3, 'w-rk-off', 'RecoveryKit', NULL, ?4, 'x25519', X'01', ?5, 'ed25519', X'02', ?6, ?7)",
        (T1, S1, C1, rk_off, U1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE vault_key_versions SET status = 'Retired' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
        (T1, S1, C1),
    )?;
    assert!(
        conn.execute(
            "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 3",
            (T1, S1, C1),
        )
        .is_err()
    );

    // 5. role_grant_bundles: perangkat milik user lain ditolak; perangkat tercabut ditolak.
    assert!(
        conn.execute(
            "INSERT INTO role_grant_bundles (tenant_id, bundle_id, user_id, device_id, issued_at_ms, valid_until_ms, payload_cbor, issuer_key_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, 'b-salah-pemilik', ?2, ?3, 1700000000000, 1703888000000, X'A1', 'cell-k1', 'ed25519', X'99', ?4, ?5)",
            (T1, U1, d1_b, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO revoked_device_keys (tenant_id, device_id, revoked_by_user_id, revoked_at_ms, reason, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 1700000000010, 'Hilang', ?3, ?4)",
        (T1, d1_b, U1, HLC),
    )?;
    assert!(
        conn.execute(
            "INSERT INTO role_grant_bundles (tenant_id, bundle_id, user_id, device_id, issued_at_ms, valid_until_ms, payload_cbor, issuer_key_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, 'b-tercabut', ?2, ?3, 1700000000000, 1703888000000, X'A1', 'cell-k1', 'ed25519', X'99', ?4, ?5)",
            (T1, u1_b, d1_b, D1, HLC),
        )
        .is_err()
    );
    // Perangkat penerima tercabut di vault_wrapped_keys juga ditolak.
    assert!(
        conn.execute(
            "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, 3, 'w-dev-revoked', 'Device', ?4, NULL, 'x25519', X'01', ?5, 'ed25519', X'02', ?6, ?7)",
            (T1, S1, C1, d1_b, U1, D1, HLC),
        )
        .is_err()
    );

    // 6. device_keys & recovery_kits: kunci publik, algorithm_id, pemilik tidak boleh diubah; tidak boleh dihapus atau ditimpa REPLACE.
    assert!(
        conn.execute(
            "UPDATE device_keys SET signing_public_key = X'FF' WHERE tenant_id = ?1 AND device_id = ?2",
            (T1, D1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE device_keys SET kem_public_key = X'FF' WHERE tenant_id = ?1 AND device_id = ?2",
            (T1, D1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE device_keys SET signing_algorithm_id = 'lain' WHERE tenant_id = ?1 AND device_id = ?2",
            (T1, D1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE device_keys SET kem_algorithm_id = 'lain' WHERE tenant_id = ?1 AND device_id = ?2",
            (T1, D1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE device_keys SET user_id = ?3 WHERE tenant_id = ?1 AND device_id = ?2",
            (T1, D1, u1_b),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM device_keys WHERE tenant_id = ?1 AND device_id = ?2",
            (T1, D1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'Timpa', 'lain', X'FF', 'lain', X'FF', ?2, ?4)",
            (T1, D1, U1, HLC),
        )
        .is_err()
    );
    // Label dan is_active masih boleh diubah.
    conn.execute(
        "UPDATE device_keys SET label = 'Laptop Baru' WHERE tenant_id = ?1 AND device_id = ?2",
        (T1, D1),
    )?;

    assert!(
        conn.execute(
            "UPDATE recovery_kits SET kem_public_key = X'FF' WHERE tenant_id = ?1 AND recovery_kit_id = ?2",
            (T1, RK1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE recovery_kits SET kem_algorithm_id = 'lain' WHERE tenant_id = ?1 AND recovery_kit_id = ?2",
            (T1, RK1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE recovery_kits SET created_by_user_id = ?3 WHERE tenant_id = ?1 AND recovery_kit_id = ?2",
            (T1, RK1, u1_b),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM recovery_kits WHERE tenant_id = ?1 AND recovery_kit_id = ?2",
            (T1, RK1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO recovery_kits (tenant_id, recovery_kit_id, label, kem_algorithm_id, kem_public_key, created_by_user_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'Timpa', 'lain', X'FF', ?3, ?4, ?5)",
            (T1, RK1, U1, D1, HLC),
        )
        .is_err()
    );
    // Label recovery kit masih boleh diubah.
    conn.execute(
        "UPDATE recovery_kits SET label = 'Brankas Utama' WHERE tenant_id = ?1 AND recovery_kit_id = ?2",
        (T1, RK1),
    )?;
    Ok(())
}

#[test]
fn penegakan_butir_7_tabel_master_assignment_dan_key_holders() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;
    seed_active_compartment(&conn)?;

    let u1_b = "01940000-0000-7000-8000-000000000023";
    let t_kosong = "01940000-0000-7000-8000-000000000003";
    let r2 = "01940000-0000-7000-8000-000000000052";
    conn.execute(
        "INSERT INTO tenants (tenant_id, name, origin_device_id, hlc_updated_at) VALUES (?1, 'Kosong', ?2, ?3)",
        (t_kosong, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'User 1B', ?3, ?4)",
        (T1, u1_b, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO roles (tenant_id, role_id, name, permissions_json, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'KTT', '[\"permit:activate\"]', ?3, ?4)",
        (T1, R1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO roles (tenant_id, role_id, name, permissions_json, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Manager', '[]', ?3, ?4)",
        (T1, r2, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO user_role_assignments (tenant_id, assignment_id, user_id, role_id, site_id, category_scope, valid_from_day, valid_until_day, delegated_from_user_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'a-lock', ?2, ?3, ?4, 'ALL', 10, NULL, NULL, ?5, ?6)",
        (T1, U1, R1, S1, D1, HLC),
    )?;

    // tenants
    assert!(
        conn.execute(
            "UPDATE tenants SET tenant_id = 't-ubah' WHERE tenant_id = ?1",
            [t_kosong],
        )
        .is_err()
    );
    assert!(
        conn.execute("DELETE FROM tenants WHERE tenant_id = ?1", [t_kosong])
            .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO tenants (tenant_id, name, origin_device_id, hlc_updated_at) VALUES (?1, 'Timpa', ?2, ?3)",
            (t_kosong, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE tenants SET name = 'Tenant Baru', expedited_deadline_days = 10 WHERE tenant_id = ?1",
        [t_kosong],
    )?;

    // sites (termasuk larangan ubah timezone)
    assert!(
        conn.execute(
            "UPDATE sites SET site_id = 's-ubah' WHERE tenant_id = ?1 AND site_id = ?2",
            (T1, S2),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE sites SET timezone = 'Wit' WHERE tenant_id = ?1 AND site_id = ?2",
            (T1, S2),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM sites WHERE tenant_id = ?1 AND site_id = ?2",
            (T1, S2),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Timpa', 'Wit', ?3, ?4)",
            (T1, S2, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE sites SET name = 'Site Dua Baru' WHERE tenant_id = ?1 AND site_id = ?2",
        (T1, S2),
    )?;

    // users
    assert!(
        conn.execute(
            "UPDATE users SET user_id = 'u-ubah' WHERE tenant_id = ?1 AND user_id = ?2",
            (T1, u1_b),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM users WHERE tenant_id = ?1 AND user_id = ?2",
            (T1, u1_b),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Timpa', ?3, ?4)",
            (T1, u1_b, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE users SET is_active = 0 WHERE tenant_id = ?1 AND user_id = ?2",
        (T1, u1_b),
    )?;

    // roles
    assert!(
        conn.execute(
            "UPDATE roles SET role_id = 'r-ubah' WHERE tenant_id = ?1 AND role_id = ?2",
            (T1, r2),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM roles WHERE tenant_id = ?1 AND role_id = ?2",
            (T1, r2),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO roles (tenant_id, role_id, name, permissions_json, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Timpa', '[]', ?3, ?4)",
            (T1, r2, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE roles SET name = 'Manager Baru' WHERE tenant_id = ?1 AND role_id = ?2",
        (T1, r2),
    )?;

    // user_role_assignments
    for sql in [
        "UPDATE user_role_assignments SET user_id = ?2 WHERE tenant_id = ?1 AND assignment_id = 'a-lock'",
        "UPDATE user_role_assignments SET role_id = ?2 WHERE tenant_id = ?1 AND assignment_id = 'a-lock'",
        "UPDATE user_role_assignments SET site_id = ?2 WHERE tenant_id = ?1 AND assignment_id = 'a-lock'",
        "UPDATE user_role_assignments SET category_scope = ?2 WHERE tenant_id = ?1 AND assignment_id = 'a-lock'",
        "UPDATE user_role_assignments SET valid_from_day = ?2 WHERE tenant_id = ?1 AND assignment_id = 'a-lock'",
        "UPDATE user_role_assignments SET delegated_from_user_id = ?2 WHERE tenant_id = ?1 AND assignment_id = 'a-lock'",
    ] {
        let param: &str = if sql.contains("role_id") {
            r2
        } else if sql.contains("site_id") {
            S2
        } else if sql.contains("category_scope") {
            "LEGAL"
        } else if sql.contains("valid_from_day") {
            "11"
        } else {
            u1_b
        };
        assert!(
            conn.execute(sql, (T1, param)).is_err(),
            "gagal menolak: {sql}"
        );
    }
    assert!(
        conn.execute(
            "DELETE FROM user_role_assignments WHERE tenant_id = ?1 AND assignment_id = 'a-lock'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO user_role_assignments (tenant_id, assignment_id, user_id, role_id, site_id, category_scope, valid_from_day, valid_until_day, delegated_from_user_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'a-lock', ?2, ?3, ?4, 'ALL', 10, 15, NULL, ?5, ?6)",
            (T1, U1, R1, S1, D1, HLC),
        )
        .is_err()
    );
    // Pencabutan lewat valid_until_day tetap diizinkan.
    conn.execute(
        "UPDATE user_role_assignments SET valid_until_day = 15 WHERE tenant_id = ?1 AND assignment_id = 'a-lock'",
        [T1],
    )?;

    // compartment_key_holders: UPDATE identitas & REPLACE ditolak, DELETE tetap boleh.
    assert!(
        conn.execute(
            "UPDATE compartment_key_holders SET user_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND user_id = ?5",
            (T1, S1, C1, u1_b, U1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO compartment_key_holders (tenant_id, site_id, compartment_id, user_id, assigned_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, ?4, 1700000099999, ?5, ?6)",
            (T1, S1, C1, U1, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "DELETE FROM compartment_key_holders WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND user_id = ?4",
        (T1, S1, C1, U1),
    )?;
    Ok(())
}
