use crate::articles::{
    create_article, delete_article, get_article_by_id, get_article_by_slug, list_articles,
    update_article, Article, ArticleInput,
};
use crate::web::{app_error, render, AppError, AppState};
use axum::{
    extract::{Form, FromRequestParts, Path, State},
    http::{header, request::Parts, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Router,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tera::Context;

pub struct AdminAuth;

impl FromRequestParts<AppState> for AdminAuth {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(config) = state.admin.as_ref() else {
            return Err((
                StatusCode::SERVICE_UNAVAILABLE,
                "Administration désactivée : définissez ADMIN_PASSWORD.",
            )
                .into_response());
        };
        let Some(value) = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
        else {
            return Err(unauthorized());
        };
        let Some(encoded) = value.strip_prefix("Basic ") else {
            return Err(unauthorized());
        };
        let decoded = STANDARD.decode(encoded).map_err(|_| unauthorized())?;
        let credentials = String::from_utf8(decoded).map_err(|_| unauthorized())?;
        let Some((username, password)) = credentials.split_once(':') else {
            return Err(unauthorized());
        };
        let username_matches: bool = username.as_bytes().ct_eq(config.username.as_bytes()).into();
        let password_matches: bool = password.as_bytes().ct_eq(config.password.as_bytes()).into();
        if !username_matches || !password_matches {
            return Err(unauthorized());
        }

        Ok(AdminAuth)
    }
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(
            header::WWW_AUTHENTICATE,
            "Basic realm=\"Golden Token admin\"",
        )],
        "Authentification requise",
    )
        .into_response()
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, "Jeton CSRF invalide").into_response()
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "Article introuvable").into_response()
}

fn valid_csrf(state: &AppState, token: &str) -> bool {
    token.as_bytes().ct_eq(state.csrf_token.as_bytes()).into()
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct ArticleForm {
    csrf_token: String,
    slug: String,
    title: String,
    excerpt: String,
    content: String,
    category: String,
    published_at: String,
    source_url: String,
    source_name: String,
}

impl ArticleForm {
    fn from_article(article: &Article) -> Self {
        Self {
            csrf_token: String::new(),
            slug: article.slug.clone(),
            title: article.title.clone(),
            excerpt: article.excerpt.clone(),
            content: article.content.clone(),
            category: article.category.clone(),
            published_at: article.published_at.clone(),
            source_url: article.source_url.clone().unwrap_or_default(),
            source_name: article.source_name.clone().unwrap_or_default(),
        }
    }

    fn validate(&self) -> Result<(), String> {
        if self.slug.is_empty()
            || !self
                .slug
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-')
        {
            return Err(
                "Le slug doit contenir uniquement des lettres, chiffres et tirets.".to_owned(),
            );
        }
        if self.title.trim().is_empty()
            || self.excerpt.trim().is_empty()
            || self.content.trim().is_empty()
        {
            return Err("Le titre, l’extrait et le contenu sont obligatoires.".to_owned());
        }
        if !matches!(self.category.as_str(), "IA" | "Data") {
            return Err("La catégorie doit être IA ou Data.".to_owned());
        }
        if NaiveDate::parse_from_str(&self.published_at, "%Y-%m-%d").is_err() {
            return Err("La date de publication doit être au format AAAA-MM-JJ.".to_owned());
        }
        if !self.source_url.is_empty() && !self.source_url.starts_with("https://") {
            return Err("L’URL de la source doit commencer par https://.".to_owned());
        }

        Ok(())
    }

    fn into_input(self) -> ArticleInput {
        let Self {
            csrf_token: _,
            slug,
            title,
            excerpt,
            content,
            category,
            published_at,
            source_url,
            source_name,
        } = self;
        ArticleInput {
            slug,
            title,
            excerpt,
            content,
            category,
            published_at,
            source_url: (!source_url.is_empty()).then_some(source_url),
            source_name: (!source_name.is_empty()).then_some(source_name),
        }
    }
}

#[derive(Deserialize)]
struct DeleteForm {
    csrf_token: String,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/articles/new", get(new))
        .route("/articles", post(create))
        .route("/articles/{id}/edit", get(edit).post(update))
        .route("/articles/{id}/delete", post(delete))
}

async fn index(_auth: AdminAuth, State(state): State<AppState>) -> Result<Response, AppError> {
    let articles = list_articles(&state.db).await.map_err(app_error)?;
    let mut context = Context::new();
    context.insert("title", "Administration — Golden Token");
    context.insert("articles", &articles);
    context.insert("csrf_token", &state.csrf_token);
    let html = render(&state, "admin_index.html", &context)?;

    Ok(Html(html).into_response())
}

async fn new(_auth: AdminAuth, State(state): State<AppState>) -> Result<Response, AppError> {
    let form = ArticleForm {
        category: "IA".to_owned(),
        ..Default::default()
    };
    render_form(
        &state,
        "/admin/articles",
        "Nouvel article",
        &form,
        None,
        StatusCode::OK,
    )
}

async fn create(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Form(form): Form<ArticleForm>,
) -> Result<Response, AppError> {
    if !valid_csrf(&state, &form.csrf_token) {
        return Ok(forbidden());
    }
    if let Err(error) = form.validate() {
        return render_form(
            &state,
            "/admin/articles",
            "Nouvel article",
            &form,
            Some(&error),
            StatusCode::BAD_REQUEST,
        );
    }
    if get_article_by_slug(&state.db, &form.slug)
        .await
        .map_err(app_error)?
        .is_some()
    {
        return render_form(
            &state,
            "/admin/articles",
            "Nouvel article",
            &form,
            Some("Ce slug existe déjà."),
            StatusCode::CONFLICT,
        );
    }

    let input = form.into_input();
    create_article(&state.db, &input).await.map_err(app_error)?;
    Ok(Redirect::to("/admin").into_response())
}

async fn edit(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let Some(article) = get_article_by_id(&state.db, id).await.map_err(app_error)? else {
        return Ok(not_found());
    };
    let form = ArticleForm::from_article(&article);
    let action = format!("/admin/articles/{id}/edit");
    render_form(
        &state,
        &action,
        "Modifier l’article",
        &form,
        None,
        StatusCode::OK,
    )
}

async fn update(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<ArticleForm>,
) -> Result<Response, AppError> {
    if !valid_csrf(&state, &form.csrf_token) {
        return Ok(forbidden());
    }
    let action = format!("/admin/articles/{id}/edit");
    if let Err(error) = form.validate() {
        return render_form(
            &state,
            &action,
            "Modifier l’article",
            &form,
            Some(&error),
            StatusCode::BAD_REQUEST,
        );
    }
    let Some(existing) = get_article_by_id(&state.db, id).await.map_err(app_error)? else {
        return Ok(not_found());
    };
    if existing.slug != form.slug
        && get_article_by_slug(&state.db, &form.slug)
            .await
            .map_err(app_error)?
            .is_some()
    {
        return render_form(
            &state,
            &action,
            "Modifier l’article",
            &form,
            Some("Ce slug existe déjà."),
            StatusCode::CONFLICT,
        );
    }

    let input = form.into_input();
    if !update_article(&state.db, id, &input)
        .await
        .map_err(app_error)?
    {
        return Ok(not_found());
    }
    Ok(Redirect::to("/admin").into_response())
}

async fn delete(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    if !valid_csrf(&state, &form.csrf_token) {
        return Ok(forbidden());
    }
    if !delete_article(&state.db, id).await.map_err(app_error)? {
        return Ok(not_found());
    }
    Ok(Redirect::to("/admin").into_response())
}

fn render_form(
    state: &AppState,
    action: &str,
    form_title: &str,
    form: &ArticleForm,
    error: Option<&str>,
    status: StatusCode,
) -> Result<Response, AppError> {
    let mut context = Context::new();
    context.insert("title", "Administration — Golden Token");
    context.insert("form_title", form_title);
    context.insert("action", action);
    context.insert("form", form);
    context.insert("csrf_token", &state.csrf_token);
    context.insert("error", &error);
    let html = render(state, "admin_form.html", &context)?;

    Ok((status, Html(html)).into_response())
}
