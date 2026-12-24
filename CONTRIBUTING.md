# Contribuer au blog

## Publier un article

1. Crée une branche depuis `main`.
2. Crée la version française dans `content/fr/articles/nouvel-article.md`.
3. Crée la version anglaise dans `content/en/articles/nouvel-article.md`, avec le même nom de fichier.
4. Ajoute les images dans `static/images/`.
5. Teste le site en local, puis ouvre une pull request.

## Checklist avant d’ouvrir une PR

### Contenu

- [ ] Le titre est clair et le résumé décrit précisément l’article.
- [ ] La date et l’auteur sont renseignés.
- [ ] La catégorie est `IA` ou `AI` selon la langue, et éventuellement `Data`.
- [ ] Les tags sont présents et pertinents.
- [ ] La source primaire est indiquée avec une URL absolue cliquable.
- [ ] Les titres de sections utilisent `##` et `###`, sans balises HTML dans le Markdown.
- [ ] Les liens et les affirmations sont vérifiables.

### Images

- [ ] L’image principale est dans `static/images/`.
- [ ] `image` et `imageAlt` sont renseignés.
- [ ] Les images insérées dans le texte utilisent `../../images/nom-du-fichier.png`.
- [ ] `ogImage` et `ogImageAlt` sont renseignés si une image Open Graph spécifique est disponible.

### Traductions

- [ ] La version française existe dans `content/fr/articles/`.
- [ ] La version anglaise existe dans `content/en/articles/` avec le même nom de fichier.
- [ ] Les catégories et les tags sont traduits dans chaque version.
- [ ] L’anglais utilise des formulations britanniques et la locale `en-GB`.

### Validation locale

- [ ] `hugo server --baseURL http://localhost:1313/` fonctionne en français et en anglais.
- [ ] `hugo --minify --panicOnWarning` produit le site sans erreur.
- [ ] `python3 scripts/check_translations.py` passe.
- [ ] Les pages `/`, `/en/`, `/articles/`, `/en/articles/`, `/tags/` et `/en/tags/` sont testées.
- [ ] Les titres s’affichent comme de vraies balises HTML, sans balises visibles.

## Déploiement

Après la fusion de la pull request dans `main`, le workflow **Deploy GitHub Pages** reconstruit et déploie automatiquement le site.
