//! The ready Postgres store, `tower-sessions-sqlx-store` 0.16: sessions survive a restart
// long-running: a server on http://127.0.0.1:3000, stop it with Ctrl+C
//   DATABASE_URL=postgres://postgres:pg@localhost:5432/postgres cargo run -p ch16g-axum-deeper --example 14-sqlx-store
//   curl -s -c jar -b jar localhost:3000/visits     → visit number 1, 2, 3... also after a restart

use axum::{Router, http::StatusCode, routing::get};
use sqlx::PgPool;
use tower_sessions::{Session, SessionManagerLayer, session::Error};
use tower_sessions_sqlx_store::PostgresStore;

async fn visits(session: Session) -> Result<String, StatusCode> {
    count(&session)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn count(session: &Session) -> Result<String, Error> {
    let n = session.get::<u32>("visits").await?.unwrap_or(0) + 1;
    session.insert("visits", n).await?;

    Ok(format!("visit number {n}"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pool = PgPool::connect(&std::env::var("DATABASE_URL")?).await?;
    let store = PostgresStore::new(pool);
    store.migrate().await?; // creates its own table, "tower_sessions"."session"

    let app = Router::new()
        .route("/visits", get(visits))
        .layer(SessionManagerLayer::new(store).with_secure(false));
    ch16g_axum_deeper::serve(app).await;

    Ok(())
}
