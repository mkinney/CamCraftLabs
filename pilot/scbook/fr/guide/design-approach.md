> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://docs.solidcraft.io/guide/design-approach.html>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/design-approach.html>.

> PILOTE non officiel, traduit automatiquement, du livre SolidCraft, uniquement pour évaluation. Non relu par un locuteur natif ; non approuvé par SolidCraft. L'original anglais fait foi : <https://docs.solidcraft.io/guide/design-approach.html>.

# Comment une conception est construite

SolidCraft est un modeleur paramétrique basé sur l'historique. Vous ne façonnez pas la géométrie directement : vous décrivez les étapes qui la produisent, et SolidCraft calcule le résultat à partir de ces étapes. Modifiez une étape ou une valeur et tout ce qui la suit est recalculé. Cette page explique cette idée et les façons habituelles de travailler avec elle. Les pages suivantes présentent chaque outil en détail ; le [glossaire](../reference/glossary.md) définit la plupart des termes employés ici.

## L'idée en un paragraphe

Une **conception** contient une **chronologie** : une liste ordonnée de **fonctions**. La plupart des pièces commencent par une **esquisse**, un dessin 2D sur un plan, maintenu en forme par des **contraintes** et des **cotes**. Une fonction telle que Extruder ou Révolution transforme les régions fermées de l'esquisse en un **corps** solide ; les fonctions suivantes lui ajoutent de la matière, le coupent ou en font la finition (trous, congés de raccordement, coques). Chaque cote et chaque entrée de fonction est un **paramètre**, de sorte qu'une taille peut être modifiée à tout moment, et la chronologie se reconstruit à partir de la première fonction qui l'utilise.

```text
sketch (plane + constraints + dimensions)
   └─ feature (extrude, revolve, …)  →  body
         └─ more features (holes, fillets, patterns, shell, …)
               └─ change a parameter  →  the timeline rebuilds
```

## Principes qui rendent une conception facile à modifier

- **Saisissez l'intention, pas seulement la forme.** Un trou « centré sur la face » ou « à 10 mm de cette arête » reste juste quand la pièce grandit ; un trou placé à l'œil non. Utilisez des contraintes et des cotes pour ce qui compte, et nommez les valeurs importantes comme paramètres (tapez `width = 40` dans n'importe quelle zone de valeur : voir [Paramètres et expressions](parameters.md)).
- **Contraignez entièrement les esquisses.** La géométrie d'une esquisse sous-contrainte est dessinée en bleu et la palette d'esquisse indique combien de degrés de liberté il reste ; quand il n'y en a plus, la géométrie change de couleur (blanc dans le thème sombre par défaut) et l'état indique **Entièrement contrainte** (voir [Esquisse et contraintes](sketching.md)). Une esquisse entièrement contrainte ne change que de la manière que vous lui indiquez.
- **Gardez les esquisses simples, laissez les fonctions faire le travail.** Un rectangle extrudé, puis un congé de raccordement, se modifie plus facilement qu'une seule esquisse qui dessine le contour arrondi. Les trous, les répétitions, les symétries, les congés de raccordement et les chanfreins sont des fonctions à part entière pour la même raison.
- **Construisez dans un ordre judicieux.** La forme de base d'abord, puis les fonctions qui ajoutent et qui coupent, puis les fonctions de finissage (congés de raccordement, chanfreins, coque, dépouille). Les fonctions dépendent de celles qui les précèdent : une modification en amont se répercute donc vers l'aval.
- **Faites l'esquisse sur des références stables.** Un plan d'origine (XY, XZ, YZ, ou Top, Front, Right) ou un plan de construction change moins qu'une face qu'une modification ultérieure peut supprimer.

## La chronologie est la conception

La [chronologie](ui-tour.md), la bande **Historique** en bas de la fenêtre, liste chaque fonction dans l'ordre où elle est calculée. Chaque fonction peut être modifiée (double-clic), désactivée, renommée, déplacée dans l'ordre tant que rien dont elle dépend ne se retrouve après elle, et supprimée ; la suppression demande d'abord confirmation quand d'autres fonctions en dépendent.

Faites glisser le **marqueur de retour arrière** vers l'arrière pour voir la conception telle qu'elle était à une étape antérieure. Les fonctions après le marqueur sont conservées, pas supprimées, et une nouvelle fonction est ajoutée au marqueur. C'est ainsi que vous ajoutez quelque chose tôt dans la conception (une esquisse que les fonctions suivantes doivent utiliser) sans reconstruire le reste.

La chronologie n'est pas l'historique d'annulation : Annuler et Rétablir vont et viennent dans ce que vous avez fait ; la chronologie est ce dont la conception est faite.

## Corps et composants

Un **corps** est une forme de solide ou de surface connexe. Une conception peut contenir de nombreux corps, et les fonctions peuvent créer un nouveau corps, joindre des corps existants ou les couper, ou encore les intersecter.

Un **composant** regroupe des corps, des esquisses et de la géométrie de construction, avec sa propre origine, et peut être placé plus d'une fois ; chaque placement est une **occurrence**. Modifier un composant change toutes ses occurrences ; déplacer une occurrence ne déplace que cette copie. Le **composant actif** (le bouton radio dans le [navigateur](ui-tour.md)) reçoit les nouvelles esquisses et fonctions.

Deux façons de travailler en découlent :

- **Une pièce, plusieurs corps.** Pour une seule pièce, ou quelques pièces conçues les unes par rapport aux autres, modélisez des corps dans une seule conception. Les corps sont rapides à créer et à combiner, à diviser ou à couper les uns avec les autres.
- **Composants et joints.** Quand les pièces sont des éléments séparés (elles bougent, se répètent ou figurent dans une nomenclature), faites-en des composants : **Nouveau composant**, ou **Créer des composants à partir des corps** pour transformer en composants des corps que vous avez déjà modélisés. Reliez-les ensuite par des **joints** (rigide, pivot, glissière, cylindrique, pion dans rainure, plan, rotule) et pilotez le mouvement. Voir [Composants et joints](assemblies.md).

Commencer par des corps et les transformer plus tard en composants est un chemin courant : cela garde la conception initiale rapide et produit l'assemblage quand sa structure est claire.

## Flux de travail courants

| Vous voulez | Commencez par | À lire |
|---|---|---|
| Modéliser une pièce à partir de zéro | **Nouvelle esquisse** (Create Sketch) sur un plan d'origine, contraindre et coter l'esquisse, Extruder ou Révolution | [Esquisse](sketching.md), [Fonctions de solide](features.md) |
| Créer une conception dont vous pouvez changer les tailles | Paramètres utilisateur, ajoutés avec **Paramètres** (Change Parameters), utilisés dans les cotes d'esquisse et les entrées de fonction | [Paramètres et expressions](parameters.md) |
| Construire un assemblage | Des corps transformés en composants, ou Nouveau composant, puis des joints | [Composants et joints](assemblies.md) |
| Concevoir une pièce de tôle pliée | Un rebord de base à partir d'une esquisse, puis des rebords, des ourlets et des plis selon une règle de tôlerie | [Tôlerie](sheet-metal.md) |
| Concevoir un boîtier en plastique | Un corps mis en coque, puis des bossages, une lèvre et une rainure, des encliquetages, des nervures | [Pièces en plastique](plastic.md) |
| Travailler sur une pièce venant d'un autre programme | Ouvrir un fichier STEP, IGES, 3MF, STL ou OBJ comme nouvelle conception | [Import et export](files.md) |
| Scripter une conception ou la confier à un agent | Des commandes dans un script pour `solidcraft-cli`, ou le serveur MCP | [Prise en main](getting-started.md#cli), [MCP](mcp.md) |

Tout ce sur quoi vous cliquez est une **commande** avec des paramètres nommés, et la barre d'outils, les scripts, la CLI et les agents IA exécutent tous les mêmes commandes. Une conception construite dans la fenêtre peut être transformée en script avec `solidcraft-cli script`, qui la reconstruit sans la fenêtre (les conceptions avec des composants ou des joints n'y sont pas encore prises en charge).

## Termes si vous venez d'un autre programme de CAO

D'autres programmes utilisent d'autres mots pour les mêmes idées. SolidCraft emploie un seul terme pour chacune :

| SolidCraft | Vous le connaissez peut-être sous le nom de |
|---|---|
| chronologie (affichée comme la bande Historique) | historique, arbre des fonctions |
| marqueur de retour arrière | barre de retour arrière, marqueur de fin de pièce |
| navigateur | arbre du modèle, arbre des fonctions, arbre de conception |
| corps | corps solide, corps surface |
| composant | pièce, sous-assemblage |
| occurrence | instance, instance de composant |
| conception | document, modèle, fichier de pièce, fichier d'assemblage |

La liste complète, avec ce qu'il ne faut pas confondre avec chaque terme, se trouve dans le [glossaire](../reference/glossary.md).

## Trouver de l'aide

- **Help (?) › Documentation** dans la barre de titre ouvre ce manuel.
- **Help (?) › Keyboard Shortcuts** liste les raccourcis ; voir aussi [Raccourcis clavier](shortcuts.md).
- La [référence des commandes](../reference/commands.md) décrit chaque commande et ses paramètres.
- **Signaler un bug**, dans la barre de titre, prépare un brouillon de rapport de problème avec les détails dont les mainteneurs ont besoin, que vous relisez et déposez sur GitHub ; l'application n'envoie rien elle-même.
- Questions et idées : le [Discord](https://discord.gg/FtU4NQNVDH) et le [suivi des tickets](https://github.com/tangency-labs/solidcraft/issues).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fdesign-approach.md%20%28fr%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fdesign-approach.md&language=fr&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fdesign-approach.md%20%28fr%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fdesign-approach.md&language=fr&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f).
