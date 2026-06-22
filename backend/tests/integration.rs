use backend::auth;
use backend::build_app;
use chrono::Datelike;
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_test_db() -> PgPool {
    let _ = dotenvy::dotenv();
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for tests");
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    sqlx::query("TRUNCATE users CASCADE")
        .execute(&pool)
        .await
        .unwrap();

    pool
}

async fn create_test_user(pool: &PgPool) -> (Uuid, String) {
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, google_id, email, name) VALUES ($1, $2, $3, $4)",
    )
    .bind(user_id)
    .bind(format!("google-{}", Uuid::new_v4()))
    .bind("test@example.com")
    .bind("Test User")
    .execute(pool)
    .await
    .unwrap();
    (user_id, "test@example.com".to_string())
}

fn auth_header(token: &str) -> String {
    format!("Bearer {}", token)
}

async fn make_request(app: &axum::Router, method: Method, uri: &str, body: Option<Value>, token: Option<&str>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, auth_header(t));
    }
    if let Some(b) = body {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
        let req = builder.body(Body::from(serde_json::to_string(&b).unwrap())).unwrap();
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let json: Value = serde_json::from_slice(&bytes).unwrap_or(json!({}));
        (status, json)
    } else {
        let req = builder.body(Body::empty()).unwrap();
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let json: Value = serde_json::from_slice(&bytes).unwrap_or(json!({}));
        (status, json)
    }
}

#[tokio::test]
async fn test_me_returns_user_profile() {
    let pool = setup_test_db().await;
    // Override the global pool for the test
    backend::db::set_pool(pool.clone());

    let (user_id, email) = create_test_user(&pool).await;

    let jwt_secret = "test-jwt-secret";
    unsafe { std::env::set_var("JWT_SECRET", jwt_secret) };
    let token = auth::create_token(user_id, jwt_secret).unwrap();

    let app = build_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/auth/me")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    let json: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["email"], email);
    assert_eq!(json["name"], "Test User");
}

#[tokio::test]
async fn test_me_returns_401_without_token() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());

    let app = build_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/auth/me")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_me_returns_401_with_invalid_token() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());

    let app = build_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/auth/me")
                .header(header::AUTHORIZATION, "Bearer invalid-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_health_check() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());

    let app = build_app();
    let (status, json) = make_request(&app, Method::GET, "/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "ok");
}

// ── Calendar tests ──

async fn complete_session(app: &axum::Router, token: &str, topic: &str) -> String {
    let (_, json) = make_request(
        app, Method::POST, "/sessions",
        Some(json!({"topic": topic})),
        Some(token),
    ).await;
    let session_id = json["id"].as_str().unwrap().to_string();

    make_request(
        app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_work"})),
        Some(token),
    ).await;

    make_request(
        app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "start_rest"})),
        Some(token),
    ).await;

    make_request(
        app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_rest"})),
        Some(token),
    ).await;

    session_id
}

#[tokio::test]
async fn test_calendar_returns_daily_counts() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Complete 2 pomodoros for different topics
    complete_session(&app, &token, "Rust").await;
    complete_session(&app, &token, "React").await;

    let now = chrono::Utc::now();
    let (status, json) = make_request(
        &app, Method::GET,
        &format!("/calendar?year={}&month={}", now.year(), now.month()),
        None,
        Some(&token),
    ).await;

    assert_eq!(status, StatusCode::OK);
    let days = json["days"].as_array().unwrap();
    assert!(!days.is_empty());

    let today = days.last().unwrap();
    assert!(today["count"].as_i64().unwrap() >= 2);
    let topics = today["topics"].as_array().unwrap();
    let topic_names: Vec<&str> = topics.iter().map(|t| t.as_str().unwrap()).collect();
    assert!(topic_names.contains(&"Rust"));
    assert!(topic_names.contains(&"React"));
}

#[tokio::test]
async fn test_calendar_requires_auth() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let app = build_app();

    let (status, _) = make_request(
        &app, Method::GET, "/calendar?year=2026&month=6",
        None, None,
    ).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_calendar_rejects_invalid_month() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (status, json) = make_request(
        &app, Method::GET, "/calendar?year=2026&month=13",
        None, Some(&token),
    ).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("Month"));
}

#[tokio::test]
async fn test_calendar_rejects_invalid_year() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (status, _) = make_request(
        &app, Method::GET, "/calendar?year=1999&month=6",
        None, Some(&token),
    ).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_calendar_empty_month() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Query a past year with no data
    let (status, json) = make_request(
        &app, Method::GET, "/calendar?year=2020&month=1",
        None, Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    let days = json["days"].as_array().unwrap();
    assert!(days.is_empty());
}

#[tokio::test]
async fn test_calendar_excludes_abandoned_sessions() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Create and abandon a session
    let (_, json) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "Abandoned topic"})),
        Some(&token),
    ).await;
    let sid = json["id"].as_str().unwrap().to_string();
    make_request(
        &app, Method::PATCH, &format!("/sessions/{}", sid),
        Some(json!({"action": "abandon"})),
        Some(&token),
    ).await;

    let now = chrono::Utc::now();
    let (status, json) = make_request(
        &app, Method::GET,
        &format!("/calendar?year={}&month={}", now.year(), now.month()),
        None, Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);

    // Abandoned session should not appear in calendar
    let days = json["days"].as_array().unwrap();
    for day in days {
        let topics = day["topics"].as_array().unwrap();
        let names: Vec<&str> = topics.iter().map(|t| t.as_str().unwrap()).collect();
        assert!(!names.contains(&"Abandoned topic"));
    }
}

// ── Session tests ──

#[tokio::test]
async fn test_create_session_requires_auth() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let app = build_app();

    let (status, _) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "Rust"})),
        None,
    ).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_create_session_requires_topic() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (status, _) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": ""})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "   "})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_full_session_lifecycle() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Start session
    let (status, json) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "Rust async"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(json["topic"], "Rust async");
    assert_eq!(json["status"], "in_progress");
    let session_id = json["id"].as_str().unwrap().to_string();

    // Complete work
    let (status, json) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_work"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "work_completed");
    assert!(json["work_ended_at"].is_string());

    // Start rest
    let (status, json) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "start_rest"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "resting");
    assert!(json["rest_started_at"].is_string());

    // Complete rest
    let (status, json) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_rest"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "rest_completed");
    assert!(json["rest_ended_at"].is_string());
}

#[tokio::test]
async fn test_abandon_from_work() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (_, json) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "Test"})),
        Some(&token),
    ).await;
    let session_id = json["id"].as_str().unwrap().to_string();

    let (status, json) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "abandon"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "abandoned");
}

#[tokio::test]
async fn test_abandon_from_rest() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (_, json) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "Test"})),
        Some(&token),
    ).await;
    let session_id = json["id"].as_str().unwrap().to_string();

    make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_work"})),
        Some(&token),
    ).await;

    make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "start_rest"})),
        Some(&token),
    ).await;

    let (status, json) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "abandon"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "abandoned");
}

#[tokio::test]
async fn test_invalid_transition_rejected() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (_, json) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "Test"})),
        Some(&token),
    ).await;
    let session_id = json["id"].as_str().unwrap().to_string();

    // Cannot start rest before completing work
    let (status, _) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "start_rest"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Complete work
    make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_work"})),
        Some(&token),
    ).await;

    // Cannot complete work again
    let (status, _) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_work"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Cannot complete rest without starting it
    let (status, _) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_rest"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_cannot_modify_other_users_session() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user1_id, _) = create_test_user(&pool).await;
    let (user2_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token1 = auth::create_token(user1_id, "test-secret").unwrap();
    let token2 = auth::create_token(user2_id, "test-secret").unwrap();
    let app = build_app();

    // User 1 creates session
    let (_, json) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "User 1 session"})),
        Some(&token1),
    ).await;
    let session_id = json["id"].as_str().unwrap().to_string();

    // User 2 tries to complete work on user 1's session
    let (status, _) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", session_id),
        Some(json!({"action": "complete_work"})),
        Some(&token2),
    ).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_transition_nonexistent_session() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let fake_id = Uuid::new_v4();
    let (status, _) = make_request(
        &app, Method::PATCH, &format!("/sessions/{}", fake_id),
        Some(json!({"action": "complete_work"})),
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_github_login_redirects() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());

    let app = build_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/auth/github")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Should redirect to GitHub OAuth (either 302 or 303)
    assert!(response.status().is_redirection());
    let location = response.headers().get(header::LOCATION).unwrap().to_str().unwrap();
    assert!(location.contains("github.com/login/oauth/authorize"));
}

#[tokio::test]
async fn test_github_callback_without_code() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());

    let app = build_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/auth/github/callback")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Missing code parameter should result in a bad request
    // axum will return 400 for missing Query params
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_github_callback_with_invalid_code() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());

    let app = build_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/auth/github/callback?code=invalid-test-code")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Should get an error from GitHub's API (our handler maps errors to 400)
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

// ── Session history tests ──

#[tokio::test]
async fn test_list_sessions_returns_paginated_results() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Create 3 sessions
    for topic in &["Rust", "React", "Math"] {
        make_request(
            &app, Method::POST, "/sessions",
            Some(json!({"topic": topic})),
            Some(&token),
        ).await;
    }

    // List with defaults
    let (status, json) = make_request(
        &app, Method::GET, "/sessions",
        None,
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total"], 3);
    assert_eq!(json["page"], 1);
    let sessions = json["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 3);
    // Most recent first
    assert_eq!(sessions[0]["topic"], "Math");
    assert_eq!(sessions[2]["topic"], "Rust");
}

#[tokio::test]
async fn test_list_sessions_respects_pagination() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Create 5 sessions
    for i in 0..5 {
        make_request(
            &app, Method::POST, "/sessions",
            Some(json!({"topic": format!("Topic {}", i)})),
            Some(&token),
        ).await;
    }

    // Page 1: per_page=2
    let (status, json) = make_request(
        &app, Method::GET, "/sessions?page=1&per_page=2",
        None,
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total"], 5);
    assert_eq!(json["page"], 1);
    assert_eq!(json["per_page"], 2);
    assert_eq!(json["sessions"].as_array().unwrap().len(), 2);

    // Page 3: should have 1 item (2+2+1=5)
    let (status, json) = make_request(
        &app, Method::GET, "/sessions?page=3&per_page=2",
        None,
        Some(&token),
    ).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["sessions"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn test_list_sessions_requires_auth() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let app = build_app();

    let (status, _) = make_request(
        &app, Method::GET, "/sessions",
        None,
        None,
    ).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_list_sessions_is_user_scoped() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user1_id, _) = create_test_user(&pool).await;
    let (user2_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token1 = auth::create_token(user1_id, "test-secret").unwrap();
    let token2 = auth::create_token(user2_id, "test-secret").unwrap();
    let app = build_app();

    // User 1 creates sessions
    make_request(&app, Method::POST, "/sessions", Some(json!({"topic": "User1"})), Some(&token1)).await;

    // User 2 lists — should be empty
    let (status, json) = make_request(&app, Method::GET, "/sessions", None, Some(&token2)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total"], 0);

    // User 1 lists — should have 1
    let (status, json) = make_request(&app, Method::GET, "/sessions", None, Some(&token1)).await;
    assert_eq!(json["total"], 1);
}

#[tokio::test]
async fn test_get_topics_returns_distinct_sorted() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Create sessions with topics in order: Rust, Rust, React, Rust
    for topic in &["Rust", "Rust", "React", "Rust"] {
        make_request(&app, Method::POST, "/sessions", Some(json!({"topic": topic})), Some(&token)).await;
    }

    let (status, json) = make_request(&app, Method::GET, "/topics", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    let topics = json["topics"].as_array().unwrap();
    // Most recently used first: Rust appears most recently, then React
    assert_eq!(topics.len(), 2);
    assert_eq!(topics[0], "Rust");
    assert_eq!(topics[1], "React");
}

#[tokio::test]
async fn test_get_topics_empty_for_new_user() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (status, json) = make_request(&app, Method::GET, "/topics", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["topics"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn test_get_topics_requires_auth() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let app = build_app();

    let (status, _) = make_request(&app, Method::GET, "/topics", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

// ── Stats tests ──

#[tokio::test]
async fn test_stats_returns_empty_for_new_user() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (status, json) = make_request(&app, Method::GET, "/stats", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total_sessions"], 0);
    assert_eq!(json["total_hours"], 0.0);
    assert_eq!(json["avg_per_day"], 0.0);
    assert_eq!(json["monthly"]["total"], 0);
    assert!(json["topic_breakdown"].as_array().unwrap().is_empty());
    assert_eq!(json["weekly"].as_array().unwrap().len(), 7);
}

#[tokio::test]
async fn test_stats_aggregates_completed_sessions() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Complete 2 pomodoros
    complete_session(&app, &token, "Rust").await;
    complete_session(&app, &token, "React").await;

    // Create but abandon one (should not count)
    let (_, json) = make_request(
        &app, Method::POST, "/sessions",
        Some(json!({"topic": "Abandoned"})),
        Some(&token),
    ).await;
    let sid = json["id"].as_str().unwrap().to_string();
    make_request(
        &app, Method::PATCH, &format!("/sessions/{}", sid),
        Some(json!({"action": "abandon"})),
        Some(&token),
    ).await;

    let (status, json) = make_request(&app, Method::GET, "/stats", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total_sessions"], 2);
    // 2 * 1500s / 3600 ≈ 0.8 hours
    assert!(json["total_hours"].as_f64().unwrap() > 0.7);
    assert!(json["topic_breakdown"].as_array().unwrap().len() >= 2);
}

#[tokio::test]
async fn test_stats_requires_auth() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let app = build_app();

    let (status, _) = make_request(&app, Method::GET, "/stats", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_streak_empty_for_new_user() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    let (status, json) = make_request(&app, Method::GET, "/stats/streak", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["current"], 0);
    assert_eq!(json["longest"], 0);
}

#[tokio::test]
async fn test_streak_with_completed_session_today() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token = auth::create_token(user_id, "test-secret").unwrap();
    let app = build_app();

    // Complete one session today
    complete_session(&app, &token, "Rust").await;

    let (status, json) = make_request(&app, Method::GET, "/stats/streak", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["current"], 1);
    assert_eq!(json["longest"], 1);
}

#[tokio::test]
async fn test_streak_requires_auth() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let app = build_app();

    let (status, _) = make_request(&app, Method::GET, "/stats/streak", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_stats_user_isolation() {
    let pool = setup_test_db().await;
    backend::db::set_pool(pool.clone());
    let (user1_id, _) = create_test_user(&pool).await;
    let (user2_id, _) = create_test_user(&pool).await;
    unsafe { std::env::set_var("JWT_SECRET", "test-secret") };
    let token1 = auth::create_token(user1_id, "test-secret").unwrap();
    let token2 = auth::create_token(user2_id, "test-secret").unwrap();
    let app = build_app();

    // User 1 completes sessions
    complete_session(&app, &token1, "Rust").await;
    complete_session(&app, &token1, "React").await;

    // User 2 sees zero
    let (status, json) = make_request(&app, Method::GET, "/stats", None, Some(&token2)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total_sessions"], 0);

    // User 1 sees their sessions
    let (status, json) = make_request(&app, Method::GET, "/stats", None, Some(&token1)).await;
    assert_eq!(json["total_sessions"], 2);
}
