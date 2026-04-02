use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use crate::models::country::{CountryRow, CreateCountry, PatchCountry};

// 1. GET ALL (Active only)
pub async fn get_all_countries(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, CountryRow>(
        "SELECT * FROM countries WHERE deleted_at IS NULL ORDER BY name_en ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. CREATE
pub async fn create_country(State(pool): State<PgPool>, Json(payload): Json<CreateCountry>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let is_active = true; // Default for new records
    
    let row = sqlx::query_as::<_, CountryRow>(
        r#"INSERT INTO countries (iso_alpha3, name_en, name_ar, flag_emoji, flag_link, calling_code, is_active)
           VALUES ($1, $2, $3, $4, $5, $6, $7) 
           RETURNING *"#
    )
    .bind(&payload.iso_alpha3)
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .bind(&payload.flag_emoji)
    .bind(&payload.flag_link)
    .bind(&payload.calling_code)
    .bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;
    
    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 3. GET BY ID
pub async fn get_country_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, CountryRow>(
        "SELECT * FROM countries WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Country not found"})))),
    }
}

// 4. PATCH (Partial Update)
pub async fn patch_country(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchCountry>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, CountryRow>(
        r#"UPDATE countries SET 
            iso_alpha3 = COALESCE($1, iso_alpha3),
            name_en = COALESCE($2, name_en),
            name_ar = COALESCE($3, name_ar),
            flag_emoji = COALESCE($4, flag_emoji),
            flag_link = COALESCE($5, flag_link),
            calling_code = COALESCE($6, calling_code),
            is_active = COALESCE($7, is_active),
            updated_at = NOW()
           WHERE id = $8 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(&payload.iso_alpha3)
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .bind(&payload.flag_emoji)
    .bind(&payload.flag_link)
    .bind(&payload.calling_code)
    .bind(payload.is_active)
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Country not found"})))),
    }
}

// 5. SOFT DELETE
pub async fn delete_country(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE countries SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Country not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Country {} soft deleted", id)}))))
}

// 6. HARD DELETE (Permanent)
pub async fn hard_delete_country(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM countries WHERE id = $1")
        .bind(id)
        .execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Country not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Country {} permanently deleted", id)}))))
}

// 7. RESTORE
pub async fn restore_country(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, CountryRow>(
        "UPDATE countries SET deleted_at = NULL WHERE id = $1 AND deleted_at IS NOT NULL RETURNING *"
    )
    .bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Country restored"})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Country not found or already active"})))),
    }
}

// Router configuration
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_countries).post(create_country))
        .route("/{id}", 
            get(get_country_by_id)
            .delete(delete_country)
            .patch(patch_country)
        )
        .route("/{id}/hard", delete(hard_delete_country))
        .route("/{id}/restore", patch(restore_country))
}