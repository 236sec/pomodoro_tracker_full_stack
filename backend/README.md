# Backend

Rust/Axum backend for the Pomodoro Tracker.

## Setup

1. Install dependencies:
   - Rust: https://rustup.rs/
   - sqlx-cli: `cargo install sqlx-cli`

2. Start PostgreSQL (from repo root):
   ```bash
   docker compose up -d
   ```

3. Run migrations:
   ```bash
   sqlx migrate run
   ```

4. Run the server:
   ```bash
   cargo run
   ```

   Server runs on http://localhost:3001
   - Health check: http://localhost:3001/health
   - API docs: http://localhost:3001/docs
