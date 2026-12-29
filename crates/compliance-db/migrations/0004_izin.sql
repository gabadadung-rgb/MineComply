-- 0004_izin: izin dimiliki, FTS5, diktum kewajiban, siklus monitoring,
-- riwayat pengajuan (append-only), dan log progres (append-only).
-- Catatan:
--   - Status Expired dan BelumBerlaku dihitung di kode dari tanggal & zona waktu site.
--   - Tidak ada kolom REAL/desimal untuk angka legal; semua integer berskala.
--   - permit_dependencies dibuat di 0005_dokumen.sql (setelah permit_applications ada).
--   - audit_findings dibuat di 0008_k2a.sql (setelah expedited_works ada).
--   - Keputusan sebelum M1: cara mengoreksi salah ketik pada izin yang sudah Active.

CREATE TABLE permits (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    permit_id TEXT NOT NULL CHECK (length(trim(permit_id)) > 0),
    permit_number TEXT NOT NULL CHECK (length(trim(permit_number)) > 0),
    category_code TEXT NOT NULL CHECK (length(trim(category_code)) > 0),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    state TEXT NOT NULL CHECK (state IN ('Draft', 'Active', 'Revoked', 'Replaced')),
    valid_from_day INTEGER NOT NULL,
    valid_until_day INTEGER,
    replaces_permit_id TEXT,
    source_vault_file_id TEXT,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (valid_until_day IS NULL OR valid_until_day >= valid_from_day),
    PRIMARY KEY (tenant_id, site_id, permit_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, site_id, replaces_permit_id)
        REFERENCES permits(tenant_id, site_id, permit_id),
    FOREIGN KEY (tenant_id, site_id, source_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id)
);

CREATE TRIGGER trg_permits_insert_draft
BEFORE INSERT ON permits
WHEN NEW.state != 'Draft'
BEGIN
    SELECT RAISE(ABORT, 'izin baru harus berstatus Draft');
END;

CREATE TRIGGER trg_permits_immutable_identity
BEFORE UPDATE ON permits
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.permit_id != OLD.permit_id
BEGIN
    SELECT RAISE(ABORT, 'identitas permits tidak boleh diubah');
END;

CREATE TRIGGER trg_permits_state_transitions
BEFORE UPDATE OF state ON permits
WHEN NEW.state != OLD.state
 AND NOT (
     (OLD.state = 'Draft' AND NEW.state = 'Active')
     OR (OLD.state = 'Active' AND NEW.state IN ('Revoked', 'Replaced'))
 )
BEGIN
    SELECT RAISE(ABORT, 'transisi status permits tidak diizinkan');
END;

CREATE TRIGGER trg_permits_lock_after_draft
BEFORE UPDATE ON permits
WHEN (
    OLD.state != 'Draft'
    AND (
        NEW.permit_number != OLD.permit_number
        OR NEW.category_code != OLD.category_code
        OR NEW.title != OLD.title
        OR NEW.valid_from_day != OLD.valid_from_day
        OR NEW.valid_until_day IS NOT OLD.valid_until_day
        OR NEW.replaces_permit_id IS NOT OLD.replaces_permit_id
        OR (OLD.source_vault_file_id IS NOT NULL AND NEW.source_vault_file_id IS NOT OLD.source_vault_file_id)
    )
) OR (
    OLD.state = 'Draft' AND NEW.state = 'Active'
    AND (
        NEW.permit_number != OLD.permit_number
        OR NEW.category_code != OLD.category_code
        OR NEW.title != OLD.title
        OR NEW.valid_from_day != OLD.valid_from_day
        OR NEW.valid_until_day IS NOT OLD.valid_until_day
        OR NEW.replaces_permit_id IS NOT OLD.replaces_permit_id
        OR NEW.source_vault_file_id IS NOT OLD.source_vault_file_id
    )
)
BEGIN
    SELECT RAISE(ABORT, 'kolom masa berlaku, nomor, judul, kategori, dan sumber izin terkunci saat aktivasi atau setelah keluar dari Draft');
END;

CREATE TRIGGER trg_permits_no_delete
BEFORE DELETE ON permits
BEGIN
    SELECT RAISE(ABORT, 'permits tidak boleh dihapus atau ditimpa');
END;

CREATE VIRTUAL TABLE permits_fts USING fts5(
    tenant_id UNINDEXED,
    site_id UNINDEXED,
    permit_id UNINDEXED,
    permit_number,
    title,
    category_code
);

CREATE TABLE permit_obligations (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    obligation_id TEXT NOT NULL CHECK (length(trim(obligation_id)) > 0),
    permit_id TEXT NOT NULL,
    clause_ref TEXT NOT NULL CHECK (length(trim(clause_ref)) > 0),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    pic_user_id TEXT NOT NULL,
    mode TEXT NOT NULL CHECK (mode IN ('OneTime', 'Recurring', 'CumulativeTarget')),
    weight INTEGER NOT NULL DEFAULT 0 CHECK (weight >= 0),
    legal_basis_refs_json TEXT NOT NULL DEFAULT '[]',
    target_ha_e4 INTEGER CHECK (target_ha_e4 IS NULL OR target_ha_e4 >= 0),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    metadata_json TEXT NOT NULL DEFAULT '{}',
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, obligation_id),
    FOREIGN KEY (tenant_id, site_id, permit_id)
        REFERENCES permits(tenant_id, site_id, permit_id),
    FOREIGN KEY (tenant_id, pic_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_permit_obligations_immutable_identity
BEFORE UPDATE ON permit_obligations
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.obligation_id != OLD.obligation_id
  OR NEW.permit_id != OLD.permit_id
  OR NEW.clause_ref != OLD.clause_ref
  OR NEW.mode != OLD.mode
BEGIN
    SELECT RAISE(ABORT, 'identitas, klausul, atau mode permit_obligations tidak boleh diubah');
END;

CREATE TRIGGER trg_permit_obligations_no_delete
BEFORE DELETE ON permit_obligations
BEGIN
    SELECT RAISE(ABORT, 'permit_obligations tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE obligation_cycles (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    cycle_id TEXT NOT NULL CHECK (length(trim(cycle_id)) > 0),
    obligation_id TEXT NOT NULL,
    pic_user_id TEXT NOT NULL,
    verifier_user_id TEXT,
    state TEXT NOT NULL CHECK (state IN ('Open', 'Submitted', 'Verified')),
    submission_round INTEGER NOT NULL DEFAULT 1 CHECK (submission_round >= 1),
    due_day INTEGER NOT NULL,
    submitted_on_day INTEGER,
    estimated_amount INTEGER CHECK (estimated_amount IS NULL OR estimated_amount >= 0),
    paid_amount INTEGER CHECK (paid_amount IS NULL OR paid_amount >= 0),
    currency TEXT,
    billing_code_ntpn TEXT,
    instrument_expiry_day INTEGER,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (verifier_user_id IS NULL OR verifier_user_id != pic_user_id),
    CHECK (
        (state = 'Open' AND submitted_on_day IS NULL)
        OR (state IN ('Submitted', 'Verified') AND submitted_on_day IS NOT NULL)
    ),
    CHECK (state != 'Verified' OR verifier_user_id IS NOT NULL),
    PRIMARY KEY (tenant_id, site_id, cycle_id),
    UNIQUE (tenant_id, site_id, obligation_id, cycle_id),
    FOREIGN KEY (tenant_id, site_id, obligation_id)
        REFERENCES permit_obligations(tenant_id, site_id, obligation_id),
    FOREIGN KEY (tenant_id, pic_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, verifier_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TABLE obligation_cycle_submissions (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    submission_id TEXT NOT NULL CHECK (length(trim(submission_id)) > 0),
    cycle_id TEXT NOT NULL,
    submission_round INTEGER NOT NULL CHECK (submission_round >= 1),
    submitted_by_user_id TEXT NOT NULL,
    submitted_on_day INTEGER NOT NULL,
    evidence_vault_file_id TEXT,
    note TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, submission_id),
    FOREIGN KEY (tenant_id, site_id, cycle_id)
        REFERENCES obligation_cycles(tenant_id, site_id, cycle_id),
    FOREIGN KEY (tenant_id, submitted_by_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, site_id, evidence_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id)
);

CREATE TRIGGER trg_obligation_cycles_insert_open
BEFORE INSERT ON obligation_cycles
WHEN NEW.state != 'Open'
  OR NEW.submission_round != 1
  OR NEW.verifier_user_id IS NOT NULL
  OR NEW.submitted_on_day IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'siklus baru harus berstatus Open pada putaran 1 tanpa pengajuan/verifikator');
END;

CREATE TRIGGER trg_obligation_cycles_immutable_identity
BEFORE UPDATE ON obligation_cycles
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.cycle_id != OLD.cycle_id
  OR NEW.obligation_id != OLD.obligation_id
BEGIN
    SELECT RAISE(ABORT, 'identitas obligation_cycles tidak boleh diubah');
END;

CREATE TRIGGER trg_obligation_cycles_state_transitions
BEFORE UPDATE ON obligation_cycles
BEGIN
    SELECT RAISE(ABORT, 'transisi status obligation_cycles tidak diizinkan')
    WHERE NEW.state != OLD.state
      AND NOT (
          (OLD.state = 'Open' AND NEW.state = 'Submitted')
          OR (OLD.state = 'Submitted' AND NEW.state IN ('Verified', 'Open'))
      );

    -- Putaran pengajuan hanya naik +1 saat dikembalikan Submitted -> Open.
    SELECT RAISE(ABORT, 'submission_round hanya boleh naik 1 saat dikembalikan ke Open')
    WHERE OLD.state = 'Submitted' AND NEW.state = 'Open'
      AND NEW.submission_round != OLD.submission_round + 1;

    SELECT RAISE(ABORT, 'submission_round tidak boleh berubah selain saat dikembalikan ke Open')
    WHERE NOT (OLD.state = 'Submitted' AND NEW.state = 'Open')
      AND NEW.submission_round != OLD.submission_round;

    -- Transisi Open -> Submitted wajib memiliki pengajuan BARU untuk putaran berjalan.
    SELECT RAISE(ABORT, 'siklus belum memiliki catatan pengajuan untuk putaran ini')
    WHERE OLD.state = 'Open' AND NEW.state = 'Submitted'
      AND NOT EXISTS (
          SELECT 1
          FROM obligation_cycle_submissions s
          WHERE s.tenant_id = NEW.tenant_id
            AND s.site_id = NEW.site_id
            AND s.cycle_id = NEW.cycle_id
            AND s.submission_round = OLD.submission_round
      );

    -- Open -> Submitted: submitted_on_day harus cocok dengan catatan pengajuan putaran berjalan.
    SELECT RAISE(ABORT, 'submitted_on_day harus cocok dengan catatan pengajuan putaran ini')
    WHERE OLD.state = 'Open' AND NEW.state = 'Submitted'
      AND NOT EXISTS (
          SELECT 1
          FROM obligation_cycle_submissions s
          WHERE s.tenant_id = NEW.tenant_id
            AND s.site_id = NEW.site_id
            AND s.cycle_id = NEW.cycle_id
            AND s.submission_round = OLD.submission_round
            AND s.submitted_on_day = NEW.submitted_on_day
      );

    -- Setelah ada pengajuan pertama, pic_user_id dan due_day terkunci (termasuk saat kembali ke Open).
    SELECT RAISE(ABORT, 'pic_user_id dan due_day terkunci setelah ada pengajuan')
    WHERE (NEW.pic_user_id != OLD.pic_user_id OR NEW.due_day != OLD.due_day)
      AND EXISTS (
          SELECT 1
          FROM obligation_cycle_submissions s
          WHERE s.tenant_id = OLD.tenant_id
            AND s.site_id = OLD.site_id
            AND s.cycle_id = OLD.cycle_id
      );

    -- Selama Submitted atau Verified, submitted_on_day tidak boleh diubah.
    SELECT RAISE(ABORT, 'submitted_on_day terkunci selama status Submitted atau Verified')
    WHERE OLD.state IN ('Submitted', 'Verified')
      AND NEW.state IN ('Submitted', 'Verified')
      AND NEW.submitted_on_day IS NOT OLD.submitted_on_day;

    -- SoD: verifikator tidak boleh sama dengan PIC atau pengaju mana pun (termasuk putaran lama).
    SELECT RAISE(ABORT, 'verifikator tidak boleh sama dengan pengaju siklus')
    WHERE NEW.verifier_user_id IS NOT NULL
      AND EXISTS (
          SELECT 1
          FROM obligation_cycle_submissions s
          WHERE s.tenant_id = NEW.tenant_id
            AND s.site_id = NEW.site_id
            AND s.cycle_id = NEW.cycle_id
            AND s.submitted_by_user_id = NEW.verifier_user_id
      );

    -- Saat menuju atau sudah Verified, kolom finansial/jaminan terkunci (Q2).
    SELECT RAISE(ABORT, 'kolom finansial terkunci saat menuju atau sudah Verified')
    WHERE (OLD.state = 'Verified' OR NEW.state = 'Verified')
      AND (
          NEW.estimated_amount IS NOT OLD.estimated_amount
          OR NEW.paid_amount IS NOT OLD.paid_amount
          OR NEW.currency IS NOT OLD.currency
          OR NEW.billing_code_ntpn IS NOT OLD.billing_code_ntpn
          OR NEW.instrument_expiry_day IS NOT OLD.instrument_expiry_day
      );

    -- Saat sudah Verified, semua data inti juga terkunci.
    SELECT RAISE(ABORT, 'siklus yang sudah Verified terkunci')
    WHERE OLD.state = 'Verified'
      AND (
          NEW.pic_user_id != OLD.pic_user_id
          OR NEW.verifier_user_id IS NOT OLD.verifier_user_id
          OR NEW.due_day != OLD.due_day
          OR NEW.submitted_on_day IS NOT OLD.submitted_on_day
      );
END;

CREATE TRIGGER trg_obligation_cycles_no_delete
BEFORE DELETE ON obligation_cycles
BEGIN
    SELECT RAISE(ABORT, 'obligation_cycles tidak boleh dihapus atau ditimpa');
END;

CREATE TRIGGER trg_obligation_cycle_submissions_check_insert
BEFORE INSERT ON obligation_cycle_submissions
BEGIN
    SELECT RAISE(ABORT, 'pengajuan hanya boleh ditambahkan saat siklus Open pada putaran berjalan')
    WHERE NOT EXISTS (
        SELECT 1
        FROM obligation_cycles c
        WHERE c.tenant_id = NEW.tenant_id
          AND c.site_id = NEW.site_id
          AND c.cycle_id = NEW.cycle_id
          AND c.state = 'Open'
          AND c.submission_round = NEW.submission_round
    );

    SELECT RAISE(ABORT, 'pengaju tidak boleh sama dengan verifikator siklus')
    WHERE EXISTS (
        SELECT 1
        FROM obligation_cycles c
        WHERE c.tenant_id = NEW.tenant_id
          AND c.site_id = NEW.site_id
          AND c.cycle_id = NEW.cycle_id
          AND c.verifier_user_id = NEW.submitted_by_user_id
    );
END;

CREATE TRIGGER trg_obligation_cycle_submissions_no_update
BEFORE UPDATE ON obligation_cycle_submissions
BEGIN
    SELECT RAISE(ABORT, 'obligation_cycle_submissions bersifat append-only');
END;

CREATE TRIGGER trg_obligation_cycle_submissions_no_delete
BEFORE DELETE ON obligation_cycle_submissions
BEGIN
    SELECT RAISE(ABORT, 'obligation_cycle_submissions bersifat append-only');
END;

CREATE TABLE obligation_progress_logs (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    progress_log_id TEXT NOT NULL CHECK (length(trim(progress_log_id)) > 0),
    obligation_id TEXT NOT NULL,
    cycle_id TEXT,
    recorded_on_day INTEGER NOT NULL,
    progress_bps INTEGER NOT NULL CHECK (progress_bps BETWEEN 0 AND 10000),
    realized_ha_e4 INTEGER CHECK (realized_ha_e4 IS NULL OR realized_ha_e4 >= 0),
    geom_wkb BLOB,
    evidence_vault_file_id TEXT,
    recorded_by_user_id TEXT NOT NULL,
    note TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, progress_log_id),
    FOREIGN KEY (tenant_id, site_id, obligation_id)
        REFERENCES permit_obligations(tenant_id, site_id, obligation_id),
    FOREIGN KEY (tenant_id, site_id, obligation_id, cycle_id)
        REFERENCES obligation_cycles(tenant_id, site_id, obligation_id, cycle_id),
    FOREIGN KEY (tenant_id, site_id, evidence_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id),
    FOREIGN KEY (tenant_id, recorded_by_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_obligation_progress_logs_no_update
BEFORE UPDATE ON obligation_progress_logs
BEGIN
    SELECT RAISE(ABORT, 'obligation_progress_logs bersifat append-only');
END;

CREATE TRIGGER trg_obligation_progress_logs_no_delete
BEFORE DELETE ON obligation_progress_logs
BEGIN
    SELECT RAISE(ABORT, 'obligation_progress_logs bersifat append-only');
END;
