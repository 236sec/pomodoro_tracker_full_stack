use axum::{
    extract::{Path, Query},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::auth::middleware::AuthenticatedUser;

/// Represents a pomodoro session
#[derive(Debug, Serialize, ToSchema)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub topic: String,
    pub work_duration_seconds: i32,
    pub rest_duration_seconds: i32,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub work_ended_at: Option<chrono::DateTime<chrono::Utc>>,
    pub rest_started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub rest_ended_at: Option<chrono::DateTime<chrono::Utc>>,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Body for starting a new session
#[derive(Debug, Deserialize, ToSchema)]
pub struct StartSessionRequest {
    pub topic: String,
}

/// Body for transitioning a session
#[derive(Debug, Deserialize, ToSchema)]
pub struct TransitionRequest {
    pub action: TransitionAction,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TransitionAction {
    CompleteWork,
    StartRest,
    CompleteRest,
    Abandon,
}

/// Validates whether a state transition is allowed
pub fn is_valid_transition(current_status: &str, action: &TransitionAction) -> bool {
    match (current_status, action) {
        ("in_progress", TransitionAction::CompleteWork) => true,
        ("in_progress", TransitionAction::Abandon) => true,
        ("work_completed", TransitionAction::StartRest) => true,
        ("work_completed", TransitionAction::Abandon) => true,
        ("resting", TransitionAction::CompleteRest) => true,
        ("resting", TransitionAction::Abandon) => true,
        // Terminal states and invalid combos
        _ => false,
    }
}

/// Start a new pomodoro session
#[utoipa::path(
    post,
    path = "/sessions",
    request_body = StartSessionRequest,
    responses(
        (status = 201, description = "Session created", body = Session),
        (status = 400, description = "Missing topic")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_session(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    Json(body): Json<StartSessionRequest>,
) -> Result<(StatusCode, Json<Session>), (StatusCode, Json<serde_json::Value>)> {
    let topic = body.topic.trim().to_string();
    if topic.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Topic is required" })),
        ));
    }

    let pool = crate::db::get_pool().await;

    let work_duration = crate::settings::get_user_work_duration(user_id).await;
    let rest_duration = crate::settings::get_user_rest_duration(user_id).await;

    let row = sqlx::query_as::<_, SessionRow>(
        r#"
        INSERT INTO sessions (user_id, topic, work_duration_seconds, rest_duration_seconds, status)
        VALUES ($1, $2, $3, $4, 'in_progress')
        RETURNING *
        "#,
    )
    .bind(user_id)
    .bind(&topic)
    .bind(work_duration)
    .bind(rest_duration)
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    Ok((StatusCode::CREATED, Json(row.into_session())))
}

/// Transition a session to a new state
#[utoipa::path(
    patch,
    path = "/sessions/{id}",
    request_body = TransitionRequest,
    responses(
        (status = 200, description = "Session updated", body = Session),
        (status = 400, description = "Invalid transition"),
        (status = 403, description = "Not session owner"),
        (status = 404, description = "Session not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn transition_session(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    Path(session_id): Path<Uuid>,
    Json(body): Json<TransitionRequest>,
) -> Result<Json<Session>, (StatusCode, Json<serde_json::Value>)> {
    let pool = crate::db::get_pool().await;

    // Fetch the session
    let current = sqlx::query_as::<_, SessionRow>(
        "SELECT * FROM sessions WHERE id = $1",
    )
    .bind(session_id)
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
            Json(json!({ "error": "Session not found" })),
        )
    })?;

    // Verify ownership
    if current.user_id != user_id {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "Cannot modify another user's session" })),
        ));
    }

    // Validate transition
    if !is_valid_transition(&current.status, &body.action) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": format!(
                    "Invalid transition: cannot {:?} from status '{}'",
                    body.action, current.status
                )
            })),
        ));
    }

    let now = chrono::Utc::now();

    let updated = match &body.action {
        TransitionAction::CompleteWork => {
            sqlx::query_as::<_, SessionRow>(
                r#"
                UPDATE sessions
                SET status = 'work_completed', work_ended_at = $2
                WHERE id = $1
                RETURNING *
                "#,
            )
            .bind(session_id)
            .bind(now)
            .fetch_one(&pool)
            .await
        }
        TransitionAction::StartRest => {
            sqlx::query_as::<_, SessionRow>(
                r#"
                UPDATE sessions
                SET status = 'resting', rest_started_at = $2
                WHERE id = $1
                RETURNING *
                "#,
            )
            .bind(session_id)
            .bind(now)
            .fetch_one(&pool)
            .await
        }
        TransitionAction::CompleteRest => {
            sqlx::query_as::<_, SessionRow>(
                r#"
                UPDATE sessions
                SET status = 'rest_completed', rest_ended_at = $2
                WHERE id = $1
                RETURNING *
                "#,
            )
            .bind(session_id)
            .bind(now)
            .fetch_one(&pool)
            .await
        }
        TransitionAction::Abandon => {
            // Abandon sets status but doesn't change timestamps
            sqlx::query_as::<_, SessionRow>(
                r#"
                UPDATE sessions
                SET status = 'abandoned'
                WHERE id = $1
                RETURNING *
                "#,
            )
            .bind(session_id)
            .fetch_one(&pool)
            .await
        }
    }
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    Ok(Json(updated.into_session()))
}

// ── List sessions (paginated) ──

#[derive(Deserialize, ToSchema)]
pub struct ListSessionsQuery {
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_per_page")]
    pub per_page: i64,
}

fn default_page() -> i64 { 1 }
fn default_per_page() -> i64 { 20 }

#[derive(Serialize, ToSchema)]
pub struct SessionHistoryItem {
    pub id: Uuid,
    pub topic: String,
    pub status: String,
    pub work_duration_seconds: i32,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub work_ended_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Serialize, ToSchema)]
pub struct SessionListResponse {
    pub sessions: Vec<SessionHistoryItem>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

#[derive(Serialize, ToSchema)]
pub struct TopicsResponse {
    pub topics: Vec<String>,
}

/// List sessions for the authenticated user (paginated)
#[utoipa::path(
    get,
    path = "/sessions",
    params(
        ("page" = Option<i64>, Query, description = "Page number (default 1)"),
        ("per_page" = Option<i64>, Query, description = "Items per page (default 20)")
    ),
    responses(
        (status = 200, description = "Paginated session list", body = SessionListResponse),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_sessions(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    Query(query): Query<ListSessionsQuery>,
) -> Result<Json<SessionListResponse>, (StatusCode, Json<serde_json::Value>)> {
    let page = query.page.max(1);
    let per_page = query.per_page.clamp(1, 100);
    let offset = (page - 1) * per_page;

    let pool = crate::db::get_pool().await;

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM sessions WHERE user_id = $1"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    let rows: Vec<SessionRow> = sqlx::query_as(
        r#"
        SELECT * FROM sessions
        WHERE user_id = $1
        ORDER BY started_at DESC
        LIMIT $2 OFFSET $3
        "#
    )
    .bind(user_id)
    .bind(per_page)
    .bind(offset)
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    let sessions: Vec<SessionHistoryItem> = rows
        .into_iter()
        .map(|r| SessionHistoryItem {
            id: r.id,
            topic: r.topic,
            status: r.status,
            work_duration_seconds: r.work_duration_seconds,
            started_at: r.started_at,
            work_ended_at: r.work_ended_at,
        })
        .collect();

    Ok(Json(SessionListResponse {
        sessions,
        total: total.0,
        page,
        per_page,
    }))
}

/// Get distinct topics for autocomplete
#[utoipa::path(
    get,
    path = "/topics",
    responses(
        (status = 200, description = "Topic suggestions", body = TopicsResponse),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_topics(
    AuthenticatedUser { user_id }: AuthenticatedUser,
) -> Result<Json<TopicsResponse>, (StatusCode, Json<serde_json::Value>)> {
    let pool = crate::db::get_pool().await;

    let rows: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT topic FROM sessions
        WHERE user_id = $1
        GROUP BY topic
        ORDER BY MAX(started_at) DESC
        LIMIT 20
        "#
    )
    .bind(user_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Database error: {}", e) })),
        )
    })?;

    let topics: Vec<String> = rows.into_iter().map(|(t,)| t).collect();

    Ok(Json(TopicsResponse { topics }))
}

// Raw DB row for sqlx mapping
#[derive(sqlx::FromRow)]
struct SessionRow {
    id: Uuid,
    user_id: Uuid,
    topic: String,
    work_duration_seconds: i32,
    rest_duration_seconds: i32,
    started_at: chrono::DateTime<chrono::Utc>,
    work_ended_at: Option<chrono::DateTime<chrono::Utc>>,
    rest_started_at: Option<chrono::DateTime<chrono::Utc>>,
    rest_ended_at: Option<chrono::DateTime<chrono::Utc>>,
    status: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl SessionRow {
    fn into_session(self) -> Session {
        Session {
            id: self.id,
            user_id: self.user_id,
            topic: self.topic,
            work_duration_seconds: self.work_duration_seconds,
            rest_duration_seconds: self.rest_duration_seconds,
            started_at: self.started_at,
            work_ended_at: self.work_ended_at,
            rest_started_at: self.rest_started_at,
            rest_ended_at: self.rest_ended_at,
            status: self.status,
            created_at: self.created_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_transitions() {
        // in_progress transitions
        assert!(is_valid_transition("in_progress", &TransitionAction::CompleteWork));
        assert!(is_valid_transition("in_progress", &TransitionAction::Abandon));
        assert!(!is_valid_transition("in_progress", &TransitionAction::StartRest));
        assert!(!is_valid_transition("in_progress", &TransitionAction::CompleteRest));

        // work_completed transitions
        assert!(is_valid_transition("work_completed", &TransitionAction::StartRest));
        assert!(is_valid_transition("work_completed", &TransitionAction::Abandon));
        assert!(!is_valid_transition("work_completed", &TransitionAction::CompleteWork));
        assert!(!is_valid_transition("work_completed", &TransitionAction::CompleteRest));

        // resting transitions
        assert!(is_valid_transition("resting", &TransitionAction::CompleteRest));
        assert!(is_valid_transition("resting", &TransitionAction::Abandon));
        assert!(!is_valid_transition("resting", &TransitionAction::CompleteWork));
        assert!(!is_valid_transition("resting", &TransitionAction::StartRest));

        // Terminal states - nothing allowed
        for status in &["rest_completed", "abandoned"] {
            assert!(!is_valid_transition(status, &TransitionAction::CompleteWork));
            assert!(!is_valid_transition(status, &TransitionAction::StartRest));
            assert!(!is_valid_transition(status, &TransitionAction::CompleteRest));
            assert!(!is_valid_transition(status, &TransitionAction::Abandon));
        }
    }

    #[test]
    fn test_invalid_status_rejected() {
        assert!(!is_valid_transition("bogus", &TransitionAction::CompleteWork));
        assert!(!is_valid_transition("bogus", &TransitionAction::Abandon));
    }
}
