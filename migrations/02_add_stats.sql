-- Migrasi 02: statistik pemain (Sprint 1 - Bab 3)
-- spotted_count = berapa kali pemain terdeteksi oleh Trainer (tanda "!" muncul).
-- Dijalankan oleh server hanya jika kolom belum ada (lihat apply_stats_migration di main.rs).
ALTER TABLE player_saves ADD COLUMN spotted_count INTEGER NOT NULL DEFAULT 0;
