# Pomodoro Tracker — PRD

## Problem Statement

Learners and knowledge workers lack a focused, measurable way to track their deep-work sessions. Existing pomodoro tools are either too complex (feature-bloated) or too simple (no history, no stats). Users want to log what they studied during each 25-minute focus block, see their daily output on a calendar, and measure consistency through streaks and statistics — all while using the same tool seamlessly across web and mobile.

## Solution

A pomodoro tracker with Google/GitHub OAuth login that enforces a focused workflow: type a topic, start a 25-minute timer, complete the session, take a 5-minute rest. Every completed session is logged and visualized on an in-app calendar showing daily round counts. A statistics dashboard reveals trends — streaks, topic breakdowns, weekly/monthly summaries. The user sets a daily goal and tracks progress. The same experience is available on web (Next.js) and mobile (Flutter), backed by a Rust REST API.

## User Stories

### Authentication
1. As a new user, I want to sign up with my Google account, so that I can start tracking without creating a new password.
2. As a new user, I want to sign up with my GitHub account, so that I can use an alternative OAuth provider.
3. As a returning user, I want to log in with the same OAuth provider, so that my session history is preserved.
4. As a logged-in user, I want my session to persist across page reloads, so that I don't have to re-authenticate frequently.
5. As a user, I want to see my profile (name, email) in the app, so that I know which account I'm using.

### Pomodoro Timer
6. As a learner, I want to type a topic before starting a pomodoro, so that each session is labeled with what I studied.
7. As a learner, I want to start a 25-minute countdown timer, so that I can focus for a fixed work interval.
8. As a learner, I want to see the timer counting down in real time, so that I know how much time remains.
9. As a learner, I want to hear a bell and see a browser notification when the 25 minutes ends, so that I know it's time to rest even if I switched tabs.
10. As a learner, I want to manually confirm that I'm ready to start my 5-minute rest, so that I control the transition between work and rest.
11. As a learner, I want to see the 5-minute rest countdown, so that I know when my break ends.
12. As a learner, I want to start a new pomodoro after rest ends by typing a new topic, so that each session has its own context.
13. As a learner, I want to abandon a running pomodoro, so that interrupted sessions are recorded honestly.
14. As a user, I want to configure custom work and rest durations in settings, so that I can adapt the pomodoro length to my workflow.
15. As a user, I want to set a daily goal (number of pomodoros), so that I have a target to aim for each day.

### Session History
16. As a learner, I want to see a paginated list of all my past pomodoro sessions with topic, date, and duration, so that I can review my learning history.
17. As a learner, I want to see whether a session was completed or abandoned, so that I have an accurate record.
18. As a learner, I want topic autocomplete when typing a new topic, so that I can quickly reuse topics I've studied before.

### Calendar View
19. As a learner, I want to see a month-grid calendar with each day showing the number of completed pomodoros, so that I can visualize my consistency at a glance.
20. As a learner, I want to navigate between months on the calendar, so that I can review past performance.
21. As a learner, I want to tap a day on the calendar to see which topics I studied that day, so that I can drill into details.

### Statistics Dashboard
22. As a learner, I want to see my current streak (consecutive days with at least one pomodoro), so that I'm motivated to maintain consistency.
23. As a learner, I want to see my longest streak ever, so that I have a milestone to beat.
24. As a learner, I want to see a weekly summary (pomodoros per day this week), so that I can gauge short-term trends.
25. As a learner, I want to see a monthly summary (total pomodoros, average per day), so that I can reflect on longer-term productivity.
26. As a learner, I want to see a topic breakdown (which topics I spent the most time on), so that I can see where my focus goes.
27. As a learner, I want to see total hours studied and average pomodoros per day, so that I have high-level metrics.

### Mobile Experience
28. As a mobile user, I want to log in with Google or GitHub using my phone's browser, so that I can authenticate securely on mobile.
29. As a mobile user, I want the same pomodoro timer, calendar, and stats experience as the web app, so that I can track on the go.
30. As a mobile user, I want to receive a local notification when my timer ends, so that I know even if the app is in the background.

### Cross-platform Consistency
31. As a user, I want my sessions, settings, and stats to be identical whether I open the web app or the mobile app, so that I can switch devices seamlessly.

## Implementation Decisions

### Authentication
- Google and GitHub OAuth2 handled directly by the Rust backend using the `openidconnect` crate — no third-party auth provider.
- On successful OAuth exchange, the backend issues a JWT. Both web and mobile clients store this JWT and send it as `Authorization: Bearer <token>` on every API request.
- Email/password authentication is deferred to a later phase.
- Only `google_id`/`github_id`, `email`, and `name` are stored per user.

### Pomodoro Session State Machine
A session progresses through a strict state machine:
```
          start(topic)
              │
              ▼
        in_progress ──abandon()──► abandoned
              │
       complete_work()
              │
              ▼
        work_completed
              │
        start_rest()
              │
              ▼
          resting
              │
       complete_rest()
              │
              ▼
       rest_completed (terminal)
```
- Topic is free-text, required at session start.
- Work and rest transitions are manual (user clicks to confirm each phase).
- Timer runs client-side only — closing the browser loses the running timer state. The backend records only completed or abandoned sessions.
- No pause functionality. Configurable work/rest durations default to 25/5 minutes.

### Database Schema
- PostgreSQL with sqlx migrations.
- `users` table: id, google_id (nullable), github_id (nullable), email, name, created_at.
- `sessions` table: id, user_id (FK), topic (text), work_duration_seconds, rest_duration_seconds, started_at, work_ended_at (nullable), rest_started_at (nullable), rest_ended_at (nullable), status (enum: in_progress, work_completed, resting, rest_completed, abandoned), created_at.
- `user_settings` table: user_id (FK, unique), work_duration_seconds (default 1500), rest_duration_seconds (default 300), daily_goal (nullable).

### API Contracts
All endpoints prefixed with `/api/v1`. Responses use a standard JSON envelope: `{ "data": ... }` for success, `{ "error": { "code": "...", "message": "..." } }` for errors.

Auth endpoints (public):
- `GET /auth/google` — redirect to Google OAuth.
- `GET /auth/google/callback` — exchange code, return JWT.
- `GET /auth/github` — redirect to GitHub OAuth.
- `GET /auth/github/callback` — exchange code, return JWT.

Session endpoints (authenticated):
- `GET /auth/me` — return current user profile.
- `POST /sessions` — start a new session. Body: `{ "topic": "Rust async" }`. Returns session with status `in_progress`.
- `PATCH /sessions/:id` — transition session state. Body: `{ "action": "complete_work" | "start_rest" | "complete_rest" | "abandon" }`. Returns updated session.
- `GET /sessions?page=1&per_page=20` — paginated session history, most recent first.

Calendar endpoint (authenticated):
- `GET /calendar?year=2026&month=6` — returns array of `{ "date": "2026-06-15", "count": 4, "topics": ["Rust", "React"] }`.

Topics endpoint (authenticated):
- `GET /topics` — returns distinct topic strings from user's past sessions, ordered by recency, for autocomplete.

Stats endpoints (authenticated):
- `GET /stats` — returns `{ "total_sessions": 120, "total_hours": 50.0, "avg_per_day": 3.2, "weekly": [{ "date": "2026-06-15", "count": 5 }], "monthly": { "total": 80, "avg_per_day": 2.7 }, "topic_breakdown": [{ "topic": "Rust", "hours": 12.5, "sessions": 30 }] }`.
- `GET /stats/streak` — returns `{ "current": 7, "longest": 21 }`.

Settings endpoints (authenticated):
- `GET /settings` — return user settings.
- `PATCH /settings` — partial update. Body: `{ "work_duration_seconds": 2700, "daily_goal": 8 }`.

### Backend Module Architecture
- **auth module** — encapsulates OAuth2 provider abstraction, JWT issuance/validation, and user repository. Exposes `authenticate(provider, code) -> JWT` and `validate_token(token) -> UserId`.
- **session module** — encapsulates the pomodoro state machine and session persistence. Exposes a `Session` aggregate with guarded state transitions. All business rules (e.g., cannot complete rest before starting rest) enforced here, not in handlers.
- **calendar module** — pure query aggregating sessions by day for a month. No side effects.
- **stats module** — pure query computing all dashboard metrics. No side effects. Streak logic is a standalone function: given ordered daily counts, compute consecutive days with count > 0.
- **topics module** — distinct topic extraction from session history. Pure query.
- **settings module** — simple CRUD for user preferences with defaults.
- Handlers (Axum routes) are thin — they extract auth, parse requests, delegate to modules, and serialize responses.

### Frontend Web Architecture
- Next.js App Router, purely client-side (`'use client'`). Bun as package manager.
- **State management**: Zustand for client state (auth token, current timer state). TanStack Query for all server state (sessions, calendar, stats, settings) — handles caching, refetching, and optimistic updates.
- **Timer**: Custom `useTimer` hook using `setInterval`. Manages countdown, phase transitions, and triggers browser Notification API + audible bell on completion.
- **Calendar**: Custom CSS Grid component rendering a 7-column month grid. Each cell displays the pomodoro count for that day. Clickable to show topic details.
- **Testing**: Jest + React Testing Library. Tests verify components render correct data given props/mocked state. No API mocking — tests focus on display logic only.

### Mobile Architecture
- Flutter with Riverpod for state management.
- OAuth flow uses OS browser + custom URI scheme for redirect back to app.
- `flutter_secure_storage` for JWT persistence.
- Local notifications via `flutter_local_notifications` for timer end alerts.
- App Store and Google Play publishing deferred to post-MVP.

### Repository Structure
Monorepo with three independent projects — no shared types, no monorepo tooling:
```
/backend           Rust (Cargo) — Axum + sqlx + utoipa
/frontend-web      Next.js (Bun) — Zustand + TanStack Query
/frontend-mobile   Flutter (Dart) — Riverpod
```

### Deployment
- Rust backend + PostgreSQL: Railway (managed PostgreSQL).
- Next.js frontend: Vercel (free tier).
- Local development: Docker Compose provides PostgreSQL; Rust and Next.js run natively.

### OpenAPI Documentation
- utoipa derive macros on Axum handlers and DTOs auto-generate an OpenAPI 3.0 spec.
- Swagger UI served at `/docs` in development.

## Testing Decisions

### What Makes a Good Test
- Tests assert external behavior, not internal implementation details.
- Rust integration tests hit real endpoints against a test PostgreSQL database — no mocking at the HTTP or database layer.
- Rust unit tests focus on pure domain logic: the session state machine, streak calculation, stats aggregation.
- Frontend tests verify that components render the correct data given props — they do not test API interactions or internal hook state.

### Tested Modules

**Rust backend (TDD — tests written first):**
- **session module**: Unit tests for the state machine (every valid transition, rejection of invalid transitions, abandonment from any state). Integration tests for the full session lifecycle via HTTP endpoints.
- **auth module**: Integration tests for OAuth callback flow (with mocked provider responses). Unit tests for JWT validation.
- **calendar module**: Integration tests verifying correct daily aggregation with known session data.
- **stats module**: Unit tests for streak algorithm (various patterns of daily activity). Integration tests for full stats endpoint.
- **topics module**: Integration tests verifying distinct, recency-ordered topics.
- **settings module**: Integration tests for CRUD and default values.

**Next.js frontend (render tests):**
- Calendar grid component: renders correct dates for a given month, displays correct counts.
- Timer display: shows correct countdown format (MM:SS) for various remaining times.
- Session list: renders paginated sessions with correct topic, date, status.
- Stats dashboard: renders metrics, streak, and topic breakdown from provided data.
- Topic input: renders autocomplete suggestions from provided topic list.

**Flutter mobile:** Widget tests TBD — same principles as web render tests.

### Prior Art
- This is a greenfield project. Tests will follow the patterns from the `rust-axum-tdd` skill: domain-first, ports and adapters, layered architecture with thin handlers and testable domain modules.

## Out of Scope

- Email/password authentication (Phase 3, post-MVP).
- Google Calendar sync — the calendar is entirely in-app, no external calendar integration.
- Offline support — the app requires an internet connection. Timer state is not persisted server-side during active countdown.
- Push notifications (FCM/APNs) — only local browser notifications and mobile local notifications are in scope.
- Pause/resume during a pomodoro session.
- Long breaks after N pomodoros (traditional Pomodoro Technique long break).
- Social features (public profiles, leaderboards, friend sharing).
- Dark mode, internationalization (i18n), accessibility beyond semantic HTML.
- Admin dashboard, user management, or multi-tenancy.

## Further Notes

- The pomodoro durations are fixed in the UI at 25/5 but configurable in settings — the settings provide the source of truth, and the timer reads from settings on mount.
- Streak is defined as consecutive calendar days (UTC) with at least one completed pomodoro. Today counts toward the streak if at least one session is completed today.
- Topic autocomplete returns the most recently used distinct topics first, limited to 20 suggestions. Matching is prefix-based.
- The timer is purely client-side by design — it avoids the complexity of server-backed timers and WebSocket connections for a personal productivity tool.
- Build order: backend API built first with full integration test coverage, then web and mobile frontends developed in parallel against the stable API contract.
