use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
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
pub struct ListCouponUsagesQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub coupon_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct CouponUsageListItem {
    pub id: Uuid,
    pub coupon_id: Uuid,
    pub coupon_code: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_email: String,
    pub order_id: Uuid,
    pub created_at: DateTime<Utc>,
}

pub async fn list_coupon_usages(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(store_id): Path<Uuid>,
    Query(q): Query<ListCouponUsagesQuery>,
) -> Result<Json<Paginated<CouponUsageListItem>>, StatusCode> {
    authorize(&state, claims.sub, store_id, "coupon_usages", Action::View).await?;

    let page = q.page.unwrap_or(1).max(1);
    let per_page = q
        .per_page
        .unwrap_or(DEFAULT_PER_PAGE)
        .clamp(1, MAX_PER_PAGE);
    let offset = (page - 1) * per_page;

    let rows = sqlx::query!(
        r#"SELECT u.id, u.coupon_id, c.code AS coupon_code, u.customer_id,
                  cu.name AS customer_name, cu.email AS customer_email,
                  u.order_id, u.created_at,
                  COUNT(*) OVER() AS "total!"
           FROM coupon_usages u
           JOIN coupons c ON c.id = u.coupon_id
           JOIN customers cu ON cu.id = u.customer_id
           WHERE c.store_id = $1
             AND ($2::uuid IS NULL OR u.coupon_id = $2)
             AND ($3::uuid IS NULL OR u.customer_id = $3)
           ORDER BY u.created_at DESC
           LIMIT $4 OFFSET $5"#,
        store_id,
        q.coupon_id,
        q.customer_id,
        per_page,
        offset
    )
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total = rows.first().map(|r| r.total).unwrap_or(0);

    let data = rows
        .into_iter()
        .map(|r| CouponUsageListItem {
            id: r.id,
            coupon_id: r.coupon_id,
            coupon_code: r.coupon_code,
            customer_id: r.customer_id,
            customer_name: r.customer_name,
            customer_email: r.customer_email,
            order_id: r.order_id,
            created_at: r.created_at,
        })
        .collect();

    Ok(Json(Paginated {
        data,
        page,
        per_page,
        total,
    }))
}
