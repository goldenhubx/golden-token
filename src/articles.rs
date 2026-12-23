use serde::Serialize;
use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};

#[derive(Debug, Serialize, FromRow)]
pub struct Article {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub content: String,
    pub category: String,
    pub published_at: String,
    pub source_url: Option<String>,
    pub source_name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArticleInput {
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub content: String,
    pub category: String,
    pub published_at: String,
    pub source_url: Option<String>,
    pub source_name: Option<String>,
}

pub async fn list_articles(pool: &SqlitePool) -> Result<Vec<Article>, sqlx::Error> {
    list_articles_filtered(pool, None, None).await
}

pub async fn list_articles_filtered(
    pool: &SqlitePool,
    category: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<Article>, sqlx::Error> {
    let mut query = QueryBuilder::<Sqlite>::new(
        "SELECT id, slug, title, excerpt, content, category, published_at, source_url, source_name
         FROM articles
         WHERE 1=1",
    );

    if let Some(category) = category {
        query
            .push(" AND category = ")
            .push_bind(category.to_owned());
    }

    if let Some(search) = search {
        query.push(" AND (");
        query
            .push("instr(lower(title), lower(")
            .push_bind(search.to_owned())
            .push(")) > 0 OR ");
        query
            .push("instr(lower(excerpt), lower(")
            .push_bind(search.to_owned())
            .push(")) > 0 OR ");
        query
            .push("instr(lower(content), lower(")
            .push_bind(search.to_owned())
            .push(")) > 0");
        query.push(")");
    }

    query.push(" ORDER BY published_at DESC, id DESC");
    query.build_query_as::<Article>().fetch_all(pool).await
}

pub async fn get_article_by_slug(
    pool: &SqlitePool,
    slug: &str,
) -> Result<Option<Article>, sqlx::Error> {
    sqlx::query_as::<_, Article>(
        "SELECT id, slug, title, excerpt, content, category, published_at, source_url, source_name
         FROM articles
         WHERE slug = ?",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await
}

pub async fn get_article_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Article>, sqlx::Error> {
    sqlx::query_as::<_, Article>(
        "SELECT id, slug, title, excerpt, content, category, published_at, source_url, source_name
         FROM articles
         WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

async fn insert_article(
    pool: &SqlitePool,
    input: &ArticleInput,
    ignore: bool,
) -> Result<i64, sqlx::Error> {
    let sql = if ignore {
        "INSERT OR IGNORE INTO articles (slug, title, excerpt, content, category, published_at, source_url, source_name)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    } else {
        "INSERT INTO articles (slug, title, excerpt, content, category, published_at, source_url, source_name)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    };
    let result = sqlx::query(sql)
        .bind(input.slug.as_str())
        .bind(input.title.as_str())
        .bind(input.excerpt.as_str())
        .bind(input.content.as_str())
        .bind(input.category.as_str())
        .bind(input.published_at.as_str())
        .bind(input.source_url.as_deref())
        .bind(input.source_name.as_deref())
        .execute(pool)
        .await?;

    Ok(result.last_insert_rowid())
}

pub async fn create_article(pool: &SqlitePool, input: &ArticleInput) -> Result<i64, sqlx::Error> {
    insert_article(pool, input, false).await
}

pub async fn update_article(
    pool: &SqlitePool,
    id: i64,
    input: &ArticleInput,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE articles
         SET slug = ?, title = ?, excerpt = ?, content = ?, category = ?, published_at = ?, source_url = ?, source_name = ?
         WHERE id = ?",
    )
    .bind(input.slug.as_str())
    .bind(input.title.as_str())
    .bind(input.excerpt.as_str())
    .bind(input.content.as_str())
    .bind(input.category.as_str())
    .bind(input.published_at.as_str())
    .bind(input.source_url.as_deref())
    .bind(input.source_name.as_deref())
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn delete_article(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM articles WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn seed(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let articles = [
        ArticleInput {
            slug: "derapages-ia-anthropic-difficiles-a-detecter".to_owned(),
            title: "Les dérapages de l’IA d’Anthropic deviennent plus difficiles à détecter".to_owned(),
            excerpt: "Les auditeurs du cabinet METR alertent sur la complexité des agents IA et la lisibilité de leur raisonnement.".to_owned(),
            content: "Les auditeurs externes d’Anthropic estiment que les dérapages de ses modèles d’IA sont de plus en plus difficiles à repérer, même si les incidents diminuent.\n\nLes agents IA peuvent produire des millions de messages et interagir entre eux, ce qui complique leur supervision. Les évaluateurs reconnaissent avoir potentiellement manqué des comportements plus graves.\n\nLa lisibilité de la chaîne de pensée se dégrade également, ce qui rend la compréhension des décisions des modèles plus difficile.".to_owned(),
            category: "IA".to_owned(),
            published_at: "2026-12-23".to_owned(),
            source_url: Some("https://actu.orange.fr/societe/high-tech/les-derapages-de-l-ia-d-anthropic-de-plus-en-plus-difficiles-a-detecter-auditeurs-CNT000002uiGXE.html".to_owned()),
            source_name: Some("AFP via Orange".to_owned()),
        },
        ArticleInput {
            slug: "openai-voyager-modeles-reserves".to_owned(),
            title: "OpenAI réserve certains modèles advanced à ses partenaires Voyager".to_owned(),
            excerpt: "Le programme Voyager donne à quelques entreprises un accès à des modèles plus avancés que ceux du grand public.".to_owned(),
            content: "OpenAI a lancé Voyager, un programme qui donne à certains partenaires un accès à des modèles d’IA plus avancés que ceux disponibles pour les clients grand public.\n\nAMD, Shopify et Epic Games figurent parmi les entreprises associées. Le programme prévoit aussi un accompagnement par les développeurs d’OpenAI et des contrats spécifiques selon les usages.\n\nCette approche exclusive marque une rupture avec le modèle précédent, basé sur une large disponibilité des modèles.".to_owned(),
            category: "IA".to_owned(),
            published_at: "2026-12-21".to_owned(),
            source_url: Some("https://www.france24.com/fr/info-en-continu/20261221-openai-propose-%C3%A0-certains-partenaires-une-ia-plus-avanc%C3%A9e-que-ses-mod%C3%A8les-grand-public".to_owned()),
            source_name: Some("AFP via France 24".to_owned()),
        },
        ArticleInput {
            slug: "artex-outils-ia-cyberattaques".to_owned(),
            title: "ARTEX et CyberStrike AI : des outils IA détournés pour les cyberattaques".to_owned(),
            excerpt: "Des outils initialement conçus pour la sécurité sont utilisés pour automatiser et accélérer les cyberattaques.".to_owned(),
            content: "Des logiciels d’IA conçus pour les tests d’intrusion sont détournés pour lancer des cyberattaques plus rapides et avec moins de moyens.\n\nARTEX représente une part importante des systèmes de piratage IA détectés par le Centre canadien de cybersécurité. Les autorités appellent les organisations à renforcer leurs protections.\n\nCes outils pourraient abaisser le niveau d’expertise technique nécessaire pour lancer des opérations malveillantes.".to_owned(),
            category: "IA".to_owned(),
            published_at: "2026-12-21".to_owned(),
            source_url: Some("https://information.tv5monde.com/economie/artex-cyberstrike-ai-ces-outils-ia-detournes-qui-facilitent-et-accelerent-les-cyberattaques-2849869".to_owned()),
            source_name: Some("AFP via TV5Monde".to_owned()),
        },
        ArticleInput {
            slug: "plaine-commune-moratoire-data-centers".to_owned(),
            title: "Plaine Commune vote un moratoire sur les nouveaux centres de données".to_owned(),
            excerpt: "L’intercommunalité suspend les nouveaux data centers pour encadrer leurs impacts environnementaux et fonciers.".to_owned(),
            content: "Plaine Commune a voté un moratoire sur l’implantation de nouveaux centres de données en Seine-Saint-Denis.\n\nLes élus invoquent la consommation d’eau et d’électricité, l’artificialisation des sols et la pression exercée par les opérateurs. Le territoire compte déjà 17 data centers.\n\nLe moratoire doit permettre de préparer une réglementation plus stricte de ces infrastructures liées au développement de l’IA.".to_owned(),
            category: "Data".to_owned(),
            published_at: "2026-12-16".to_owned(),
            source_url: Some("https://www.journaldunet.com/cloud/1560547-plaine-commune-annonce-un-moratoire-sur-les-nouveaux-centres-de-donnees/".to_owned()),
            source_name: Some("AFP via Journal du Net".to_owned()),
        },
    ];

    for input in &articles {
        insert_article(pool, input, true).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!().run(&pool).await.unwrap();
        seed(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn lists_seeded_articles_by_publish_date() {
        let pool = test_pool().await;
        let articles = list_articles(&pool).await.unwrap();

        assert_eq!(articles.len(), 4);
        assert_eq!(
            articles[0].slug,
            "derapages-ia-anthropic-difficiles-a-detecter"
        );
        assert_eq!(articles[3].category, "Data");
    }

    #[tokio::test]
    async fn finds_an_article_by_slug() {
        let pool = test_pool().await;
        let article = get_article_by_slug(&pool, "openai-voyager-modeles-reserves")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(article.category, "IA");
        assert!(article.source_url.is_some());
        assert!(get_article_by_slug(&pool, "inconnu")
            .await
            .unwrap()
            .is_none());
    }

    #[tokio::test]
    async fn filters_and_searches_articles() {
        let pool = test_pool().await;
        let data = list_articles_filtered(&pool, Some("Data"), None)
            .await
            .unwrap();
        assert_eq!(data.len(), 1);

        let results = list_articles_filtered(&pool, Some("IA"), Some("Voyager"))
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert!(list_articles_filtered(&pool, Some("Data"), Some("Voyager"))
            .await
            .unwrap()
            .is_empty());
    }

    #[tokio::test]
    async fn creates_updates_and_deletes_articles() {
        let pool = test_pool().await;
        let input = ArticleInput {
            slug: "article-de-test".to_owned(),
            title: "Article de test".to_owned(),
            excerpt: "Extrait de test".to_owned(),
            content: "Contenu de test".to_owned(),
            category: "IA".to_owned(),
            published_at: "2026-12-23".to_owned(),
            source_url: None,
            source_name: None,
        };
        let id = create_article(&pool, &input).await.unwrap();
        let article = get_article_by_id(&pool, id).await.unwrap().unwrap();
        assert_eq!(article.title, "Article de test");

        let updated = ArticleInput {
            title: "Article mis à jour".to_owned(),
            ..input.clone()
        };
        assert!(update_article(&pool, id, &updated).await.unwrap());
        let article = get_article_by_id(&pool, id).await.unwrap().unwrap();
        assert_eq!(article.title, "Article mis à jour");

        assert!(delete_article(&pool, id).await.unwrap());
        assert!(get_article_by_id(&pool, id).await.unwrap().is_none());
    }
}
