# Golden Token

Blog d’actualités et de décryptages sur l’intelligence artificielle et la data.

## Fonctionnalités

- Accueil avec les articles triés par date
- Filtres par catégorie IA ou Data
- Recherche dans les titres, extraits et contenus
- Pages de lecture individuelles avec lien vers la source
- Administration pour créer, modifier et supprimer des articles
- Articles stockés dans SQLite
- Migrations SQLx et actualités sourcées au démarrage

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

## Administration

L’administration est disponible sur `/admin` lorsqu’une variable `ADMIN_PASSWORD` est définie. Le nom d’utilisateur est `admin` par défaut et peut être changé avec `ADMIN_USERNAME`.

```bash
ADMIN_PASSWORD='ton-mot-de-passe' cargo run
```

L’administration utilise une authentification Basic Auth et un jeton CSRF. Pour une mise en production exposée à Internet, utilise HTTPS et une solution d’authentification plus robuste.

## Tests

```bash
cargo test
```

## Contenu

Quatre actualités sourcées sont insérées si leurs slugs sont absents. Les anciens articles d’exemple sont supprimés par la migration `0002`. Pour publier tes propres actualités, utilise l’administration ou ajoute des articles dans la table `articles` avec un slug unique, une catégorie `IA` ou `Data` et une date au format `AAAA-MM-JJ`.
