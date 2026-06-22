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
struct GitHubTokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
struct GitHubUser {
    id: i64,
    login: String,
    name: Option<String>,
}

#[derive(Deserialize)]
struct GitHubEmail {
    email: String,
    primary: bool,
    verified: bool,
}

#[derive(Deserialize)]
pub struct LoginQuery {
    #[serde(default)]
    pub format: Option<String>,
}

pub async fn github_login(
    Query(login_query): Query<LoginQuery>,
) -> impl IntoResponse {
    let client_id = std::env::var("GITHUB_CLIENT_ID").unwrap_or_default();
    let redirect_uri = std::env::var("GITHUB_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:3001/auth/github/callback".to_string());

    let state = if login_query.format.as_deref() == Some("json") {
        "json"
    } else {
        ""
    };

    let auth_url = format!(
        "https://github.com/login/oauth/authorize?\
         client_id={}&\
         redirect_uri={}&\
         scope=user:email&\
         state={}",
        client_id, redirect_uri, state
    );

    Redirect::to(&auth_url)
}

pub async fn github_callback(
    Query(query): Query<CallbackQuery>,
) -> Result<Redirect, (axum::http::StatusCode, axum::Json<serde_json::Value>)> {
    let client_id = std::env::var("GITHUB_CLIENT_ID").unwrap_or_default();
    let client_secret = std::env::var("GITHUB_CLIENT_SECRET").unwrap_or_default();

    let http_client = Client::new();

    // Exchange code for access token (GitHub returns JSON when Accept header is set)
    let token_response: GitHubTokenResponse = http_client
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .json(&serde_json::json!({
            "client_id": client_id,
            "client_secret": client_secret,
            "code": query.code,
        }))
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
    let user: GitHubUser = http_client
        .get("https://api.github.com/user")
        .header("User-Agent", "pomodoro-tracker")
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

    // Fetch primary email
    let emails: Vec<GitHubEmail> = http_client
        .get("https://api.github.com/user/emails")
        .header("User-Agent", "pomodoro-tracker")
        .bearer_auth(&token_response.access_token)
        .send()
        .await
        .map_err(|e| {
            (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(json!({ "error": format!("Email request failed: {}", e) })),
            )
        })?
        .json()
        .await
        .map_err(|e| {
            (
                axum::http::StatusCode::BAD_REQUEST,
                axum::Json(json!({ "error": format!("Failed to parse emails: {}", e) })),
            )
        })?;

    let primary_email = emails
        .iter()
        .find(|e| e.primary && e.verified)
        .or_else(|| emails.iter().find(|e| e.verified))
        .map(|e| e.email.clone())
        .unwrap_or_default();

    let github_id = user.id.to_string();
    let name = user.name.unwrap_or(user.login);

    let pool = crate::db::get_pool().await;

    let row: (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO users (github_id, email, name)
        VALUES ($1, $2, $3)
        ON CONFLICT (github_id)
        DO UPDATE SET email = EXCLUDED.email, name = EXCLUDED.name
        RETURNING id
        "#,
    )
    .bind(&github_id)
    .bind(&primary_email)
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
