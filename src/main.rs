mod articles;
mod web;

use anyhow::Result;
use articles::seed;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::Arc;
use tera::Tera;
use web::{router, AppState};

#[tokio::main]
async fn main() -> Result<()> {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://golden_token.db?mode=rwc".to_owned());
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    sqlx::migrate!().run(&pool).await?;
    seed(&pool).await?;

    let tera = Arc::new(Tera::new("templates/**/*.html")?);
    let app = router(AppState { db: pool, tera });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    println!("Blog disponible sur http://127.0.0.1:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
