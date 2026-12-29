-- 0007_spasial: layer spasial dan pemeriksaan gerbang spasial (append-only).
-- Catatan: source_crs_code disimpan sebagai teks metadata (EPSG:9470 untuk SRGI2013
-- belum diverifikasi di registri resmi epsg.org).

CREATE TABLE spatial_layers (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    layer_id TEXT NOT NULL CHECK (length(trim(layer_id)) > 0),
    layer_kind TEXT NOT NULL CHECK (layer_kind IN ('Wiup', 'Amdal', 'KawasanHutan', 'Ppkh', 'RencanaBukaan')),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    source_datum TEXT NOT NULL CHECK (length(trim(source_datum)) > 0),
    source_crs_code TEXT,
    geom_wkb BLOB NOT NULL,
    source_vault_file_id TEXT,
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    hlc_updated_at TEXT NOT NULL CHECK (length(trim(hlc_updated_at)) > 0),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
    PRIMARY KEY (tenant_id, site_id, layer_id),
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites(tenant_id, site_id),
    FOREIGN KEY (tenant_id, site_id, source_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id)
);

CREATE TRIGGER trg_spatial_layers_immutable_geometry
BEFORE UPDATE ON spatial_layers
WHEN NEW.tenant_id != OLD.tenant_id
  OR NEW.site_id != OLD.site_id
  OR NEW.layer_id != OLD.layer_id
  OR NEW.layer_kind != OLD.layer_kind
  OR NEW.source_datum != OLD.source_datum
  OR NEW.source_crs_code IS NOT OLD.source_crs_code
  OR NEW.geom_wkb != OLD.geom_wkb
  OR NEW.source_vault_file_id IS NOT OLD.source_vault_file_id
BEGIN
    SELECT RAISE(ABORT, 'identitas, jenis, datum, dan geometri spatial_layers tidak boleh diubah');
END;

CREATE TRIGGER trg_spatial_layers_no_delete
BEFORE DELETE ON spatial_layers
BEGIN
    SELECT RAISE(ABORT, 'spatial_layers tidak boleh dihapus atau ditimpa');
END;

CREATE TABLE spatial_gate_checks (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    spatial_gate_check_id TEXT NOT NULL CHECK (length(trim(spatial_gate_check_id)) > 0),
    plan_layer_id TEXT NOT NULL,
    checked_by_user_id TEXT NOT NULL,
    checked_at_ms INTEGER NOT NULL,
    evidence_vault_file_id TEXT NOT NULL,
    result TEXT NOT NULL CHECK (result IN ('Terpenuhi', 'TidakTerpenuhi', 'BelumBisaDiverifikasi')),
    method TEXT NOT NULL CHECK (method IN ('ManualSurveyor', 'AutomatedGis')),
    area_geom_wkb BLOB,
    note TEXT,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, spatial_gate_check_id),
    FOREIGN KEY (tenant_id, site_id, plan_layer_id)
        REFERENCES spatial_layers(tenant_id, site_id, layer_id),
    FOREIGN KEY (tenant_id, checked_by_user_id) REFERENCES users(tenant_id, user_id),
    FOREIGN KEY (tenant_id, site_id, evidence_vault_file_id)
        REFERENCES document_vault(tenant_id, site_id, vault_file_id)
);

CREATE TRIGGER trg_spatial_gate_checks_plan_layer_kind
BEFORE INSERT ON spatial_gate_checks
WHEN NOT EXISTS (
    SELECT 1
    FROM spatial_layers l
    WHERE l.tenant_id = NEW.tenant_id
      AND l.site_id = NEW.site_id
      AND l.layer_id = NEW.plan_layer_id
      AND l.layer_kind = 'RencanaBukaan'
)
BEGIN
    SELECT RAISE(ABORT, 'plan_layer_id wajib berjenis RencanaBukaan');
END;

CREATE TRIGGER trg_spatial_gate_checks_no_update
BEFORE UPDATE ON spatial_gate_checks
BEGIN
    SELECT RAISE(ABORT, 'spatial_gate_checks bersifat append-only');
END;

CREATE TRIGGER trg_spatial_gate_checks_no_delete
BEFORE DELETE ON spatial_gate_checks
BEGIN
    SELECT RAISE(ABORT, 'spatial_gate_checks bersifat append-only');
END;

CREATE TABLE spatial_gate_check_layers (
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    spatial_gate_check_id TEXT NOT NULL,
    layer_id TEXT NOT NULL,
    origin_device_id TEXT NOT NULL CHECK (length(trim(origin_device_id)) > 0),
    created_hlc TEXT NOT NULL CHECK (length(trim(created_hlc)) > 0),
    PRIMARY KEY (tenant_id, site_id, spatial_gate_check_id, layer_id),
    FOREIGN KEY (tenant_id, site_id, spatial_gate_check_id)
        REFERENCES spatial_gate_checks(tenant_id, site_id, spatial_gate_check_id),
    FOREIGN KEY (tenant_id, site_id, layer_id)
        REFERENCES spatial_layers(tenant_id, site_id, layer_id)
);

CREATE TRIGGER trg_spatial_gate_check_layers_no_update
BEFORE UPDATE ON spatial_gate_check_layers
BEGIN
    SELECT RAISE(ABORT, 'spatial_gate_check_layers bersifat append-only');
END;

CREATE TRIGGER trg_spatial_gate_check_layers_no_delete
BEFORE DELETE ON spatial_gate_check_layers
BEGIN
    SELECT RAISE(ABORT, 'spatial_gate_check_layers bersifat append-only');
END;
