use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::id_type::{IdentificationTypeRow, CreateIdentificationType, PatchIdentificationType};

// 1. GET ALL (Active only)
pub async fn get_all_id_types(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, IdentificationTypeRow>(
        "SELECT * FROM identification_types WHERE deleted_at IS NULL ORDER BY slug ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. GET BY SLUG (Specific lookup)
pub async fn get_id_type_by_slug(State(pool): State<PgPool>, Path(slug): Path<String>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, IdentificationTypeRow>(
        "SELECT * FROM identification_types WHERE slug = $1 AND deleted_at IS NULL"
    )
    .bind(slug)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification type not found"})))),
    }
}

// 3. CREATE
pub async fn create_id_type(State(pool): State<PgPool>, Json(payload): Json<CreateIdentificationType>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let is_active = payload.is_active.unwrap_or(true);
    
    let row = sqlx::query_as::<_, IdentificationTypeRow>(
        r#"INSERT INTO identification_types (slug, name_en, name_ar, regex_pattern, description_ar, is_active)
           VALUES ($1, $2, $3, $4, $5, $6) 
           RETURNING *"#
    )
    .bind(&payload.slug)
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .bind(&payload.regex_pattern)
    .bind(&payload.description_ar)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 4. GET BY ID
pub async fn get_id_type_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, IdentificationTypeRow>(
        "SELECT * FROM identification_types WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification type not found"})))),
    }
}

// 5. PATCH (Partial Update)
pub async fn patch_id_type(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchIdentificationType>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, IdentificationTypeRow>(
        r#"UPDATE identification_types SET 
            slug = COALESCE($1, slug),
            name_en = COALESCE($2, name_en),
            name_ar = COALESCE($3, name_ar),
            regex_pattern = COALESCE($4, regex_pattern),
            description_ar = COALESCE($5, description_ar),
            is_active = COALESCE($6, is_active),
            updated_at = NOW()
           WHERE id = $7 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(&payload.slug)
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .bind(&payload.regex_pattern)
    .bind(&payload.description_ar)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification type not found"})))),
    }
}

// 6. SOFT DELETE
pub async fn delete_id_type(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE identification_types SET deleted_at = NOW(), is_active = false WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification type not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("ID type {} soft deleted", id)}))))
}

// 7. HARD DELETE
pub async fn hard_delete_id_type(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM identification_types WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Identification type not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("ID type {} permanently deleted", id)}))))
}

// 8. RESTORE
pub async fn restore_id_type(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, IdentificationTypeRow>(
        "UPDATE identification_types SET deleted_at = NULL, is_active = true WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "ID type restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "ID type not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_id_types).post(create_id_type))
        .route("/slug/{slug}", get(get_id_type_by_slug))
        .route("/{id}", 
            get(get_id_type_by_id)
            .delete(delete_id_type)
            .patch(patch_id_type)
        )
        .route("/{id}/hard", delete(hard_delete_id_type))
        .route("/{id}/restore", patch(restore_id_type))
}