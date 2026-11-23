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
pub struct ListCouponsQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CouponListItem {
    pub id: Uuid,
    pub code: String,
    pub off_percent: f64,
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    pub is_active: bool,
    pub is_featured: bool,
    pub total_uses: i32,
    pub max_total_uses: Option<i32>,
    pub max_uses_per_customer: i32,
    pub min_order_amount: Option<i64>,
    pub max_discount_amount: Option<i64>,
    pub starts_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCoupon {
    pub code: String,
    pub off_percent: f64,
    pub customer_id: Option<Uuid>,
    pub is_active: Option<bool>,
    pub is_featured: Option<bool>,
    pub max_total_uses: Option<i32>,
    pub max_uses_per_customer: Option<i32>,
    pub min_order_amount: Option<i64>,
    pub max_discount_amount: Option<i64>,
    pub starts_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
}

pub async fn list_coupons(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(store_id): Path<Uuid>,
    Query(q): Query<ListCouponsQuery>,
) -> Result<Json<Paginated<CouponListItem>>, StatusCode> {
    authorize(&state, claims.sub, store_id, "coupons", Action::View).await?;

    let page = q.page.unwrap_or(1).max(1);
    let per_page = q
        .per_page
        .unwrap_or(DEFAULT_PER_PAGE)
        .clamp(1, MAX_PER_PAGE);
    let offset = (page - 1) * per_page;

    let search = q
        .search
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let rows = sqlx::query!(
        r#"SELECT c.id, c.code, c.off_percent::float8 AS "off_percent!",
                  c.customer_id, cu.name AS "customer_name?",
                  c.is_active, c.is_featured, c.total_uses, c.max_total_uses,
                  c.max_uses_per_customer, c.min_order_amount, c.max_discount_amount,
                  c.starts_at, c.expires_at, c.created_at, c.updated_at,
                  COUNT(*) OVER() AS "total!"
           FROM coupons c
           LEFT JOIN customers cu ON cu.id = c.customer_id
           WHERE c.store_id = $1
             AND c.deleted_at IS NULL
             AND ($2::text IS NULL OR c.code ILIKE '%' || $2 || '%')
             AND ($3::bool IS NULL OR c.is_active = $3)
           ORDER BY c.created_at DESC
           LIMIT $4 OFFSET $5"#,
        store_id,
        search,
        q.is_active,
        per_page,
        offset
    )
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total = rows.first().map(|r| r.total).unwrap_or(0);

    let data = rows
        .into_iter()
        .map(|r| CouponListItem {
            id: r.id,
            code: r.code,
            off_percent: r.off_percent,
            customer_id: r.customer_id,
            customer_name: r.customer_name,
            is_active: r.is_active,
            is_featured: r.is_featured,
            total_uses: r.total_uses,
            max_total_uses: r.max_total_uses,
            max_uses_per_customer: r.max_uses_per_customer,
            min_order_amount: r.min_order_amount,
            max_discount_amount: r.max_discount_amount,
            starts_at: r.starts_at,
            expires_at: r.expires_at,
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

pub async fn create_coupon(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(store_id): Path<Uuid>,
    Json(payload): Json<CreateCoupon>,
) -> Result<(StatusCode, Json<serde_json::Value>), StatusCode> {
    authorize(&state, claims.sub, store_id, "coupons", Action::Create).await?;

    let code = payload.code.trim().to_uppercase();

    if code.is_empty()
        || code.chars().count() > 100
        || !code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let percent = payload.off_percent;
    if !percent.is_finite() || (percent * 100.0).round() < 1.0 || percent > 100.0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let max_per_customer = payload.max_uses_per_customer.unwrap_or(1);
    if max_per_customer < 1
        || payload.max_total_uses.is_some_and(|v| v < 1)
        || payload.min_order_amount.is_some_and(|v| v < 0)
        || payload.max_discount_amount.is_some_and(|v| v < 0)
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    if let (Some(start), Some(end)) = (payload.starts_at, payload.expires_at) {
        if start >= end {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    if let Some(customer_id) = payload.customer_id {
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(
                   SELECT 1 FROM customers
                   WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL
               ) AS "exists!""#,
            customer_id,
            store_id
        )
        .fetch_one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        if !exists {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    let row = sqlx::query!(
        r#"INSERT INTO coupons
               (id, store_id, code, off_percent, customer_id, is_active, is_featured,
                max_total_uses, max_uses_per_customer, min_order_amount,
                max_discount_amount, starts_at, expires_at)
           VALUES ($1, $2, $3, ROUND($4::float8::numeric, 2), $5, $6, $7, $8, $9, $10, $11, $12, $13)
           ON CONFLICT (store_id, code) DO NOTHING
           RETURNING id, code"#,
        Uuid::new_v4(),
        store_id,
        code,
        percent,
        payload.customer_id,
        payload.is_active.unwrap_or(true),
        payload.is_featured.unwrap_or(false),
        payload.max_total_uses,
        max_per_customer,
        payload.min_order_amount,
        payload.max_discount_amount,
        payload.starts_at,
        payload.expires_at
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::CONFLICT)?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "id": row.id,
            "code": row.code
        })),
    ))
}
