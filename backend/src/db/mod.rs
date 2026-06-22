use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::RwLock;

static POOL: RwLock<Option<PgPool>> = RwLock::new(None);

pub async fn init_pool(database_url: &str) -> PgPool {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .expect("Failed to connect to database");

    // Run migrations
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let mut guard = POOL.write().expect("Pool lock poisoned");
    *guard = Some(pool.clone());

    pool
}

/// Set the global pool directly (for tests)
pub fn set_pool(pool: PgPool) {
    let mut guard = POOL.write().expect("Pool lock poisoned");
    *guard = Some(pool);
}

pub async fn get_pool() -> PgPool {
    POOL.read()
        .expect("Pool lock poisoned")
        .as_ref()
        .expect("Database pool not initialized. Call init_pool first.")
        .clone()
}
