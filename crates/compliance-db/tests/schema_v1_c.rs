use compliance_db::{DbError, migrate, open_in_memory};
use rusqlite::Connection;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const T1: &str = "01940000-0000-7000-8000-000000000001";
const S1: &str = "01940000-0000-7000-8000-000000000011";
const S2: &str = "01940000-0000-7000-8000-000000000012";
const U_REQ: &str = "01940000-0000-7000-8000-000000000021";
const U_A1: &str = "01940000-0000-7000-8000-000000000022";
const U_A2: &str = "01940000-0000-7000-8000-000000000023";
const D_REQ: &str = "01940000-0000-7000-8000-000000000031";
const D_A1: &str = "01940000-0000-7000-8000-000000000032";
const D_A2: &str = "01940000-0000-7000-8000-000000000033";
const RK1: &str = "01940000-0000-7000-8000-000000000041";
const C1: &str = "01940000-0000-7000-8000-000000000071";
const W1: &str = "01940000-0000-7000-8000-000000000081";
const VF1: &str = "01940000-0000-7000-8000-000000000091";
const VF2: &str = "01940000-0000-7000-8000-000000000092";
const DOC1: &str = "01940000-0000-7000-8000-000000000151";
const DOC2: &str = "01940000-0000-7000-8000-000000000152";
const TPL1: &str = "01940000-0000-7000-8000-000000000201";
const AR1: &str = "01940000-0000-7000-8000-000000000211";
const AR2: &str = "01940000-0000-7000-8000-000000000212";
const L_PLAN: &str = "01940000-0000-7000-8000-000000000301";
const L_WIUP: &str = "01940000-0000-7000-8000-000000000302";
const SG1: &str = "01940000-0000-7000-8000-000000000311";
const SG_BAD: &str = "01940000-0000-7000-8000-000000000312";
const PC1: &str = "01940000-0000-7000-8000-000000000401";
const PC2: &str = "01940000-0000-7000-8000-000000000402";
const PC_BAD: &str = "01940000-0000-7000-8000-000000000403";
const KW1: &str = "01940000-0000-7000-8000-000000000411";
const KW2: &str = "01940000-0000-7000-8000-000000000412";
const P1: &str = "01940000-0000-7000-8000-000000000101";
const HLC: &str = "0000000000001000-0000-019400000031";
const DAY_MS: i64 = 86_400_000;

fn setup() -> Result<Connection, DbError> {
    let mut conn = open_in_memory()?;
    migrate(&mut conn, 1_700_000_000_000)?;
    Ok(conn)
}

fn seed_base(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO tenants (tenant_id, name, origin_device_id, hlc_updated_at) VALUES (?1, 'Tenant A', ?2, ?3)",
        (T1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Site 1', 'Wib', ?3, ?4)",
        (T1, S1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO sites (tenant_id, site_id, name, timezone, origin_device_id, hlc_updated_at) VALUES (?1, ?2, 'Site 2', 'Wita', ?3, ?4)",
        (T1, S2, D_REQ, HLC),
    )?;
    for (uid, name, dev) in [
        (U_REQ, "Pemohon", D_REQ),
        (U_A1, "Approver 1", D_A1),
        (U_A2, "Approver 2", D_A2),
    ] {
        conn.execute(
            "INSERT INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            (T1, uid, name, D_REQ, HLC),
        )?;
        conn.execute(
            "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'Laptop', 'ed25519+ml-dsa-65', X'01', 'x25519+ml-kem-768', X'02', ?2, ?4)",
            (T1, dev, uid, HLC),
        )?;
    }
    conn.execute(
        "INSERT INTO recovery_kits (tenant_id, recovery_kit_id, label, kem_algorithm_id, kem_public_key, created_by_user_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'Brankas', 'x25519+ml-kem-768', X'03', ?3, ?4, ?5)",
        (T1, RK1, U_REQ, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_compartments (tenant_id, site_id, compartment_id, code, dedup_key_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'STANDARD', 'dedup-1', ?4, ?5)",
        (T1, S1, C1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO compartment_key_holders (tenant_id, site_id, compartment_id, user_id, assigned_at_ms, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, 1700000000000, ?5, ?6)",
        (T1, S1, C1, U_REQ, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_key_versions (tenant_id, site_id, compartment_id, key_version, cipher_algorithm_id, status, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 1, 'xchacha20-poly1305', 'Pending', ?4, ?5)",
        (T1, S1, C1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, wrapped_key_id, recipient_kind, recipient_device_id, recovery_kit_id, wrap_algorithm_id, wrapped_key, wrapped_by_user_id, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, 1, ?4, 'RecoveryKit', NULL, ?5, 'x25519+ml-kem-768', X'04', ?6, 'ed25519+ml-dsa-65', X'05', ?7, ?8)",
        (T1, S1, C1, W1, RK1, U_REQ, D_REQ, HLC),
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
            (T1, S1, vf, C1, hash, U_REQ, D_REQ, HLC),
        )?;
    }
    Ok(())
}

#[test]
fn approval_berjenjang_k3_dan_gerbang_dokumen() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    conn.execute(
        "INSERT INTO workflow_templates (tenant_id, site_id, template_id, code, name, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'TPL-2', 'Dua Jenjang', ?4, ?5)",
        (T1, S1, TPL1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Surat Izin', 'SKL', 'Draft', 1, X'AA01', ?4, ?5, ?6)",
        (T1, S1, DOC1, VF1, D_REQ, HLC),
    )?;

    // Templat tanpa jenjang ditolak.
    conn.execute(
        "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    assert!(
        conn.execute(
            "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'ar-nostep', ?3, ?4, ?5, 1, X'AA01', 'Pending', ?6, ?7)",
            (T1, S1, TPL1, DOC1, U_REQ, D_REQ, HLC),
        )
        .is_err()
    );

    // Tambah 2 jenjang.
    for (order, name) in [(1, "Manager"), (2, "KTT")] {
        conn.execute(
            "INSERT INTO workflow_template_steps (tenant_id, site_id, template_id, step_order, name, required_permission, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, 'approval:sign', ?6, ?7)",
            (T1, S1, TPL1, order, name, D_REQ, HLC),
        )?;
    }

    // INSERT request untuk dokumen Draft / revisi salah / hash salah / state bukan Pending ditolak.
    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Draft Doc', 'SKL', 'Draft', 1, X'BB01', ?4, ?5, ?6)",
        (T1, S1, DOC2, VF2, D_REQ, HLC),
    )?;
    assert!(
        conn.execute(
            "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'ar-draft', ?3, ?4, ?5, 1, X'BB01', 'Pending', ?6, ?7)",
            (T1, S1, TPL1, DOC2, U_REQ, D_REQ, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'ar-hash', ?3, ?4, ?5, 1, X'FFFF', 'Pending', ?6, ?7)",
            (T1, S1, TPL1, DOC1, U_REQ, D_REQ, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'ar-state', ?3, ?4, ?5, 1, X'AA01', 'Disetujui', ?6, ?7)",
            (T1, S1, TPL1, DOC1, U_REQ, D_REQ, HLC),
        )
        .is_err()
    );

    // Buat AR1 valid (Pending).
    conn.execute(
        "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, X'AA01', 'Pending', ?7, ?8)",
        (T1, S1, AR1, TPL1, DOC1, U_REQ, D_REQ, HLC),
    )?;
    // Q2: request kedua yang belum Usang untuk dokumen/revisi/hash sama ditolak.
    assert!(
        conn.execute(
            "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'ar-dup', ?3, ?4, ?5, 1, X'AA01', 'Pending', ?6, ?7)",
            (T1, S1, TPL1, DOC1, U_REQ, D_REQ, HLC),
        )
        .is_err()
    );
    // Tidak boleh menambah jenjang pada templat yang sudah dipakai.
    assert!(
        conn.execute(
            "INSERT INTO workflow_template_steps (tenant_id, site_id, template_id, step_order, name, required_permission, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 3, 'Direksi', 'approval:sign', ?4, ?5)",
            (T1, S1, TPL1, D_REQ, HLC),
        )
        .is_err()
    );

    // Dokumen tidak boleh Approved tanpa approval_request Disetujui (K3).
    assert!(
        conn.execute(
            "UPDATE controlled_documents SET state = 'Approved' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, DOC1),
        )
        .is_err()
    );
    // Disetujui tanpa keputusan ditolak; Ditolak tanpa Reject ditolak.
    assert!(
        conn.execute(
            "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
            (T1, S1, AR1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE approval_requests SET state = 'Ditolak' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
            (T1, S1, AR1),
        )
        .is_err()
    );

    // Pemohon tidak boleh menyetujui permintaan sendiri.
    assert!(
        conn.execute(
            "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'dec-self', ?3, ?4, 1, ?5, ?6, 'Final', 'Approve', 1, X'AA01', 'ed25519', X'11', 1700000000000, ?6, ?7)",
            (T1, S1, AR1, TPL1, U_REQ, D_REQ, HLC),
        )
        .is_err()
    );

    // Approver 1 menyetujui jenjang 1 (Final).
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'dec-1', ?3, ?4, 1, ?5, ?6, 'Final', 'Approve', 1, X'AA01', 'ed25519', X'11', 1700000000000, ?6, ?7)",
        (T1, S1, AR1, TPL1, U_A1, D_A1, HLC),
    )?;
    // Belum boleh Disetujui karena jenjang 2 belum disetujui.
    assert!(
        conn.execute(
            "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
            (T1, S1, AR1),
        )
        .is_err()
    );
    // Satu orang tidak boleh menyetujui dua jenjang pada satu permintaan.
    assert!(
        conn.execute(
            "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'dec-double', ?3, ?4, 2, ?5, ?6, 'Final', 'Approve', 1, X'AA01', 'ed25519', X'11', 1700000000001, ?6, ?7)",
            (T1, S1, AR1, TPL1, U_A1, D_A1, HLC),
        )
        .is_err()
    );

    // Approver 2 menyetujui jenjang 2 (Final), lalu AR1 -> Disetujui, lalu DOC1 -> Approved.
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'dec-2', ?3, ?4, 2, ?5, ?6, 'Final', 'Approve', 1, X'AA01', 'ed25519', X'22', 1700000000002, ?6, ?7)",
        (T1, S1, AR1, TPL1, U_A2, D_A2, HLC),
    )?;
    conn.execute(
        "INSERT INTO approval_verifications (tenant_id, site_id, verification_id, approval_request_id, approval_decision_id, verified_by_authority, verified_by_device_id, verified_at_ms, result, signature_algorithm_id, signature, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'ver-1', ?3, 'dec-1', 'Final', ?4, 1700000000003, 'Valid', 'ed25519', X'33', ?4, ?5)",
        (T1, S1, AR1, D_A2, HLC),
    )?;
    conn.execute(
        "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, AR1),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'Approved' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;

    // AR1 Disetujui -> Usang permanen.
    conn.execute(
        "UPDATE approval_requests SET state = 'Usang' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, AR1),
    )?;
    assert!(
        conn.execute(
            "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
            (T1, S1, AR1),
        )
        .is_err()
    );

    // Reject dari jenjang mana pun memblokir Disetujui dan mengizinkan Ditolak.
    conn.execute(
        "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC2),
    )?;
    conn.execute(
        "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, X'BB01', 'Pending', ?7, ?8)",
        (T1, S1, AR2, TPL1, DOC2, U_REQ, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'dec-r1', ?3, ?4, 1, ?5, ?6, 'Final', 'Approve', 1, X'BB01', 'ed25519', X'11', 1700000000000, ?6, ?7)",
        (T1, S1, AR2, TPL1, U_A1, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'dec-r2', ?3, ?4, 2, ?5, ?6, 'Final', 'Reject', 1, X'BB01', 'ed25519', X'22', 1700000000001, ?6, ?7)",
        (T1, S1, AR2, TPL1, U_A2, D_A2, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
            (T1, S1, AR2),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE approval_requests SET state = 'Ditolak' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, AR2),
    )?;

    // Append-only checks (UPDATE, DELETE, INSERT OR REPLACE).
    assert!(
        conn.execute(
            "DELETE FROM approval_decisions WHERE tenant_id = ?1 AND site_id = ?2 AND decision_id = 'dec-1'",
            (T1, S1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO approval_verifications (tenant_id, site_id, verification_id, approval_request_id, approval_decision_id, verified_by_authority, verified_by_device_id, verified_at_ms, result, signature_algorithm_id, signature, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'ver-1', ?3, 'dec-1', 'Final', ?4, 1700000000003, 'Invalid', 'ed25519', X'44', ?4, ?5)",
            (T1, S1, AR1, D_A2, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, X'AA01', 'Pending', ?7, ?8)",
            (T1, S1, AR1, TPL1, DOC1, U_REQ, D_REQ, HLC),
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn spasial_k2a_kejadian_dokumen_dan_audit_findings() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    // Siapkan layer spasial, rencana bukaan, dan pemeriksaan.
    conn.execute(
        "INSERT INTO spatial_layers (tenant_id, site_id, layer_id, layer_kind, name, source_datum, geom_wkb, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'RencanaBukaan', 'Pit A', 'SRGI2013', X'0102', ?4, ?5)",
        (T1, S1, L_PLAN, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO spatial_layers (tenant_id, site_id, layer_id, layer_kind, name, source_datum, geom_wkb, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Wiup', 'WIUP Utama', 'SRGI2013', X'0304', ?4, ?5)",
        (T1, S1, L_WIUP, D_REQ, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE spatial_layers SET geom_wkb = X'FFFF' WHERE tenant_id = ?1 AND site_id = ?2 AND layer_id = ?3",
            (T1, S1, L_PLAN),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "DELETE FROM spatial_layers WHERE tenant_id = ?1 AND site_id = ?2 AND layer_id = ?3",
            (T1, S1, L_PLAN),
        )
        .is_err()
    );

    let t_start = 10 * DAY_MS;
    conn.execute(
        "INSERT INTO spatial_gate_checks (tenant_id, site_id, spatial_gate_check_id, plan_layer_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, method, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'Terpenuhi', 'ManualSurveyor', ?8, ?9)",
        (T1, S1, SG1, L_PLAN, U_A1, t_start - 1000, VF1, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO spatial_gate_check_layers (tenant_id, site_id, spatial_gate_check_id, layer_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (T1, S1, SG1, L_WIUP, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO spatial_gate_checks (tenant_id, site_id, spatial_gate_check_id, plan_layer_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, method, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'BelumBisaDiverifikasi', 'ManualSurveyor', ?8, ?9)",
        (T1, S1, SG_BAD, L_PLAN, U_A1, t_start - 1000, VF1, D_A1, HLC),
    )?;

    conn.execute(
        "INSERT INTO expedited_permit_checks (tenant_id, site_id, permit_check_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'Terpenuhi', ?7, ?8)",
        (T1, S1, PC1, U_A1, t_start - 1000, VF1, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_permit_checks (tenant_id, site_id, permit_check_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'Terpenuhi', ?7, ?8)",
        (T1, S1, PC2, U_A1, t_start - 1000, VF2, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_permit_checks (tenant_id, site_id, permit_check_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'TidakTerpenuhi', ?7, ?8)",
        (T1, S1, PC_BAD, U_A1, t_start - 1000, VF1, D_A1, HLC),
    )?;

    // Tertulis tanpa bukti, permit_check TidakTerpenuhi, dan spatial_gate BelumBisaDiverifikasi ditolak.
    assert!(
        conn.execute(
            "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'kw-bad1', 'Berjalan', ?3, 'Darurat', ?4, 'Tertulis', NULL, 'Pit A', ?5, ?6, 'Wib', 7, ?7, 0, ?8, ?9)",
            (T1, S1, U_REQ, U_A1, t_start, t_start, PC1, D_REQ, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'kw-bad2', 'Berjalan', ?3, 'Darurat', ?4, 'Lisan', NULL, 'Pit A', ?5, ?6, 'Wib', 7, ?7, 0, ?8, ?9)",
            (T1, S1, U_REQ, U_A1, t_start, t_start, PC_BAD, D_REQ, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, spatial_gate_check_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'kw-bad3', 'Berjalan', ?3, 'Darurat', ?4, 'Lisan', NULL, 'Pit A', ?5, ?6, 'Wib', 7, ?7, 1, ?8, ?9, ?10)",
            (T1, S1, U_REQ, U_A1, t_start, t_start, PC1, SG_BAD, D_REQ, HLC),
        )
        .is_err()
    );

    // Buat KW1 (Lisan, disturbs_land = 1, tanpa bukti awal).
    conn.execute(
        "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, spatial_gate_check_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Berjalan', ?4, 'Perbaikan tanggul', ?5, 'Lisan', NULL, 'Pit A', ?6, ?7, 'Wib', 7, ?8, 1, ?9, ?10, ?11)",
        (T1, S1, KW1, U_REQ, U_A1, t_start, t_start + 1000, PC1, SG1, D_REQ, HLC),
    )?;
    // Satu permit_check dan satu spatial_gate_check hanya untuk satu pekerjaan.
    assert!(
        conn.execute(
            "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'kw-dup-pc', 'Berjalan', ?3, 'Dup', ?4, 'Lisan', NULL, 'Pit B', ?5, ?6, 'Wib', 7, ?7, 0, ?8, ?9)",
            (T1, S1, U_REQ, U_A1, t_start, t_start, PC1, D_REQ, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, spatial_gate_check_id, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'kw-dup-sg', 'Berjalan', ?3, 'Dup', ?4, 'Lisan', NULL, 'Pit B', ?5, ?6, 'Wib', 7, ?7, 1, ?8, ?9, ?10)",
            (T1, S1, U_REQ, U_A1, t_start, t_start, PC2, SG1, D_REQ, HLC),
        )
        .is_err()
    );

    // Lengkapi bukti lisan, lalu coba Diajukan tanpa event Submitted -> ditolak.
    conn.execute(
        "UPDATE expedited_works SET authorization_evidence_vault_file_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
        (T1, S1, KW1, VF1),
    )?;
    // Bukti tidak boleh ditimpa lagi.
    assert!(
        conn.execute(
            "UPDATE expedited_works SET authorization_evidence_vault_file_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1, VF2),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE expedited_works SET state = 'Diajukan', submitted_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1),
        )
        .is_err()
    );
    // Catat event Submitted (hari ke-10), tolak tanggal sebelum mulai (9), terima hari ke-10.
    conn.execute(
        "INSERT INTO expedited_work_events (tenant_id, site_id, event_id, expedited_work_id, event_kind, actor_user_id, event_day, occurred_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'ev-sub', ?3, 'Submitted', ?4, 10, ?5, ?6, ?7)",
        (T1, S1, KW1, U_REQ, t_start + 2000, D_REQ, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE expedited_works SET state = 'Diajukan', submitted_on_day = 9 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE expedited_works SET state = 'Diajukan', submitted_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
        (T1, S1, KW1),
    )?;

    // Siapkan dokumen persetujuan Approved untuk Diformalkan.
    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Persetujuan K2A', 'K2A', 'Draft', 1, X'CC01', ?4, ?5, ?6)",
        (T1, S1, DOC1, VF1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_work_approvals (tenant_id, site_id, expedited_work_id, document_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (T1, S1, KW1, DOC1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_work_events (tenant_id, site_id, event_id, expedited_work_id, event_kind, actor_user_id, event_day, occurred_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'ev-form', ?3, 'Formalized', ?4, 11, ?5, ?6, ?7)",
        (T1, S1, KW1, U_A1, t_start + DAY_MS, D_A1, HLC),
    )?;
    // Dokumen belum Approved -> Diformalkan ditolak!
    assert!(
        conn.execute(
            "UPDATE expedited_works SET state = 'Diformalkan', formalized_by_authority = 'Final' WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1),
        )
        .is_err()
    );

    // Approve DOC1 lewat alur approval resmi.
    conn.execute(
        "INSERT INTO workflow_templates (tenant_id, site_id, template_id, code, name, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'TPL-1', 'Satu Jenjang', ?4, ?5)",
        (T1, S1, TPL1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO workflow_template_steps (tenant_id, site_id, template_id, step_order, name, required_permission, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 1, 'KTT', 'approval:sign', ?4, ?5)",
        (T1, S1, TPL1, D_REQ, HLC),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    conn.execute(
        "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, X'CC01', 'Pending', ?7, ?8)",
        (T1, S1, AR1, TPL1, DOC1, U_REQ, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'dec-k2a', ?3, ?4, 1, ?5, ?6, 'Final', 'Approve', 1, X'CC01', 'ed25519', X'11', 1700000000000, ?6, ?7)",
        (T1, S1, AR1, TPL1, U_A1, D_A1, HLC),
    )?;
    conn.execute(
        "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, AR1),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'Approved' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    // NonFinal ditolak, Final diterima.
    assert!(
        conn.execute(
            "UPDATE expedited_works SET state = 'Diformalkan', formalized_by_authority = 'NonFinal' WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE expedited_works SET state = 'Diformalkan', formalized_by_authority = 'Final' WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
        (T1, S1, KW1),
    )?;

    // KW2: berhenti tanpa bukti izin, wajib event Stopped.
    conn.execute(
        "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Berjalan', ?4, 'Darurat 2', ?5, 'Lisan', NULL, 'Pit B', ?6, ?6, 'Wib', 7, ?7, 0, ?8, ?9)",
        (T1, S1, KW2, U_REQ, U_A1, t_start, PC2, D_REQ, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE expedited_works SET state = 'Dihentikan', stopped_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW2),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO expedited_work_events (tenant_id, site_id, event_id, expedited_work_id, event_kind, actor_user_id, event_day, occurred_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'ev-stop', ?3, 'Stopped', ?4, 10, ?5, ?6, ?7)",
        (T1, S1, KW2, U_A1, t_start + 5000, D_A1, HLC),
    )?;
    conn.execute(
        "UPDATE expedited_works SET state = 'Dihentikan', stopped_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
        (T1, S1, KW2),
    )?;
    // Susulkan bukti saat Dihentikan tetap diperbolehkan sekali.
    conn.execute(
        "UPDATE expedited_works SET authorization_evidence_vault_file_id = ?4 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
        (T1, S1, KW2, VF2),
    )?;

    // audit_findings: tepat satu target, mulai Open, terkunci saat menuju/sudah Resolved.
    conn.execute(
        "INSERT INTO permits (tenant_id, site_id, permit_id, permit_number, category_code, title, state, valid_from_day, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'SK-01', 'IUP', 'Izin', 'Draft', 1, ?4, ?5)",
        (T1, S1, P1, D_REQ, HLC),
    )?;
    assert!(
        conn.execute(
            "INSERT INTO audit_findings (tenant_id, site_id, finding_id, severity, state, summary, raised_by_user_id, raised_on_day, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'f-0', 'High', 'Open', 'Kosong', ?3, 10, ?4, ?5)",
            (T1, S1, U_A1, D_A1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO audit_findings (tenant_id, site_id, finding_id, permit_id, expedited_work_id, severity, state, summary, raised_by_user_id, raised_on_day, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'f-2', ?3, ?4, 'High', 'Open', 'Ganda', ?5, 10, ?6, ?7)",
            (T1, S1, P1, KW1, U_A1, D_A1, HLC),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO audit_findings (tenant_id, site_id, finding_id, expedited_work_id, severity, state, summary, raised_by_user_id, raised_on_day, resolved_on_day, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'f-res', ?3, 'High', 'Resolved', 'Langsung selesai', ?4, 10, 11, ?5, ?6)",
            (T1, S1, KW1, U_A1, D_A1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO audit_findings (tenant_id, site_id, finding_id, expedited_work_id, severity, state, summary, raised_by_user_id, raised_on_day, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, 'f-1', ?3, 'High', 'Open', 'K2A dihentikan', ?4, 10, ?5, ?6)",
        (T1, S1, KW2, U_A1, D_A1, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE audit_findings SET state = 'Resolved', resolved_on_day = 12, severity = 'Low' WHERE tenant_id = ?1 AND site_id = ?2 AND finding_id = 'f-1'",
            (T1, S1),
        )
        .is_err()
    );
    conn.execute(
        "UPDATE audit_findings SET state = 'Resolved', resolved_on_day = 12 WHERE tenant_id = ?1 AND site_id = ?2 AND finding_id = 'f-1'",
        (T1, S1),
    )?;
    assert!(
        conn.execute(
            "UPDATE audit_findings SET summary = 'Ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND finding_id = 'f-1'",
            (T1, S1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO audit_findings (tenant_id, site_id, finding_id, expedited_work_id, severity, state, summary, raised_by_user_id, raised_on_day, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, 'f-1', ?3, 'Low', 'Open', 'Timpa', ?4, 10, ?5, ?6)",
            (T1, S1, KW2, U_A1, D_A1, HLC),
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn penegakan_review_pr8_inreview_urutan_k2a_dan_spasial() -> TestResult {
    let conn = setup()?;
    seed_base(&conn)?;

    let u_a3 = "01940000-0000-7000-8000-000000000024";
    let d_a3 = "01940000-0000-7000-8000-000000000034";
    let u_a4 = "01940000-0000-7000-8000-000000000025";
    let d_a4 = "01940000-0000-7000-8000-000000000035";
    for (u, d, n) in [(u_a3, d_a3, "Approver 3"), (u_a4, d_a4, "Approver 4")] {
        conn.execute(
            "INSERT INTO users (tenant_id, user_id, display_name, origin_device_id, hlc_updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            (T1, u, n, D_REQ, HLC),
        )?;
        conn.execute(
            "INSERT INTO device_keys (tenant_id, device_id, user_id, label, signing_algorithm_id, signing_public_key, kem_algorithm_id, kem_public_key, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, 'Laptop', 'ed25519', X'01', 'x25519', X'02', ?2, ?4)",
            (T1, d, u, HLC),
        )?;
    }

    // 1. controlled_documents di InReview: kunci title/doc_series/vault_file_id/provisional_number;
    // content_hash boleh berubah dan membuat approval lama otomatis Usang.
    conn.execute(
        "INSERT INTO workflow_templates (tenant_id, site_id, template_id, code, name, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'TPL-1', 'Satu Jenjang', ?4, ?5)",
        (T1, S1, TPL1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO workflow_template_steps (tenant_id, site_id, template_id, step_order, name, required_permission, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 1, 'Manager', 'approval:sign', ?4, ?5)",
        (T1, S1, TPL1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, provisional_number, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Dokumen 1', 'SRT', 'Draft', 1, X'AA01', ?4, 'P-01', ?5, ?6)",
        (T1, S1, DOC1, VF1, D_REQ, HLC),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    conn.execute(
        "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, X'AA01', 'Pending', ?7, ?8)",
        (T1, S1, AR1, TPL1, DOC1, U_REQ, D_REQ, HLC),
    )?;
    for sql in [
        "UPDATE controlled_documents SET title = 'Ubah' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        "UPDATE controlled_documents SET doc_series = 'LAIN' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        "UPDATE controlled_documents SET vault_file_id = NULL WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        "UPDATE controlled_documents SET provisional_number = 'P-99' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
    ] {
        assert!(
            conn.execute(sql, (T1, S1, DOC1)).is_err(),
            "gagal menolak: {sql}"
        );
    }
    conn.execute(
        "UPDATE controlled_documents SET content_hash = X'AA02' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC1),
    )?;
    let ar1_state: String = conn.query_row(
        "SELECT state FROM approval_requests WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, AR1),
        |r| r.get(0),
    )?;
    assert_eq!(ar1_state, "Usang");

    // 2. Approved ditolak bila ada Reject untuk revisi & hash itu, walau approval_request sudah Disetujui.
    conn.execute(
        "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, X'AA02', 'Pending', ?7, ?8)",
        (T1, S1, AR2, TPL1, DOC1, U_REQ, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'd-ok', ?3, ?4, 1, ?5, ?6, 'Final', 'Approve', 1, X'AA02', 'ed25519', X'11', 1700000000000, ?6, ?7)",
        (T1, S1, AR2, TPL1, U_A1, D_A1, HLC),
    )?;
    conn.execute(
        "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, AR2),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'd-late-reject', ?3, ?4, 1, ?5, ?6, 'Final', 'Reject', 1, X'AA02', 'ed25519', X'22', 1700000000001, ?6, ?7)",
        (T1, S1, AR2, TPL1, U_A2, D_A2, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE controlled_documents SET state = 'Approved' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
            (T1, S1, DOC1),
        )
        .is_err()
    );

    // 3. Urutan jenjang: seq(1) -> par(2), par(3) -> seq(4).
    let tpl_mix = "01940000-0000-7000-8000-000000000202";
    let ar_mix = "01940000-0000-7000-8000-000000000213";
    conn.execute(
        "INSERT INTO workflow_templates (tenant_id, site_id, template_id, code, name, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'TPL-MIX', 'Campuran', ?4, ?5)",
        (T1, S1, tpl_mix, D_REQ, HLC),
    )?;
    for (order, par) in [(1, 0), (2, 1), (3, 1), (4, 0)] {
        conn.execute(
            "INSERT INTO workflow_template_steps (tenant_id, site_id, template_id, step_order, name, required_permission, is_parallel, origin_device_id, hlc_updated_at) \
             VALUES (?1, ?2, ?3, ?4, 'Jenjang', 'approval:sign', ?5, ?6, ?7)",
            (T1, S1, tpl_mix, order, par, D_REQ, HLC),
        )?;
    }
    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Dokumen 2', 'SRT', 'Draft', 1, X'BB01', ?4, ?5, ?6)",
        (T1, S1, DOC2, VF2, D_REQ, HLC),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC2),
    )?;
    conn.execute(
        "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, X'BB01', 'Pending', ?7, ?8)",
        (T1, S1, ar_mix, tpl_mix, DOC2, U_REQ, D_REQ, HLC),
    )?;
    // Paralel step 2 ditolak sebelum sequential step 1 selesai.
    assert!(
        conn.execute(
            "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'm-2-early', ?3, ?4, 2, ?5, ?6, 'Final', 'Approve', 1, X'BB01', 'ed25519', X'01', 1700000000000, ?6, ?7)",
            (T1, S1, ar_mix, tpl_mix, U_A2, D_A2, HLC),
        )
        .is_err()
    );
    // Step 1 selesai -> step 3 (paralel) boleh lebih dulu dari step 2 (paralel).
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'm-1', ?3, ?4, 1, ?5, ?6, 'Final', 'Approve', 1, X'BB01', 'ed25519', X'01', 1700000000000, ?6, ?7)",
        (T1, S1, ar_mix, tpl_mix, U_A1, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'm-3', ?3, ?4, 3, ?5, ?6, 'Final', 'Approve', 1, X'BB01', 'ed25519', X'03', 1700000000001, ?6, ?7)",
        (T1, S1, ar_mix, tpl_mix, u_a3, d_a3, HLC),
    )?;
    // Sequential step 4 ditolak karena step 2 belum Approve Final.
    assert!(
        conn.execute(
            "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'm-4-early', ?3, ?4, 4, ?5, ?6, 'Final', 'Approve', 1, X'BB01', 'ed25519', X'04', 1700000000002, ?6, ?7)",
            (T1, S1, ar_mix, tpl_mix, u_a4, d_a4, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'm-2', ?3, ?4, 2, ?5, ?6, 'Final', 'Approve', 1, X'BB01', 'ed25519', X'02', 1700000000003, ?6, ?7)",
        (T1, S1, ar_mix, tpl_mix, U_A2, D_A2, HLC),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'm-4', ?3, ?4, 4, ?5, ?6, 'Final', 'Approve', 1, X'BB01', 'ed25519', X'04', 1700000000004, ?6, ?7)",
        (T1, S1, ar_mix, tpl_mix, u_a4, d_a4, HLC),
    )?;
    conn.execute(
        "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, ar_mix),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'Approved' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, DOC2),
    )?;

    // 6. plan_layer_id wajib RencanaBukaan; layer pemeriksaan terkunci setelah dipakai K2A.
    let t_start = 10 * DAY_MS;
    conn.execute(
        "INSERT INTO spatial_layers (tenant_id, site_id, layer_id, layer_kind, name, source_datum, geom_wkb, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Wiup', 'WIUP', 'SRGI2013', X'01', ?4, ?5)",
        (T1, S1, L_WIUP, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO spatial_layers (tenant_id, site_id, layer_id, layer_kind, name, source_datum, geom_wkb, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'RencanaBukaan', 'Rencana', 'SRGI2013', X'02', ?4, ?5)",
        (T1, S1, L_PLAN, D_REQ, HLC),
    )?;
    assert!(
        conn.execute(
            "INSERT INTO spatial_gate_checks (tenant_id, site_id, spatial_gate_check_id, plan_layer_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, method, origin_device_id, created_hlc) \
             VALUES (?1, ?2, 'sg-bad-kind', ?3, ?4, ?5, ?6, 'Terpenuhi', 'ManualSurveyor', ?7, ?8)",
            (T1, S1, L_WIUP, U_A1, t_start, VF1, D_A1, HLC),
        )
        .is_err()
    );
    conn.execute(
        "INSERT INTO spatial_gate_checks (tenant_id, site_id, spatial_gate_check_id, plan_layer_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, method, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'Terpenuhi', 'ManualSurveyor', ?8, ?9)",
        (T1, S1, SG1, L_PLAN, U_A1, t_start - 100, VF1, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_permit_checks (tenant_id, site_id, permit_check_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'Terpenuhi', ?7, ?8)",
        (T1, S1, PC1, U_A1, t_start - 100, VF1, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_permit_checks (tenant_id, site_id, permit_check_id, checked_by_user_id, checked_at_ms, evidence_vault_file_id, result, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'Terpenuhi', ?7, ?8)",
        (T1, S1, PC2, U_A1, t_start - 100, VF2, D_A1, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, spatial_gate_check_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Berjalan', ?4, 'Darurat', ?5, 'Tertulis', ?6, 'Pit A', ?7, ?7, 'Wib', 7, ?8, 1, ?9, ?10, ?11)",
        (T1, S1, KW1, U_REQ, U_A1, VF1, t_start, PC1, SG1, D_REQ, HLC),
    )?;
    assert!(
        conn.execute(
            "INSERT INTO spatial_gate_check_layers (tenant_id, site_id, spatial_gate_check_id, layer_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (T1, S1, SG1, L_WIUP, D_A1, HLC),
        )
        .is_err()
    );

    // 7. submitted_on_day, stopped_on_day, formalized_by_authority hanya boleh berubah saat transisi status terkait.
    assert!(
        conn.execute(
            "UPDATE expedited_works SET submitted_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE expedited_works SET stopped_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1),
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE expedited_works SET formalized_by_authority = 'Final' WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1),
        )
        .is_err()
    );

    // 4. expedited_work_approvals: dokumen sudah Approved tidak boleh ditautkan; satu dokumen hanya untuk satu pekerjaan.
    assert!(
        conn.execute(
            "INSERT INTO expedited_work_approvals (tenant_id, site_id, expedited_work_id, document_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (T1, S1, KW1, DOC2, D_REQ, HLC),
        )
        .is_err()
    );
    let doc3 = "01940000-0000-7000-8000-000000000153";
    let ar3 = "01940000-0000-7000-8000-000000000214";
    conn.execute(
        "INSERT INTO controlled_documents (tenant_id, site_id, document_id, title, doc_series, state, revision_no, content_hash, vault_file_id, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Dokumen K2A', 'K2A', 'Draft', 1, X'CC02', ?4, ?5, ?6)",
        (T1, S1, doc3, VF1, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_work_approvals (tenant_id, site_id, expedited_work_id, document_id, origin_device_id, created_hlc) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (T1, S1, KW1, doc3, D_REQ, HLC),
    )?;
    conn.execute(
        "INSERT INTO expedited_works (tenant_id, site_id, expedited_work_id, state, requester_user_id, reason, authorized_by_user_id, authorization_form, authorization_evidence_vault_file_id, area, actual_start_at_ms, recorded_at_ms, timezone, deadline_days, permit_check_id, disturbs_land, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, 'Berjalan', ?4, 'Darurat 2', ?5, 'Tertulis', ?6, 'Pit B', ?7, ?7, 'Wib', 7, ?8, 0, ?9, ?10)",
        (T1, S1, KW2, U_REQ, U_A1, VF2, t_start, PC2, D_REQ, HLC),
    )?;
    assert!(
        conn.execute(
            "INSERT INTO expedited_work_approvals (tenant_id, site_id, expedited_work_id, document_id, origin_device_id, created_hlc) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (T1, S1, KW2, doc3, D_REQ, HLC),
        )
        .is_err()
    );

    // 5. Diformalkan ditolak bila requester pekerjaan K2A ikut Approve dokumennya (meski request diajukan U_A2).
    conn.execute(
        "UPDATE controlled_documents SET state = 'InReview' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, doc3),
    )?;
    conn.execute(
        "INSERT INTO approval_requests (tenant_id, site_id, approval_request_id, template_id, target_document_id, requested_by_user_id, revision_no, content_hash, state, origin_device_id, hlc_updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, X'CC02', 'Pending', ?7, ?8)",
        (T1, S1, ar3, TPL1, doc3, U_A2, D_A2, HLC),
    )?;
    conn.execute(
        "INSERT INTO approval_decisions (tenant_id, site_id, decision_id, approval_request_id, template_id, step_order, decided_by_user_id, device_id, authority, verdict, revision_no, content_hash, signature_algorithm_id, signature, decided_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'd-req-approve', ?3, ?4, 1, ?5, ?6, 'Final', 'Approve', 1, X'CC02', 'ed25519', X'11', 1700000000000, ?6, ?7)",
        (T1, S1, ar3, TPL1, U_REQ, D_REQ, HLC),
    )?;
    conn.execute(
        "UPDATE approval_requests SET state = 'Disetujui' WHERE tenant_id = ?1 AND site_id = ?2 AND approval_request_id = ?3",
        (T1, S1, ar3),
    )?;
    conn.execute(
        "UPDATE controlled_documents SET state = 'Approved' WHERE tenant_id = ?1 AND site_id = ?2 AND document_id = ?3",
        (T1, S1, doc3),
    )?;
    conn.execute(
        "INSERT INTO expedited_work_events (tenant_id, site_id, event_id, expedited_work_id, event_kind, actor_user_id, event_day, occurred_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'ev-s1', ?3, 'Submitted', ?4, 10, ?5, ?6, ?7)",
        (T1, S1, KW1, U_REQ, t_start + 1000, D_REQ, HLC),
    )?;
    conn.execute(
        "UPDATE expedited_works SET state = 'Diajukan', submitted_on_day = 10 WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
        (T1, S1, KW1),
    )?;
    conn.execute(
        "INSERT INTO expedited_work_events (tenant_id, site_id, event_id, expedited_work_id, event_kind, actor_user_id, event_day, occurred_at_ms, origin_device_id, created_hlc) \
         VALUES (?1, ?2, 'ev-f1', ?3, 'Formalized', ?4, 11, ?5, ?6, ?7)",
        (T1, S1, KW1, U_A1, t_start + DAY_MS, D_A1, HLC),
    )?;
    assert!(
        conn.execute(
            "UPDATE expedited_works SET state = 'Diformalkan', formalized_by_authority = 'Final' WHERE tenant_id = ?1 AND site_id = ?2 AND expedited_work_id = ?3",
            (T1, S1, KW1),
        )
        .is_err()
    );
    Ok(())
}
