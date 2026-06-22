use axum::{
    extract::Query,
    response::{IntoResponse, Redirect},
};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::auth;

#[derive(Deserialize)]
pub struct CallbackQuery {
    pub code: String,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
}

#[derive(Deserialize)]
struct GoogleTokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
struct GoogleUserInfo {
    sub: String,
    email: Option<String>,
    name: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginQuery {
    #[serde(default)]
    pub format: Option<String>,
}

pub async fn google_login(
    Query(login_query): Query<LoginQuery>,
) -> impl IntoResponse {
    let client_id = std::env::var("GOOGLE_CLIENT_ID").unwrap_or_default();
    let redirect_uri = std::env::var("GOOGLE_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:3001/auth/google/callback".to_string());

    let state = if login_query.format.as_deref() == Some("json") {
        "json"
    } else {
        ""
    };

    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?\
         client_id={}&\
         redirect_uri={}&\
         response_type=code&\
         scope=email%20profile&\
         access_type=offline&\
         state={}",
        client_id, redirect_uri, state
    );

    Redirect::to(&auth_url)
}

pub async fn google_callback(
    Query(query): Query<CallbackQuery>,
) -> Result<Redirect, (axum::http::StatusCode, axum::Json<serde_json::Value>)> {
    let client_id = std::env::var("GOOGLE_CLIENT_ID").unwrap_or_default();
    let client_secret = std::env::var("GOOGLE_CLIENT_SECRET").unwrap_or_default();
    let redirect_uri = std::env::var("GOOGLE_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:3001/auth/google/callback".to_string());

    let http_client = Client::new();

    // Exchange code for access token
    let token_response: GoogleTokenResponse = http_client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", query.code.as_str()),
            ("client_id", &client_id),
            ("client_secret", &client_secret),
            ("redirect_uri", &redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| {
            (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(json!({ "error": format!("Token exchange failed: {}", e) })),
            )
        })?
        .json()
        .await
        .map_err(|e| {
            (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(json!({ "error": format!("Failed to parse token response: {}", e) })),
            )
        })?;

    // Fetch user info
    let user_info: GoogleUserInfo = http_client
        .get("https://www.googleapis.com/oauth2/v3/userinfo")
        .bearer_auth(&token_response.access_token)
        .send()
        .await
        .map_err(|e| {
            (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(json!({ "error": format!("User info request failed: {}", e) })),
            )
        })?
        .json()
        .await
        .map_err(|e| {
            (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(json!({ "error": format!("Failed to parse user info: {}", e) })),
            )
        })?;

    let google_id = user_info.sub;
    let email = user_info.email.unwrap_or_default();
    let name = user_info.name.unwrap_or_default();

    let pool = crate::db::get_pool().await;

    let row: (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO users (google_id, email, name)
        VALUES ($1, $2, $3)
        ON CONFLICT (google_id)
        DO UPDATE SET email = EXCLUDED.email, name = EXCLUDED.name
        RETURNING id
        "#,
    )
    .bind(&google_id)
    .bind(&email)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    let jwt_secret =
        std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret".to_string());
    let token = auth::create_token(row.0, &jwt_secret).map_err(|e| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(json!({ "error": format!("Token creation error: {}", e) })),
        )
    })?;

    // Mobile: redirect to custom URL scheme if format=json (via state)
    if query.state.as_deref() == Some("json") {
        return Ok(Redirect::to(&format!(
            "pomodoro://callback?token={}",
            token
        )));
    }

    // Web: redirect to frontend with token
    let frontend_url = std::env::var("FRONTEND_URL")
        .unwrap_or_else(|_| "http://localhost:3000".to_string());
    Ok(Redirect::to(&format!("{}/login?token={}", frontend_url, token)))
}
