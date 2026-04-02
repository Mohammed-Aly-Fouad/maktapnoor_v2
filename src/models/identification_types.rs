use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct IdentificationTypesRow {
    pub id: Uuid,
    pub slug: String,
    pub name_en: String,
    pub name_ar: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateIdentificationTypes {
    pub slug: String,
    pub name_en: String,
    pub name_ar: String,
}

#[derive(Deserialize)]
pub struct PatchIdentificationTypes {
    pub slug: Option<String>,
    pub name_en: Option<String>,
    pub name_ar: Option<String>,
}