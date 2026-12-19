> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://docs.solidcraft.io/introduction.html>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/introduction.html>.

> PILOTE non officiel, traduit automatiquement, du livre SolidCraft, uniquement pour évaluation. Non relu par un locuteur natif ; non approuvé par SolidCraft. L'original anglais fait foi : <https://docs.solidcraft.io/introduction.html>.

# SolidCraft

SolidCraft est une application de CAO 3D paramétrique open source écrite en Rust pur. Faites une esquisse sur un plan, contraignez et cotez l'esquisse, transformez les profils en solides avec des fonctions placées sur une chronologie, puis modifiez un paramètre pour voir toute la chronologie se reconstruire.

![La plaque d'exemple dans SolidCraft](generated/sample-plate.png)

Il fonctionne sous les formes suivantes :

- une **application de bureau** pour Windows et Linux (egui + wgpu) ;
- une **application web** dans le navigateur (wasm, WebGPU ou WebGL2), [essayez-la ici](app/) ;
- une **CLI sans interface**, `solidcraft-cli`, qui exécute des scripts de commandes, mesure et exporte ;
- un **serveur MCP** avec lequel des agents IA modélisent, sans interface ou en pilotant l'application en cours d'exécution.

Tout ce que l'utilisateur peut faire est une *commande* avec des paramètres JSON. La barre d'outils, les boîtes de dialogue, les scripts, la CLI, le canal de commande et MCP exécutent tous les mêmes commandes : tout ce que vous pouvez cliquer, vous pouvez aussi le scripter, le tester ou le confier à un agent.

SolidCraft est à un stade précoce. L'esquisse, la modélisation de solides, les paramètres, les composants avec joints, la tôlerie et un sous-ensemble de boîtiers en plastique fonctionnent ; les surfaces, les dessins, la FAO et la simulation sont reportés. La [feuille de route](https://github.com/bherbruck/solidcraft/blob/main/ROADMAP.md) donne les détails, la [liste des fonctions](dev/features.md) énumère chaque commande par domaine, et les [tests de référence](dev/oracle.md) comparent les résultats de modélisation à des valeurs analytiques et à des valeurs de FreeCAD.

Les nouvelles conceptions sont enregistrées en `.sc`. Les conceptions `.solidcraft` existantes s'ouvrent toujours, et Enregistrer conserve leur nom ; les commandes `solidcraft-cli` gardent leurs noms et leur comportement.

Ce livre comporte deux moitiés : le **guide de l'utilisateur** pour les personnes qui modélisent avec SolidCraft, et le **guide du développeur** pour les personnes qui travaillent sur le programme. La [référence des commandes](reference/commands.md) est générée à partir du code à chaque compilation.

SolidCraft est sous licence MIT OR Apache-2.0. Il est indépendant : son comportement est conçu à partir de la documentation publique, des conventions générales de la CAO et des retours des utilisateurs, et les tests de référence utilisent des valeurs analytiques et des outils open source. SolidCraft n'est affilié ni à Autodesk, ni à Dassault Systèmes, ni à PTC, ni à aucun autre éditeur de CAO ; les noms de produits tels que Fusion, SolidWorks et Onshape sont des marques de leurs propriétaires respectifs, cités uniquement pour décrire la compatibilité.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20introduction.md%20%28fr%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fintroduction.md&language=fr&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20introduction.md%20%28fr%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fintroduction.md&language=fr&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f).
