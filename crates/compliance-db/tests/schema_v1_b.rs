use compliance_db::{DbError, migrate, open_in_memory};
use rusqlite::Connection;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const T1: &str = "01940000-0000-7000-8000-000000000001";
const S1: &str = "01940000-0000-7000-8000-000000000011";
const S2: &str = "01940000-0000-7000-8000-000000000012";
const U_PIC: &str = "01940000-0000-7000-8000-000000000021";
const U_SUB: &str = "01940000-0000-7000-8000-000000000022";
const U_VER: &str = "01940000-0000-7000-8000-000000000023";
const D1: &str = "01940000-0000-7000-8000-000000000031";
const RK1: &str = "01940000-0000-7000-8000-000000000041";
const C1: &str = "01940000-0000-7000-8000-000000000071";
const W1: &str = "01940000-0000-7000-8000-000000000081";
const VF1: &str = "01940000-0000-7000-8000-000000000091";
const VF2: &str = "01940000-0000-7000-8000-000000000092";
const P1: &str = "01940000-0000-7000-8000-000000000101";
const P2: &str = "01940000-0000-7000-8000-000000000102";
const OB1: &str = "01940000-0000-7000-8000-000000000111";
const OB2: &str = "01940000-0000-7000-8000-000000000112";
const CY1: &str = "01940000-0000-7000-8000-000000000121";
const APP1: &str = "01940000-0000-7000-8000-000000000131";
const ST1: &str = "01940000-0000-7000-8000-000000000141";
const DOC1: &str = "01940000-0000-7000-8000-000000000151";
const DOC2: &str = "01940000-0000-7000-8000-000000000152";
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
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Site 1', 'Wib', ?3, ?4)",
        (T1, S1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Site 2', 'Wita', ?3, ?4)",
        (T1, S2, D1, HLC),
    )?;
    for (uid, name) in [(U_PIC, "PIC"), (U_SUB, "Pengaju"), (U_VER, "Verifikator")] {
        conn.execute(
            "INSERT INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            (T1, uid, name, D1, HLC),
        )?;
    }
    conn.execute(
        "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Laptop', 'ed25519+ml-dsa-65', X'01', 'x25519+ml-kem-768', X'02', ?2, ?4)",
        (T1, D1, U_PIC, HLC),
    )?;
    conn.execute(
        "INSERT INTO recovery_kits (tenant_id, recovery_kit_id, label, kem_algorithm_id, kem_public_key, created_by_user_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'Brankas', 'x25519+ml-kem-768', X'03', ?3, ?4, ?5)",
        (T1, RK1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_compartments (tenant_id, site_id, compartment_id, code, dedup_key_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'STANDARD', 'dedup-1', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO compartment_key_holders (tenant_id, site_id, compartment_id, user_id, assigned_at_ms, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 1700000000000, ?5, ?6)",
        (T1, S1, C1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 1, 'xchacha20-poly1305', 'Pending', ?4, ?5)",
        (T1, S1, C1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 1, ?4, 'RecoveryKit', NULL, ?5, 'x25519+ml-kem-768', X'04', ?6, 'ed25519+ml-dsa-65', X'05', ?7, ?8)",
        (T1, S1, C1, W1, RK1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "UPDATE vault_key_versions SET status = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3 AND key_version = 1",
        (T1, S1, C1),
    )?;
    conn.execute(
        "UPDATE vault_compartments SET active_key_version = 1 WHERE tenant_id = ?1 AND site_id = ?2 AND compartment_id = ?3",
        (T1, S1, C1),
    )?;
    for (vf, hash) in [(VF1, b"\x01\x02".as_slice()), (VF2, b"\x03\x04".as_slice())] {
        conn.execute(
            "INSERT INTO document_vault (tenant_id, site_id, vault_file_id, compartment_id, key_version, dedup_hash, cipher_algorithm_id, object_path, byte_size, uploaded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, 1, ?5, 'xchacha20-poly1305', '/t1/s1/c1/file.enc', 64, ?6, ?7, ?8)",
            (T1, S1, vf, C1, hash, U_PIC, D1, HLC),
        )?;
    }
    Ok(())
}

fn approve_document(
    conn: &Connection,
    doc_id: &str,
    revision_no: i64,
    content_hash: &[u8],
) -> rusqlite::Result<()> {
    let tpl_id = "01940000-0000-7000-8000-000000000201";
    let dev_ver = "01940000-0000-7000-8000-000000000032";
    let req_id = format!("req-{doc_id}-{revision_no}");
    let dec_id = format!("dec-{doc_id}-{revision_no}");

    let exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM workflow_templates WHERE tenant_id = ?1 AND site_id = ?2 AND template_id = ?3",
        (T1, S1, tpl_id),
        |r| r.get(0),
    )?;
    if exists == 0 {
        conn.execute(
            "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'Laptop Ver', 'ed25519+ml-dsa-65', X'11', 'x25519+ml-kem-768', X'22', ?2, ?4)",
            (T1, dev_ver, U_VER, HLC),
        )?;
        conn.execute(
            "INSERT INTO workflow_templates (tenant_id, site_id, template_id, code, name, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'DOC-STD', 'Approval Standar', ?4, ?5)",
            (T1, S1, tpl_id, D1, HLC),
        )?;
        conn.execute(
            "INSERT INTO workflow_template_steps (tenant_id, site_id, template_id, step_order, name, required_permission, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 1, 'Manager', 'approval:sign', ?4, ?5)",
            (T1, S1, tpl_id, D1, HLC),
        )?;
    }
    conn.execute(
        "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'Pending', ?9, ?10)",
        (
            T1,
            S1,
            &req_id,
            tpl_id,
            doc_id,
            U_PIC,
            revision_no,
            content_hash,
            D1,
            HLC,
        ),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?7, 'Final', 'Approve', ?8, ?9, 'ed25519+ml-dsa-65', X'AA', 1700000000000, ?7, ?10)",
        (
            T1,
            S1,
            &dec_id,
            &req_id,
            tpl_id,
            U_VER,
            dev_ver,
            revision_no,
            content_hash,
            HLC,
        ),
    )?;
    conn.execute(
        "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, &req_id),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'Approved' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, doc_id),
    )?;
    Ok(())
}

#[test]
fn permits_fts5_state_machine_dan_kunci_setelah_draft() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    // INSERT selain Draft ditolak.
    assert!(
        conn.execute(
            "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, valid_until_day, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'p-bad', 'SK-0', 'IUP', 'Bad', 'Active', 1, 10, ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );
    // Status Expired / BelumBerlaku tidak boleh disimpan.
    for s in ["Expired", "BelumBerlaku"] {
        assert!(
            conn.execute(
                "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, valid_until_day, origin_device_id, hlc_updated_at) \
                 VALUES (?1, ?2, 'p-bad', 'SK-0', 'IUP', 'Bad', ?3, 1, 10, ?4, ?5)",
                (T1, S1, s, D1, HLC),
            )
            .is_err()
        );
    }
    // valid_until < valid_from ditolak.
    assert!(
        conn.execute(
            "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, valid_until_day, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'p-bad', 'SK-0', 'IUP', 'Bad', 'Draft', 10, 5, ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );

    // Jalur normal + FTS5.
    conn.execute(
        "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, valid_until_day, source_vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'SK-001', 'IUP', 'Izin Tambang', 'Draft', 1, 100, ?4, ?5, ?6)",
        (T1, S1, P1, VF1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO permits_fts (tenant_id, site_id, permit_id, permit_number, title, category_code) VALUES (?1, ?2, ?3, 'SK-001', 'Izin Tambang', 'IUP')",
        (T1, S1, P1),
    )?;
    let hits: i64 = conn.query_row(
        "SELECT COUNT(*) FROM permits_fts WHERE permits_fts MATCH 'Tambang'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(hits, 1);

    // Transisi loncat Draft -> Revoked ditolak.
    assert!(
        conn.execute(
            "UPDATE permits SET state = 'Revoked' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE permits SET state = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        (T1, S1, P1),
    )?;
    // Setelah keluar dari Draft, kolom masa berlaku dan nomor terkunci.
    assert!(
        conn.execute(
            "UPDATE permits SET valid_until_day = 200 WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE permits SET permit_number = 'SK-UBAH' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE permits SET state = 'Revoked' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        (T1, S1, P1),
    )?;
    // Revoked bersifat akhir, tidak bisa dihapus atau ditimpa REPLACE.
    assert!(
        conn.execute(
            "UPDATE permits SET state = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM permits WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, valid_until_day, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'SK-TIMPA', 'IUP', 'Timpa', 'Draft', 1, 10, ?4, ?5)",
            (T1, S1, P1, D1, HLC),
        )
        .is_err()
    );
    // Tautan lintas site ditolak.
    assert!(
        conn.execute(
            "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, source_vault_file_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'SK-CROSS', 'IUP', 'Cross', 'Draft', 1, ?4, ?5, ?6)",
            (T1, S2, P2, VF1, D1, HLC),
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn siklus_kewajiban_putaran_sod_dan_progress_logs() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    conn.execute(
        "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'SK-001', 'IUP', 'Izin', 'Draft', 1, ?4, ?5)",
        (T1, S1, P1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO permit_obligations (tenant_id, site_id, obligation_id, permit_id, clause_ref, title, pic_user_id, mode, target_ha_e4, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 'Diktum 1', 'Reklamasi', ?5, 'CumulativeTarget', 125000, ?6, ?7)",
        (T1, S1, OB1, P1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO permit_obligations (tenant_id, site_id, obligation_id, permit_id, clause_ref, title, pic_user_id, mode, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 'Diktum 2', 'Laporan', ?5, 'Recurring', ?6, ?7)",
        (T1, S1, OB2, P1, U_PIC, D1, HLC),
    )?;

    // INSERT siklus selain Open ditolak.
    assert!(
        conn.execute(
            "INSERT INTO obligation_cycles (tenant_id, site_id, cycle_id, obligation_id, pic_user_id, state, due_day, submitted_on_day, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'cy-bad', ?3, ?4, 'Submitted', 30, 10, ?5, ?6)",
            (T1, S1, OB1, U_PIC, D1, HLC),
        )
        .is_err()
    );

    conn.execute(
        "INSERT INTO obligation_cycles (tenant_id, site_id, cycle_id, obligation_id, pic_user_id, state, due_day, estimated_amount, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, 'Open', 30, 100000, ?6, ?7)",
        (T1, S1, CY1, OB1, U_PIC, D1, HLC),
    )?;

    // Open -> Submitted tanpa catatan pengajuan putaran 1 ditolak.
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET state = 'Submitted', submitted_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1),
        )
        .is_err()
    );

    // Tambah pengajuan putaran 1 oleh U_SUB.
    conn.execute(
        "INSERT INTO obligation_cycle_submissions (tenant_id, site_id, submission_id, cycle_id, submission_round, submitted_by_user_id, submitted_on_day, evidence_vault_file_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'sub-1', ?3, 1, ?4, 10, ?5, ?6, ?7)",
        (T1, S1, CY1, U_SUB, VF1, D1, HLC),
    )?;
    // Pengajuan saat putaran salah ditolak.
    assert!(
        conn.execute(
            "INSERT INTO obligation_cycle_submissions (tenant_id, site_id, submission_id, cycle_id, submission_round, submitted_by_user_id, submitted_on_day, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'sub-wrong', ?3, 2, ?4, 10, ?5, ?6)",
            (T1, S1, CY1, U_SUB, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE obligation_cycles SET state = 'Submitted', submitted_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1),
    )?;

    // Pengajuan baru saat siklus sudah Submitted ditolak.
    assert!(
        conn.execute(
            "INSERT INTO obligation_cycle_submissions (tenant_id, site_id, submission_id, cycle_id, submission_round, submitted_by_user_id, submitted_on_day, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'sub-late', ?3, 1, ?4, 11, ?5, ?6)",
            (T1, S1, CY1, U_SUB, D1, HLC),
        )
        .is_err()
    );

    // Verifikator = PIC atau = pengaju ditolak.
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET verifier_user_id = ?4, state = 'Verified' WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1, U_PIC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET verifier_user_id = ?4, state = 'Verified' WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1, U_SUB),
        )
        .is_err()
    );

    // Kembalikan ke Open (putaran 2): catatan putaran 1 tidak boleh dipakai lagi!
    conn.execute(
        "UPDATE obligation_cycles SET state = 'Open', submitted_on_day = NULL, submission_round = 2 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1),
    )?;
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET state = 'Submitted', submitted_on_day = 12 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1),
        )
        .is_err()
    );
    // Pengajuan putaran 2 oleh U_PIC, lalu Submitted, lalu verifikator = U_SUB (pengaju lama!) ditolak.
    conn.execute(
        "INSERT INTO obligation_cycle_submissions (tenant_id, site_id, submission_id, cycle_id, submission_round, submitted_by_user_id, submitted_on_day, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'sub-2', ?3, 2, ?4, 12, ?5, ?6)",
        (T1, S1, CY1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "UPDATE obligation_cycles SET state = 'Submitted', submitted_on_day = 12 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1),
    )?;
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET verifier_user_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1, U_SUB),
        )
        .is_err()
    );
    // Verifikasi sah oleh U_VER.
    conn.execute(
        "UPDATE obligation_cycles SET verifier_user_id = ?4, state = 'Verified' WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1, U_VER),
    )?;
    // Setelah Verified, kolom finansial (Q2) terkunci dan verifier tidak bisa diubah.
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET paid_amount = 50000 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET verifier_user_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1, U_SUB),
        )
        .is_err()
    );

    // progress_logs: cycle_id harus milik obligation_id yang sama.
    assert!(
        conn.execute(
            "INSERT INTO obligation_progress_logs (tenant_id, site_id, progress_log_id, obligation_id, cycle_id, recorded_on_day, progress_bps, recorded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'pl-cross', ?3, ?4, 15, 5000, ?5, ?6, ?7)",
            (T1, S1, OB2, CY1, U_PIC, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO obligation_progress_logs (tenant_id, site_id, progress_log_id, obligation_id, cycle_id, recorded_on_day, progress_bps, realized_ha_e4, recorded_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'pl-1', ?3, ?4, 15, 5000, 62500, ?5, ?6, ?7)",
        (T1, S1, OB1, CY1, U_PIC, D1, HLC),
    )?;

    // Append-only: UPDATE, DELETE, INSERT OR REPLACE ditolak.
    assert!(
        conn.execute(
            "UPDATE obligation_cycle_submissions SET note = 'x' WHERE tenant_id = ?1 AND site_id = ?2 AND submission_id = 'sub-1'",
            (T1, S1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM obligation_cycle_submissions WHERE tenant_id = ?1 AND site_id = ?2 AND submission_id = 'sub-1'",
            (T1, S1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO obligation_cycle_submissions (tenant_id, site_id, submission_id, cycle_id, submission_round, submitted_by_user_id, submitted_on_day, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'sub-1', ?3, 1, ?4, 10, ?5, ?6)",
            (T1, S1, CY1, U_SUB, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE obligation_progress_logs SET progress_bps = 100 WHERE tenant_id = ?1 AND site_id = ?2 AND progress_log_id = 'pl-1'",
            (T1, S1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM obligation_progress_logs WHERE tenant_id = ?1 AND site_id = ?2 AND progress_log_id = 'pl-1'",
            (T1, S1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO obligation_progress_logs (tenant_id, site_id, progress_log_id, obligation_id, cycle_id, recorded_on_day, progress_bps, recorded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'pl-1', ?3, ?4, 15, 100, ?5, ?6, ?7)",
            (T1, S1, OB1, CY1, U_PIC, D1, HLC),
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn applications_dan_permit_dependencies() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    conn.execute(
        "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'SK-001', 'IUP', 'Izin 1', 'Draft', 1, ?4, ?5)",
        (T1, S1, P1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'SK-002', 'PPKH', 'Izin 2', 'Draft', 1, ?4, ?5)",
        (T1, S1, P2, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO application_stages (tenant_id, site_id, stage_id, permit_type_code, stage_order, name, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'PPKH', 1, 'Pengajuan', ?4, ?5)",
        (T1, S1, ST1, D1, HLC),
    )?;

    // INSERT application selain Draft ditolak.
    assert!(
        conn.execute(
            "INSERT INTO permit_applications (tenant_id, site_id, application_id, kind, title, state, ball_in_court, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'app-bad', 'New', 'Bad', 'Berjalan', 'Internal', ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO permit_applications (tenant_id, site_id, application_id, kind, title, state, ball_in_court, current_stage_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'New', 'Urus PPKH', 'Draft', 'Internal', ?4, ?5, ?6)",
        (T1, S1, APP1, ST1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE permit_applications SET state = 'Berjalan' WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
        (T1, S1, APP1),
    )?;
    conn.execute(
        "UPDATE permit_applications SET state = 'Ditolak' WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
        (T1, S1, APP1),
    )?;
    // Ditolak bersifat akhir.
    assert!(
        conn.execute(
            "UPDATE permit_applications SET state = 'Berjalan' WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
            (T1, S1, APP1),
        )
        .is_err()
    );

    // permit_dependencies: 0 atau 2 kolom terisi ditolak, self-dependency ditolak.
    assert!(
        conn.execute(
            "INSERT INTO permit_dependencies (tenant_id, site_id, dependency_id, blocker_permit_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'dep-0', ?3, ?4, ?5)",
            (T1, S1, P2, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO permit_dependencies (tenant_id, site_id, dependency_id, blocked_permit_id, blocked_application_id, blocker_permit_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'dep-2', ?3, ?4, ?5, ?6, ?7)",
            (T1, S1, P1, APP1, P2, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO permit_dependencies (tenant_id, site_id, dependency_id, blocked_permit_id, blocker_permit_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'dep-self', ?3, ?3, ?4, ?5)",
            (T1, S1, P1, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO permit_dependencies (tenant_id, site_id, dependency_id, blocked_application_id, blocker_permit_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'dep-ok', ?3, ?4, ?5, ?6)",
        (T1, S1, APP1, P2, D1, HLC),
    )?;
    // UPDATE dan INSERT OR REPLACE ditolak; DELETE boleh (Q3).
    assert!(
        conn.execute(
            "UPDATE permit_dependencies SET blocker_permit_id = ?3 WHERE tenant_id = ?1 AND site_id = ?2 AND dependency_id = 'dep-ok'",
            (T1, S1, P1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO permit_dependencies (tenant_id, site_id, dependency_id, blocked_application_id, blocker_permit_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'dep-ok', ?3, ?4, ?5, ?6)",
            (T1, S1, APP1, P1, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "DELETE FROM permit_dependencies WHERE tenant_id = ?1 AND site_id = ?2 AND dependency_id = 'dep-ok'",
        (T1, S1),
    )?;
    Ok(())
}

#[test]
fn dokumen_nomor_surat_pengiriman_dan_tanda_terima() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    // INSERT selain Draft revisi 1 tanpa nomor resmi ditolak.
    assert!(
        conn.execute(
            "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'd-bad', 'Bad', 'SKL', 'Approved', 1, X'AA', ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'd-bad2', 'Bad', 'SKL', 'Draft', 2, ?3, ?4)",
            (T1, S1, D1, HLC),
        )
        .is_err()
    );

    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Surat Keluar', 'SKL', 'Draft', 1, X'AA01', ?4, ?5, ?6)",
        (T1, S1, DOC1, VF1, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Surat Kedua', 'SKL', 'Draft', 1, X'BB01', ?4, ?5, ?6)",
        (T1, S1, DOC2, VF2, D1, HLC),
    )?;

    // InReview -> Draft wajib menaikkan revision_no +1.
    conn.execute(
        "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    assert!(
        conn.execute(
            "UPDATE controlled_documents SET state = 'Draft' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, DOC1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE controlled_documents SET state = 'Draft', revision_no = 2 WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;

    // Nomor resmi ditolak sebelum Approved.
    assert!(
        conn.execute(
            "INSERT INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'i-early', ?3, 'Official', 'SKL', 2026, 1, '001/SKL/2026', 'Final', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC1, U_VER, D1, HLC),
        )
        .is_err()
    );
    // Pengiriman ditolak sebelum Approved.
    assert!(
        conn.execute(
            "INSERT INTO outbound_dispatches (tenant_id, site_id, dispatch_id, document_id, revision_no, content_hash, channel, recipient, dispatched_at_ms, dispatched_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'disp-early', ?3, 2, X'AA01', 'M365', 'esdm@example.com', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC1, U_PIC, D1, HLC),
        )
        .is_err()
    );

    // Approve DOC1 & DOC2 lewat alur approval sah (K3).
    for (doc, rev, hash) in [
        (DOC1, 2, b"\xAA\x01".as_slice()),
        (DOC2, 1, b"\xBB\x01".as_slice()),
    ] {
        conn.execute(
            "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, doc),
        )?;
        approve_document(&conn, doc, rev, hash)?;
    }

    // Setelah Approved, isi/revisi tidak boleh diubah.
    assert!(
        conn.execute(
            "UPDATE controlled_documents SET content_hash = X'FFFF' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, DOC1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE controlled_documents SET official_number = '999/SALAH/2026' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, DOC1),
        )
        .is_err()
    );

    // Urutan nomor surat: tidak boleh mundur dan tidak boleh ganda.
    conn.execute(
        "INSERT INTO document_number_sequences (tenant_id, site_id, doc_series, year, last_number, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'SKL', 2026, 2, ?3, ?4)",
        (T1, S1, D1, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE document_number_sequences SET last_number = 1 WHERE tenant_id = ?1 AND site_id = ?2 AND doc_series = 'SKL' AND year = 2026",
            (T1, S1),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'i-2', ?3, 'Official', 'SKL', 2026, 2, '002/SKL/2026', 'Final', 1700000000000, ?4, ?5, ?6)",
        (T1, S1, DOC1, U_VER, D1, HLC),
    )?;
    // Nomor resmi kedua untuk DOC1 ditolak.
    assert!(
        conn.execute(
            "INSERT INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'i-dup-doc', ?3, 'Official', 'SKL', 2026, 3, '003/SKL/2026', 'Final', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC1, U_VER, D1, HLC),
        )
        .is_err()
    );
    // Urutan mundur (seq_no 1 < 2) untuk DOC2 ditolak.
    assert!(
        conn.execute(
            "INSERT INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'i-back', ?3, 'Official', 'SKL', 2026, 1, '001/SKL/2026', 'Final', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC2, U_VER, D1, HLC),
        )
        .is_err()
    );
    // Nomor sama untuk DOC2 ditolak.
    assert!(
        conn.execute(
            "INSERT INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'i-dup-num', ?3, 'Official', 'SKL', 2026, 3, '002/SKL/2026', 'Final', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC2, U_VER, D1, HLC),
        )
        .is_err()
    );

    // Isi official_number satu kali dari NULL saat Approved (cocok dengan penerbitan).
    conn.execute(
        "UPDATE controlled_documents SET official_number = '002/SKL/2026' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    assert!(
        conn.execute(
            "UPDATE controlled_documents SET official_number = NULL WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, DOC1),
        )
        .is_err()
    );

    // Approved -> Dispatched ditolak tanpa catatan pengiriman.
    assert!(
        conn.execute(
            "UPDATE controlled_documents SET state = 'Dispatched' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, DOC1),
        )
        .is_err()
    );
    // Pengiriman dengan hash berbeda ditolak.
    assert!(
        conn.execute(
            "INSERT INTO outbound_dispatches (tenant_id, site_id, dispatch_id, document_id, revision_no, content_hash, channel, recipient, dispatched_at_ms, dispatched_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'disp-bad', ?3, 2, X'FFFF', 'M365', 'esdm@example.com', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC1, U_PIC, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO outbound_dispatches (tenant_id, site_id, dispatch_id, document_id, revision_no, content_hash, channel, recipient, dispatched_at_ms, dispatched_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'disp-1', ?3, 2, X'AA01', 'M365', 'esdm@example.com', 1700000000000, ?4, ?5, ?6)",
        (T1, S1, DOC1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'Dispatched' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    // Q1: kirim ulang saat Dispatched diperbolehkan bila revisi & hash cocok.
    conn.execute(
        "INSERT INTO outbound_dispatches (tenant_id, site_id, dispatch_id, document_id, revision_no, content_hash, channel, recipient, dispatched_at_ms, dispatched_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'disp-2', ?3, 2, X'AA01', 'Gmail', 'cc@example.com', 1700000000100, ?4, ?5, ?6)",
        (T1, S1, DOC1, U_PIC, D1, HLC),
    )?;

    // Dispatched -> Acknowledged ditolak tanpa tanda terima.
    assert!(
        conn.execute(
            "UPDATE controlled_documents SET state = 'Acknowledged' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, DOC1),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO dispatch_receipts (tenant_id, site_id, receipt_id, dispatch_id, receipt_vault_file_id, received_on_day, recorded_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'rcpt-1', 'disp-1', ?3, 20, ?4, ?5, ?6)",
        (T1, S1, VF1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'Acknowledged' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    // Q1: kirim ulang saat Acknowledged diperbolehkan bila revisi & hash cocok.
    conn.execute(
        "INSERT INTO outbound_dispatches (tenant_id, site_id, dispatch_id, document_id, revision_no, content_hash, channel, recipient, dispatched_at_ms, dispatched_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'disp-3', ?3, 2, X'AA01', 'Courier', 'arsip@example.com', 1700000000200, ?4, ?5, ?6)",
        (T1, S1, DOC1, U_PIC, D1, HLC),
    )?;

    // Append-only checks: UPDATE, DELETE, INSERT OR REPLACE ditolak.
    for (tbl, pk_col, pk_val) in [
        ("document_number_issuances", "issuance_id", "i-2"),
        ("outbound_dispatches", "dispatch_id", "disp-1"),
        ("dispatch_receipts", "receipt_id", "rcpt-1"),
    ] {
        assert!(
            conn.execute(
                &format!(
                    "DELETE FROM {tbl} WHERE tenant_id = ?1 AND site_id = ?2 AND {pk_col} = ?3"
                ),
                (T1, S1, pk_val),
            )
            .is_err(),
            "gagal tolak DELETE pada {tbl}"
        );
    }
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO outbound_dispatches (tenant_id, site_id, dispatch_id, document_id, revision_no, content_hash, channel, recipient, dispatched_at_ms, dispatched_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'disp-1', ?3, 2, X'AA01', 'Smtp', 'timpa@example.com', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC1, U_PIC, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO dispatch_receipts (tenant_id, site_id, receipt_id, dispatch_id, receipt_vault_file_id, received_on_day, recorded_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'rcpt-1', 'disp-1', ?3, 21, ?4, ?5, ?6)",
            (T1, S1, VF1, U_PIC, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'i-2', ?3, 'Official', 'SKL', 2026, 2, '002/SKL/2026', 'Final', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC1, U_VER, D1, HLC),
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn penegakan_review_pr5_kunci_transisi_dan_konsistensi() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    // 3. permits: setelah keluar Draft, title & category_code terkunci; source_vault_file_id boleh diisi sekali dari NULL.
    conn.execute(
        "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, source_vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'SK-010', 'IUP', 'Izin Awal', 'Draft', 1, NULL, ?4, ?5)",
        (T1, S1, P1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE permits SET state = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        (T1, S1, P1),
    )?;
    assert!(
        conn.execute(
            "UPDATE permits SET title = 'Izin Ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE permits SET category_code = 'PPKH' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1),
        )
        .is_err()
    );
    // Isi sekali dari NULL diperbolehkan.
    conn.execute(
        "UPDATE permits SET source_vault_file_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        (T1, S1, P1, VF1),
    )?;
    // Mengubah atau mengosongkan lagi ditolak.
    assert!(
        conn.execute(
            "UPDATE permits SET source_vault_file_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1, VF2),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE permits SET source_vault_file_id = NULL WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1),
        )
        .is_err()
    );

    // 1 & 2. obligation_cycles: pic_user_id & due_day terkunci setelah pengajuan pertama (termasuk saat kembali Open);
    // submitted_on_day harus cocok dengan catatan pengajuan putaran berjalan dan terkunci saat Submitted/Verified.
    conn.execute(
        "INSERT INTO permit_obligations (tenant_id, site_id, obligation_id, permit_id, clause_ref, title, pic_user_id, mode, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 'Diktum A', 'Kewajiban', ?5, 'OneTime', ?6, ?7)",
        (T1, S1, OB1, P1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO obligation_cycles (tenant_id, site_id, cycle_id, obligation_id, pic_user_id, state, due_day, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, 'Open', 30, ?6, ?7)",
        (T1, S1, CY1, OB1, U_PIC, D1, HLC),
    )?;
    // Sebelum ada pengajuan, pic & due_day masih boleh diubah.
    conn.execute(
        "UPDATE obligation_cycles SET due_day = 31 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1),
    )?;
    conn.execute(
        "INSERT INTO obligation_cycle_submissions (tenant_id, site_id, submission_id, cycle_id, submission_round, submitted_by_user_id, submitted_on_day, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 's-r1', ?3, 1, ?4, 15, ?5, ?6)",
        (T1, S1, CY1, U_SUB, D1, HLC),
    )?;
    // submitted_on_day berbeda dari catatan pengajuan (14 != 15) ditolak.
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET state = 'Submitted', submitted_on_day = 14 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE obligation_cycles SET state = 'Submitted', submitted_on_day = 15 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1),
    )?;
    // Ubah submitted_on_day saat Submitted ditolak.
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET submitted_on_day = 16 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1),
        )
        .is_err()
    );
    // Kembalikan ke Open putaran 2: pic_user_id & due_day tetap terkunci!
    conn.execute(
        "UPDATE obligation_cycles SET state = 'Open', submitted_on_day = NULL, submission_round = 2 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1),
    )?;
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET pic_user_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1, U_VER),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE obligation_cycles SET due_day = 40 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
            (T1, S1, CY1),
        )
        .is_err()
    );

    // 4. controlled_documents: pada InReview -> Approved, title, doc_series, content_hash, vault_file_id, provisional_number terkunci.
    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, provisional_number, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Surat Uji', 'SRT', 'Draft', 1, X'AA11', ?4, 'PROV-01', ?5, ?6)",
        (T1, S1, DOC1, VF1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    for sql in [
        "UPDATE controlled_documents SET state = 'Approved', title = 'Ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        "UPDATE controlled_documents SET state = 'Approved', doc_series = 'LAIN' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        "UPDATE controlled_documents SET state = 'Approved', content_hash = X'FFFF' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        "UPDATE controlled_documents SET state = 'Approved', vault_file_id = NULL WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        "UPDATE controlled_documents SET state = 'Approved', provisional_number = 'PROV-99' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
    ] {
        assert!(
            conn.execute(sql, (T1, S1, DOC1)).is_err(),
            "gagal menolak: {sql}"
        );
    }
    // Jalur normal InReview -> Approved tanpa ubah isi berhasil (dengan approval sah K3).
    approve_document(&conn, DOC1, 1, b"\xAA\x11")?;

    // 6. document_number_issuances: doc_series wajib sama dengan milik dokumennya (baik Provisional maupun Official).
    assert!(
        conn.execute(
            "INSERT INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'i-prov-bad', ?3, 'Provisional', 'SALAH', 2026, 1, 'P-001', 'NonFinal', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC1, U_PIC, D1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'i-off-bad', ?3, 'Official', 'SALAH', 2026, 1, '001/SALAH/2026', 'Final', 1700000000000, ?4, ?5, ?6)",
            (T1, S1, DOC1, U_VER, D1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO document_number_issuances (tenant_id, site_id, issuance_id, document_id, number_kind, doc_series, year, seq_no, formatted_number, issued_by_authority, issued_at_ms, issued_by_user_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'i-off-ok', ?3, 'Official', 'SRT', 2026, 1, '001/SRT/2026', 'Final', 1700000000000, ?4, ?5, ?6)",
        (T1, S1, DOC1, U_VER, D1, HLC),
    )?;

    // 5. permit_applications: hanya bisa Terbit bila issued_permit_id terisi.
    conn.execute(
        "INSERT INTO permit_applications (tenant_id, site_id, application_id, kind, title, state, ball_in_court, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'New', 'Urus Izin', 'Draft', 'Internal', ?4, ?5)",
        (T1, S1, APP1, D1, HLC),
    )?;
    conn.execute(
        "UPDATE permit_applications SET state = 'Berjalan' WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
        (T1, S1, APP1),
    )?;
    assert!(
        conn.execute(
            "UPDATE permit_applications SET state = 'Terbit' WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
            (T1, S1, APP1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE permit_applications SET state = 'Terbit', issued_permit_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
        (T1, S1, APP1, P1),
    )?;
    Ok(())
}

#[test]
fn penegakan_ubah_nilai_saat_transisi_status() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    // 1. permits Draft -> Active tidak boleh sekaligus mengubah kolom yang akan terkunci.
    conn.execute(
        "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, valid_until_day, source_vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'SK-100', 'IUP', 'Izin Awal', 'Draft', 1, 100, NULL, ?4, ?5)",
        (T1, S1, P1, D1, HLC),
    )?;
    for sql in [
        "UPDATE permits SET state = 'Active', permit_number = 'SK-999' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        "UPDATE permits SET state = 'Active', category_code = 'PPKH' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        "UPDATE permits SET state = 'Active', title = 'Ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        "UPDATE permits SET state = 'Active', valid_from_day = 2 WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        "UPDATE permits SET state = 'Active', valid_until_day = 200 WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
    ] {
        assert!(
            conn.execute(sql, (T1, S1, P1)).is_err(),
            "gagal menolak: {sql}"
        );
    }
    assert!(
        conn.execute(
            "UPDATE permits SET state = 'Active', source_vault_file_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
            (T1, S1, P1, VF1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE permits SET state = 'Active' WHERE tenant_id = ?1 AND site_id = ?2 AND permit_id = ?3",
        (T1, S1, P1),
    )?;

    // 2. obligation_cycles Submitted -> Verified tidak boleh sekaligus mengubah kolom finansial.
    conn.execute(
        "INSERT INTO permit_obligations (tenant_id, site_id, obligation_id, permit_id, clause_ref, title, pic_user_id, mode, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 'Diktum F', 'PNBP', ?5, 'OneTime', ?6, ?7)",
        (T1, S1, OB1, P1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO obligation_cycles (tenant_id, site_id, cycle_id, obligation_id, pic_user_id, state, due_day, estimated_amount, paid_amount, currency, billing_code_ntpn, instrument_expiry_day, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, 'Open', 30, 1000, 1000, 'IDR', 'NTPN-1', 60, ?6, ?7)",
        (T1, S1, CY1, OB1, U_PIC, D1, HLC),
    )?;
    conn.execute(
        "INSERT INTO obligation_cycle_submissions (tenant_id, site_id, submission_id, cycle_id, submission_round, submitted_by_user_id, submitted_on_day, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 's-fin', ?3, 1, ?4, 15, ?5, ?6)",
        (T1, S1, CY1, U_SUB, D1, HLC),
    )?;
    conn.execute(
        "UPDATE obligation_cycles SET state = 'Submitted', submitted_on_day = 15 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1),
    )?;
    for sql in [
        "UPDATE obligation_cycles SET state = 'Verified', verifier_user_id = ?4, estimated_amount = 999 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        "UPDATE obligation_cycles SET state = 'Verified', verifier_user_id = ?4, paid_amount = 999 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        "UPDATE obligation_cycles SET state = 'Verified', verifier_user_id = ?4, currency = 'USD' WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        "UPDATE obligation_cycles SET state = 'Verified', verifier_user_id = ?4, billing_code_ntpn = 'NTPN-X' WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        "UPDATE obligation_cycles SET state = 'Verified', verifier_user_id = ?4, instrument_expiry_day = 90 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
    ] {
        assert!(
            conn.execute(sql, (T1, S1, CY1, U_VER)).is_err(),
            "gagal menolak: {sql}"
        );
    }
    conn.execute(
        "UPDATE obligation_cycles SET state = 'Verified', verifier_user_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND cycle_id = ?3",
        (T1, S1, CY1, U_VER),
    )?;

    // 3 & 4. permit_applications: Draft -> Berjalan kunci replaces_permit_id;
    // menuju status akhir hanya state, issued_permit_id (khusus Terbit), dan metadata sinkronisasi.
    conn.execute(
        "INSERT INTO permit_applications (tenant_id, site_id, application_id, kind, title, state, ball_in_court, replaces_permit_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Renewal', 'Perpanjangan', 'Draft', 'Internal', NULL, ?4, ?5)",
        (T1, S1, APP1, D1, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE permit_applications SET state = 'Berjalan', replaces_permit_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
            (T1, S1, APP1, P1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE permit_applications SET state = 'Berjalan' WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
        (T1, S1, APP1),
    )?;
    assert!(
        conn.execute(
            "UPDATE permit_applications SET state = 'Terbit', issued_permit_id = ?4, title = 'Ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
            (T1, S1, APP1, P1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE permit_applications SET state = 'Ditolak', issued_permit_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
            (T1, S1, APP1, P1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE permit_applications SET state = 'Dibatalkan', issued_permit_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
            (T1, S1, APP1, P1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE permit_applications SET state = 'Ditolak', ball_in_court = 'Agency' WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
            (T1, S1, APP1),
        )
        .is_err()
    );
    // Jalur normal ke Terbit hanya mengubah state, issued_permit_id, dan metadata sinkronisasi.
    conn.execute(
        "UPDATE permit_applications SET state = 'Terbit', issued_permit_id = ?4, version = 3 WHERE tenant_id = ?1 AND site_id = ?2 AND application_id = ?3",
        (T1, S1, APP1, P1),
    )?;
    Ok(())
}
