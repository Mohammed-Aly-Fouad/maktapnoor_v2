use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::address::{AddressRow, CreateAddress, PatchAddress};

// 1. GET ALL
pub async fn get_all_addresses(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, AddressRow>(
        "SELECT * FROM addresses WHERE deleted_at IS NULL ORDER BY is_primary DESC, created_at DESC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. GET BY USER (New endpoint for user-specific addresses)
pub async fn get_addresses_by_user(State(pool): State<PgPool>, Path(user_id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, AddressRow>(
        "SELECT * FROM addresses WHERE user_id = $1 AND deleted_at IS NULL ORDER BY is_primary DESC, created_at DESC"
    )
    .bind(user_id)
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 3. CREATE (With Primary Address Logic)
pub async fn create_address(State(pool): State<PgPool>, Json(payload): Json<CreateAddress>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let mut tx = pool.begin().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // If new address is primary, unset existing primary addresses for this user
    let is_primary = payload.is_primary.unwrap_or(false);
    if is_primary {
        sqlx::query("UPDATE addresses SET is_primary = false WHERE user_id = $1 AND is_primary = true AND deleted_at IS NULL")
            .bind(payload.user_id)
            .execute(&mut *tx).await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    }

    let is_active = payload.is_active.unwrap_or(true);
    
    let row = sqlx::query_as::<_, AddressRow>(
        r#"INSERT INTO addresses (user_id, city_id, district_id, address_line, postal_code, is_primary, is_active)
           VALUES ($1, $2, $3, $4, $5, $6, $7) 
           RETURNING *"#
    )
    .bind(payload.user_id)
    .bind(payload.city_id)
    .bind(payload.district_id)
    .bind(&payload.address_line)
    .bind(&payload.postal_code)
    .bind(is_primary)
    .bind(is_active)
    .fetch_one(&mut *tx).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;

    tx.commit().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 4. GET BY ID
pub async fn get_address_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, AddressRow>(
        "SELECT * FROM addresses WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Address not found"})))),
    }
}

// 5. PATCH (Partial Update with Soft Delete support)
pub async fn patch_address(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchAddress>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let mut tx = pool.begin().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // First get the user_id for this address
    let address_user = sqlx::query_scalar::<_, i64>("SELECT user_id FROM addresses WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut *tx).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some(user_id) = address_user else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Address not found"}))));
    };

    // If setting to primary, demote existing primary address first
    if let Some(true) = payload.is_primary {
        sqlx::query("UPDATE addresses SET is_primary = false WHERE user_id = $1 AND is_primary = true AND deleted_at IS NULL")
            .bind(user_id)
            .execute(&mut *tx).await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    }

    let row = sqlx::query_as::<_, AddressRow>(
        r#"UPDATE addresses SET 
            city_id = COALESCE($1, city_id),
            district_id = COALESCE($2, district_id),
            address_line = COALESCE($3, address_line),
            postal_code = COALESCE($4, postal_code),
            is_primary = COALESCE($5, is_primary),
            is_active = COALESCE($6, is_active),
            updated_at = NOW()
           WHERE id = $7 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(payload.city_id)
    .bind(payload.district_id)
    .bind(&payload.address_line)
    .bind(&payload.postal_code)
    .bind(payload.is_primary)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    tx.commit().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Address not found"})))),
    }
}

// 6. SOFT DELETE (Recommended over hard delete)
pub async fn delete_address(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE addresses SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Address not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Address {} soft deleted", id)}))))
}

// 7. HARD DELETE (Permanent - use with caution)
pub async fn hard_delete_address(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM addresses WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Address not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Address {} permanently deleted", id)}))))
}

// 8. RESTORE (Restore soft-deleted address)
pub async fn restore_address(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, AddressRow>(
        "UPDATE addresses SET deleted_at = NULL WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Address restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Address not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_addresses).post(create_address))
        .route("/user/{user_id}", get(get_addresses_by_user))
        .route("/{id}", 
            get(get_address_by_id)
            .delete(delete_address)  // Now soft delete
            .patch(patch_address)
        )
        .route("/{id}/hard", delete(hard_delete_address))  // Permanent delete
        .route("/{id}/restore", patch(restore_address))    // Restore soft-deleted
}