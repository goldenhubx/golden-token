mod admin;
mod articles;
mod web;

use anyhow::{bail, Result};
use argon2::password_hash::phc::PasswordHash;
use articles::seed;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::Arc;
use tera::Tera;
use time::Duration;
use tower_sessions::{
    cookie::SameSite, session_store::ExpiredDeletion, Expiry, SessionManagerLayer,
};
use tower_sessions_sqlx_store::SqliteStore;
use web::{router, AdminConfig, AppState};

#[tokio::main]
async fn main() -> Result<()> {
    let production = std::env::var("APP_ENV")
        .map(|value| value == "production")
        .unwrap_or(false);
    if std::env::var("ADMIN_PASSWORD").is_ok() {
        bail!("ADMIN_PASSWORD est deprecated ; utilise hash-password puis ADMIN_PASSWORD_HASH.");
    }
    let admin = std::env::var("ADMIN_PASSWORD_HASH")
        .ok()
        .map(|password_hash| AdminConfig {
            username: std::env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_owned()),
            password_hash,
        });
    if let Some(config) = &admin {
        if !config.password_hash.starts_with("$argon2id$") {
            bail!("ADMIN_PASSWORD_HASH doit être un hash Argon2id.");
        }
        PasswordHash::new(&config.password_hash)?;
    }
    if production {
        let base_url_valid = std::env::var("BASE_URL")
            .map(|url| url.starts_with("https://"))
            .unwrap_or(false);
        if !base_url_valid {
            bail!("APP_ENV=production nécessite BASE_URL commençant par https://.");
        }
        if admin.is_none() {
            bail!("APP_ENV=production nécessite ADMIN_PASSWORD_HASH.");
        }
    }

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://golden_token.db?mode=rwc".to_owned());
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    sqlx::migrate!().run(&pool).await?;
    seed(&pool).await?;

    let session_store = SqliteStore::new(pool.clone());
    session_store.migrate().await?;
    let deletion_task = tokio::spawn(
        session_store
            .clone()
            .continuously_delete_expired(tokio::time::Duration::from_secs(60)),
    );
    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(production)
        .with_http_only(true)
        .with_same_site(SameSite::Strict)
        .with_expiry(Expiry::OnInactivity(Duration::hours(12)));

    let tera = Arc::new(Tera::new("templates/**/*.html")?);
    let app = router(AppState {
        db: pool,
        tera,
        admin,
    })
    .layer(session_layer);
    let listen_addr = std::env::var("LISTEN_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_owned());
    let listener = tokio::net::TcpListener::bind(&listen_addr).await?;

    println!("Blog disponible sur {listen_addr}");
    let result = axum::serve(listener, app).await;
    deletion_task.abort();
    result?;
    Ok(())
}
