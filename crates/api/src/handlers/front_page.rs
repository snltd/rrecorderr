use crate::types::Medium;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use ts_rs::TS;

#[derive(TS, Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[ts(export)]
pub struct MediumCount {
    pub medium: Medium,
    pub count: i64,
}

pub async fn media_count(State(pool): State<PgPool>) -> Result<Json<Vec<MediumCount>>, StatusCode> {
    let rows: Vec<MediumCount> = sqlx::query_as(
        r#"
            SELECT medium, count(1)
            AS count
            FROM rec
            GROUP BY medium
            ORDER BY count DESC
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(rows))
}

#[derive(TS, Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[ts(export)]
pub struct LastDiscogsUpdate {
    #[ts(type = "string | null")]
    pub d_updated: Option<jiff::Timestamp>,
}

pub async fn last_discogs_update(
    State(pool): State<PgPool>,
) -> Result<Json<LastDiscogsUpdate>, StatusCode> {
    let ts = sqlx::query_scalar!(
        r#"
            SELECT max(d_updated) AS "d_updated: jiff_sqlx::Timestamp"
            FROM rec
        "#,
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LastDiscogsUpdate {
        d_updated: ts.map(Into::into),
    }))
}

#[derive(TS, Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[ts(export)]
pub struct LastUpdate {
    #[ts(type = "string | null")]
    pub added: Option<jiff::Timestamp>,
}

pub async fn last_update(State(pool): State<PgPool>) -> Result<Json<LastUpdate>, StatusCode> {
    let ts = sqlx::query_scalar!(
        r#"
            SELECT max(added) AS "added: jiff_sqlx::Timestamp"
            FROM rec
        "#
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LastUpdate {
        added: ts.map(Into::into),
    }))
}
