use axum::{http::StatusCode, Json};
use chrono::Datelike;
use serde::Serialize;
use serde_json::json;
use utoipa::ToSchema;

use crate::auth::middleware::AuthenticatedUser;

#[derive(Debug, Serialize, ToSchema)]
pub struct StatsResponse {
    pub total_sessions: i64,
    pub total_hours: f64,
    pub avg_per_day: f64,
    pub weekly: Vec<DayCount>,
    pub monthly: MonthlyStats,
    pub topic_breakdown: Vec<TopicBreakdown>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DayCount {
    pub date: String,
    pub count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MonthlyStats {
    pub total: i64,
    pub avg_per_day: f64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TopicBreakdown {
    pub topic: String,
    pub hours: f64,
    pub sessions: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StreakResponse {
    pub current: i64,
    pub longest: i64,
}

#[derive(Debug, sqlx::FromRow)]
struct SessionAggRow {
    started_at: chrono::DateTime<chrono::Utc>,
    topic: String,
    work_duration_seconds: i32,
}

/// Compute streak from a sorted list of distinct dates (oldest to newest).
/// Returns (current_streak, longest_streak).
/// Today must be included in `dates` for the current streak to count today.
pub fn compute_streak(dates: &[chrono::NaiveDate]) -> (i64, i64) {
    if dates.is_empty() {
        return (0, 0);
    }

    let today = chrono::Utc::now().date_naive();
    let mut longest = 1i64;
    let mut current = 1i64;

    for window in dates.windows(2) {
        let prev = window[0];
        let next = window[1];
        let diff = (next - prev).num_days();
        if diff == 1 {
            current += 1;
        } else {
            current = 1;
        }
        if current > longest {
            longest = current;
        }
    }

    // Current streak only counts if the last date is today
    let current_streak = if dates.last().map_or(false, |d| *d == today) {
        current
    } else {
        0
    };

    (current_streak, longest.max(current))
}

/// GET /stats — comprehensive statistics
#[utoipa::path(
    get,
    path = "/stats",
    responses(
        (status = 200, description = "Statistics", body = StatsResponse),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_stats(
    AuthenticatedUser { user_id }: AuthenticatedUser,
) -> Result<Json<StatsResponse>, (StatusCode, Json<serde_json::Value>)> {
    use chrono::Datelike;
    let pool = crate::db::get_pool().await;

    // Fetch all completed sessions for this user
    let rows: Vec<SessionAggRow> = sqlx::query_as(
        r#"
        SELECT started_at, topic, work_duration_seconds
        FROM sessions
        WHERE user_id = $1 AND status = 'rest_completed'
        ORDER BY started_at ASC
        "#,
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

    let total_sessions = rows.len() as i64;
    let total_hours: f64 = rows.iter().map(|r| r.work_duration_seconds as f64).sum::<f64>() / 3600.0;

    // Distinct days with at least one session
    let distinct_days: std::collections::BTreeSet<chrono::NaiveDate> = rows
        .iter()
        .map(|r| r.started_at.date_naive())
        .collect();
    let active_days = distinct_days.len() as f64;
    let avg_per_day = if active_days > 0.0 {
        total_sessions as f64 / active_days
    } else {
        0.0
    };

    // Weekly: past 7 days (including today)
    let today = chrono::Utc::now().date_naive();
    let mut weekly: Vec<DayCount> = Vec::new();
    for i in (0..7).rev() {
        let date = today - chrono::Duration::days(i);
        let count = rows
            .iter()
            .filter(|r| r.started_at.date_naive() == date)
            .count() as i64;
        weekly.push(DayCount {
            date: date.format("%Y-%m-%d").to_string(),
            count,
        });
    }

    // Monthly: current calendar month
    let month_start = today.with_day(1).unwrap();
    let month_sessions: Vec<&SessionAggRow> = rows
        .iter()
        .filter(|r| r.started_at.date_naive() >= month_start)
        .collect();
    let monthly_total = month_sessions.len() as i64;
    let days_in_month = today.day() as f64;
    let monthly_avg = if days_in_month > 0.0 {
        monthly_total as f64 / days_in_month
    } else {
        0.0
    };

    // Topic breakdown
    let mut topic_map: std::collections::HashMap<String, (f64, i64)> =
        std::collections::HashMap::new();
    for row in &rows {
        let entry = topic_map.entry(row.topic.clone()).or_insert((0.0, 0));
        entry.0 += row.work_duration_seconds as f64 / 3600.0;
        entry.1 += 1;
    }
    let mut topic_breakdown: Vec<TopicBreakdown> = topic_map
        .into_iter()
        .map(|(topic, (hours, sessions))| TopicBreakdown {
            topic,
            hours: (hours * 10.0).round() / 10.0,
            sessions,
        })
        .collect();
    topic_breakdown.sort_by(|a, b| b.hours.partial_cmp(&a.hours).unwrap_or(std::cmp::Ordering::Equal));

    Ok(Json(StatsResponse {
        total_sessions,
        total_hours: (total_hours * 10.0).round() / 10.0,
        avg_per_day: (avg_per_day * 10.0).round() / 10.0,
        weekly,
        monthly: MonthlyStats {
            total: monthly_total,
            avg_per_day: (monthly_avg * 10.0).round() / 10.0,
        },
        topic_breakdown,
    }))
}

/// GET /stats/streak — streak information
#[utoipa::path(
    get,
    path = "/stats/streak",
    responses(
        (status = 200, description = "Streak information", body = StreakResponse),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_streak(
    AuthenticatedUser { user_id }: AuthenticatedUser,
) -> Result<Json<StreakResponse>, (StatusCode, Json<serde_json::Value>)> {
    let pool = crate::db::get_pool().await;

    let rows: Vec<(chrono::NaiveDate,)> = sqlx::query_as(
        r#"
        SELECT DISTINCT DATE(started_at)
        FROM sessions
        WHERE user_id = $1 AND status = 'rest_completed'
        ORDER BY DATE(started_at) ASC
        "#,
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

    let dates: Vec<chrono::NaiveDate> = rows.into_iter().map(|(d,)| d).collect();
    let (current, longest) = compute_streak(&dates);

    Ok(Json(StreakResponse { current, longest }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_empty_streak() {
        let (current, longest) = compute_streak(&[]);
        assert_eq!(current, 0);
        assert_eq!(longest, 0);
    }

    #[test]
    fn test_single_day_streak_ending_today() {
        let today = chrono::Utc::now().date_naive();
        let (current, longest) = compute_streak(&[today]);
        assert_eq!(current, 1);
        assert_eq!(longest, 1);
    }

    #[test]
    fn test_consecutive_days_ending_today() {
        let today = chrono::Utc::now().date_naive();
        let dates: Vec<NaiveDate> = (0..5)
            .map(|i| today - chrono::Duration::days(4 - i))
            .collect();
        let (current, longest) = compute_streak(&dates);
        assert_eq!(current, 5);
        assert_eq!(longest, 5);
    }

    #[test]
    fn test_streak_broken_today() {
        let today = chrono::Utc::now().date_naive();
        let dates: Vec<NaiveDate> = vec![
            today - chrono::Duration::days(5),
            today - chrono::Duration::days(4),
            today - chrono::Duration::days(2),
            today - chrono::Duration::days(1),
        ];
        let (current, longest) = compute_streak(&dates);
        assert_eq!(current, 0); // doesn't end today
        assert_eq!(longest, 2); // the 2-day streak
    }

    #[test]
    fn test_longest_not_current() {
        let today = chrono::Utc::now().date_naive();
        let dates: Vec<NaiveDate> = vec![
            today - chrono::Duration::days(10),
            today - chrono::Duration::days(9),
            today - chrono::Duration::days(8),
            today - chrono::Duration::days(7),
            today - chrono::Duration::days(6),
            // gap
            today - chrono::Duration::days(2),
            today - chrono::Duration::days(1),
            today,
        ];
        let (current, longest) = compute_streak(&dates);
        assert_eq!(current, 3);
        assert_eq!(longest, 5);
    }

    #[test]
    fn test_longest_in_middle() {
        let today = chrono::Utc::now().date_naive();
        let dates: Vec<NaiveDate> = vec![
            today - chrono::Duration::days(7),
            today - chrono::Duration::days(6),
            today - chrono::Duration::days(5),
            // gap
            today - chrono::Duration::days(2),
            today - chrono::Duration::days(1),
            today,
        ];
        let (current, longest) = compute_streak(&dates);
        assert_eq!(current, 3);
        assert_eq!(longest, 3);
    }

    #[test]
    fn test_multiple_equal_streaks() {
        let today = chrono::Utc::now().date_naive();
        let dates: Vec<NaiveDate> = vec![
            today - chrono::Duration::days(8),
            today - chrono::Duration::days(7),
            today - chrono::Duration::days(6),
            // gap
            today - chrono::Duration::days(3),
            today - chrono::Duration::days(2),
            today - chrono::Duration::days(1),
            today,
        ];
        let (current, longest) = compute_streak(&dates);
        assert_eq!(current, 4);
        assert_eq!(longest, 4);
    }
}
