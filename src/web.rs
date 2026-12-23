use crate::admin;
use crate::articles::{get_article_by_slug, list_articles_filtered};
use anyhow::Error as AnyError;
use axum::{
    extract::{Path, Query, Request, State},
    http::{HeaderName, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use serde::Deserialize;
use sqlx::SqlitePool;
use std::sync::Arc;
use tera::{Context, Tera};
use tower_http::services::ServeDir;

#[derive(Clone)]
pub struct AdminConfig {
    pub username: String,
    pub password_hash: String,
}

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub tera: Arc<Tera>,
    pub admin: Option<AdminConfig>,
}

pub(crate) struct AppError(AnyError);

pub(crate) fn app_error(error: impl Into<AnyError>) -> AppError {
    AppError(error.into())
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        eprintln!("{}", self.0);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Erreur interne du serveur",
        )
            .into_response()
    }
}

#[derive(Deserialize)]
struct IndexQuery {
    categorie: Option<String>,
    q: Option<String>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/articles/{slug}", get(show_article))
        .nest("/admin", admin::router())
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
        .layer(middleware::from_fn(security_headers))
}

async fn index(
    State(state): State<AppState>,
    Query(query): Query<IndexQuery>,
) -> Result<Response, AppError> {
    let category = query.categorie.unwrap_or_default();
    let search = query.q.unwrap_or_default().trim().to_owned();
    let articles = list_articles_filtered(
        &state.db,
        (!category.is_empty()).then_some(category.as_str()),
        (!search.is_empty()).then_some(search.as_str()),
    )
    .await
    .map_err(app_error)?;
    let mut context = Context::new();
    context.insert("title", "Golden Token — Actualités IA et Data");
    context.insert("articles", &articles);
    context.insert("category", &category);
    context.insert("search", &search);
    let html = render(&state, "index.html", &context)?;

    Ok(Html(html).into_response())
}

async fn show_article(
    Path(slug): Path<String>,
    State(state): State<AppState>,
) -> Result<Response, AppError> {
    let article = get_article_by_slug(&state.db, &slug)
        .await
        .map_err(app_error)?;
    let Some(article) = article else {
        let mut context = Context::new();
        context.insert("title", "Article introuvable — Golden Token");
        let html = render(&state, "404.html", &context)?;
        return Ok((StatusCode::NOT_FOUND, Html(html)).into_response());
    };

    let paragraphs = article.content.split("\n\n").collect::<Vec<_>>();
    let mut context = Context::new();
    context.insert("title", &format!("{} — Golden Token", article.title));
    context.insert("article", &article);
    context.insert("paragraphs", &paragraphs);
    let html = render(&state, "article.html", &context)?;

    Ok(Html(html).into_response())
}

pub(crate) fn render(
    state: &AppState,
    template: &str,
    context: &Context,
) -> Result<String, AppError> {
    state.tera.render(template, context).map_err(app_error)
}

async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        HeaderName::from_static("content-security-policy"),
        HeaderValue::from_static("default-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'; object-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:"),
    );
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        HeaderName::from_static("strict-transport-security"),
        HeaderValue::from_static("max-age=31536000"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), geolocation=(), microphone=()"),
    );
    response
}
