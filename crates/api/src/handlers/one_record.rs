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
    pub title: Option<String>,
    pub label_id: i32,
    pub label_name: Option<String>,
    #[ts(as = "Vec<Artist>")]
    pub artists: sqlx::types::Json<Vec<Artist>>,
    pub release_type: ReleaseType,
    pub medium: Medium,
    pub colour: Option<String>,
    pub cat_no: Option<String>,
    pub released: Option<i16>,
    pub notes: Option<String>,
    pub cost: Option<f64>,
    #[ts(type = "string")] // Until ts-rs understands jiff 1.0
    pub created_at: jiff::Timestamp,
    #[ts(type = "string")]
    pub discogs_updated: jiff::Timestamp,
    pub discogs_uri: Option<String>,
    pub discogs_vgplus_value: Option<f64>,
    pub discogs_cheapest_uk: Option<f64>,
    pub discogs_cheapest_world: Option<f64>,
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
            r.title,
            l.name as label_name,
            l.id as label_id,
            r.medium AS "medium!: Medium",
            r.release_type AS "release_type!: ReleaseType",
            r.colour,
            r.cat_no,
            r.released,
            r.notes,
            r.created_at AS "created_at: jiff_sqlx::Timestamp",
            r.discogs_updated AS "discogs_updated: jiff_sqlx::Timestamp",
            r.discogs_uri,
            CAST(r.cost AS FLOAT8) as cost,
            CAST(r.discogs_vgplus_value AS FLOAT8) as discogs_vgplus_value,
            CAST(r.discogs_cheapest_uk AS FLOAT8) as discogs_cheapest_uk,
            CAST(r.discogs_cheapest_world AS FLOAT8) as discogs_cheapest_world,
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
