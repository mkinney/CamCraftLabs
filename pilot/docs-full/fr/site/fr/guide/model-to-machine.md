+++
title = "Du modèle à la machine"
description = "Comment une pièce passe d'un modèle 3D à une machine en mouvement : CAO, FAO, post-processeur, commande et machine, et où se placent le fichier machine (.mch) et le post-processeur (.cps)."
weight = 0
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Cette page répond aux questions que les nouveaux utilisateurs posent en premier. Qu'est-ce qu'un post-processeur ? En quoi diffère-t-il du fichier machine ? Quel post-processeur convient à ma commande ? Quel fichier dois-je apporter depuis mon programme de CAO ? Où se situe l'impression 3D ? Chaque section renvoie à la page qui donne les détails.

<a id="the-five-steps"></a>

## Les cinq étapes

Une pièce passe par cinq étapes. Chaque étape transmet une chose à la suivante.

| Étape | Ce qu'elle fait | Exemples | Transmet |
|---|---|---|---|
| 1. **CAO** | Dessine la forme. Elle ne sait rien des outils ni des machines. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **FAO** | Définit le brut, le porte-pièce, les outils et les opérations. Génère la trajectoire de l'outil, puis y recherche les surusinages et les collisions. | CamCraft | Données CL (dans le projet), enregistrées en `.cc` |
| 3. **Post** | Convertit la trajectoire d'outil, qui est neutre, dans le dialecte G-code d'une commande : mots, format des nombres, en-tête, changement d'outil, liquide de coupe. | Les post-processeurs `.cps` livrés avec CamCraft | G-code (`.nc` et autres extensions) |
| 4. **Commande** | Lit le G-code ligne par ligne et pilote les moteurs. Chaque marque parle son propre dialecte et refuse ce qu'elle ne connaît pas. | PathPilot, Mach3 et Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Le programme en cours d'exécution, avec les corrections de l'opérateur |
| 5. **Machine** | Axes, broche ou fil, changeur d'outils, table rotative. Sa taille et ses limites déterminent ce qui est possible. | Tormach, Sienci AltMill, Haas | Des copeaux (ou des étincelles) |

CamCraft couvre les étapes 2 et 3. Un programme de CAO couvre l'étape 1. Les étapes 4 et 5 relèvent de l'atelier : la commande est fournie avec la machine.

Le post-processeur est un traducteur et rien de plus. Si la trajectoire de l'outil est fausse, le post-processeur écrit fidèlement un code faux. C'est pourquoi CamCraft vérifie le programme avant le post-traitement. Consultez [Post-traitement](@/guide/check-and-post/posting.md) et [Particularités des post-processeurs et des machines](@/guide/fundamentals/post-and-machine.md).

## Conversationnel : le raccourci à la machine

**La programmation conversationnelle** saute les étapes 1 à 3. Sur la commande, l'opérateur remplit un formulaire pour un travail simple (surfacer un bloc, usiner une poche rectangulaire, percer des trous sur un cercle de perçage, réaliser un filetage) et la commande écrit elle-même le G-code. Il n'y a ni modèle CAO, ni FAO, ni post-processeur.

- **Convient pour :** les pièces uniques rapides et les formes simples. C'est rapide à la machine et aucun ordinateur n'est nécessaire.
- **Utilisez plutôt la CAO et la FAO pour :** les vraies formes 3D, les opérations nombreuses, les pièces répétitives, et tout ce que vous voulez simuler et contrôler contre les surusinages avant de couper.

Parmi les commandes conversationnelles figurent PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS et le côté conversationnel d'une commande à fil Sodick. De nombreux ateliers utilisent les deux : le conversationnel pour les travaux rapides, la FAO pour le reste. CamCraft ne remplace pas une commande conversationnelle.

## Les types de machines CNC

Les cinq étapes sont les mêmes pour tous les types de machines. Ce qui change, c'est la façon dont la machine enlève la matière, et donc les opérations, le fichier machine et le post-processeur dont vous avez besoin. [Types de machines](@/guide/check-and-post/machines.md) indique ce que chaque type permet.

| Type | Enlève la matière par | Exemples de machines | Dans CamCraft |
|---|---|---|---|
| Fraiseuse (3 axes) | un outil de coupe en rotation, la pièce étant fixe | Tormach 770MX et 1100MX, Haas VF-2, Makera Carvera, fraiseuses LinuxCNC | Oui |
| Fraiseuse avec un 4e ou un 5e axe | un outil de coupe et une table rotative ou une tête inclinable | Tormach avec un microARC 4 | Oui : 3+1, 4 axes et 5 axes (voir [Multiaxe](@/guide/multi-axis/_index.md)) |
| Défonceuse | une broche rapide au-dessus d'une grande table plane | Sienci AltMill, Tormach 24R | Oui |
| Tour | un outil fixe, la pièce étant en rotation | Tormach 8L, 15L, 15LX | Oui : tournage (voir [Tournage](@/guide/operations/operations-turning.md)) |
| Plasma | un arc électrique à travers la tôle | Tormach 1300PL | Oui (voir [Plasma](@/guide/operations/operations-plasma.md)) |
| Jet d'eau | un jet d'eau et d'abrasif à haute pression | Fichiers machine de jet d'eau que vous écrivez | L'opération de profil Waterjet Profile et le post-processeur `waterjet-iso.cps`. Aucun fichier machine de jet d'eau n'est livré. Voir [Jet d'eau](@/guide/operations/operations-waterjet.md). |
| Électro-érosion à fil | des étincelles issues d'un fil fin, la pièce étant dans l'eau | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Oui : Wire Contour. Les post-processeurs à fil sont répertoriés sous [Post-traitement](@/guide/check-and-post/posting.md#post-processors). Voir [Électro-érosion](@/guide/operations/operations-edm.md). |
| Électro-érosion par enfonçage | des étincelles issues d'une électrode de forme | Toute machine à enfonçage utilisant des mots de type ISO | Un modèle générique `sinker-edm.mch` et le post-processeur `sinker-iso.cps`. Vous y renseignez ses codes d'électro-érosion. |

## L'impression 3D suit une autre voie

Pour **imprimer** une pièce au lieu de la couper, la chaîne est **CAO, puis STL (ou 3MF), puis un trancheur, puis l'imprimante**. Le trancheur découpe le modèle en couches et écrit le G-code de l'imprimante. Cela est **hors du champ de CamCraft**. CamCraft crée des trajectoires d'outil pour la coupe, pas des couches pour l'impression.

- **Trancheurs open source :** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Trancheurs commerciaux :** Simplify3D. Pour les imprimantes à résine : Lychee Slicer et Chitubox.

La plupart des fabricants d'imprimantes vous orientent vers l'un d'eux. Utilisez celui qui propose un profil pour votre imprimante.

<a id="design-files-native-and-neutral"></a>

## Fichiers de conception : natifs et neutres

Chaque programme de CAO enregistre son propre fichier **natif**. Il contient tout l'historique des fonctions (les esquisses, les formes extrudées et les congés de raccordement que vous pouvez encore modifier). Un fichier **neutre** tel que STEP ne contient que la forme finale, de sorte que n'importe quel programme peut le lire.

| Fichier | Provenance | Type | S'ouvre dans CamCraft ? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Natif | Oui, directement |
| `.step`, `.stp` | Tout programme de CAO (exportation) | Neutre, forme seulement | Oui, directement |
| `.f3d` | Fusion | Natif | Non. CamCraft le refuse et le nomme dans son message. Exportez en STEP, ou convertissez-le avec Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Natif | Non. Exportez en STEP, ou convertissez-le avec Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Natif | Non. Exportez en STEP, ou convertissez-le avec Dutchman. |
| `.stl`, `.obj` | Impression 3D, numérisations | Triangles seulement | Oui, mais il n'y a ni vraies courbes ni vraies faces. Voir [Premier lancement](@/guide/getting-started/first-run.md). |
| `.dxf` | Dessins 2D | Profils 2D | Oui, comme un profil sur le brut. Voir [Placer un profil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logos, enseignes | Illustrations vectorielles 2D | Oui, comme profil sur le brut, via les commandes `import_svg` du MCP et des scripts. La fenêtre de l'application de bureau n'a pas encore d'élément de menu SVG. |

Il existe deux voies à partir du programme de CAO de quelqu'un d'autre :

- **Exporter en STEP.** Cette voie ne conserve que la forme, et elle fonctionne partout.
- **Convertir avec Dutchman.** Cette voie conserve un historique modifiable dans SolidCraft.

**Dutchman** est un convertisseur distinct, qui convertit les fichiers CAO natifs en conceptions SolidCraft. Il lit les fichiers natifs de plusieurs programmes de CAO et écrit une conception SolidCraft (`.sc`). Il conserve les fonctions modifiables là où une correspondance existe, et il conserve la forme finale là où il n'y en a pas. Ensuite, SolidCraft modifie la conception et CamCraft usine la pièce. Dutchman en est au début de son développement : vérifiez dans son résultat ce qui a été repris. Il ne fait pas partie de CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Qui couvre quelles étapes

| Suite | CAO | FAO | Post-traitement | Commande | Machine | Remarque |
|---|---|---|---|---|---|---|
| SolidCraft et CamCraft | Oui | Oui | Oui | | | Deux applications. CamCraft ouvre directement les fichiers `.sc` et STEP, et il est livré avec ses propres post-processeurs. |
| Fusion | Oui | Oui | Oui | | | Une seule application pour la conception, la FAO et les post-processeurs. |
| SolidWorks et un module complémentaire de FAO | Oui | Oui | Oui | | | La CAO vient de SolidWorks. La FAO et les post-processeurs viennent du module complémentaire. |
| Tormach et PathPilot | | | | Oui | Oui | Le fabricant de la machine fournit la commande. PathPilot est basé sur LinuxCNC. |
| Mach3 ou Mach4 | | | | Oui | | Un programme de commande sur PC pour de nombreuses machines de loisir et machines rétrofitées. Il nécessite une carte d'axes. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Fichier machine et post-processeur : à quoi chacun répond

Les deux fichiers décrivent le côté machine, mais pour des lecteurs différents. Le **fichier machine** est destiné à CamCraft. Le **post-processeur** est destiné à la commande.

**Fichier machine (`.mch`) : « Que peut faire physiquement cette machine ? »**

- Courses et limites de course des axes (X, Y, Z, axes rotatifs A et B, U et V du fil).
- Cinématique : où se trouve un axe rotatif et dans quel sens il tourne.
- Plage de vitesse de broche et puissance, et limites d'avance.
- Capacité du changeur d'outils.
- Pour l'électro-érosion à fil : ses codes d'électro-érosion et les données du fil.
- Le post-processeur que CamCraft propose pour cette machine, quand le fichier en indique un.

CamCraft l'utilise pour planifier et pour vérifier. Il refuse une trajectoire hors de portée de la machine. **Show work envelope** dessine la course de la machine sous forme de contour dans la vue. `assets/machines/tormach-770mx-microarc4.mch` en est un exemple. Consultez [Types de machines](@/guide/check-and-post/machines.md).

**Post-processeur (`.cps`) : « Comment cette commande veut-elle que le code soit écrit ? »**

- Les mots G, M et T, et ceux que la commande accepte.
- Format des nombres (point décimal, chiffres, pouces ou mm).
- En-tête de programme, changement d'outil, liquide de coupe et fin de programme.
- Arcs (I/J ou R), cycles fixes et décalages d'origine.
- Particularités du dialecte, par exemple Heidenhain Klartext par rapport à DIN/ISO.

`assets/posts/tormach.cps` en est un exemple. Consultez [Post-traitement](@/guide/check-and-post/posting.md#post-processors).

Un même post-processeur peut servir à de nombreuses machines. Plusieurs fichiers machine partagent par exemple le post-processeur Tormach PathPilot. Une machine a besoin du post-processeur qui parle le langage de sa commande. L'existence d'un fichier machine ne signifie pas à elle seule qu'un post-processeur correspondant existe.

## Les outils : la troisième chose dont le post-processeur a besoin

Outre la pièce et la machine, la FAO a besoin de vos **outils coupants** : diamètre, goujures, rayon d'angle, longueur et porte-outil. La commande a sa propre **table d'outils** : numéros d'emplacement, et les longueurs et diamètres qu'elle a mesurés. Le **numéro** d'outil relie les deux. Le post-processeur écrit `T5 M6`, et la commande recherche l'outil 5.

| Dans CamCraft | Import et export |
|---|---|
| Un **catalogue** intégré d'outils courants dans lequel choisir | `.camtools` : la bibliothèque d'outils propre à CamCraft, avec les porte-outils |
| Votre **bibliothèque d'outils** : enregistrez des outils et réutilisez-les d'un projet à l'autre | `.csv` : la table d'outils Tormach PathPilot |
| **Porte-outils** : choisissez dans la bibliothèque de porte-outils, ou dessinez un profil de porte-outil | `.TCM` : la bibliothèque d'outils Hurco WinMax |
| Des **numéros d'outil** que vous définissez selon les emplacements de votre machine | |

L'importation d'une table d'une commande reprend aussi ses numéros d'outil, de sorte que les programmes post-traités appellent les bons outils. Consultez [Outils et bibliothèques d'outils](@/guide/set-up/tools.md) pour les étapes, les modes d'importation et les limites.

## Ce qui entre dans CamCraft et ce qui en sort

| | Importations | Exportations |
|---|---|---|
| **Modèle de pièce** | STEP, `.sc`, STL, OBJ | Reste dans le projet |
| **Profils** | DXF, SVG | Reste dans le projet |
| **Tools** | `.camtools`, `.csv` PathPilot, `.TCM` Hurco, modèles de corps d'outil | `.camtools`, `.csv` PathPilot, `.TCM` Hurco |
| **Machine** | Fichiers machine `.mch` | Modifiée et enregistrée dans le projet |
| **Fixtures** | Modèles d'étaux et de montages. Consultez [Porte-pièce](@/guide/set-up/workholding.md). | |
| **Program** | | Code G généré par le post-processeur choisi, et feuilles de réglage |
| **Projet** | `.cc` (anciens fichiers : `.camproj`) | `.cc` (tout ce qui précède dans un seul fichier ; un fichier `.camproj` s'ouvre toujours) |

## Paires machine et post-processeur

Ces fichiers machine et ces post-processeurs sont livrés avec CamCraft. Un fichier machine est un point de départ : comparez sa course, ses outils et son dégagement avec ceux de votre machine. La liste complète se trouve dans [Post-traitement](@/guide/check-and-post/posting.md#post-processors).

| Machine | Commande | Fichier machine | Post-traitement | État |
|---|---|---|---|---|
| Tormach 770MX avec microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Fourni |
| Plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Fourni |
| Sienci AltMill 2x4, 4x4 et 4x8 | grblHAL | `sienci-altmill-4x4.mch` et les deux autres tailles | `grblhal.cps` | Fourni |
| Fraiseuses Haas | Haas | `haas-vf2.mch` et d'autres | `haas.cps` | Fourni |
| Fraiseuse avec une commande Heidenhain | Heidenhain TNC (DIN/ISO) | Aucun fichier dédié | `heidenhain.cps` | Fourni |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Fourni |
| Fraiseuse LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Fourni |
| Fraiseuse Mach3 | Mach3 | Modèles de l'époque Mach3 : `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Fourni. Sélectionnez le post-processeur manuellement et vérifiez la commande installée. |
| Fraiseuse Mach4 | Mach4 | Aucun fichier dédié | `mach4.cps` | Fourni |
| Électro-érosion à fil Sodick ALC400G | **Non confirmée.** Le post-processeur est écrit pour Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Fourni. Sélectionnez le post-processeur manuellement. Il n'est pas confirmé que la commande de l'ALC400G corresponde au post-processeur Mark 21. |
| Électro-érosion à fil Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Fourni. Millimètres uniquement. Remplacez les valeurs technologiques d'exemple (conditions d'électroérosion, hauteurs des guides) par les valeurs de votre commande avant de couper. |
| Électro-érosion à fil Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Ébauché, non vérifié sur une commande. Saisissez les courses et remplacez les conditions d'électroérosion d'exemple. Lisez `docs/user-guide/brother-hs70a-first-test.md` avant la première coupe. |

## Quel post-processeur choisir ?

1. **Identifiez votre commande.** Cherchez la marque et le modèle sur l'écran de démarrage ou la plaque signalétique de la commande : par exemple Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL ou Sodick LN2W. La marque de la machine ne suffit pas : un même modèle de défonceuse peut être livré avec différentes commandes.
2. **Utilisez une correspondance exacte.** Si CamCraft a un post-processeur pour cette commande, utilisez-le. Utilisez le fichier machine correspondant quand il y en a un.
3. **Sinon, choisissez le dialecte le plus proche.** La plupart des fraiseuses de type Fanuc lisent le code du post-processeur Fanuc. LinuxCNC et PathPilot sont proches parents. Siemens et Heidenhain ont leurs propres post-processeurs.
4. **Commencez par une passe à vide.** La première fois que vous essayez un post-processeur, faites une passe à vide, sans couper (broche arrêtée, Z relevé). Notez chaque ligne que la commande rejette ou signale par un avertissement.
5. **Toujours rien qui convienne ?** Posez la question sur le [Discord CamCraft](https://discord.gg/bBWjkAgX5) ou ouvrez un ticket. Indiquez le modèle de la commande et ses messages. Décrivez ce que la commande attend. N'envoyez pas de programmes produits par d'autres logiciels de FAO.

<a id="at-the-machine"></a>

## À la machine

Le programme est écrit. Trois choses se passent à la commande avant de couper du métal.

1. **Chargez le programme.** Utilisez une clé USB, un partage réseau ou le DNC. Certaines machines acceptent une carte SD. PathPilot, Mach4 et LinuxCNC ouvrent le fichier directement. Les commandes industrielles peuvent exiger un numéro de programme ou un nom de fichier imposé.
2. **Réglez le décalage d'origine et les longueurs d'outil.**
   - Le **décalage d'origine** (`G54` et les autres) indique où se trouve le point zéro de la pièce. Trouvez-le avec une pinule ou un palpeur.
   - Les **longueurs d'outil** sont prises par effleurement, ou mesurées avec un palpeur d'outil, puis enregistrées dans la table d'outils de la commande sous chaque numéro d'outil.
   - La feuille de réglage CamCraft indique quel point zéro et quels outils le programme attend. Consultez [Feuilles de réglage](@/guide/set-up/setups.md#setup-sheets).
3. **Validez-le.** Effectuez une **passe à vide**, sans coupe, au-dessus de la pièce (un essai à blanc). Exécutez ensuite en **bloc par bloc**, avec le **potentiomètre d'avance** réduit pour les premiers mouvements, et gardez une main près de l'arrêt d'avance. Vérifiez la première plongée et chaque changement d'outil avant de laisser le programme s'exécuter. Consultez [Valider un programme](@/guide/fundamentals/proving-out.md).

## Comment vous pouvez aider CamCraft à prendre en charge votre machine

La plupart des nouvelles machines et des nouveaux post-processeurs viennent de propriétaires qui nous disent ce que fait leur commande. Les vérifications sur des machines réelles sont les meilleures preuves que nous puissions obtenir.

**Veuillez partager :**

- **Votre machine et votre commande :** marque, modèle, modèle de la commande et version du logiciel, tels qu'indiqués sur l'écran de démarrage ou la plaque signalétique.
- **Les manuels du fabricant :** manuels de programmation ou d'utilisation et listes des codes G, M et T du fabricant de la machine ou de la commande, sous forme de PDF ou de lien.
- **Ce que votre commande accepte**, avec vos propres mots. Par exemple : « elle se met en alarme sur G21 », « elle veut Z0 avant le filetage », « les arcs exigent R, pas I/J ».
- **Les messages d'alarme exacts**, et la ligne qui a provoqué chacun d'eux.
- **Les résultats des passes à vide et des essais à blanc** des programmes CamCraft que nous vous envoyons.
- **Les chiffres de votre machine :** courses, plage de la broche, capacité du changeur d'outils, disposition des axes rotatifs, hauteurs des guides.

**Veuillez ne pas partager :**

- Des programmes produits par d'autres logiciels de FAO.
- Des fichiers de post-processeur d'autres produits de FAO.
- Des captures d'écran ou des documents d'autres logiciels de FAO.
- Tout ce qui est couvert par un accord de confidentialité (NDA), ou les fichiers que vous n'avez pas le droit de transmettre.

CamCraft est développé en « salle blanche » (clean room). Il peut apprendre des documents du fabricant de la machine et du comportement de votre machine. Il n'apprend jamais du code ni des sorties d'un autre produit de FAO.

Envoyez le tout sur le [Discord CamCraft](https://discord.gg/bBWjkAgX5), ou ouvrez un ticket sur [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Les mots que vous entendrez

Ces termes figurent aussi dans le [glossaire](@/guide/reference/glossary.md).

| Terme | Signification |
|---|---|
| **STEP** (`.step`, `.stp`) | Le format de modèle 3D neutre que lisent la plupart des programmes de CAO et de FAO. |
| **Fichier natif** (`.f3d`, `.sldprt`) | Le fichier propre à un programme de CAO, avec son historique de fonctions modifiable. |
| **Dutchman** | Un convertisseur de fichiers CAO natifs en conceptions SolidCraft. |
| **`.sc`** | Un fichier de conception SolidCraft. CamCraft l'ouvre directement. |
| **Données CL** | Position de l'outil (cutter location) : la liste neutre des positions d'outil que la FAO produit avant tout post-traitement. |
| **Code G** | Le programme au format texte que la commande exécute, à raison d'un mouvement ou d'une instruction par ligne. |
| **Dialecte** | La variante du code G propre à une commande. Deux commandes peuvent diverger sur un même mot. |
| **Work offset** (`G54` et les autres) | L'emplacement du point zéro de la pièce sur la table, défini par l'opérateur sur la machine. |
| **Correction d'outil** (`H`, `D`) | La longueur et le rayon mesurés d'un outil, enregistrés dans la commande sous son numéro d'outil. |
| **Numéro d'emplacement ou numéro d'outil** | Le numéro `T` que le programme appelle. Il doit correspondre à l'outil chargé à cet emplacement sur la machine. |
| **Bloc par bloc** | La commande exécute une ligne, puis attend. C'est la façon sûre de parcourir pas à pas un nouveau programme. |
| **Essai à blanc ou coupe à vide** | Exécuter le programme sans couper, pour trouver sans risque les alarmes et les mauvais mouvements. |

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
