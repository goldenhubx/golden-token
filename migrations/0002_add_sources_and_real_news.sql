ALTER TABLE articles ADD COLUMN source_url TEXT;
ALTER TABLE articles ADD COLUMN source_name TEXT;

DELETE FROM articles WHERE slug IN (
    'comprendre-les-agents-ia',
    'rag-donner-du-contexte-aux-modeles',
    'data-engineering-avant-les-llm'
);
