+++
title = "API du post-processeur"
description = "Le manifeste .cps, les hooks, les enregistrements, les fonctions d'aide et la méthode de débogage."
weight = 8
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Un post-processeur CamCraft est un simple fichier JavaScript avec l'extension `.cps`. Le moteur l'évalue une fois, puis appelle ses hooks pour chaque enregistrement d'entrée. Il n'y a ni importations, ni appels au système de fichiers, ni connexions à la commande. Utilisez cette référence pour examiner un post-processeur chargé avec **Load post (.cps)**.

Cette page décrit le format propre à CamCraft. Ses sources sont `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` et `crates/post/src/post/`. Le code définit le comportement actuel.

## Manifeste

Définissez les valeurs du manifeste au niveau supérieur, avant les hooks. Les indicateurs booléens de capacité doivent valoir `true`. N'en définissez un qu'une fois que le post-processeur implémente et teste ce comportement. Une déclaration n'implémente pas la prise en charge par la commande.

| Propriété | Valeur et rôle |
|---|---|
| `description` | Nom lisible du post-processeur, également utilisé dans les refus. |
| `vendor` | Texte indiquant l'auteur ou le fournisseur. Les nouveaux post-processeurs du projet utilisent `"Camcraft"`. |
| `legal` | Texte juridique ou de provenance. |
| `certificationLevel` | Métadonnées descriptives de compatibilité ; elles ne certifient pas la sécurité de la machine. |
| `minimumRevision` | Métadonnées descriptives de révision ; elles ne sélectionnent pas la sémantique du moteur. |
| `extension` | Suffixe de sortie, par exemple `"nc"`, pour les noms de fichiers générés par l'application. La CLI autonome utilise son chemin de sortie explicite. |
| `setCodePage` | Affectation de métadonnées de compatibilité utilisée par des post-processeurs existants ; elle ne configure pas d'encodeur de sortie. |
| `capabilities` | Masque numérique : 1 pour le fraisage, 2 pour le tournage. L'application s'en sert pour déterminer quelle broche le post-processeur pilote. |
| `serves` | Chaîne ou tableau indiquant le type de machine : `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Les post-processeurs intégrés ont aussi une identité dans le registre. |
| `programUnits` | Unités de programme prises en charge, normalement `"mm inch"` ou `"mm"`. Une demande en pouces exige `inch`. |
| `endUnits` | Mots d'unité, par exemple `"G20 G21"` ou `"G700 G710"` ; `"note"` permet d'écrire une note à la place. Obligatoire pour l'option EndUnits. |
| `coolantModes` | Lit `Coolant` et écrit le code machine du liquide de coupe sélectionné. Sans cette propriété, les demandes de liquide de coupe autres que l'arrosage abondant sont refusées. |
| `afterModes` | Implémente `AfterOperation`, y compris les arrêts demandés ou les retours à l'origine, ainsi que les arrêts au changement de réglage. |
| `liveTooling` | Implémente l'usinage radial à outils tournants avec les angles C de la broche. |
| `partInSpindle` | Écrit une section pièce en broche sur une fraiseuse : le `G43 H` du brut, le décalage d'origine de la station de la table et `M3` ou `M4`, aucun changement d'outil, et X comme rayon. |
| `axisInversion` | Implémente le flux X/Y en miroir du moteur, y compris les changements d'arc et de compensation du rayon de l'outil. Également obligatoire pour les retournements du système de coordonnées pièce. |
| `probeAxisInversion` | Implémente un palpage vérifié sur des axes de machine en miroir. |
| `threadHands` | Lit `SpindleDirection` et écrit le sens de rotation de la broche nécessaire pour le sens du filet. |
| `workOffsetIndex` | Reçoit `WorkOffset` sous forme de numéro commençant à 1. Sans cette propriété, les décalages 1–6 arrivent sous la forme `G54`–`G59`. |
| `workOffsetMax` | Numéro de décalage le plus élevé pris en charge ; 6 par défaut. Une déclaration valide est un nombre entier de 1 à 1000. |
| `failOnWarning` | `true` refuse le programme complet si le moteur ou le script signale un avertissement. |
| `continuousThreading` | Implémente les retraits brise-copeaux sous la forme d'une seule chaîne synchronisée. Le manuel de la commande doit prendre en charge la synchronisation sur des blocs consécutifs. |
| `taperThreading` | Lit `TaperThread` et le `Taper` du filetage (variation de diamètre par unité de longueur le long du filetage) et écrit un filetage conique avec les mots de conicité de la commande (passes `G32 X Z F`, ou le mot `R` de `G76`, sur le post-processeur de tour Fanuc). Sans cette propriété, un filetage conique est refusé, jamais post-traité comme un filetage cylindrique. |
| `rotariesBeforeTraverse` | `true` indique que le script oriente les axes rotatifs selon la pose de chaque section au Z de sécurité, avant le premier déplacement X/Y. La vérification du premier déplacement examine alors la pièce à la pose propre à l'opération. Sans cette propriété, la vérification examine toutes les poses que le programme précédent peut laisser. Le script d'un utilisateur qui la déclare reçoit une note sur la trajectoire. |
| `uprightReturn` | `true` indique que le script effectue un retrait à une hauteur de sécurité et ramène les axes rotatifs au point zéro au début de chaque section qui suit une section inclinée, avant son premier déplacement X/Y. Sans cette propriété, le moteur refuse, en la nommant, une section qui commence sans angle indiqué après une section qui a laissé un axe rotatif hors du zéro. |
| `uprightReturnModel` | Nom du modèle de machine pour lequel `uprightReturn` est valable, pour un script qui écrit un axe rotatif sur un seul modèle de machine, par exemple `"FluidNC 4-axis"`. Sur toute autre machine, le moteur lit le script comme un script qui ne déclare pas `uprightReturn`. Sans cette propriété, la déclaration est valable sur toutes les machines. |
| `traverseAtAxisTop` | `true` indique que le script, dans chaque section, rétracte l'axe d'outil au sommet de sa course, s'arrête pour que l'opérateur vérifie la hauteur de la pointe et la trajectoire X/Y, effectue le premier déplacement X/Y à ce sommet, puis descend jusqu'au départ programmé dans la colonne du point de départ. Au moment du post-traitement, la vérification du premier déplacement compare alors la hauteur de dégagement à la face supérieure du brut et aux seuls montages situés dans cette colonne. Sans cette propriété, la vérification compare la hauteur de dégagement à chaque montage du réglage. Cette déclaration n'est prise en compte que pour un post-processeur livré avec CamCraft : le script d'un utilisateur est lu sans elle. Le post-processeur Heidenhain Klartext la définit. |
| `manualToolChange` | Liste des modes de changement d'outil manuel pour lesquels le script écrit un arrêt, afin que l'opérateur puisse vérifier chaque changement d'outil, par exemple `["manual-retract-top"]`. Les modes sont ceux du `tooling.tool_change` de la machine : `manual` et `manual-retract-top`. Si la machine indique un mode manuel que le script ne liste pas, le moteur refuse, en nommant le post-processeur et la machine, avant l'exécution de tout hook. Un script qui liste un mode peut aussi refuser chaque machine sur laquelle sa séquence d'arrêt n'a pas été vérifiée, car le retrait et l'arrêt dépendent des paramètres de la machine. |
| `trunnionInverseKinematics` | `true` indique que le script post-traite une section 5 axes simultanés sur une machine table-table AC sans RTCP (`controller.rtcp: false`). Le moteur résout chaque bloc en `X Y Z A C` machine (B vaut 0) et donne à chaque bloc en avance travail son avance en temps inverse sous la forme `InverseTimeFeed` (min^-1, pour G93 ; null sur une avance rapide et sur le premier bloc de positionnement). `FeedRate` reste en mm/min. Le moteur refuse, en le nommant, un arc, un cycle fixe, une compensation de fraise, un enregistrement de palpage, de filetage, de torche ou de jet, une géométrie de tourillon incomplète et une pose résolue en dehors de la course linéaire indiquée. Sans cette propriété, le script reçoit le flux sans modification. |
| `trunnionDatum` | `true` indique que le script lit le montage sur tourillon du réglage (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, chacun en `X Y Z` en mm) et écrit chaque bloc de la section à partir de ce point de référence de travail. Un PARAM absent conserve sa valeur par défaut : le `A.pivot` du fichier machine, un décalage de pièce nul, le point de référence au centre du plateau C. Sans cette propriété, le moteur refuse, en la nommant, une section qui indique l'une des trois valeurs. Fait exception une section simultanée que la passe `trunnionInverseKinematics` post-traite. |
| `lineEnding` | `"lf"` (par défaut) ou `"crlf"` : la fin de chaque ligne du programme. Le moteur la lit après `onClose`, de sorte que `onOpen` peut la définir à partir d'une option déclarée. Les autres valeurs sont refusées avec un message qui les nomme. |
| `linearizeArcs` | `true` écrit chaque enregistrement d'arc sous forme de cordes droites au moyen de `onLinear`, pour une commande sans G2/G3. La flèche de la corde est `chordTolerance` (mm, 0.01 si elle n'est pas indiquée). Le moteur lit les deux après `onOpen` ; un `chordTolerance` qui n'est pas un nombre strictement positif est refusé avec un message qui le nomme. |
| `explains` | `"paren"` ou `"semi"`. Le post-processeur doit ajouter `explain(...)` à la fin de ses blocs. |
| `commentMax` | Longueur maximale d'un commentaire explicatif, délimiteurs compris ; 60 par défaut. Elle doit être un nombre entier de 8 à 255 quand Explain est activé. |
| `explainWords` | Significations facultatives propres au dialecte : un texte, `""` pour omettre une signification, ou `{said: "...", takes: "S"}` pour inclure un mot de valeur. |
| `explainTool` | `"station-offset"` pour les mots d'outil de tour tels que T0101 ; sinon, utilisez l'interprétation d'outil commune. |
| `declaredOptions` | Options typées affichées par l'hôte et acceptées par la CLI, MCP et les scripts. Voir ci-dessous. |
| `wireEdm` | Implémente les sections à fil, y compris leurs conditions d'électroérosion. |
| `floatingTapping` | Implémente le taraudage avec porte-taraud flottant demandé explicitement. Cela ne transforme pas un taraudage rigide en taraudage flottant. |
| `tapChipBreak` | Écrit le débourrage d'un taraudage avec brise-copeaux (un cycle fixe de taraud avec `Q` supérieur à zéro) dans un cycle qui maintient la broche et l'avance synchronisées, ou le refuse en le nommant. Sans cette propriété, un taraudage avec brise-copeaux est refusé. Seul le post-processeur Fanuc la définit : `Q` sur `G84` après `M29 S`, avec son option **Rigid tap M29 before G84** activée. |
| `fineBoring` | Implémente un cycle fixe d'alésage fin avec son décalage latéral mesuré. |
| `millSpindleReverse` | Implémente M04 pour un outil de fraisage à coupe à gauche. |
| `leftHandTapping` | Lit `TapHand left` et écrit un cycle fixe de taraudage à gauche (G74 sous M04 sur le post-processeur Haas). Sans cette propriété, un taraud à gauche est refusé. |
| `wcsRotation` | Implémente la rotation du système de coordonnées pièce côté commande. La machine doit aussi indiquer qu'elle prend en charge la rotation des coordonnées. |
| `toolChangeMacros` | Chaînes CN facultatives `{before: "...", after: "..."}` autour du premier changement d'outil et de chaque numéro d'outil différent. Les numéros d'outil répétés appellent quand même le hook. |

Définissez `workOffsetName(n)` pour afficher dans l'interface le nom que la commande donne au décalage d'indice `n`. C'est une fonction d'aide à l'affichage, pas un hook de mouvement. Un réglage avec la pièce dans la broche poste chaque section au décalage d'origine de la station de table de son outil, et non à l'emplacement de décalage d'origine du réglage. Le refus d'un décalage d'origine tourné nomme ce mot de station. La simulation CN fait de même pour un réglage actif avec la pièce dans la broche : un programme qui indique un mot de station est refusé, et le message nomme les éléments en cause (le mot, l'outil de la table et le réglage, et une origine fournie par l'appelant ne lève pas ce refus) ; un mot qu'aucune station utilisée n'indique est refusé comme une discordance, et le message nomme les mots de station. Le post-processeur place une telle section sur le méridien XZ et met en miroir une station `+X`, ce que le repère de simulation ne peut pas inverser. Le G-code posté ne change pas. Un décalage d'origine tourné sur un réglage avec la pièce dans la broche est refusé, avec la raison : la section de la station de table est la position de la pièce vue depuis l'outil sur la table, et elle ne porte aucune rotation du système de coordonnées pièce. La simulation CN refuse aussi un système de coordonnées pièce tourné, car elle ne sait représenter qu'un système de coordonnées pièce d'équerre (une origine et un signe d'axe, sans rotation).

Un `serves` non déclaré n'admet pas les travaux plasma ou EDM. Sur les autres machines, l'application vérifie aussi si le post-processeur utilise un dialecte de fraisage ou de tournage.

Chaque élément de `declaredOptions` a un `type` et une valeur `default` correspondante. Les types sont `boolean`, `integer`, `number`, `string` et `enum`. Les champs facultatifs sont `title`, `description`, `group`, `min` et `max`. Un enum exige des `choices` non vides : des chaînes ou des objets `{id, title}`. Par exemple : `declaredOptions = { pauses: {type: "boolean", default: false} };`. Le post-processeur lit la valeur résolue sous la forme `postOptions.pauses`. Les noms d'options de l'hôte, dont `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` et `BetweenSetups`, sont réservés.

## Ordre des hooks et arguments

L'initialisation charge le script, valide les options et les transformations de coordonnées prises en charge, puis publie `machine`, `program`, `programTools` et `postOptions`. Elle appelle `onOpen()` une fois. Les enregistrements sont ensuite exécutés dans l'ordre du flux. Le tableau décrit des événements ; il n'impose pas d'appeler chaque ligne. `onClose()` est exécuté une fois après le dernier enregistrement.

| Événement | Hooks et arguments |
|---|---|
| Début du programme | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Un paramètre `SpindleSpeed` appelle ensuite `onSpindleSpeed()` sans argument. |
| `TOOL` | `onToolChange(number, name)`, à l'intérieur des éventuelles macros de changement d'outil. |
| Limites de section | `onSection()` et `onSectionEnd()`. Le libellé n'est pas un argument. |
| Mouvement | D'abord `onCommand(name)` : `Rapid`, `Linear` ou `Circular` ; puis `onRapid()`, `onLinear()` ou `onCircular()`. Une plongée utilise `onPlunge()` s'il est défini, sinon `onLinear()`. |
| Cycle fixe | `onCommand("Drilling")`, puis `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` en cas de temporisation positive, et `onCycleEnd()`. |
| Avertissement | `onComment(text)`. Cela reste un avertissement comptabilisé même si le hook n'émet rien. |
| Compensation du rayon de l'outil | `onRadiusCompensation(side)`, où side vaut `left`, `right` ou `off`. |
| Limites du cycle fixe de filetage | `onThreadCycle()` et `onThreadCycleEnd()`. Les passes de mouvement explicites suivent quand même ; un post-processeur à cycle natif doit filtrer lui-même ces passes. |
| Manutention des pièces | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Demande de mesure | `onProbe()`. Cela est distinct du mouvement de palpage. |
| Mouvement de palpage et résultat | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| En-tête plasma et torche | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marquage | `onMark()` : une marque au point où s'est terminé le dernier enregistrement de mouvement, sous un en-tête `PLASMA` qui indique `MARK<ms>`. `properties.MarkDwell` est la durée en secondes. `properties.MarkHead` vaut `torch` ou `marker` ; pour `marker`, `machine.markingHead` donne `dx`, `dy` (mm), `on` et `off`, ou vaut `null` lorsque le fichier machine n'indique aucune tête de marquage. Le moteur refuse un `MARK` lorsque le script n'a pas de `onMark`, lorsqu'aucun en-tête n'indique la temporisation ou lorsque la torche est allumée. |
| Verrouillage THC plasma | `onThcOff()` démarre le verrouillage du contrôle de hauteur avant son premier mouvement. `onThcOn()` met fin au verrouillage après son dernier mouvement. Les deux hooks ne prennent aucun argument. |
| Temporisation de la torche plasma | `onTorchDwell(seconds)` : la torche allumée reste immobile pendant `seconds` (0.001 à 60) au point où s'est terminé le dernier enregistrement de mouvement - la temporisation de la règle d'angle à un angle vif. Le moteur refuse un `DWELL` lorsque le script n'a pas de `onTorchDwell` ou lorsqu'aucune torche n'est allumée. |
| Signal nommé plasma | `onSignalOn()` démarre le signal avant son premier mouvement. `onSignalOff()` y met fin après son dernier mouvement. Les deux hooks ne prennent aucun argument ; le nom se trouve dans `properties.Signal`. |
| Jet d'eau | `onJetOn()` et `onJetOff()` : le jet s'ouvre avant l'enregistrement de mouvement suivant et se ferme après le précédent, sous l'en-tête `WATERJET` de la section. |
| Fin du programme | `onClose()` |

Seule la valeur littérale `false` renvoyée par `onCommand` filtre ce mouvement ou ce cycle fixe. Le moteur compte les enregistrements filtrés et les affiche dans la trace. Un mouvement filtré ne déplace pas la position du moteur : l'enregistrement suivant part du dernier point que le programme a écrit. Un cycle fixe filtré fait quand même démarrer la chaîne suivante au trou (X, Y, R). Un programme comportant un enregistrement filtré est incomplet. L'application le refuse et n'écrit aucun fichier ; le refus indique le nombre et chaque `message()` du post-processeur. L'outil `post` le refuse aussi, sauf si vous indiquez `--allow-swallowed`. Les hooks de cycle de vie, y compris les événements de palpage et de torche, ne passent pas par `onCommand`. La plupart des hooks peuvent être absents, mais le moteur refuse l'absence des hooks de compensation du rayon de l'outil, de palpage protégé ou de commande de la torche lorsque ces enregistrements se présentent. Les verrouillages THC et les signaux nommés exigent les deux hooks de leur paire et une torche allumée. Tout autre comportement non pris en charge doit appeler `message()` avec une cause claire.

## Enregistrements d'entrée

Le flux `.cnc` commence par `; HSMW-CNC v1`. Sans cet en-tête, l'analyseur accepte l'ancien format `.cl`. La géométrie utilise des micromètres entiers ; les avances utilisent des mm/min multipliés par 1000 ; les mots d'axe rotatif utilisent des millidegrés. Les hooks reçoivent des millimètres, des mm/min, des degrés et des secondes. L'analyseur normalise les anciens marqueurs de cycle fixe dans l'ordre du programme avant d'attribuer les indices d'enregistrement pour la trace.

| Enregistrement | Contenu |
|---|---|
| `PARAM name value` | Valeur nommée ; les chaînes peuvent contenir des espaces. Les valeurs réelles utilisent six décimales dans le module d'écriture. |
| `WARN text` | Avertissement de vérification, comptabilisé et transmis à `onComment`. |
| `TOOL number name` | Numéro d'outil dans la bibliothèque, à partir de 1, et son nom. |
| `SECTION label` / `ENDSECTION` | Limites d'opération. |
| `Rapid X i Y i Z i` | Point d'arrivée absolu du mouvement rapide. |
| `Feed X i Y i Z i F i` | Point d'arrivée absolu du mouvement en avance, et avance. |
| `Plunge X i Y i Z i F i` | Point d'arrivée absolu de la plongée, et avance. |
| `Arc CW` ou `Arc CCW`, suivi de XYZ/F et de deux mots de centre | `I J` sélectionne XY, `I K` sélectionne XZ, `J K` sélectionne YZ. Les centres sont en absolu, malgré le nom de propriété `IJKIncrement`. |
| Suffixe de mouvement `A i B i C i` | Angles d'outil commandés. Ils situent la pointe ; ils n'impliquent pas de compensation de pivot. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Cycle fixe. R est la hauteur de retrait, ENTRY la hauteur d'entrée, Q le débourrage, P la temporisation en millisecondes, AT le point d'ancrage de la chaîne. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Activer ou annuler la compensation du rayon de l'outil au prochain mouvement. Sans WEAR, la trajectoire qui suit est le contour de la pièce ; avec WEAR, c'est la trajectoire du centre de la fraise. |
| `THREAD …` / `THREAD END` | Description d'un cycle fixe de filetage natif autour des passes explicites. Les mots obligatoires sont indiqués ci-dessous. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Manutention des pièces ; les stations de transfert sont numérotées à partir de 1. |
| `PROBE i` | Demande de tolérance de mesure. |
| `GUARD x y z F feed` | Positionnement protégé du palpeur avec arrêt au contact. |
| `TOUCH x y z EXPECT x y z F feed M index` | Cible du palpeur, point de déclenchement attendu, avance et indice de mesure. Utilisez `-` s'il n'y a pas de mesure. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Recul incrémental après un déclenchement du palpeur, point d'arrivée attendu et avance. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Résultat du palpeur : définir le décalage n (0–5) ou seulement confirmer. Répétez les groupes AXIS pour les axes mesurés. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Saignée, hauteurs, temporisation, compensation et mode d'avance de la section. Les hauteurs et la temporisation non indiquées relèvent des automatismes de la commande. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, avec en option `PARENTid SMALLfactor` | Commencer un contour ; SMALL est un facteur d'avance multiplié par 1000. |
| `TORCH OFF Cid` | Terminer le même contour. Aucun mouvement rapide n'est autorisé tant que la torche est allumée. |
| `MARK` | Une marque (un coup de pointeau) à la fin de l'enregistrement de mouvement précédent. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Verrouillage de la hauteur de la torche plasma et signaux nommés. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | En-tête d'une section de découpe au jet d'eau, avant sa `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Ouvrir ou fermer le jet pour un contour. |
| `START X i Y i Z i` / `END` | Anciens marqueurs de position, lus sans appeler de hook. |

Les types de cycle fixe sont `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` et `FINEBORE`. L'analyseur accepte aussi des mots à clé accolés ou séparés, tels que `X1000`, `X 1000`, `X:1000` ou `X=1000`. Les enregistrements de filetage exigent `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND` ; les indicateurs facultatifs sont `ALT 1`, `REP 1`, `DIP 1` et `AIR 1` (l'avance en plongée en mouvement rapide du cycle fixe se fait dans l'air, hors matière). LEAD est une valeur décimale en millimètres ; ANGLE est en degrés. Les autres mots de géométrie sont en micromètres. HAND vaut `right` ou `left`.

## Propriétés disponibles pour les hooks

`properties` (aussi `W`) contient les paramètres accumulés et les valeurs de l'enregistrement courant. Testez les valeurs facultatives avant de les utiliser. Les mots d'axe rotatif manquants sont absents, et non égaux à zéro. Soustrayez `OriginX/Y/Z` des positions absolues pour une sortie avec décalage d'origine. Ne soustrayez pas l'origine des incréments. Le moteur applique les transformations déclarées du système de coordonnées pièce et des axes de la machine avant les hooks.

| Propriétés | Signification |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Point avant l'enregistrement et son point d'arrivée, en mm. Pour un cycle fixe, XYZ correspond au centre XY et au fond Z. |
| `A`, `B`, `C` | Angles commandés facultatifs, en degrés. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objet de centre en absolu `{I,J}`, `{I,K}` ou `{J,K}` ; plan `XY`, `XZ`, `YZ` ; sens `CW` ou `CCW`. |
| `FeedRate` | Avance en mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identité et géométrie de l'outil. Le rayon d'angle n'est inclus que s'il est positif. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | Tr/min ; demandes facultatives de broche `reverse` ; travail facultatif à outil tournant `radial`. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indice de décalage ou ancien mot G, et origine du réglage en mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Limites du brut et rayon de balayage en tournage, en mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Lettres X/Y inversées ; lacet du système de coordonnées pièce en degrés ; mode de rotation `bake` ou `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Demande de liquide de coupe, action de fin de section et nom du réglage suivant pour un changement de réglage. Un liquide de coupe non indiqué signifie l'arrosage ; une action non indiquée signifie continuer. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Hauteurs de la section en mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identité et commentaires ; l'orientation de tour 1–9 définit aussi le point piloté du bec pour les sections de tournage concernées. |
| `command` | Nom de l'événement de mouvement ou de cycle de vie. |
| `Advance`; `From`, `To`; `Tolerance` | Avance de chargement en mm, stations de transfert, tolérance de mesure en mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Côté, rayon en mm, et `control` ou `wear`. |
| `CycleType`, `TappingMode` | Intention du cycle fixe ; FLOATINGTAP devient `TAP` avec `floating`, tandis que TAP utilise `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Hauteurs de retrait et d'entrée du cycle fixe, débourrage en mm, temporisation en secondes, avance ; l'avance d'un ancien cycle fixe peut être null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Avance et Z le plus bas de la chaîne développée ; décalage latéral de l'alésage de finition. Ces valeurs peuvent être null lorsqu'elles ne sont pas disponibles. |
| `LinearMovementIncludeOpts` | `{L:[1]}` pour les plongées. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Point d'arrivée et cotes du cycle fixe de filetage. Les angles sont en degrés, les longueurs en mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Booléens du cycle fixe de filetage. Un PARAM précédent peut aussi nommer ChipBreakDips. |
| `SetWorkOffset` | Destination du résultat du palpeur : **à partir de 0**, 0–5 pour G54–G59 ; -1 n'en définit aucune. Cela diffère de WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Point de déclenchement nominal en mm de la touche du palpeur, avance de palpage en mm/min et indice de mesure (-1 si aucun). La protection du palpeur utilise aussi Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Recul incrémental en mm lors du retrait du palpeur. Son point EXPECT met à jour la position dans le moteur. |
| `Axes` | Tableau des résultats du palpeur, composé d'éléments `{Axis, Expected, Measures}` : lettre de l'axe, coordonnée attendue en mm et indices de mesure. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Saignée en mm ; `control`/`computer` ; hauteurs en mm et temporisation en secondes, facultatives ; `auto`/`stated` ; sens inversé. Effacé à ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Identifiant du contour de la torche, `outer`/`inner`/`open`, contour parent facultatif et facteur d'avance. |
| `EdmCondition`, `WireSide` | Identifiant de la condition du fil et commentaire `die`/`punch`. Les déplacements du fil décrivent la trajectoire du centre du fil. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Condition d'enfonçage, prise d'électrode en mm, type et rayon d'orbite. Le post-processeur d'enfonçage actuel refuse une orbite. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Conicité en degrés, décalages du guide supérieur en mm ou description de l'appariement 4 axes. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Conicité programmée par mot d'angle : `angle`, `mitre`/`cone`, Z du plan programmé, angle signé. Ces valeurs remplacent U/V le cas échéant. |

## Variables globales et fonctions auxiliaires du prélude

`currentPosition` est la position `{X,Y,Z}` avant l'enregistrement de mouvement en cours. `program` contient `{number, numbered, comment}` ; `programNumber` est ce même numéro. Le numéro par défaut est 1 ; le commentaire par défaut est vide. `programTools` est un tableau d'éléments `{number, name, diameter, kind}` pour les en-têtes. `postOptions` contient les choix de l'hôte et les options déclarées, avec leurs valeurs résolues. Utilisez `postOptions.Units` (`mm` par défaut) pour l'unité du programme. Pour une sortie en pouces, divisez les longueurs et les avances par 25.4 et écrivez le mode d'unité avant tout mouvement. `machine.units` décrit les unités propres au fichier machine.

`machine` fournit le nom et le modèle, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` et `safeRetractZ`. Le type de machine et les données d'électroérosion sont inclus le cas échéant. Une hauteur de retrait inconnue vaut null. Ne supposez jamais que le Z0 machine est sûr. La sortie RTCP exige que la machine la prenne en charge géométriquement.

| Fonction auxiliaire | Comportement |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Ajoute à une ligne en attente. writeWord ignore null, undefined et les chaînes vides. |
| `writeln(s)` | Ajoute, puis écrit dans la sortie la ligne en attente si elle n'est pas vide. |
| `writeBlock(...parts)` | Écrit dans la sortie la ligne en attente, réunit les parties non vides en les séparant par des espaces et émet un bloc. |
| `writeAddress(letter, value, dp)` | Ajoute une lettre et un nombre formaté ; ignore les valeurs null/undefined. N'ajoute pas d'espace. |
| `writeComment(s)` | Émet des parenthèses ; remplace par des espaces les parenthèses et les caractères de contrôle contenus dans le texte. |
| `writeBlankLine()`; `linesWritten()` | Émet une ligne vide ; écrit dans la sortie la ligne en attente et renvoie le nombre de lignes de sortie. |
| `getProperty(k)`; `setProperty(k,v)` | Lit ou modifie l'objet des propriétés actuelles. |
| `message(s)` | Ajoute un avertissement. N'émet aucun texte CN et bloque l'écriture par l'application. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Décimales fixes, zéros de fin supprimés ; 3 décimales par défaut. Les nombres non valides deviennent `"0"` ; validez-les d'abord. Ces fonctions ne convertissent pas les unités. |
| `formatFeed(v)` | Arrondit à un entier une avance finie et positive ; les valeurs non valides, négatives ou nulles deviennent `"0"`. |
| `setLanguageVersion(v)` | Accepté et ignoré. |
| `explain(...words)` | Commentaire d'explication, ou texte vide quand Explain est désactivé. Accepte aussi un seul tableau. Le post-processeur doit l'ajouter à la sortie. |
| `rotaryRate(letter)` | Limite d'avance de l'axe rotatif de la machine ou, à défaut, limite d'avance rapide, en degrés/min ; 0 si elle n'est pas indiquée. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Plafonne l'avance à partir de la longueur linéaire en mm et de paires `[degrees, degrees/min]`. Le mode est `composite` ou `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Renvoie `{feed,capped}` ou `{refuse:text}` pour la géométrie postée. prev contient les angles précédents ; step et origin décrivent l'arrondi de sortie. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Relit l'avance arrondie en mm/min ; produit un mot F plafonné et arrondi avec prudence, ou un texte vide sous le minimum utilisable. |

Le moteur gère lui-même le tampon de sortie `OUT`, la ligne en attente `LINE` et le tableau des avertissements `MESSAGES`. Utilisez les fonctions auxiliaires au lieu de modifier directement ces tampons. La fonction `onComment` par défaut reproduit le texte. Les hooks de pièce par défaut écrivent des commentaires ; la fonction `onProbe` par défaut écrit la tolérance en commentaire. Ces comportements par défaut ne mettent en œuvre ni ameneur, ni transfert entre postes, ni protocole de mesure.

Ne dépendez ni de l'heure ni du hasard. Des entrées identiques doivent produire des sorties identiques. Les hooks disposent de budgets limités pour les boucles, la récursion, la pile et la sortie. Le dépassement d'une limite est une erreur, et non une autorisation de publier un programme partiel.

## Refus : cause et correction

L'application vérifie le document avant d'exécuter un post-processeur. Elle rejette aussi tout avertissement du moteur. En cas de refus, elle laisse inchangé un fichier de sortie existant. L'outil autonome traite les avertissements différemment, comme décrit plus bas. Les messages peuvent contenir le nom de l'opération, du réglage, de la machine ou du post-processeur avant le texte figurant dans cette table. Lisez ces noms pour trouver le paramètre concerné.

| Texte du message ou mots distinctifs | Cause et correction |
|---|---|
| `no operations to post` / `every operation is suppressed` | Créez une opération ou incluez-en une dans le programme. |
| `fix the tool before posting` | Outil manquant ou inadapté. Sélectionnez un outil valide avant la génération. |
| `no toolpath yet - generate it first` | Générez l'opération nommée. |
| `inputs moved since generation - regenerate before posting` | Une donnée d'entrée a changé. Régénérez l'opération et vérifiez-la. |
| `post blocked -` suivi de problèmes de vérification | Corrigez le problème nommé : entaille dans la pièce, collision, limite, porte-pièce, revue ou réglage. Voir [Comprendre un refus](@/guide/reference/refusals.md). |
| Incompatibilité entre type de machine et post-processeur ; `serves` | Sélectionnez un post-processeur pour le type réel de la machine. Un post-processeur personnalisé doit indiquer les types qu'il prend en charge. |
| Unité du programme / `programUnits` | Sélectionnez une unité de programme prise en charge ou un post-processeur testé pour cette unité. |
| `EndUnits` / `endUnits` | Supprimez le changement d'unité de fin demandé ou utilisez un post-processeur qui le prend en charge. |
| `Explain G-code is on` | Désactivez Explain ou mettez en œuvre une forme de commentaire prise en charge. Corrigez un commentMax ou une table d'explications non valide. |
| `does not declare coolantModes` | Utilisez Flood ou un post-processeur qui lit le liquide de coupe demandé. Un code machine manquant pour le liquide de coupe doit aussi être corrigé. |
| `does not declare afterModes` | Utilisez Continue, sélectionnez un mode Between setups adapté ou utilisez un post-processeur qui écrit l'arrêt ou le retour à l'origine exigé. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` ou `millSpindleReverse` | Le post-processeur ne peut pas exprimer le comportement demandé pour la broche ou le filetage. Sélectionnez un post-processeur testé qui le prend en charge ; n'ajoutez pas seulement un indicateur. |
| `floatingTapping is not declared` / décalage ou capacité d'alésage fin | Utilisez un post-processeur qui prend en charge ce cycle fixe. Pour l'alésage fin, vérifiez le décalage latéral généré. Le post-processeur Fanuc écrit `G76` avec `Q` uniquement lorsque le fichier machine indique `spindle.orientation: true` et `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` ou `-Y`, selon le réglage du paramètre No. 5101 de la commande) et que le décalage de l'opération suit cette direction. |
| `does not declare tapChipBreak` | Utilisez le post-processeur Fanuc avec son option **Rigid tap M29 before G84** activée, ou choisissez le cycle fixe de taraudage simple. N'ajoutez pas seulement l'indicateur : la commande doit maintenir la broche et l'avance synchronisées pendant que le taraud ressort. |
| `work offset … is not a work offset number` | Définissez un numéro de décalage entier de 1 à 1000, dans la limite du post-processeur. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Sélectionnez un décalage pris en charge par la commande et le post-processeur, ou utilisez un post-processeur qui le prend en charge. |
| `axisInversion` / `probeAxisInversion` / refus pour axe inversé | Utilisez un post-processeur testé pour la configuration réelle des axes. Corrigez toute définition d'axe machine non prise en charge. |
| `WcsRotation Control` / `wcsRotation` | Utilisez Bake into XY ou une commande et un post-processeur pris en charge. La rotation par la commande ne peut pas être combinée avec des axes inversés. |
| `on a rotated work offset is not supported` | Utilisez un réglage sans rotation pour la fonction nommée : palpage, électroérosion, filetage, outil motorisé, table rotative ou arc hors du plan XY. |
| `does not define onRadiusCompensation` | Utilisez la compensation par l'ordinateur ou mettez en œuvre les hooks de compensation de fraise de la commande, avec des mouvements d'entrée et de sortie sûrs. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` ou `onProbeResult` | Utilisez un post-processeur doté du protocole de palpage protégé requis. Une simple avance n'est pas un substitut sûr. |
| `wireEdm` / `does not serve a sinker EDM` | Sélectionnez le bon post-processeur d'électroérosion et fournissez les données de conditions et de codes de sa machine. |
| Avertissement de torche, d'en-tête ou de contour | Corrigez le flux : un seul en-tête, des identifiants ON/OFF concordants, aucune avance rapide tant que la torche est allumée, et aucune torche allumée à la fin d'une section ou du programme. Mettez en œuvre les deux hooks de la torche. |
| `post blocked - … warning(s)` | Examinez chaque avertissement, y compris les WARN du flux et les appels message du script. Corrigez la cause et relancez le post-traitement. |
| `post engine:` / erreur de script / erreur d'analyse | Corrigez la ligne source, l'enregistrement d'entrée, l'option ou la donnée machine que le message nomme. |
| `post output line limit exceeded` / limite de boucle ou de récursion | Supprimez l'expansion ou la récursion incontrôlée. N'utilisez pas une sortie partielle. |

Les post-processeurs peuvent aussi opposer un refus en raison de limites propres à la commande : vitesse de broche, retrait sûr, dégagement, avance de cycle fixe, prise en charge du taraudage ou condition d'électroérosion. Servez-vous de l'information nommée pour corriger la machine ou l'opération. Conservez le refus tant que le comportement de la commande n'est pas confirmé.

## Exécuter un post-processeur seul

À partir d'une copie de travail du code source, compilez uniquement l'outil autonome :

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Les versions installées permettent d'appeler directement `post` (`post.exe` sous Windows). Ajoutez `--machine path/to/machine.mch` pour fournir les données de la machine. Ajoutez `--option key=value`, répétable, pour les options déclarées ; l'outil valide la clé, le type et la plage. `--units` accepte uniquement `mm` ou `inch`. `--program <n>` définit le numéro de programme du mot O (1 à 99999), et `--comment <text>` le commentaire du programme sur la ligne du mot O. Par exemple, `--option airTest=true` produit un programme Haas d'essai en passe à vide. Les trois chemins positionnels sont toujours, dans l'ordre, le script, le flux d'entrée et le programme de sortie.

Lisez `example.nc`, la liste des avertissements et `trace.txt`. Un bloc de trace nomme l'enregistrement d'entrée et les lignes qu'il a produites. Un enregistrement filtré indique `(no output)` ; les blocs d'en-tête et de fin n'ont pas d'indice d'enregistrement. Les diagnostics JavaScript désignent `user.cps` avec des positions dans le source numérotées à partir de 1.

**Cet outil n'exécute pas le contrôle de vérification du document.** Il écrit la sortie et signale une réussite même lorsque le moteur émet des avertissements. Il y a une exception : lorsque `onCommand` a filtré un enregistrement, l'outil n'écrit aucun programme et signale un échec. `--allow-swallowed` écrit le programme incomplet ; un mouvement absorbé reste quand même au dernier point écrit, et un cycle fixe absorbé commence quand même au trou. Les avertissements vont sur stderr, ou dans `--log` s'il est fourni, également lors de cet échec, et la trace est aussi écrite. Un journal n'est écrit que s'il y a des avertissements ; un ancien journal peut donc être périmé : utilisez de nouveaux chemins à chaque exécution. Les erreurs d'analyse, de script, d'option et de fichier signalent un échec. L'outil écrit le programme, le journal et la trace dans un fichier temporaire à côté de la cible, puis le renomme à la place de la cible. Si une écriture échoue, l'erreur nomme le fichier, et un programme qui se trouvait déjà à ce chemin reste tel quel : aucun programme à moitié écrit n'est laissé sous son nom. N'envoyez pas cette sortie de débogage à une machine comme s'il s'agissait d'un programme vérifié.

## Petit exemple complet

Ce post-processeur produit une trace textuelle, et non du G-code exécutable. Il refuse volontairement les autres types de mouvement afin qu'un enregistrement non pris en charge reste visible. Enregistrez-le sous `example.cps` :

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Enregistrez ceci sous `example.cnc` et exécutez la commande ci-dessus :

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

La sortie se compose exactement de ces quatre lignes, chacune terminée par un saut de ligne :

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
