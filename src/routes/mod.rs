
pub mod address;
pub mod city;
pub mod country;
pub mod email;
pub mod governorate;
pub mod identification_types;
pub mod mobile;
pub mod role;
pub mod user;
pub mod district;



use axum::Router;
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

pub fn create_router(pool: PgPool) -> Router {
    Router::new()
        .nest("/countries", country::router())
        .nest("/governorates", governorate::router())
        .nest("/cities", city::router())
        .nest("/identifications", identification_types::router())
        .nest("/emails", email::router())
        .nest("/addresses", address::router())
        .nest("/mobiles", mobile::router())
        .nest("/roles", role::router())
        .nest("/users", user::router())
        .layer(TraceLayer::new_for_http())
        .with_state(pool)
}