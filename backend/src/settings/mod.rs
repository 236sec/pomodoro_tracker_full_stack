use axum::{http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::auth::middleware::AuthenticatedUser;

/// User settings response
#[derive(Debug, Serialize, ToSchema)]
pub struct Settings {
    pub work_duration_seconds: i32,
    pub rest_duration_seconds: i32,
    pub daily_goal: Option<i32>,
}

/// Body for updating settings
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateSettingsRequest {
    pub work_duration_seconds: Option<i32>,
    pub rest_duration_seconds: Option<i32>,
    pub daily_goal: Option<i32>,
}

/// Get user settings (returns defaults for new users)
#[utoipa::path(
    get,
    path = "/settings",
    responses(
        (status = 200, description = "User settings", body = Settings),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_settings(
    AuthenticatedUser { user_id }: AuthenticatedUser,
) -> Result<Json<Settings>, (StatusCode, Json<serde_json::Value>)> {
    let pool = crate::db::get_pool().await;

    let row = sqlx::query_as::<_, SettingsRow>(
        "SELECT work_duration_seconds, rest_duration_seconds, daily_goal FROM user_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    match row {
        Some(r) => Ok(Json(r.into_settings())),
        None => Ok(Json(Settings {
            work_duration_seconds: 1500,
            rest_duration_seconds: 300,
            daily_goal: None,
        })),
    }
}

/// Update user settings (upsert)
#[utoipa::path(
    patch,
    path = "/settings",
    request_body = UpdateSettingsRequest,
    responses(
        (status = 200, description = "Settings updated", body = Settings),
        (status = 400, description = "Invalid values"),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_settings(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    Json(body): Json<UpdateSettingsRequest>,
) -> Result<Json<Settings>, (StatusCode, Json<serde_json::Value>)> {
    // Validate
    if let Some(wd) = body.work_duration_seconds {
        if wd <= 0 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "work_duration_seconds must be positive" })),
            ));
        }
    }
    if let Some(rd) = body.rest_duration_seconds {
        if rd <= 0 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "rest_duration_seconds must be positive" })),
            ));
        }
    }
    if let Some(dg) = body.daily_goal {
        if dg <= 0 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "daily_goal must be positive" })),
            ));
        }
    }

    let pool = crate::db::get_pool().await;

    // Read current values (or defaults)
    let current = sqlx::query_as::<_, SettingsRow>(
        "SELECT work_duration_seconds, rest_duration_seconds, daily_goal FROM user_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    let work = body.work_duration_seconds.unwrap_or_else(|| {
        current.as_ref().map(|c| c.work_duration_seconds).unwrap_or(1500)
    });
    let rest = body.rest_duration_seconds.unwrap_or_else(|| {
        current.as_ref().map(|c| c.rest_duration_seconds).unwrap_or(300)
    });
    let goal = body.daily_goal.or_else(|| current.and_then(|c| c.daily_goal));

    let row = sqlx::query_as::<_, SettingsRow>(
        r#"
        INSERT INTO user_settings (user_id, work_duration_seconds, rest_duration_seconds, daily_goal)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (user_id)
        DO UPDATE SET work_duration_seconds = EXCLUDED.work_duration_seconds,
                      rest_duration_seconds = EXCLUDED.rest_duration_seconds,
                      daily_goal = EXCLUDED.daily_goal
        RETURNING work_duration_seconds, rest_duration_seconds, daily_goal
        "#,
    )
    .bind(user_id)
    .bind(work)
    .bind(rest)
    .bind(goal)
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    Ok(Json(row.into_settings()))
}

// Read user settings (returns defaults if not set)
pub async fn get_user_work_duration(user_id: Uuid) -> i32 {
    let pool = crate::db::get_pool().await;
    sqlx::query_scalar::<_, i32>(
        "SELECT work_duration_seconds FROM user_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .ok()
    .flatten()
    .unwrap_or(1500)
}

pub async fn get_user_rest_duration(user_id: Uuid) -> i32 {
    let pool = crate::db::get_pool().await;
    sqlx::query_scalar::<_, i32>(
        "SELECT rest_duration_seconds FROM user_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .ok()
    .flatten()
    .unwrap_or(300)
}

// Raw DB row
#[derive(sqlx::FromRow)]
struct SettingsRow {
    work_duration_seconds: i32,
    rest_duration_seconds: i32,
    daily_goal: Option<i32>,
}

impl SettingsRow {
    fn into_settings(self) -> Settings {
        Settings {
            work_duration_seconds: self.work_duration_seconds,
            rest_duration_seconds: self.rest_duration_seconds,
            daily_goal: self.daily_goal,
        }
    }
}

#[cfg(test)]
mod tests {
    // Unit tests for settings logic
    // Integration tests are in tests/integration.rs
}
