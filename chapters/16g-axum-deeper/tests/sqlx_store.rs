//! Needs Postgres, like `pg_store.rs`: `tower-sessions-sqlx-store` 0.16 fits tower-sessions 0.15
//! and sqlx 0.9.

mod common;

use axum::{
    Router,
    body::Body,
    http::{Request, header},
    routing::get,
};
use common::send;
use sqlx::PgPool;
use tower_sessions::{Session, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;

async fn visits(session: Session) -> String {
    let n = session.get::<u32>("visits").await.unwrap().unwrap_or(0) + 1;
    session.insert("visits", n).await.unwrap();
    n.to_string()
}

/// A fresh router with a fresh store, as after a restart; only the database stays.
async fn started_app(pool: &PgPool) -> Router {
    let store = PostgresStore::new(pool.clone());
    store.migrate().await.unwrap();

    Router::new()
        .route("/visits", get(visits))
        .layer(SessionManagerLayer::new(store))
}

#[sqlx::test]
async fn a_session_survives_a_restart(pool: PgPool) {
    let first = send(started_app(&pool).await, common::get("/visits")).await;
    assert_eq!(first.body, "1");
    let cookie = first.headers[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap();

    let again = Request::get("/visits")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let second = send(started_app(&pool).await, again).await;
    assert_eq!(second.body, "2");
}
