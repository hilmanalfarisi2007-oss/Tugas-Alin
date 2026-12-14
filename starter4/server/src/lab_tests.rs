use super::*;

fn attempt(id: &str, room: u8, reported: bool) -> LabAttempt {
    LabAttempt {
        room,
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
    assert_eq!(
        persist_attempt(&db, alice, attempt("future", 2, true), accept)
            .unwrap_err()
            .0,
        StatusCode::CONFLICT
    );
    let wrong = persist_attempt(&db, alice, attempt("a", 1, false), accept).unwrap();
    assert!(!wrong.vault_unlocked);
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
    assert_eq!(
        persist_attempt(&db, alice, attempt("c", 1, true), unavailable)
            .unwrap_err()
            .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    let first = persist_attempt(&db, alice, attempt("c", 1, true), accept).unwrap();
    assert!(first.vault_unlocked && !first.spl_calibrated);
    let second = persist_attempt(&db, alice, attempt("d", 2, true), accept).unwrap();
    assert!(second.spl_calibrated && !second.lift_activated);
    assert_eq!(
        persist_attempt(&db, alice, attempt("c", 1, true), unavailable).unwrap(),
        second
    );
    assert!(
        persist_attempt(&db, alice, attempt("e", 3, true), accept)
            .unwrap()
            .lift_activated
    );
    assert!(
        persist_attempt(&db, alice, attempt("f", 4, true), accept)
            .unwrap()
            .skill_rank_verified
    );
    assert_eq!(
        persist_attempt(&db, bob, attempt("c", 1, false), accept).unwrap(),
        wrong
    );
    let conn = db.lock().unwrap();
    let counts: (i64, i64) = conn
        .query_row(
            "SELECT count(*), sum(is_correct) FROM spl_audit_logs WHERE user_id = ?1",
            [alice],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(counts, (6, 4));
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
    migrate_schema(&mut conn).unwrap();
    let db = Mutex::new(conn);
    assert!(
        persist_attempt(&db, user, attempt("before-restart", 1, true), accept)
            .unwrap()
            .vault_unlocked
    );
    // Reopen a save made by the server before migration 04 was renamed.
    assert_eq!(db.lock().unwrap().execute(
        "UPDATE schema_migrations SET name = '04_lab.sql' WHERE name = '04_basement_matrix_lab.sql'",
        [],
    ).unwrap(), 1);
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
    assert!(progress.lab.vault_unlocked && !progress.lab.spl_calibrated);
    let db = Mutex::new(conn);
    assert_eq!(
        persist_attempt(&db, user, attempt("before-restart", 1, true), unavailable).unwrap(),
        progress.lab
    );
    drop(db);
    std::fs::remove_file(path).unwrap();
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
        lab_attempt(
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
    let expected = serde_json::json!({"vault_unlocked":false,"spl_calibrated":false,"lift_activated":false,"skill_rank_verified":false});
    let flags = lab_attempt(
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
