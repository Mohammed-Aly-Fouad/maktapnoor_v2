// --- HANDLERS ---
use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, delete, patch};
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use crate::models::service::{ServiceRow, CreateService, PatchService};

// 1. GET ALL (Active Only)
pub async fn get_all_services(State(pool): State<PgPool>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let rows = sqlx::query_as::<_, ServiceRow>(
        "SELECT * FROM services WHERE deleted_at IS NULL ORDER BY name_en ASC"
    )
    .fetch_all(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": rows, "amount": rows.len()}))))
}

// 2. CREATE (With Uniqueness Check)
pub async fn create_service(State(pool): State<PgPool>, Json(payload): Json<CreateService>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let exists: Option<bool> = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM services WHERE (name_en = $1 OR name_ar = $2) AND deleted_at IS NULL)"
    )
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if exists == Some(true) {
        return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Service name already exists"}))));
    }

    let is_active = payload.is_active.unwrap_or(true);

    let row = sqlx::query_as::<_, ServiceRow>(
        r#"INSERT INTO services (name_en, name_ar, description_en, description_ar, logo_url, service_url, manual_url, is_active)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8) 
           RETURNING *"#
    )
    .bind(&payload.name_en).bind(&payload.name_ar).bind(&payload.description_en)
    .bind(&payload.description_ar).bind(&payload.logo_url).bind(&payload.service_url)
    .bind(&payload.manual_url).bind(is_active)
    .fetch_one(&pool).await
    .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::CREATED, Json(json!({"success": true, "data": row}))))
}

// 3. GET BY ID / UUID
pub async fn get_service_by_id(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, ServiceRow>("SELECT * FROM services WHERE id = $1 AND deleted_at IS NULL")
        .bind(id).fetch_optional(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Service not found"})))),
    }
}

pub async fn get_service_by_uuid(State(pool): State<PgPool>, Path(uuid): Path<Uuid>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let row = sqlx::query_as::<_, ServiceRow>("SELECT * FROM services WHERE uuid = $1 AND deleted_at IS NULL")
        .bind(uuid).fetch_optional(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Service not found"})))),
    }
}

// 4. PATCH (Partial Update)
pub async fn patch_service(State(pool): State<PgPool>, Path(id): Path<i64>, Json(payload): Json<PatchService>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    if payload.name_en.is_some() || payload.name_ar.is_some() {
        let current: (String, String) = sqlx::query_as("SELECT name_en, name_ar FROM services WHERE id = $1")
            .bind(id).fetch_one(&pool).await
            .map_err(|_| (StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Service not found"}))))?;

        let check_en = payload.name_en.as_ref().unwrap_or(&current.0);
        let check_ar = payload.name_ar.as_ref().unwrap_or(&current.1);

        let exists: Option<bool> = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM services WHERE (name_en = $1 OR name_ar = $2) AND id != $3 AND deleted_at IS NULL)")
            .bind(check_en).bind(check_ar).bind(id).fetch_one(&pool).await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

        if exists == Some(true) {
            return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Service name already in use"}))));
        }
    }

    let row = sqlx::query_as::<_, ServiceRow>(
        r#"UPDATE services SET 
            name_en = COALESCE($1, name_en), name_ar = COALESCE($2, name_ar),
            description_en = COALESCE($3, description_en), description_ar = COALESCE($4, description_ar),
            logo_url = COALESCE($5, logo_url), service_url = COALESCE($6, service_url),
            manual_url = COALESCE($7, manual_url), is_active = COALESCE($8, is_active),
            updated_at = NOW()
           WHERE id = $9 AND deleted_at IS NULL
           RETURNING *"#
    )
    .bind(payload.name_en).bind(payload.name_ar).bind(payload.description_en).bind(payload.description_ar)
    .bind(payload.logo_url).bind(payload.service_url).bind(payload.manual_url).bind(payload.is_active).bind(id)
    .fetch_optional(&pool).await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({"success": true, "data": row})))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Service not found"})))),
    }
}

// 5. SOFT DELETE
pub async fn delete_service(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("UPDATE services SET deleted_at = NOW(), is_active = false WHERE id = $1 AND deleted_at IS NULL")
        .bind(id).execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Service not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Service {} soft deleted", id)}))))
}

// 6. HARD DELETE
pub async fn hard_delete_service(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let result = sqlx::query("DELETE FROM services WHERE id = $1")
        .bind(id).execute(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Service not found"}))));
    }
    Ok((StatusCode::OK, Json(json!({"success": true, "message": format!("Service {} permanently deleted", id)}))))
}

// 7. RESTORE (With Uniqueness Check)
pub async fn restore_service(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    let service_data: Option<(String, String)> = sqlx::query_as("SELECT name_en, name_ar FROM services WHERE id = $1 AND deleted_at IS NOT NULL")
        .bind(id).fetch_optional(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    let Some((name_en, name_ar)) = service_data else {
        return Err((StatusCode::NOT_FOUND, Json(json!({"success": false, "message": "Service not found or already active"}))));
    };

    let exists: Option<bool> = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM services WHERE (name_en = $1 OR name_ar = $2) AND deleted_at IS NULL AND id != $3)")
        .bind(&name_en).bind(&name_ar).bind(id).fetch_one(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    if exists == Some(true) {
        return Err((StatusCode::CONFLICT, Json(json!({"success": false, "message": "Cannot restore: Service name already exists in active state"}))));
    }

    let row = sqlx::query_as::<_, ServiceRow>("UPDATE services SET deleted_at = NULL, is_active = true, updated_at = NOW() WHERE id = $1 RETURNING *")
        .bind(id).fetch_one(&pool).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"success": false, "message": e.to_string()}))))?;

    Ok((StatusCode::OK, Json(json!({"success": true, "data": row, "message": "Service restored"}))))
}

// 8. ROUTER
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_services).post(create_service))
        .route("/uuid/{uuid}", get(get_service_by_uuid))
        .route("/{id}", 
            get(get_service_by_id)
            .delete(delete_service)
            .patch(patch_service)
        )
        .route("/{id}/hard", delete(hard_delete_service))
        .route("/{id}/restore", patch(restore_service))
}