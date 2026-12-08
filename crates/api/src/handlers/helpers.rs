use crate::types::Medium;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use ts_rs::TS;

#[derive(TS, Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[ts(export)]
pub struct FullMedium {
    pub diameter_inches: Option<i16>,
    pub medium: Medium,
    pub count: Option<i64>,
}

#[axum::debug_handler]
pub async fn value_combos(State(pool): State<PgPool>) -> Result<Json<Vec<FullMedium>>, StatusCode> {
    let list = sqlx::query_as!(
        FullMedium,
        r#"
        SELECT DISTINCT 
            diameter_inches, 
            medium AS "medium!: Medium",
            COUNT(1) OVER (PARTITION BY diameter_inches, medium) as count
        FROM rec
        ORDER BY count DESC
        "#
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(list))
}
