use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

#[sqlx::test(fixtures("records"))]
async fn returns_record_with_sorted_artists(pool: PgPool) {
    let app = router(pool);

    let res = app
        .oneshot(Request::get("/records/1").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let record: OneRecord = serde_json::from_slice(&body).unwrap();
    assert_eq!(record.artists.0.len(), 2);
    assert_eq!(record.artists.0[0].name, "Aphex Twin"); // ORDER BY a.name
}

#[sqlx::test]
async fn missing_record_is_404(pool: PgPool) {
    let res = router(pool)
        .oneshot(Request::get("/records/999").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}
