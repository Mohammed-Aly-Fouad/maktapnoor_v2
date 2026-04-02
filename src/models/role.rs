use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RoleRow {
    pub id: i64,
    pub uuid: Uuid,
    pub role_name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateRole {
    pub role_name: String,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct PatchRole {
    pub role_name: Option<String>,
    pub description: Option<Option<String>>, // Double Option to allow setting description to NULL
    pub is_active: Option<bool>,
}