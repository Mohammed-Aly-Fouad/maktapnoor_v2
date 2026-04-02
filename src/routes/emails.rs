use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::email::{EmailRow, CreateEmail, PatchEmail};

// 1. GET ALL
pub async fn get_all_emails(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, EmailRow>(
        "SELECT * FROM emails WHERE deleted_at IS NULL ORDER BY is_primary DESC, created_at ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. GET BY USER
pub async fn get_emails_by_user(State(pool): State<PgPool>, Path(user_id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, EmailRow>(
        "SELECT * FROM emails WHERE user_id = $1 AND deleted_at IS NULL ORDER BY is_primary DESC, created_at ASC"
    )
    .bind(user_id)
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 3. CREATE (With Primary Email Logic)
pub async fn create_email(State(pool): State<PgPool>, Json(payload): Json<CreateEmail>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let mut tx = pool.begin().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // Check if email address already exists (including soft-deleted ones)
    let exists: Option<bool> = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM emails WHERE address = $1)")
        .bind(&payload.address)
        .fetch_one(&mut *tx).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if exists == Some(true) {
        return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Email address already exists"}))));
    }

    // If new email is primary, unset existing primary emails for this user
    let is_primary = payload.is_primary.unwrap_or(false);
    if is_primary {
        sqlx::query("UPDATE emails SET is_primary = false WHERE user_id = $1 AND is_primary = true AND deleted_at IS NULL")
            .bind(payload.user_id)
            .execute(&mut *tx).await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    }

    let is_active = payload.is_active.unwrap_or(true);
    
    let row = sqlx::query_as::<_, EmailRow>(
        r#"INSERT INTO emails (user_id, address, is_primary, is_active)
           VALUES ($1, $2, $3, $4) 
           RETURNING *"#
    )
    .bind(payload.user_id)
    .bind(&payload.address)
    .bind(is_primary)
    .bind(is_active)
    .fetch_one(&mut *tx).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;

    tx.commit().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 4. GET BY ID
pub async fn get_email_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, EmailRow>(
        "SELECT * FROM emails WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found"})))),
    }
}

// 5. GET BY UUID (Public identifier)
pub async fn get_email_by_uuid(State(pool): State<PgPool>, Path(uuid): Path<uuid::Uuid>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, EmailRow>(
        "SELECT * FROM emails WHERE uuid = $1 AND deleted_at IS NULL"
    )
    .bind(uuid)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found"})))),
    }
}

// 6. PATCH (Partial Update with Soft Delete support)
pub async fn patch_email(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchEmail>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let mut tx = pool.begin().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // First get the user_id for this email
    let email_user = sqlx::query_scalar::<_, i64>("SELECT user_id FROM emails WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut *tx).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some(user_id) = email_user else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found"}))));
    };

    // If updating email address, check uniqueness
    if let Some(ref address) = payload.address {
        let exists: Option<bool> = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM emails WHERE address = $1 AND id != $2)"
        )
        .bind(address)
        .bind(id)
        .fetch_one(&mut *tx).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

        if exists == Some(true) {
            return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Email address already exists"}))));
        }
    }

    // If setting to primary, demote existing primary email first
    if let Some(true) = payload.is_primary {
        sqlx::query("UPDATE emails SET is_primary = false WHERE user_id = $1 AND is_primary = true AND deleted_at IS NULL")
            .bind(user_id)
            .execute(&mut *tx).await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    }

    let row = sqlx::query_as::<_, EmailRow>(
        r#"UPDATE emails SET 
            address = COALESCE($1, address),
            is_primary = COALESCE($2, is_primary),
            is_active = COALESCE($3, is_active),
            updated_at = NOW()
           WHERE id = $4 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(&payload.address)
    .bind(payload.is_primary)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    tx.commit().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found"})))),
    }
}

// 7. SOFT DELETE
pub async fn delete_email(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    // Check if this is the only active email for the user
    let email_info: Option<(i64, bool)> = sqlx::query_as(
        "SELECT user_id, is_primary FROM emails WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some((user_id, is_primary)) = email_info else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found"}))));
    };

    // Count remaining active emails for this user
    let active_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM emails WHERE user_id = $1 AND deleted_at IS NULL AND id != $2"
    )
    .bind(user_id)
    .bind(id)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if active_count == 0 {
        return Err((StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": "Cannot delete the last active email. User must have at least one email."}))));
    }

    let result = sqlx::query("UPDATE emails SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found"}))));
    }

    // If we deleted a primary email, set another email as primary
    if is_primary {
        sqlx::query(
            "UPDATE emails SET is_primary = true 
             WHERE user_id = $1 AND deleted_at IS NULL 
             ORDER BY created_at ASC LIMIT 1"
        )
        .bind(user_id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    }

    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Email {} soft deleted", id)}))))
}

// 8. HARD DELETE (Permanent - use with caution)
pub async fn hard_delete_email(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM emails WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Email {} permanently deleted", id)}))))
}

// 9. RESTORE (Restore soft-deleted email)
pub async fn restore_email(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    // Check if email address is still unique when restoring
    let email_data: Option<(String, i64)> = sqlx::query_as(
        "SELECT address, user_id FROM emails WHERE id = $1 AND deleted_at IS NOT NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some((address, _user_id)) = email_data else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found or already active"}))));
    };

    // Check if another active email has the same address
    let exists: Option<bool> = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM emails WHERE address = $1 AND deleted_at IS NULL AND id != $2)"
    )
    .bind(&address)
    .bind(id)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if exists == Some(true) {
        return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Email address already exists in active state"}))));
    }

    let row = sqlx::query_as::<_, EmailRow>(
        "UPDATE emails SET deleted_at = NULL, updated_at = NOW() WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Email restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found or already active"})))),
    }
}

// 10. SET AS PRIMARY (Helper endpoint)
pub async fn set_primary_email(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let mut tx = pool.begin().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // Get user_id from the email
    let user_id: Option<i64> = sqlx::query_scalar(
        "SELECT user_id FROM emails WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some(user_id) = user_id else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Email not found"}))));
    };

    // Demote current primary
    sqlx::query(
        "UPDATE emails SET is_primary = false WHERE user_id = $1 AND is_primary = true AND deleted_at IS NULL"
    )
    .bind(user_id)
    .execute(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    // Set new primary
    let row = sqlx::query_as::<_, EmailRow>(
        "UPDATE emails SET is_primary = true, updated_at = NOW() WHERE id = $1 RETURNING *"
    )
    .bind(id)
    .fetch_one(&mut *tx).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    tx.commit().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Primary email updated"}))))
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_emails).post(create_email))
        .route("/user/{user_id}", get(get_emails_by_user))
        .route("/uuid/{uuid}", get(get_email_by_uuid))
        .route("/{id}", 
            get(get_email_by_id)
            .delete(delete_email)  // Soft delete
            .patch(patch_email)
        )
        .route("/{id}/hard", delete(hard_delete_email))  // Permanent delete
        .route("/{id}/restore", patch(restore_email))    // Restore soft-deleted
        .route("/{id}/set-primary", patch(set_primary_email)) // Set as primary
}