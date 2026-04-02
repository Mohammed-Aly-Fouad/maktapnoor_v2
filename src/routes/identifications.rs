use axum::{
    extract::{Path, State},
    routing::{get, delete, patch},
    Json, Router, http::StatusCode,
};
use serde_json::json;
use sqlx::PgPool;
use crate::models::identification::{UserIdentificationRow, CreateUserIdentification, PatchUserIdentification};

// 1. GET ALL (Active only)
pub async fn get_all_user_ids(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, UserIdentificationRow>(
        "SELECT * FROM user_identifications WHERE deleted_at IS NULL ORDER BY created_at DESC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. GET BY USER (Hierarchical filtering)
pub async fn get_ids_by_user(State(pool): State<PgPool>, Path(user_id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, UserIdentificationRow>(
        "SELECT * FROM user_identifications WHERE user_id = $1 AND deleted_at IS NULL ORDER BY is_primary DESC"
    )
    .bind(user_id)
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 3. CREATE
pub async fn create_user_id(State(pool): State<PgPool>, Json(payload): Json<CreateUserIdentification>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let is_active = payload.is_active.unwrap_or(true);
    let is_primary = payload.is_primary.unwrap_or(false);
    
    let row = sqlx::query_as::<_, UserIdentificationRow>(
        r#"INSERT INTO user_identifications (
            user_id, identification_type_id, issuing_country_id, nationality_id, 
            birth_governorate_id, document_number, issuance_date, expiry_date, 
            is_primary, is_active
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) 
        RETURNING *"#
    )
    .bind(payload.user_id)
    .bind(payload.identification_type_id)
    .bind(payload.issuing_country_id)
    .bind(payload.nationality_id)
    .bind(payload.birth_governorate_id)
    .bind(&payload.document_number)
    .bind(payload.issuance_date)
    .bind(payload.expiry_date)
    .bind(is_primary)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 4. GET BY ID
pub async fn get_user_id_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, UserIdentificationRow>(
        "SELECT * FROM user_identifications WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification not found"})))),
    }
}

// 5. PATCH (Partial Update)
pub async fn patch_user_id(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchUserIdentification>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, UserIdentificationRow>(
        r#"UPDATE user_identifications SET 
            issuing_country_id = COALESCE($1, issuing_country_id),
            nationality_id = COALESCE($2, nationality_id),
            birth_governorate_id = COALESCE($3, birth_governorate_id),
            document_number = COALESCE($4, document_number),
            issuance_date = COALESCE($5, issuance_date),
            expiry_date = COALESCE($6, expiry_date),
            is_primary = COALESCE($7, is_primary),
            is_active = COALESCE($8, is_active),
            updated_at = NOW()
           WHERE id = $9 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(payload.issuing_country_id)
    .bind(payload.nationality_id)
    .bind(payload.birth_governorate_id)
    .bind(&payload.document_number)
    .bind(payload.issuance_date)
    .bind(payload.expiry_date)
    .bind(payload.is_primary)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification not found"})))),
    }
}

// 6. SOFT DELETE
pub async fn delete_user_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE user_identifications SET deleted_at = NOW(), is_active = false WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Identification {} soft deleted", id)}))))
}

// 7. HARD DELETE
pub async fn hard_delete_user_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM user_identifications WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Identification {} permanently deleted", id)}))))
}

// 8. RESTORE
pub async fn restore_user_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, UserIdentificationRow>(
        "UPDATE user_identifications SET deleted_at = NULL, is_active = true WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Identification restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_user_ids).post(create_user_id))
        .route("/user/{user_id}", get(get_ids_by_user))
        .route("/{id}", 
            get(get_user_id_by_id)
            .delete(delete_user_id)
            .patch(patch_user_id)
        )
        .route("/{id}/hard", delete(hard_delete_user_id))
        .route("/{id}/restore", patch(restore_user_id))
}