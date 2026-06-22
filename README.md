# Pomodoro Tracker

A pomodoro tracker with Google/GitHub OAuth login, topic tracking, calendar view, and statistics dashboard.

## Tech Stack

- **Backend**: Rust (Axum, sqlx, PostgreSQL)
- **Web**: Next.js (Bun, Zustand, TanStack Query)
- **Mobile**: Flutter (Riverpod)

## Setup

1. Install dependencies:
   - Rust: https://rustup.rs/
   - Bun: https://bun.sh/
   - Docker: https://docs.docker.com/get-docker/
   - Flutter: https://flutter.dev/docs/get-started/install

2. Start PostgreSQL:
   ```bash
   docker compose up -d
   ```

3. Run the backend:
   ```bash
   cd backend
   cargo run
   ```

4. Run the web app:
   ```bash
   cd frontend-web
   bun install
   bun dev
   ```

5. Run the mobile app:
   ```bash
   cd frontend-mobile
   flutter run
   ```
