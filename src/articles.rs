use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Serialize, FromRow)]
pub struct Article {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub content: String,
    pub category: String,
    pub published_at: String,
}

pub async fn list_articles(pool: &SqlitePool) -> Result<Vec<Article>, sqlx::Error> {
    sqlx::query_as::<_, Article>(
        "SELECT id, slug, title, excerpt, content, category, published_at
         FROM articles
         ORDER BY published_at DESC, id DESC",
    )
    .fetch_all(pool)
    .await
}

pub async fn get_article_by_slug(
    pool: &SqlitePool,
    slug: &str,
) -> Result<Option<Article>, sqlx::Error> {
    sqlx::query_as::<_, Article>(
        "SELECT id, slug, title, excerpt, content, category, published_at
         FROM articles
         WHERE slug = ?",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await
}

pub async fn seed(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let articles = [
        (
            "comprendre-les-agents-ia",
            "Comprendre les agents IA",
            "Une introduction aux systèmes qui combinent modèles, outils et mémoire.",
            "Les agents d’IA ne se limitent plus à répondre à une question.\n\nIls peuvent utiliser des outils, conserver du contexte et enchaîner plusieurs étapes pour accomplir une tâche.\n\nComprendre cette différence aide à choisir la bonne architecture pour un projet réel.",
            "IA",
            "2025-03-01",
        ),
        (
            "rag-donner-du-contexte-aux-modeles",
            "RAG : donner du contexte aux modèles",
            "Comment relier un modèle de langage à vos documents sans le réentraîner.",
            "La génération augmentée par récupération, ou RAG, consiste à retrouver des passages pertinents dans une base de documents.\n\nCes passages sont ensuite fournis au modèle pour produire une réponse plus contextualisée.\n\nLa qualité de l’indexation et des sources compte autant que le modèle choisi.",
            "IA",
            "2025-02-20",
        ),
        (
            "data-engineering-avant-les-llm",
            "Data engineering : les bases avant les LLM",
            "Pourquoi les applications d’IA fiables dépendent encore de pipelines de données soignés.",
            "Les modèles d’IA avancent vite, mais les applications data restent dépendantes de pipelines fiables.\n\nCollecter, nettoyer et structurer les données demeure une étape essentielle.\n\nUn bon socle data facilite ensuite l’entraînement, le retrieval et l’analyse.",
            "Data",
            "2025-02-10",
        ),
    ];

    for (slug, title, excerpt, content, category, published_at) in articles {
        sqlx::query(
            "INSERT OR IGNORE INTO articles (slug, title, excerpt, content, category, published_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(slug)
        .bind(title)
        .bind(excerpt)
        .bind(content)
        .bind(category)
        .bind(published_at)
        .execute(pool)
        .await?;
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

        assert_eq!(articles.len(), 3);
        assert_eq!(articles[0].slug, "comprendre-les-agents-ia");
        assert_eq!(articles[2].category, "Data");
    }

    #[tokio::test]
    async fn finds_an_article_by_slug() {
        let pool = test_pool().await;
        let article = get_article_by_slug(&pool, "rag-donner-du-contexte-aux-modeles")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(article.category, "IA");
        assert!(get_article_by_slug(&pool, "inconnu")
            .await
            .unwrap()
            .is_none());
    }
}
