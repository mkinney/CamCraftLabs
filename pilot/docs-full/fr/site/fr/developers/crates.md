+++
title = "Carte des crates"
description = "Les crates de l'espace de travail et leurs dépendances mutuelles."
weight = 1
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

CamCraft est un espace de travail Cargo. Chaque crate a une seule responsabilité.

| Crate | Paquet | Rôle |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Maillages, découpage en tranches, régions 2D, réparation de maillages |
| `crates/cl` | `camcraft-cl` | Le flux de mouvements de position d'outil (CL, cutter location) |
| `crates/tools` | `camcraft-tools` | Bibliothèque d'outils et lois d'outil |
| `crates/motion` | `camcraft-motion` | Générateurs de trajectoires d'outil : 2D, 3D, perçage, multiaxe, tournage |
| `crates/sim` | `camcraft-sim` | Simulation du brut et vérificateur |
| `crates/simview` | `camcraft-simview` | Le binaire autonome `camcraft-sim` : `cl` coupe un CLFile dans un brut parallélépipédique ; `check` évalue un fichier G-code 3 axes post-traité par rapport à un fichier machine, à un post-processeur et au brut. La fonction `window` ajoute `camcraft-sim-window`, qui affiche ce contrôle à côté du programme |
| `crates/post` | `camcraft-post` | Le moteur de post-processeurs `.cps` et le binaire autonome `post` |
| `crates/kernel` | `camcraft-kernel` | La couche de jonction avec le noyau B-rep : un trait `Kernel` minimal (primitives, opérations booléennes, décalage, raccords, mesure) et le banc qui compare les moteurs candidats |
| `crates/gcode` | `camcraft-gcode` | Analyseur de G-code de fraisage 3 axes (RS-274/NGC, ISO 6983) vers des trajectoires d'outil CL |
| `crates/nclint` | `camcraft-nclint` | Vérifie le G-code post-traité selon les règles du dialecte de la commande numérique (données JSON qui citent les manuels des commandes) ; commandes de lint typées et binaire en ligne de commande `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Les types des étapes d'un planificateur de trajectoire 2D (région, courbes guides, régulation de la charge, ordre, lien, entrée et sortie) et leurs lois |
| `crates/gpu` | `camcraft-gpu` | La couche de jonction du calcul GPU sans affichage : politique de choix du périphérique, détection des capacités, repli sur le CPU |
| `crates/i18n` | `camcraft-i18n` | Langues de l'interface : le catalogue, son analyseur et le point d'accès de recherche `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Le système de conception de l'interface : variables et fichiers de thème, vérifications de contraste, le binaire `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Modèle du document sur un monde ECS Flecs, commandes avec annulation et rétablissement, opérations, post-traitement, le binaire `camcraft-cli` et son serveur MCP |
| `crates/ui` | `camcraft-ui` | L'interface de bureau egui |
| `xtask` | `xtask` | Outillage du projet : les barrières de test, les étapes de mise en paquet et de publication |

`assets/` contient les post-processeurs (`assets/posts/*.cps`), les définitions de machines (`assets/machines/*.mch`), les icônes de l'interface, les polices et les thèmes. `testdata/` contient les modèles de test.

## Organisation en couches

Le découpage en couches est strict : **ui → app → flecs**. Les panneaux, widgets et boîtes de dialogue de l'interface n'accèdent jamais directement au monde ECS ; ils mettent des commandes en file d'attente, et seuls les commandes et les systèmes de la couche app appellent directement Flecs. Les composants ECS sont déclarés à un seul endroit, `crates/app/src/schema.rs`, et sont enregistrés pour chaque binaire au démarrage.

## Forme du code

- Les fichiers source restent sous environ 400 lignes ; un fichier qui grossit est scindé selon les limites de son domaine. Les scripts de post-processeur font exception : un fichier `.cps` est un script unique que le moteur de post-traitement exécute en entier.
- Chaque module commence par un commentaire de provenance d'une ligne : ce qu'il implémente et à partir de quelle source publique il a été écrit.
- Aucune hypothèse propre à une plateforme dans le code central : le même code source se compile sous Windows, Linux et macOS.

## Ne jamais planter, ne jamais entailler la pièce

La première règle du projet : le résultat est correct, ou il est refusé avec un diagnostic. `unwrap()`, `expect()` et `panic!()` ne sont pas utilisés en dehors des tests ; les erreurs sont traitées ou propagées. Des données d'entrée dégénérées (triangles d'aire nulle, fichiers STEP corrompus, tolérances absurdes) produisent une erreur propre, et non un plantage ou un blocage. Tout ce qu'un contrôle de collision ou une simulation signale comme dangereux bloque le post-traitement.

## Développement en salle blanche

CamCraft réimplémente le comportement visible par l'utilisateur (types d'opération, paramètres, déroulement du travail) à partir de la documentation publique, des normes de G-code (RS-274, ISO 6983) et de manuels d'usinage. Aucun code, texte, icône, bibliothèque d'outils ou post-processeur d'un éditeur n'est lu ni copié, et les nouveaux algorithmes de trajectoire d'outil sont écrits à partir de la littérature technique publiée. Le protocole complet se trouve dans `AGENTS.md`.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
