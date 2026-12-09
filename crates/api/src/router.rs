use crate::handlers;
use axum::{Router, routing::get};
use sqlx::PgPool;

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/front-page/count", get(handlers::front_page::media_count))
        .route(
            "/front-page/last-d-update",
            get(handlers::front_page::last_discogs_update),
        )
        .route(
            "/front-page/last-update",
            get(handlers::front_page::last_update),
        )
        .route("/initials/artists", get(handlers::initials::artists))
        .route("/initials/labels", get(handlers::initials::labels))
        .route("/artists/{prefix}", get(handlers::list_by_prefix::artists))
        .route("/labels/{prefix}", get(handlers::list_by_prefix::labels))
        .route("/discog/artist/{id}", get(handlers::discography::artist))
        .route("/discog/label/{id}", get(handlers::discography::label))
        // .route("/media", get(handlers::media_types::list))
        .route("/record/{id}", get(handlers::one_record::one_record))
        .route(
            "/most-expensive/{medium}",
            get(handlers::most_expensive::most_expensive),
        )
        .route("/value-combos", get(handlers::helpers::value_combos))
        .with_state(pool)
}
