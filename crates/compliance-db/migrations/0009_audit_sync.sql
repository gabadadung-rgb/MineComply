-- 0009_audit_sync: audit_logs (append-only, rantai hash per perangkat),
-- sync_outbox, sync_cursors, dan sync_conflicts.
-- Catatan:
--   - site_id boleh NULL untuk kejadian tingkat perusahaan (tenant).
--   - Semua tabel memiliki FK langsung ke tenants(tenant_id) agar tenant_id tetap
--     tervalidasi walau site_id bernilai NULL.
--   - Keunikan dan rantai saat site_id NULL ditegakkan lewat partial unique index
--     dan perbandingan NULL-safe (`IS`).
--   - Panjang byte entry_hash dan signature tidak dikunci di DDL (K8).
--   - Penolakan perangkat tercabut pada audit_logs perlu ditinjau untuk sinkronisasi M3.

CREATE TABLE audit_logs (
    tenant_id TEXT NOT NULL,
    site_id TEXT,
    device_id TEXT NOT NULL,
    seq_no INTEGER NOT NULL CHECK (seq_no >= 1),
    entry_id TEXT NOT NULL CHECK (length(trim(entry_id)) > 0),
    actor_user_id TEXT NOT NULL,
    action TEXT NOT NULL CHECK (length(trim(action)) > 0),
    entity_type TEXT NOT NULL CHECK (length(trim(entity_type)) > 0),
    entity_id TEXT NOT NULL CHECK (length(trim(entity_id)) > 0),
    payload_cbor BLOB NOT NULL,
    prev_entry_hash BLOB,
    entry_hash BLOB NOT NULL,
    signature_algorithm_id TEXT NOT NULL CHECK (length(trim(signature_algorithm_id)) > 0),
    signature BLOB NOT NULL,
    recorded_at_ms INTEGER NOT NULL,
    origin_device_id TEXT NOT NULL,
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    CHECK ((seq_no = 1 AND prev_entry_hash IS NULL) OR (seq_no > 1 AND prev_entry_hash IS NOT NULL)),
    CHECK (origin_device_id = device_id),
    PRIMARY KEY (tenant_id, entry_id),
    FOREIGN KEY (tenant_id) REFERENCES tenants(tenant_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, actor_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, device_id) REFERENCES device_keys(tenant_id, device_id)
);

-- Keunikan seq_no tetap berlaku baik saat site_id terisi maupun NULL.
CREATE UNIQUE INDEX idx_audit_logs_seq_site
ON audit_logs (tenant_id, site_id, device_id, seq_no)
WHERE site_id IS NOT NULL;

CREATE UNIQUE INDEX idx_audit_logs_seq_tenant
ON audit_logs (tenant_id, device_id, seq_no)
WHERE site_id IS NULL;

CREATE TRIGGER trg_audit_logs_check_chain
BEFORE INSERT ON audit_logs
BEGIN
    SELECT RAISE(ABORT, 'perangkat tercabut tidak boleh mencatat audit_logs')
    WHERE EXISTS (
        SELECT 1
        FROM revoked_device_keys rv
        WHERE rv.tenant_id = NEW.tenant_id
          AND rv.device_id = NEW.device_id
    );

    -- Urutan rantai per (tenant_id, site_id [nullable], device_id) tidak boleh melompat.
    SELECT RAISE(ABORT, 'baris pertama rantai audit_logs harus seq_no = 1')
    WHERE NOT EXISTS (
        SELECT 1
        FROM audit_logs a
        WHERE a.tenant_id = NEW.tenant_id
          AND a.site_id IS NEW.site_id
          AND a.device_id = NEW.device_id
    )
      AND NEW.seq_no != 1;

    SELECT RAISE(ABORT, 'urutan seq_no audit_logs tidak boleh ganda atau melompat')
    WHERE EXISTS (
        SELECT 1
        FROM audit_logs a
        WHERE a.tenant_id = NEW.tenant_id
          AND a.site_id IS NEW.site_id
          AND a.device_id = NEW.device_id
    )
      AND NEW.seq_no != (
          SELECT MAX(a.seq_no) + 1
          FROM audit_logs a
          WHERE a.tenant_id = NEW.tenant_id
            AND a.site_id IS NEW.site_id
            AND a.device_id = NEW.device_id
      );

    SELECT RAISE(ABORT, 'prev_entry_hash harus sama dengan entry_hash baris sebelumnya')
    WHERE NEW.seq_no > 1
      AND NOT EXISTS (
          SELECT 1
          FROM audit_logs a
          WHERE a.tenant_id = NEW.tenant_id
            AND a.site_id IS NEW.site_id
            AND a.device_id = NEW.device_id
            AND a.seq_no = NEW.seq_no - 1
            AND a.entry_hash = NEW.prev_entry_hash
      );
END;

CREATE TRIGGER trg_audit_logs_no_update
BEFORE UPDATE ON audit_logs
BEGIN
    SELECT RAISE(ABORT, 'audit_logs bersifat append-only');
END;

CREATE TRIGGER trg_audit_logs_no_delete
BEFORE DELETE ON audit_logs
BEGIN
    SELECT RAISE(ABORT, 'audit_logs bersifat append-only');
END;

CREATE TABLE sync_outbox (
    tenant_id TEXT NOT NULL,
    site_id TEXT,
    op_id TEXT NOT NULL CHECK (length(trim(op_id)) > 0),
    device_id TEXT NOT NULL,
    entity_type TEXT NOT NULL CHECK (length(trim(entity_type)) > 0),
    entity_id TEXT NOT NULL CHECK (length(trim(entity_id)) > 0),
    operation TEXT NOT NULL CHECK (length(trim(operation)) > 0),
    base_version INTEGER CHECK (base_version IS NULL OR base_version >= 0),
    payload_cbor BLOB NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('Pending', 'InFlight', 'Acked', 'Quarantined', 'Conflict')),
    attempt_count INTEGER NOT NULL DEFAULT 0 CHECK (attempt_count >= 0),
    last_error TEXT,
    acked_at_ms INTEGER,
    origin_device_id TEXT NOT NULL,
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (state != 'Acked' OR acked_at_ms IS NOT NULL),
    CHECK (origin_device_id = device_id),
    PRIMARY KEY (tenant_id, op_id),
    FOREIGN KEY (tenant_id) REFERENCES tenants(tenant_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, device_id) REFERENCES device_keys(tenant_id, device_id)
);

CREATE TRIGGER trg_sync_outbox_insert_pending
BEFORE INSERT ON sync_outbox
WHEN NEW.state != 'Pending'
  OR NEW.attempt_count != 0
  OR NEW.acked_at_ms IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'mutasi sync_outbox baru harus berstatus Pending dengan attempt_count = 0');
END;

CREATE TRIGGER trg_sync_outbox_rules
BEFORE UPDATE ON sync_outbox
BEGIN
    SELECT RAISE(ABORT, 'isi mutasi sync_outbox tidak boleh diubah setelah dicatat')
    WHERE NEW.tenant_id != OLD.tenant_id
       OR NEW.site_id IS NOT OLD.site_id
       OR NEW.op_id != OLD.op_id
       OR NEW.device_id != OLD.device_id
       OR NEW.entity_type != OLD.entity_type
       OR NEW.entity_id != OLD.entity_id
       OR NEW.operation != OLD.operation
       OR NEW.base_version IS NOT OLD.base_version
       OR NEW.payload_cbor != OLD.payload_cbor
       OR NEW.origin_device_id != OLD.origin_device_id;

    SELECT RAISE(ABORT, 'transisi status sync_outbox tidak diizinkan')
    WHERE NEW.state != OLD.state
      AND NOT (
          (OLD.state = 'Pending' AND NEW.state IN ('InFlight', 'Quarantined', 'Conflict'))
          OR (OLD.state = 'InFlight' AND NEW.state IN ('Pending', 'Acked', 'Quarantined', 'Conflict'))
          OR (OLD.state = 'Conflict' AND NEW.state IN ('Acked', 'Quarantined'))
      );

    SELECT RAISE(ABORT, 'attempt_count tidak boleh turun')
    WHERE NEW.attempt_count < OLD.attempt_count;

    SELECT RAISE(ABORT, 'acked_at_ms hanya boleh diisi saat menuju Acked')
    WHERE NEW.acked_at_ms IS NOT OLD.acked_at_ms
      AND NOT (OLD.state != 'Acked' AND NEW.state = 'Acked' AND OLD.acked_at_ms IS NULL);

    SELECT RAISE(ABORT, 'mutasi sync_outbox yang sudah Acked atau Quarantined terkunci')
    WHERE OLD.state IN ('Acked', 'Quarantined')
      AND (
          NEW.state != OLD.state
          OR NEW.attempt_count != OLD.attempt_count
          OR NEW.last_error IS NOT OLD.last_error
          OR NEW.acked_at_ms IS NOT OLD.acked_at_ms
      );
END;

CREATE TRIGGER trg_sync_outbox_no_delete
BEFORE DELETE ON sync_outbox
BEGIN
    SELECT RAISE(ABORT, 'sync_outbox tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE sync_cursors (
    tenant_id TEXT NOT NULL,
    cursor_id TEXT NOT NULL CHECK (length(trim(cursor_id)) > 0),
    site_id TEXT,
    peer_id TEXT NOT NULL CHECK (length(trim(peer_id)) > 0),
    direction TEXT NOT NULL CHECK (direction IN ('Push', 'Pull')),
    last_hlc TEXT NOT NULL CHECK (length(trim(last_hlc)) > 0),
    last_seq_no INTEGER NOT NULL DEFAULT 0 CHECK (last_seq_no >= 0),
    synced_at_ms INTEGER NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, cursor_id),
    FOREIGN KEY (tenant_id) REFERENCES tenants(tenant_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id)
);

CREATE UNIQUE INDEX idx_sync_cursors_site
ON sync_cursors (tenant_id, site_id, peer_id, direction)
WHERE site_id IS NOT NULL;

CREATE UNIQUE INDEX idx_sync_cursors_tenant
ON sync_cursors (tenant_id, peer_id, direction)
WHERE site_id IS NULL;

CREATE TRIGGER trg_sync_cursors_rules
BEFORE UPDATE ON sync_cursors
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.cursor_id != OLD.cursor_id
  OR NEW.site_id IS NOT OLD.site_id
  OR NEW.peer_id != OLD.peer_id
  OR NEW.direction != OLD.direction
  OR NEW.last_seq_no < OLD.last_seq_no
BEGIN
    SELECT RAISE(ABORT, 'identitas sync_cursors terkunci dan last_seq_no tidak boleh mundur');
END;

CREATE TRIGGER trg_sync_cursors_no_delete
BEFORE DELETE ON sync_cursors
BEGIN
    SELECT RAISE(ABORT, 'sync_cursors tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE sync_conflicts (
    tenant_id TEXT NOT NULL,
    conflict_id TEXT NOT NULL CHECK (length(trim(conflict_id)) > 0),
    site_id TEXT,
    op_id TEXT,
    entity_type TEXT NOT NULL CHECK (length(trim(entity_type)) > 0),
    entity_id TEXT NOT NULL CHECK (length(trim(entity_id)) > 0),
    local_version INTEGER,
    remote_version INTEGER,
    local_payload_cbor BLOB NOT NULL,
    remote_payload_cbor BLOB NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('Open', 'Resolved', 'Quarantined')),
    resolved_by_user_id TEXT,
    resolved_at_ms INTEGER,
    resolution_note TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (state != 'Resolved' OR (resolved_by_user_id IS NOT NULL AND resolved_at_ms IS NOT NULL)),
    CHECK (state = 'Resolved' OR (resolved_by_user_id IS NULL AND resolved_at_ms IS NULL)),
    PRIMARY KEY (tenant_id, conflict_id),
    FOREIGN KEY (tenant_id) REFERENCES tenants(tenant_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, op_id) REFERENCES sync_outbox(tenant_id, op_id),
    FOREIGN KEY (tenant_id, resolved_by_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_sync_conflicts_insert_check
BEFORE INSERT ON sync_conflicts
BEGIN
    SELECT RAISE(ABORT, 'konflik baru harus berstatus Open tanpa penyelesaian')
    WHERE NEW.state != 'Open'
       OR NEW.resolved_by_user_id IS NOT NULL
       OR NEW.resolved_at_ms IS NOT NULL;

    -- Pastikan site_id konflik sama dengan site_id pada sync_outbox (termasuk NULL).
    SELECT RAISE(ABORT, 'site_id sync_conflicts harus cocok dengan site_id sync_outbox')
    WHERE NEW.op_id IS NOT NULL
      AND NOT EXISTS (
          SELECT 1
          FROM sync_outbox o
          WHERE o.tenant_id = NEW.tenant_id
            AND o.op_id = NEW.op_id
            AND o.site_id IS NEW.site_id
      );
END;

CREATE TRIGGER trg_sync_conflicts_rules
BEFORE UPDATE ON sync_conflicts
BEGIN
    SELECT RAISE(ABORT, 'isi konflik sync_conflicts tidak boleh diubah setelah dicatat')
    WHERE NEW.tenant_id != OLD.tenant_id
       OR NEW.conflict_id != OLD.conflict_id
       OR NEW.site_id IS NOT OLD.site_id
       OR NEW.op_id IS NOT OLD.op_id
       OR NEW.entity_type != OLD.entity_type
       OR NEW.entity_id != OLD.entity_id
       OR NEW.local_version IS NOT OLD.local_version
       OR NEW.remote_version IS NOT OLD.remote_version
       OR NEW.local_payload_cbor != OLD.local_payload_cbor
       OR NEW.remote_payload_cbor != OLD.remote_payload_cbor
       OR NEW.origin_device_id != OLD.origin_device_id;

    SELECT RAISE(ABORT, 'transisi status sync_conflicts tidak diizinkan')
    WHERE NEW.state != OLD.state
      AND NOT (OLD.state = 'Open' AND NEW.state IN ('Resolved', 'Quarantined'));

    SELECT RAISE(ABORT, 'kolom penyelesaian hanya boleh berubah saat menuju Resolved')
    WHERE (
        NEW.resolved_by_user_id IS NOT OLD.resolved_by_user_id
        OR NEW.resolved_at_ms IS NOT OLD.resolved_at_ms
        OR NEW.resolution_note IS NOT OLD.resolution_note
    )
      AND NOT (OLD.state = 'Open' AND NEW.state = 'Resolved');
END;

CREATE TRIGGER trg_sync_conflicts_no_delete
BEFORE DELETE ON sync_conflicts
BEGIN
    SELECT RAISE(ABORT, 'sync_conflicts tidak boleh dihapus atau ditimpa');
END;
