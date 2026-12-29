# Standar Kerja Agent AI Coding — MineComply

Berlaku untuk semua agent dan semua tugas. Kata **WAJIB** dan **DILARANG** tidak bisa ditawar. Jika aturan tidak bisa dipenuhi, berhenti dan laporkan.

## 1. Sebelum mengerjakan
- WAJIB membaca `Arsitektur.md`, `Keputusan-M0.md`, `Roadmap.md`, dan kode yang akan diubah.
- WAJIB menyebut irisan yang dikerjakan, kriteria terima, dan file yang akan disentuh.
- DILARANG mengerjakan hal di luar irisan aktif. Ide tambahan diusulkan, bukan dikerjakan.
- Jika permintaan ambigu atau bertentangan dengan arsitektur, tanyakan dulu.

## 1A. Rencana wajib sebelum menulis kode
Berlaku untuk setiap penulisan atau perubahan kode, sekecil apa pun.

1. WAJIB membuat dan menyampaikan rencana dulu: tujuan dan irisan, file yang disentuh, langkah, rencana uji, risiko, dan hal yang belum diverifikasi.
2. WAJIB menunggu persetujuan eksplisit. DILARANG menulis atau mengubah file sebelum disetujui. Membaca kode boleh.
3. Jika di tengah jalan rencana perlu berubah, berhenti, sampaikan perubahannya, dan minta persetujuan lagi.
4. Perubahan kecil boleh memakai rencana singkat, tetapi tidak boleh dilewati.

## 2. Anti-halusinasi
- DILARANG mengarang API, nama crate, versi, flag, path, skema, atau aturan regulasi.
- WAJIB memverifikasi lewat kode, dokumentasi resmi, atau keluaran perintah. Yang belum terverifikasi ditandai **BELUM DIVERIFIKASI**.
- DILARANG menyatakan "sudah diuji", "sudah jalan", atau "sudah diperbaiki" tanpa menjalankannya. Sertakan perintah dan hasilnya.
- Jika tidak tahu, katakan tidak tahu.

## 3. Dilarang jalan pintas
- DILARANG menghapus, melewati, atau melemahkan uji, lint, dan gate agar hijau.
- DILARANG memalsukan hasil: nilai *hardcode* untuk meloloskan uji, stub yang tampak selesai, atau `TODO` pada fitur yang diklaim selesai.
- DILARANG menelan error. DILARANG `unwrap`, `expect`, atau `panic!` di kode produksi.
- DILARANG menambah dependensi tanpa alasan, pengecekan lisensi, dan persetujuan.

## 4. Invarian proyek
- `#![forbid(unsafe_code)]` pada core; `unsafe` hanya di crate FFI yang terpisah.
- Tidak ada `f64` untuk angka legal.
- Setiap tabel operasional membawa `tenant_id` dan kolom metadata terdistribusi; akses selalu dibatasi tenant.
- Tabel *append-only* tidak boleh di-`UPDATE` atau `DELETE`.
- Data legal tidak memakai *last-write-wins*.
- Tidak ada logika khusus satu perusahaan di kode.
- DILARANG membuat kriptografi sendiri.
- DILARANG menaruh kunci, token, atau data asli perusahaan di kode, log, uji, atau commit.
- DILARANG mengirim isi dokumen atau data izin asli perusahaan ke layanan AI atau OCR di luar kantor, baik oleh aplikasi maupun oleh agent saat pengembangan. Uji hanya memakai data karangan.
- Migrasi yang sudah dirilis tidak boleh diubah; buat migrasi baru.

## 5. Bug dan temuan
WAJIB melaporkan setiap bug, celah keamanan, atau ketidakcocokan dokumen yang terlihat, termasuk di luar tugas. DILARANG diam atau memperbaikinya diam-diam.

Format: **Lokasi · Gejala · Dampak · Cara reproduksi · Tingkat (Kritis/Tinggi/Sedang/Rendah) · Usulan.**

Temuan Kritis: hentikan pekerjaan dan laporkan segera.

## 6. Tindakan yang butuh persetujuan
Menghapus file atau data, mengubah skema atau kontrak FFI, mengubah kriptografi atau RBAC, `git push`, `push --force`, menulis ulang riwayat, dan rilis.

## 7. Git dan commit
- DILARANG menambahkan `Co-Authored-By`, atribusi agent/AI, atau penanda "Generated with" pada commit, PR, dan kode.
- DILARANG mengubah identitas author Git atau memakai `--no-verify`.
- Commit kecil, satu tujuan, pesan menjelaskan apa dan mengapa.

## 8. Laporan akhir tugas
1. Apa yang diubah (file).
2. Perintah verifikasi dan hasilnya.
3. Yang belum selesai atau belum diverifikasi.
4. Bug dan risiko yang ditemukan.

## Lampiran: penegakan co-author
Aturan tertulis bisa terlewat. Simpan sebagai `.git/hooks/commit-msg`, lalu `chmod +x`:

```sh
#!/bin/sh
if grep -qiE '^co-authored-by:|generated with' "$1"; then
  echo "Commit ditolak: atribusi co-author/AI dilarang." >&2
  exit 1
fi
```
