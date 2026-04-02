use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AddressRow {
    pub id: i64,
    pub uuid: Uuid,
    pub user_id: i64,
    pub city_id: i64,
    pub district_id: Option<i64>,
    pub address_line: String,
    pub postal_code: Option<String>,
    pub is_primary: bool,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateAddress {
    pub user_id: i64,
    pub city_id: i64,
    pub district_id: Option<i64>,
    pub address_line: String,
    pub postal_code: Option<String>,
    pub is_primary: Option<bool>,  // Optional, defaults to false in DB
    pub is_active: Option<bool>,    // Optional, defaults to true in DB
}

#[derive(Deserialize)]
pub struct PatchAddress {
    pub city_id: Option<i64>,
    pub district_id: Option<i64>,
    pub address_line: Option<String>,
    pub postal_code: Option<String>,
    pub is_primary: Option<bool>,
    pub is_active: Option<bool>,
}