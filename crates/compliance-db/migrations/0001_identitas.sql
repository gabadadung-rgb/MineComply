-- 0001_identitas: tenant, site, pengguna, perangkat, pemulihan, pencabutan.
-- Catatan bootstrap: origin_device_id tidak diberi FK ke device_keys agar
-- tenant dan perangkat pertama dapat dibuat dalam satu transaksi awal.
-- Panjang byte kunci tidak dikunci di DDL (validasi di kode per algorithm_id, K8).

CREATE TABLE tenants (
    tenant_id TEXT PRIMARY KEY CHECK (length(trim(tenant_id)) > 0),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    entitlements_json TEXT NOT NULL DEFAULT '{}',
    cell_endpoint_url TEXT,
    expedited_deadline_days INTEGER NOT NULL DEFAULT 7 CHECK (expedited_deadline_days > 0),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1)
);

CREATE TRIGGER trg_tenants_immutable_identity
BEFORE UPDATE ON tenants
WHEN NEW.tenant_id != OLD.tenant_id
BEGIN
    SELECT RAISE(ABORT, 'identitas tenants tidak boleh diubah');
END;

CREATE TRIGGER trg_tenants_no_delete
BEFORE DELETE ON tenants
BEGIN
    SELECT RAISE(ABORT, 'tenants tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE sites (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL CHECK (length(trim(site_id)) > 0),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    timezone TEXT NOT NULL CHECK (timezone IN ('Wib', 'Wita', 'Wit')),
    geom_wkb BLOB,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id),
    FOREIGN KEY (tenant_id) REFERENCES tenants(tenant_id)
);

CREATE TRIGGER trg_sites_immutable_identity
BEFORE UPDATE ON sites
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.timezone != OLD.timezone
BEGIN
    SELECT RAISE(ABORT, 'identitas atau timezone sites tidak boleh diubah');
END;

CREATE TRIGGER trg_sites_no_delete
BEFORE DELETE ON sites
BEGIN
    SELECT RAISE(ABORT, 'sites tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE users (
    tenant_id TEXT NOT NULL,
    user_id TEXT NOT NULL CHECK (length(trim(user_id)) > 0),
    display_name TEXT NOT NULL CHECK (length(trim(display_name)) > 0),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    is_external_guest INTEGER NOT NULL DEFAULT 0 CHECK (is_external_guest IN (0, 1)),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, user_id),
    FOREIGN KEY (tenant_id) REFERENCES tenants(tenant_id)
);

CREATE TRIGGER trg_users_immutable_identity
BEFORE UPDATE ON users
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.user_id != OLD.user_id
BEGIN
    SELECT RAISE(ABORT, 'identitas users tidak boleh diubah');
END;

CREATE TRIGGER trg_users_no_delete
BEFORE DELETE ON users
BEGIN
    SELECT RAISE(ABORT, 'users tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE device_keys (
    tenant_id TEXT NOT NULL,
    device_id TEXT NOT NULL CHECK (length(trim(device_id)) > 0),
    user_id TEXT NOT NULL,
    label TEXT NOT NULL CHECK (length(trim(label)) > 0),
    signing_algorithm_id TEXT NOT NULL CHECK (length(trim(signing_algorithm_id)) > 0),
    signing_public_key BLOB NOT NULL,
    kem_algorithm_id TEXT NOT NULL CHECK (length(trim(kem_algorithm_id)) > 0),
    kem_public_key BLOB NOT NULL,
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, device_id),
    UNIQUE (tenant_id, user_id, device_id),
    FOREIGN KEY (tenant_id, user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_device_keys_immutable_identity
BEFORE UPDATE ON device_keys
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.device_id != OLD.device_id
  OR NEW.user_id != OLD.user_id
  OR NEW.signing_algorithm_id != OLD.signing_algorithm_id
  OR NEW.signing_public_key != OLD.signing_public_key
  OR NEW.kem_algorithm_id != OLD.kem_algorithm_id
  OR NEW.kem_public_key != OLD.kem_public_key
BEGIN
    SELECT RAISE(ABORT, 'identitas, pemilik, algorithm_id, atau kunci publik device_keys tidak boleh diubah');
END;

CREATE TRIGGER trg_device_keys_no_delete
BEFORE DELETE ON device_keys
BEGIN
    SELECT RAISE(ABORT, 'device_keys tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE recovery_kits (
    tenant_id TEXT NOT NULL,
    recovery_kit_id TEXT NOT NULL CHECK (length(trim(recovery_kit_id)) > 0),
    label TEXT NOT NULL CHECK (length(trim(label)) > 0),
    kem_algorithm_id TEXT NOT NULL CHECK (length(trim(kem_algorithm_id)) > 0),
    kem_public_key BLOB NOT NULL,
    created_by_user_id TEXT NOT NULL,
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, recovery_kit_id),
    FOREIGN KEY (tenant_id) REFERENCES tenants(tenant_id),
    FOREIGN KEY (tenant_id, created_by_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_recovery_kits_immutable_identity
BEFORE UPDATE ON recovery_kits
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.recovery_kit_id != OLD.recovery_kit_id
  OR NEW.kem_algorithm_id != OLD.kem_algorithm_id
  OR NEW.kem_public_key != OLD.kem_public_key
  OR NEW.created_by_user_id != OLD.created_by_user_id
BEGIN
    SELECT RAISE(ABORT, 'identitas, pemilik, algorithm_id, atau kunci publik recovery_kits tidak boleh diubah');
END;

CREATE TRIGGER trg_recovery_kits_no_delete
BEFORE DELETE ON recovery_kits
BEGIN
    SELECT RAISE(ABORT, 'recovery_kits tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE revoked_device_keys (
    tenant_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    revoked_by_user_id TEXT NOT NULL,
    revoked_at_ms INTEGER NOT NULL,
    reason TEXT NOT NULL CHECK (length(trim(reason)) > 0),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, device_id),
    FOREIGN KEY (tenant_id, device_id) REFERENCES device_keys(tenant_id, device_id),
    FOREIGN KEY (tenant_id, revoked_by_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_revoked_device_keys_no_update
BEFORE UPDATE ON revoked_device_keys
BEGIN
    SELECT RAISE(ABORT, 'revoked_device_keys bersifat append-only');
END;

CREATE TRIGGER trg_revoked_device_keys_no_delete
BEFORE DELETE ON revoked_device_keys
BEGIN
    SELECT RAISE(ABORT, 'revoked_device_keys bersifat append-only');
END;
