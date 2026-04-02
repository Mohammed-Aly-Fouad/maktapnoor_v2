use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, patch, delete};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::status::{RequestStatusRow, CreateRequestStatus, PatchRequestStatus};

// 1. GET ALL (Active Only)
pub async fn get_all_statuses(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, RequestStatusRow>(
        "SELECT * FROM request_statuses WHERE deleted_at IS NULL ORDER BY id ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. CREATE
pub async fn create_status(State(pool): State<PgPool>, Json(payload): Json<CreateRequestStatus>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    // Check uniqueness (even against soft-deleted to prevent name collisions)
    let exists: Option<bool> = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM request_statuses WHERE (name_en = $1 OR name_ar = $2) AND deleted_at IS NULL)"
    )
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if exists == Some(true) {
        return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Status name already exists"}))));
    }

    let is_active = payload.is_active.unwrap_or(true);

    let row = sqlx::query_as::<_, RequestStatusRow>(
        r#"INSERT INTO request_statuses (name_en, name_ar, color_code, is_active)
           VALUES ($1, $2, $3, $4) 
           RETURNING *"#
    )
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .bind(&payload.color_code)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 3. GET BY ID
pub async fn get_status_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, RequestStatusRow>(
        "SELECT * FROM request_statuses WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Status not found"})))),
    }
}

// 4. GET BY UUID
pub async fn get_status_by_uuid(State(pool): State<PgPool>, Path(uuid): Path<Uuid>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, RequestStatusRow>(
        "SELECT * FROM request_statuses WHERE uuid = $1 AND deleted_at IS NULL"
    )
    .bind(uuid)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Status not found"})))),
    }
}

// 5. PATCH (Partial Update)
pub async fn patch_status(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchRequestStatus>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    // If updating names, check uniqueness against other rows
    if payload.name_en.is_some() || payload.name_ar.is_some() {
        // We fetch current values if one is missing from payload to ensure the OR check is accurate
        let current: (String, String) = sqlx::query_as("SELECT name_en, name_ar FROM request_statuses WHERE id = $1")
            .bind(id)
            .fetch_one(&pool).await
            .map_err(|_| (StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Status not found"}))))?;

        let check_en = payload.name_en.as_ref().unwrap_or(&current.0);
        let check_ar = payload.name_ar.as_ref().unwrap_or(&current.1);

        let exists: Option<bool> = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM request_statuses WHERE (name_en = $1 OR name_ar = $2) AND id != $3 AND deleted_at IS NULL)"
        )
        .bind(check_en)
        .bind(check_ar)
        .bind(id)
        .fetch_one(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

        if exists == Some(true) {
            return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Status name already in use"}))));
        }
    }

    let row = sqlx::query_as::<_, RequestStatusRow>(
        r#"UPDATE request_statuses SET 
            name_en = COALESCE($1, name_en),
            name_ar = COALESCE($2, name_ar),
            color_code = COALESCE($3, color_code),
            is_active = COALESCE($4, is_active),
            updated_at = NOW()
           WHERE id = $5 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(payload.name_en)
    .bind(payload.name_ar)
    .bind(payload.color_code)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Status not found"})))),
    }
}

// 6. SOFT DELETE
pub async fn delete_status(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE request_statuses SET deleted_at = NOW(), is_active = false WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Status not found"}))));
    }

    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Status {} soft deleted", id)}))))
}

// 7. HARD DELETE (Permanent)
pub async fn hard_delete_status(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM request_statuses WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Status not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Status {} permanently deleted", id)}))))
}

// 8. RESTORE
pub async fn restore_status(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, RequestStatusRow>(
        "UPDATE request_statuses SET deleted_at = NULL, is_active = true, updated_at = NOW() WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Status restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Status not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_statuses).post(create_status))
        .route("/uuid/{uuid}", get(get_status_by_uuid))
        .route("/{id}", 
            get(get_status_by_id)
            .delete(delete_status)
            .patch(patch_status)
        )
        .route("/{id}/hard", delete(hard_delete_status))
        .route("/{id}/restore", patch(restore_status))
}