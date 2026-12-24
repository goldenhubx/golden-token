# Golden Token

Blog statique d’actualités et de décryptages sur l’intelligence artificielle et la data. Cette version remplace l’ancienne application Rust/SQLite : le site ne contient plus de backend, de base de données ou de VM.

## Architecture

- Hugo génère des pages HTML à partir de Markdown.
- Le thème est une adaptation sur mesure inspirée de Paper, sans dépendance de thème externe.
- GitHub Pages héberge le site en HTTPS.
- GitHub Actions construit et déploie à chaque push sur `main`, ainsi que via `workflow_dispatch`.
- La recherche, les filtres et le mode sombre utilisent du JavaScript vanilla, sans framework.
- Les commentaires optionnels utilisent Utterances, sans backend dédié.

## Arborescence

```text
.
├── .github/workflows/
│   ├── ci.yml
│   └── pages.yml
├── assets/
│   ├── css/main.css
│   └── js/main.js
├── content/
│   ├── articles/
│   │   ├── _index.md
│   │   ├── alphafold-3.md
│   │   ├── ia-act-europeen.md
│   │   ├── nvidia-blackwell.md
│   │   └── snowflake-streamlit.md
│   ├── categories/_index.md
│   └── a-propos.md
├── i18n/fr.yaml
├── layouts/
│   ├── _default/
│   │   ├── baseof.html
│   │   ├── list.html
│   │   ├── rss.xml
│   │   ├── single.html
│   │   ├── taxonomy.html
│   │   └── term.html
│   ├── 404.html
│   ├── index.html
│   ├── index.json.json
│   ├── robots.txt
│   └── partials/
│       ├── article-card.html
│       ├── comments.html
│       ├── date-fr.html
│       ├── footer.html
│       ├── head.html
│       ├── header.html
│       ├── pagination.html
│       └── structured-data.html
├── static/
│   ├── .nojekyll
│   └── images/
│       ├── ai-act.svg
│       ├── alphafold.svg
│       ├── blackwell.svg
│       ├── og-cover.png
│       └── snowflake.svg
├── .gitignore
├── hugo.toml
└── README.md
```

## Démarrage local

Installez Hugo extended, puis lancez le serveur de développement :

```bash
hugo server
```

Avec le `baseURL` de production, ouvrez `http://localhost:1313/golden-token/`. Pour servir le site à la racine locale, utilisez :

```bash
hugo server --baseURL http://localhost:1313/
```

Les modifications de Markdown, de templates, de CSS et de JavaScript sont rechargées automatiquement.

Pour produire le site minifié dans `public/` :

```bash
hugo --minify
```

Pour vérifier le site construit sans le servir :

```bash
hugo --minify --panicOnWarning
```

## Publier un article

La publication passe par une pull request GitHub. Cette méthode conserve l’historique des changements et ne nécessite aucun service d’administration.

1. Créez une branche depuis `main`.
2. Copiez un fichier exemple de `content/articles/` vers `content/articles/nouvel-article.md`.
3. Renseignez le front matter et le contenu Markdown.
4. Ajoutez vos visuels dans `static/images/`.
5. Testez avec `hugo server`, puis `hugo --minify`.
6. Committez, poussez la branche et ouvrez une pull request.
7. Après la fusion sur `main`, le workflow Pages déploie automatiquement le site.

Exemple de front matter :

```yaml
---
title: "Titre de l’article"
description: "Résumé court utilisé pour les cartes, les meta descriptions et les réseaux sociaux."
date: 2026-01-15
lastmod: 2026-01-15
author: "Golden Token"
categories: ["IA"]
tags: ["exemple"]
source:
  label: "Nom de la source originale"
  url: "https://example.com/article-source"
image: "images/nouvel-article.svg"
imageAlt: "Description accessible du visuel"
ogImage: "images/og-cover.png"
draft: false
---
```

`categories` accepte `IA`, `Data` ou les deux. `draft: true` exclut l’article de la production. `ogImage` est optionnel : sans cette clé, l’image Open Graph par défaut est utilisée. Les URL de sources doivent être absolues et cliquables.

## Recherche et catégories

Hugo génère `index.json` avec le titre, l’URL, la date, les catégories, le résumé, le texte et l’image de chaque article. Le script `assets/js/main.js` charge cet index uniquement lorsqu’un visiteur utilise la recherche ou un filtre.

La recherche ignore les accents et porte sur les titres, résumés, catégories et contenus. Sans JavaScript, les articles et les pages de catégories restent entièrement accessibles.

## Mode sombre

Le thème suit la préférence système au premier chargement. Le bouton de l’en-tête permet de choisir clair ou sombre ; le choix est mémorisé dans `localStorage` avec la clé `golden-token-theme`. Les animations sont désactivées lorsque `prefers-reduced-motion` est actif.

## Commentaires optionnels avec Utterances

Les commentaires sont désactivés par défaut. Pour les activer :

1. Installez l’application Utterances sur le dépôt GitHub et activez les issues.
2. Créez un label `comments`, ou adaptez le label dans `assets/js/main.js`.
3. Dans `hugo.toml`, renseignez :

```toml
[params]
  commentsEnabled = true
  utterancesRepo = "owner/repo"
```

Utterances crée une issue GitHub par discussion d’article. Giscus peut remplacer Utterances si vous préférez utiliser GitHub Discussions.

## SEO et données structurées

Le build produit :

- `sitemap.xml` pour les pages et taxonomies ;
- `robots.txt` avec l’URL du sitemap ;
- `index.xml` pour le flux RSS ;
- des URLs canoniques, meta descriptions, Open Graph et Twitter Cards ;
- du JSON-LD `WebSite`, `WebPage` et `BlogPosting`.

Les articles affichent leur titre, date, auteur, catégorie, temps de lecture, contenu et lien vers la source originale. Le HTML utilise des titres hiérarchisés, des éléments `article`, `time`, `nav` et une structure sémantique.

## Déploiement GitHub Pages

Dans le dépôt GitHub :

1. Ouvrez **Settings → Pages**.
2. Dans **Build and deployment**, choisissez **Source: GitHub Actions**.
3. Poussez sur `main`, ou lancez manuellement le workflow **Deploy GitHub Pages**.
4. Vérifiez que l’option HTTPS est activée dans les paramètres Pages.

Le workflow `.github/workflows/pages.yml` utilise :

- `peaceiris/actions-hugo@v3` avec `hugo-version: latest` ;
- `hugo --minify` ;
- `actions/upload-pages-artifact` avec `public/` ;
- `actions/deploy-pages`.

Le workflow `.github/workflows/ci.yml` construit aussi le site sur chaque pull request.

## URL publique et domaine personnalisé

`hugo.toml` utilise actuellement :

```toml
baseURL = "https://goldenhubx.github.io/golden-token/"
```

Cette URL correspond à un site de projet GitHub Pages. Si vous utilisez un domaine personnalisé, remplacez `baseURL` par l’URL HTTPS du domaine, ajoutez le fichier `static/CNAME` avec le nom de domaine, configurez le DNS puis redéployez. Les URLs canoniques, le sitemap, le RSS et Open Graph en découlent automatiquement.

## Performance et accessibilité

- CSS et JavaScript minifiés, avec empreinte de fingerprints Hugo.
- Images locales, dimensions définies et chargement différé hors écran principal.
- Aucune dépendance JavaScript lourde.
- Lien d’évitement, styles de focus, labels de recherche et messages `aria-live`.
- Responsive mobile, contraste adapté aux deux thèmes et respect de `prefers-reduced-motion`.

## Évolutions possibles

- Ajouter Decap CMS comme interface d’édition tout en conservant GitHub comme stockage des articles.
- Remplacer Utterances par Giscus si les discussions GitHub sont préférables.
- Auto-héberger les polices pour supprimer les requêtes vers Google Fonts.
- Fournir des couvertures WebP/AVIF et des images Open Graph spécifiques à chaque article.
- Ajouter une page de correction des sources ou un flux de relecture éditoriale.
