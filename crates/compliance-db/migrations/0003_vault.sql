-- 0003_vault: kompartemen per site, pemegang kunci, versi kunci, kunci terbungkus, vault file.
-- Catatan tunda M3:
--   - Tabel key_requests (permintaan akses perangkat baru ke pemegang kunci) ditunda ke M3.
--   - Aturan minimal dua pemegang kunci per kompartemen berlaku mulai M3.
--   - Trigger document_vault di bawah menolak file bila key_version bukan versi aktif
--     atau masih ada versi Pending; jalur sinkronisasi file lama dari perangkat offline
--     saat M3 perlu ditinjau agar tidak terblokir oleh trigger lokal ini.

CREATE TABLE vault_compartments (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    compartment_id TEXT NOT NULL CHECK (length(trim(compartment_id)) > 0),
    code TEXT NOT NULL CHECK (length(trim(code)) > 0),
    dedup_key_id TEXT NOT NULL CHECK (length(trim(dedup_key_id)) > 0),
    active_key_version INTEGER CHECK (active_key_version IS NULL OR active_key_version >= 1),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, compartment_id),
    UNIQUE (tenant_id, site_id, code),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id)
);

CREATE TABLE compartment_key_holders (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    compartment_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    assigned_at_ms INTEGER NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, compartment_id, user_id),
    FOREIGN KEY (tenant_id, site_id, compartment_id)
        REFERENCES vault_compartments(tenant_id, site_id, compartment_id),
    FOREIGN KEY (tenant_id, user_id) REFERENCES users(tenant_id, user_id)
);

-- DELETE pada compartment_key_holders tetap diizinkan (pencatatan pencabutan masuk PR-D),
-- tetapi UPDATE identitas dan INSERT OR REPLACE ditolak.
CREATE TRIGGER trg_compartment_key_holders_no_replace
BEFORE INSERT ON compartment_key_holders
WHEN EXISTS (
    SELECT 1
    FROM compartment_key_holders h
    WHERE h.tenant_id = NEW.tenant_id
      AND h.site_id = NEW.site_id
      AND h.compartment_id = NEW.compartment_id
      AND h.user_id = NEW.user_id
)
BEGIN
    SELECT RAISE(ABORT, 'compartment_key_holders tidak boleh ditimpa lewat REPLACE');
END;

CREATE TRIGGER trg_compartment_key_holders_immutable_identity
BEFORE UPDATE ON compartment_key_holders
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.compartment_id != OLD.compartment_id
  OR NEW.user_id != OLD.user_id
BEGIN
    SELECT RAISE(ABORT, 'identitas compartment_key_holders tidak boleh diubah');
END;

CREATE TABLE vault_key_versions (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    compartment_id TEXT NOT NULL,
    key_version INTEGER NOT NULL CHECK (key_version >= 1),
    cipher_algorithm_id TEXT NOT NULL CHECK (length(trim(cipher_algorithm_id)) > 0),
    status TEXT NOT NULL CHECK (status IN ('Pending', 'Active', 'Retired')),
    activated_at_ms INTEGER,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, compartment_id, key_version),
    FOREIGN KEY (tenant_id, site_id, compartment_id)
        REFERENCES vault_compartments(tenant_id, site_id, compartment_id)
);

-- Hanya boleh ada satu versi kunci berstatus Active per kompartemen.
CREATE UNIQUE INDEX idx_vault_key_versions_single_active
ON vault_key_versions (tenant_id, site_id, compartment_id)
WHERE status = 'Active';

CREATE TABLE vault_wrapped_keys (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    compartment_id TEXT NOT NULL,
    key_version INTEGER NOT NULL,
    wrapped_key_id TEXT NOT NULL CHECK (length(trim(wrapped_key_id)) > 0),
    recipient_kind TEXT NOT NULL CHECK (recipient_kind IN ('Device', 'RecoveryKit')),
    recipient_device_id TEXT,
    recovery_kit_id TEXT,
    wrap_algorithm_id TEXT NOT NULL CHECK (length(trim(wrap_algorithm_id)) > 0),
    wrapped_key BLOB NOT NULL,
    wrapped_by_user_id TEXT NOT NULL,
    signature_algorithm_id TEXT NOT NULL CHECK (length(trim(signature_algorithm_id)) > 0),
    signature BLOB NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    CHECK (
        (recipient_kind = 'Device' AND recipient_device_id IS NOT NULL AND recovery_kit_id IS NULL)
        OR (recipient_kind = 'RecoveryKit' AND recipient_device_id IS NULL AND recovery_kit_id IS NOT NULL)
    ),
    PRIMARY KEY (tenant_id, site_id, wrapped_key_id),
    FOREIGN KEY (tenant_id, site_id, compartment_id, key_version)
        REFERENCES vault_key_versions(tenant_id, site_id, compartment_id, key_version),
    FOREIGN KEY (tenant_id, recipient_device_id)
        REFERENCES device_keys(tenant_id, device_id),
    FOREIGN KEY (tenant_id, recovery_kit_id)
        REFERENCES recovery_kits(tenant_id, recovery_kit_id),
    FOREIGN KEY (tenant_id, wrapped_by_user_id)
        REFERENCES users(tenant_id, user_id)
);

CREATE UNIQUE INDEX idx_vault_wrapped_keys_device_unique
ON vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, recipient_device_id)
WHERE recipient_kind = 'Device';

CREATE UNIQUE INDEX idx_vault_wrapped_keys_recovery_unique
ON vault_wrapped_keys (tenant_id, site_id, compartment_id, key_version, recovery_kit_id)
WHERE recipient_kind = 'RecoveryKit';

CREATE TABLE document_vault (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    vault_file_id TEXT NOT NULL CHECK (length(trim(vault_file_id)) > 0),
    compartment_id TEXT NOT NULL,
    key_version INTEGER NOT NULL,
    dedup_hash BLOB NOT NULL,
    cipher_algorithm_id TEXT NOT NULL CHECK (length(trim(cipher_algorithm_id)) > 0),
    object_path TEXT NOT NULL CHECK (length(trim(object_path)) > 0),
    byte_size INTEGER NOT NULL CHECK (byte_size >= 0),
    uploaded_by_user_id TEXT NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, vault_file_id),
    UNIQUE (tenant_id, site_id, compartment_id, dedup_hash),
    FOREIGN KEY (tenant_id, site_id, compartment_id, key_version)
        REFERENCES vault_key_versions(tenant_id, site_id, compartment_id, key_version),
    FOREIGN KEY (tenant_id, uploaded_by_user_id)
        REFERENCES users(tenant_id, user_id)
);

-- Trigger vault_compartments: active_key_version tidak boleh langsung diisi saat INSERT,
-- dan saat UPDATE wajib merujuk versi berstatus Active yang sudah punya kunci terbungkus.
CREATE TRIGGER trg_vault_compartments_no_active_on_insert
BEFORE INSERT ON vault_compartments
WHEN NEW.active_key_version IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'active_key_version tidak boleh diisi sebelum kunci terbungkus ada');
END;

CREATE TRIGGER trg_vault_compartments_immutable_identity
BEFORE UPDATE ON vault_compartments
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.compartment_id != OLD.compartment_id
  OR NEW.dedup_key_id != OLD.dedup_key_id
BEGIN
    SELECT RAISE(ABORT, 'identitas atau dedup_key_id vault_compartments tidak boleh diubah');
END;

CREATE TRIGGER trg_vault_compartments_no_delete
BEFORE DELETE ON vault_compartments
BEGIN
    SELECT RAISE(ABORT, 'vault_compartments tidak boleh dihapus atau ditimpa');
END;

CREATE TRIGGER trg_vault_compartments_check_active_on_update
BEFORE UPDATE OF active_key_version ON vault_compartments
WHEN NEW.active_key_version IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'versi kunci belum Active')
    WHERE NOT EXISTS (
        SELECT 1
        FROM vault_key_versions v
        WHERE v.tenant_id = NEW.tenant_id
          AND v.site_id = NEW.site_id
          AND v.compartment_id = NEW.compartment_id
          AND v.key_version = NEW.active_key_version
          AND v.status = 'Active'
    );
    SELECT RAISE(ABORT, 'versi kunci belum memiliki kunci terbungkus untuk Recovery Kit aktif')
    WHERE NOT EXISTS (
        SELECT 1
        FROM vault_wrapped_keys w
        JOIN recovery_kits rk
          ON rk.tenant_id = w.tenant_id
         AND rk.recovery_kit_id = w.recovery_kit_id
        WHERE w.tenant_id = NEW.tenant_id
          AND w.site_id = NEW.site_id
          AND w.compartment_id = NEW.compartment_id
          AND w.key_version = NEW.active_key_version
          AND w.recipient_kind = 'RecoveryKit'
          AND rk.is_active = 1
    );
END;

-- Trigger vault_key_versions: harus mulai dari Pending, identitas & cipher_algorithm_id
-- tidak boleh diubah, tidak boleh dihapus/ditimpa, hanya boleh Pending->Active,
-- Active->Retired, atau Pending->Retired, dan Active wajib punya Recovery Kit aktif.
CREATE TRIGGER trg_vault_key_versions_insert_pending
BEFORE INSERT ON vault_key_versions
WHEN NEW.status != 'Pending'
BEGIN
    SELECT RAISE(ABORT, 'versi kunci baru harus berstatus Pending');
END;

CREATE TRIGGER trg_vault_key_versions_immutable_identity
BEFORE UPDATE ON vault_key_versions
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.compartment_id != OLD.compartment_id
  OR NEW.key_version != OLD.key_version
  OR NEW.cipher_algorithm_id != OLD.cipher_algorithm_id
  OR (OLD.activated_at_ms IS NOT NULL AND NEW.activated_at_ms IS NOT OLD.activated_at_ms)
BEGIN
    SELECT RAISE(ABORT, 'identitas, cipher_algorithm_id, atau activated_at_ms vault_key_versions tidak boleh diubah');
END;

CREATE TRIGGER trg_vault_key_versions_no_delete
BEFORE DELETE ON vault_key_versions
BEGIN
    SELECT RAISE(ABORT, 'vault_key_versions tidak boleh dihapus atau ditimpa');
END;

CREATE TRIGGER trg_vault_key_versions_status_transitions
BEFORE UPDATE OF status ON vault_key_versions
WHEN NEW.status != OLD.status
 AND NOT (
     (OLD.status = 'Pending' AND NEW.status IN ('Active', 'Retired'))
     OR (OLD.status = 'Active' AND NEW.status = 'Retired')
 )
BEGIN
    SELECT RAISE(ABORT, 'transisi status versi kunci tidak diizinkan');
END;

CREATE TRIGGER trg_vault_key_versions_require_wrapped_key
BEFORE UPDATE OF status ON vault_key_versions
WHEN NEW.status = 'Active'
 AND NOT EXISTS (
     SELECT 1
     FROM vault_wrapped_keys w
     JOIN recovery_kits rk
       ON rk.tenant_id = w.tenant_id
      AND rk.recovery_kit_id = w.recovery_kit_id
     WHERE w.tenant_id = NEW.tenant_id
       AND w.site_id = NEW.site_id
       AND w.compartment_id = NEW.compartment_id
       AND w.key_version = NEW.key_version
       AND w.recipient_kind = 'RecoveryKit'
       AND rk.is_active = 1
 )
BEGIN
    SELECT RAISE(ABORT, 'versi kunci belum memiliki kunci terbungkus untuk Recovery Kit aktif');
END;

-- Validasi & append-only pada vault_wrapped_keys.
CREATE TRIGGER trg_vault_wrapped_keys_check_insert
BEFORE INSERT ON vault_wrapped_keys
BEGIN
    SELECT RAISE(ABORT, 'pembungkus bukan pemegang kunci kompartemen')
    WHERE NOT EXISTS (
        SELECT 1
        FROM compartment_key_holders h
        WHERE h.tenant_id = NEW.tenant_id
          AND h.site_id = NEW.site_id
          AND h.compartment_id = NEW.compartment_id
          AND h.user_id = NEW.wrapped_by_user_id
    );
    SELECT RAISE(ABORT, 'perangkat penerima tercabut')
    WHERE NEW.recipient_kind = 'Device'
      AND EXISTS (
          SELECT 1
          FROM revoked_device_keys r
          WHERE r.tenant_id = NEW.tenant_id
            AND r.device_id = NEW.recipient_device_id
      );
    SELECT RAISE(ABORT, 'perangkat penerima nonaktif')
    WHERE NEW.recipient_kind = 'Device'
      AND NOT EXISTS (
          SELECT 1
          FROM device_keys d
          WHERE d.tenant_id = NEW.tenant_id
            AND d.device_id = NEW.recipient_device_id
            AND d.is_active = 1
      );
END;

CREATE TRIGGER trg_vault_wrapped_keys_no_update
BEFORE UPDATE ON vault_wrapped_keys
BEGIN
    SELECT RAISE(ABORT, 'vault_wrapped_keys bersifat append-only');
END;

CREATE TRIGGER trg_vault_wrapped_keys_no_delete
BEFORE DELETE ON vault_wrapped_keys
BEGIN
    SELECT RAISE(ABORT, 'vault_wrapped_keys bersifat append-only');
END;

CREATE TRIGGER trg_document_vault_check_key_version
BEFORE INSERT ON document_vault
BEGIN
    SELECT RAISE(ABORT, 'kompartemen memiliki versi kunci Pending')
    WHERE EXISTS (
        SELECT 1
        FROM vault_key_versions v
        WHERE v.tenant_id = NEW.tenant_id
          AND v.site_id = NEW.site_id
          AND v.compartment_id = NEW.compartment_id
          AND v.status = 'Pending'
    );
    SELECT RAISE(ABORT, 'key_version bukan versi aktif kompartemen')
    WHERE NOT EXISTS (
        SELECT 1
        FROM vault_compartments c
        JOIN vault_key_versions v
          ON v.tenant_id = c.tenant_id
         AND v.site_id = c.site_id
         AND v.compartment_id = c.compartment_id
         AND v.key_version = c.active_key_version
        WHERE c.tenant_id = NEW.tenant_id
          AND c.site_id = NEW.site_id
          AND c.compartment_id = NEW.compartment_id
          AND c.active_key_version = NEW.key_version
          AND v.status = 'Active'
    );
END;

CREATE TRIGGER trg_document_vault_no_update
BEFORE UPDATE ON document_vault
BEGIN
    SELECT RAISE(ABORT, 'document_vault bersifat append-only');
END;

CREATE TRIGGER trg_document_vault_no_delete
BEFORE DELETE ON document_vault
BEGIN
    SELECT RAISE(ABORT, 'document_vault bersifat append-only');
END;
