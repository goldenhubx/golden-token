use crate::articles::{
    create_article, delete_article, get_article_by_id, get_article_by_slug, list_articles,
    update_article, Article, ArticleInput,
};
use crate::web::{app_error, render, AppError, AppState};
use argon2::{
    password_hash::{phc::PasswordHash, PasswordVerifier},
    Argon2,
};
use axum::{
    extract::{Form, FromRequestParts, Path, State},
    http::{request::Parts, Method, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Router,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tera::Context;
use tower_sessions::Session;
use uuid::Uuid;

const AUTH_KEY: &str = "admin_authenticated";
const CSRF_KEY: &str = "csrf_token";

pub struct AdminAuth;

impl FromRequestParts<AppState> for AdminAuth {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(session) = parts.extensions.get::<Session>() else {
            return Err(unauthorized(&parts.method));
        };
        let authenticated = session
            .get::<bool>(AUTH_KEY)
            .await
            .ok()
            .flatten()
            .unwrap_or(false);
        if !authenticated {
            return Err(unauthorized(&parts.method));
        }

        Ok(AdminAuth)
    }
}

fn unauthorized(method: &Method) -> Response {
    if method == Method::GET {
        Redirect::to("/admin/login").into_response()
    } else {
        (StatusCode::UNAUTHORIZED, "Authentification requise").into_response()
    }
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, "Jeton CSRF invalide").into_response()
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "Article introuvable").into_response()
}

fn service_unavailable() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        "Administration désactivée : définissez ADMIN_PASSWORD_HASH.",
    )
        .into_response()
}

async fn is_authenticated(session: &Session) -> Result<bool, AppError> {
    Ok(session
        .get::<bool>(AUTH_KEY)
        .await
        .map_err(app_error)?
        .unwrap_or(false))
}

async fn ensure_csrf(session: &Session) -> Result<String, AppError> {
    if let Some(token) = session.get::<String>(CSRF_KEY).await.map_err(app_error)? {
        return Ok(token);
    }
    let token = Uuid::new_v4().to_string();
    session.insert(CSRF_KEY, &token).await.map_err(app_error)?;
    Ok(token)
}

async fn valid_csrf(session: &Session, token: &str) -> bool {
    let Ok(Some(expected)) = session.get::<String>(CSRF_KEY).await else {
        return false;
    };
    token.as_bytes().ct_eq(expected.as_bytes()).into()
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
struct LoginForm {
    csrf_token: String,
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct DeleteForm {
    csrf_token: String,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
        .route("/logout", post(logout))
        .route("/articles/new", get(new))
        .route("/articles", post(create))
        .route("/articles/{id}/edit", get(edit).post(update))
        .route("/articles/{id}/delete", post(delete))
}

async fn index(
    _auth: AdminAuth,
    State(state): State<AppState>,
    session: Session,
) -> Result<Response, AppError> {
    let articles = list_articles(&state.db).await.map_err(app_error)?;
    let csrf_token = ensure_csrf(&session).await?;
    let mut context = Context::new();
    context.insert("title", "Administration — Golden Token");
    context.insert("articles", &articles);
    context.insert("csrf_token", &csrf_token);
    let html = render(&state, "admin_index.html", &context)?;

    Ok(Html(html).into_response())
}

async fn login_page(State(state): State<AppState>, session: Session) -> Result<Response, AppError> {
    if state.admin.is_none() {
        return Ok(service_unavailable());
    }
    if is_authenticated(&session).await? {
        return Ok(Redirect::to("/admin").into_response());
    }
    render_login(&state, &session, None, StatusCode::OK).await
}

async fn login(
    State(state): State<AppState>,
    session: Session,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    if state.admin.is_none() {
        return Ok(service_unavailable());
    }
    if !valid_csrf(&session, &form.csrf_token).await {
        return Ok(forbidden());
    }
    let Some(config) = state.admin.as_ref() else {
        return Ok(service_unavailable());
    };
    let username_matches: bool = form
        .username
        .as_bytes()
        .ct_eq(config.username.as_bytes())
        .into();
    let password_hash = PasswordHash::new(&config.password_hash).map_err(app_error)?;
    let password_matches = Argon2::default()
        .verify_password(form.password.as_bytes(), &password_hash)
        .is_ok();
    if !username_matches || !password_matches {
        return render_login(
            &state,
            &session,
            Some("Identifiants invalides."),
            StatusCode::UNAUTHORIZED,
        )
        .await;
    }

    session.cycle_id().await.map_err(app_error)?;
    session.insert(AUTH_KEY, true).await.map_err(app_error)?;
    session
        .insert(CSRF_KEY, Uuid::new_v4().to_string())
        .await
        .map_err(app_error)?;
    Ok(Redirect::to("/admin").into_response())
}

async fn logout(
    _auth: AdminAuth,
    session: Session,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    if !valid_csrf(&session, &form.csrf_token).await {
        return Ok(forbidden());
    }
    session.flush().await.map_err(app_error)?;
    Ok(Redirect::to("/admin/login").into_response())
}

async fn new(
    _auth: AdminAuth,
    State(state): State<AppState>,
    session: Session,
) -> Result<Response, AppError> {
    let form = ArticleForm {
        category: "IA".to_owned(),
        ..Default::default()
    };
    render_form(
        &state,
        &session,
        "/admin/articles",
        "Nouvel article",
        &form,
        None,
        StatusCode::OK,
    )
    .await
}

async fn create(
    _auth: AdminAuth,
    State(state): State<AppState>,
    session: Session,
    Form(form): Form<ArticleForm>,
) -> Result<Response, AppError> {
    if !valid_csrf(&session, &form.csrf_token).await {
        return Ok(forbidden());
    }
    if let Err(error) = form.validate() {
        return render_form(
            &state,
            &session,
            "/admin/articles",
            "Nouvel article",
            &form,
            Some(&error),
            StatusCode::BAD_REQUEST,
        )
        .await;
    }
    if get_article_by_slug(&state.db, &form.slug)
        .await
        .map_err(app_error)?
        .is_some()
    {
        return render_form(
            &state,
            &session,
            "/admin/articles",
            "Nouvel article",
            &form,
            Some("Ce slug existe déjà."),
            StatusCode::CONFLICT,
        )
        .await;
    }

    let input = form.into_input();
    create_article(&state.db, &input).await.map_err(app_error)?;
    Ok(Redirect::to("/admin").into_response())
}

async fn edit(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    session: Session,
) -> Result<Response, AppError> {
    let Some(article) = get_article_by_id(&state.db, id).await.map_err(app_error)? else {
        return Ok(not_found());
    };
    let form = ArticleForm::from_article(&article);
    let action = format!("/admin/articles/{id}/edit");
    render_form(
        &state,
        &session,
        &action,
        "Modifier l’article",
        &form,
        None,
        StatusCode::OK,
    )
    .await
}

async fn update(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    session: Session,
    Form(form): Form<ArticleForm>,
) -> Result<Response, AppError> {
    if !valid_csrf(&session, &form.csrf_token).await {
        return Ok(forbidden());
    }
    let action = format!("/admin/articles/{id}/edit");
    if let Err(error) = form.validate() {
        return render_form(
            &state,
            &session,
            &action,
            "Modifier l’article",
            &form,
            Some(&error),
            StatusCode::BAD_REQUEST,
        )
        .await;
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
            &session,
            &action,
            "Modifier l’article",
            &form,
            Some("Ce slug existe déjà."),
            StatusCode::CONFLICT,
        )
        .await;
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
    session: Session,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    if !valid_csrf(&session, &form.csrf_token).await {
        return Ok(forbidden());
    }
    if !delete_article(&state.db, id).await.map_err(app_error)? {
        return Ok(not_found());
    }
    Ok(Redirect::to("/admin").into_response())
}

async fn render_login(
    state: &AppState,
    session: &Session,
    error: Option<&str>,
    status: StatusCode,
) -> Result<Response, AppError> {
    let csrf_token = ensure_csrf(session).await?;
    let mut context = Context::new();
    context.insert("title", "Connexion — Golden Token");
    context.insert("csrf_token", &csrf_token);
    context.insert("error", &error);
    let html = render(state, "login.html", &context)?;

    Ok((status, Html(html)).into_response())
}

async fn render_form(
    state: &AppState,
    session: &Session,
    action: &str,
    form_title: &str,
    form: &ArticleForm,
    error: Option<&str>,
    status: StatusCode,
) -> Result<Response, AppError> {
    let csrf_token = ensure_csrf(session).await?;
    let mut context = Context::new();
    context.insert("title", "Administration — Golden Token");
    context.insert("form_title", form_title);
    context.insert("action", action);
    context.insert("form", form);
    context.insert("csrf_token", &csrf_token);
    context.insert("error", &error);
    let html = render(state, "admin_form.html", &context)?;

    Ok((status, Html(html)).into_response())
}
