use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents a full row from the `services` table.
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ServiceRow {
    pub id: i64,
    pub uuid: Uuid,
    
    pub name_en: String,
    pub name_ar: String,
    pub description_en: Option<String>,
    pub description_ar: Option<String>,
    
    pub logo_url: Option<String>,
    pub service_url: Option<String>,
    pub manual_url: Option<String>,
    
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// DTO for creating a new Service.
#[derive(Debug, Deserialize)]
pub struct CreateService {
    pub name_en: String,
    pub name_ar: String,
    pub description_en: Option<String>,
    pub description_ar: Option<String>,
    pub logo_url: Option<String>,
    pub service_url: Option<String>,
    pub manual_url: Option<String>,
    pub is_active: Option<bool>, // Defaults to true in DB
}

/// DTO for partial updates (PATCH) of a Service.
#[derive(Debug, Deserialize)]
pub struct PatchService {
    pub name_en: Option<String>,
    pub name_ar: Option<String>,
    pub description_en: Option<String>,
    pub description_ar: Option<String>,
    pub logo_url: Option<String>,
    pub service_url: Option<String>,
    pub manual_url: Option<String>,
    pub is_active: Option<bool>,
}