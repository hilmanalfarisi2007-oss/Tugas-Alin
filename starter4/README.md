# Vector Valley · Sprint 04

**25TI2103 Aljabar Linear (Praktikum) · Pelataran Menara JTK dan Laboratorium Matriks**

Mulailah dengan [jobsheet mahasiswa](docs/JOBSHEET_SPRINT04_VECTOR_VALLEY.docx). Kerjakan delapan latihan Rust di `game_wasm/src/matrix_lab.rs`. Catat perhitungan dan hasil uji secara individu. Empat panel basement memakai hasil modul yang Anda bangun.

## Menjalankan paket mahasiswa

Siapkan Rust/Cargo, perangkat build C/C++ untuk platform Anda, dan `wasm-pack`. Ekstrak seluruh paket, buka terminal di folder yang memuat README ini, lalu jalankan perintah berikut.

```sh
rustup target add wasm32-unknown-unknown
cd game_wasm
cargo test --locked
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
cargo run --locked
```

Tes latihan dapat gagal selama fungsi masih berupa stub. Setelah mengubah `matrix_lab.rs`, jalankan kembali tes dan build WASM. Hentikan server dengan Ctrl+C, lalu jalankan kembali `cargo run --locked` dari `server` agar pemeriksa jawaban native juga dikompilasi ulang. Muat ulang halaman sebelum menguji panel. Biarkan proses server berjalan selama bermain.

Buka [game mahasiswa](http://localhost:43106/). Contoh akun lokal menggunakan nama `uji-sprint04` dan kata sandi `Vector-Uji-04!`. Login pertama dengan nama baru membuat akun. Pakai nama unik bila contoh sudah dipakai, lalu gunakan kembali nama dan kata sandi yang sama saat memeriksa progres. Basis data lokal berada di `server/game.db`.

## Dari pelataran ke basement

1. Coba gerakkan Penjinak ke empat arah utama dan empat diagonal dengan WASD atau tombol panah. Di pelataran, dekati papan POLBAN, Trainer, atau slime liar. Tekan **E** atau gunakan tombol interaksi di layar. Coba duel Trainer, prediksi peluang serangan, atau lemahkan slime liar hingga setengah HP atau kurang sebelum memilih **Tangkap**.
2. Untuk praktikum basement, langsung dekati tangga di samping menara dan gunakan interaksi. Akun baru dapat masuk tanpa menyelesaikan duel atau mengimpor save Sprint 03. Pelataran memakai runtime WASM Sprint 03 yang sudah disediakan dalam `public/legacy/`.
3. Di basement, selesaikan brankas determinan dan invers (B1), panel SPL (B2), lift cross product (B3), serta panel rank dan nulitas (B4). Salin data soal dari panel sebelum menghitung. Periksa kembali urutan baris, kolom, dan vektor saat memasukkan jawaban.
4. Uji satu percobaan keliru dan satu percobaan benar. Setelah menyelesaikan ruangan, hentikan dan jalankan lagi server dari folder `server`, lalu masuk dengan akun yang sama untuk memeriksa progres.
5. Setelah keempat panel terverifikasi, dekati tangga di kanan B4 dan pilih **Naik ke menara** atau tekan **E**. Untuk membuka menara, jalankan `vector-valley-starter-sprint5` pada port bawaan `43108` dari terminal lain. Ikuti petunjuk build dan startup Sprint 05, lalu coba tangga lagi. Menara memakai login dan progres Sprint 05 yang tersimpan di paketnya sendiri.

## Panduan pengisian jobsheet

Isi setiap tabel pada jobsheet langsung di kolom isian bertanda `【...】`. Ganti tanda centang kosong `☐` menjadi `✓` hanya setelah itemnya benar-benar selesai dan buktinya sudah ada di jobsheet. Ikuti pola berikut untuk tiap tabel.

| Tabel di jobsheet | Diisi dengan | Contoh isian |
| --- | --- | --- |
| Identitas (bagian 1.1) | Data diri dan akun uji yang benar-benar Anda pakai. | Nama: `Budi Santoso`, NIM: `211524001`, Username: `budi-211524001`, Nama file: `Sprint04_211524001_BudiSantoso.docx` |
| Cek lingkungan (bagian 1.3) | Output asli perintah cek, lalu beri tanda `✓`. | `rustc --version` menghasilkan `rustc 1.84.0` pada kolom versi, kolom status diberi `✓` |
| Jawaban panel (bagian 3.1) | Tangkapan layar respons tiap panel, tempel langsung menggantikan tanda `【...】`. | Baris B1: layar saat brankas terbuka; baris Uji penolakan: layar panel saat jawaban ditolak, diambil sebelum mencoba lagi |
| Progres restart (bagian 4.1) | Satu tangkapan layar per kolom untuk seluruh ruangan, bukan per ruangan. | Kolom sebelum: layar berlabel `4/4 panel` sebelum server dimatikan; kolom sesudah: tampilan sama setelah login ulang dengan akun yang sama |
| Kotak bukti 2.1, 3.1, 4.1 | Satu tangkapan layar per kotak, mengambil bagian yang disebut pada judul kotak. | Kotak 2.1: terminal berisi `test result: ok`; Kotak 4.1: tampilan pelataran setelah login ulang dengan label `4/4 panel` |
| Satu perhitungan manual (bagian 5) | Data soal dari satu panel pilihan, langkah hitung tangan, hasil, dan perbandingan dengan respons panel. | Pilih B3: salin dua vektor panel, hitung tiga komponen `u × v`, tulis hasilnya, lalu catat `Panel menerima jawaban, lift bergerak` |
| Checklist mandiri (bagian 6.1) | Tanda `✓` per baris setelah yakin buktinya sudah tertempel di lokasi yang disebut. | Baris 3 diberi `✓` setelah percobaan keliru terlihat di kotak bukti bagian 3 |

Jangan ubah struktur tabel, bobot penilaian, atau rubrik dosen. Kolom `Nilai` dan `Skor` pada rubrik (bagian 6.2) dibiarkan kosong untuk dosen.

## Pengumpulan

Sprint 04 berlangsung satu pekan. Kumpulkan satu jobsheet untuk keempat ruangan. Sertakan satu contoh perhitungan manual, hasil tes Rust, dan bukti permainan sesuai petunjuk pada jobsheet. Unggah jobsheet `.docx` dan kode sumber latihan ke tugas Sprint 04 di Microsoft Teams, pilih **Turn in / Serahkan**, lalu periksa status penyerahan.
