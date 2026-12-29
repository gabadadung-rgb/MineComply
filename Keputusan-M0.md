# Keputusan M0 — MineComply

**Status: DISETUJUI** (28 Desember 2026). Jika ada pertentangan dengan `Arsitektur.md`, dokumen ini yang berlaku.

## K1. Distribusi kunci vault
* Server tidak pernah memegang kunci kompartemen dalam bentuk terbuka.
* Kunci dibungkus untuk perangkat baru oleh **pemegang kunci**: pengguna yang berhak atas kompartemen itu. Admin IT tidak otomatis termasuk.
* Minimal dua pemegang per kompartemen. *Recovery Kit* menjadi cadangan terakhir.
* Pemegang kunci mencocokkan *fingerprint* perangkat baru lewat tatap muka atau telepon.

```mermaid
sequenceDiagram
    participant B as Perangkat Baru
    participant C as Cell
    participant P as Pemegang Kunci
    B->>B: Buat pasangan kunci
    B->>C: Token + kunci publik
    C->>P: Permintaan akses
    B-->>P: Fingerprint (di luar sistem)
    P->>P: Cocokkan, lalu bungkus kunci kompartemen
    P->>C: Kunci terbungkus + tanda tangan
    C->>B: Kunci terbungkus + RoleGrantBundle
```

## K2. Otoritas dan *approval offline*
* Hanya Cell yang memutuskan status final. Site Relay hanya menyimpan dan meneruskan.
* *Approval* yang belum diverifikasi Cell berstatus **Sementara**. Kirim surat dan aktivasi izin tidak boleh berdasarkan status ini. Pekerjaan lapangan hanya boleh lewat jalur K2A.
* Nomor surat resmi hanya diterbitkan Cell. Draf *offline* memakai nomor sementara.
* Fase satu perangkat (M1–M2): perangkat itu yang menjadi otoritas. Saat pindah ke Cell, nomor terakhir ikut dimigrasikan.

```mermaid
sequenceDiagram
    participant U as Approver (offline)
    participant R as Site Relay
    participant C as Cell
    U->>R: Keputusan (revision_no, content_hash)
    Note over U,R: Status: Sementara
    R->>C: Diteruskan saat internet pulih
    C->>C: Cek hak, revisi, pencabutan
    alt valid
        C->>R: Final + nomor resmi
    else usang atau bertentangan
        C->>R: ConflictReview
    end
    R->>U: Hasil
```

## K2A. Jalan mendahului persetujuan
Untuk pekerjaan yang mendesak, dengan syarat:
* Hanya melewati **persetujuan internal**. Izin yang diwajibkan hukum dan gerbang spasial (K6) tetap harus terpenuhi. Jika tidak bisa diverifikasi, pekerjaan tidak boleh jalan.
* Dicatat pemohon, alasan, pemberi izin lisan/tertulis (misalnya KTT), bukti, area, dan **tanggal mulai sebenarnya**. Tanggal tidak boleh dimundurkan.
* Berstatus **Berjalan Mendahului Persetujuan**, tampil di dashboard, dan tidak pernah dianggap `Approved`.
* Persetujuan formal diajukan paling lambat **7 hari** setelah mulai. Jika *offline*, dicatat lokal dan disinkronkan saat pulih.
* Lewat tenggat memicu eskalasi. Jika ditolak, pekerjaan dihentikan dan dicatat sebagai temuan.

## K3. Keputusan yang bertentangan
* Keputusan atas revisi lama disimpan, tetapi tidak dihitung.
* Setuju dan tolak dari **jenjang yang sama** pada revisi yang sama masuk `ConflictReview`.
* Penolakan dari jenjang paralel mana pun menghentikan *approval*.

## K4. Pencabutan perangkat
* `RoleGrantBundle` berlaku **45 hari** (asumsi internet putus sampai 30 hari, ditambah cadangan), dengan peringatan mulai hari ke-30. Setelah lewat, aksi hukum terkunci sampai diperbarui lewat Cell. Akses tamu/auditor tetap mengikuti `valid_until`.
* Mutasi dari perangkat tercabut yang **diterima setelah pencabutan** masuk karantina, apa pun jam yang diklaim perangkat.
* Kunci kompartemen dirotasi oleh pemegang kunci. Data yang sudah ada di perangkat hilang tidak bisa dijamin terhapus.

```mermaid
sequenceDiagram
    participant A as Admin
    participant C as Cell
    participant P as Pemegang Kunci
    participant X as Perangkat Dicabut
    A->>C: Revoke device
    C->>P: Minta rotasi kunci
    P->>C: Kunci versi baru, terbungkus
    X->>C: Sinkron
    C->>X: Ditolak, outbox dikarantina
```

## K5. *Anchoring* audit
* Cell mencatat waktu terima dan ujung rantai tiap perangkat, lalu menolak rantai yang bercabang atau mundur.
* Keterbatasan: sebelum tersinkron (termasuk seluruh M1–M2), manipulasi oleh pemegang perangkat tidak bisa dijamin terdeteksi.

## K6. Gerbang spasial
* Rencana bukaan harus berada di dalam WIUP dan area persetujuan lingkungan.
* **Hanya bagian yang berada di kawasan hutan** yang wajib tercakup PPKH aktif.
* Jika layer kawasan hutan tidak tersedia, hasilnya tinjauan manual, bukan lolos.
* Datum acuan SRGI2013. Toleransi batas ditetapkan *surveyor*.

## K7. Deduplikasi vault
* Kunci unik: `(tenant_id, site_id, compartment_id, dedup_hash)`.
* `dedup_hash` adalah BLAKE3 berkunci per kompartemen, agar isi file tidak bisa ditebak dari nama objek.
* Path: `/{tenant_id}/{site_id}/{compartment_id}/{dedup_hash}.enc`.

## K8. Kelincahan algoritma
* Setiap kunci dan tanda tangan menyimpan `algorithm_id`.
* Panjang *byte* divalidasi di kode per algoritma, tidak dikunci di DDL.

## Kompartemen, jabatan, dan pemegang kunci
* Nama jabatan dan peran **bisa diatur tiap perusahaan**. Kode hanya mengenal izin atomik, bukan nama jabatan.
* Tiap perusahaan bisa membuat kompartemen sendiri. `STANDARD`, `LEGAL_RESTRICTED`, dan `FINANCE_RESTRICTED` hanya *template* awal.
* Departemen yang dokumennya tidak boleh terbuka bagi departemen lain diberi **kompartemen tersendiri**. Selebihnya diatur lewat `category_scope`.
* Pemegang kunci dipilih per kompartemen, **minimal dua orang**.
* Tenggat *approval* susulan (K2A): **7 hari** untuk sementara, bisa diatur per perusahaan.

## Keputusan lanjutan (28 Desember 2026)
Jika bertentangan dengan bagian di atas, bagian ini yang berlaku.

### Skema dan vault
* Kompartemen dibuat per *site*.
* SQLite dikerjakan dulu; PostgreSQL + RLS di M3. Tabel *Regulatory Radar* ditunda.
* *Recovery Kit* wajib. Syarat minimal dua pemegang kunci berlaku mulai M3.
* Kunci dedup terpisah dari kunci enkripsi dan **tidak dirotasi**.
  * Risiko: bekas pemegang yang menyimpan kunci dan bisa melihat nama objek dapat memastikan apakah suatu file ada di vault. Bila kunci bocor, pemulihan berarti menghitung ulang semua *hash* dan path.
* Versi kunci baru aktif setelah pemegang mengirim kunci terbungkus. Sebelum itu, file baru di kompartemen tersebut ditolak.
* Rotasi saat *offline*: Cell menolak file berversi lama, tetapi file tetap disimpan lokal untuk dienkripsi ulang.
* Urutan migrasi: `0001` identitas, `0002` RBAC, `0003` vault, `0004` izin, `0005` dokumen, `0006` approval, `0007` spasial, `0008` K2A, `0009` audit/sync.

### K2A dan spasial
* `actual_start_at` boleh lebih awal dari `recorded_at`, tidak boleh sesudahnya, dan tidak bisa diubah.
* Sebelum M4, gerbang spasial diverifikasi manual oleh *surveyor*/petugas GIS, dengan nama, waktu, dan bukti *overlay* peta. Tanpa itu pekerjaan tidak boleh jalan.
* Datum asal data spasial disimpan. SRGI2013 geografis 2D tercatat sebagai EPSG:9470 di epsg.io dan spatialreference.org. **BELUM DIVERIFIKASI** di registri resmi epsg.org.

### Status domain
* Verifikator tidak boleh sama dengan PIC.
* Approval: `Pending`, `Sementara`, `Disetujui`, `Ditolak`, `ConflictReview`, `Usang`. `Usang` bila `revision_no` atau `content_hash` berubah. Pada fase satu perangkat, perangkat lokal adalah otoritas dan `Sementara` tidak wajib dilalui.
* Dokumen: `Draft`, `InReview`, `Approved`, `Dispatched`, `Acknowledged`. Ditolak kembali ke `Draft` dengan `revision_no` naik.
* K2A: `Berjalan`, `Diajukan`, `Diformalkan`, `Dihentikan`. `Berjalan` boleh langsung `Dihentikan`. Keterlambatan dihitung dari tanggal.
* Izin: `Draft`, `Active`, `Revoked`, `Replaced`. `Expired` dihitung dari tanggal berlaku, tidak disimpan.
* Siklus kewajiban: `Open`, `Submitted`, `Verified`; bisa dikembalikan ke `Open`. Terlambat dihitung dari tanggal.
* Pengaju siklus kewajiban, termasuk pengaju kiriman sebelumnya, tidak boleh memverifikasinya.
* `Usang` bersifat permanen. *Blocker* transitif menghitung yang berada di balik simpul selesai.
* Tanggal akhir izin masih berlaku pada hari itu menurut zona waktu *site* (WIB/WITA/WIT).
* `Application`: `Draft` → `Berjalan` → `Terbit` / `Ditolak`; `Draft` atau `Berjalan` bisa `Dibatalkan`. `Ditolak` bersifat akhir. Hanya `Terbit` yang menyelesaikan *blocker*.
* K2A: mulai wajib membawa bukti pemeriksaan izin untuk semua pekerjaan, dan bukti gerbang spasial bila membuka atau mengganggu lahan. Hasilnya harus terpenuhi dan diperiksa paling lambat saat pekerjaan mulai.
* Izin yang sudah diaktifkan tetapi `valid_from` belum tiba berstatus `BelumBerlaku` (dihitung, tidak disimpan).
* K2A: hanya otoritas final (K2) yang boleh menetapkan `Diformalkan`.
* K2A: pemohon, alasan, pemberi izin beserta bentuknya (lisan/tertulis), dan area wajib diisi saat mulai.
* K2A: tanggal pengajuan dan tanggal penghentian tidak boleh sebelum tanggal mulai menurut zona waktu *site*.
* K2A: bukti pemberi izin wajib saat mulai bila berbentuk **tertulis**. Bila berbentuk **lisan**, bukti boleh menyusul, tetapi wajib ada sebelum atau saat pengajuan formal (`submit`). Penghentian tetap boleh dilakukan tanpa bukti; bukti yang masih kosong boleh disusulkan saat `Berjalan` atau `Dihentikan`, dan bukti yang sudah tercatat tidak bisa ditimpa.
* Audit & sinkronisasi: pada `audit_logs`, `sync_outbox`, `sync_cursors`, dan `sync_conflicts`, `site_id` boleh `NULL` untuk kejadian tingkat perusahaan (*tenant*). Rantai hash `audit_logs` tetap terpisah per `(tenant_id, site_id [nullable], device_id)` sehingga kejadian tingkat perusahaan membentuk rantai tersendiri tanpa melonggarkan keunikan urutan.
