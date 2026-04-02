use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::district::{DistrictRow, CreateDistrict, PatchDistrict};

// 1. GET ALL (Active only)
pub async fn get_all_districts(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, DistrictRow>(
        "SELECT * FROM districts WHERE deleted_at IS NULL ORDER BY city_id ASC, name_en ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. GET BY CITY (Hierarchical filtering)
pub async fn get_districts_by_city(State(pool): State<PgPool>, Path(city_id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, DistrictRow>(
        "SELECT * FROM districts WHERE city_id = $1 AND deleted_at IS NULL ORDER BY name_en ASC"
    )
    .bind(city_id)
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 3. CREATE
pub async fn create_district(State(pool): State<PgPool>, Json(payload): Json<CreateDistrict>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let is_active = payload.is_active.unwrap_or(true);
    
    let row = sqlx::query_as::<_, DistrictRow>(
        r#"INSERT INTO districts (name_ar, name_en, city_id, is_active)
           VALUES ($1, $2, $3, $4) 
           RETURNING *"#
    )
    .bind(&payload.name_ar)
    .bind(&payload.name_en)
    .bind(payload.city_id)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 4. GET BY ID
pub async fn get_district_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, DistrictRow>(
        "SELECT * FROM districts WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({ "success": false, "message": "District not found" })))),
    }
}

// 5. PATCH (Partial Update)
pub async fn patch_district(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchDistrict>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, DistrictRow>(
        r#"UPDATE districts SET 
            name_ar = COALESCE($1, name_ar),
            name_en = COALESCE($2, name_en),
            city_id = COALESCE($3, city_id),
            is_active = COALESCE($4, is_active),
            updated_at = NOW()
           WHERE id = $5 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(&payload.name_ar)
    .bind(&payload.name_en)
    .bind(payload.city_id)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({ "success": false, "message": "District not found" })))),
    }
}

// 6. SOFT DELETE
pub async fn delete_district(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE districts SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "District not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("District {} soft deleted", id)}))))
}

// 7. HARD DELETE (Permanent)
pub async fn hard_delete_district(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM districts WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "District not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("District {} permanently deleted", id)}))))
}

// 8. RESTORE
pub async fn restore_district(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, DistrictRow>(
        "UPDATE districts SET deleted_at = NULL WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "District restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "District not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_districts).post(create_district))
        .route("/city/{city_id}", get(get_districts_by_city))
        .route("/{id}", 
            get(get_district_by_id)
            .delete(delete_district)
            .patch(patch_district)
        )
        .route("/{id}/hard", delete(hard_delete_district))
        .route("/{id}/restore", patch(restore_district))
}