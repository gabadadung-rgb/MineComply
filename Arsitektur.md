# Cetak Biru Arsitektur Sistem: MineComply (v1.2 — Final Blueprint)

**Smart Permitting, Compliance, Document Control & Spatial Intelligence untuk Operasional Pertambangan**

* **Status:** Blueprint Final v1.2 (implementasi berjalan: `compliance-domain`, CI Windows, dan skema SQLite v1 `0001`–`0009` selesai; belum ada UI/FFI/SQLCipher — lihat `Roadmap.md`)
* **Nama Workspace Sementara:** `minecomply`
* **Arsitektur Inti:** Distributed Offline-First Native Rust Core (SQLite/SQLCipher) + 4-Tier Store-and-Forward Replication + Cell-Based Multi-Tenant Central Hub (PostgreSQL/PostGIS) + Hybrid Post-Quantum Cryptography (FIPS 203/204)

## 1. Visi Produk & Model Deployment (Cell-Based Multi-Tenant)

Sistem dirancang dengan **satu basis kode dan satu skema database** agar dapat dipakai secara internal di kantor terlebih dahulu, lalu dikomersialkan ke perusahaan tambang lain dalam tiga model *deployment* tanpa membongkar arsitektur:

1. **Mode Internal Kantor (Tahap Awal):** 1 Cell berisi 1 `tenant_id` (perusahaan sendiri) dengan banyak `site_id` (konsesi/WIUP/anak usaha). Dapat langsung berjalan *on-premise* di **NAS kantor** (via Docker: PostgreSQL/PostGIS + Rust Sync Server + MinIO).
2. **Mode SaaS Komersial (*Shared Cell*):** Beberapa perusahaan tambang menengah berbagi 1 Cell (misal 30–50 *tenant* per Cell) dengan isolasi ketat *Row-Level Security* (RLS) dan kunci kriptografi terpisah. Jika beban naik, cukup nyalakan Cell baru (*horizontal scaling* dengan *blast radius* terisolasi).
3. **Mode Enterprise / *On-Premise* (*Single-Tenant Cell*):** Klien korporat besar mendapatkan 1 Cell dedikasi (1 `tenant_id` di server *cloud* privat atau *data center* lokal mereka) menggunakan *binary* yang 100% identik.

### Lima Kesepakatan Fondasi

1. **Hierarki 2 Tingkat (`tenant_id` $\rightarrow$ `site_id`):** Seluruh tabel operasional di SQLite dan PostgreSQL menyertakan `tenant_id`. Di perangkat klien, 1 file `.db` SQLCipher terikat pada 1 `tenant_id`.
2. **Isolasi Kriptografi Total Per-Tenant:** *Corporate Master Recovery Key* (`X25519 + ML-KEM-768`) unik per `tenant_id` dan dipegang masing-masing perusahaan. Path S3/R2/MinIO dipisah per *tenant* (`/{tenant_id}/{site_id}/{compartment_id}/{dedup_hash}.enc`, K7).
3. **Routing Cell & *Entitlements* Dinamis:** Klien menyimpan `{ tenant_id, cell_endpoint_url }` tanpa *hardcode* alamat server. Modul berbayar (GIS, Cloud Sync, Workflow Approval, Regulatory Radar, kuota *site*) dikontrol via kolom `entitlements` pada tabel `tenants`.
4. **Zero Hardcoded Company Logic:** Daftar kategori izin, kewajiban, bobot *compliance score*, jenjang *approval*, dan peran RBAC dimuat sebagai *template* bawaan tambang Indonesia (ESDM, KLHK, Kehutanan, K3) yang dapat dikustomisasi per *tenant*.
5. **Pemisahan Core Produk & Data Operasional:** Data kantor sendiri diperlakukan murni sebagai **Tenant #1**.

## 2. Arsitektur Modular & Ekstensibel (*Future-Proof* untuk Ide Baru)

Agar setiap ide atau modul baru di masa depan dapat langsung diintegrasikan tanpa merusak kode yang sudah stabil, sistem mengunci **5 pola ekstensibilitas** sejak awal:

1. **Isolasi Modul per Crate Rust:** Setiap fitur besar baru (misal modul *ESG*, *Contractor Safety*, *Action Hub*, atau *Royalty Calculator*) cukup ditambahkan sebagai *crate* baru di dalam `crates/` dan didaftarkan ke fasade `compliance-engine`, tanpa mengubah kontrak dasar `compliance-domain` atau `compliance-crypto`.
2. **Domain Event Bus Internal:** Modul-modul tidak saling memanggil secara kaku (*tight coupling*), melainkan berkomunikasi lewat *event* terstruktur (contoh: `PermitActivated`, `DispatchAcknowledged`, `ApprovalGranted`, `RegulationAlertMatched`). Fitur baru cukup berlangganan (*subscribe*) ke *event* yang relevan.
3. **Protokol FFI CBOR Berversi & *Namespaced*:** Seluruh komunikasi UI $\leftrightarrow$ Rust melewati satu titik masuk `compliance_dispatch` dengan amplop berversi (`v: u16`) dan perintah ber-*namespace* (misal `permit.*`, `tracking.*`, `doc.*`, `approval.*`, `reg.*`). Menambah fitur baru tidak pernah mematahkan *binding* FFI lama.
4. **Skema Database Terbuka (*Forward-Compatible*):** Menggunakan migrasi SQL berurutan (`0001_...`, `0002_...`) ditambah kolom atribut dinamis (`metadata_json` di SQLite / `JSONB` di PostgreSQL) untuk menampung bidang data spesifik regulasi baru tanpa selalu mengubah struktur tabel inti.
5. **UI Shell Berbasis Registrasi Modul:** *Left Navigation Rail* dan tab *Inspector* di Avalonia UI membaca daftar modul aktif dari *feature flags* (`entitlements`) + RBAC pengguna, sehingga modul baru otomatis muncul di navigasi hanya bagi *tenant* dan peran yang berhak.

## 3. Arsitektur Terdistribusi 4-Tier & Topologi Multi-Platform

Seluruh logika bisnis, kriptografi, penyimpanan lokal, sinkronisasi, dan olah spasial hidup di **Shared Rust Core** (`#![forbid(unsafe_code)]`, kecuali pada lapisan FFI tipis). Sistem dirancang sebagai **aplikasi terdistribusi sejati** dengan pola replikasi berjenjang (*store-and-forward*):

| Tier / Node | Contoh Perangkat | Peran dalam Sistem Terdistribusi |
| :--- | :--- | :--- |
| **Tier 1: Edge Node** | Laptop Desktop (Win/Mac/Linux), Android | Bekerja 100% mandiri secara *offline* dengan SQLCipher lokal, menandatangani mutasi dengan kunci perangkat sendiri, dan mencatat perubahan di `sync_outbox`. |
| **Tier 2: Site Relay / Local Cell** *(Opsional)* | NAS Kantor / Server Lokal *Site* | Bertindak sebagai *hub* replikasi di jaringan LAN *site*. Jika internet *site* (Starlink/VSAT) mati berhari-hari, tim *site* tetap bisa bertukar data, *approval*, dan peta lewat LAN, lalu NAS menyinkronkan delta ke pusat begitu internet pulih. |
| **Tier 3: Regional / Tenant Cell** | Server Cloud / Data Center HO (PostgreSQL + PostGIS + S3/MinIO) | Otoritas konsolidasi per kelompok *tenant* (atau *dedicated* 1 *tenant* untuk *enterprise*). Menerima replikasi dari Edge maupun Site Relay tanpa *single point of failure* lintas Cell. |
| **Tier 4: Global Control Plane** | Layanan Terpusat Ringan | Hanya melayani *tenant routing* (mengarahkan klien ke *endpoint* Cell-nya) dan distribusi *Signed Regulatory Feed* (JDIH)—tidak pernah menyimpan data operasional rahasia klien. |

```text
+=======================================================================+
|   TIER 1 — EDGE NODE (Windows, macOS, Linux — Masa Depan: Android)    |
|                                                                       |
|  [ Thin Native UI: Avalonia UI (.NET 10 LTS) + Panel GIS (IMapCanvas) ]|
|   [ OS Hardware Keystore: Win Hello/TPM | macOS Keychain | Linux  ]   |
|                                   |                                   |
|                    FFI (csbindgen + Canonical CBOR)                   |
|  +--------------------------------v--------------------------------+  |
|  |         SHARED RUST CORE (compliance_core.dll/.so/.dylib)       |  |
|  |  +----------------+  +------------------+  +-----------------+  |  |
|  |  | Domain, State, |  | In-Memory Graph  |  | Sync Worker &   |  |  |
|  |  | RBAC & Workflow|  | (petgraph DAG)   |  | HLC Outbox      |  |  |
|  |  +-------+--------+  +--------+---------+  +--------+--------+  |  |
|  |          |                    |                     |           |  |
|  |  +-------v--------------------v------+    +---------v--------+  |  |
|  |  |     SQLite + SQLCipher (WAL)      |    | Local Blob Vault |  |  |
|  |  | (Data Inti + FTS5 + Audit Chain)  |    | (CAS + BLAKE3)   |  |  |
|  |  +-----------------------------------+    +------------------+  |  |
|  |  |  compliance-geo (proj4rs Pure Rust, SHP/GPKG, PMTiles)    |  |  |
|  |  +-----------------------------------------------------------+  |  |
|  +-----------------------------------------------------------------+  |
+===================================|===================================+
                                    | LAN / TLS 1.3 (X25519MLKEM768)
                                    v
+=======================================================================+
|   TIER 2 — SITE RELAY / LOCAL CELL (Opsional: NAS Docker di Site)     |
|   Store-and-Forward LAN Sync + Local MinIO Cache saat Internet Putus  |
+===================================|===================================+
                                    | TLS 1.3 (X25519MLKEM768)
                                    | Canonical CBOR Delta + Resumable Blob
+===================================v===================================+
|   TIER 3 — REGIONAL / TENANT CELL (Cloud VPS / Data Center HO)        |
|                                                                       |
|  +-----------------------------------------------------------------+  |
|  |             Rust Sync & API Server (Axum / Tonic)               |  |
|  |   - Scoped RBAC & RLS Context   - Conflict Gatekeeper           |  |
|  |   - Hybrid PQC Dual-Verifier    - Email/Transmittal & Alerts    |  |
|  +---------------+-------------------------------+-----------------+  |
|                  |                               |                    |
|  +---------------v---------------+   +-----------v-----------------+  |
|  |    PostgreSQL + PostGIS       |   |   S3-Compatible Storage     |  |
|  | (Source of Truth, RLS, GIS)   |   | (Cloudflare R2 / MinIO)     |  |
|  +-------------------------------+   +-----------------------------+  |
+===================================^===================================+
                                    | Tenant Routing & Signed Reg Feed (CBOR)
+===================================|===================================+
|   TIER 4 — GLOBAL CONTROL PLANE (Tenant Router + JDIH reg-harvester)  |
+=======================================================================+
```

### Lima Hukum Sistem Terdistribusi di Rust Core

1. **Identitas & Pengurutan Tanpa Koordinasi Pusat (*Coordination-Free*):** Seluruh entitas memakai `UUIDv7` (tanpa *auto-increment ID*) sehingga ratusan perangkat dapat bekerja *offline* bersamaan tanpa tabrakan kunci. Pengurutan sebab-akibat menggunakan **Hybrid Logical Clock (HLC)** *fixed-width* dengan *clock drift guard* 5 menit.
2. **Model Konsistensi Hibrida (*CRDT/Append-Only* vs. *Strict OCC*):**
   * **Jalur *Append-Only* & *Content-Addressed* (Bebas Konflik):** `audit_logs`, `document_vault` (`BLAKE3`), `approval_decisions`, `application_events`, dan `obligation_progress_logs` tidak pernah menimpa baris lama sehingga penggabungan lintas *node* selalu bersih.
   * **Jalur Mutasi Legal (*Strict OCC*, bukan *Last-Write-Wins* buta):** Untuk data sensitif seperti masa berlaku SK (`permits`) atau status `obligation_cycles`, suntingan bersamaan saat *offline* ditolak penimpaan diam-diamnya dan dialihkan ke `ConflictReview` untuk diputuskan manusia dengan tanda tangan PQC.
3. **Rantai Audit Terdistribusi (*Per-Device Hash Chain*):** Setiap perangkat memelihara rantai `BLAKE3` + tanda tangan *Hybrid PQC* miliknya sendiri berdasarkan `(tenant_id, site_id, device_id, seq_no, prev_entry_hash)` sehingga keaslian log dapat diverifikasi independen oleh *node* mana pun.
4. **Idempotensi & Pemisahan Jalur Data (*Control Plane* vs. *Data Plane*):** Setiap operasi di `sync_outbox` membawa `op_id` unik (*at-most-once apply* meski jaringan putus-sambung). Delta metadata (Canonical CBOR) ditransfer lewat jalur cepat, terpisah dari *blob* dokumen/peta terenkripsi (*chunked & resumable* 1 MiB) ke S3/MinIO.
5. **Keamanan *Zero-Trust* Lintas Node & Pencabutan Kunci:** Setiap paket delta diverifikasi `signing_key_id`-nya terhadap daftar kunci tercabut (`revoked_device_keys`) serta hak akses *Scoped RBAC* otoritatif di Cell saat konsolidasi.

### Peta Ekspansi Platform

| Target Platform | Layer UI | Jembatan ke Rust Core | Penyimpanan Lokal |
| :--- | :--- | :--- | :--- |
| **Windows, macOS, Linux** *(Prioritas 1)* | **Avalonia UI (.NET 10 LTS)** + `IMapCanvas` | `compliance-desktop-ffi` (`csbindgen` + CBOR) | SQLite + SQLCipher |
| **Android** *(Tahap Lanjut)* | **Kotlin + Jetpack Compose** | `compliance-mobile-ffi` (C-ABI / UniFFI CBOR) | SQLite + SQLCipher |
| **Web & Web GIS** *(Tahap Lanjut)* | **Web Frontend + MapLibre GL** | HTTPS CBOR/REST ke Cell Server (+ opsional WASM) | Online ke PostgreSQL/PostGIS |

## 4. Arsitektur Keamanan, Scoped RBAC, Pendaftaran User & Hybrid PQC

### A. Pemetaan Algoritma Kriptografi (Hybrid PQC — NIST FIPS 203/204)

| Lapisan | Algoritma / Standar | Tujuan & Batas Keamanan |
| :--- | :--- | :--- |
| **Database Lokal (*At-Rest*)** | **SQLCipher (AES-256)** + OS Keystore (TPM 2.0 / Secure Enclave / Argon2id) | File `.db` aman jika laptop *site* hilang atau dicuri. |
| **Jalur Sinkronisasi (*In-Transit*)** | **TLS 1.3** dengan **`X25519MLKEM768`** (FIPS 203) | Melindungi trafik sinkronisasi di jaringan *site*/publik. |
| **Vault Dokumen (*Envelope Encryption*)** | **XChaCha20-Poly1305** (1 MiB *chunked AEAD*) + pembungkusan DEK **`X25519 + ML-KEM-768`** | File PDF SK, bukti setor NTPN, dan `.shp` mentah dienkripsi di klien dengan **Kompartemen Kunci** (dapat diatur per *tenant*; *template* awal `STANDARD`, `LEGAL_RESTRICTED`, `FINANCE_RESTRICTED`) + *Per-Tenant Corporate Master Recovery Key*. |
| **Integritas & Audit Trail** | **BLAKE3** (*Hash-Chained* berdomain `tenant_id`) + **Strict Dual-Signature `Ed25519` (64 B) + `ML-DSA-65` (3.309 B)** (FIPS 204) | *Non-repudiation* pada aksi hukum (`Active`, `Verified`, `Revoked`, keputusan *approval*, pengiriman surat) dan deteksi instan manipulasi mundur (*backdating*). |

### B. Scoped RBAC, Delegasi Pjs & Penegakan 3 Lapis

* **Permission Atomik, Role Kustom per Tenant:** Kode Rust mengunci izin aksi atomik (`permit:activate`, `obligation:verify`, `doc:dispatch_email`, `approval:sign`, `gis:import`, `audit:verify`). Tersedia 7 *template* peran bawaan tambang (*Staff/Officer*, *Supervisor*, *Dept Head/Manager*, *KTT/Mine Manager*, *Direksi/Executive*, *Auditor Eksternal*, *Tenant Admin IT*).
* **Cakupan 3 Dimensi:** Hak akses dibatasi oleh `tenant_id` $\times$ `site_id` $\times$ `category_scope` (departemen/kategori izin).
* **Delegasi Berbatas Waktu (*Roster / Pjs*):** Penugasan peran mendukung `valid_from`, `valid_until`, dan `delegated_from_user_id` untuk pendelegasian resmi saat KTT/Manager cuti maupun akses *Read-Only* berbatas waktu bagi Auditor.
* **Pemisahan Tugas IT vs. Legal:** *Tenant Admin (IT)* mengelola akun, perangkat, dan konektor email, tetapi **tidak otomatis berwenang menandatangani persetujuan hukum**.
* **Penegakan 3 Lapis (*Offline-Safe*):** (1) UI Avalonia menyembunyikan aksi tak berhak, (2) Rust Core lokal memvalidasi *Signed Role Snapshot* (`RoleGrantBundle`), dan (3) Server Hub/Cell menjadi otoritas mutlak saat *Sync Push* (`403 PermissionDenied` jika ada manipulasi lokal).

### C. Skenario Pendaftaran User, Tenant Bootstrap & Zero-Trust Device Enrollment

Sistem **tidak menggunakan *open self-signup***; seluruh identitas dikelola melalui ***Invite-Only Provisioning*** dan ***Zero-Trust Device Enrollment***:

1. **Bootstrap Tenant Baru:**
   * **Internal Kantor (NAS):** Skrip *bootstrap* menciptakan **Tenant #1** dan akun **Tenant Admin** perdana.
   * **Komersial (SaaS/Enterprise):** Pembeli didaftarkan via *Global Control Plane* (`tenant_id`, `entitlements`, `cell_endpoint_url`).
   * **Corporate Master Recovery Key:** Dihasilkan di klien saat login perdana Tenant Admin (`X25519 + ML-KEM-768`), kunci privat diekspor sebagai **Recovery Kit** (PDF/QR untuk brankas fisik manajemen) dan tidak pernah disimpan mentah di server.
2. **Pendaftaran Karyawan (4 Langkah):**
   * **Undangan Admin:** Admin mengisi profil user, *Role*, *Site*, dan *Vault Compartment* $\rightarrow$ server menerbitkan **One-Time Enrollment Token** (kode pendek + QR, kedaluwarsa 24 jam, *single-use*). Untuk *site* tanpa internet, tersedia ekspor **Offline Enrollment Package** via LAN/flashdisk.
   * **Aktivasi Klien:** Karyawan memilih *"Gabung Organisasi"*, menempelkan kode/QR (otomatis mengisi `tenant_id` & `cell_endpoint_url`), lalu menyetel PIN lokal + Windows Hello / Touch ID / Biometrik.
   * **Generasi Kunci Perangkat:** Rust Core membuat `device_id` (`UUIDv7`) dan pasangan kunci Hybrid PQC (`Ed25519 + ML-DSA-65`, `X25519 + ML-KEM-768`) langsung di perangkat (**kunci privat tidak pernah keluar perangkat**), serta membungkus kunci SQLCipher ke OS Keystore.
   * **Pengesahan & Distribusi Kunci:** Klien mengirim kunci publik + token ke Cell $\rightarrow$ Cell memvalidasi, mengaktifkan `device_id`, lalu mengirim `Signed RoleGrantBundle` dan kunci kompartemen *Vault* terbungkus untuk perangkat baru tersebut.
3. **Multi-Device, Perangkat Hilang, Lupa PIN & Staf Resign:**
   * **Multi-Device:** Satu `user_id` dapat memiliki banyak `device_id` (misal Laptop + Android); tiap perangkat punya kunci PQC dan rantai audit sendiri.
   * **Lupa PIN / Ganti Laptop / Hilang:** Admin menekan **Revoke Device** (`device_id` masuk `revoked_device_keys` di seluruh *node*), lalu menerbitkan *Enrollment Token* baru untuk perangkat pengganti; data ditarik ulang dari Cell/NAS.
   * **Staf Resign / Mutasi:** Admin menekan **Disable User** $\rightarrow$ seluruh `device_id` dicabut dan `key_version` pada `vault_compartments` dinaikkan (`+1`) sehingga file baru tidak dapat didekripsi oleh kunci lama.
4. **Pendaftaran Auditor / Tamu Eksternal:** Mode *Guest Invite* mewajibkan `valid_until` (misal 7–14 hari) dan otomatis terkunci *Read-Only* pada `site_id` / kategori tertentu; akses otomatis hangus saat melewati tanggal kedaluwarsa.

## 5. Modul Operasional Inti & Aturan Domain

### A. Owned Permit & Granular Obligation Monitoring (2 Lapisan)

* **Tanpa `f64` untuk angka legal:** Luas area dan target kuantitatif disimpan sebagai bilangan bulat berskala $10^{-4}$ (`AreaHaE4(i64)`), selaras dengan `NUMERIC(14, 4)` PostgreSQL.
* **Lapisan 1 — Diktum Kewajiban Induk (`permit_obligations`):** Setiap butir kewajiban di dalam SK dicatat dengan nomor klausul (`clause_ref`), PIC, bobot skor, referensi dasar hukum (`legal_basis_refs`), dan 3 mode pemenuhan: **`OneTime`**, **`Recurring`** (bulanan/triwulanan/semesteran/tahunan), dan **`CumulativeTarget`** (target fisik/multi-tahun seperti Rehabilitasi DAS & Reklamasi).
* **Lapisan 2 — Siklus Monitoring & Log Progres (`obligation_cycles` & `obligation_progress_logs`):** Melacak pemenuhan lintas tahun tanpa menimpa histori lama, mencatat progres fisik bertahap (`progress_bps` $0..10.000$) + poligon realisasi GIS, serta memuat **atribut finansial & jaminan ringan** (`estimated_amount`, `paid_amount`, `currency`, `billing_code_ntpn`, `instrument_expiry_date`) untuk pemantauan PNBP, PSDH/DR, dan Jamrek/Jampas.
* **Graf Dependensi (`petgraph` DAG di RAM):** Mencegah siklus (`is_cyclic_directed`) dan melacak *direct/transitive blockers* lintas `Permit`, `Obligation`, dan `Application`.

### B. Permit Application Tracking (*Linked Case Pipeline*)

* Melacak pengurusan izin yang sedang berjalan (`New`, `Renewal`, `Revision`) melalui tahapan kustom per jenis izin (`application_stages`) dengan indikator **`ball_in_court`** (`Internal`, `Consultant`, `Agency`) dan *aging alert*.
* Setiap korespondensi, surat keluar, berita acara, dan revisi dicatat di `application_events` (*append-only*) yang langsung menautkan `doc_id` di `document_vault`—sehingga **tahap aktif dan dokumen terakhir yang disubmit** selalu terhubung satu klik.
* Saat SK terbit, *case* otomatis menerbitkan/memperbarui baris di `permits` (menautkan `replaces_permit_id`) sambil mempertahankan seluruh riwayat pengurusan.

### C. Workflow Approval Berjenjang (*Land Clearing* & Dokumen)

* Mesin generik (`workflow_templates`, `approval_requests`, `approval_decisions`) yang mendukung *review* berurutan maupun paralel.
* **Gerbang Spasial Otomatis (*Land Clearing*):** Sebelum masuk ke meja *approver*, `compliance-geo` dan `petgraph` memverifikasi bahwa poligon rencana bukaan 100% berada di dalam batas WIUP dan AMDAL, serta bagian yang masuk kawasan hutan tercakup PPKH aktif (K6).
* **Anti-Manipulasi (*Revision Reset*):** Keputusan tiap jenjang terikat pada `revision_no` dan `content_hash` (`BLAKE3`). Jika poligon atau dokumen diubah di tengah proses, revisi naik dan tanda tangan sebelumnya otomatis *stale*.

### D. Document Control & Outbound Email/Transmittal

* Mengendalikan siklus surat keluar dan laporan berkala (`controlled_documents`): `Draft` $\rightarrow$ `InReview` $\rightarrow$ `Approved` (penomoran resmi terkunci) $\rightarrow$ `Dispatched` $\rightarrow$ `Acknowledged`.
* **Menu Kirim Terintegrasi (`outbound_dispatches`):** Mendukung **Microsoft 365 / Outlook (Graph API OAuth2 — masuk ke *Sent Items* asli)**, **Gmail API**, **SMTP/TLS**, serta pencatatan **Portal Online** (MODI/MOMI/SIMPEL) dan **Kurir Fisik**.
* **Gerbang Anti-Salah Kirim & Tanda Terima:** Hanya dokumen berstatus `Approved` yang dapat dikirim (dengan verifikasi ulang `BLAKE3`). Saat **Tanda Terima Instansi** (`receipt_doc_id`) diunggah, sistem otomatis menaikkan status ke `Acknowledged` dan menautkan bukti ke `obligation_cycles` atau `application_events`.

### E. Automated Regulatory Radar (JDIH Feed)

* Satu layanan pusat (`reg-harvester` di Tier 4) menarik pembaruan peraturan dari **JDIHN / JDIH Kementerian / BPK**, menormalisasi metadata (status *berlaku/diubah/dicabut*), lalu mendistribusikan **Signed Regulatory Feed (CBOR)** ke seluruh Cell (Cloud maupun NAS kantor).
* **Impact Matching & Triage:** Mencocokkan peraturan baru dengan filter kata kunci *tenant* (`tenant_reg_subscriptions`) dan mencocokkan kolom `amends`/`repeals` terhadap `legal_basis_refs` pada izin/kewajiban aktif untuk memicu notifikasi **`HighImpact`** (*Human-in-the-Loop*, tidak pernah mengubah kewajiban tanpa tinjauan staf).

### F. Empat *Enabler* Operasional Praktis

1. **One-Click Audit Evidence Pack:** Ekspor bundel ZIP terstruktur per SK/tahun berisi PDF SK, bukti setor NTPN, tanda terima instansi, peta, rekap Excel/PDF, dan *manifest* verifikasi tanda tangan Hybrid PQC.
2. **Bulk Onboarding (Excel/CSV):** Impor massal data SK historis dan butir kewajiban dengan mode *dry-run* validasi sebelum masuk ke SQLCipher.
3. **Atribut Finansial & Jatuh Tempo Jaminan:** Pemantauan estimasi/realisasi PNBP, PSDH/DR, dan tanggal jatuh tempo bilyet Jamrek/Jampas langsung pada `obligation_cycles`.
4. **Auto-Backup Lokal Terenkripsi & *Recovery Key Drill*:** Penjadwalan *snapshot backup* lokal terenkripsi + verifikasi kunci pemulihan korporat saat inisialisasi *tenant*.

## 6. Ringkasan Skema Database Inti (SQLite/SQLCipher $\leftrightarrow$ PostgreSQL/PostGIS)

Seluruh tabel operasional wajib menyertakan kolom metadata terdistribusi: **`tenant_id`**, **`origin_device_id`**, **`hlc_updated_at`**, dan **`version`** (atau `created_hlc` pada tabel *append-only*).

| Kelompok | Tabel Utama | Catatan Kunci (SQLite vs. PostgreSQL) |
| :--- | :--- | :--- |
| **Tenant, Identitas & Perangkat** | `tenants`, `sites`, `users`, `device_keys`, `enrollment_tokens`, `revoked_device_keys` | `GEOMETRY(MultiPolygon, 4326)` + GIST di PG; `geom_wkb` di SQLite; `enrollment_tokens` khusus Cell/Relay; setiap kunci menyimpan `algorithm_id`; panjang *byte* divalidasi di kode (K8). |
| **RBAC & Vault** | `roles`, `user_role_assignments`, `vault_compartments`, `document_vault` | Kompartemen enkripsi *per-site*; deduplikasi `(tenant_id, site_id, compartment_id, dedup_hash)` (K7); path S3/MinIO terisolasi. |
| **Izin & Kewajiban** | `permits`, `permits_fts`, `permit_obligations`, `obligation_cycles`, `obligation_progress_logs`, `permit_dependencies`, `audit_findings` | FTS5 di SQLite / `tsvector` GIN di PG; *constraint* SoD (`verifier != pic`); atribut finansial & jaminan opsional. |
| **Tracking & Doc Control** | `permit_applications`, `application_stages`, `application_events`, `controlled_documents`, `outbound_dispatches` | Linimasa *append-only* terhubung ke `document_vault`, `outbound_dispatches`, dan `obligation_cycles`. |
| **Workflow & Regulasi** | `workflow_templates`, `approval_requests`, `approval_decisions`, `regulations_catalog`, `tenant_reg_subscriptions`, `reg_impact_alerts` | `approval_decisions` *append-only* aman untuk review paralel *offline*; `regulations_catalog` global *read-only*. |
| **Audit & Sync** | `audit_logs`, `audit_site_anchors`, `sync_outbox` (`op_id` idempoten), `sync_conflicts`, `sync_cursors` | *Trigger* `ABORT` pada `UPDATE/DELETE` `audit_logs`; rantai per-perangkat; tanda tangan menyimpan `algorithm_id` (K8). |

## 7. Protokol Sinkronisasi, Modul GIS & Kontrak FFI

* **Sinkronisasi Terdistribusi:** Menggunakan **Canonical CBOR (RFC 8949 §4.2)** (maks 4 MiB/batch, kedalaman maks 8), **HLC** *fixed-width*, `op_id` idempoten, *resumable multipart upload* 1 MiB *chunked AEAD* ke S3/R2/MinIO, serta **Strict OCC (`base_version`) + Finality Guard**.
* **Modul GIS Native (`compliance-geo`):** Menggunakan **Pure Rust `proj4rs`** (UTM Indonesia $\leftrightarrow$ WGS84), `geo`, `wkb`, `shapefile`, dan pembaca **PMTiles** lokal. Kanvas peta C# diabstraksikan lewat `IMapCanvas` (**MapLibre GL** via WebView2/WKWebView/WebKitGTK untuk paritas Web GIS & 3D, atau **Mapsui** untuk 2D ultra-ringan).
* **Kontrak FFI (`compliance_core.dll` / `.so` / `.dylib`):** `csbindgen` + `SafeHandle` + `catch_unwind` (nol *panic* lintas FFI), mengekspos 5 fungsi inti (`open`, `dispatch`, `read_pmtile`, `buffer_free`, `close`).
* **Tata Letak Desktop Avalonia:** Pola *Split Workspace* (*Top Command Bar* dengan `Ctrl+K` FTS5, *Left Navigation Rail* dinamis, `TreeDataGrid` tervirtualisasi yang terhubung reaktif ke panel GIS dan *Inspector* bertab, serta *Bottom Telemetry Bar*).

## 8. Peta Jalan Eksekusi

Lihat `Roadmap.md`.

## 9. Operasional & Pemeliharaan

Angka di bawah adalah target awal yang perlu disepakati dengan manajemen, lalu dibuktikan lewat uji.

### A. Backup & Pemulihan

| Node | RPO | RTO | Cara |
| :--- | :--- | :--- | :--- |
| **Cell SaaS/Enterprise** | 5 menit | 4 jam | WAL berkelanjutan + *full backup* harian |
| **NAS Kantor** | 15 menit | 8 jam | WAL berkelanjutan + *full backup* harian, dengan salinan ke luar kantor |
| **Site Relay** | 24 jam | 24 jam | *Snapshot* harian + unit atau *image* cadangan |
| **Laptop/Edge** | 24 jam (data belum tersinkron) | 1 hari kerja | *Snapshot* terenkripsi ke media terpisah |

* **PostgreSQL:** pgBackRest untuk *point-in-time recovery*. File di MinIO/R2 direplikasi ke lokasi kedua.
* **Aturan 3-2-1:** tiga salinan, dua media, satu di luar lokasi dan tidak bisa diubah atau dihapus (*immutable*). RAID di NAS bukan backup.
* **Kunci backup:** disimpan terpisah dari backup, dengan minimal dua pemegang.
* **Setelah *restore*:** klien tidak menghapus isi *outbox* sebelum server menyatakan data sudah masuk backup, sehingga data yang hilang dapat dikirim ulang. Daftar kunci tercabut dan nomor surat terakhir wajib direkonsiliasi sebelum layanan dibuka.
* **Uji pemulihan:** cek otomatis tiap minggu, latihan *restore* penuh tiap tiga bulan.

### B. Pembaruan Aplikasi Bertanda Tangan

* *Installer* ditandatangani (Authenticode di Windows, notarisasi di macOS, GPG di Linux), begitu juga *manifest* pembaruan. Kunci rilis disimpan *offline* atau di HSM.
* Klien memverifikasi tanda tangan dan menolak versi yang lebih lama.
* Rilis bertahap: tim internal, satu *site* percontohan, lalu semua.
* *Site* tanpa internet menerima paket yang sama lewat Site Relay atau flashdisk.

### C. Migrasi Skema & Perangkat Lama *Offline*

* **Urutan:** server di-*upgrade* dulu, baru klien.
* **Jendela dukungan:** protokol versi lama diterima minimal 12 bulan.
* **Pola *expand-contract*:** kolom baru ditambah dulu, kolom lama dihapus setelah jendela dukungan lewat.
* **Data bertanda tangan:** tidak ditulis ulang. *Payload* asli disimpan, lalu dikonversi saat dibaca.
* **Perangkat melewati jendela dukungan:** *outbox* dikarantina dan ditinjau, tidak dibuang. Setelah itu perangkat diperbarui dan sinkron ulang penuh.
* **Database lokal:** backup otomatis sebelum migrasi, migrasi dalam satu transaksi, dibatalkan bila gagal.

### D. Kriteria Lulus

* *Restore* di server kosong memenuhi RPO/RTO.
* Perangkat dengan versi berumur 12 bulan dan *outbox* penuh dapat sinkron tanpa kehilangan data.
* Paket pembaruan yang diubah satu byte ditolak.

### E. Penempatan di Peta Jalan (rinci di `Roadmap.md`)

* **M1:** *signing* aplikasi dan migrasi database lokal, karena sulit ditambahkan setelah aplikasi tersebar.
* **M3:** backup dan pemulihan server, bersama Cell Hub.

## 10. Keputusan Desain M0

Lihat `Keputusan-M0.md` (distribusi kunci, otoritas *offline*, jalan mendahului persetujuan, pencabutan, *anchoring*, gerbang spasial, deduplikasi, algoritma). Jika bertentangan dengan bagian lain dokumen ini, `Keputusan-M0.md` yang berlaku.
