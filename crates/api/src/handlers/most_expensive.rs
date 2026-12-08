use crate::types::{Artist, Medium, ReleaseType};
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use ts_rs::TS;

#[derive(TS, Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[ts(export)]
pub struct ValuedRecord {
    pub id: i32,
    pub primary_artist_id: i32,
    pub title: Option<String>,
    pub release_type: ReleaseType,
    pub diameter_inches: Option<i16>,
    pub label_id: i32,
    pub label_name: Option<String>,
    #[ts(as = "Vec<Artist>")]
    pub artists: sqlx::types::Json<Vec<Artist>>,
    pub medium: Medium,
    pub cat_no: Option<String>,
    pub released: Option<i16>,
    pub d_value_estimate: Option<i32>,
    pub d_value_uk: Option<i32>,
    pub d_value_other: Option<i32>,
    pub d_uri: Option<String>,
}

const DEFAULT_LIMIT: i64 = 10;
const MAX_LIMIT: i64 = 100;

#[derive(Debug, Deserialize)]
pub struct MostExpensiveParams {
    diameter: Option<i32>,
    limit: Option<i64>,
}

pub async fn most_expensive(
    State(pool): State<PgPool>,
    Path(medium): Path<Medium>,
    Query(params): Query<MostExpensiveParams>,
) -> Result<Json<Vec<ValuedRecord>>, StatusCode> {
    let limit = params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);

    let discog = sqlx::query_as!(
        ValuedRecord,
        r#"
        SELECT 
            r.id,
            r.primary_artist_id,
            r.title,
            r.diameter_inches,
            l.name as label_name,
            l.id as label_id,
            r.medium AS "medium!: Medium",
            r.release_type AS "release_type!: ReleaseType",
            r.cat_no,
            r.released,
            r.d_value_estimate,
            r.d_value_uk,
            r.d_value_other,
            r.d_uri,
            jsonb_agg(
                jsonb_build_object(
                    'id', a.id,
                    'name', a.name
                ) ORDER BY a.name
            ) AS "artists!: sqlx::types::Json<Vec<Artist>>"
        FROM rec r
        JOIN label l ON l.id = r.label_id
        JOIN perf p ON p.rec_id = r.id
        JOIN artist a ON a.id = p.artist_id
        WHERE medium = $1::medium
        AND r.d_value_uk IS NOT NULL
        AND ($2::int IS NULL OR diameter_inches = $2)
        GROUP BY r.id, r.title, l.name, l.id
        ORDER BY r.d_value_uk DESC
        LIMIT $3
        "#,
        medium as _,
        params.diameter,
        limit,
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(discog))
}
