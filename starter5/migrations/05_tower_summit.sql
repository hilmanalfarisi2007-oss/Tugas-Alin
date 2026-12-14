ALTER TABLE player_saves ADD COLUMN subspace_verified INTEGER NOT NULL DEFAULT 0 CHECK (subspace_verified IN (0, 1));
ALTER TABLE player_saves ADD COLUMN ortho_gate_unlocked INTEGER NOT NULL DEFAULT 0 CHECK (ortho_gate_unlocked IN (0, 1));
ALTER TABLE player_saves ADD COLUMN mirror_puzzle_solved INTEGER NOT NULL DEFAULT 0 CHECK (mirror_puzzle_solved IN (0, 1));
ALTER TABLE player_saves ADD COLUMN tower_boss_defeated INTEGER NOT NULL DEFAULT 0 CHECK (tower_boss_defeated IN (0, 1));

CREATE TABLE tower_audit_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    puzzle_code TEXT NOT NULL,
    submitted_result TEXT NOT NULL,
    is_correct INTEGER NOT NULL CHECK (is_correct IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    floor INTEGER NOT NULL CHECK (floor BETWEEN 1 AND 3),
    attempt_id TEXT NOT NULL CHECK (length(attempt_id) BETWEEN 1 AND 128),
    reported_correct INTEGER NOT NULL CHECK (reported_correct IN (0, 1)),
    UNIQUE (user_id, attempt_id)
);
