pub mod api;
pub mod auth;
pub mod db;
pub mod session;
pub mod settings;
pub mod stats;

use axum::{routing::{get, patch, post}, Router};
use tower_http::cors::{Any, CorsLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        api::calendar::get_calendar,
        api::health::health_check,
        auth::me::me,
        session::create_session,
        session::transition_session,
        session::list_sessions,
        session::get_topics,
        stats::get_stats,
        stats::get_streak,
        settings::get_settings,
        settings::update_settings,
    ),
    components(schemas(
        api::calendar::CalendarDay,
        api::calendar::CalendarResponse,
        session::Session,
        session::StartSessionRequest,
        session::TransitionRequest,
        session::SessionHistoryItem,
        session::SessionListResponse,
        session::TopicsResponse,
        stats::StatsResponse,
        stats::StreakResponse,
        stats::DayCount,
        stats::MonthlyStats,
        stats::TopicBreakdown,
        settings::Settings,
        settings::UpdateSettingsRequest,
    )),
    tags()
)]
struct ApiDoc;

pub fn build_app() -> Router {
    let cors = CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<axum::http::HeaderValue>().unwrap())
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/calendar", get(api::calendar::get_calendar))
        .route("/health", get(api::health::health_check))
        .route("/auth/google", get(auth::google::google_login))
        .route("/auth/google/callback", get(auth::google::google_callback))
        .route("/auth/github", get(auth::github::github_login))
        .route("/auth/github/callback", get(auth::github::github_callback))
        .route("/auth/me", get(auth::me::me))
        .route("/sessions", post(session::create_session).get(session::list_sessions))
        .route("/sessions/{id}", patch(session::transition_session))
        .route("/topics", get(session::get_topics))
        .route("/stats", get(stats::get_stats))
        .route("/stats/streak", get(stats::get_streak))
        .route("/settings", get(settings::get_settings).patch(settings::update_settings))
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(cors)
}
