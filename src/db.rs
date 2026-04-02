use sqlx::{postgres::PgPoolOptions, PgPool, ConnectOptions};
use std::time::Duration;
use tracing::log::LevelFilter;

pub async fn init_db(database_url: &str) -> PgPool {
    // Add logging to SQLx queries
    let mut opt = database_url
        .parse::<sqlx::postgres::PgConnectOptions>()
        .expect("Invalid Database URL");
    
    // This will log every SQL query at the DEBUG level
    opt = opt.log_statements(LevelFilter::Debug)
             .log_slow_statements(LevelFilter::Warn, Duration::from_secs(1));

    let db_connection_pool = PgPoolOptions::new()
        .max_connections(3)
        .connect_with(opt) // Use connect_with instead of connect
        .await
        .expect("Database not connected");

    tracing::info!("Connected to DATABASE Successfully!");
    db_connection_pool
}