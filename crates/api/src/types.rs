use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(TS, Debug, Clone, sqlx::Type, Serialize, Deserialize, strum::EnumIter, strum::Display)]
#[sqlx(type_name = "medium", rename_all = "lowercase")]
#[ts(export)]
pub enum Medium {
    Vinyl,
    Flexidisc,
    Cd,
    Dvd,
    Cassette,
}

#[derive(TS, Debug, Clone, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "release_type", rename_all = "lowercase")]
#[ts(export)]
pub enum ReleaseType {
    Single,
    Lp,
    #[serde(rename = "mini-lp")]
    #[sqlx(rename = "mini-lp")]
    MiniLp,
}

#[derive(Debug, TS, Clone, sqlx::Type, Serialize, Deserialize)]
#[ts(export)]
pub struct Artist {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, TS, Clone, sqlx::Type, Serialize, Deserialize)]
#[ts(export)]
pub struct Label {
    pub id: i32,
    pub name: String,
}
