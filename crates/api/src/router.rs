use crate::handlers;
use axum::{Router, routing::get};
use sqlx::PgPool;

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/front-page", get(handlers::front_page::summary))
        .route("/initials/artists", get(handlers::initials::artists))
        .route("/initials/labels", get(handlers::initials::labels))
        .route("/artists/{prefix}", get(handlers::list_by_prefix::artists))
        .route("/labels/{prefix}", get(handlers::list_by_prefix::labels))
        .route("/discog/artist/{id}", get(handlers::discography::artist))
        .route("/discog/label/{id}", get(handlers::discography::label))
        .route("/media", get(handlers::media_types::list))
        .route("/record/{id}", get(handlers::one_record::one_record))
        .route(
            "/most_expensive/{medium}/{limit}",
            get(handlers::most_expensive::most_expensive),
        )
        .with_state(pool)
}
