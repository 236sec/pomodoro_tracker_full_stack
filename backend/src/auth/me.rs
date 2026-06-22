use axum::{http::StatusCode, Json};
use serde::Serialize;
use serde_json::json;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::auth::middleware::AuthenticatedUser;

#[derive(Serialize, ToSchema)]
pub struct MeResponse {
    pub id: String,
    pub email: String,
    pub name: String,
}

#[utoipa::path(
    get,
    path = "/auth/me",
    responses(
        (status = 200, description = "Current user profile", body = MeResponse),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn me(
    AuthenticatedUser { user_id }: AuthenticatedUser,
) -> Result<Json<MeResponse>, (StatusCode, Json<serde_json::Value>)> {
    let pool = crate::db::get_pool().await;

    let row: (Uuid, String, String) = sqlx::query_as(
        "SELECT id, email, name FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?
    .ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "User not found" })),
        )
    })?;

    Ok(Json(MeResponse {
        id: row.0.to_string(),
        email: row.1,
        name: row.2,
    }))
}
