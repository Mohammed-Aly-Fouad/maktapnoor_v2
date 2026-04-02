use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents a full row from the `request_statuses` table.
/// Used for database fetches and full API responses.
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct RequestStatusRow {
    pub id: i64,
    pub uuid: Uuid,
    
    pub name_en: String,
    pub name_ar: String,
    pub color_code: Option<String>,
    
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// DTO for creating a new Request Status.
/// Typically used in a POST request body.
#[derive(Debug, Deserialize)]
pub struct CreateRequestStatus {
    pub name_en: String,
    pub name_ar: String,
    pub color_code: Option<String>,
    pub is_active: Option<bool>, // Defaults to true in DB
}

/// DTO for partial updates (PATCH) of a Request Status.
/// All fields are optional to allow updating only what changed.
#[derive(Debug, Deserialize)]
pub struct PatchRequestStatus {
    pub name_en: Option<String>,
    pub name_ar: Option<String>,
    pub color_code: Option<String>,
    pub is_active: Option<bool>,
}