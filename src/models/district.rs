use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct DistrictRow {
    pub id: i64,
    pub uuid: Uuid,
    pub name_ar: String,
    pub name_en: String,
    pub city_id: i64,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDistrict {
    pub name_ar: String,
    pub name_en: String,
    pub city_id: i64,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct PatchDistrict {
    pub name_ar: Option<String>,
    pub name_en: Option<String>,
    pub city_id: Option<i64>,
    pub is_active: Option<bool>,
}