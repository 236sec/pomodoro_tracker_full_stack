use backend::build_app;

#[tokio::main]
async fn main() {
    // Load .env
    dotenvy::dotenv().ok();

    // Init database
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    backend::db::init_pool(&database_url).await;

    let app = build_app();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
