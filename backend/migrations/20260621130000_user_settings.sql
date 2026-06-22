-- User settings table
CREATE TABLE IF NOT EXISTS user_settings (
    user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    work_duration_seconds INTEGER NOT NULL DEFAULT 1500,
    rest_duration_seconds INTEGER NOT NULL DEFAULT 300,
    daily_goal INTEGER
);
