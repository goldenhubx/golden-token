CREATE TABLE IF NOT EXISTS articles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    slug TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    excerpt TEXT NOT NULL,
    content TEXT NOT NULL,
    category TEXT NOT NULL CHECK (category IN ('IA', 'Data')),
    published_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_articles_published_at
ON articles (published_at DESC, id DESC);
