# Golden Token

Blog d’actualités et de décryptages sur l’intelligence artificielle et la data.

## Fonctionnalités

- Accueil avec les articles triés par date
- Filtres par catégorie IA ou Data
- Recherche dans les titres, extraits et contenus
- Pages de lecture individuelles avec lien vers la source
- Administration pour créer, modifier et supprimer des articles
- Sessions admin persistées dans SQLite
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

Le serveur écoute sur `127.0.0.1:3000` par défaut. La base `golden_token.db` est créée automatiquement à la racine du projet.

Pour utiliser une autre base SQLite :

```bash
DATABASE_URL=sqlite:///tmp/golden-token.db?mode=rwc cargo run
```

## Administration

L’administration utilise une session avec un mot de passe hashé en Argon2id. Pour générer le hash :

```bash
ADMIN_PASSWORD='un-mot-de-passe-d-au-moins-16-caracteres' cargo run --bin hash-password
```

Utilise ensuite la valeur affichée :

```bash
ADMIN_PASSWORD_HASH='hash-fourni-par-la-commande' cargo run
```

Le nom d’utilisateur est `admin` par défaut et peut être changé avec `ADMIN_USERNAME`.

Les sessions sont stockées dans SQLite, avec cookie HttpOnly et SameSite Strict. Le cookie est Secure en production. Chaque session possède son propre jeton CSRF et peut être fermée avec « Se déconnecter ».

## Production

```bash
APP_ENV=production \
BASE_URL='https://ton-domaine.example' \
ADMIN_PASSWORD_HASH='hash-fourni-par-la-commande' \
cargo run
```

En mode production, `BASE_URL` doit utiliser HTTPS et `ADMIN_PASSWORD_HASH` est obligatoire. Le cookie de session est alors Secure. `LISTEN_ADDR` permet de configurer l’adresse d’écoute ; place un reverse proxy HTTPS devant le serveur.

Des en-têtes de sécurité sont ajoutés : CSP, HSTS, `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy` et `Permissions-Policy`.

## Tests

```bash
cargo test
```

## Contenu

Quatre actualités sourcées sont insérées si leurs slugs sont absents. Les anciens articles d’exemple sont supprimés par la migration `0002`. Pour publier tes propres actualités, utilise l’administration ou ajoute des articles dans la table `articles` avec un slug unique, une catégorie `IA` ou `Data` et une date au format `AAAA-MM-JJ`.
