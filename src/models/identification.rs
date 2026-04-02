use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc, NaiveDate};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct UserIdentificationRow {
    pub id: i64,
    pub uuid: Uuid,
    pub user_id: i64,
    pub identification_type_id: i64,
    pub issuing_country_id: i64,
    pub nationality_id: i64,
    pub birth_governorate_id: Option<i64>,
    pub document_number: String,
    pub issuance_date: NaiveDate,
    pub expiry_date: NaiveDate,
    pub is_primary: bool,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserIdentification {
    pub user_id: i64,
    pub identification_type_id: i64,
    pub issuing_country_id: i64,
    pub nationality_id: i64,
    pub birth_governorate_id: Option<i64>,
    pub document_number: String,
    pub issuance_date: NaiveDate,
    pub expiry_date: NaiveDate,
    pub is_primary: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct PatchUserIdentification {
    pub issuing_country_id: Option<i64>,
    pub nationality_id: Option<i64>,
    pub birth_governorate_id: Option<i64>,
    pub document_number: Option<String>,
    pub issuance_date: Option<NaiveDate>,
    pub expiry_date: Option<NaiveDate>,
    pub is_primary: Option<bool>,
    pub is_active: Option<bool>,
}