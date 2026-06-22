-- Sessions table migration
CREATE TABLE IF NOT EXISTS sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    topic TEXT NOT NULL,
    work_duration_seconds INTEGER NOT NULL DEFAULT 1500,
    rest_duration_seconds INTEGER NOT NULL DEFAULT 300,
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    work_ended_at TIMESTAMPTZ,
    rest_started_at TIMESTAMPTZ,
    rest_ended_at TIMESTAMPTZ,
    status TEXT NOT NULL DEFAULT 'in_progress'
        CHECK (status IN ('in_progress', 'work_completed', 'resting', 'rest_completed', 'abandoned')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_sessions_user_id ON sessions(user_id);
CREATE INDEX idx_sessions_status ON sessions(status);
CREATE INDEX idx_sessions_started_at ON sessions(started_at);
