# NEO-JTK: PROTOCOL EIGEN

**Tugas Besar Praktikum Aljabar Linear (`25TI2103`) · Tema Cyberpunk RPG**

Integrasi terpadu 5 sektor permainan berbasis Rust + WebAssembly (WASM) dan Axum + SQLite dengan sistem **Single Login** dan **Portal Teleport** berantai dari Sektor 1 sampai Sektor 5.

## Alur 5 Sektor Teleportasi

1. **Sektor 1 — `stage1_firewall` (*Cryo-Firewall Outskirts*)**
   Vektor Euclidean 2D (`dot`, `norm`, `normalize`, proyeksi dinding, lantai *cryo* licin, *cooling fan wind zone*, & radar penjaga) → **Portal 1** ke Sektor 2.
2. **Sektor 2 — `stage2_chasm` (*Data Chasm / Jembatan Sinyal*)**
   Kombinasi linear, bebas linear, basis $\mathbb{R}^2$, & determinan Aturan Cramer untuk merakit Jembatan Energi → **Portal 2** ke Sektor 3.
3. **Sektor 3 — `stage3_plaza` (*Mainframe Plaza*)**
   Rantai Markov, distribusi peluang aksi *Security Cyborg*, pembajakan *Rogue AI Drone*, & simulasi iklim kubah + distribusi stasioner → **Portal 3** ke Sektor 4.
4. **Sektor 4 — `stage4_vault` (*Underground Server Vault B1–B4*)**
   Brankas Enkripsi (Determinan OBE & Invers Gauss-Jordan), Pipa Pendingin (SPL Non-Homogen & Homogen), Lift Magnetik (*Cross Product* 3D), & Gerbang Otorisasi (Rank, Nulitas, Transpos) → **Portal 4** ke Sektor 5.
5. **Sektor 5 — `stage5_citadel` (*Core Citadel Lantai 1–3*)**
   Kristal Kuantum (Subruang & Ortonormalisasi Gram-Schmidt), Ruang Laser Optik (Transformasi Linear), & Puncak Boss **Overlord Eigen-AI** (Nilai Eigen & Vektor Eigen).

## Pembagian Kontribusi Tim

| Anggota | NIM | Fokus Pengerjaan |
| :--- | :--- | :--- |
| **Hilman Alfarisi Kurniadi** | `251524052` | Backend Server/Teleport Terpadu, UI Cyberpunk CSS, Sektor 1, Sektor 3, Sektor 4, Laporan Bab 1, 3.3, 4.2, 4.7, Lampiran A–B |
| **Alpedro Simanjorang** | `251524037` | Desain Sprite Cyberpunk Orisinal, Sektor 2, Sektor 5 (Boss & Victory), Laporan Bab 2, 3.1–3.2, 4.1, 4.3–4.6, 4.8, Bab 5, Lampiran C–D |
