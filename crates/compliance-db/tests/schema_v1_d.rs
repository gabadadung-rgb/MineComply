use compliance_db::{DbError, migrate, open_in_memory};
use rusqlite::Connection;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const T1: &str = "01940000-0000-7000-8000-000000000001";
const T2: &str = "01940000-0000-7000-8000-000000000002";
const T_BOGUS: &str = "01940000-0000-7000-8000-000000000999";
const S1: &str = "01940000-0000-7000-8000-000000000011";
const S2: &str = "01940000-0000-7000-8000-000000000012";
const U1: &str = "01940000-0000-7000-8000-000000000021";
const U2: &str = "01940000-0000-7000-8000-000000000022";
const U_T2: &str = "01940000-0000-7000-8000-000000000023";
const D1: &str = "01940000-0000-7000-8000-000000000031";
const D2: &str = "01940000-0000-7000-8000-000000000032";
const D_REVOKED: &str = "01940000-0000-7000-8000-000000000033";
const D_T2: &str = "01940000-0000-7000-8000-000000000034";
const HLC: &str = "0000000000001000-0000-019400000031";
const HLC2: &str = "0000000000002000-0000-019400000031";
const NOW_MS: i64 = 1_700_000_000_000;

fn setup() -> Result<Connection, DbError> {
    let mut conn = open_in_memory()?;
    migrate(&mut conn, NOW_MS)?;
    Ok(conn)
}

fn seed_base(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO tenants (tenant_id, name, origin_device_id, hlc_updated_at) VALUES (?1, 'Tenant A', ?2, ?3)",
        (T1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO tenants (tenant_id, name, origin_device_id, hlc_updated_at) VALUES (?1, 'Tenant B', ?2, ?3)",
        (T2, D_T2, HLC),
    )?;
    conn.execute(
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Site 1', 'Wib', ?3, ?4)",
        (T1, S1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Site 2', 'Wita', ?3, ?4)",
        (T1, S2, D1, HLC),
    )?;
    for (tid, uid, name, dev) in [
        (T1, U1, "Pengguna 1", D1),
        (T1, U2, "Pengguna 2", D2),
        (T1, U2, "Pengguna 2", D_REVOKED),
        (T2, U_T2, "Pengguna T2", D_T2),
    ] {
        conn.execute(
            "INSERT OR IGNORE INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            (tid, uid, name, dev, HLC),
        )?;
        conn.execute(
            "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'Perangkat', 'ed25519+ml-dsa-65', X'01', 'x25519+ml-kem-768', X'02', ?2, ?4)",
            (tid, dev, uid, HLC),
        )?;
    }
    conn.execute(
        "INSERT INTO revoked_device_keys (tenant_id, device_id, revoked_by_user_id, revoked_at_ms, reason, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, 'Hilang', ?5, ?6)",
        (T1, D_REVOKED, U1, NOW_MS, D1, HLC),
    )?;
    Ok(())
}

struct AuditRow<'a> {
    tenant_id: &'a str,
    site_id: Option<&'a str>,
    device_id: &'a str,
    seq_no: i64,
    entry_id: &'a str,
    actor_user_id: &'a str,
    prev_hash: Option<&'a [u8]>,
    entry_hash: &'a [u8],
}

fn insert_audit(conn: &Connection, row: &AuditRow<'_>) -> rusqlite::Result<usize> {
    conn.execute(
        "INSERT INTO audit_logs (tenant_id, site_id, device_id, seq_no, entry_id, actor_user_id, action, entity_type, entity_id, payload_cbor, prev_entry_hash, entry_hash, signature_algorithm_id, signature, recorded_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'CREATE', 'permit', 'p1', X'A0', ?7, ?8, 'ed25519+ml-dsa-65', X'FF', ?9, ?3, ?10)",
        (
            row.tenant_id,
            row.site_id,
            row.device_id,
            row.seq_no,
            row.entry_id,
            row.actor_user_id,
            row.prev_hash,
            row.entry_hash,
            NOW_MS,
            HLC,
        ),
    )
}

#[test]
fn audit_logs_rantai_site_dan_tenant_append_only() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    let r =
        |tenant_id, site_id, device_id, seq_no, entry_id, actor_user_id, prev_hash, entry_hash| {
            AuditRow {
                tenant_id,
                site_id,
                device_id,
                seq_no,
                entry_id,
                actor_user_id,
                prev_hash,
                entry_hash,
            }
        };

    // Jalur normal: rantai terpisah untuk site_id = Some(S1) dan site_id = None.
    insert_audit(&conn, &r(T1, Some(S1), D1, 1, "e-s1-1", U1, None, b"\x11"))?;
    insert_audit(
        &conn,
        &r(T1, Some(S1), D1, 2, "e-s1-2", U2, Some(b"\x11"), b"\x12"),
    )?;
    // Actor (U2) berbeda dari pemilik perangkat (D1) diterima karena FK dipisah.
    insert_audit(&conn, &r(T1, None, D1, 1, "e-t1-1", U2, None, b"\x21"))?;
    insert_audit(
        &conn,
        &r(T1, None, D1, 2, "e-t1-2", U1, Some(b"\x21"), b"\x22"),
    )?;

    // Baris pertama harus seq_no = 1 dan prev_entry_hash NULL (site dan tenant).
    assert!(
        insert_audit(
            &conn,
            &r(T1, Some(S2), D1, 2, "e-bad-s1", U1, Some(b"\x01"), b"\x02")
        )
        .is_err()
    );
    assert!(
        insert_audit(
            &conn,
            &r(T1, None, D2, 2, "e-bad-t1", U2, Some(b"\x01"), b"\x02")
        )
        .is_err()
    );
    assert!(
        insert_audit(
            &conn,
            &r(T1, Some(S2), D1, 1, "e-bad-s2", U1, Some(b"\x01"), b"\x02")
        )
        .is_err()
    );
    assert!(
        insert_audit(
            &conn,
            &r(T1, None, D2, 1, "e-bad-t2", U2, Some(b"\x01"), b"\x02")
        )
        .is_err()
    );

    // seq_no ganda dan melompat ditolak untuk site_id terisi maupun NULL.
    assert!(
        insert_audit(
            &conn,
            &r(T1, Some(S1), D1, 2, "e-dup-s", U1, Some(b"\x11"), b"\x99")
        )
        .is_err()
    );
    assert!(
        insert_audit(
            &conn,
            &r(T1, Some(S1), D1, 4, "e-gap-s", U1, Some(b"\x12"), b"\x99")
        )
        .is_err()
    );
    assert!(
        insert_audit(
            &conn,
            &r(T1, None, D1, 2, "e-dup-t", U1, Some(b"\x21"), b"\x99")
        )
        .is_err()
    );
    assert!(
        insert_audit(
            &conn,
            &r(T1, None, D1, 4, "e-gap-t", U1, Some(b"\x22"), b"\x99")
        )
        .is_err()
    );

    // prev_entry_hash salah ditolak untuk keduanya.
    assert!(
        insert_audit(
            &conn,
            &r(T1, Some(S1), D1, 3, "e-h-s", U1, Some(b"\xFF"), b"\x13")
        )
        .is_err()
    );
    assert!(
        insert_audit(
            &conn,
            &r(T1, None, D1, 3, "e-h-t", U1, Some(b"\xFF"), b"\x23")
        )
        .is_err()
    );

    // tenant_id tidak valid tetap ditolak walau site_id NULL.
    assert!(
        insert_audit(
            &conn,
            &r(T_BOGUS, None, D1, 1, "e-bogus", U1, None, b"\x31")
        )
        .is_err()
    );

    // Lintas tenant actor_user_id atau device_id ditolak.
    assert!(
        insert_audit(
            &conn,
            &r(T1, None, D1, 3, "e-xt-actor", U_T2, Some(b"\x22"), b"\x23")
        )
        .is_err()
    );
    assert!(insert_audit(&conn, &r(T1, None, D_T2, 1, "e-xt-dev", U1, None, b"\x23")).is_err());

    // Perangkat tercabut ditolak.
    assert!(
        insert_audit(
            &conn,
            &r(T1, Some(S1), D_REVOKED, 1, "e-rev-s", U2, None, b"\x41")
        )
        .is_err()
    );
    assert!(
        insert_audit(
            &conn,
            &r(T1, None, D_REVOKED, 1, "e-rev-t", U2, None, b"\x42")
        )
        .is_err()
    );

    // Append-only: UPDATE, DELETE, dan INSERT OR REPLACE ditolak.
    assert!(
        conn.execute(
            "UPDATE audit_logs SET action = 'DELETE' WHERE tenant_id = ?1 AND entry_id = 'e-s1-1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM audit_logs WHERE tenant_id = ?1 AND entry_id = 'e-s1-1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO audit_logs (tenant_id, site_id, device_id, seq_no, entry_id, actor_user_id, action, entity_type, entity_id, payload_cbor, prev_entry_hash, entry_hash, signature_algorithm_id, signature, recorded_at_ms, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, 1, 'e-s1-1', ?4, 'TAMPER', 'permit', 'p1', X'A0', NULL, X'99', 'ed25519+ml-dsa-65', X'FF', ?5, ?3, ?6)",
            (T1, S1, D1, U1, NOW_MS, HLC),
        )
        .is_err()
    );

    Ok(())
}

#[test]
fn sync_outbox_status_payload_dan_proteksi() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    // Jalur normal dengan site_id terisi dan NULL.
    conn.execute(
        "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'op-s1', ?3, 'permit', 'p1', 'UPSERT', 1, X'A1', 'Pending', 0, ?3, ?4)",
        (T1, S1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
         VALUES (?1, NULL, 'op-t1', ?2, 'tenant_setting', 'ts1', 'UPSERT', NULL, X'A2', 'Pending', 0, ?2, ?3)",
        (T1, D1, HLC),
    )?;

    // tenant_id tidak valid tetap ditolak walau site_id NULL.
    assert!(
        conn.execute(
            "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
             VALUES (?1, NULL, 'op-bogus', ?2, 'tenant_setting', 'ts1', 'UPSERT', NULL, X'A2', 'Pending', 0, ?2, ?3)",
            (T_BOGUS, D1, HLC),
        )
        .is_err()
    );

    // op_id ganda ditolak.
    assert!(
        conn.execute(
            "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'op-s1', ?3, 'permit', 'p1', 'UPSERT', 1, X'A1', 'Pending', 0, ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );

    // INSERT selain Pending / attempt_count != 0 / acked_at_ms terisi ditolak.
    assert!(
        conn.execute(
            "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'op-bad-state', ?3, 'permit', 'p1', 'UPSERT', 1, X'A1', 'InFlight', 0, ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'op-bad-cnt', ?3, 'permit', 'p1', 'UPSERT', 1, X'A1', 'Pending', 1, ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, acked_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'op-bad-ack', ?3, 'permit', 'p1', 'UPSERT', 1, X'A1', 'Pending', 0, ?4, ?3, ?5)",
            (T1, S1, D1, NOW_MS, HLC),
        )
        .is_err()
    );

    // Isi mutasi dan site_id tidak boleh diubah.
    assert!(
        conn.execute(
            "UPDATE sync_outbox SET payload_cbor = X'FF' WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE sync_outbox SET site_id = NULL WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE sync_outbox SET entity_id = 'p2' WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            [T1],
        )
        .is_err()
    );

    // Pending -> Acked langsung ditolak; acked_at_ms di luar ->Acked ditolak.
    assert!(
        conn.execute(
            "UPDATE sync_outbox SET state = 'Acked', acked_at_ms = ?2 WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            (T1, NOW_MS),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE sync_outbox SET state = 'InFlight', attempt_count = 1, acked_at_ms = ?2 WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            (T1, NOW_MS),
        )
        .is_err()
    );

    // Alur sah: Pending -> InFlight -> Acked.
    conn.execute(
        "UPDATE sync_outbox SET state = 'InFlight', attempt_count = 1, hlc_updated_at = ?2, version = 2 WHERE tenant_id = ?1 AND op_id = 'op-s1'",
        (T1, HLC2),
    )?;
    // attempt_count tidak boleh turun.
    assert!(
        conn.execute(
            "UPDATE sync_outbox SET attempt_count = 0 WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            [T1],
        )
        .is_err()
    );
    conn.execute(
        "UPDATE sync_outbox SET state = 'Acked', acked_at_ms = ?2, version = 3 WHERE tenant_id = ?1 AND op_id = 'op-s1'",
        (T1, NOW_MS),
    )?;

    // Setelah Acked, status maupun kolom kirim terkunci.
    assert!(
        conn.execute(
            "UPDATE sync_outbox SET state = 'Pending' WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE sync_outbox SET last_error = 'late' WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            [T1],
        )
        .is_err()
    );

    // DELETE dan INSERT OR REPLACE ditolak.
    assert!(
        conn.execute(
            "DELETE FROM sync_outbox WHERE tenant_id = ?1 AND op_id = 'op-s1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'op-s1', ?3, 'permit', 'p1', 'UPSERT', 1, X'AA', 'Pending', 0, ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );

    Ok(())
}

#[test]
fn sync_cursors_keunikan_null_safe_dan_monotonic() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    conn.execute(
        "INSERT INTO sync_cursors (tenant_id, cursor_id, site_id, peer_id, direction, last_hlc, last_seq_no, synced_at_ms, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'cur-s1', ?2, 'cell-1', 'Push', ?3, 1, ?4, ?5, ?3)",
        (T1, S1, HLC, NOW_MS, D1),
    )?;
    conn.execute(
        "INSERT INTO sync_cursors (tenant_id, cursor_id, site_id, peer_id, direction, last_hlc, last_seq_no, synced_at_ms, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'cur-t1', NULL, 'cell-1', 'Push', ?2, 1, ?3, ?4, ?2)",
        (T1, HLC, NOW_MS, D1),
    )?;

    // Duplikat (tenant_id, site_id, peer_id, direction) ditolak untuk site_id terisi maupun NULL.
    assert!(
        conn.execute(
            "INSERT INTO sync_cursors (tenant_id, cursor_id, site_id, peer_id, direction, last_hlc, last_seq_no, synced_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cur-s1-dup', ?2, 'cell-1', 'Push', ?3, 2, ?4, ?5, ?3)",
            (T1, S1, HLC, NOW_MS, D1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO sync_cursors (tenant_id, cursor_id, site_id, peer_id, direction, last_hlc, last_seq_no, synced_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cur-t1-dup', NULL, 'cell-1', 'Push', ?2, 2, ?3, ?4, ?2)",
            (T1, HLC, NOW_MS, D1),
        )
        .is_err()
    );

    // tenant_id tidak valid tetap ditolak walau site_id NULL.
    assert!(
        conn.execute(
            "INSERT INTO sync_cursors (tenant_id, cursor_id, site_id, peer_id, direction, last_hlc, last_seq_no, synced_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cur-bogus', NULL, 'cell-1', 'Push', ?2, 1, ?3, ?4, ?2)",
            (T_BOGUS, HLC, NOW_MS, D1),
        )
        .is_err()
    );

    // Maju normal.
    conn.execute(
        "UPDATE sync_cursors SET last_seq_no = 5, last_hlc = ?2, version = 2 WHERE tenant_id = ?1 AND cursor_id = 'cur-t1'",
        (T1, HLC2),
    )?;
    // Mundur dan ubah identitas ditolak.
    assert!(
        conn.execute(
            "UPDATE sync_cursors SET last_seq_no = 4 WHERE tenant_id = ?1 AND cursor_id = 'cur-t1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE sync_cursors SET peer_id = 'cell-2' WHERE tenant_id = ?1 AND cursor_id = 'cur-t1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE sync_cursors SET site_id = ?2 WHERE tenant_id = ?1 AND cursor_id = 'cur-t1'",
            (T1, S1),
        )
        .is_err()
    );

    // DELETE dan INSERT OR REPLACE ditolak.
    assert!(
        conn.execute(
            "DELETE FROM sync_cursors WHERE tenant_id = ?1 AND cursor_id = 'cur-t1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO sync_cursors (tenant_id, cursor_id, site_id, peer_id, direction, last_hlc, last_seq_no, synced_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cur-t1', NULL, 'cell-1', 'Push', ?2, 9, ?3, ?4, ?2)",
            (T1, HLC, NOW_MS, D1),
        )
        .is_err()
    );

    Ok(())
}

#[test]
fn sync_conflicts_konsistensi_site_dan_penyelesaian() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    conn.execute(
        "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'op-c-s1', ?3, 'permit', 'p1', 'UPSERT', 1, X'A1', 'Pending', 0, ?3, ?4)",
        (T1, S1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO sync_outbox (tenant_id, site_id, op_id, device_id, entity_type, entity_id, operation, base_version, payload_cbor, state, attempt_count, origin_device_id, hlc_updated_at) \
         VALUES (?1, NULL, 'op-c-t1', ?2, 'tenant_setting', 'ts1', 'UPSERT', NULL, X'A2', 'Pending', 0, ?2, ?3)",
        (T1, D1, HLC),
    )?;

    // Jalur normal untuk site_id = S1 dan site_id = NULL.
    conn.execute(
        "INSERT INTO sync_conflicts (tenant_id, conflict_id, site_id, op_id, entity_type, entity_id, local_version, remote_version, local_payload_cbor, remote_payload_cbor, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'cf-s1', ?2, 'op-c-s1', 'permit', 'p1', 1, 2, X'A1', X'B1', 'Open', ?3, ?4)",
        (T1, S1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO sync_conflicts (tenant_id, conflict_id, site_id, op_id, entity_type, entity_id, local_version, remote_version, local_payload_cbor, remote_payload_cbor, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, 'cf-t1', NULL, 'op-c-t1', 'tenant_setting', 'ts1', 1, 2, X'A2', X'B2', 'Open', ?2, ?3)",
        (T1, D1, HLC),
    )?;

    // site_id tidak cocok dengan sync_outbox (termasuk S1 vs NULL) ditolak.
    assert!(
        conn.execute(
            "INSERT INTO sync_conflicts (tenant_id, conflict_id, site_id, op_id, entity_type, entity_id, local_version, remote_version, local_payload_cbor, remote_payload_cbor, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cf-bad-site1', NULL, 'op-c-s1', 'permit', 'p1', 1, 2, X'A1', X'B1', 'Open', ?2, ?3)",
            (T1, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO sync_conflicts (tenant_id, conflict_id, site_id, op_id, entity_type, entity_id, local_version, remote_version, local_payload_cbor, remote_payload_cbor, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cf-bad-site2', ?2, 'op-c-t1', 'tenant_setting', 'ts1', 1, 2, X'A2', X'B2', 'Open', ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );

    // tenant_id atau op_id tidak valid ditolak walau site_id NULL.
    assert!(
        conn.execute(
            "INSERT INTO sync_conflicts (tenant_id, conflict_id, site_id, op_id, entity_type, entity_id, local_version, remote_version, local_payload_cbor, remote_payload_cbor, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cf-bogus-t', NULL, NULL, 'tenant_setting', 'ts1', 1, 2, X'A2', X'B2', 'Open', ?2, ?3)",
            (T_BOGUS, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO sync_conflicts (tenant_id, conflict_id, site_id, op_id, entity_type, entity_id, local_version, remote_version, local_payload_cbor, remote_payload_cbor, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cf-bogus-op', NULL, 'op-tidak-ada', 'tenant_setting', 'ts1', 1, 2, X'A2', X'B2', 'Open', ?2, ?3)",
            (T1, D1, HLC),
        )
        .is_err()
    );

    // INSERT selain Open atau dengan penyelesaian terisi ditolak.
    assert!(
        conn.execute(
            "INSERT INTO sync_conflicts (tenant_id, conflict_id, site_id, op_id, entity_type, entity_id, local_version, remote_version, local_payload_cbor, remote_payload_cbor, state, resolved_by_user_id, resolved_at_ms, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cf-bad-res', NULL, NULL, 'tenant_setting', 'ts1', 1, 2, X'A2', X'B2', 'Resolved', ?2, ?3, ?4, ?5)",
            (T1, U1, NOW_MS, D1, HLC),
        )
        .is_err()
    );

    // Isi konflik dan payload terkunci.
    assert!(
        conn.execute(
            "UPDATE sync_conflicts SET remote_payload_cbor = X'FF' WHERE tenant_id = ?1 AND conflict_id = 'cf-s1'",
            [T1],
        )
        .is_err()
    );
    // Mengubah kolom penyelesaian di luar Open -> Resolved ditolak.
    assert!(
        conn.execute(
            "UPDATE sync_conflicts SET resolution_note = 'catatan' WHERE tenant_id = ?1 AND conflict_id = 'cf-s1'",
            [T1],
        )
        .is_err()
    );
    // Resolved tanpa resolved_by_user_id / resolved_at_ms ditolak.
    assert!(
        conn.execute(
            "UPDATE sync_conflicts SET state = 'Resolved' WHERE tenant_id = ?1 AND conflict_id = 'cf-s1'",
            [T1],
        )
        .is_err()
    );

    // Penyelesaian sah: Open -> Resolved.
    conn.execute(
        "UPDATE sync_conflicts SET state = 'Resolved', resolved_by_user_id = ?2, resolved_at_ms = ?3, resolution_note = 'Pilih remote', version = 2 WHERE tenant_id = ?1 AND conflict_id = 'cf-s1'",
        (T1, U1, NOW_MS),
    )?;

    // Setelah Resolved terkunci.
    assert!(
        conn.execute(
            "UPDATE sync_conflicts SET state = 'Open', resolved_by_user_id = NULL, resolved_at_ms = NULL WHERE tenant_id = ?1 AND conflict_id = 'cf-s1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE sync_conflicts SET resolution_note = 'ubah' WHERE tenant_id = ?1 AND conflict_id = 'cf-s1'",
            [T1],
        )
        .is_err()
    );

    // DELETE dan INSERT OR REPLACE ditolak.
    assert!(
        conn.execute(
            "DELETE FROM sync_conflicts WHERE tenant_id = ?1 AND conflict_id = 'cf-s1'",
            [T1],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO sync_conflicts (tenant_id, conflict_id, site_id, op_id, entity_type, entity_id, local_version, remote_version, local_payload_cbor, remote_payload_cbor, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, 'cf-s1', ?2, 'op-c-s1', 'permit', 'p1', 1, 2, X'A1', X'B1', 'Open', ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );

    Ok(())
}
