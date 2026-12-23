use crate::admin;
use crate::articles::{get_article_by_slug, list_articles_filtered};
use anyhow::Error as AnyError;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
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
    pub password: String,
}

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub tera: Arc<Tera>,
    pub admin: Option<AdminConfig>,
    pub csrf_token: String,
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
