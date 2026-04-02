use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::city::{CityRow, CreateCity, PatchCity};

// 1. GET ALL (Active only)
pub async fn get_all_cities(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, CityRow>(
        "SELECT * FROM cities WHERE deleted_at IS NULL ORDER BY governorate_id ASC, name_en ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. GET BY GOVERNORATE (Hierarchical filtering)
pub async fn get_cities_by_governorate(State(pool): State<PgPool>, Path(gov_id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, CityRow>(
        "SELECT * FROM cities WHERE governorate_id = $1 AND deleted_at IS NULL ORDER BY name_en ASC"
    )
    .bind(gov_id)
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 3. CREATE
pub async fn create_city(State(pool): State<PgPool>, Json(payload): Json<CreateCity>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let is_active = payload.is_active.unwrap_or(true);
    
    let row = sqlx::query_as::<_, CityRow>(
        r#"INSERT INTO cities (name_ar, name_en, governorate_id, is_active)
           VALUES ($1, $2, $3, $4) 
           RETURNING *"#
    )
    .bind(&payload.name_ar)
    .bind(&payload.name_en)
    .bind(payload.governorate_id)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 4. GET BY ID
pub async fn get_city_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, CityRow>(
        "SELECT * FROM cities WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "City not found"})))),
    }
}

// 5. PATCH (Partial Update)
pub async fn patch_city(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchCity>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, CityRow>(
        r#"UPDATE cities SET 
            name_ar = COALESCE($1, name_ar),
            name_en = COALESCE($2, name_en),
            governorate_id = COALESCE($3, governorate_id),
            is_active = COALESCE($4, is_active),
            updated_at = NOW()
           WHERE id = $5 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(&payload.name_ar)
    .bind(&payload.name_en)
    .bind(payload.governorate_id)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "City not found"})))),
    }
}

// 6. SOFT DELETE
pub async fn delete_city(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE cities SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "City not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("City {} soft deleted", id)}))))
}

// 7. HARD DELETE
pub async fn hard_delete_city(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM cities WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "City not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("City {} permanently deleted", id)}))))
}

// 8. RESTORE
pub async fn restore_city(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, CityRow>(
        "UPDATE cities SET deleted_at = NULL WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "City restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "City not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_cities).post(create_city))
        .route("/governorate/{governorate_id}", get(get_cities_by_governorate))
        .route("/{id}", 
            get(get_city_by_id)
            .delete(delete_city)
            .patch(patch_city)
        )
        .route("/{id}/hard", delete(hard_delete_city))
        .route("/{id}/restore", patch(restore_city))
}