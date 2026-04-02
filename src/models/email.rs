use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct EmailRow {
    pub id: i64,
    pub uuid: Uuid,
    pub user_id: i64,
    pub address: String,
    pub is_primary: bool,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateEmail {
    pub user_id: i64,
    pub address: String,
    pub is_primary: Option<bool>,  // Optional, defaults to false in DB
    pub is_active: Option<bool>,    // Optional, defaults to true in DB
}

#[derive(Deserialize)]
pub struct PatchEmail {
    pub address: Option<String>,
    pub is_primary: Option<bool>,
    pub is_active: Option<bool>,
}

// Optional: For bulk email operations
#[derive(Deserialize)]
pub struct CreateMultipleEmails {
    pub user_id: i64,
    pub emails: Vec<CreateEmail>,
}

// Optional: For email verification flow
#[derive(Deserialize)]
pub struct VerifyEmail {
    pub verification_code: String,
}

// Optional: Response for email operations
#[derive(Serialize)]
pub struct EmailResponse {
    pub success: bool,
    pub message: String,
    pub data: Option<EmailRow>,
}