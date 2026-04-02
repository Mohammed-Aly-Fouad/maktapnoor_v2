use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct MobileRow {
    pub id: i64,
    pub uuid: Uuid,
    pub user_id: i64,
    pub country_id: i64,
    pub number: String,
    pub is_primary: bool,
    pub is_whatsapp: bool,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateMobile {
    pub user_id: i64,
    pub country_id: i64,
    pub number: String,
    pub is_primary: Option<bool>,    // Optional, defaults to false in DB
    pub is_whatsapp: Option<bool>,   // Optional, defaults to false in DB
    pub is_active: Option<bool>,      // Optional, defaults to true in DB
}

#[derive(Deserialize)]
pub struct PatchMobile {
    pub country_id: Option<i64>,
    pub number: Option<String>,
    pub is_primary: Option<bool>,
    pub is_whatsapp: Option<bool>,
    pub is_active: Option<bool>,
}

// Optional: For mobile number formatting
#[derive(Deserialize)]
pub struct VerifyMobile {
    pub verification_code: String,
}

// Optional: For bulk mobile operations
#[derive(Deserialize)]
pub struct CreateMultipleMobiles {
    pub user_id: i64,
    pub mobiles: Vec<CreateMobile>,
}

// Optional: Response for mobile operations
#[derive(Serialize)]
pub struct MobileResponse {
    pub success: bool,
    pub message: String,
    pub data: Option<MobileRow>,
}

// Optional: Formatted mobile number helper
impl MobileRow {
    pub fn formatted_number(&self) -> String {
        format!("+{}{}", self.country_id, self.number)
    }
}

// Optional: Validation helpers
impl CreateMobile {
    pub fn validate(&self) -> Result<(), String> {
        // Check if number is empty
        if self.number.is_empty() {
            return Err("Mobile number cannot be empty".to_string());
        }
        
        // Check length (adjust based on your requirements)
        if self.number.len() < 5 || self.number.len() > 15 {
            return Err("Mobile number must be between 5 and 15 digits".to_string());
        }
        
        // Check if contains only digits (allowing optional + prefix)
        if !self.number.chars().all(|c| c.is_ascii_digit()) {
            return Err("Mobile number should contain only digits".to_string());
        }
        
        Ok(())
    }
}