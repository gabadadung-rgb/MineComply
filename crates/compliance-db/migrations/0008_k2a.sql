-- 0008_k2a: pemeriksaan izin K2A (append-only), pekerjaan mendahului persetujuan,
-- tautan dokumen persetujuan K2A, riwayat kejadian (append-only), dan audit_findings.

CREATE TABLE expedited_permit_checks (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    permit_check_id TEXT NOT NULL CHECK (length(trim(permit_check_id)) > 0),
    checked_by_user_id TEXT NOT NULL,
    checked_at_ms INTEGER NOT NULL,
    evidence_vault_file_id TEXT NOT NULL,
    result TEXT NOT NULL CHECK (result IN ('Terpenuhi', 'TidakTerpenuhi', 'BelumBisaDiverifikasi')),
    note TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, permit_check_id),
    FOREIGN KEY (tenant_id, checked_by_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, site_id, evidence_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id)
);

CREATE TRIGGER trg_expedited_permit_checks_no_update
BEFORE UPDATE ON expedited_permit_checks
BEGIN
    SELECT RAISE(ABORT, 'expedited_permit_checks bersifat append-only');
END;

CREATE TRIGGER trg_expedited_permit_checks_no_delete
BEFORE DELETE ON expedited_permit_checks
BEGIN
    SELECT RAISE(ABORT, 'expedited_permit_checks bersifat append-only');
END;

CREATE TABLE expedited_works (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    expedited_work_id TEXT NOT NULL CHECK (length(trim(expedited_work_id)) > 0),
    state TEXT NOT NULL CHECK (state IN ('Berjalan', 'Diajukan', 'Diformalkan', 'Dihentikan')),
    requester_user_id TEXT NOT NULL,
    reason TEXT NOT NULL CHECK (length(trim(reason)) > 0),
    authorized_by_user_id TEXT NOT NULL,
    authorization_form TEXT NOT NULL CHECK (authorization_form IN ('Lisan', 'Tertulis')),
    authorization_evidence_vault_file_id TEXT,
    area TEXT NOT NULL CHECK (length(trim(area)) > 0),
    actual_start_at_ms INTEGER NOT NULL,
    recorded_at_ms INTEGER NOT NULL,
    timezone TEXT NOT NULL CHECK (timezone IN ('Wib', 'Wita', 'Wit')),
    deadline_days INTEGER NOT NULL CHECK (deadline_days > 0),
    permit_check_id TEXT NOT NULL,
    disturbs_land INTEGER NOT NULL CHECK (disturbs_land IN (0, 1)),
    spatial_gate_check_id TEXT,
    submitted_on_day INTEGER,
    stopped_on_day INTEGER,
    formalized_by_authority TEXT CHECK (formalized_by_authority IS NULL OR formalized_by_authority IN ('Final', 'NonFinal')),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (actual_start_at_ms <= recorded_at_ms),
    CHECK (authorization_form != 'Tertulis' OR authorization_evidence_vault_file_id IS NOT NULL),
    CHECK (
        (disturbs_land = 0 AND spatial_gate_check_id IS NULL)
        OR (disturbs_land = 1 AND spatial_gate_check_id IS NOT NULL)
    ),
    CHECK (state != 'Diformalkan' OR formalized_by_authority = 'Final'),
    CHECK (state != 'Diajukan' OR (submitted_on_day IS NOT NULL AND authorization_evidence_vault_file_id IS NOT NULL)),
    CHECK (state != 'Dihentikan' OR stopped_on_day IS NOT NULL),
    PRIMARY KEY (tenant_id, site_id, expedited_work_id),
    UNIQUE (tenant_id, site_id, permit_check_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, requester_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, authorized_by_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, site_id, authorization_evidence_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id),
    FOREIGN KEY (tenant_id, site_id, permit_check_id)
        REFERENCES expedited_permit_checks(tenant_id, site_id, permit_check_id),
    FOREIGN KEY (tenant_id, site_id, spatial_gate_check_id)
        REFERENCES spatial_gate_checks(tenant_id, site_id, spatial_gate_check_id)
);

CREATE UNIQUE INDEX idx_expedited_works_unique_spatial_gate_check
ON expedited_works (tenant_id, site_id, spatial_gate_check_id)
WHERE spatial_gate_check_id IS NOT NULL;

CREATE TABLE expedited_work_approvals (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    expedited_work_id TEXT NOT NULL,
    document_id TEXT NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, expedited_work_id, document_id),
    UNIQUE (tenant_id, site_id, document_id),
    FOREIGN KEY (tenant_id, site_id, expedited_work_id)
        REFERENCES expedited_works(tenant_id, site_id, expedited_work_id),
    FOREIGN KEY (tenant_id, site_id, document_id)
        REFERENCES controlled_documents(tenant_id, site_id, document_id)
);

CREATE TRIGGER trg_expedited_work_approvals_check_doc_state
BEFORE INSERT ON expedited_work_approvals
WHEN NOT EXISTS (
    SELECT 1
    FROM controlled_documents d
    WHERE d.tenant_id = NEW.tenant_id
      AND d.site_id = NEW.site_id
      AND d.document_id = NEW.document_id
      AND d.state IN ('Draft', 'InReview')
)
BEGIN
    SELECT RAISE(ABORT, 'dokumen hanya boleh ditautkan ke pekerjaan K2A selagi Draft atau InReview');
END;

CREATE TRIGGER trg_spatial_gate_check_layers_lock_when_used
BEFORE INSERT ON spatial_gate_check_layers
WHEN EXISTS (
    SELECT 1
    FROM expedited_works w
    WHERE w.tenant_id = NEW.tenant_id
      AND w.site_id = NEW.site_id
      AND w.spatial_gate_check_id = NEW.spatial_gate_check_id
)
BEGIN
    SELECT RAISE(ABORT, 'layer pemeriksaan spasial tidak boleh ditambah setelah dipakai pekerjaan K2A');
END;

CREATE TRIGGER trg_expedited_work_approvals_no_update
BEFORE UPDATE ON expedited_work_approvals
BEGIN
    SELECT RAISE(ABORT, 'expedited_work_approvals bersifat append-only');
END;

CREATE TRIGGER trg_expedited_work_approvals_no_delete
BEFORE DELETE ON expedited_work_approvals
BEGIN
    SELECT RAISE(ABORT, 'expedited_work_approvals bersifat append-only');
END;

CREATE TABLE expedited_work_events (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    event_id TEXT NOT NULL CHECK (length(trim(event_id)) > 0),
    expedited_work_id TEXT NOT NULL,
    event_kind TEXT NOT NULL CHECK (event_kind IN ('Started', 'AuthorizationEvidenceAttached', 'Submitted', 'Escalated', 'Formalized', 'Rejected', 'Stopped')),
    actor_user_id TEXT NOT NULL,
    event_day INTEGER NOT NULL,
    occurred_at_ms INTEGER NOT NULL,
    evidence_vault_file_id TEXT,
    note TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, event_id),
    FOREIGN KEY (tenant_id, site_id, expedited_work_id)
        REFERENCES expedited_works(tenant_id, site_id, expedited_work_id),
    FOREIGN KEY (tenant_id, actor_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, site_id, evidence_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id)
);

CREATE TRIGGER trg_expedited_work_events_no_update
BEFORE UPDATE ON expedited_work_events
BEGIN
    SELECT RAISE(ABORT, 'expedited_work_events bersifat append-only');
END;

CREATE TRIGGER trg_expedited_work_events_no_delete
BEFORE DELETE ON expedited_work_events
BEGIN
    SELECT RAISE(ABORT, 'expedited_work_events bersifat append-only');
END;

CREATE TRIGGER trg_expedited_works_insert_check
BEFORE INSERT ON expedited_works
BEGIN
    SELECT RAISE(ABORT, 'pekerjaan K2A baru harus berstatus Berjalan tanpa pengajuan/penghentian/formalisasi')
    WHERE NEW.state != 'Berjalan'
       OR NEW.submitted_on_day IS NOT NULL
       OR NEW.stopped_on_day IS NOT NULL
       OR NEW.formalized_by_authority IS NOT NULL;

    SELECT RAISE(ABORT, 'timezone pekerjaan K2A harus sama dengan timezone site')
    WHERE NOT EXISTS (
        SELECT 1
        FROM sites s
        WHERE s.tenant_id = NEW.tenant_id
          AND s.site_id = NEW.site_id
          AND s.timezone = NEW.timezone
    );

    SELECT RAISE(ABORT, 'pemeriksaan izin K2A harus Terpenuhi dan dilakukan paling lambat saat mulai')
    WHERE NOT EXISTS (
        SELECT 1
        FROM expedited_permit_checks c
        WHERE c.tenant_id = NEW.tenant_id
          AND c.site_id = NEW.site_id
          AND c.permit_check_id = NEW.permit_check_id
          AND c.result = 'Terpenuhi'
          AND c.checked_at_ms <= NEW.actual_start_at_ms
    );

    SELECT RAISE(ABORT, 'pemeriksaan gerbang spasial K2A harus Terpenuhi dan dilakukan paling lambat saat mulai')
    WHERE NEW.disturbs_land = 1
      AND NOT EXISTS (
          SELECT 1
          FROM spatial_gate_checks g
          WHERE g.tenant_id = NEW.tenant_id
            AND g.site_id = NEW.site_id
            AND g.spatial_gate_check_id = NEW.spatial_gate_check_id
            AND g.result = 'Terpenuhi'
            AND g.checked_at_ms <= NEW.actual_start_at_ms
      );
END;

CREATE TRIGGER trg_expedited_works_rules
BEFORE UPDATE ON expedited_works
BEGIN
    -- Seluruh fakta mulai terkunci permanen (termasuk saat transisi status).
    SELECT RAISE(ABORT, 'fakta mulai expedited_works tidak boleh diubah')
    WHERE NEW.tenant_id != OLD.tenant_id
       OR NEW.site_id != OLD.site_id
       OR NEW.expedited_work_id != OLD.expedited_work_id
       OR NEW.requester_user_id != OLD.requester_user_id
       OR NEW.reason != OLD.reason
       OR NEW.authorized_by_user_id != OLD.authorized_by_user_id
       OR NEW.authorization_form != OLD.authorization_form
       OR NEW.area != OLD.area
       OR NEW.actual_start_at_ms != OLD.actual_start_at_ms
       OR NEW.recorded_at_ms != OLD.recorded_at_ms
       OR NEW.timezone != OLD.timezone
       OR NEW.deadline_days != OLD.deadline_days
       OR NEW.permit_check_id != OLD.permit_check_id
       OR NEW.disturbs_land != OLD.disturbs_land
       OR NEW.spatial_gate_check_id IS NOT OLD.spatial_gate_check_id;

    SELECT RAISE(ABORT, 'transisi status expedited_works tidak diizinkan')
    WHERE NEW.state != OLD.state
      AND NOT (
          (OLD.state = 'Berjalan' AND NEW.state IN ('Diajukan', 'Dihentikan'))
          OR (OLD.state = 'Diajukan' AND NEW.state IN ('Diformalkan', 'Dihentikan'))
      );

    -- Bukti izin lisan hanya boleh diisi sekali dari NULL saat Berjalan atau Dihentikan,
    -- dan tidak pernah boleh ditimpa atau dikosongkan.
    SELECT RAISE(ABORT, 'bukti pemberi izin yang sudah tercatat tidak boleh diubah')
    WHERE OLD.authorization_evidence_vault_file_id IS NOT NULL
      AND NEW.authorization_evidence_vault_file_id IS NOT OLD.authorization_evidence_vault_file_id;

    SELECT RAISE(ABORT, 'bukti pemberi izin susulan hanya boleh diisi saat Berjalan atau Dihentikan')
    WHERE OLD.authorization_evidence_vault_file_id IS NULL
      AND NEW.authorization_evidence_vault_file_id IS NOT NULL
      AND OLD.state NOT IN ('Berjalan', 'Dihentikan');

    -- Tanggal pengajuan, penghentian, dan formalized_by_authority hanya boleh
    -- berubah bersamaan dengan perpindahan status yang sesuai, dan terkunci sesudahnya.
    SELECT RAISE(ABORT, 'submitted_on_day hanya boleh berubah saat Berjalan ke Diajukan')
    WHERE NEW.submitted_on_day IS NOT OLD.submitted_on_day
      AND NOT (OLD.state = 'Berjalan' AND NEW.state = 'Diajukan');

    SELECT RAISE(ABORT, 'stopped_on_day hanya boleh berubah saat menuju Dihentikan')
    WHERE NEW.stopped_on_day IS NOT OLD.stopped_on_day
      AND NOT (OLD.state != 'Dihentikan' AND NEW.state = 'Dihentikan');

    SELECT RAISE(ABORT, 'formalized_by_authority hanya boleh berubah saat Diajukan ke Diformalkan')
    WHERE NEW.formalized_by_authority IS NOT OLD.formalized_by_authority
      AND NOT (OLD.state = 'Diajukan' AND NEW.state = 'Diformalkan');

    SELECT RAISE(ABORT, 'submitted_on_day tidak boleh diubah setelah diisi')
    WHERE OLD.submitted_on_day IS NOT NULL
      AND NEW.submitted_on_day IS NOT OLD.submitted_on_day;

    SELECT RAISE(ABORT, 'stopped_on_day tidak boleh diubah setelah diisi')
    WHERE OLD.stopped_on_day IS NOT NULL
      AND NEW.stopped_on_day IS NOT OLD.stopped_on_day;

    SELECT RAISE(ABORT, 'tanggal pengajuan tidak boleh sebelum tanggal mulai menurut zona waktu site')
    WHERE NEW.submitted_on_day IS NOT NULL
      AND NEW.submitted_on_day < (
          CASE
              WHEN (OLD.actual_start_at_ms + CASE OLD.timezone WHEN 'Wib' THEN 25200000 WHEN 'Wita' THEN 28800000 ELSE 32400000 END) >= 0
                OR (OLD.actual_start_at_ms + CASE OLD.timezone WHEN 'Wib' THEN 25200000 WHEN 'Wita' THEN 28800000 ELSE 32400000 END) % 86400000 = 0
              THEN (OLD.actual_start_at_ms + CASE OLD.timezone WHEN 'Wib' THEN 25200000 WHEN 'Wita' THEN 28800000 ELSE 32400000 END) / 86400000
              ELSE (OLD.actual_start_at_ms + CASE OLD.timezone WHEN 'Wib' THEN 25200000 WHEN 'Wita' THEN 28800000 ELSE 32400000 END) / 86400000 - 1
          END
      );

    SELECT RAISE(ABORT, 'tanggal penghentian tidak boleh sebelum tanggal mulai menurut zona waktu site')
    WHERE NEW.stopped_on_day IS NOT NULL
      AND NEW.stopped_on_day < (
          CASE
              WHEN (OLD.actual_start_at_ms + CASE OLD.timezone WHEN 'Wib' THEN 25200000 WHEN 'Wita' THEN 28800000 ELSE 32400000 END) >= 0
                OR (OLD.actual_start_at_ms + CASE OLD.timezone WHEN 'Wib' THEN 25200000 WHEN 'Wita' THEN 28800000 ELSE 32400000 END) % 86400000 = 0
              THEN (OLD.actual_start_at_ms + CASE OLD.timezone WHEN 'Wib' THEN 25200000 WHEN 'Wita' THEN 28800000 ELSE 32400000 END) / 86400000
              ELSE (OLD.actual_start_at_ms + CASE OLD.timezone WHEN 'Wib' THEN 25200000 WHEN 'Wita' THEN 28800000 ELSE 32400000 END) / 86400000 - 1
          END
      );

    -- Perpindahan status wajib memiliki baris kejadian yang sesuai di expedited_work_events.
    SELECT RAISE(ABORT, 'status Diajukan wajib memiliki kejadian Submitted')
    WHERE OLD.state = 'Berjalan' AND NEW.state = 'Diajukan'
      AND NOT EXISTS (
          SELECT 1
          FROM expedited_work_events e
          WHERE e.tenant_id = NEW.tenant_id
            AND e.site_id = NEW.site_id
            AND e.expedited_work_id = NEW.expedited_work_id
            AND e.event_kind = 'Submitted'
            AND e.event_day = NEW.submitted_on_day
      );

    SELECT RAISE(ABORT, 'status Diformalkan wajib memiliki kejadian Formalized')
    WHERE OLD.state = 'Diajukan' AND NEW.state = 'Diformalkan'
      AND NOT EXISTS (
          SELECT 1
          FROM expedited_work_events e
          WHERE e.tenant_id = NEW.tenant_id
            AND e.site_id = NEW.site_id
            AND e.expedited_work_id = NEW.expedited_work_id
            AND e.event_kind = 'Formalized'
      );

    SELECT RAISE(ABORT, 'status Diformalkan wajib memiliki dokumen persetujuan Approved')
    WHERE OLD.state = 'Diajukan' AND NEW.state = 'Diformalkan'
      AND NOT EXISTS (
          SELECT 1
          FROM expedited_work_approvals a
          JOIN controlled_documents d
            ON d.tenant_id = a.tenant_id
           AND d.site_id = a.site_id
           AND d.document_id = a.document_id
          WHERE a.tenant_id = NEW.tenant_id
            AND a.site_id = NEW.site_id
            AND a.expedited_work_id = NEW.expedited_work_id
            AND d.state IN ('Approved', 'Dispatched', 'Acknowledged')
      );

    SELECT RAISE(ABORT, 'requester K2A tidak boleh ikut menyetujui dokumen formalisasinya')
    WHERE OLD.state = 'Diajukan' AND NEW.state = 'Diformalkan'
      AND EXISTS (
          SELECT 1
          FROM expedited_work_approvals a
          JOIN approval_requests r
            ON r.tenant_id = a.tenant_id
           AND r.site_id = a.site_id
           AND r.target_document_id = a.document_id
          JOIN approval_decisions d
            ON d.tenant_id = r.tenant_id
           AND d.site_id = r.site_id
           AND d.approval_request_id = r.approval_request_id
          WHERE a.tenant_id = NEW.tenant_id
            AND a.site_id = NEW.site_id
            AND a.expedited_work_id = NEW.expedited_work_id
            AND d.decided_by_user_id = OLD.requester_user_id
            AND d.verdict = 'Approve'
      );

    SELECT RAISE(ABORT, 'status Dihentikan wajib memiliki kejadian Stopped')
    WHERE OLD.state != NEW.state AND NEW.state = 'Dihentikan'
      AND NOT EXISTS (
          SELECT 1
          FROM expedited_work_events e
          WHERE e.tenant_id = NEW.tenant_id
            AND e.site_id = NEW.site_id
            AND e.expedited_work_id = NEW.expedited_work_id
            AND e.event_kind = 'Stopped'
            AND e.event_day = NEW.stopped_on_day
      );
END;

CREATE TRIGGER trg_expedited_works_no_delete
BEFORE DELETE ON expedited_works
BEGIN
    SELECT RAISE(ABORT, 'expedited_works tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE audit_findings (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    finding_id TEXT NOT NULL CHECK (length(trim(finding_id)) > 0),
    permit_id TEXT,
    obligation_id TEXT,
    application_id TEXT,
    expedited_work_id TEXT,
    severity TEXT NOT NULL CHECK (severity IN ('Low', 'Medium', 'High', 'Critical')),
    state TEXT NOT NULL CHECK (state IN ('Open', 'Resolved')),
    summary TEXT NOT NULL CHECK (length(trim(summary)) > 0),
    raised_by_user_id TEXT NOT NULL,
    raised_on_day INTEGER NOT NULL,
    resolved_on_day INTEGER,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (
        (CASE WHEN permit_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN obligation_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN application_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN expedited_work_id IS NOT NULL THEN 1 ELSE 0 END) = 1
    ),
    CHECK (state != 'Resolved' OR resolved_on_day IS NOT NULL),
    PRIMARY KEY (tenant_id, site_id, finding_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, site_id, permit_id)
        REFERENCES permits(tenant_id, site_id, permit_id),
    FOREIGN KEY (tenant_id, site_id, obligation_id)
        REFERENCES permit_obligations(tenant_id, site_id, obligation_id),
    FOREIGN KEY (tenant_id, site_id, application_id)
        REFERENCES permit_applications(tenant_id, site_id, application_id),
    FOREIGN KEY (tenant_id, site_id, expedited_work_id)
        REFERENCES expedited_works(tenant_id, site_id, expedited_work_id),
    FOREIGN KEY (tenant_id, raised_by_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_audit_findings_insert_open
BEFORE INSERT ON audit_findings
WHEN NEW.state != 'Open' OR NEW.resolved_on_day IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'temuan audit baru harus berstatus Open tanpa tanggal penyelesaian');
END;

CREATE TRIGGER trg_audit_findings_rules
BEFORE UPDATE ON audit_findings
BEGIN
    SELECT RAISE(ABORT, 'identitas dan target audit_findings tidak boleh diubah')
    WHERE NEW.tenant_id != OLD.tenant_id
       OR NEW.site_id != OLD.site_id
       OR NEW.finding_id != OLD.finding_id
       OR NEW.permit_id IS NOT OLD.permit_id
       OR NEW.obligation_id IS NOT OLD.obligation_id
       OR NEW.application_id IS NOT OLD.application_id
       OR NEW.expedited_work_id IS NOT OLD.expedited_work_id
       OR NEW.raised_by_user_id != OLD.raised_by_user_id
       OR NEW.raised_on_day != OLD.raised_on_day;

    SELECT RAISE(ABORT, 'transisi status audit_findings tidak diizinkan')
    WHERE NEW.state != OLD.state
      AND NOT (OLD.state = 'Open' AND NEW.state = 'Resolved');

    SELECT RAISE(ABORT, 'temuan yang menuju atau sudah Resolved terkunci')
    WHERE (OLD.state = 'Resolved' OR NEW.state = 'Resolved')
      AND (
          NEW.severity != OLD.severity
          OR NEW.summary != OLD.summary
      );

    SELECT RAISE(ABORT, 'resolved_on_day terkunci setelah Resolved')
    WHERE OLD.state = 'Resolved'
      AND NEW.resolved_on_day IS NOT OLD.resolved_on_day;
END;

CREATE TRIGGER trg_audit_findings_no_delete
BEFORE DELETE ON audit_findings
BEGIN
    SELECT RAISE(ABORT, 'audit_findings tidak boleh dihapus atau ditimpa');
END;
