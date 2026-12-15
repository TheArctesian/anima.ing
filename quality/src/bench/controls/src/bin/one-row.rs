//! Control of the hub: an axum route that reads one row from the same PostgreSQL.
//! Usage: `one-row <database url> <listen address>`; GET /row answers the id of one device.
use axum::{Router, extract::State, routing::get};
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let url = args.next().expect("database url");
    let listen = args.next().unwrap_or_else(|| "127.0.0.1:18081".to_owned());
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("connect");
    let app = Router::new()
        .route(
            "/row",
            get(|State(pool): State<sqlx::PgPool>| async move {
                let row: (String,) = sqlx::query_as("SELECT id::text FROM devices ORDER BY id LIMIT 1")
                    .fetch_one(&pool)
                    .await
                    .expect("one row");
                row.0
            }),
        )
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind(&listen).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}
