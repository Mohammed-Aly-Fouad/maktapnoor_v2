use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::governorate::{GovernorateRow, CreateGovernorate, PatchGovernorate};

// 1. GET ALL (Active only)
pub async fn get_all_governorates(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, GovernorateRow>(
        "SELECT * FROM governorates WHERE deleted_at IS NULL ORDER BY country_id ASC, name_en ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. GET BY COUNTRY (Specific to hierarchical data)
pub async fn get_governorates_by_country(State(pool): State<PgPool>, Path(country_id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, GovernorateRow>(
        "SELECT * FROM governorates WHERE country_id = $1 AND deleted_at IS NULL ORDER BY name_en ASC"
    )
    .bind(country_id)
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 3. CREATE
pub async fn create_governorate(State(pool): State<PgPool>, Json(payload): Json<CreateGovernorate>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let is_active = payload.is_active.unwrap_or(true);
    
    let row = sqlx::query_as::<_, GovernorateRow>(
        r#"INSERT INTO governorates (iso_3166_2, nat_id_code, name_ar, name_en, country_id, is_active)
           VALUES ($1, $2, $3, $4, $5, $6) 
           RETURNING *"#
    )
    .bind(&payload.iso_3166_2)
    .bind(&payload.nat_id_code)
    .bind(&payload.name_ar)
    .bind(&payload.name_en)
    .bind(payload.country_id)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 4. GET BY ID
pub async fn get_governorate_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, GovernorateRow>(
        "SELECT * FROM governorates WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Governorate not found"})))),
    }
}

// 5. PATCH (Partial Update)
pub async fn patch_governorate(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchGovernorate>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, GovernorateRow>(
        r#"UPDATE governorates SET 
            iso_3166_2 = COALESCE($1, iso_3166_2),
            nat_id_code = COALESCE($2, nat_id_code),
            name_ar = COALESCE($3, name_ar),
            name_en = COALESCE($4, name_en),
            country_id = COALESCE($5, country_id),
            is_active = COALESCE($6, is_active),
            updated_at = NOW()
           WHERE id = $7 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(&payload.iso_3166_2)
    .bind(&payload.nat_id_code) // Handled as Option<Option<String>> for nullability
    .bind(&payload.name_ar)
    .bind(&payload.name_en)
    .bind(payload.country_id)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Governorate not found"})))),
    }
}

// 6. SOFT DELETE
pub async fn delete_governorate(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE governorates SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Governorate not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Governorate {} soft deleted", id)}))))
}

// 7. HARD DELETE
pub async fn hard_delete_governorate(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM governorates WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Governorate not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Governorate {} permanently deleted", id)}))))
}

// 8. RESTORE
pub async fn restore_governorate(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, GovernorateRow>(
        "UPDATE governorates SET deleted_at = NULL WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Governorate restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Governorate not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_governorates).post(create_governorate))
        .route("/country/{country_id}", get(get_governorates_by_country)) // Hierarchy endpoint
        .route("/{id}", 
            get(get_governorate_by_id)
            .delete(delete_governorate)
            .patch(patch_governorate)
        )
        .route("/{id}/hard", delete(hard_delete_governorate))
        .route("/{id}/restore", patch(restore_governorate))
}