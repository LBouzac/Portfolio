# Portfolio

Page personnelle de Ludovic Bouzac, fabriquée par un petit programme Rust avec [Maud](https://maud.lambda.xyz). Le résultat est du HTML et du CSS, sans JavaScript.

## Voir la page

```sh
cargo run
```

Puis ouvrir `site/index.html` dans un navigateur.

## Modifier

- **Textes, projets, parcours, outils** : `src/contenu.rs`. Le signe `~` y donne une espace insécable. Dans les compétences, `*` après un nom veut dire « tous les jours chez Proges » et `?` « j’apprends ».
- **Structure de la page** : `src/main.rs`.
- **Apparence** : `site/style.css`, les couleurs sont en haut. Elle reprend le graphe git du profil GitHub : une branche de couleur par projet.
- **Images** : en WebP dans `site/images/`, avec la largeur et la hauteur du fichier dans `contenu.rs`.
- **Aperçu des partages** (LinkedIn, messageries) : `site/images/partage.png`, 1200 × 630. C'est une capture de l'accueil, à refaire si l'accroche ou la situation change.
- **Durées de lecture** : un bloc `m2` disparaît dans la version de 30 s, un bloc `tout` disparaît aussi dans celle de 2 min 30. Les durées sont comptées à 240 mots par minute environ.

`cargo test` vérifie que tous les fichiers cités existent.

## Mettre en ligne

Dans Settings, Pages, choisir la source « GitHub Actions ». Ensuite, chaque envoi sur `main` reconstruit et publie la page à l'adresse https://lbouzac.github.io/Portfolio/.

## Polices

Inter et Fira Code, sous licence SIL Open Font License 1.1 (licences dans `site/polices/`).
