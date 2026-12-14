use super::*;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(super) struct LabFlags {
    vault_unlocked: bool,
    spl_calibrated: bool,
    lift_activated: bool,
    skill_rank_verified: bool,
}

impl LabFlags {
    pub(super) fn load(conn: &Connection, user_id: i64) -> rusqlite::Result<Self> {
        conn.query_row(
            "SELECT vault_unlocked, spl_calibrated, lift_activated, skill_rank_verified
             FROM player_saves WHERE user_id = ?1",
            [user_id],
            |row| {
                Ok(Self {
                    vault_unlocked: row.get(0)?,
                    spl_calibrated: row.get(1)?,
                    lift_activated: row.get(2)?,
                    skill_rank_verified: row.get(3)?,
                })
            },
        )
    }

    fn allows(&self, room: u8) -> bool {
        match room {
            1 => true,
            2 => self.vault_unlocked,
            3 => self.vault_unlocked && self.spl_calibrated,
            4 => self.vault_unlocked && self.spl_calibrated && self.lift_activated,
            _ => false,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LabAttempt {
    room: u8,
    attempt_id: String,
    submitted_result: String,
    is_correct: bool,
}

impl LabAttempt {
    fn validate(&self) -> Result<(), ApiError> {
        let invalid = || api_error(StatusCode::BAD_REQUEST, "Format percobaan lab tidak valid.");
        if !(1..=4).contains(&self.room)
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

pub(super) async fn lab_attempt(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<LabAttempt>,
) -> Result<Json<LabFlags>, ApiError> {
    let user_id = session_user(&state, &headers)?;
    req.validate()?;
    tokio::task::spawn_blocking(move || {
        persist_attempt(&state.db, user_id, req, game_wasm::lab_check)
    })
    .await
    .map_err(internal_error)?
    .map(Json)
}

fn persist_attempt(
    db: &Mutex<Connection>,
    user_id: i64,
    req: LabAttempt,
    verify: fn(u32, &str) -> bool,
) -> Result<LabFlags, ApiError> {
    let mut conn = lock(db)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(internal_error)?;
    let flags = LabFlags::load(&tx, user_id).map_err(internal_error)?;
    let prior: Option<(u8, String, bool)> = tx.query_row(
        "SELECT room, submitted_result, reported_correct FROM spl_audit_logs WHERE user_id = ?1 AND attempt_id = ?2",
        params![user_id, req.attempt_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    ).optional().map_err(internal_error)?;
    if let Some((room, result, reported)) = prior {
        if room != req.room || result != req.submitted_result || reported != req.is_correct {
            return Err(api_error(
                StatusCode::CONFLICT,
                "ID percobaan sudah dipakai untuk jawaban lain.",
            ));
        }
        return Ok(flags);
    }
    if !flags.allows(req.room) {
        return Err(api_error(
            StatusCode::CONFLICT,
            "Selesaikan ruang sebelumnya terlebih dahulu.",
        ));
    }
    let (code, flag) = match req.room {
        1 => ("B1_INVERSE", "vault_unlocked"),
        2 => ("B2_SPL", "spl_calibrated"),
        3 => ("B3_CROSS", "lift_activated"),
        4 => ("B4_RANK", "skill_rank_verified"),
        _ => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "Nomor ruang tidak valid.",
            ))
        }
    };
    let correct = req.is_correct
        && std::panic::catch_unwind(|| verify(u32::from(req.room), &req.submitted_result))
            .map_err(|_| {
                api_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "Verifikasi lab belum tersedia. Periksa modul praktikum.",
                )
            })?;
    tx.execute(
        "INSERT INTO spl_audit_logs (user_id, room, puzzle_code, attempt_id, submitted_result, reported_correct, is_correct)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![user_id, req.room, code, req.attempt_id, req.submitted_result, req.is_correct, correct],
    ).map_err(internal_error)?;
    if correct {
        tx.execute(&format!("UPDATE player_saves SET {flag} = 1, updated_at = CURRENT_TIMESTAMP WHERE user_id = ?1 AND {flag} = 0"), [user_id]).map_err(internal_error)?;
    }
    let flags = LabFlags::load(&tx, user_id).map_err(internal_error)?;
    tx.commit().map_err(internal_error)?;
    Ok(flags)
}

#[cfg(test)]
#[path = "lab_tests.rs"]
mod tests;
