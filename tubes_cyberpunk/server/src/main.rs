pub mod teleport;

use argon2::{
    password_hash::{
        Error as PasswordError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Argon2,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    routing::{get, post},
    Json, Router,
};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::{Arc, Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};
use teleport::{load_teleport_progress, teleport_handler, TeleportProgress};
use tokio::sync::Semaphore;
use tower_http::services::{ServeDir, ServeFile};

pub const SESSION_COOKIE: &str = "neo_jtk_protocol_eigen_session";
const SESSION_TTL_SECS: i64 = 12 * 60 * 60; // 12 jam Single Sign-On

pub type ApiError = (StatusCode, Json<ErrorResponse>);

pub struct AppState {
    pub db: Mutex<Connection>,
    pub auth_slots: Semaphore,
}

#[derive(Clone, Debug)]
pub struct AuthenticatedUser {
    pub user_id: i64,
    pub username: String,
}

#[derive(Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SessionResponse {
    pub username: String,
    pub state: TeleportProgress,
}

pub fn api_error(status: StatusCode, error: &'static str) -> ApiError {
    (status, Json(ErrorResponse { error }))
}

pub fn internal_error(error: impl std::fmt::Display) -> ApiError {
    eprintln!("[NEO-JTK SERVER ERROR] {error}");
    api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Terjadi kesalahan internal pada server mainframe.",
    )
}

pub fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, ApiError> {
    mutex.lock().map_err(internal_error)
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before UNIX_EPOCH")
        .as_secs() as i64
}

pub fn migrate_schema(conn: &mut Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            name TEXT PRIMARY KEY,
            applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        );",
    )?;

    for (name, sql) in [(
        "01_init_and_teleport.sql",
        include_str!("../../migrations/01_init_and_teleport.sql"),
    )] {
        let applied: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE name = ?1)",
            [name],
            |row| row.get(0),
        )?;
        if !applied {
            tx.execute_batch(sql)?;
            tx.execute("INSERT INTO schema_migrations (name) VALUES (?1)", [name])?;
        }
    }
    tx.commit()
}

pub fn build_router(state: Arc<AppState>, public_dir: &Path) -> Router {
    Router::new()
        .route("/api/register", post(register_account))
        .route("/api/login", post(login_account))
        .route("/api/logout", post(logout))
        .route("/api/session", get(current_session))
        .route("/api/sectors", get(sectors_manifest))
        .route("/api/teleport", post(teleport_handler))
        .route_service("/login", ServeFile::new(public_dir.join("login.html")))
        .route_service("/register", ServeFile::new(public_dir.join("register.html")))
        .fallback_service(ServeDir::new(public_dir))
        .with_state(state)
}

async fn sectors_manifest() -> Json<Vec<serde_json::Value>> {
    let raw = [
        stage1_firewall::sector_name(),
        stage2_chasm::sector_name(),
        stage3_plaza::sector_name(),
        stage4_vault::sector_name(),
        stage5_citadel::sector_name(),
    ];
    Json(
        raw.into_iter()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect(),
    )
}

#[tokio::main]
async fn main() {
    let server_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let db_path = server_dir.join("game.db");
    let public_dir = server_dir.join("../public");
    let port = std::env::var("NEO_JTK_PORT").map_or(43100, |val| {
        val.parse::<u16>()
            .expect("NEO_JTK_PORT harus berupa nomor port valid")
    });

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("Gagal mengikat port server");
    let bound_port = listener.local_addr().unwrap().port();

    let mut conn = Connection::open(&db_path).expect("Gagal membuka database SQLite game.db");
    migrate_schema(&mut conn).expect("Gagal menjalankan migrasi skema SQLite");

    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        auth_slots: Semaphore::new(4),
    });

    let app = build_router(state, &public_dir);

    println!("======================================================");
    println!("  NEO-JTK: PROTOCOL EIGEN — Unified Mainframe Server");
    println!("  Database SQLite : {}", db_path.display());
    println!("  Static Public   : {}", public_dir.display());
    println!("  URL Akses Game  : http://localhost:{bound_port}");
    println!("======================================================");

    axum::serve(listener, app).await.unwrap();
}

pub fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE && !value.is_empty()).then_some(value))
}

pub fn session_user(state: &AppState, headers: &HeaderMap) -> Result<AuthenticatedUser, ApiError> {
    let token = session_token(headers).ok_or_else(|| {
        api_error(
            StatusCode::UNAUTHORIZED,
            "Sesi Netrunner tidak ditemukan. Silakan login terlebih dahulu.",
        )
    })?;

    let now = unix_now();
    let conn = lock(&state.db)?;
    let _ = conn.execute("DELETE FROM user_sessions WHERE expires_at <= ?1", [now]);

    conn.query_row(
        "SELECT u.id, u.username
         FROM user_sessions s
         JOIN users u ON u.id = s.user_id
         WHERE s.token = ?1 AND s.expires_at > ?2",
        params![token, now],
        |row| {
            Ok(AuthenticatedUser {
                user_id: row.get(0)?,
                username: row.get(1)?,
            })
        },
    )
    .optional()
    .map_err(internal_error)?
    .ok_or_else(|| {
        api_error(
            StatusCode::UNAUTHORIZED,
            "Sesi berakhir. Silakan login kembali.",
        )
    })
}

fn find_user(conn: &Connection, username: &str) -> rusqlite::Result<Option<(i64, String)>> {
    conn.query_row(
        "SELECT id, password_hash FROM users WHERE username = ?1",
        [username],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

fn create_session_for_user(
    conn: &mut Connection,
    user_id: i64,
    username: String,
    previous_token: Option<String>,
) -> Result<(String, SessionResponse), ApiError> {
    let mut random = [0u8; 32];
    OsRng.try_fill_bytes(&mut random).map_err(internal_error)?;
    let token = SaltString::encode_b64(&random)
        .map_err(internal_error)?
        .to_string();
    let now = unix_now();
    let expires_at = now + SESSION_TTL_SECS;

    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(internal_error)?;
    tx.execute("DELETE FROM user_sessions WHERE expires_at <= ?1", [now])
        .map_err(internal_error)?;
    if let Some(prev) = previous_token {
        tx.execute("DELETE FROM user_sessions WHERE token = ?1", [prev])
            .map_err(internal_error)?;
    }
    tx.execute(
        "INSERT INTO player_saves (user_id) VALUES (?1) ON CONFLICT (user_id) DO NOTHING",
        [user_id],
    )
    .map_err(internal_error)?;
    tx.execute(
        "INSERT INTO user_sessions (token, user_id, expires_at) VALUES (?1, ?2, ?3)",
        params![token, user_id, expires_at],
    )
    .map_err(internal_error)?;

    let progress = load_teleport_progress(&tx, user_id).map_err(internal_error)?;
    tx.commit().map_err(internal_error)?;

    Ok((
        token,
        SessionResponse {
            username,
            state: progress,
        },
    ))
}

fn register_and_issue_session(
    db: &Mutex<Connection>,
    req: Credentials,
    previous_token: Option<String>,
) -> Result<(String, SessionResponse), ApiError> {
    let username = req.username.trim().to_string();
    {
        let conn = lock(db)?;
        if find_user(&conn, &username).map_err(internal_error)?.is_some() {
            return Err(api_error(
                StatusCode::CONFLICT,
                "ID Netrunner sudah terdaftar. Silakan gunakan menu Login.",
            ));
        }
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(req.password.as_bytes(), &salt)
        .map_err(internal_error)?
        .to_string();

    let mut conn = lock(db)?;
    let inserted = conn
        .execute(
            "INSERT INTO users (username, password_hash) VALUES (?1, ?2)
             ON CONFLICT (username) DO NOTHING",
            params![username, hash],
        )
        .map_err(internal_error)?;

    if inserted == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ID Netrunner sudah terdaftar. Silakan gunakan menu Login.",
        ));
    }

    let (user_id, _) = find_user(&conn, &username)
        .map_err(internal_error)?
        .ok_or_else(|| internal_error("Akun gagal dimuat setelah registrasi"))?;

    create_session_for_user(&mut conn, user_id, username, previous_token)
}

fn login_and_issue_session(
    db: &Mutex<Connection>,
    req: Credentials,
    previous_token: Option<String>,
) -> Result<(String, SessionResponse), ApiError> {
    let username = req.username.trim().to_string();
    let (user_id, stored_hash) = {
        let conn = lock(db)?;
        find_user(&conn, &username)
            .map_err(internal_error)?
            .ok_or_else(|| {
                api_error(
                    StatusCode::UNAUTHORIZED,
                    "ID Netrunner belum terdaftar. Silakan daftarkan akun terlebih dahulu.",
                )
            })?
    };

    let parsed_hash = PasswordHash::new(&stored_hash).map_err(internal_error)?;
    match Argon2::default().verify_password(req.password.as_bytes(), &parsed_hash) {
        Ok(()) => (),
        Err(PasswordError::Password) => {
            return Err(api_error(
                StatusCode::UNAUTHORIZED,
                "Kode akses (password) salah.",
            ));
        }
        Err(err) => return Err(internal_error(err)),
    }

    let mut conn = lock(db)?;
    create_session_for_user(&mut conn, user_id, username, previous_token)
}

fn build_session_cookie_headers(token: &str) -> Result<HeaderMap, ApiError> {
    let cookie = format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={SESSION_TTL_SECS}"
    );
    let mut response_headers = HeaderMap::new();
    response_headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(internal_error)?,
    );
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response_headers)
}

fn validate_credentials(req: &Credentials) -> Result<(), ApiError> {
    if req.username.trim().is_empty() || req.password.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ID Netrunner dan kode akses (password) wajib diisi.",
        ));
    }
    Ok(())
}

async fn register_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<Credentials>,
) -> Result<(HeaderMap, Json<SessionResponse>), ApiError> {
    validate_credentials(&req)?;
    let prev_token = session_token(&headers).map(str::to_owned);
    let auth_state = Arc::clone(&state);
    let (token, response) = tokio::task::spawn_blocking(move || {
        let _permit = auth_state.auth_slots.try_acquire().map_err(|_| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Mainframe sedang penuh. Coba sesaat lagi.",
            )
        })?;
        register_and_issue_session(&auth_state.db, req, prev_token)
    })
    .await
    .map_err(internal_error)??;

    Ok((build_session_cookie_headers(&token)?, Json(response)))
}

async fn login_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<Credentials>,
) -> Result<(HeaderMap, Json<SessionResponse>), ApiError> {
    validate_credentials(&req)?;
    let prev_token = session_token(&headers).map(str::to_owned);
    let auth_state = Arc::clone(&state);
    let (token, response) = tokio::task::spawn_blocking(move || {
        let _permit = auth_state.auth_slots.try_acquire().map_err(|_| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Mainframe sedang penuh. Coba login sesaat lagi.",
            )
        })?;
        login_and_issue_session(&auth_state.db, req, prev_token)
    })
    .await
    .map_err(internal_error)??;

    Ok((build_session_cookie_headers(&token)?, Json(response)))
}

async fn current_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<(HeaderMap, Json<SessionResponse>), ApiError> {
    let user = session_user(&state, &headers)?;
    let progress = {
        let conn = lock(&state.db)?;
        load_teleport_progress(&conn, user.user_id).map_err(internal_error)?
    };
    let mut response_headers = HeaderMap::new();
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok((
        response_headers,
        Json(SessionResponse {
            username: user.username,
            state: progress,
        }),
    ))
}

async fn logout(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<HeaderMap, ApiError> {
    if let Some(token) = session_token(&headers) {
        let conn = lock(&state.db)?;
        conn.execute("DELETE FROM user_sessions WHERE token = ?1", [token])
            .map_err(internal_error)?;
    }
    let clear_cookie =
        format!("{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0");
    let mut response_headers = HeaderMap::new();
    response_headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&clear_cookie).map_err(internal_error)?,
    );
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response_headers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use teleport::{apply_teleport, TeleportRequest};

    fn test_state() -> Arc<AppState> {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate_schema(&mut conn).unwrap();
        Arc::new(AppState {
            db: Mutex::new(conn),
            auth_slots: Semaphore::new(4),
        })
    }

    fn cookie_header(set_cookie_headers: &HeaderMap) -> HeaderMap {
        let raw = set_cookie_headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        assert!(raw.starts_with(&format!("{SESSION_COOKIE}=")));
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_str(raw).unwrap());
        h
    }

    #[tokio::test]
    async fn must_register_before_login_and_sso_lifecycle_works() {
        let state = test_state();

        // 1. Login dengan akun yang belum terdaftar -> WAJIB DITOLAK (401)
        let unregistered_err = login_account(
            State(state.clone()),
            HeaderMap::new(),
            Json(Credentials {
                username: "netrunner-052".into(),
                password: "Cyber-Eigen-2026!".into(),
            }),
        )
        .await
        .unwrap_err();
        assert_eq!(unregistered_err.0, StatusCode::UNAUTHORIZED);
        assert!(unregistered_err.1.error.contains("belum terdaftar"));

        // 2. Daftarkan akun baru -> Berhasil (200) & mulai di Stage 1
        let (reg_headers, body) = register_account(
            State(state.clone()),
            HeaderMap::new(),
            Json(Credentials {
                username: "netrunner-052".into(),
                password: "Cyber-Eigen-2026!".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(body.0.username, "netrunner-052");
        assert_eq!(
            body.0.state,
            TeleportProgress {
                current_stage: 1,
                unlocked_stage: 1
            }
        );

        // 3. Daftar ulang dengan username yang sama -> Ditolak (409 Conflict)
        let dup_err = register_account(
            State(state.clone()),
            HeaderMap::new(),
            Json(Credentials {
                username: "netrunner-052".into(),
                password: "Another-Password!".into(),
            }),
        )
        .await
        .unwrap_err();
        assert_eq!(dup_err.0, StatusCode::CONFLICT);

        // 4. Logout sesi registrasi
        let auth_headers = cookie_header(&reg_headers);
        let _ = logout(State(state.clone()), auth_headers.clone())
            .await
            .unwrap();
        assert_eq!(
            current_session(State(state.clone()), auth_headers)
                .await
                .unwrap_err()
                .0,
            StatusCode::UNAUTHORIZED
        );

        // 5. Login dengan password salah -> Ditolak (401)
        assert_eq!(
            login_account(
                State(state.clone()),
                HeaderMap::new(),
                Json(Credentials {
                    username: "netrunner-052".into(),
                    password: "wrong-password".into(),
                }),
            )
            .await
            .unwrap_err()
            .0,
            StatusCode::UNAUTHORIZED
        );

        // 6. Login dengan akun terdaftar & password benar -> Berhasil (200)
        let (login_headers, login_body) = login_account(
            State(state.clone()),
            HeaderMap::new(),
            Json(Credentials {
                username: "netrunner-052".into(),
                password: "Cyber-Eigen-2026!".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(login_body.0.username, "netrunner-052");

        let (_, session_info) = current_session(State(state), cookie_header(&login_headers))
            .await
            .unwrap();
        assert_eq!(session_info.0.username, "netrunner-052");
    }

    #[tokio::test]
    async fn teleport_unlocks_sequentially_and_blocks_locked_sectors() {
        let state = test_state();
        let (set_headers, _) = register_account(
            State(state.clone()),
            HeaderMap::new(),
            Json(Credentials {
                username: "hilman".into(),
                password: "Secret-123!".into(),
            }),
        )
        .await
        .unwrap();
        let user = session_user(&state, &cookie_header(&set_headers)).unwrap();

        assert_eq!(
            apply_teleport(
                &state,
                user.user_id,
                TeleportRequest {
                    target_stage: 3,
                    unlock_target: true,
                }
            )
            .unwrap_err()
            .0,
            StatusCode::CONFLICT
        );

        let p2 = apply_teleport(
            &state,
            user.user_id,
            TeleportRequest {
                target_stage: 2,
                unlock_target: true,
            },
        )
        .unwrap();
        assert_eq!(
            p2,
            TeleportProgress {
                current_stage: 2,
                unlocked_stage: 2
            }
        );

        let p1 = apply_teleport(
            &state,
            user.user_id,
            TeleportRequest {
                target_stage: 1,
                unlock_target: false,
            },
        )
        .unwrap();
        assert_eq!(
            p1,
            TeleportProgress {
                current_stage: 1,
                unlocked_stage: 2
            }
        );
    }
}
