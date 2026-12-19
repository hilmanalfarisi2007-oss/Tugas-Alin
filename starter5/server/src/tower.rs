use super::*;

// Empat status untuk tiga tingkat menara.
//   Lantai 1: panel subruang dan Gram-Schmidt  -> subspace_verified, ortho_gate_unlocked
//   Lantai 2: panel cermin dan operator A M B   -> mirror_puzzle_solved
//   Puncak  : Guardian Eigen dikalahkan         -> tower_boss_defeated
#[derive(Debug, Serialize, PartialEq, Eq)]
pub(super) struct TowerFlags {
    subspace_verified: bool,
    ortho_gate_unlocked: bool,
    mirror_puzzle_solved: bool,
    tower_boss_defeated: bool,
}

impl TowerFlags {
    pub(super) fn load(conn: &Connection, user_id: i64) -> rusqlite::Result<Self> {
        conn.query_row(
            "SELECT subspace_verified, ortho_gate_unlocked, mirror_puzzle_solved, tower_boss_defeated
             FROM player_saves WHERE user_id = ?1",
            [user_id],
            |row| {
                Ok(Self {
                    subspace_verified: row.get(0)?,
                    ortho_gate_unlocked: row.get(1)?,
                    mirror_puzzle_solved: row.get(2)?,
                    tower_boss_defeated: row.get(3)?,
                })
            },
        )
    }

    // Satu panel lantai 1 menyelesaikan dua latihan, jadi dua status disetel bersama.
    fn after(floor: u8, correct: bool) -> [(&'static str, bool); 4] {
        let mut next = [
            ("subspace_verified", false),
            ("ortho_gate_unlocked", false),
            ("mirror_puzzle_solved", false),
            ("tower_boss_defeated", false),
        ];
        if correct {
            match floor {
                1 => {
                    next[0].1 = true;
                    next[1].1 = true;
                }
                2 => next[2].1 = true,
                3 => next[3].1 = true,
                _ => {}
            }
        }
        next
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TowerAttempt {
    floor: u8,
    attempt_id: String,
    submitted_result: String,
    is_correct: bool,
}

impl TowerAttempt {
    fn validate(&self) -> Result<(), ApiError> {
        let invalid = || api_error(StatusCode::BAD_REQUEST, "Format percobaan menara tidak valid.");
        if !(1..=3).contains(&self.floor)
            || self.attempt_id.trim().is_empty()
            || self.attempt_id.len() > 128
            || self.submitted_result.len() > 4096
        {
            return Err(invalid());
        }
        let fields: Vec<String> =
            serde_json::from_str(&self.submitted_result).map_err(|_| invalid())?;
        if fields.is_empty() || fields.len() > 32 || fields.iter().any(|s| s.len() > 256) {
            return Err(invalid());
        }
        Ok(())
    }
}

// Urutan tingkat. Puncak hanya terbuka setelah kedua lantai selesai.
fn allows(floor: u8, flags: &TowerFlags) -> bool {
    match floor {
        1 => true,
        2 => flags.subspace_verified && flags.ortho_gate_unlocked,
        3 => flags.subspace_verified && flags.ortho_gate_unlocked && flags.mirror_puzzle_solved,
        _ => false,
    }
}

fn puzzle_code(floor: u8) -> &'static str {
    match floor {
        1 => "T1_SUBSPACE_ORTONORMAL",
        2 => "T2_TRANSFORM",
        _ => "T3_EIGEN",
    }
}

pub(super) async fn tower_attempt(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<TowerAttempt>,
) -> Result<Json<TowerFlags>, ApiError> {
    let user_id = session_user(&state, &headers)?;
    req.validate()?;
    tokio::task::spawn_blocking(move || {
        persist_attempt(&state.db, user_id, req, game_wasm::tower_check)
    })
    .await
    .map_err(internal_error)?
    .map(Json)
}

fn persist_attempt(
    db: &Mutex<Connection>,
    user_id: i64,
    req: TowerAttempt,
    verify: fn(u32, &str) -> bool,
) -> Result<TowerFlags, ApiError> {
    let mut conn = lock(db)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(internal_error)?;
    let flags = TowerFlags::load(&tx, user_id).map_err(internal_error)?;
    let prior: Option<(u8, String, bool)> = tx.query_row(
        "SELECT floor, submitted_result, reported_correct FROM tower_audit_logs WHERE user_id = ?1 AND attempt_id = ?2",
        params![user_id, req.attempt_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    ).optional().map_err(internal_error)?;
    if let Some((floor, result, reported)) = prior {
        if floor != req.floor || result != req.submitted_result || reported != req.is_correct {
            return Err(api_error(
                StatusCode::CONFLICT,
                "ID percobaan sudah dipakai untuk jawaban lain.",
            ));
        }
        return Ok(flags);
    }
    if !allows(req.floor, &flags) {
        return Err(api_error(
            StatusCode::CONFLICT,
            "Selesaikan tingkat sebelumnya terlebih dahulu.",
        ));
    }
    // Jawaban diverifikasi ulang dengan crate yang sama dengan WASM. Stub mahasiswa
    // yang belum diisi membuat verifikasi gagal tanpa membuka tingkat mana pun.
    let correct = req.is_correct
        && std::panic::catch_unwind(|| verify(u32::from(req.floor), &req.submitted_result))
            .map_err(|_| {
                api_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "Verifikasi menara belum tersedia. Lengkapi latihan di tower.rs lalu bangun ulang.",
                )
            })?;
    tx.execute(
        "INSERT INTO tower_audit_logs (user_id, floor, puzzle_code, attempt_id, submitted_result, reported_correct, is_correct)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![user_id, req.floor, puzzle_code(req.floor), req.attempt_id, req.submitted_result, req.is_correct, correct],
    )
    .map_err(internal_error)?;
    for (column, value) in TowerFlags::after(req.floor, correct) {
        // Status yang sudah terbuka tidak pernah ditutup kembali oleh jawaban keliru.
        tx.execute(
            &format!("UPDATE player_saves SET {column} = ?1, updated_at = CURRENT_TIMESTAMP WHERE user_id = ?2 AND {column} = 0"),
            params![value, user_id],
        )
        .map_err(internal_error)?;
    }
    let flags = TowerFlags::load(&tx, user_id).map_err(internal_error)?;
    tx.commit().map_err(internal_error)?;
    Ok(flags)
}

#[cfg(test)]
#[path = "tower_tests.rs"]
mod tests;
