use crate::types::{Artist, Medium, ReleaseType};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use ts_rs::TS;

#[derive(TS, Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[ts(export)]
pub struct OneRecord {
    pub id: i32,
    pub primary_artist_id: i32,
    pub title: Option<String>,
    pub release_type: ReleaseType,
    pub medium: Medium,
    pub diameter_inches: Option<i16>,
    pub label_id: i32,
    pub label_name: Option<String>,
    #[ts(as = "Vec<Artist>")]
    pub artists: sqlx::types::Json<Vec<Artist>>,
    pub is_split: bool,
    pub colour: Option<String>,
    pub cat_no: Option<String>,
    pub released: Option<i16>,
    pub notes: Option<String>,
    pub cost: Option<i32>,
    #[ts(type = "string")] // Until ts-rs understands jiff 1.0
    pub added: jiff::Timestamp,
    #[ts(type = "string")]
    pub d_updated: jiff::Timestamp,
    pub d_uri: Option<String>,
    pub d_value_estimate: Option<i32>,
    pub d_value_uk: Option<i32>,
    pub d_value_other: Option<i32>,
}

pub async fn one_record(
    State(pool): State<PgPool>,
    Path(artist_id): Path<i32>,
) -> Result<Json<Vec<OneRecord>>, StatusCode> {
    let discog = sqlx::query_as!(
        OneRecord,
        r#"
        SELECT 
            r.id,
            r.primary_artist_id,
            r.title,
            r.diameter_inches,
            l.name as label_name,
            l.id as label_id,
            r.medium AS "medium!: Medium",
            r.is_split,
            r.release_type AS "release_type!: ReleaseType",
            r.colour,
            r.cat_no,
            r.released,
            r.notes,
            r.added AS "added: jiff_sqlx::Timestamp",
            r.cost,
            r.d_uri,
            r.d_updated AS "d_updated: jiff_sqlx::Timestamp",
            r.d_value_estimate, 
            r.d_value_uk, 
            r.d_value_other, 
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
        WHERE r.id IN (
            SELECT rec_id FROM perf WHERE artist_id = $1
        )
        GROUP BY r.id, r.title, l.name, l.id
        ORDER BY r.released, r.cat_no COLLATE "und-x-icu"
        "#,
        artist_id
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(discog))
}
