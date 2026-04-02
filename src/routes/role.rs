use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::role::{RoleRow, CreateRole, PatchRole};

// 1. GET ALL (Active only)
pub async fn get_all_roles(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, RoleRow>(
        "SELECT * FROM roles WHERE deleted_at IS NULL ORDER BY role_name ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;
    tracing::debug!("Hello from roles routes ");
    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. CREATE
pub async fn create_role(State(pool): State<PgPool>, Json(payload): Json<CreateRole>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let is_active = payload.is_active.unwrap_or(true);
    
    let row = sqlx::query_as::<_, RoleRow>(
        r#"INSERT INTO roles (role_name, description, is_active)
           VALUES ($1, $2, $3) 
           RETURNING *"#
    )
    .bind(&payload.role_name)
    .bind(&payload.description)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 3. GET BY ID
pub async fn get_role_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, RoleRow>(
        "SELECT * FROM roles WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Role not found"})))),
    }
}

// 4. PATCH (Partial Update)
pub async fn patch_role(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchRole>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, RoleRow>(
        r#"UPDATE roles SET 
            role_name = COALESCE($1, role_name),
            description = COALESCE($2, description),
            is_active = COALESCE($3, is_active),
            updated_at = NOW()
           WHERE id = $4 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(&payload.role_name)
    .bind(&payload.description) // Handles Option<Option<String>> for nulling out descriptions
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Role not found"})))),
    }
}

// 5. SOFT DELETE
pub async fn delete_role(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE roles SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Role not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Role {} soft deleted", id)}))))
}

// 6. HARD DELETE
pub async fn hard_delete_role(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM roles WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Role not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Role {} permanently deleted", id)}))))
}

// 7. RESTORE
pub async fn restore_role(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, RoleRow>(
        "UPDATE roles SET deleted_at = NULL WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Role restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Role not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_roles).post(create_role))
        .route("/{id}", 
            get(get_role_by_id)
            .delete(delete_role)
            .patch(patch_role)
        )
        .route("/{id}/hard", delete(hard_delete_role))
        .route("/{id}/restore", patch(restore_role))
}