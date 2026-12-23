# Golden Token

Blog d’actualités et de décryptages sur l’intelligence artificielle et la data.

## Fonctionnalités

- Accueil avec les articles triés par date
- Pages de lecture individuelles
- Catégories IA et Data
- Articles stockés dans SQLite
- Migrations SQLx et contenu d’exemple au démarrage

## Stack

- Rust
- Axum
- SQLx
- SQLite
- Tera

## Développement

```bash
cargo run
```

Le serveur écoute uniquement sur `http://127.0.0.1:3000`. La base `golden_token.db` est créée automatiquement à la racine du projet.

Pour utiliser une autre base SQLite :

```bash
DATABASE_URL=sqlite:///tmp/golden-token.db?mode=rwc cargo run
```

## Tests

```bash
cargo test
```

## Contenu

Trois articles d’exemple sont insérés si leurs slugs sont absents. Pour publier tes propres actualités, remplace les exemples dans `src/articles.rs` ou ajoute des articles dans la table `articles` avec un slug unique, une catégorie `IA` ou `Data` et une date au format `AAAA-MM-JJ`.
