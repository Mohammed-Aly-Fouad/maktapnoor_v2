use maktapnoor_v2::db::init_db;
use maktapnoor_v2::routes::create_router;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    // 1. Initialize Tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "maktapnoor_v2=debug,tower_http=debug,axum::rejection=trace".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is missing in env");
    let server_address = std::env::var("SERVER_ADDRESS").unwrap_or("127.0.0.1:7000".to_string());

    let db_pool = init_db(&database_url).await;
    let app = create_router(db_pool);

    let listener = tokio::net::TcpListener::bind(&server_address).await.unwrap();
    tracing::info!("Server is running on: {}...", &server_address);

    axum::serve(listener, app).await.unwrap();
}