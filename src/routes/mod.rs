pub mod addresses;
pub mod cities;
pub mod countries;
pub mod districts;
pub mod emails;
pub mod governorates;
pub mod id_types;
pub mod mobiles;
pub mod statuses;
pub mod roles;
pub mod services;
pub mod users;
pub mod identifications;

use axum::Router;
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

pub fn create_router(pool: PgPool) -> Router {
    Router::new()
        .nest("/addresses", addresses::router())
        .nest("/cities", cities::router())
        .nest("/countries", countries::router())
        .nest("/districts", districts::router())
        .nest("/emails", emails::router())
        .nest("/governorates", governorates::router())
        .nest("/id_types", id_types::router())
        .nest("/mobiles", mobiles::router())
        .nest("/roles", roles::router())
        .nest("/services", services::router())
        .nest("/statuses", statuses::router())
        .nest("/users", users::router())
        .nest("/identifications", identifications::router())
        .layer(TraceLayer::new_for_http())
        .with_state(pool)
}
