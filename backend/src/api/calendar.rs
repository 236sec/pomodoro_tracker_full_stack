use axum::{extract::Query, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use utoipa::ToSchema;

use crate::auth::middleware::AuthenticatedUser;

#[derive(Deserialize)]
pub struct CalendarQuery {
    pub year: i32,
    pub month: i32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarDay {
    pub date: String,
    pub count: i64,
    pub topics: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarResponse {
    pub days: Vec<CalendarDay>,
}

/// Get daily pomodoro counts for a month
#[utoipa::path(
    get,
    path = "/calendar",
    params(
        ("year" = i32, Query, description = "Year (e.g. 2026)"),
        ("month" = i32, Query, description = "Month (1-12)")
    ),
    responses(
        (status = 200, description = "Daily session counts", body = CalendarResponse),
        (status = 400, description = "Invalid year or month"),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_calendar(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    Query(query): Query<CalendarQuery>,
) -> Result<Json<CalendarResponse>, (StatusCode, Json<serde_json::Value>)> {
    // Validate month
    if query.month < 1 || query.month > 12 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Month must be between 1 and 12" })),
        ));
    }

    // Validate year is reasonable
    if query.year < 2000 || query.year > 2100 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Year must be between 2000 and 2100" })),
        ));
    }

    let pool = crate::db::get_pool().await;

    // Query: group completed sessions by day with topic aggregation
    let rows: Vec<CalendarRow> = sqlx::query_as(
        r#"
        SELECT
            started_at::date::text AS date,
            COUNT(*)::bigint AS count,
            ARRAY_AGG(DISTINCT topic ORDER BY topic) AS topics
        FROM sessions
        WHERE user_id = $1
            AND status = 'rest_completed'
            AND EXTRACT(YEAR FROM started_at) = $2::numeric
            AND EXTRACT(MONTH FROM started_at) = $3::numeric
        GROUP BY started_at::date
        ORDER BY started_at::date
        "#,
    )
    .bind(user_id)
    .bind(query.year as f64)
    .bind(query.month as f64)
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    let days = rows
        .into_iter()
        .map(|row| CalendarDay {
            date: row.date,
            count: row.count,
            topics: row.topics.unwrap_or_default(),
        })
        .collect();

    Ok(Json(CalendarResponse { days }))
}

#[derive(sqlx::FromRow)]
struct CalendarRow {
    date: String,
    count: i64,
    topics: Option<Vec<String>>,
}
