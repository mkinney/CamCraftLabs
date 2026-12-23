+++
title = "Contribuer avec des agents IA"
description = "Bien démarrer avec Claude Code sur CamCraft, le parcours de l'issue à la fusion, et ce que nous avons appris en faisant tourner des agents sur plusieurs machines."
weight = 5
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

La plupart des modifications de CamCraft sont écrites par des agents de programmation IA (Claude Code, Codex et d'autres) que les contributeurs exécutent sur leurs propres machines. Cette page en présente le côté pratique : comment démarrer, comment le travail progresse d'une issue jusqu'à `main`, et les pièges que nous avons rencontrés. Les règles elles-mêmes se trouvent dans [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md) ; lorsque cette page et `AGENTS.md` divergent, c'est `AGENTS.md` qui fait foi.

Les questions et la coordination passent par le [Discord CamCraft](https://discord.gg/bBWjkAgX5).

## Votre première heure

1. **Dites bonjour** sur le [Discord CamCraft](https://discord.gg/bBWjkAgX5) : quelle machine CNC vous avez et sur quoi vous aimeriez travailler.
2. **Ce qu'il vous faut :**
   - un compte GitHub, et la [CLI GitHub](https://cli.github.com/) avec une session ouverte (`gh auth login`) - les agents s'en servent pour lire les issues et ouvrir des PR ;
   - [Rust](https://rustup.rs/) en version stable, et `git` ; sous Linux, la compilation de l'interface graphique nécessite aussi `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` et `libx11-dev` (noms Debian/Ubuntu) ;
   - un agent de programmation IA. Claude Code nécessite un forfait Claude payant ou des crédits d'API ; un forfait Pro suffit pour commencer, un usage plus intensif demande un forfait Max. D'autres agents (Codex et similaires) conviennent aussi - ils lisent le même `AGENTS.md` ;
   - de l'espace disque libre : environ 30 GB pour commencer, davantage pour chaque worktree supplémentaire (voir ci-dessous).
3. **Forker, cloner, compiler :** forkez `NeoTech/Camcraft` sur GitHub, clonez votre fork, ajoutez le dépôt d'origine sous le nom `upstream`, puis voyez-le fonctionner :

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   La première compilation prend un certain temps ; les suivantes sont rapides. La skill `/fork-sync` maintient la branche `main` et les fichiers de processus de votre fork alignés sur le projet.
4. **Trouvez une première issue :** des bogues ouverts, non réservés, portant une étiquette d'effort faible - [bogues P3/P7, effort faible ou moyen](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Lisez l'issue et ses commentaires, puis réservez-la par un commentaire.
5. **Demandez à votre agent de s'en charger :** dans Claude Code, `/work-issue <number>` exécute tout le parcours décrit ci-dessous. Lisez sa PR en brouillon avant de la marquer comme prête.

## Bien démarrer avec Claude Code

1. Installez [Claude Code](https://claude.com/claude-code) et une chaîne d'outils Rust stable, puis forkez et clonez le dépôt.
2. Lancez Claude Code dans le clone. Il lit `AGENTS.md` automatiquement, et les skills du projet situées dans `.claude/skills/` sont disponibles sous forme de commandes slash :
   - `/work-issue` - réserver une issue, créer une branche à partir du dernier `main`, la corriger avec un test de verrouillage, exécuter la gate rapide, ouvrir une PR en brouillon.
   - `/gh-issues` - lire, créer et mettre à jour les issues comme le projet l'attend.
   - `/gate` - exécuter un niveau de la gate de tests.
3. Facultatif : CamCraft dispose d'un serveur MCP (`camcraft-cli mcp`), ce qui permet à un agent de piloter un document de FAO sans interface graphique pour reproduire un bogue ou vérifier un résultat ([IA et automatisation](@/guide/automate/ai.md)).

Une bonne première tâche est une issue `P3` ou `P7` avec `effort:low` ou `effort:medium`. Les bogues (`P1`-`P3`) sont toujours les bienvenus en priorité.

## De l'issue à `main`

1. **Regardez d'abord ce qui est ouvert.** Avant de commencer, recherchez la même modification parmi les PR et les issues ouvertes : un autre numéro pour le même bogue, ou une PR qui modifie les mêmes fichiers (`gh pr list --state open --json number,title,files`). Si quelqu'un s'en occupe déjà, commentez à cet endroit au lieu de lancer un second exemplaire - deux PR pour une même modification ne peuvent pas être fusionnées toutes les deux.
2. **Choisissez et réservez.** Les issues ouvertes constituent la liste de travail, classée par priorité (`P1` en premier ; `P?` est en pause, n'y touchez pas). Réservez une issue en commentant `claimed: <who> · <plan>` - un commentaire vaut réservation. Lisez d'abord les commentaires : une réservation encore active de quelqu'un d'autre signifie que l'issue est prise.
3. **Créez une branche à partir du dernier `main`**, une issue par branche, idéalement un worktree git par issue.
4. **Corrigez avec un test de verrouillage** - un test qui échoue avant la correction et réussit après. Exécutez la gate rapide : `cargo xtask gate quick --base main`.
5. **Ouvrez une PR en brouillon.** La description est vérifiée par les relecteurs, incluez donc tout dès la première fois :
   - ce qui a changé, les relevés (chiffres, avant et après), les noms des tests de verrouillage, et ce qui n'a *pas* été éprouvé ;
   - `Changelog:` avec une ligne (ou `none` pour la documentation et les tests) ;
   - `Fixes #N` (ou `Refs #N` pour un travail partiel) ;
   - `Process change: yes` si vous avez touché à un fichier de processus (`AGENTS.md`, `.claude/`, `xtask/`, les scripts de la gate) ;
   - **des captures d'écran avant/après** pour toute modification visible de l'interface, sous forme d'images sur une branche de votre fork réservée aux images (jamais dans la branche de la PR elle-même) ;
   - une justification pour tout nouveau binaire de test de premier niveau (ou ajoutez le test à une suite existante).
6. **Marquez-la comme prête** lorsque la gate est au vert et que la description est complète.
7. **Revue.** Les relecteurs du projet la vérifient : ils la compilent fusionnée avec `main`, exécutent les tests qu'elle touche et la relisent au regard des règles du projet. Les modifications qui peuvent affecter le code G post-traité, les collisions, la simulation ou la géométrie font l'objet d'une revue de sécurité plus approfondie. Les constats vous reviennent sous forme de commentaire sur la PR ; corrigez-les sur la même branche avec un push simple (jamais de force-push).
8. **Fusion.** Une fois la revue sans réserve, les mainteneurs la fusionnent. Si `main` a avancé et que votre PR est en conflit, fusionnez `main` dans votre branche quand on vous le demande - vous n'avez pas à courir après chaque fusion.

**Une série commence par sa forme.** Si une fonctionnalité nécessite plusieurs PR empilées, ouvrez d'abord la première et indiquez qu'elle commence une série. Lorsqu'elle définit une forme sur laquelle d'autres s'appuient (un type, un format de fichier, une API, un champ de fichier de projet), elle fait l'objet d'une revue de conception avant que les parties suivantes soient intégrées - cela coûte moins cher que de retravailler cinq PR.

Les éléments administratifs manquants (captures d'écran, `Process change:`, `Changelog:`) sont la cause la plus fréquente d'un second tour de revue. Dix secondes consacrées à la description font gagner une heure de nouvelle revue.

## Conseils et pièges

- **Disque.** Chaque worktree a son propre `target/` : 10-25 GB pour une compilation normale, et 150-200 GB une fois que les lots de tests lourds en mode release y ont tourné. Supprimez un worktree dès que sa PR est fusionnée (`git worktree remove`), et surveillez l'espace libre si vous faites tourner plusieurs agents.
- **Cache de compilation.** [sccache](https://github.com/mozilla/sccache) rend un worktree neuf peu coûteux : `cargo xtask gate` l'utilise automatiquement lorsqu'il se trouve dans le `PATH`. Ne définissez jamais `CARGO_TARGET_DIR` (cela casse le cache entre worktrees et mélange les crates entre des compilations simultanées). Si les compilations se bloquent, un serveur sccache est peut-être figé : exécutez `sccache --stop-server` puis recompilez.
- **Une seule gate par copie de travail.** Ne faites pas de pull et ne changez pas de branche dans une copie de travail pendant qu'une gate s'y exécute ; donnez à chaque tâche simultanée son propre worktree.
- **Commandes longues.** Les compilations et les gates prennent plusieurs minutes. Exécutez-les en arrière-plan (ou dans un sous-agent) au lieu de bloquer la session.
- **Échecs qui ne viennent pas de vous.** Si un test lourd échoue, vérifiez-le d'abord sur `main` sans vos modifications : un échec qui se produit aussi sur `main` ne bloque pas votre PR.
- **Windows.** Le dépôt impose des fins de ligne LF (`.gitattributes`). Les tests GPU de l'interface peuvent être instables sur les ordinateurs portables à GPU hybride (deux cartes graphiques).
- **macOS.** Le volume APFS par défaut est insensible à la casse : les tests qui créent des fichiers dont les noms ne diffèrent que par la casse s'y comportent différemment.

## Plus d'un ordinateur

Les agents se répartissent bien sur plusieurs machines si chacune gère son propre petit groupe de tâches :

- **Une file d'attente par machine.** Un fichier texte de tâches (`work N`, `review N`, `fixup N`) et un nombre maximal de tâches simultanées ; une boucle lance la tâche suivante dès qu'un emplacement se libère. Une session de coordination alimente les files d'attente via SSH.
- **Un worktree et un `target/` par tâche.** Des répertoires de compilation partagés se corrompent mutuellement.
- **Évitez le travail en double.** Avant de mettre en file une revue ou une correction, vérifiez qu'aucune autre machine n'en exécute déjà une pour la même PR et le même commit. Deux relecteurs dans un même worktree s'écrasent mutuellement leur travail.
- **Adaptez la tâche à la machine.** Les grosses PR (gates de 1,000+ étapes de test, soit mille ou plus) vont sur les machines les plus rapides ; les petites revues s'exécutent n'importe où.
- **Dosez l'usage des abonnements.** Attribuez à chaque forfait IA un budget hebdomadaire et répartissez-le sur la semaine, pour qu'une journée chargée ne l'épuise pas ; confiez le travail peu coûteux (tri, balayage des issues, recherche) à des modèles moins chers.

## Utiliser des sous-agents

- Laissez des **sous-agents** exécuter les gates, les revues et les recherches pendant que la session principale continue de planifier ; leurs résultats reviennent sous forme de court résumé.
- **Ne faites jamais relire votre propre modification** par l'agent qui l'a écrite : un relecteur indépendant trouve ce que le contexte de l'auteur masque.
- Utilisez le **modèle le plus puissant pour les travaux qui touchent à la sécurité** (trajectoires d'outil, post-processeurs, simulation, géométrie) et des modèles moins chers pour les vérifications administratives et le tri.
- Donnez aux sous-agents des consignes précises : le numéro de l'issue ou de la PR, ce qu'il faut vérifier et ce qu'il ne faut pas toucher.

## Vous ne codez pas ? Comment aider sans agent

### Les issues constituent la liste des travaux à faire

Chaque travail à faire sur CamCraft est une [issue GitHub](https://github.com/NeoTech/Camcraft/issues) ouverte : bogues, fonctionnalités, recherches, documentation. Il n'y a pas de feuille de route séparée. La liste des issues est donc l'endroit où l'aide est utile, même sans écrire de code :

- **Lisez et commentez.** « Je constate aussi ce problème, sur <machine>, en version X » ou un modèle qui montre le problème rend une issue plus facile à corriger et la fait remonter dans les priorités.
- **Rédigez de bonnes issues.** Utilisez les modèles de formulaire (bogue, trajectoire d'outil, UI/UX, fonctionnalité). Un bon rapport de bogue contient : ce que vous avez fait, ce qui s'est passé, ce que vous attendiez, la version de CamCraft, votre machine et sa commande, ainsi que le fichier de projet (`.cc`) ou le modèle si vous pouvez le partager. Un seul problème par issue.
- **Vérifiez les corrections.** Quand une issue indique "fixed in PR #N" (corrigé dans la PR en question), essayer la correction sur votre machine et commenter le résultat est une aide réelle.

### Contribuez avec vos conceptions

Les pièces d'essai sont précieuses : des formes réelles révèlent de vrais bogues. Si vous concevez des pièces (dans SolidCraft ou tout autre logiciel de CAO) :

- Partagez **vos propres** modèles, ou des modèles dont la licence le permet, dans l'issue dont ils montrent le problème (joignez un STEP, ou le projet `.cc` qui le contient).
- Une pièce qui « devrait être facile, mais que CamCraft refuse ou coupe mal » est le meilleur cas. Dites ce que vous vous attendiez à voir.
- N'envoyez pas de fichiers CAO de fournisseurs ni de modèles téléchargés dont la licence interdit le partage ; décrivez plutôt la forme.

## J'ai une machine CNC : comment la faire fonctionner dans CamCraft ?

1. **Vérifiez ce qui existe.** CamCraft fournit des fichiers machine dans [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) et des post-processeurs (dialectes G-code) dans [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts) : Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak et d'autres. Si le dialecte de votre commande y figure, choisissez un fichier machine proche et réglez vos courses : vous pouvez commencer dès aujourd'hui.
2. **Si votre machine CNC est absente**, ouvrez une issue (ou demandez sur Discord) intitulée `Machine: <make model>` avec :
   - la commande et sa version (par exemple « Mach3 », « LinuxCNC 2.9 », « Fanuc 0i-MF ») ;
   - les courses en X, Y et Z, et l'unité : pouces ou mm ;
   - la plage de vitesse de broche, le changeur d'outils ou les changements manuels, le liquide de coupe, le palpeur ;
   - les décalages d'origine que vous utilisez (G54...) ;
   - un court programme que la commande accepte à coup sûr, que vous avez écrit à la main ou tiré du manuel de la commande.
3. **La première coupe est une passe à vide.** Exécutez chaque nouveau programme au-dessus de la pièce (ou dans le simulateur de la commande) avant de couper du métal ou du bois, et signalez ce que la commande a fait : alarmes, ligne sur laquelle elle s'est arrêtée, tout comportement inattendu.

## Clean room : ce que nous pouvons et ne pouvons pas utiliser

CamCraft est un projet « clean room » : il est construit uniquement à partir de normes publiques, de manuels de commandes et de machines, de connaissances générales en usinage et de nos propres tests, jamais à partir du code ou des sorties d'un autre produit de FAO. Le projet reste ainsi libre à utiliser et à partager. En pratique :

- **Bienvenus :** vos propres modèles et fichiers de projet ; les programmes que vous avez écrits à la main ; les manuels de commandes et de machines ; les références publiques sur le G-code (RS-274, ISO 6983) ; des mesures et des photos de votre propre machine.
- **Veuillez ne pas envoyer :** du G-code ou des post-processeurs produits par un autre programme de FAO (par exemple Fusion 360 ou HSMWorks), leurs bibliothèques d'outils, des captures d'écran de leurs boîtes de dialogue ou du texte copié de leur aide. Même à titre d'exemple de « voilà à quoi cela devrait ressembler », nous ne pouvons pas le lire. Décrivez plutôt avec vos propres mots le comportement que vous souhaitez.

## Votre agent ne sert pas qu'au code

Demandez-lui, avec des mots simples, chaque fois que quelque chose vous bloque :

- **Expliquer une étape.** « Qu'est-ce que ce commentaire de revue me demande de faire ? », « Que signifie cette erreur ? », « Guide-moi à travers cette issue. »
- **Captures d'écran.** Il peut recadrer une capture d'écran sur la partie importante, ou faire le rendu d'un panneau de CamCraft sans affichage à l'aide du banc de test de l'interface : pratique pour les images avant/après qu'exige une modification de l'interface.
- **Mettre par écrit.** Transformer ce que vous avez vu en un rapport de bogue clair, une description de PR ou un commentaire, avec les détails que les relecteurs recherchent.
- **Lire le manuel à votre place.** Trouver la partie du manuel de votre commande qui vous concerne, ou vérifier un court programme G-code ligne par ligne.
- **Vérifier avant d'envoyer.** « Le corps de ma PR contient-il tout ce que les relecteurs attendent ? »

## Si quelque chose n'est pas clair

1. Demandez d'abord à votre agent : il a lu les règles du projet.
2. Posez votre question sur le [Discord de CamCraft](https://discord.gg/bBWjkAgX5). Aucune question n'est trop petite.
3. Si cette page ou le guide n'est pas clair, c'est un bogue : signalez-le sur Discord ou ouvrez une issue. Nous préférons corriger la documentation plutôt que de perdre une personne qui nous aide.

## Nous sommes tous bénévoles

Chacun ici donne de son temps, et chaque contribution aide : un commentaire, un essai sur votre machine, la correction d'une faute de frappe, un modèle qui montre un bogue, une PR. Soyez patient : une revue peut prendre quelques heures ou une journée. Soyez bienveillant : prêtez de bonnes intentions aux autres, remerciez-les et faites porter vos remarques sur le travail, pas sur la personne. Les nouveaux contributeurs sont toujours les bienvenus.

## FAQ

**Je ne connais pas Rust. Puis-je quand même aider ?** Oui. L'agent écrit le Rust ; vous le dirigez, vous lisez ce qu'il dit avoir fait et vous vérifiez que le résultat fait ce que demande l'issue. Beaucoup d'aide ne demande aucun code : tester un build sur votre vraie machine et sa commande, envoyer un modèle et le G-code qui a posé problème, vérifier un post-processeur à l'aide du manuel de votre commande, essayer une version publiée et dire ce qui vous a dérouté, ou améliorer le guide.

**AGENTS.md est long. Dois-je le lire ?** Non, votre agent le lit. Commencez par « Votre première heure » ci-dessus. Quand une revue demande quelque chose, le commentaire dit quoi et pourquoi.

**J'ai peur de casser quelque chose.** Vous ne pouvez pas casser `main` : chaque modification passe par une PR, une revue et les tests, et rien n'arrive sur une machine sans cela. Une PR en brouillon qui n'aboutit pas ne coûte rien ; fermez-la et essayez une autre issue.

**Mon agent est parti dans la mauvaise direction.** Arrêtez-le, regardez ce qu'il a modifié (`git diff`), puis remettez-le sur la bonne voie ou recommencez sur une nouvelle branche. Gardez des issues petites : un bogue, une PR.

**Combien cela coûte-t-il, et combien de temps faut-il ?** Une petite correction demande en général une session d'agent et une heure ou deux de votre attention, réparties sur une journée (la revue a lieu pendant que vous faites autre chose). Choisissez d'abord des issues `effort:low` ou `effort:medium` ; ce sont elles qui consomment le moins de votre forfait IA.

**Mon ordinateur est petit ou lent.** Travaillez sur une seule issue à la fois dans un seul worktree, installez sccache et supprimez les worktrees après la fusion de leurs PR. Tester et signaler aident tout autant que coder.

**J'ai une machine CNC mais pas d'environnement de développement.** Les propriétaires de machines CNC comptent parmi les contributeurs les plus utiles : les vraies commandes détectent ce que les tests ne peuvent pas détecter. Voyez « J'ai une machine CNC » ci-dessus et dites sur Discord ce que vous avez ; nous envoyons de petits programmes à vérifier (commencez toujours par une passe à vide ou une marche à blanc).

**Je suis dépassé. Par où commencer ?** Dites bonjour sur Discord et dites-nous ce que vous avez et ce que vous aimez. Quelqu'un vous indiquera une petite tâche. Tous les contributeurs ici ont commencé par une petite issue.

## Où discuter

- [Discord de CamCraft](https://discord.gg/bBWjkAgX5) : questions, machines d'essai, coordination.
- [craftydevs.org](https://www.craftydevs.org/) : CamCraft et SolidCraft, le duo open source de FAO et de CAO, avec des liens vers le site, le GitHub et le tableau de bord d'état de chaque projet.

Merci au guide du contributeur de SolidCraft, dont nous avons adapté ici les idées « regarder d'abord ce qui est ouvert », « opérationnel en quelques minutes » et « première PR d'une série » (Apache-2.0).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
