-- 0006_approval: templat dan jenjang approval, permintaan approval dokumen (Q1, Q2),
-- keputusan (append-only), verifikasi (append-only), dan gerbang Approved pada dokumen (Q3).
-- Catatan:
--   - Panjang byte tanda tangan tidak dikunci di DDL (validasi per algorithm_id, K8).
--   - Penolakan perangkat tercabut pada approval_decisions perlu ditinjau untuk
--     sinkronisasi M3 (data historis dari perangkat yang dicabut belakangan).

CREATE TABLE workflow_templates (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    template_id TEXT NOT NULL CHECK (length(trim(template_id)) > 0),
    code TEXT NOT NULL CHECK (length(trim(code)) > 0),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, template_id),
    UNIQUE (tenant_id, site_id, code),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id)
);

CREATE TRIGGER trg_workflow_templates_immutable_identity
BEFORE UPDATE ON workflow_templates
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.template_id != OLD.template_id
  OR NEW.code != OLD.code
BEGIN
    SELECT RAISE(ABORT, 'identitas atau kode workflow_templates tidak boleh diubah');
END;

CREATE TRIGGER trg_workflow_templates_no_delete
BEFORE DELETE ON workflow_templates
BEGIN
    SELECT RAISE(ABORT, 'workflow_templates tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE workflow_template_steps (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    template_id TEXT NOT NULL,
    step_order INTEGER NOT NULL CHECK (step_order >= 1),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    required_permission TEXT NOT NULL CHECK (length(trim(required_permission)) > 0),
    is_parallel INTEGER NOT NULL DEFAULT 0 CHECK (is_parallel IN (0, 1)),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, template_id, step_order),
    FOREIGN KEY (tenant_id, site_id, template_id)
        REFERENCES workflow_templates(tenant_id, site_id, template_id)
);

CREATE TRIGGER trg_workflow_template_steps_immutable
BEFORE UPDATE ON workflow_template_steps
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.template_id != OLD.template_id
  OR NEW.step_order != OLD.step_order
  OR NEW.required_permission != OLD.required_permission
  OR NEW.is_parallel != OLD.is_parallel
BEGIN
    SELECT RAISE(ABORT, 'definisi workflow_template_steps tidak boleh diubah');
END;

CREATE TRIGGER trg_workflow_template_steps_no_delete
BEFORE DELETE ON workflow_template_steps
BEGIN
    SELECT RAISE(ABORT, 'workflow_template_steps tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE approval_requests (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    approval_request_id TEXT NOT NULL CHECK (length(trim(approval_request_id)) > 0),
    template_id TEXT NOT NULL,
    target_document_id TEXT NOT NULL,
    requested_by_user_id TEXT NOT NULL,
    revision_no INTEGER NOT NULL CHECK (revision_no >= 1),
    content_hash BLOB NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('Pending', 'Sementara', 'Disetujui', 'Ditolak', 'ConflictReview', 'Usang')),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, approval_request_id),
    FOREIGN KEY (tenant_id, site_id, template_id)
        REFERENCES workflow_templates(tenant_id, site_id, template_id),
    FOREIGN KEY (tenant_id, site_id, target_document_id)
        REFERENCES controlled_documents(tenant_id, site_id, document_id),
    FOREIGN KEY (tenant_id, requested_by_user_id) REFERENCES users(tenant_id, user_id)
);

-- Q2: maksimal satu approval_request yang belum Usang per dokumen, revisi, dan hash.
CREATE UNIQUE INDEX idx_approval_requests_active_unique
ON approval_requests (tenant_id, site_id, target_document_id, revision_no, content_hash)
WHERE state != 'Usang';

-- Tidak boleh menambah jenjang baru pada template yang sudah dipakai oleh approval_request.
CREATE TRIGGER trg_workflow_template_steps_no_add_after_use
BEFORE INSERT ON workflow_template_steps
WHEN EXISTS (
    SELECT 1
    FROM approval_requests r
    WHERE r.tenant_id = NEW.tenant_id
      AND r.site_id = NEW.site_id
      AND r.template_id = NEW.template_id
)
BEGIN
    SELECT RAISE(ABORT, 'tidak boleh menambah jenjang pada templat yang sudah dipakai');
END;

CREATE TABLE approval_decisions (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    decision_id TEXT NOT NULL CHECK (length(trim(decision_id)) > 0),
    approval_request_id TEXT NOT NULL,
    template_id TEXT NOT NULL,
    step_order INTEGER NOT NULL,
    decided_by_user_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    authority TEXT NOT NULL CHECK (authority IN ('Final', 'NonFinal')),
    verdict TEXT NOT NULL CHECK (verdict IN ('Approve', 'Reject', 'Conflict')),
    revision_no INTEGER NOT NULL CHECK (revision_no >= 1),
    content_hash BLOB NOT NULL,
    signature_algorithm_id TEXT NOT NULL CHECK (length(trim(signature_algorithm_id)) > 0),
    signature BLOB NOT NULL,
    decided_at_ms INTEGER NOT NULL,
    note TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, decision_id),
    UNIQUE (tenant_id, site_id, approval_request_id, decision_id),
    FOREIGN KEY (tenant_id, site_id, approval_request_id)
        REFERENCES approval_requests(tenant_id, site_id, approval_request_id),
    FOREIGN KEY (tenant_id, site_id, template_id, step_order)
        REFERENCES workflow_template_steps(tenant_id, site_id, template_id, step_order),
    FOREIGN KEY (tenant_id, decided_by_user_id, device_id)
        REFERENCES device_keys(tenant_id, user_id, device_id)
);

CREATE TABLE approval_verifications (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    verification_id TEXT NOT NULL CHECK (length(trim(verification_id)) > 0),
    approval_request_id TEXT NOT NULL,
    approval_decision_id TEXT NOT NULL,
    verified_by_authority TEXT NOT NULL CHECK (verified_by_authority IN ('Final', 'NonFinal')),
    verified_by_device_id TEXT NOT NULL,
    verified_at_ms INTEGER NOT NULL,
    result TEXT NOT NULL CHECK (result IN ('Valid', 'Invalid', 'Conflict', 'Stale')),
    reason TEXT,
    signature_algorithm_id TEXT NOT NULL CHECK (length(trim(signature_algorithm_id)) > 0),
    signature BLOB NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, verification_id),
    FOREIGN KEY (tenant_id, site_id, approval_request_id, approval_decision_id)
        REFERENCES approval_decisions(tenant_id, site_id, approval_request_id, decision_id),
    FOREIGN KEY (tenant_id, verified_by_device_id)
        REFERENCES device_keys(tenant_id, device_id)
);

CREATE TRIGGER trg_approval_requests_insert_check
BEFORE INSERT ON approval_requests
BEGIN
    SELECT RAISE(ABORT, 'approval_request baru harus berstatus Pending')
    WHERE NEW.state != 'Pending';

    SELECT RAISE(ABORT, 'templat approval harus memiliki minimal satu jenjang')
    WHERE NOT EXISTS (
        SELECT 1
        FROM workflow_template_steps s
        WHERE s.tenant_id = NEW.tenant_id
          AND s.site_id = NEW.site_id
          AND s.template_id = NEW.template_id
    );

    SELECT RAISE(ABORT, 'approval_request hanya boleh dibuat untuk dokumen InReview dengan revisi dan hash cocok')
    WHERE NOT EXISTS (
        SELECT 1
        FROM controlled_documents d
        WHERE d.tenant_id = NEW.tenant_id
          AND d.site_id = NEW.site_id
          AND d.document_id = NEW.target_document_id
          AND d.state = 'InReview'
          AND d.revision_no = NEW.revision_no
          AND d.content_hash = NEW.content_hash
    );
END;

CREATE TRIGGER trg_approval_requests_rules
BEFORE UPDATE ON approval_requests
BEGIN
    SELECT RAISE(ABORT, 'identitas dan target approval_requests tidak boleh diubah')
    WHERE NEW.tenant_id != OLD.tenant_id
       OR NEW.site_id != OLD.site_id
       OR NEW.approval_request_id != OLD.approval_request_id
       OR NEW.template_id != OLD.template_id
       OR NEW.target_document_id != OLD.target_document_id
       OR NEW.requested_by_user_id != OLD.requested_by_user_id
       OR NEW.revision_no != OLD.revision_no
       OR NEW.content_hash != OLD.content_hash;

    SELECT RAISE(ABORT, 'transisi status approval_requests tidak diizinkan')
    WHERE NEW.state != OLD.state
      AND NOT (
          (OLD.state = 'Pending' AND NEW.state IN ('Sementara', 'Disetujui', 'Ditolak', 'ConflictReview', 'Usang'))
          OR (OLD.state = 'Sementara' AND NEW.state IN ('Disetujui', 'Ditolak', 'ConflictReview', 'Usang'))
          OR (OLD.state = 'ConflictReview' AND NEW.state IN ('Disetujui', 'Ditolak', 'Usang'))
          OR (OLD.state IN ('Disetujui', 'Ditolak') AND NEW.state = 'Usang')
      );

    -- Disetujui hanya bila SEMUA jenjang punya Approve Final untuk revisi & hash itu, tanpa Reject.
    SELECT RAISE(ABORT, 'status Disetujui ditolak karena ada keputusan Reject')
    WHERE NEW.state = 'Disetujui'
      AND OLD.state != 'Disetujui'
      AND EXISTS (
          SELECT 1
          FROM approval_decisions d
          WHERE d.tenant_id = NEW.tenant_id
            AND d.site_id = NEW.site_id
            AND d.approval_request_id = NEW.approval_request_id
            AND d.revision_no = NEW.revision_no
            AND d.content_hash = NEW.content_hash
            AND d.verdict = 'Reject'
      );

    SELECT RAISE(ABORT, 'status Disetujui wajib memiliki keputusan Approve Final untuk semua jenjang')
    WHERE NEW.state = 'Disetujui'
      AND OLD.state != 'Disetujui'
      AND EXISTS (
          SELECT 1
          FROM workflow_template_steps s
          WHERE s.tenant_id = NEW.tenant_id
            AND s.site_id = NEW.site_id
            AND s.template_id = NEW.template_id
            AND NOT EXISTS (
                SELECT 1
                FROM approval_decisions d
                WHERE d.tenant_id = NEW.tenant_id
                  AND d.site_id = NEW.site_id
                  AND d.approval_request_id = NEW.approval_request_id
                  AND d.step_order = s.step_order
                  AND d.revision_no = NEW.revision_no
                  AND d.content_hash = NEW.content_hash
                  AND d.authority = 'Final'
                  AND d.verdict = 'Approve'
            )
      );

    -- Ditolak wajib punya minimal satu keputusan Reject untuk revisi & hash itu.
    SELECT RAISE(ABORT, 'status Ditolak wajib memiliki keputusan Reject')
    WHERE NEW.state = 'Ditolak'
      AND OLD.state != 'Ditolak'
      AND NOT EXISTS (
          SELECT 1
          FROM approval_decisions d
          WHERE d.tenant_id = NEW.tenant_id
            AND d.site_id = NEW.site_id
            AND d.approval_request_id = NEW.approval_request_id
            AND d.revision_no = NEW.revision_no
            AND d.content_hash = NEW.content_hash
            AND d.verdict = 'Reject'
      );
END;

CREATE TRIGGER trg_approval_requests_no_delete
BEFORE DELETE ON approval_requests
BEGIN
    SELECT RAISE(ABORT, 'approval_requests tidak boleh dihapus atau ditimpa');
END;

CREATE TRIGGER trg_approval_decisions_check_insert
BEFORE INSERT ON approval_decisions
BEGIN
    SELECT RAISE(ABORT, 'keputusan tidak cocok dengan approval_request atau permintaan sudah Usang')
    WHERE NOT EXISTS (
        SELECT 1
        FROM approval_requests r
        WHERE r.tenant_id = NEW.tenant_id
          AND r.site_id = NEW.site_id
          AND r.approval_request_id = NEW.approval_request_id
          AND r.template_id = NEW.template_id
          AND r.revision_no = NEW.revision_no
          AND r.content_hash = NEW.content_hash
          AND r.state != 'Usang'
    );

    -- Catatan M3: penolakan perangkat tercabut perlu ditinjau untuk sinkronisasi M3.
    SELECT RAISE(ABORT, 'perangkat tercabut tidak boleh mencatat keputusan approval')
    WHERE EXISTS (
        SELECT 1
        FROM revoked_device_keys rv
        WHERE rv.tenant_id = NEW.tenant_id
          AND rv.device_id = NEW.device_id
    );

    SELECT RAISE(ABORT, 'pemohon tidak boleh menyetujui permintaan sendiri')
    WHERE NEW.verdict = 'Approve'
      AND EXISTS (
          SELECT 1
          FROM approval_requests r
          WHERE r.tenant_id = NEW.tenant_id
            AND r.site_id = NEW.site_id
            AND r.approval_request_id = NEW.approval_request_id
            AND r.requested_by_user_id = NEW.decided_by_user_id
      );

    SELECT RAISE(ABORT, 'satu orang tidak boleh menyetujui dua jenjang pada satu permintaan')
    WHERE NEW.verdict = 'Approve'
      AND EXISTS (
          SELECT 1
          FROM approval_decisions d
          WHERE d.tenant_id = NEW.tenant_id
            AND d.site_id = NEW.site_id
            AND d.approval_request_id = NEW.approval_request_id
            AND d.decided_by_user_id = NEW.decided_by_user_id
            AND d.verdict = 'Approve'
            AND d.step_order != NEW.step_order
      );

    -- Jenjang berurutan (is_parallel=0) menunggu semua step_order lebih kecil;
    -- jenjang paralel (is_parallel=1) menunggu semua jenjang berurutan sebelumnya.
    SELECT RAISE(ABORT, 'jenjang sebelumnya belum memiliki keputusan Approve Final')
    WHERE NEW.verdict = 'Approve'
      AND EXISTS (
          SELECT 1
          FROM workflow_template_steps cur
          JOIN workflow_template_steps prev
            ON prev.tenant_id = cur.tenant_id
           AND prev.site_id = cur.site_id
           AND prev.template_id = cur.template_id
           AND prev.step_order < cur.step_order
          WHERE cur.tenant_id = NEW.tenant_id
            AND cur.site_id = NEW.site_id
            AND cur.template_id = NEW.template_id
            AND cur.step_order = NEW.step_order
            AND (cur.is_parallel = 0 OR prev.is_parallel = 0)
            AND NOT EXISTS (
                SELECT 1
                FROM approval_decisions d
                WHERE d.tenant_id = NEW.tenant_id
                  AND d.site_id = NEW.site_id
                  AND d.approval_request_id = NEW.approval_request_id
                  AND d.step_order = prev.step_order
                  AND d.revision_no = NEW.revision_no
                  AND d.content_hash = NEW.content_hash
                  AND d.authority = 'Final'
                  AND d.verdict = 'Approve'
            )
      );
END;

CREATE TRIGGER trg_approval_decisions_no_update
BEFORE UPDATE ON approval_decisions
BEGIN
    SELECT RAISE(ABORT, 'approval_decisions bersifat append-only');
END;

CREATE TRIGGER trg_approval_decisions_no_delete
BEFORE DELETE ON approval_decisions
BEGIN
    SELECT RAISE(ABORT, 'approval_decisions bersifat append-only');
END;

CREATE TRIGGER trg_approval_verifications_no_update
BEFORE UPDATE ON approval_verifications
BEGIN
    SELECT RAISE(ABORT, 'approval_verifications bersifat append-only');
END;

CREATE TRIGGER trg_approval_verifications_no_delete
BEFORE DELETE ON approval_verifications
BEGIN
    SELECT RAISE(ABORT, 'approval_verifications bersifat append-only');
END;

-- Q3: aturan tambahan pada controlled_documents ditambahkan di 0006_approval.sql
-- tanpa mengubah file 0005_dokumen.sql yang sudah berada di main.
CREATE TRIGGER trg_controlled_documents_lock_inreview
BEFORE UPDATE ON controlled_documents
WHEN OLD.state = 'InReview'
 AND NEW.state = 'InReview'
 AND (
     NEW.title != OLD.title
     OR NEW.doc_series != OLD.doc_series
     OR NEW.vault_file_id IS NOT OLD.vault_file_id
     OR NEW.provisional_number IS NOT OLD.provisional_number
 )
BEGIN
    SELECT RAISE(ABORT, 'title, doc_series, vault_file_id, dan provisional_number terkunci sejak InReview');
END;

CREATE TRIGGER trg_controlled_documents_stale_approval_on_hash_change
AFTER UPDATE OF content_hash ON controlled_documents
WHEN OLD.state = 'InReview'
 AND NEW.state = 'InReview'
 AND NEW.content_hash IS NOT OLD.content_hash
BEGIN
    UPDATE approval_requests
    SET state = 'Usang'
    WHERE tenant_id = NEW.tenant_id
      AND site_id = NEW.site_id
      AND target_document_id = NEW.document_id
      AND state != 'Usang';
END;

CREATE TRIGGER trg_controlled_documents_reject_blocks_approved
BEFORE UPDATE OF state ON controlled_documents
WHEN OLD.state = 'InReview' AND NEW.state = 'Approved'
 AND EXISTS (
     SELECT 1
     FROM approval_requests r
     JOIN approval_decisions d
       ON d.tenant_id = r.tenant_id
      AND d.site_id = r.site_id
      AND d.approval_request_id = r.approval_request_id
     WHERE r.tenant_id = NEW.tenant_id
       AND r.site_id = NEW.site_id
       AND r.target_document_id = NEW.document_id
       AND r.revision_no = NEW.revision_no
       AND r.content_hash = NEW.content_hash
       AND d.revision_no = NEW.revision_no
       AND d.content_hash = NEW.content_hash
       AND d.verdict = 'Reject'
 )
BEGIN
    SELECT RAISE(ABORT, 'dokumen tidak boleh Approved bila ada keputusan Reject untuk revisi dan hash ini');
END;

CREATE TRIGGER trg_controlled_documents_require_approval
BEFORE UPDATE OF state ON controlled_documents
WHEN OLD.state = 'InReview' AND NEW.state = 'Approved'
 AND NOT EXISTS (
     SELECT 1
     FROM approval_requests r
     WHERE r.tenant_id = NEW.tenant_id
       AND r.site_id = NEW.site_id
       AND r.target_document_id = NEW.document_id
       AND r.revision_no = NEW.revision_no
       AND r.content_hash = NEW.content_hash
       AND r.state = 'Disetujui'
 )
BEGIN
    SELECT RAISE(ABORT, 'dokumen hanya boleh Approved bila ada persetujuan sah untuk revisi dan hash ini');
END;
