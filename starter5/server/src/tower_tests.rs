use super::*;

fn attempt(id: &str, floor: u8, reported: bool) -> TowerAttempt {
    TowerAttempt {
        floor,
        attempt_id: id.into(),
        submitted_result: r#"["sample"]"#.into(),
        is_correct: reported,
    }
}

fn accept(_: u32, _: &str) -> bool {
    true
}
fn reject(_: u32, _: &str) -> bool {
    false
}
fn unavailable(_: u32, _: &str) -> bool {
    panic!("incomplete student exercise")
}

fn add_user(conn: &Connection, name: &str) -> i64 {
    conn.execute(
        "INSERT INTO users (username, password_hash) VALUES (?1, 'fixture')",
        [name],
    )
    .unwrap();
    let id = conn.last_insert_rowid();
    conn.execute("INSERT INTO player_saves (user_id) VALUES (?1)", [id])
        .unwrap();
    id
}

#[test]
fn ownership_order_verification_and_retries() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate_schema(&mut conn).unwrap();
    let alice = add_user(&conn, "alice");
    let bob = add_user(&conn, "bob");
    let db = Mutex::new(conn);
    // Lantai 2 dan puncak tertutup sampai tingkat sebelumnya terverifikasi.
    for floor in [2u8, 3u8] {
        assert_eq!(
            persist_attempt(&db, alice, attempt("future", floor, true), accept)
                .unwrap_err()
                .0,
            StatusCode::CONFLICT
        );
    }
    let wrong = persist_attempt(&db, alice, attempt("a", 1, false), accept).unwrap();
    assert!(!wrong.subspace_verified);
    assert_eq!(
        persist_attempt(&db, alice, attempt("a", 1, false), unavailable).unwrap(),
        wrong
    );
    assert_eq!(
        persist_attempt(&db, alice, attempt("a", 1, true), accept)
            .unwrap_err()
            .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        persist_attempt(&db, alice, attempt("b", 1, true), reject).unwrap(),
        wrong
    );
    // Latihan yang belum diisi tidak membuka tingkat dan tidak merusak server.
    assert_eq!(
        persist_attempt(&db, alice, attempt("c", 1, true), unavailable)
            .unwrap_err()
            .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    let first = persist_attempt(&db, alice, attempt("c", 1, true), accept).unwrap();
    assert!(first.subspace_verified && first.ortho_gate_unlocked);
    assert!(!first.mirror_puzzle_solved && !first.tower_boss_defeated);
    assert_eq!(
        persist_attempt(&db, alice, attempt("skip", 3, true), accept)
            .unwrap_err()
            .0,
        StatusCode::CONFLICT
    );
    let second = persist_attempt(&db, alice, attempt("d", 2, true), accept).unwrap();
    assert!(second.mirror_puzzle_solved && !second.tower_boss_defeated);
    assert_eq!(
        persist_attempt(&db, alice, attempt("c", 1, true), unavailable).unwrap(),
        second
    );
    let third = persist_attempt(&db, alice, attempt("e", 3, true), accept).unwrap();
    assert!(third.tower_boss_defeated);
    // Percobaan ulang atas panel yang sama tidak menggandakan baris audit.
    assert_eq!(
        persist_attempt(&db, alice, attempt("e", 3, true), unavailable).unwrap(),
        third
    );
    // Jawaban keliru pada tingkat yang sudah selesai tidak menutupnya kembali.
    let again = persist_attempt(&db, alice, attempt("f", 1, false), accept).unwrap();
    assert!(again.subspace_verified && again.tower_boss_defeated);
    // Akun lain tetap memiliki progresnya sendiri.
    assert_eq!(
        persist_attempt(&db, bob, attempt("c", 1, false), accept).unwrap(),
        wrong
    );
    let conn = db.lock().unwrap();
    let counts: (i64, i64) = conn
        .query_row(
            "SELECT count(*), sum(is_correct) FROM tower_audit_logs WHERE user_id = ?1",
            [alice],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    // a (keliru), b (ditolak), c, d, e, f = 6 baris; 3 di antaranya benar.
    // Percobaan c yang panik karena stub belum diisi tidak menyisipkan baris,
    // karena transaksinya dibatalkan.
    assert_eq!(counts, (6, 3));
    let codes: i64 = conn
        .query_row(
            "SELECT count(DISTINCT puzzle_code) FROM tower_audit_logs WHERE user_id = ?1 AND is_correct = 1",
            [alice],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(codes, 3);
}

#[test]
fn upgrades_an_existing_sprint3_save_and_reopens_it() {
    let mut nonce = [0u8; 16];
    OsRng.fill_bytes(&mut nonce);
    let path =
        std::env::temp_dir().join(format!("vector-valley-{:x}.db", u128::from_be_bytes(nonce)));
    let mut conn = Connection::open(&path).unwrap();
    conn.execute_batch(include_str!("../../migrations/01_init.sql"))
        .unwrap();
    conn.execute_batch(include_str!("../../migrations/03_weather_and_battle.sql"))
        .unwrap();
    conn.execute_batch("CREATE TABLE schema_migrations (name TEXT PRIMARY KEY, applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP);
        INSERT INTO schema_migrations(name) VALUES ('01_init.sql'), ('03_weather_and_battle.sql');").unwrap();
    let user = add_user(&conn, "returning");
    conn.execute(
        "UPDATE player_saves SET current_weather = 2 WHERE user_id = ?1",
        [user],
    )
    .unwrap();
    conn.execute("INSERT INTO player_catches VALUES (?1, 3)", [user])
        .unwrap();
    conn.execute("INSERT INTO battle_logs (user_id, battle_id, turn_no, encounter, action, enemy_action, player_hp, enemy_hp, outcome) VALUES (?1, 'battle', 1, 0, 'action', 'enemy', 1, 0, 'win')", [user]).unwrap();
    // Pelataran dari Sprint 3 sudah punya data; migrasi menara tidak boleh menghapusnya.
    migrate_schema(&mut conn).unwrap();
    let db = Mutex::new(conn);
    assert!(
        persist_attempt(&db, user, attempt("before-restart", 1, true), accept)
            .unwrap()
            .subspace_verified
    );
    // Menjalankan ulang server: berkas yang sama dibuka dan dimigrasi lagi tanpa efek samping.
    drop(db);
    let mut conn = Connection::open(&path).unwrap();
    migrate_schema(&mut conn).unwrap();
    let progress = read_progress(&conn, user).unwrap().state;
    assert_eq!((progress.weather, progress.catches), (2, vec![3]));
    assert_eq!(
        conn.query_row(
            "SELECT battle_id FROM battle_logs WHERE user_id = ?1",
            [user],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "battle"
    );
    assert!(progress.tower.subspace_verified && progress.tower.ortho_gate_unlocked);
    assert!(!progress.tower.mirror_puzzle_solved);
    let db = Mutex::new(conn);
    assert_eq!(
        persist_attempt(&db, user, attempt("before-restart", 1, true), unavailable).unwrap(),
        progress.tower
    );
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn invalid_payloads_and_unreachable_floors_are_rejected() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate_schema(&mut conn).unwrap();
    let user = add_user(&conn, "carol");
    let db = Mutex::new(conn);
    for bad in [
        r#"{"floor":0,"attempt_id":"x","submitted_result":"[\"a\"]","is_correct":true}"#,
        r#"{"floor":4,"attempt_id":"x","submitted_result":"[\"a\"]","is_correct":true}"#,
        r#"{"floor":1,"attempt_id":"","submitted_result":"[\"a\"]","is_correct":true}"#,
        r#"{"floor":1,"attempt_id":"x","submitted_result":"not json","is_correct":true}"#,
        r#"{"floor":1,"attempt_id":"x","submitted_result":"[]","is_correct":true}"#,
    ] {
        let parsed: Result<TowerAttempt, _> = serde_json::from_str(bad);
        let accepted = parsed.is_ok_and(|r| r.validate().is_ok());
        assert!(!accepted, "accepted: {bad}");
    }
    // Tidak ada baris audit untuk muatan yang ditolak.
    let n: i64 = db
        .lock()
        .unwrap()
        .query_row("SELECT count(*) FROM tower_audit_logs WHERE user_id = ?1", [user], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
    let _ = &db;
}

#[tokio::test]
async fn login_state_and_attempts_use_the_authenticated_session() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate_schema(&mut conn).unwrap();
    let app = Arc::new(AppState {
        db: Mutex::new(conn),
        sessions: Mutex::new(HashMap::new()),
        auth_slots: Semaphore::new(2),
    });
    assert_eq!(
        current_progress(State(app.clone()), HeaderMap::new())
            .await
            .err()
            .unwrap()
            .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        tower_attempt(
            State(app.clone()),
            HeaderMap::new(),
            Json(attempt("unowned", 1, false))
        )
        .await
        .unwrap_err()
        .0,
        StatusCode::UNAUTHORIZED
    );
    let (headers, created) = login_or_register(
        State(app.clone()),
        HeaderMap::new(),
        Json(Credentials {
            username: "new-player".into(),
            password: "fixture-password".into(),
        }),
    )
    .await
    .unwrap();
    let cookie = headers[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    assert!(cookie.starts_with(&format!("{SESSION_COOKIE}=")));
    let mut headers = HeaderMap::new();
    headers.insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
    let expected = serde_json::json!({"subspace_verified":false,"ortho_gate_unlocked":false,"mirror_puzzle_solved":false,"tower_boss_defeated":false});
    let flags = tower_attempt(
        State(app.clone()),
        headers.clone(),
        Json(attempt("mine", 1, false)),
    )
    .await
    .unwrap();
    assert_eq!(serde_json::to_value(flags.0).unwrap(), expected);
    let (_, saved) = current_progress(State(app), headers).await.unwrap();
    let saved = serde_json::to_value(saved.0).unwrap();
    assert_eq!(saved, serde_json::to_value(created.0).unwrap());
    for (field, value) in expected.as_object().unwrap() {
        assert_eq!(&saved["state"][field], value);
    }
    assert_eq!(saved["state"]["weather"], 0);
    assert_eq!(saved["state"]["catches"], serde_json::json!([]));
}
