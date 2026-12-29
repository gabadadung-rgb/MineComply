# Roadmap MineComply

Acuan desain: `Arsitektur.md`. Aturan kerja agent: `AGENTS.md`.
Dokumen ini satu-satunya sumber untuk urutan dan status pekerjaan.

**Posisi sekarang:** Langkah Awal, CI GitHub Actions (`windows-latest`), aturan K2A di `compliance-domain`, dan skema database v1 SQLite (`0001`–`0009` di `compliance-db`, SQLite biasa — **dilarang** untuk data asli sebelum SQLCipher di M1) selesai. Belum ada UI, FFI, atau SQLCipher. Perbarui baris ini setiap kali irisan selesai.

## Status Kemajuan

- [x] Langkah Awal: repo, workspace, gates, hook commit
- [x] Langkah Awal: compliance-domain dan aturan K2A
- [x] CI GitHub Actions di Windows
- [x] M0: diagram urutan dan keputusan desain (Keputusan-M0.md)
- [x] M0: skema database v1 (0001-0009)
- [ ] M1.1 Fondasi: SQLCipher, migrasi aman, algorithm_id, FFI, Avalonia
- [ ] M1.2 Registri SK
- [ ] M1.3 Kewajiban
- [ ] M1.4 Impor Excel dengan dry-run
- [ ] M1.5 Backup/restore lokal dan installer
- [ ] M1.6 Bantuan AI lokal untuk input
- [ ] M2 Alur kerja kantor
- [ ] M3 Multi-user dan sinkronisasi
- [ ] M4 Nilai tambah
- [ ] M5 Komersial dan ekspansi

Aturan: centang diberikan hanya setelah PR di-merge dan CI di `main` hijau. Item yang baru sebagian selesai tetap kosong, dengan catatan singkat.

**Cara kerja:** tiap irisan (*slice*) dikerjakan utuh dari UI sampai database, bisa didemokan, dan lulus `scripts/gates.sh` sebelum lanjut. Satu irisan aktif pada satu waktu.

**TTE fase awal:** tanda tangan internal aplikasi dipakai untuk integritas dan audit (bukan TTE tersertifikasi). Surat resmi ditandatangani di luar aplikasi dengan cara yang berlaku sekarang, lalu hasilnya diunggah.

**Kondisi awal:** belum ada repo maupun kode. Semua dibangun dari nol.

## Langkah Awal (sebelum skema)
1. Repo, *workspace* Rust, `scripts/gates.sh`, dan *hook* commit.
2. `compliance-domain`: ID multi-tenant, *state machine*, analisis *blocker* (`petgraph`), uji invarian.

## M0 — Kunci Keputusan Desain
* Diagram urutan: distribusi kunci vault, *approval* saat *offline* lalu sinkron, pencabutan perangkat.
* Tetapkan otoritas Site Relay vs. Cell, penomoran surat, konflik keputusan, masa berlaku `RoleGrantBundle`, dan *anchoring* audit.
* Koreksi aturan PPKH (hanya kawasan hutan) dan kunci deduplikasi vault (sertakan kompartemen).
* **Selesai bila:** keputusan tertulis dan skema database v1 sudah mencerminkannya.

## M1 — Aplikasi Offline yang Terpakai
Acuan keputusan M1: `Keputusan-M1.md`.
1. **Fondasi:** SQLCipher, migrasi aman, `algorithm_id`, FFI, kerangka Avalonia.
2. **Registri SK:** tambah, cari, lampirkan PDF ke vault.
3. **Kewajiban:** diktum, siklus, progres, pengingat jatuh tempo.
4. **Impor Excel** dengan *dry-run*.
5. **Backup/restore lokal** dan *installer* bertanda tangan.
6. **Bantuan AI lokal untuk input** (dikerjakan sesudah input manual dan Excel jalan).
* **Selesai bila:** tim kantor memakai data SK asli setiap hari dan *restore* sudah diuji.

## M2 — Alur Kerja Kantor (satu perangkat)
1. *Permit Tracking* (`ball_in_court`, *aging alert*).
2. *Document Control* + unggah surat bertanda tangan dan tanda terima.
3. *Audit Evidence Pack*.
* **Selesai bila:** satu pengurusan izin dapat ditelusuri dari draf sampai bukti terima.

## M3 — Multi-User & Sinkronisasi
1. Server Cell (PostgreSQL + RLS) di NAS, berikut backup server.
2. *Enrollment* perangkat, RBAC, dan pencabutan.
3. Sinkronisasi data, lalu file, lalu penanganan konflik.
4. *Approval* berjenjang dan delegasi Pjs.
5. Site Relay, bila memang ada *site* yang membutuhkannya.
* **Selesai bila:** uji putus jaringan dan konflik lulus tanpa kehilangan data.

## M4 — Nilai Tambah
1. Konektor email.
2. TTE tersertifikasi lewat PSrE (unggah manual, lalu API).
3. GIS dan gerbang spasial *land clearing*.
4. *Regulatory Radar* (JDIH).

## M5 — Komersial & Ekspansi
* *Shared Cell* SaaS, *entitlements*, uji keamanan independen, Android, dan Web GIS.

## Definisi Selesai (berlaku untuk setiap irisan)

- [ ] Kriteria terima ditulis sebelum mulai.
- [ ] Berjalan dari UI sampai database.
- [ ] Ada uji untuk jalur normal dan jalur gagal.
- [ ] `scripts/gates.sh` lulus.
- [ ] Bug yang ditemukan sudah dilaporkan.
- [ ] Dokumen yang terdampak sudah diperbarui.

## Keputusan Tertunda (dicatat dari skema v1)
* **Sebelum M1:** ~~cara mengoreksi salah ketik pada izin yang sudah `Active`~~ (sudah diputuskan di `Keputusan-M1.md` poin 1); peninjauan lisensi `sqlcipher-src` di `deny.toml` saat memasang SQLCipher; verifikasi kode `EPSG:9470` (SRGI2013) dari `epsg.org`.
* **Sebelum M2:** `approval_decisions` saat ini mengikat penyetuju ke pemilik perangkat (`FK (tenant_id, decided_by_user_id, device_id) -> device_keys(tenant_id, user_id, device_id)`), sehingga persetujuan berjenjang tidak bisa dijalankan pada satu perangkat. Jangan diubah dulu di skema v1.
* **Ditunda ke M3:** `enrollment_tokens`, `audit_site_anchors`, `key_requests`, metadata Tier 4, tabel *Regulatory Radar*, minimal dua pemegang kunci per kompartemen, peninjauan ulang trigger perangkat tercabut (`approval_decisions`, `audit_logs`) serta trigger versi kunci lama (`document_vault`) untuk sinkronisasi *offline*/karantina, dan PostgreSQL + PostGIS + RLS.

## Backlog Rilis (wajib sebelum *installer* pertama dibagikan)
* `THIRD-PARTY-NOTICES`: teks lisensi dan atribusi semua dependensi.

## Backlog Masa Depan (Diparkir — Tidak Menghalangi M0–M5)

* **Operational Action Hub (*Triage Inbox*):** Wadah ringan terpisah dari lapisan formal untuk menangkap tugas harian yang terpencar dari **WhatsApp** (*Quick Capture* / Bot Forward), **Outlook** (folder sinkronisasi khusus), dan **Notulensi Rapat Zoom/Teams** (MoM $\rightarrow$ *Action Items*), yang dapat dikaitkan (*linked*) ke SK, *tracking* perizinan, atau kewajiban terkait tanpa membongkar alur audit PQC.
