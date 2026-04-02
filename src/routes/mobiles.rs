use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::mobile::{MobileRow, CreateMobile, PatchMobile};

// 1. GET ALL
pub async fn get_all_mobiles(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, MobileRow>(
        "SELECT * FROM mobiles WHERE deleted_at IS NULL ORDER BY is_primary DESC, is_whatsapp DESC, created_at ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. GET BY USER
pub async fn get_mobiles_by_user(State(pool): State<PgPool>, Path(user_id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, MobileRow>(
        "SELECT * FROM mobiles WHERE user_id = $1 AND deleted_at IS NULL ORDER BY is_primary DESC, is_whatsapp DESC, created_at ASC"
    )
    .bind(user_id)
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 3. CREATE (With Primary Mobile Logic)
pub async fn create_mobile(State(pool): State<PgPool>, Json(payload): Json<CreateMobile>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let mut tx = pool.begin().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // Check if mobile number already exists for this country
    let exists: Option<bool> = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mobiles WHERE number = $1 AND country_id = $2 AND deleted_at IS NULL)"
    )
    .bind(&payload.number)
    .bind(payload.country_id)
    .fetch_one(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if exists == Some(true) {
        return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Mobile number already exists for this country"}))));
    }

    // If new mobile is primary, unset existing primary mobiles for this user
    let is_primary = payload.is_primary.unwrap_or(false);
    if is_primary {
        sqlx::query("UPDATE mobiles SET is_primary = false WHERE user_id = $1 AND is_primary = true AND deleted_at IS NULL")
            .bind(payload.user_id)
            .execute(&mut *tx).await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    }

    let is_whatsapp = payload.is_whatsapp.unwrap_or(false);
    let is_active = payload.is_active.unwrap_or(true);
    
    let row = sqlx::query_as::<_, MobileRow>(
        r#"INSERT INTO mobiles (user_id, country_id, number, is_primary, is_whatsapp, is_active)
           VALUES ($1, $2, $3, $4, $5, $6) 
           RETURNING *"#
    )
    .bind(payload.user_id)
    .bind(payload.country_id)
    .bind(&payload.number)
    .bind(is_primary)
    .bind(is_whatsapp)
    .bind(is_active)
    .fetch_one(&mut *tx).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;

    tx.commit().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 4. GET BY ID
pub async fn get_mobile_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, MobileRow>(
        "SELECT * FROM mobiles WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"})))),
    }
}

// 5. GET BY UUID (Public identifier)
pub async fn get_mobile_by_uuid(State(pool): State<PgPool>, Path(uuid): Path<uuid::Uuid>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, MobileRow>(
        "SELECT * FROM mobiles WHERE uuid = $1 AND deleted_at IS NULL"
    )
    .bind(uuid)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"})))),
    }
}

// 6. GET BY NUMBER AND COUNTRY
pub async fn get_mobile_by_number(
    State(pool): State<PgPool>,
    Path((number, country_id)): Path<(String, i64)>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, MobileRow>(
        "SELECT * FROM mobiles WHERE number = $1 AND country_id = $2 AND deleted_at IS NULL"
    )
    .bind(number)
    .bind(country_id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"})))),
    }
}

// 7. PATCH (Partial Update with Soft Delete support)
pub async fn patch_mobile(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchMobile>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let mut tx = pool.begin().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // First get the user_id for this mobile
    let mobile_user = sqlx::query_scalar::<_, i64>("SELECT user_id FROM mobiles WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut *tx).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some(user_id) = mobile_user else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"}))));
    };

    // If updating mobile number or country, check uniqueness
    if payload.number.is_some() || payload.country_id.is_some() {
        let _new_number = payload.number.as_ref().unwrap_or(&String::new());
        let _new_country_id = payload.country_id.unwrap_or(0);
        
        // Get current values if not being updated
        let current: Option<(String, i64)> = if payload.number.is_none() || payload.country_id.is_none() {
            sqlx::query_as("SELECT number, country_id FROM mobiles WHERE id = $1")
                .bind(id)
                .fetch_optional(&mut *tx).await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?
        } else {
            None
        };
        
       let check_number = payload.number.as_ref()
    .unwrap_or_else(|| &current.as_ref().unwrap().0);

let check_country_id = payload.country_id
    .unwrap_or_else(|| current.as_ref().map(|c| c.1).unwrap_or(0));
        
        let exists: Option<bool> = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM mobiles WHERE number = $1 AND country_id = $2 AND id != $3 AND deleted_at IS NULL)"
        )
        .bind(check_number)
        .bind(check_country_id)
        .bind(id)
        .fetch_one(&mut *tx).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

        if exists == Some(true) {
            return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Mobile number already exists for this country"}))));
        }
    }

    // If setting to primary, demote existing primary mobile first
    if let Some(true) = payload.is_primary {
        sqlx::query("UPDATE mobiles SET is_primary = false WHERE user_id = $1 AND is_primary = true AND deleted_at IS NULL")
            .bind(user_id)
            .execute(&mut *tx).await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    }

    let row = sqlx::query_as::<_, MobileRow>(
        r#"UPDATE mobiles SET 
            country_id = COALESCE($1, country_id),
            number = COALESCE($2, number),
            is_primary = COALESCE($3, is_primary),
            is_whatsapp = COALESCE($4, is_whatsapp),
            is_active = COALESCE($5, is_active),
            updated_at = NOW()
           WHERE id = $6 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(payload.country_id)
    .bind(&payload.number)
    .bind(payload.is_primary)
    .bind(payload.is_whatsapp)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    tx.commit().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"})))),
    }
}

// 8. SOFT DELETE
pub async fn delete_mobile(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    // Check if this is the only active mobile for the user
    let mobile_info: Option<(i64, bool)> = sqlx::query_as(
        "SELECT user_id, is_primary FROM mobiles WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some((user_id, is_primary)) = mobile_info else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"}))));
    };

    // Count remaining active mobiles for this user
    let active_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM mobiles WHERE user_id = $1 AND deleted_at IS NULL AND id != $2"
    )
    .bind(user_id)
    .bind(id)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if active_count == 0 {
        return Err((StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": "Cannot delete the last active mobile number. User must have at least one mobile number."}))));
    }

    let result = sqlx::query("UPDATE mobiles SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"}))));
    }

    // If we deleted a primary mobile, set another mobile as primary
    if is_primary {
        sqlx::query(
            "UPDATE mobiles SET is_primary = true 
             WHERE user_id = $1 AND deleted_at IS NULL 
             ORDER BY created_at ASC LIMIT 1"
        )
        .bind(user_id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    }

    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Mobile {} soft deleted", id)}))))
}

// 9. HARD DELETE (Permanent - use with caution)
pub async fn hard_delete_mobile(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM mobiles WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Mobile {} permanently deleted", id)}))))
}

// 10. RESTORE (Restore soft-deleted mobile)
pub async fn restore_mobile(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    // Check if mobile number is still unique when restoring
    let mobile_data: Option<(String, i64, i64)> = sqlx::query_as(
        "SELECT number, country_id, user_id FROM mobiles WHERE id = $1 AND deleted_at IS NOT NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some((number, country_id, _user_id)) = mobile_data else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found or already active"}))));
    };

    // Check if another active mobile has the same number and country
    let exists: Option<bool> = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mobiles WHERE number = $1 AND country_id = $2 AND deleted_at IS NULL AND id != $3)"
    )
    .bind(&number)
    .bind(country_id)
    .bind(id)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if exists == Some(true) {
        return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Mobile number already exists in active state for this country"}))));
    }

    let row = sqlx::query_as::<_, MobileRow>(
        "UPDATE mobiles SET deleted_at = NULL, updated_at = NOW() WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Mobile restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found or already active"})))),
    }
}

// 11. SET AS PRIMARY (Helper endpoint)
pub async fn set_primary_mobile(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let mut tx = pool.begin().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // Get user_id from the mobile
    let user_id: Option<i64> = sqlx::query_scalar(
        "SELECT user_id FROM mobiles WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some(user_id) = user_id else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"}))));
    };

    // Demote current primary
    sqlx::query(
        "UPDATE mobiles SET is_primary = false WHERE user_id = $1 AND is_primary = true AND deleted_at IS NULL"
    )
    .bind(user_id)
    .execute(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // Set new primary
    let row = sqlx::query_as::<_, MobileRow>(
        "UPDATE mobiles SET is_primary = true, updated_at = NOW() WHERE id = $1 RETURNING *"
    )
    .bind(id)
    .fetch_one(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    tx.commit().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Primary mobile updated"}))))
}

// 12. TOGGLE WHATSAPP (Helper endpoint)
pub async fn toggle_whatsapp_mobile(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, MobileRow>(
        "UPDATE mobiles SET is_whatsapp = NOT is_whatsapp, updated_at = NOW() WHERE id = $1 AND deleted_at IS NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": format!("WhatsApp status toggled to {}", row.is_whatsapp)})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Mobile not found"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_mobiles).post(create_mobile))
        .route("/user/{user_id}", get(get_mobiles_by_user))
        .route("/uuid/{uuid}", get(get_mobile_by_uuid))
        .route("/number/{number}/{country_id}", get(get_mobile_by_number))
        .route("/{id}", 
            get(get_mobile_by_id)
            .delete(delete_mobile)  // Soft delete
            .patch(patch_mobile)
        )
        .route("/{id}/hard", delete(hard_delete_mobile))  // Permanent delete
        .route("/{id}/restore", patch(restore_mobile))    // Restore soft-deleted
        .route("/{id}/set-primary", patch(set_primary_mobile)) // Set as primary
        .route("/{id}/toggle-whatsapp", patch(toggle_whatsapp_mobile)) // Toggle WhatsApp
}