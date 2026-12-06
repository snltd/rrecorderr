use crate::types::{Artist, Medium, ReleaseType};
use axum::Json;
use axum::extract::{Path, State};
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

#[derive(Deserialize)]
pub struct Params {
    pub medium: Medium,
    pub limit: i64,
}

pub async fn most_expensive(
    State(pool): State<PgPool>,
    Path(params): Path<Params>,
) -> Result<Json<Vec<ValuedRecord>>, StatusCode> {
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
        GROUP BY r.id, r.title, l.name, l.id
        ORDER BY r.d_value_uk DESC
        LIMIT $2
        "#,
        &params.medium as _,
        params.limit,
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(discog))
}
