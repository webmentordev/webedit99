use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::AppState;
use crate::auth::Claims;
use crate::system::access::{Action, authorize};

const DEFAULT_PER_PAGE: i64 = 20;
const MAX_PER_PAGE: i64 = 100;

#[derive(Debug, Serialize)]
pub struct Paginated<T> {
    pub data: Vec<T>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
}

#[derive(Debug, Deserialize)]
pub struct ListDigitalFilesQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub product_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct DigitalFileListItem {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_title: String,
    pub product_sub_variant_id: Option<Uuid>,
    pub sub_variant_title: Option<String>,
    pub media_file_id: Uuid,
    pub download_limit: Option<i32>,
    pub expires_after_days: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDigitalFile {
    pub product_id: Uuid,
    pub product_sub_variant_id: Option<Uuid>,
    pub media_file_id: Uuid,
    pub download_limit: Option<i32>,
    pub expires_after_days: Option<i32>,
}

pub async fn list_digital_files(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(store_id): Path<Uuid>,
    Query(q): Query<ListDigitalFilesQuery>,
) -> Result<Json<Paginated<DigitalFileListItem>>, StatusCode> {
    authorize(&state, claims.sub, store_id, "digital_files", Action::View).await?;

    let page = q.page.unwrap_or(1).max(1);
    let per_page = q
        .per_page
        .unwrap_or(DEFAULT_PER_PAGE)
        .clamp(1, MAX_PER_PAGE);
    let offset = (page - 1) * per_page;

    let rows = sqlx::query!(
        r#"SELECT d.id, d.product_id, p.title AS product_title,
                  d.product_sub_variant_id, sv.title AS "sub_variant_title?",
                  d.media_file_id, d.download_limit, d.expires_after_days,
                  d.created_at, d.updated_at,
                  COUNT(*) OVER() AS "total!"
           FROM digital_files d
           JOIN products p ON p.id = d.product_id
           LEFT JOIN product_sub_variants sv ON sv.id = d.product_sub_variant_id
           WHERE p.store_id = $1
             AND p.deleted_at IS NULL
             AND ($2::uuid IS NULL OR d.product_id = $2)
           ORDER BY d.created_at DESC
           LIMIT $3 OFFSET $4"#,
        store_id,
        q.product_id,
        per_page,
        offset
    )
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total = rows.first().map(|r| r.total).unwrap_or(0);

    let data = rows
        .into_iter()
        .map(|r| DigitalFileListItem {
            id: r.id,
            product_id: r.product_id,
            product_title: r.product_title,
            product_sub_variant_id: r.product_sub_variant_id,
            sub_variant_title: r.sub_variant_title,
            media_file_id: r.media_file_id,
            download_limit: r.download_limit,
            expires_after_days: r.expires_after_days,
            created_at: r.created_at,
            updated_at: r.updated_at,
        })
        .collect();

    Ok(Json(Paginated {
        data,
        page,
        per_page,
        total,
    }))
}

pub async fn create_digital_file(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(store_id): Path<Uuid>,
    Json(payload): Json<CreateDigitalFile>,
) -> Result<(StatusCode, Json<serde_json::Value>), StatusCode> {
    authorize(
        &state,
        claims.sub,
        store_id,
        "digital_files",
        Action::Create,
    )
    .await?;

    if payload.download_limit.is_some_and(|v| v < 1)
        || payload.expires_after_days.is_some_and(|v| v < 1)
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let product_ok = sqlx::query_scalar!(
        r#"SELECT EXISTS(
               SELECT 1 FROM products
               WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL AND is_digital
           ) AS "exists!""#,
        payload.product_id,
        store_id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !product_ok {
        return Err(StatusCode::BAD_REQUEST);
    }

    if let Some(sub_variant_id) = payload.product_sub_variant_id {
        let sub_ok = sqlx::query_scalar!(
            r#"SELECT EXISTS(
                   SELECT 1 FROM product_sub_variants sv
                   JOIN product_variants pv ON pv.id = sv.product_variant_id
                   WHERE sv.id = $1 AND sv.store_id = $2 AND pv.product_id = $3
               ) AS "exists!""#,
            sub_variant_id,
            store_id,
            payload.product_id
        )
        .fetch_one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        if !sub_ok {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    let media_ok = sqlx::query_scalar!(
        r#"SELECT EXISTS(
               SELECT 1 FROM media_files WHERE id = $1 AND store_id = $2
           ) AS "exists!""#,
        payload.media_file_id,
        store_id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !media_ok {
        return Err(StatusCode::BAD_REQUEST);
    }

    let row = sqlx::query!(
        r#"INSERT INTO digital_files
               (id, product_id, product_sub_variant_id, media_file_id,
                download_limit, expires_after_days)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING id"#,
        Uuid::new_v4(),
        payload.product_id,
        payload.product_sub_variant_id,
        payload.media_file_id,
        payload.download_limit,
        payload.expires_after_days
    )
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(json!({ "id": row.id }))))
}
