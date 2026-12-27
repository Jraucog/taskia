#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use taskia_server::config::ServerConfig;
use taskia_server::{AppState, build_router, init_db, seed_default_data};
use tower::ServiceExt;

async fn setup_app() -> (Router, SqlitePool) {
    let config = ServerConfig::for_testing();
    let pool = init_db(&config.database_url).await.expect("init memory db");
    seed_default_data(&pool).await.expect("seed defaults");
    let app = build_router(AppState {
        pool: pool.clone(),
        config,
    });
    (app, pool)
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value, axum::http::HeaderMap) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = if let Some(payload) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload.to_string()))
            .expect("build req")
    } else {
        builder.body(Body::empty()).expect("build req")
    };

    let response = app.clone().oneshot(req).await.expect("oneshot");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, parsed, headers)
}

async fn register_user(
    app: &Router,
    username: &str,
    email: &str,
    password: &str,
) -> (String, String, i64) {
    let (status, body, _) = send_json(
        app,
        Method::POST,
        "/api/auth/register/",
        None,
        Some(json!({ "username": username, "email": email, "password": password })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register failed: {body}");
    let access = body["tokens"]["access"]
        .as_str()
        .expect("access")
        .to_owned();
    let refresh = body["tokens"]["refresh"]
        .as_str()
        .expect("refresh")
        .to_owned();
    let id = body["user"]["id"].as_i64().expect("user id");
    (access, refresh, id)
}

#[tokio::test]
async fn auth_register_login_refresh_and_me_preferences_flow() {
    let (app, _) = setup_app().await;

    // Reject weak / numeric / short passwords
    let (st_short, _, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/register/",
        None,
        Some(json!({ "username": "bad1", "password": "123" })),
    )
    .await;
    assert_eq!(st_short, StatusCode::BAD_REQUEST);

    let (st_num, _, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/register/",
        None,
        Some(json!({ "username": "bad2", "password": "12345678" })),
    )
    .await;
    assert_eq!(st_num, StatusCode::BAD_REQUEST);

    // Valid register
    let (access, refresh, _) =
        register_user(&app, "joshua", "joshua@taskia.app", "UltraPass99!").await;

    // Duplicate username rejected
    let (st_dup, _, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/register/",
        None,
        Some(json!({ "username": "joshua", "password": "AnotherPassword99!" })),
    )
    .await;
    assert_eq!(st_dup, StatusCode::BAD_REQUEST);

    // Login valid & invalid
    let (st_bad_login, _, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/login/",
        None,
        Some(json!({ "username": "joshua", "password": "WrongPassword!" })),
    )
    .await;
    assert_eq!(st_bad_login, StatusCode::UNAUTHORIZED);

    let (st_login, login_body, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/login/",
        None,
        Some(json!({ "username": "joshua", "password": "UltraPass99!" })),
    )
    .await;
    assert_eq!(st_login, StatusCode::OK);
    assert!(login_body["tokens"]["access"].as_str().is_some());

    // Refresh token
    let (st_ref, ref_body, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/refresh/",
        None,
        Some(json!({ "refresh": refresh })),
    )
    .await;
    assert_eq!(st_ref, StatusCode::OK);
    assert!(ref_body["access"].as_str().is_some());

    // GET /api/auth/me/ creates preference
    let (st_me, me_body, _) =
        send_json(&app, Method::GET, "/api/auth/me/", Some(&access), None).await;
    assert_eq!(st_me, StatusCode::OK);
    assert_eq!(me_body["username"], "joshua");
    assert!(me_body["coach_preference"].is_object());

    // POST /api/auth/me/ updates coach preference
    let (st_upd, upd_body, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/me/",
        Some(&access),
        Some(json!({ "coach_id": 2, "notifications_enabled": true, "intensity_level": 2 })),
    )
    .await;
    assert_eq!(st_upd, StatusCode::OK);
    assert_eq!(upd_body["coach_preference"]["coach"], 2);
    assert_eq!(upd_body["coach_preference"]["notifications_enabled"], true);
    assert_eq!(upd_body["coach_preference"]["intensity_level"], 2);
    assert_eq!(
        upd_body["coach_preference"]["coach_details"]["slug"],
        "marco-aurelio"
    );
}

#[tokio::test]
async fn coaches_and_programs_catalog_inject_and_enroll() {
    let (app, _) = setup_app().await;

    // Public endpoints (AllowAny)
    let (st_c, coaches, headers) = send_json(&app, Method::GET, "/api/coaches/", None, None).await;
    assert_eq!(st_c, StatusCode::OK);
    assert_eq!(coaches.as_array().expect("array").len(), 3);
    assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
    assert_eq!(headers.get("x-frame-options").unwrap(), "DENY");

    let (st_p, programs, _) = send_json(&app, Method::GET, "/api/programs/", None, None).await;
    assert_eq!(st_p, StatusCode::OK);
    assert_eq!(programs.as_array().expect("array").len(), 13);

    let (access, _, _) = register_user(&app, "athlete", "ath@taskia.app", "StrongPass99!").await;

    // Inject custom program
    let (st_inj, injected, _) = send_json(
        &app,
        Method::POST,
        "/api/programs/inject/",
        Some(&access),
        Some(json!({
            "title": "Movilidad 14D",
            "description": "Protocolo de tobillo y cadera",
            "category": "Movilidad",
            "duration_days": 14,
            "items": [
                { "title": "Dorsiflexión", "habit_type": "numeric", "target_value": 3.0, "unit": "series", "estimated_minutes": 10 }
            ]
        })),
    )
    .await;
    assert_eq!(st_inj, StatusCode::CREATED);
    let prog_id = injected["id"].as_i64().expect("prog id");

    // Enroll
    let (st_enr, enrolled, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/programs/{prog_id}/enroll/"),
        Some(&access),
        Some(json!({})),
    )
    .await;
    assert_eq!(st_enr, StatusCode::OK);
    assert_eq!(enrolled["created_habits_count"], 1);
    assert_eq!(enrolled["habits"][0], "[Movilidad 14D] Dorsiflexión");
}

#[tokio::test]
async fn habits_crud_toggle_sharing_plan_inheritance_and_metrics() {
    let (app, _) = setup_app().await;
    let (tok_joshua, _, _) = register_user(&app, "joshua", "j@taskia.app", "StrongPass99!").await;
    let (tok_maria, _, _) = register_user(&app, "maria", "m@taskia.app", "StrongPass99!").await;
    let (tok_carlos, _, _) = register_user(&app, "carlos", "c@taskia.app", "StrongPass99!").await;

    // Create single habit
    let (st_create, h1, _) = send_json(
        &app,
        Method::POST,
        "/api/habits/",
        Some(&tok_joshua),
        Some(json!({
            "title": "Leche sin lactosa",
            "habit_type": "boolean",
            "target_value": 1.0,
            "sla_target_percent": 85
        })),
    )
    .await;
    assert_eq!(st_create, StatusCode::CREATED);
    let h1_id = h1["id"].as_i64().expect("h1 id");

    // Carlos cannot view Joshua's private habit
    let (st_priv, _, _) = send_json(
        &app,
        Method::GET,
        &format!("/api/habits/{h1_id}/"),
        Some(&tok_carlos),
        None,
    )
    .await;
    assert_eq!(st_priv, StatusCode::NOT_FOUND);

    // Share single habit with Maria
    let (st_sh, sh_body, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/habits/{h1_id}/share/"),
        Some(&tok_joshua),
        Some(json!({ "username": "maria", "action": "add" })),
    )
    .await;
    assert_eq!(st_sh, StatusCode::OK);
    assert!(
        sh_body["shared_with"]
            .as_array()
            .unwrap()
            .contains(&json!("maria"))
    );

    // Maria cannot re-share, patch, or delete Joshua's habit (owner-only -> 403)
    let (st_forb, _, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/habits/{h1_id}/share/"),
        Some(&tok_maria),
        Some(json!({ "username": "carlos", "action": "add" })),
    )
    .await;
    assert_eq!(st_forb, StatusCode::FORBIDDEN);

    let (st_forb_patch, _, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/habits/{h1_id}/"),
        Some(&tok_maria),
        Some(json!({ "title": "Hijacked" })),
    )
    .await;
    assert_eq!(st_forb_patch, StatusCode::FORBIDDEN);

    let (st_forb_del, _, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/habits/{h1_id}/"),
        Some(&tok_maria),
        None,
    )
    .await;
    assert_eq!(st_forb_del, StatusCode::FORBIDDEN);

    // Maria sees & toggles shared habit
    let (st_tog, tog_body, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/habits/{h1_id}/toggle_today/"),
        Some(&tok_maria),
        Some(json!({})),
    )
    .await;
    assert_eq!(st_tog, StatusCode::OK);
    assert_eq!(tog_body["completed"], true);

    // Joshua sees Maria's completion on today endpoint
    let (today_status, today_list, _) = send_json(
        &app,
        Method::GET,
        "/api/habits/today/",
        Some(&tok_joshua),
        None,
    )
    .await;
    assert_eq!(today_status, StatusCode::OK);
    let found = today_list
        .as_array()
        .unwrap()
        .iter()
        .find(|h| h["id"] == h1_id)
        .unwrap();
    assert_eq!(found["today_log"]["completed"], true);

    // Share entire plan + verify collaborator auto-inheritance
    for title in ["[Supermercado] Manzanas", "[Supermercado] Pan integral"] {
        let (st, _, _) = send_json(
            &app,
            Method::POST,
            "/api/habits/",
            Some(&tok_joshua),
            Some(json!({ "title": title })),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
    }

    let (plan_share_status, plan_share_body, _) = send_json(
        &app,
        Method::POST,
        "/api/habits/share_plan/",
        Some(&tok_joshua),
        Some(json!({ "plan_name": "Supermercado", "username": "maria", "action": "add" })),
    )
    .await;
    assert_eq!(plan_share_status, StatusCode::OK);
    assert_eq!(plan_share_body["updated_tasks_count"], 2);

    // Auto-inheritance on newly created habit in same plan
    let (st_inh, inh_habit, _) = send_json(
        &app,
        Method::POST,
        "/api/habits/",
        Some(&tok_joshua),
        Some(json!({ "title": "[Supermercado] Café" })),
    )
    .await;
    assert_eq!(st_inh, StatusCode::CREATED);
    assert!(
        inh_habit["shared_with_usernames"]
            .as_array()
            .unwrap()
            .contains(&json!("maria"))
    );

    // Numeric step mode + metrics summary
    let (st_num, num_h, _) = send_json(
        &app,
        Method::POST,
        "/api/habits/",
        Some(&tok_joshua),
        Some(json!({ "title": "Agua", "habit_type": "numeric", "target_value": 4.0, "unit": "vasos" })),
    )
    .await;
    assert_eq!(st_num, StatusCode::CREATED);
    let num_id = num_h["id"].as_i64().unwrap();

    let (st_step, step_res, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/habits/{num_id}/toggle_today/"),
        Some(&tok_joshua),
        Some(json!({ "step": 2.0 })),
    )
    .await;
    assert_eq!(st_step, StatusCode::OK);
    assert_eq!(step_res["value"], 2.0);
    assert_eq!(step_res["completed"], false);

    let (st_m, metrics, _) = send_json(
        &app,
        Method::GET,
        "/api/metrics/summary/",
        Some(&tok_joshua),
        None,
    )
    .await;
    assert_eq!(st_m, StatusCode::OK);
    assert_eq!(metrics["total_active_habits"], 5);
    assert_eq!(metrics["completed_today"], 1);
}

#[tokio::test]
async fn sequential_program_auto_resets_when_previous_day_missed() {
    let (app, pool) = setup_app().await;
    let (tok, _, user_id) =
        register_user(&app, "tracy_runner", "tracy@taskia.app", "StrongPass99!").await;

    // Inject 21-day sequential program
    let items: Vec<Value> = (0..21)
        .map(|i| json!({ "title": format!("Dia {}", i + 1), "day_offset": i, "habit_type": "boolean", "target_value": 1.0 }))
        .collect();
    let (st_inj, prog, _) = send_json(
        &app,
        Method::POST,
        "/api/programs/inject/",
        Some(&tok),
        Some(json!({
            "title": "Reto 21 Días Test",
            "duration_days": 21,
            "items": items
        })),
    )
    .await;
    assert_eq!(st_inj, StatusCode::CREATED);
    let prog_id = prog["id"].as_i64().unwrap();

    let three_days_ago = (Utc::now().date_naive() - Duration::days(3))
        .format("%Y-%m-%d")
        .to_string();
    let (st_enr, enr, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/programs/{prog_id}/enroll/"),
        Some(&tok),
        Some(json!({ "start_date": three_days_ago })),
    )
    .await;
    assert_eq!(st_enr, StatusCode::OK);
    let enrollment_id = enr["enrollment_id"].as_i64().unwrap();

    // Call GET /api/habits/today/ -> must auto-reset start_date to today and return Dia 1
    let (st_tod, tod_habits, _) =
        send_json(&app, Method::GET, "/api/habits/today/", Some(&tok), None).await;
    assert_eq!(st_tod, StatusCode::OK);
    let titles: Vec<&str> = tod_habits
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|h| h["title"].as_str())
        .collect();
    assert!(titles.contains(&"[Reto 21 Días Test] Dia 1"));

    let today_str = Utc::now().date_naive().format("%Y-%m-%d").to_string();
    let stored_start: (String,) =
        sqlx::query_as("SELECT start_date FROM program_enrollments WHERE id = ? AND user_id = ?")
            .bind(enrollment_id)
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored_start.0, today_str);
}

#[tokio::test]
async fn openapi_schema_swagger_docs_and_health_endpoints_work() {
    let (app, _) = setup_app().await;

    let (st_h, health, _) = send_json(&app, Method::GET, "/api/health/", None, None).await;
    assert_eq!(st_h, StatusCode::OK);
    assert_eq!(health["status"], "ok");

    let (st_s, schema, _) = send_json(&app, Method::GET, "/api/schema/", None, None).await;
    assert_eq!(st_s, StatusCode::OK);
    assert_eq!(schema["openapi"], "3.1.0");

    let (st_d, docs, _) = send_json(&app, Method::GET, "/api/docs/", None, None).await;
    assert_eq!(st_d, StatusCode::OK);
    assert!(docs.as_str().unwrap_or_default().contains("swagger-ui"));
}

#[tokio::test]
async fn rate_limiting_blocks_burst_traffic_with_429() {
    let mut config = ServerConfig::for_testing();
    config.anon_rate_limit_per_min = 3;
    let pool = init_db(&config.database_url).await.expect("init db");
    let app = build_router(AppState { pool, config });

    for _ in 0..3 {
        let (st, _, _) = send_json(&app, Method::GET, "/api/health/", None, None).await;
        assert_eq!(st, StatusCode::OK);
    }
    let (st_limited, _, _) = send_json(&app, Method::GET, "/api/health/", None, None).await;
    assert_eq!(st_limited, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn habit_patch_delete_and_legacy_django_password_upgrade() {
    let (app, pool) = setup_app().await;
    let (tok, _, _) = register_user(&app, "patcher", "p@taskia.app", "StrongPass99!").await;

    let (st_c, created, _) = send_json(
        &app,
        Method::POST,
        "/api/habits/",
        Some(&tok),
        Some(json!({ "title": "Original", "sla_target_percent": 80 })),
    )
    .await;
    assert_eq!(st_c, StatusCode::CREATED);
    let hid = created["id"].as_i64().unwrap();

    let (st_p, patched, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/habits/{hid}/"),
        Some(&tok),
        Some(json!({ "title": "Actualizado", "sla_target_percent": 90 })),
    )
    .await;
    assert_eq!(st_p, StatusCode::OK);
    assert_eq!(patched["title"], "Actualizado");
    assert_eq!(patched["sla_target_percent"], 90);

    let (st_d, _, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/habits/{hid}/"),
        Some(&tok),
        None,
    )
    .await;
    assert_eq!(st_d, StatusCode::NO_CONTENT);

    // Insert a legacy Django PBKDF2-SHA256 user and verify transparent upgrade to Argon2id on login
    let mut derived = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<sha2::Sha256>(b"DjangoPass99!", b"somesalt", 5000, &mut derived);
    let legacy_hash = format!(
        "pbkdf2_sha256$5000$somesalt${}",
        base64::Engine::encode(&base64::engine::general_purpose::STANDARD, derived)
    );
    sqlx::query(
        "INSERT INTO users (username, email, password_hash) VALUES ('legacy_u', 'l@t.app', ?)",
    )
    .bind(&legacy_hash)
    .execute(&pool)
    .await
    .unwrap();

    let (st_l, _, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/login/",
        None,
        Some(json!({ "username": "legacy_u", "password": "DjangoPass99!" })),
    )
    .await;
    assert_eq!(st_l, StatusCode::OK);

    let (new_hash,): (String,) =
        sqlx::query_as("SELECT password_hash FROM users WHERE username = 'legacy_u'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        new_hash.starts_with("$argon2"),
        "expected automatic upgrade to Argon2id"
    );
}

#[tokio::test]
async fn security_controls_block_deactivated_users_forged_tokens_and_plan_resharing() {
    let mut config = ServerConfig::for_testing();
    config.anon_rate_limit_per_min = 2;
    let pool = init_db(&config.database_url).await.expect("init db");
    let app = build_router(AppState {
        pool: pool.clone(),
        config,
    });

    // Forged Bearer header a.b.c MUST stay in anonymous bucket (2 req/min)
    for i in 0..2 {
        let (st, _, _) = send_json(
            &app,
            Method::GET,
            "/api/health/",
            Some(&format!("fake.jwt.{i}")),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
    }
    let (st_forged_limited, _, _) = send_json(
        &app,
        Method::GET,
        "/api/health/",
        Some("fake.jwt.999"),
        None,
    )
    .await;
    assert_eq!(st_forged_limited, StatusCode::TOO_MANY_REQUESTS);

    // Deactivated user immediately loses API access even with valid JWT
    let (app2, pool2) = setup_app().await;
    let (tok_owner, _, owner_id) =
        register_user(&app2, "sec_owner", "so@taskia.app", "StrongPass99!").await;
    let (tok_collab, _, _) =
        register_user(&app2, "sec_collab", "sc@taskia.app", "StrongPass99!").await;
    let _ = register_user(&app2, "sec_third", "st@taskia.app", "StrongPass99!").await;

    let (st_h, _, _) = send_json(
        &app2,
        Method::POST,
        "/api/habits/",
        Some(&tok_owner),
        Some(json!({ "title": "[Privado] Item 1" })),
    )
    .await;
    assert_eq!(st_h, StatusCode::CREATED);

    let (share_status, _, _) = send_json(
        &app2,
        Method::POST,
        "/api/habits/share_plan/",
        Some(&tok_owner),
        Some(json!({ "plan_name": "Privado", "username": "sec_collab", "action": "add" })),
    )
    .await;
    assert_eq!(share_status, StatusCode::OK);

    // Collaborator cannot re-share owner's plan to third party
    let (st_esc, _, _) = send_json(
        &app2,
        Method::POST,
        "/api/habits/share_plan/",
        Some(&tok_collab),
        Some(json!({ "plan_name": "Privado", "username": "sec_third", "action": "add" })),
    )
    .await;
    assert_eq!(st_esc, StatusCode::NOT_FOUND);

    // Deactivate owner -> existing JWT rejected with 401
    sqlx::query("UPDATE users SET is_active = 0 WHERE id = ?")
        .bind(owner_id)
        .execute(&pool2)
        .await
        .unwrap();

    let (st_deact, _, _) =
        send_json(&app2, Method::GET, "/api/auth/me/", Some(&tok_owner), None).await;
    assert_eq!(st_deact, StatusCode::UNAUTHORIZED);
}
