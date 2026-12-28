-- 0002_rbac: peran kustom per tenant, penugasan peran, dan RoleGrantBundle (K4).
-- Panjang byte tanda tangan tidak dikunci di DDL (validasi per algorithm_id, K8).

CREATE TABLE roles (
    tenant_id TEXT NOT NULL,
    role_id TEXT NOT NULL CHECK (length(trim(role_id)) > 0),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    permissions_json TEXT NOT NULL CHECK (length(trim(permissions_json)) > 0),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, role_id),
    UNIQUE (tenant_id, name),
    FOREIGN KEY (tenant_id) REFERENCES tenants(tenant_id)
);

CREATE TRIGGER trg_roles_immutable_identity
BEFORE UPDATE ON roles
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.role_id != OLD.role_id
BEGIN
    SELECT RAISE(ABORT, 'identitas roles tidak boleh diubah');
END;

CREATE TRIGGER trg_roles_no_delete
BEFORE DELETE ON roles
BEGIN
    SELECT RAISE(ABORT, 'roles tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE user_role_assignments (
    tenant_id TEXT NOT NULL,
    assignment_id TEXT NOT NULL CHECK (length(trim(assignment_id)) > 0),
    user_id TEXT NOT NULL,
    role_id TEXT NOT NULL,
    site_id TEXT,
    category_scope TEXT NOT NULL CHECK (length(trim(category_scope)) > 0),
    valid_from_day INTEGER NOT NULL,
    valid_until_day INTEGER,
    delegated_from_user_id TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    CHECK (valid_until_day IS NULL OR valid_until_day >= valid_from_day),
    PRIMARY KEY (tenant_id, assignment_id),
    FOREIGN KEY (tenant_id, user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, role_id) REFERENCES roles(tenant_id, role_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, delegated_from_user_id) REFERENCES users(tenant_id, user_id)
);

CREATE TRIGGER trg_user_role_assignments_immutable_fields
BEFORE UPDATE ON user_role_assignments
WHEN NEW.tenant_id IS NOT OLD.tenant_id
  OR NEW.assignment_id IS NOT OLD.assignment_id
  OR NEW.user_id IS NOT OLD.user_id
  OR NEW.role_id IS NOT OLD.role_id
  OR NEW.site_id IS NOT OLD.site_id
  OR NEW.category_scope IS NOT OLD.category_scope
  OR NEW.valid_from_day IS NOT OLD.valid_from_day
  OR NEW.delegated_from_user_id IS NOT OLD.delegated_from_user_id
BEGIN
    SELECT RAISE(ABORT, 'identitas dan cakupan user_role_assignments tidak boleh diubah');
END;

CREATE TRIGGER trg_user_role_assignments_no_delete
BEFORE DELETE ON user_role_assignments
BEGIN
    SELECT RAISE(ABORT, 'user_role_assignments tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE role_grant_bundles (
    tenant_id TEXT NOT NULL,
    bundle_id TEXT NOT NULL CHECK (length(trim(bundle_id)) > 0),
    user_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    issued_at_ms INTEGER NOT NULL,
    valid_until_ms INTEGER NOT NULL CHECK (valid_until_ms >= issued_at_ms),
    payload_cbor BLOB NOT NULL,
    issuer_key_id TEXT NOT NULL CHECK (length(trim(issuer_key_id)) > 0),
    signature_algorithm_id TEXT NOT NULL CHECK (length(trim(signature_algorithm_id)) > 0),
    signature BLOB NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, bundle_id),
    FOREIGN KEY (tenant_id, user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, user_id, device_id) REFERENCES device_keys(tenant_id, user_id, device_id)
);

CREATE TRIGGER trg_role_grant_bundles_reject_revoked_device
BEFORE INSERT ON role_grant_bundles
WHEN EXISTS (
    SELECT 1
    FROM revoked_device_keys r
    WHERE r.tenant_id = NEW.tenant_id
      AND r.device_id = NEW.device_id
)
BEGIN
    SELECT RAISE(ABORT, 'perangkat tercabut tidak boleh menerima RoleGrantBundle');
END;

CREATE TRIGGER trg_role_grant_bundles_no_update
BEFORE UPDATE ON role_grant_bundles
BEGIN
    SELECT RAISE(ABORT, 'role_grant_bundles bersifat append-only');
END;

CREATE TRIGGER trg_role_grant_bundles_no_delete
BEFORE DELETE ON role_grant_bundles
BEGIN
    SELECT RAISE(ABORT, 'role_grant_bundles bersifat append-only');
END;
