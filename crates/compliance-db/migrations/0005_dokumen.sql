-- 0005_dokumen: pengurusan izin, tahapan, linimasa, dependensi blokir,
-- dokumen terkendali, penomoran surat (K2), pengiriman, dan tanda terima terpisah.
-- Catatan PR-C:
--   - Dokumen hanya boleh Approved bila ada persetujuan sah untuk revision_no
--     dan content_hash itu (ditambahkan saat tabel approval ada di 0006_approval.sql).

CREATE TABLE application_stages (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    stage_id TEXT NOT NULL CHECK (length(trim(stage_id)) > 0),
    permit_type_code TEXT NOT NULL CHECK (length(trim(permit_type_code)) > 0),
    stage_order INTEGER NOT NULL CHECK (stage_order >= 1),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, stage_id),
    UNIQUE (tenant_id, site_id, permit_type_code, stage_order),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id)
);

CREATE TRIGGER trg_application_stages_immutable_identity
BEFORE UPDATE ON application_stages
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.stage_id != OLD.stage_id
  OR NEW.permit_type_code != OLD.permit_type_code
  OR NEW.stage_order != OLD.stage_order
BEGIN
    SELECT RAISE(ABORT, 'identitas, permit_type_code, atau stage_order application_stages tidak boleh diubah');
END;

CREATE TRIGGER trg_application_stages_no_delete
BEFORE DELETE ON application_stages
BEGIN
    SELECT RAISE(ABORT, 'application_stages tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE permit_applications (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    application_id TEXT NOT NULL CHECK (length(trim(application_id)) > 0),
    kind TEXT NOT NULL CHECK (kind IN ('New', 'Renewal', 'Revision')),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    state TEXT NOT NULL CHECK (state IN ('Draft', 'Berjalan', 'Terbit', 'Ditolak', 'Dibatalkan')),
    ball_in_court TEXT NOT NULL CHECK (ball_in_court IN ('Internal', 'Consultant', 'Agency')),
    current_stage_id TEXT,
    replaces_permit_id TEXT,
    issued_permit_id TEXT,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (state != 'Terbit' OR issued_permit_id IS NOT NULL),
    CHECK (state NOT IN ('Ditolak', 'Dibatalkan') OR issued_permit_id IS NULL),
    PRIMARY KEY (tenant_id, site_id, application_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, site_id, current_stage_id)
        REFERENCES application_stages(tenant_id, site_id, stage_id),
    FOREIGN KEY (tenant_id, site_id, replaces_permit_id)
        REFERENCES permits(tenant_id, site_id, permit_id),
    FOREIGN KEY (tenant_id, site_id, issued_permit_id)
        REFERENCES permits(tenant_id, site_id, permit_id)
);

CREATE TRIGGER trg_permit_applications_insert_draft
BEFORE INSERT ON permit_applications
WHEN NEW.state != 'Draft'
BEGIN
    SELECT RAISE(ABORT, 'pengurusan izin baru harus berstatus Draft');
END;

CREATE TRIGGER trg_permit_applications_immutable_identity
BEFORE UPDATE ON permit_applications
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.application_id != OLD.application_id
  OR NEW.kind != OLD.kind
BEGIN
    SELECT RAISE(ABORT, 'identitas atau jenis permit_applications tidak boleh diubah');
END;

CREATE TRIGGER trg_permit_applications_state_transitions
BEFORE UPDATE ON permit_applications
BEGIN
    SELECT RAISE(ABORT, 'transisi status permit_applications tidak diizinkan')
    WHERE NEW.state != OLD.state
      AND NOT (
          (OLD.state = 'Draft' AND NEW.state IN ('Berjalan', 'Dibatalkan'))
          OR (OLD.state = 'Berjalan' AND NEW.state IN ('Terbit', 'Ditolak', 'Dibatalkan'))
      );

    SELECT RAISE(ABORT, 'pengurusan izin yang sudah berakhir terkunci')
    WHERE OLD.state IN ('Terbit', 'Ditolak', 'Dibatalkan')
      AND (
          NEW.title != OLD.title
          OR NEW.ball_in_court != OLD.ball_in_court
          OR NEW.current_stage_id IS NOT OLD.current_stage_id
          OR NEW.replaces_permit_id IS NOT OLD.replaces_permit_id
          OR NEW.issued_permit_id IS NOT OLD.issued_permit_id
          OR NEW.metadata_json != OLD.metadata_json
      );

    -- Saat berpindah menuju status akhir, hanya state, issued_permit_id (khusus Terbit),
    -- dan metadata sinkronisasi yang boleh berubah.
    SELECT RAISE(ABORT, 'kolom data tidak boleh diubah saat menuju status akhir')
    WHERE OLD.state != NEW.state
      AND NEW.state IN ('Terbit', 'Ditolak', 'Dibatalkan')
      AND (
          NEW.title != OLD.title
          OR NEW.ball_in_court != OLD.ball_in_court
          OR NEW.current_stage_id IS NOT OLD.current_stage_id
          OR NEW.replaces_permit_id IS NOT OLD.replaces_permit_id
          OR NEW.metadata_json != OLD.metadata_json
      );

    SELECT RAISE(ABORT, 'replaces_permit_id terkunci saat berpindah dari atau di luar Draft')
    WHERE (OLD.state != 'Draft' OR NEW.state != 'Draft')
      AND NEW.replaces_permit_id IS NOT OLD.replaces_permit_id;
END;

CREATE TRIGGER trg_permit_applications_no_delete
BEFORE DELETE ON permit_applications
BEGIN
    SELECT RAISE(ABORT, 'permit_applications tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE permit_dependencies (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    dependency_id TEXT NOT NULL CHECK (length(trim(dependency_id)) > 0),
    blocked_permit_id TEXT,
    blocked_obligation_id TEXT,
    blocked_application_id TEXT,
    blocker_permit_id TEXT,
    blocker_obligation_id TEXT,
    blocker_application_id TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (
        (CASE WHEN blocked_permit_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN blocked_obligation_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN blocked_application_id IS NOT NULL THEN 1 ELSE 0 END) = 1
    ),
    CHECK (
        (CASE WHEN blocker_permit_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN blocker_obligation_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN blocker_application_id IS NOT NULL THEN 1 ELSE 0 END) = 1
    ),
    CHECK (blocked_permit_id IS NULL OR blocker_permit_id IS NULL OR blocked_permit_id != blocker_permit_id),
    CHECK (blocked_obligation_id IS NULL OR blocker_obligation_id IS NULL OR blocked_obligation_id != blocker_obligation_id),
    CHECK (blocked_application_id IS NULL OR blocker_application_id IS NULL OR blocked_application_id != blocker_application_id),
    PRIMARY KEY (tenant_id, site_id, dependency_id),
    FOREIGN KEY (tenant_id, site_id, blocked_permit_id)
        REFERENCES permits(tenant_id, site_id, permit_id),
    FOREIGN KEY (tenant_id, site_id, blocked_obligation_id)
        REFERENCES permit_obligations(tenant_id, site_id, obligation_id),
    FOREIGN KEY (tenant_id, site_id, blocked_application_id)
        REFERENCES permit_applications(tenant_id, site_id, application_id),
    FOREIGN KEY (tenant_id, site_id, blocker_permit_id)
        REFERENCES permits(tenant_id, site_id, permit_id),
    FOREIGN KEY (tenant_id, site_id, blocker_obligation_id)
        REFERENCES permit_obligations(tenant_id, site_id, obligation_id),
    FOREIGN KEY (tenant_id, site_id, blocker_application_id)
        REFERENCES permit_applications(tenant_id, site_id, application_id)
);

-- Q3: DELETE permit_dependencies diizinkan, tetapi UPDATE dan INSERT OR REPLACE ditolak.
CREATE TRIGGER trg_permit_dependencies_no_replace
BEFORE INSERT ON permit_dependencies
WHEN EXISTS (
    SELECT 1
    FROM permit_dependencies d
    WHERE d.tenant_id = NEW.tenant_id
      AND d.site_id = NEW.site_id
      AND d.dependency_id = NEW.dependency_id
)
BEGIN
    SELECT RAISE(ABORT, 'permit_dependencies tidak boleh ditimpa lewat REPLACE');
END;

CREATE TRIGGER trg_permit_dependencies_no_update
BEFORE UPDATE ON permit_dependencies
BEGIN
    SELECT RAISE(ABORT, 'permit_dependencies tidak boleh diubah; hapus dan buat baru');
END;

CREATE TABLE controlled_documents (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    document_id TEXT NOT NULL CHECK (length(trim(document_id)) > 0),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    doc_series TEXT NOT NULL CHECK (length(trim(doc_series)) > 0),
    state TEXT NOT NULL CHECK (state IN ('Draft', 'InReview', 'Approved', 'Dispatched', 'Acknowledged')),
    revision_no INTEGER NOT NULL DEFAULT 1 CHECK (revision_no >= 1),
    content_hash BLOB,
    vault_file_id TEXT,
    provisional_number TEXT,
    official_number TEXT,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (state = 'Draft' OR content_hash IS NOT NULL),
    PRIMARY KEY (tenant_id, site_id, document_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, site_id, vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id)
);

CREATE TABLE application_events (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    event_id TEXT NOT NULL CHECK (length(trim(event_id)) > 0),
    application_id TEXT NOT NULL,
    stage_id TEXT,
    event_kind TEXT NOT NULL CHECK (length(trim(event_kind)) > 0),
    actor_user_id TEXT NOT NULL,
    occurred_at_ms INTEGER NOT NULL,
    summary TEXT NOT NULL CHECK (length(trim(summary)) > 0),
    vault_file_id TEXT,
    document_id TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, event_id),
    FOREIGN KEY (tenant_id, site_id, application_id)
        REFERENCES permit_applications(tenant_id, site_id, application_id),
    FOREIGN KEY (tenant_id, site_id, stage_id)
        REFERENCES application_stages(tenant_id, site_id, stage_id),
    FOREIGN KEY (tenant_id, actor_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, site_id, vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id),
    FOREIGN KEY (tenant_id, site_id, document_id)
        REFERENCES controlled_documents(tenant_id, site_id, document_id)
);

CREATE TRIGGER trg_application_events_no_update
BEFORE UPDATE ON application_events
BEGIN
    SELECT RAISE(ABORT, 'application_events bersifat append-only');
END;

CREATE TRIGGER trg_application_events_no_delete
BEFORE DELETE ON application_events
BEGIN
    SELECT RAISE(ABORT, 'application_events bersifat append-only');
END;

CREATE TABLE document_number_sequences (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    doc_series TEXT NOT NULL CHECK (length(trim(doc_series)) > 0),
    year INTEGER NOT NULL CHECK (year >= 2000),
    last_number INTEGER NOT NULL DEFAULT 0 CHECK (last_number >= 0),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, doc_series, year),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id)
);

CREATE TRIGGER trg_document_number_sequences_monotonic
BEFORE UPDATE ON document_number_sequences
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.doc_series != OLD.doc_series
  OR NEW.year != OLD.year
  OR NEW.last_number < OLD.last_number
BEGIN
    SELECT RAISE(ABORT, 'identitas document_number_sequences terkunci dan last_number tidak boleh mundur');
END;

CREATE TRIGGER trg_document_number_sequences_no_delete
BEFORE DELETE ON document_number_sequences
BEGIN
    SELECT RAISE(ABORT, 'document_number_sequences tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE document_number_issuances (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    issuance_id TEXT NOT NULL CHECK (length(trim(issuance_id)) > 0),
    document_id TEXT NOT NULL,
    number_kind TEXT NOT NULL CHECK (number_kind IN ('Provisional', 'Official')),
    doc_series TEXT NOT NULL CHECK (length(trim(doc_series)) > 0),
    year INTEGER NOT NULL CHECK (year >= 2000),
    seq_no INTEGER NOT NULL CHECK (seq_no >= 1),
    formatted_number TEXT NOT NULL CHECK (length(trim(formatted_number)) > 0),
    issued_by_authority TEXT NOT NULL CHECK (issued_by_authority IN ('Final', 'NonFinal')),
    issued_at_ms INTEGER NOT NULL,
    issued_by_user_id TEXT NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    CHECK (number_kind != 'Official' OR issued_by_authority = 'Final'),
    PRIMARY KEY (tenant_id, site_id, issuance_id),
    UNIQUE (tenant_id, site_id, number_kind, formatted_number),
    UNIQUE (tenant_id, site_id, number_kind, doc_series, year, seq_no),
    FOREIGN KEY (tenant_id, site_id, document_id)
        REFERENCES controlled_documents(tenant_id, site_id, document_id),
    FOREIGN KEY (tenant_id, issued_by_user_id) REFERENCES users(tenant_id, user_id)
);

-- Satu dokumen hanya boleh memiliki satu nomor resmi.
CREATE UNIQUE INDEX idx_doc_num_issuances_single_official
ON document_number_issuances (tenant_id, site_id, document_id)
WHERE number_kind = 'Official';

CREATE TRIGGER trg_document_number_issuances_check_doc_series
BEFORE INSERT ON document_number_issuances
WHEN NOT EXISTS (
    SELECT 1
    FROM controlled_documents d
    WHERE d.tenant_id = NEW.tenant_id
      AND d.site_id = NEW.site_id
      AND d.document_id = NEW.document_id
      AND d.doc_series = NEW.doc_series
)
BEGIN
    SELECT RAISE(ABORT, 'doc_series penerbitan nomor harus sama dengan doc_series dokumen');
END;

CREATE TRIGGER trg_document_number_issuances_check_insert
BEFORE INSERT ON document_number_issuances
WHEN NEW.number_kind = 'Official'
BEGIN
    SELECT RAISE(ABORT, 'nomor resmi hanya boleh diterbitkan untuk dokumen Approved atau sesudahnya')
    WHERE NOT EXISTS (
        SELECT 1
        FROM controlled_documents d
        WHERE d.tenant_id = NEW.tenant_id
          AND d.site_id = NEW.site_id
          AND d.document_id = NEW.document_id
          AND d.state IN ('Approved', 'Dispatched', 'Acknowledged')
    );

    SELECT RAISE(ABORT, 'urutan nomor surat resmi tidak boleh mundur')
    WHERE EXISTS (
        SELECT 1
        FROM document_number_issuances i
        WHERE i.tenant_id = NEW.tenant_id
          AND i.site_id = NEW.site_id
          AND i.number_kind = 'Official'
          AND i.doc_series = NEW.doc_series
          AND i.year = NEW.year
          AND i.seq_no >= NEW.seq_no
    );
END;

CREATE TRIGGER trg_document_number_issuances_no_update
BEFORE UPDATE ON document_number_issuances
BEGIN
    SELECT RAISE(ABORT, 'document_number_issuances bersifat append-only');
END;

CREATE TRIGGER trg_document_number_issuances_no_delete
BEFORE DELETE ON document_number_issuances
BEGIN
    SELECT RAISE(ABORT, 'document_number_issuances bersifat append-only');
END;

CREATE TABLE outbound_dispatches (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    dispatch_id TEXT NOT NULL CHECK (length(trim(dispatch_id)) > 0),
    document_id TEXT NOT NULL,
    revision_no INTEGER NOT NULL CHECK (revision_no >= 1),
    content_hash BLOB NOT NULL,
    channel TEXT NOT NULL CHECK (channel IN ('M365', 'Gmail', 'Smtp', 'Portal', 'Courier')),
    recipient TEXT NOT NULL CHECK (length(trim(recipient)) > 0),
    dispatched_at_ms INTEGER NOT NULL,
    dispatched_by_user_id TEXT NOT NULL,
    external_ref TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, dispatch_id),
    FOREIGN KEY (tenant_id, site_id, document_id)
        REFERENCES controlled_documents(tenant_id, site_id, document_id),
    FOREIGN KEY (tenant_id, dispatched_by_user_id) REFERENCES users(tenant_id, user_id)
);

-- Q1: pengiriman boleh saat Approved, Dispatched, atau Acknowledged dengan revisi dan hash sama.
CREATE TRIGGER trg_outbound_dispatches_check_document
BEFORE INSERT ON outbound_dispatches
WHEN NOT EXISTS (
    SELECT 1
    FROM controlled_documents d
    WHERE d.tenant_id = NEW.tenant_id
      AND d.site_id = NEW.site_id
      AND d.document_id = NEW.document_id
      AND d.state IN ('Approved', 'Dispatched', 'Acknowledged')
      AND d.revision_no = NEW.revision_no
      AND d.content_hash = NEW.content_hash
)
BEGIN
    SELECT RAISE(ABORT, 'pengiriman hanya boleh untuk dokumen Approved/Dispatched/Acknowledged dengan revisi dan hash cocok');
END;

CREATE TRIGGER trg_outbound_dispatches_no_update
BEFORE UPDATE ON outbound_dispatches
BEGIN
    SELECT RAISE(ABORT, 'outbound_dispatches bersifat append-only');
END;

CREATE TRIGGER trg_outbound_dispatches_no_delete
BEFORE DELETE ON outbound_dispatches
BEGIN
    SELECT RAISE(ABORT, 'outbound_dispatches bersifat append-only');
END;

CREATE TABLE dispatch_receipts (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    receipt_id TEXT NOT NULL CHECK (length(trim(receipt_id)) > 0),
    dispatch_id TEXT NOT NULL,
    receipt_vault_file_id TEXT NOT NULL,
    received_on_day INTEGER NOT NULL,
    recorded_by_user_id TEXT NOT NULL,
    note TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, receipt_id),
    FOREIGN KEY (tenant_id, site_id, dispatch_id)
        REFERENCES outbound_dispatches(tenant_id, site_id, dispatch_id),
    FOREIGN KEY (tenant_id, site_id, receipt_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id),
    FOREIGN KEY (tenant_id, recorded_by_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_dispatch_receipts_no_update
BEFORE UPDATE ON dispatch_receipts
BEGIN
    SELECT RAISE(ABORT, 'dispatch_receipts bersifat append-only');
END;

CREATE TRIGGER trg_dispatch_receipts_no_delete
BEFORE DELETE ON dispatch_receipts
BEGIN
    SELECT RAISE(ABORT, 'dispatch_receipts bersifat append-only');
END;

-- Trigger controlled_documents (dibuat setelah tabel nomor, pengiriman, dan tanda terima).
CREATE TRIGGER trg_controlled_documents_insert_draft
BEFORE INSERT ON controlled_documents
WHEN NEW.state != 'Draft'
  OR NEW.revision_no != 1
  OR NEW.official_number IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'dokumen baru harus Draft revisi 1 tanpa nomor resmi');
END;

CREATE TRIGGER trg_controlled_documents_rules
BEFORE UPDATE ON controlled_documents
BEGIN
    SELECT RAISE(ABORT, 'identitas controlled_documents tidak boleh diubah')
    WHERE NEW.tenant_id != OLD.tenant_id
       OR NEW.site_id != OLD.site_id
       OR NEW.document_id != OLD.document_id;

    SELECT RAISE(ABORT, 'transisi status controlled_documents tidak diizinkan')
    WHERE NEW.state != OLD.state
      AND NOT (
          (OLD.state = 'Draft' AND NEW.state = 'InReview')
          OR (OLD.state = 'InReview' AND NEW.state IN ('Approved', 'Draft'))
          OR (OLD.state = 'Approved' AND NEW.state = 'Dispatched')
          OR (OLD.state = 'Dispatched' AND NEW.state = 'Acknowledged')
      );

    -- Penolakan (InReview -> Draft) wajib menaikkan revision_no +1; transisi lain tidak boleh mengubahnya.
    SELECT RAISE(ABORT, 'penolakan dokumen wajib menaikkan revision_no sebesar 1')
    WHERE OLD.state = 'InReview' AND NEW.state = 'Draft'
      AND NEW.revision_no != OLD.revision_no + 1;

    SELECT RAISE(ABORT, 'revision_no hanya boleh naik saat dokumen ditolak')
    WHERE NOT (OLD.state = 'InReview' AND NEW.state = 'Draft')
      AND NEW.revision_no != OLD.revision_no;

    -- Pada perpindahan InReview -> Approved, isi dan identitas dokumen tidak boleh berubah.
    SELECT RAISE(ABORT, 'isi dan identitas dokumen tidak boleh diubah saat perpindahan InReview ke Approved')
    WHERE OLD.state = 'InReview' AND NEW.state = 'Approved'
      AND (
          NEW.title != OLD.title
          OR NEW.doc_series != OLD.doc_series
          OR NEW.content_hash IS NOT OLD.content_hash
          OR NEW.vault_file_id IS NOT OLD.vault_file_id
          OR NEW.provisional_number IS NOT OLD.provisional_number
      );

    -- Setelah Approved, isi, revisi, dan nomor terkunci; official_number boleh diisi
    -- satu kali dari NULL saat masih Approved bila cocok dengan document_number_issuances.
    SELECT RAISE(ABORT, 'dokumen yang sudah Approved terkunci')
    WHERE OLD.state IN ('Approved', 'Dispatched', 'Acknowledged')
      AND (
          NEW.title != OLD.title
          OR NEW.doc_series != OLD.doc_series
          OR NEW.revision_no != OLD.revision_no
          OR NEW.content_hash IS NOT OLD.content_hash
          OR NEW.vault_file_id IS NOT OLD.vault_file_id
          OR NEW.provisional_number IS NOT OLD.provisional_number
      );

    SELECT RAISE(ABORT, 'official_number tidak boleh diubah setelah terisi atau di luar status Approved')
    WHERE NEW.official_number IS NOT OLD.official_number
      AND NOT (
          OLD.state = 'Approved'
          AND NEW.state = 'Approved'
          AND OLD.official_number IS NULL
          AND NEW.official_number IS NOT NULL
      );

    SELECT RAISE(ABORT, 'official_number harus cocok dengan penerbitan Official')
    WHERE NEW.official_number IS NOT OLD.official_number
      AND NEW.official_number IS NOT NULL
      AND NOT EXISTS (
          SELECT 1
          FROM document_number_issuances i
          WHERE i.tenant_id = NEW.tenant_id
            AND i.site_id = NEW.site_id
            AND i.document_id = NEW.document_id
            AND i.number_kind = 'Official'
            AND i.formatted_number = NEW.official_number
      );

    -- Dispatched wajib punya catatan kirim; Acknowledged wajib punya tanda terima.
    SELECT RAISE(ABORT, 'status Dispatched wajib memiliki catatan pengiriman')
    WHERE OLD.state = 'Approved' AND NEW.state = 'Dispatched'
      AND NOT EXISTS (
          SELECT 1
          FROM outbound_dispatches d
          WHERE d.tenant_id = NEW.tenant_id
            AND d.site_id = NEW.site_id
            AND d.document_id = NEW.document_id
            AND d.revision_no = NEW.revision_no
            AND d.content_hash = NEW.content_hash
      );

    SELECT RAISE(ABORT, 'status Acknowledged wajib memiliki tanda terima pengiriman')
    WHERE OLD.state = 'Dispatched' AND NEW.state = 'Acknowledged'
      AND NOT EXISTS (
          SELECT 1
          FROM dispatch_receipts r
          JOIN outbound_dispatches d
            ON d.tenant_id = r.tenant_id
           AND d.site_id = r.site_id
           AND d.dispatch_id = r.dispatch_id
          WHERE r.tenant_id = NEW.tenant_id
            AND r.site_id = NEW.site_id
            AND d.document_id = NEW.document_id
            AND d.revision_no = NEW.revision_no
            AND d.content_hash = NEW.content_hash
      );
END;

CREATE TRIGGER trg_controlled_documents_no_delete
BEFORE DELETE ON controlled_documents
BEGIN
    SELECT RAISE(ABORT, 'controlled_documents tidak boleh dihapus atau ditimpa');
END;
