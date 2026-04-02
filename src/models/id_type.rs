use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct IdentificationTypeRow {
    pub id: i64,
    pub uuid: Uuid,
    pub slug: String,
    pub name_en: String,
    pub name_ar: String,
    pub regex_pattern: Option<String>,
    pub description_ar: Option<String>,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateIdentificationType {
    pub slug: String,
    pub name_en: String,
    pub name_ar: String,
    // Add these fields:
    pub regex_pattern: Option<String>,
    pub description_ar: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Deserialize)]
pub struct PatchIdentificationType {
    pub slug: Option<String>,
    pub name_en: Option<String>,
    pub name_ar: Option<String>,
    // Add these fields:
    pub regex_pattern: Option<String>,
    pub description_ar: Option<String>,
    pub is_active: Option<bool>,
}