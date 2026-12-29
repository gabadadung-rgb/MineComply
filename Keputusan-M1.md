# Keputusan M1 — MineComply

**Status: DISETUJUI** (29 Desember 2026). Melengkapi `Keputusan-M0.md` untuk tahap M1. Tidak ada contoh data, nama perusahaan, atau nomor SK asli di dokumen ini.

## 1. Koreksi izin `Active`
* Hanya pemilik izin khusus yang boleh mengoreksi izin yang sudah berstatus `Active`.
* Alasan koreksi wajib diisi.
* Nilai lama tetap tersimpan dan bisa dilihat kembali (tidak ditimpa atau dihapus).

## 2. Level dampak
* Pilihan level dampak: **Kritis**, **Tinggi**, **Sedang**, **Rendah**.
* Bila belum dinilai, tampil sebagai **"Belum dinilai"**.
* Konsekuensi dan dasar hukum diisi oleh tim legal, bukan dikarang oleh aplikasi.

## 3. Pengingat jatuh tempo
* Pengingat dimulai **6 bulan** sebelum berakhir, lalu **90**, **60**, **30**, dan **7 hari** sebelum berakhir, serta **setiap hari** setelah tanggal berakhir lewat.
* Batas pengajuan perpanjangan disimpan terpisah; bila batas ini lebih awal dari jadwal pengingat, pengingat mengikutinya.
* Seluruh angka pengingat bisa diatur.

## 4. Input mudah
* Isian wajib dibuat minimal: nomor, judul, jenis, *site*, tanggal mulai, dan tanggal berakhir atau lama berlaku.
* Tersedia template per jenis izin.
* File PDF bisa diseret langsung ke dalam aplikasi.
* Peringatan tampil langsung saat ada isian kurang atau keliru.
* **Target:** satu SK selesai diinput dalam waktu **kurang dari 2 menit**, diuji bersama *user* asli.

## 5. Impor Excel
* Memakai template Excel dari aplikasi.
* Sebelum disimpan, tampilkan pratinjau hasil pembacaan yang memisahkan baris **benar**, **salah**, dan **ganda**.
* Data hanya tersimpan setelah dikonfirmasi oleh *user*.

## 6. Tampilan berdampingan dengan PDF
* Rincian izin bisa dilihat berdampingan dengan file PDF-nya langsung di dalam aplikasi.

## 7. Bantuan AI lokal
* AI hanya boleh berjalan secara lokal (di laptop atau server kantor), tanpa koneksi ke layanan AI luar.
* Dikerjakan sesudah input manual dan impor Excel sudah berjalan.
* AI hanya mengusulkan isian; *user* wajib memeriksa, dan AI tidak boleh menyimpan data sendiri.
* Aplikasi tetap berfungsi penuh tanpa AI.
* Saat dipasang, wajib ada uji bahwa fitur berjalan tanpa internet.

## 8. Penyimpanan PDF
* **M1–M2:** PDF disimpan di laptop dalam *vault* terenkripsi, dengan *backup* terenkripsi ke NAS atau disk eksternal.
* **M3:** penyimpanan dipindahkan ke server kantor (NAS).

## 9. Folder virtual dan lampiran dokumen
* Pengelompokan dokumen memakai **folder virtual** (*site*, kategori, lalu satu map per izin dengan subbagian).
* Kategori bisa diatur per perusahaan.
* Mendukung **folder pintar** (pengelompokan otomatis mengikuti aturan/filter tanpa memindahkan file asli).
* Satu izin bisa memiliki banyak lampiran.
* Versi lama tidak ditimpa (tetap tersimpan dan bisa dilihat).
* Hak akses mengikuti kompartemen *vault*.
* Ekspor dokumen hanya boleh dengan izin khusus dan wajib tercatat di *audit*.
