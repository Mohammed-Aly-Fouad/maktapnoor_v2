use axum::Router;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{http::StatusCode, Json};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use crate::models::identification_types::{IdentificationTypesRow, CreateIdentificationTypes, PatchIdentificationTypes};

// 1. GET ALL
pub async fn get_all_identifications(
    State(pool): State<PgPool>,
) -> Result<
    (StatusCode, Json<serde_json::Value>),
    (StatusCode, Json<serde_json::Value>)
> {
    let rows = sqlx::query_as::<_, IdentificationTypesRow>(
        "SELECT * FROM identification_types ORDER BY created_at DESC"
    )
    .fetch_all(&pool)
    .await
    .map_err(|e: sqlx::Error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "message": e.to_string() }))
        )
    })?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "success": true,
            "data": rows,
            "amount": rows.len(),
        }))
    ))
}

// 2. CREATE
pub async fn create_identification(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateIdentificationTypes>,
) -> Result<
    (StatusCode, Json<serde_json::Value>),
    (StatusCode, Json<serde_json::Value>)
> {
    let row = sqlx::query_as::<_, IdentificationTypesRow>(
        r#"
        INSERT INTO identification_types (slug, name_en, name_ar)
        VALUES ($1, $2, $3)
        RETURNING *
        "#
    )
    .bind(&payload.slug)
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .fetch_one(&pool)
    .await
    .map_err(|e: sqlx::Error| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": e.to_string() }))
        )
    })?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "success": true, "data": row }))
    ))
}

// 3. GET BY ID
pub async fn get_identification_by_id(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<
    (StatusCode, Json<serde_json::Value>),
    (StatusCode, Json<serde_json::Value>)
> {
    let row = sqlx::query_as::<_, IdentificationTypesRow>(
        "SELECT * FROM identification_types WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e: sqlx::Error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "message": e.to_string() }))
        )
    })?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({ "success": true, "data": row })))),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "message": "Identification type not found" }))
        )),
    }
}

// 4. DELETE
pub async fn delete_identification(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<
    (StatusCode, Json<serde_json::Value>),
    (StatusCode, Json<serde_json::Value>)
> {
    let result = sqlx::query("DELETE FROM identification_types WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "success": false, "message": e.to_string() })),
            )
        })?;

    if result.rows_affected() == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "message": "Identification type not found" })),
        ));
    }

    Ok((
        StatusCode::OK,
        Json(json!({ "success": true, "message": format!("Identification type {} deleted", id) })),
    ))
}

// 5. UPDATE (Full)
pub async fn update_identification(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<CreateIdentificationTypes>,
) -> Result<
    (StatusCode, Json<serde_json::Value>),
    (StatusCode, Json<serde_json::Value>)
> {
    let row = sqlx::query_as::<_, IdentificationTypesRow>(
        r#"
        UPDATE identification_types 
        SET slug = $1, name_en = $2, name_ar = $3, updated_at = NOW()
        WHERE id = $4
        RETURNING *
        "#
    )
    .bind(&payload.slug)
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e: sqlx::Error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "message": e.to_string() })),
        )
    })?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({ "success": true, "data": row })))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({ "success": false, "message": "Identification type not found" })))),
    }
}

// 6. PATCH (Partial)
pub async fn patch_identification(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<PatchIdentificationTypes>,
) -> Result<
    (StatusCode, Json<serde_json::Value>),
    (StatusCode, Json<serde_json::Value>)
> {
    let row = sqlx::query_as::<_, IdentificationTypesRow>(
        r#"
        UPDATE identification_types 
        SET 
            slug = COALESCE($1, slug),
            name_en = COALESCE($2, name_en),
            name_ar = COALESCE($3, name_ar),
            updated_at = NOW()
        WHERE id = $4
        RETURNING *
        "#
    )
    .bind(&payload.slug)
    .bind(&payload.name_en)
    .bind(&payload.name_ar)
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "message": e.to_string() })),
        )
    })?;

    match row {
        Some(row) => Ok((StatusCode::OK, Json(json!({ "success": true, "data": row })))),
        None => Err((StatusCode::NOT_FOUND, Json(json!({ "success": false, "message": "Identification type not found" })))),
    }
}



pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_all_identifications)
        .post(create_identification))
        .route("/{id}", 
            get(get_identification_by_id)
            .delete(delete_identification)
            .patch(patch_identification)
            .put(update_identification)
        )
    }