use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid; // Ensure you have the 'uuid' crate with 'serde' and 'v4' features

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct CountryRow {
    pub id: i64,
    pub uuid: Uuid,
    pub iso_alpha3: String, // Changed from alpha2 to alpha3 per SQL
    pub name_en: String,
    pub name_ar: String,
    pub flag_emoji: Option<String>,
    pub flag_link: Option<String>, // Added
    pub calling_code: String,
    pub is_active: bool, // Added
    pub deleted_at: Option<DateTime<Utc>>, // Added for soft deletes
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateCountry {
    pub iso_alpha3: String, // Matches SQL iso_alpha3
    pub name_en: String,
    pub name_ar: String,
    pub flag_emoji: Option<String>,
    pub flag_link: Option<String>,
    pub calling_code: String,
    // Note: uuid, is_active, and timestamps usually have DB defaults
}

#[derive(Deserialize)]
pub struct PatchCountry {
    pub iso_alpha3: Option<String>,
    pub name_en: Option<String>,
    pub name_ar: Option<String>,
    pub flag_emoji: Option<Option<String>>, // Double Option for nullable fields
    pub flag_link: Option<Option<String>>,  // Double Option for nullable fields
    pub calling_code: Option<String>,
    pub is_active: Option<bool>,
}