# Vector Valley · Sprint 05

**25TI2103 Aljabar Linear (Praktikum) · Puncak Menara JTK**

Mulai dari [jobsheet Sprint 05](docs/JOBSHEET_SPRINT05_VECTOR_VALLEY.docx). Dalam satu pekan, lengkapi tujuh fungsi Rust di `game_wasm/src/tower.rs`, uji tiga lantai menara, periksa progres setelah login ulang, dan laporkan satu perhitungan manual secara individu.

## Menjalankan paket mahasiswa

Siapkan Rust/Cargo, perangkat build C/C++, dan `wasm-pack`. Ekstrak seluruh paket, buka terminal di folder yang memuat README ini, lalu jalankan perintah berikut.

```sh
rustup target add wasm32-unknown-unknown
cd game_wasm
cargo test --locked
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
cargo run --locked
```

Tes dapat gagal selama fungsi masih berupa `todo!()`. Setelah mengubah `tower.rs`, ulangi tes dan build WASM. Hentikan server dengan Ctrl+C, lalu ulangi `cargo run --locked` dari folder `server` agar pemeriksa jawaban di server juga dikompilasi ulang. Muat ulang halaman dan biarkan server berjalan selama bermain.

Buka [game mahasiswa](http://localhost:43108/). Login pertama dengan nama baru membuat akun lokal. Contoh nama akun `uji-sprint05` dan kata sandi `Vector-Uji-05!`. Gunakan nama unik bila perlu, lalu pakai akun yang sama untuk menguji pemulihan progres. Data lokal tersimpan di `server/game.db`.

## Menjelajahi menara

1. Dengan WASD atau tombol panah, dekati pintu menara di pelataran. Tekan **E** atau gunakan tombol interaksi. Akun baru dapat langsung masuk. Tangga di samping menara merupakan pintu masuk alternatif ke lantai 1 pada paket ini. Jika berangkat dari basement Sprint 04 yang sudah tuntas, jalankan kedua paket dan login ke Sprint 05 setelah warp. Tiap paket memakai server, basis data, dan sesi sendiri.
2. **Lantai 1 · Altar Ortonormal.** Isi klasifikasi subruang setiap zona dan komponen basis ortonormal dari Gram-Schmidt. Setelah jawaban terverifikasi, periksa perubahan kristal dan pintu kanan.
3. **Lantai 2 · Ruang Cermin.** Isi hasil `A v` dan entri `A M B` per baris. Arah hasil transformasi yang terverifikasi menggerakkan laser menuju reseptor. Lanjutkan lewat pintu kanan.
4. **Lantai 3 · Puncak.** Pilih **Coba serangan biasa** dan amati pantulannya. Masukkan dua nilai eigen berurutan dari kecil ke besar beserta satu vektor eigen nonnol untuk masing-masing. Satu pengiriman jawaban yang terverifikasi memicu tiga pukulan visual berturut-turut hingga Guardian Eigen kalah.
5. Lakukan satu percobaan keliru di panel pilihan sebelum jawaban benar. Salin data dari panel saat mengerjakan, perhatikan urutan komponen, dan gunakan titik desimal.

## Mengisi jobsheet

Isi kolom bertanda `【...】` dan ganti `☐` dengan `✓` setelah bukti sesuai sudah tertempel.

| Bagian | Yang harus diisi |
| --- | --- |
| 1 · Identitas dan persiapan | Nama, NIM, kelas, nama akun uji, tanggal, dan keluaran perintah cek lingkungan. |
| 2 · Rust | Tangkapan layar terminal yang memuat ringkasan hasil `cargo test --locked`. |
| 3 · WASM dan panel | Satu tangkapan layar build, satu tangkapan layar respons benar per lantai, dan satu tangkapan layar penolakan sebelum mencoba lagi. Untuk puncak, tangkap kondisi setelah ketiga pukulan selesai. |
| 4 · Progres akun | Ambil satu tangkapan layar `3/3 tingkat` saat masih di dalam menara sebelum server dihentikan. Setelah restart dan login dengan akun yang sama, masuk kembali ke menara dan ambil tangkapan layar baru yang memperlihatkan `3/3 tingkat`. Tempel keduanya di kolom masing-masing dan catat perbandingannya. |
| 5 · Perhitungan manual | Pilih satu operasi dari salah satu panel. Tulis data soal, langkah, hasil, dan perbandingan dengan hasil fungsi Rust atau respons panel. |
| 6 · Checklist | Centang tiap item setelah memeriksa lampiran. Sisakan kolom `Nilai` dan `Skor` untuk dosen. |

## Pengumpulan

Simpan jobsheet sebagai `Sprint05_NIM_Nama.docx`. Unggah jobsheet yang sudah terisi dan `tower.rs` beserta tes tambahan jika disimpan terpisah ke tugas **Sprint 05** di Microsoft Teams. Pilih **Turn in / Serahkan** dan periksa status penyerahan.
