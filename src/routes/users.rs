use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::user::{UserRow, CreateUser, PatchUser};

// NOTE: You'll need a hashing crate like 'bcrypt' or 'argon2'
// fn hash_password(password: &str) -> String { ... }

// 1. GET ALL (Active only)
pub async fn get_all_users(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, UserRow>(
        "SELECT * FROM users WHERE deleted_at IS NULL ORDER BY created_at DESC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. CREATE (With Password Hashing)
pub async fn create_user(State(pool): State<PgPool>, Json(payload): Json<CreateUser>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let is_active = payload.is_active.unwrap_or(true);
    
    // Hash the password before saving
    // let hashed = hash_password(&payload.password);
    let hashed = payload.password; // Placeholder: Replace with actual hashing logic

    let row = sqlx::query_as::<_, UserRow>(
        r#"INSERT INTO users (first_name, last_name, birth_date, role_id, password_hash, is_active)
           VALUES ($1, $2, $3, $4, $5, $6) 
           RETURNING *"#
    )
    .bind(&payload.first_name)
    .bind(&payload.last_name)
    .bind(payload.birth_date)
    .bind(payload.role_id)
    .bind(hashed)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 3. GET BY ID
pub async fn get_user_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT * FROM users WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "User not found"})))),
    }
}

// 4. PATCH (Partial Update with Optional Password Re-hashing)
pub async fn patch_user(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchUser>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    // If a new password is provided, it should be hashed
    // let hashed_password = payload.password.map(|p| hash_password(&p));
    let hashed_password = payload.password; // Placeholder

    let row = sqlx::query_as::<_, UserRow>(
        r#"UPDATE users SET 
            first_name = COALESCE($1, first_name),
            last_name = COALESCE($2, last_name),
            birth_date = COALESCE($3, birth_date),
            role_id = COALESCE($4, role_id),
            password_hash = COALESCE($5, password_hash),
            is_active = COALESCE($6, is_active),
            updated_at = NOW()
           WHERE id = $7 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(&payload.first_name)
    .bind(&payload.last_name)
    .bind(payload.birth_date)
    .bind(payload.role_id)
    .bind(hashed_password)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "User not found"})))),
    }
}

// 5. SOFT DELETE
pub async fn delete_user(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE users SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "User not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("User {} soft deleted", id)}))))
}

// 6. HARD DELETE
pub async fn hard_delete_user(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "User not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("User {} permanently deleted", id)}))))
}

// 7. RESTORE
pub async fn restore_user(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, UserRow>(
        "UPDATE users SET deleted_at = NULL WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "User restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "User not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_users).post(create_user))
        .route("/{id}", 
            get(get_user_by_id)
            .delete(delete_user)
            .patch(patch_user)
        )
        .route("/{id}/hard", delete(hard_delete_user))
        .route("/{id}/restore", patch(restore_user))
}