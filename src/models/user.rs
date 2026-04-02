use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc, NaiveDate};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct UserRow {
    pub id: i64,
    pub uuid: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub birth_date: NaiveDate,
    pub role_id: i64,
    #[serde(skip_serializing)] // Don't send the hash in API responses
    pub password_hash: String,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUser {
    pub first_name: String,
    pub last_name: String,
    pub birth_date: NaiveDate,
    pub role_id: i64,
    pub password: String, // Plain text password to be hashed in the handler
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct PatchUser {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub role_id: Option<i64>,
    pub password: Option<String>, // If provided, hash it before updating
    pub is_active: Option<bool>,
}