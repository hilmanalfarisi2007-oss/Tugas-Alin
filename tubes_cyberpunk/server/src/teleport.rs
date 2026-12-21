use crate::{api_error, internal_error, lock, session_user, ApiError, AppState};
use axum::{extract::State, http::{HeaderMap, StatusCode}, Json};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TeleportProgress {
    pub current_stage: u8,
    pub unlocked_stage: u8,
}

#[derive(Debug, Deserialize)]
pub struct TeleportRequest {
    pub target_stage: u8,
    #[serde(default)]
    pub unlock_target: bool,
}

pub fn load_teleport_progress(conn: &Connection, user_id: i64) -> rusqlite::Result<TeleportProgress> {
    conn.query_row(
        "SELECT current_stage, unlocked_stage FROM player_saves WHERE user_id = ?1",
        [user_id],
        |row| {
            Ok(TeleportProgress {
                current_stage: row.get(0)?,
                unlocked_stage: row.get(1)?,
            })
        },
    )
}

pub async fn teleport_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<TeleportRequest>,
) -> Result<Json<TeleportProgress>, ApiError> {
    let user = session_user(&state, &headers)?;
    tokio::task::spawn_blocking(move || apply_teleport(&state, user.user_id, req))
        .await
        .map_err(internal_error)?
        .map(Json)
}

pub fn apply_teleport(
    state: &AppState,
    user_id: i64,
    req: TeleportRequest,
) -> Result<TeleportProgress, ApiError> {
    if !(1..=5).contains(&req.target_stage) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Sektor tujuan harus bernilai antara 1 sampai 5.",
        ));
    }

    let mut conn = lock(&state.db)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(internal_error)?;
    let current = load_teleport_progress(&tx, user_id).map_err(internal_error)?;

    let new_unlocked = if req.unlock_target && req.target_stage == current.unlocked_stage + 1 {
        req.target_stage
    } else {
        current.unlocked_stage
    };

    if req.target_stage > new_unlocked {
        return Err(api_error(
            StatusCode::CONFLICT,
            "Sektor tujuan masih terkunci. Selesaikan sektor sebelumnya terlebih dahulu.",
        ));
    }

    tx.execute(
        "UPDATE player_saves
         SET unlocked_stage = ?1, current_stage = ?2, updated_at = CURRENT_TIMESTAMP
         WHERE user_id = ?3",
        params![new_unlocked, req.target_stage, user_id],
    )
    .map_err(internal_error)?;

    let updated = load_teleport_progress(&tx, user_id).map_err(internal_error)?;
    tx.commit().map_err(internal_error)?;
    Ok(updated)
}
