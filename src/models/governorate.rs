use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use uuid::Uuid; // Ensure you have 'uuid' crate with 'serde' and 'v4' features

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct GovernorateRow {
    pub id: i64,
    pub uuid: Uuid, // Added to match the table
    pub iso_3166_2: String, // Renamed from iso_code to match SQL
    pub nat_id_code: Option<String>, // Table allows NULL, so use Option
    pub name_ar: String,
    pub name_en: String,
    pub country_id: i64,
    pub is_active: bool, // Added
    pub deleted_at: Option<DateTime<Utc>>, // Added for soft delete support
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateGovernorate {
    pub iso_3166_2: String,
    pub nat_id_code: Option<String>,
    pub name_ar: String,
    pub name_en: String,
    pub country_id: i64,
    pub is_active: Option<bool>, // Optional during creation if you want to override the default
}

#[derive(Debug, Deserialize)]
pub struct PatchGovernorate {
    pub iso_3166_2: Option<String>,
    pub nat_id_code: Option<Option<String>>, // Double Option to allow setting to NULL
    pub name_ar: Option<String>,
    pub name_en: Option<String>,
    pub country_id: Option<i64>, 
    pub is_active: Option<bool>,
}