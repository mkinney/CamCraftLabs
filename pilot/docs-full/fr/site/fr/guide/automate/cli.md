+++
title = "Ligne de commande"
description = "Traiter des projets et des scripts sans fenêtre, ou envoyer des appels MCP à une fenêtre en cours d'exécution."
weight = 1
aliases = ["guide/cli/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

`camcraft-cli` s'exécute normalement sans interface graphique : les mêmes commandes et le même contrôle avant post-traitement que dans la fenêtre, sans interface utilisateur. Avec `--ui`, il pilote à la place une fenêtre existante. Compilez-le comme indiqué dans [Installation](@/guide/getting-started/install.md) (une version de débogage est `target/debug/camcraft-cli` ; une version de production est `target/release/camcraft-cli`). Les exemples de sortie sans interface graphique ci-dessous ont été exécutés avec la version 0.18.0 compilée à partir de ce dépôt, depuis la racine du dépôt, et la sortie est tronquée là où c'est indiqué. Les lignes de journal (horodatages) sont réduites à leur message.

<a id="open-a-file-in-the-window"></a>

## Ouvrir un fichier dans la fenêtre

Utilisez l'exécutable de bureau `camcraft-ui` pour ouvrir un seul fichier depuis la ligne de commande. Cela démarre une nouvelle fenêtre ; ce fonctionnement est distinct de la connexion `--ui` à une fenêtre existante décrite ci-dessous.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

La fenêtre accepte les fichiers `.stl`, `.obj`, `.step`, `.stp`, les conceptions Solidcraft natives `.sc` et `.solidcraft`, ainsi que les projets (`.cc`, ou un ancien fichier `.camproj`). Un modèle passe par la commande d'importation normale ; un projet passe par la commande d'ouverture normale. La valeur d'une option n'est pas traitée comme un chemin de fichier.

Plusieurs fichiers, une extension inconnue ou un chemin qui n'est pas un fichier sont refusés, et un message les désigne nommément (`open refused: ...`). La fenêtre démarre quand même avec un projet vide. Les fichiers ne sont pas transmis à une fenêtre déjà en cours d'exécution. Sous macOS, passer le chemin au binaire fonctionne ; les événements de fichier de `open -a` ne sont pas pris en charge par ce mode de passage d'argument au démarrage.

`camcraft-ui --read-only job.cc` ouvre le projet en lecture seule. Utilisez cette commande pour un exemple fourni, une tâche d'usinage validée ou une copie de référence dans un dossier partagé. Vous pouvez faire des modifications. Save n'écrase pas le fichier ouvert : cette commande ouvre Save As. Choisissez un autre chemin pour écrire votre propre copie et continuer à la modifier. Le choix du fichier ouvert dans Save As est refusé. La barre de titre indique **(read-only)** jusqu'à ce que vous enregistriez dans un autre fichier. Un fichier de modèle est importé comme d'habitude, car une importation crée un nouveau projet. Un agent obtient le même résultat avec l'outil MCP `open_project` et `read_only: true`.

## Piloter une fenêtre en cours d'exécution

Démarrez d'abord CamCraft. La voie `--ui` envoie les mêmes [outils MCP](@/guide/automate/mcp.md) à cette fenêtre. Chaque appel s'exécute sur le document et l'historique d'annulation propres à la fenêtre : les modifications y apparaissent, et **Ctrl+Z** les annule. Elle ne se rabat jamais sur un document distinct sans interface.

Utilisez ces formes de commande (ce n'est pas une sortie capturée) :

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` liste les identifiants de processus, les versions et les chemins des projets ouverts à partir des fichiers de découverte. Une fenêtre qui a planté peut laisser un fichier périmé. S'il y a plusieurs fenêtres, choisissez-en une avec `--window` et son identifiant de processus ou le chemin du projet ouvert. `call` prend un nom d'outil MCP et un objet JSON facultatif. Elle affiche la réponse de l'outil. `mcp` relie la session MCP stdio d'un agent à la fenêtre ; elle ne démarre pas un autre document. `script` et `process` n'acceptent pas `--ui`.

- Aucune fenêtre en cours d'exécution (ou seulement des fichiers de lien périmés ou non prouvés) : code de sortie 3, rien n'est exécuté.
- Plusieurs fenêtres sans sélection, ou des arguments non valides : code de sortie 2.
- Un appel d'outil refusé : code de sortie 1.
- Une fenêtre occupée par une autre commande : code de sortie 4. Le lien sert un seul client à la fois. Tant qu'une commande active (par exemple un long `generate`) ou une session `--ui mcp` ouverte occupe le lien, une deuxième connexion `call` ou `mcp` attend jusqu'à 5 secondes la négociation de connexion, affiche `is busy with another call (nothing ran)` avec l'identifiant de processus et le projet de la fenêtre (ou `an unsaved document`), et se termine avec le code de sortie 4. Attendez la fin de l'appel actif et réessayez au lieu de redémarrer la fenêtre ou de supprimer les fichiers de lien.
- Un appel réussi : code de sortie 0.

La découverte utilise le dossier de lien local de l'utilisateur actuel. Ne partagez pas ses fichiers : ils contiennent le jeton de connexion. `CAMCRAFT_UI_LINK_DIR` remplace ce dossier. Une fenêtre démarrée avec `CAMCRAFT_UI_LINK=off` n'a pas de lien.

## Aide et version

Utilisez `camcraft-cli help` pour obtenir la liste des commandes, ou ajoutez `--help` à une commande pour lire ses options sans l'exécuter. `camcraft-cli --ui --help` décrit la voie de la fenêtre en cours d'exécution. L'ancienne capture sans interface ci-dessous montre l'écran d'utilisation de la version 0.18.0, et non la liste complète actuelle des commandes.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Générer et post-traiter un projet

`process` charge un projet (`.cc`, ou un ancien `.camproj`), génère ses trajectoires d'outil, exécute les mêmes contrôles que Post et, avec `-o`, écrit le programme CN. Avec `-o`, `--post-option <key=value>` remplace une option du script de post-processeur ; répétez-la pour d'autres options.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Sans `-o`, la commande se contente de générer et de vérifier, sans rien écrire (ici aussi, code de sortie 0).

Choisissez le post-processeur avec `--cps` : un nom intégré (sensible à la casse, tel qu'il figure dans l'erreur ci-dessous) ou le chemin d'un fichier `.cps`.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Exporter une tâche de simulation

Une tâche de simulation réunit ce dont une simulation a besoin pour un réglage : la pièce, le brut, le porte-pièce, les outils et la trajectoire d'outil planifiée de chaque opération. C'est un répertoire `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` désigne le réglage, et est obligatoire quand le projet en compte plusieurs. Le répertoire doit être nouveau ou vide. Les trajectoires d'outil doivent être générées et à jour : `sim-job` ne les génère pas. Codes de sortie : 0 écrit, 1 refusé, 2 erreur d'utilisation.

| Fichier | Contenu |
|---|---|
| `setup.json` | le manifeste, l'origine du décalage d'origine et, pour un parallélépipède ou un cylindre, le brut analytique |
| `tools.json` | les outils des opérations : type, partie coupante, queue et porte-outil, et l'angle de pointe inclus d'un foret (`tip_angle_deg`) |
| `part.stl` | la pièce, orientée comme le réglage la maintient |
| `stock.stl` | le brut, quand ce n'est ni un parallélépipède aligné sur les axes ni un cylindre vertical |
| `workholding/NN.stl` | les montages du réglage et la table de la machine |
| `plan/NN.cl` | la trajectoire du centre de la fraise pour chaque opération, dans l'ordre du programme |

Toutes les longueurs sont en millimètres dans le repère du réglage, y compris les hauteurs Z des trajectoires planifiées. Une coordonnée du programme est une coordonnée du réglage moins l'origine du décalage d'origine.

`sim-job` n'écrit rien et indique la raison quand la tâche d'usinage ne peut pas décrire la réalité : une trajectoire d'outil périmée ou manquante, l'absence de brut ou de pièce, un brut laissé par un réglage précédent, un outil autre qu'une fraise deux tailles, hémisphérique ou torique ou qu'un foret pointu (un foret à pointer, un foret à fond plat, un taraud et les autres outils pour trous sont refusés), une opération de tournage, de tôle, à fil, inclinée ou sur table rotative, un motif post-traité, ou un décalage d'origine tourné ou retourné. Une tâche d'usinage décrit la géométrie et les trajectoires. Elle ne prouve pas que le programme est exempt de collisions.

<a id="run-a-script"></a>

## Exécuter un script

`script` exécute une tâche JavaScript (un fichier `.js` ou `.camscript`) au moyen des verbes `cam` (typés dans `assets/scripts/cam.d.ts` ; `assets/scripts/example-batch.js` en donne une forme exécutable). Toute modification du monde passe par les mêmes commandes annulables que dans la fenêtre. `cam.log` écrit dans le journal, et la réponse du dernier verbe du script est affichée au format JSON sur stdout.

Importer un modèle et un tableau d'outils (`scratch/import.js`) :

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` affiche chaque argument sur sa propre ligne.) `importTools` accepte le mode `"add"`, `"update"` ou `"replace"`, `holders` en option, `format` en option (`"auto"`, `"camtools"`, `"pathpilot"` ou `"hurco"`), et `units` en option (`"mm"` ou `"inch"`). `exportTools` accepte aussi `format` et `units` en option (ou détecte les fichiers PathPilot `.csv` et Hurco `.TCM` d'après l'extension du chemin). Une exportation Hurco `.TCM` refuse un outil dont le porte-outil n'indique aucune longueur d'outil (exportez un tel outil vers `.camtools`). Lisez [Outils et tableaux d'outils](@/guide/set-up/tools.md) avant de remplacer un tableau d'outils. Cette page explique les formats pris en charge, les numéros d'outil et les refus d'importation. Exportez une copie avant un remplacement si vous devez conserver le tableau d'outils actuel.

Générer et post-traiter un projet (`scratch/job.js`) :

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` sans chemin enregistre par-dessus le fichier que `cam.load` a ouvert. La commande refuse, et indique le nom du fichier, quand ce fichier sur le disque a changé après le chargement ou le dernier enregistrement. Par exemple, une deuxième fenêtre CamCraft, un `git pull` ou un collègue dans un dossier partagé l'a écrit. Enregistrez sous un autre chemin, ou remplacez le fichier avec `cam.save(null, { overwrite: true })`.

## Codes de sortie

| Code | Signification | Observé |
|---|---|---|
| 0 | réussite : l'exécution s'est terminée et, pour `process`, la vérification a réussi | toutes les exécutions ci-dessus |
| 1 | refus ou échec : un post-traitement refusé, un fichier manquant, un nom de post-processeur inconnu, une erreur de script | ci-dessous |
| 2 | erreur d'utilisation : commande absente ou inconnue, argument manquant, fichier de script illisible, ou `--ui` avec plusieurs fenêtres et sans `--window` | ci-dessous |
| 3 | `--ui` uniquement : aucune fenêtre en cours d'exécution n'a répondu (ou les fichiers de lien sont périmés ou non prouvés) ; rien n'a été exécuté | voie de la fenêtre en cours d'exécution |
| 4 | `--ui` uniquement : la fenêtre est occupée par un autre appel ; rien n'a été exécuté | voie de la fenêtre en cours d'exécution |

Les refus sont affichés sur stderr, et un post-traitement refusé n'écrit aucun fichier. Quand le contrôle du programme ou un avertissement refuse le post-traitement, stdout reçoit aussi une ligne JSON : `reason` (le texte affiché sur stderr) et `findings`. Chaque constat comporte `op`, `move`, `kind`, `message` et `blocks_post`, tels que l'outil `verify` les donne ; un problème relevé par ce contrôle comporte aussi `gate_kind`. `kind` vaut `null` pour un texte du script de post-processeur. Un refus qui ne comporte qu'un texte, comme ceux ci-dessous, n'affiche pas de JSON.

Avec `-o`, la réponse JSON de `process` contient `post_findings` : les avertissements du post-processeur pour la sortie qui a été écrite, qui ne bloquent rien. Dans un script de tâche, `cam.post` les renvoie dans `findings`, et l'erreur d'un `cam.post` refusé contient aussi `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

La ligne sur l'argument de `script` ci-dessus montre le texte actuel.

Dans un script shell, testez le code, pas le texte : `camcraft-cli process job.cc -o out.nc || exit 1`.

## Installer la compétence d'agent

`camcraft-cli --skill <folder|claude|copilot> install` écrit une compétence d'agent IA qui enseigne cette ligne de commande : les voies, les codes de sortie, des exemples et le texte d'aide complet. `folder` écrit `SKILL.md` dans le dossier que `--dir` désigne ; `claude` écrit `.claude/skills/camcraft-cli/SKILL.md` dans le dossier courant, ou dans le dossier personnel avec `--user` ; `copilot` écrit un fichier `.github/instructions/camcraft-cli.instructions.md`. `--force` remplace un fichier de compétence déjà présent.

L'installation refuse un lien symbolique à l'emplacement du dossier que vous désignez ou n'importe où en dessous, y compris un lien pendant et une jonction Windows, même avec `--force`. Le diagnostic donne le chemin du lien. Un lien symbolique situé au-dessus du dossier désigné est autorisé, comme `/tmp` sous macOS. `--force` remplace toujours un fichier ordinaire.

## Contrôler un programme post-traité avec camcraft-sim

`camcraft-sim` est un programme autonome. `camcraft-sim check` relit un fichier G-code post-traité et l'évalue par rapport au brut, aux outils, au fichier machine et aux montages, sans fenêtre. Son code de sortie est 0 quand chaque contrôle a été exécuté et réussi (cela nécessite `--start`), 1 pour une entrée incorrecte, 2 quand un contrôle a échoué (chaque constat indique sa ligne CN) et 3 quand un contrôle n'a pas été évalué.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` et chaque `--fixture` prennent un parallélépipède `x0,y0,z0,x1,y1,z1` en mm, dans le repère du premier décalage d'origine du programme. `--tools` associe à chaque numéro d'outil son diamètre en mm, avec des mots facultatifs : `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` et `holder=<diameter>x<length>`, par exemple `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Le contrôle de broche met en échec chaque mouvement en avance, en arc ou de cycle fixe qui coupe le brut alors que la broche est arrêtée (aucun `M3` ni `M4` depuis le départ, depuis un `M5` ou depuis un changement d'outil) ; avec `--dialect haas`, un cycle de taraudage `G84` dont la vitesse est supérieure à zéro démarre lui-même la broche, de sorte que ses mouvements font tourner la broche, et la broche est de nouveau arrêtée après le cycle (un `G84` sans mot `S` ou avec `S0`, et un `G74`, comptent toujours comme des coupes avec la broche arrêtée) ; `probe` désigne un palpeur à contact, qui n'enlève pas de brut, et exempte cet outil. Un mouvement avec la broche arrêtée qui passe à une distance de la matière ne dépassant pas environ deux cellules de la grille du brut, sans coupe que cette grille puisse montrer, est signalé comme non évalué. `--wcs G54=x,y,z` donne la position machine d'un décalage d'origine, un pour chaque décalage de G54 à G59. Un contrôle qui a besoin de la position machine d'un décalage qu'aucun `--wcs` ne donne est signalé comme non évalué. Cette position est celle du nez de la broche quand il est au point zéro du décalage : le contrôle ajoute la longueur totale de chaque outil (goujure, queue et porte-outil). Un outil sans `flute=` ou sans `holder=` est signalé comme non évalué sur le modèle de la machine, et sur la fin de course Z quand sa pointe ne dépasse pas la fin de course supérieure. Avec un fichier machine sans modèle URDF, chaque ligne où G28, G30 ou G53 indique un Z est signalée comme non évaluée : le fichier ne donne pas la fin de course du coulisseau Z. `--cell <mm>` définit la cellule de la grille du brut ; sans lui, la cellule est déduite du plus petit outil. `--passive-m 10,11` (ou `M10,M11`) désigne les codes M de la machine qui ne déplacent aucun axe, comme ceux d'une bride de serrage ou d'une porte : chacun est conservé et ne déplace rien. Un code que le module de lecture connaît déjà (M0 à M9, M30, M88, M89), de même que M98 ou M99, est refusé.

**Plongées rectilignes.** Le contrôle `entry` lit chaque avance verticale descendante dans le brut. Il échoue, en indiquant la ligne CN, quand l'outil n'a pas d'arête au centre ou quand le trou est plus profond que la goujure. Déclarez l'outil avec `center-cut` ou `no-center-cut` et avec `flute=` dans `--tools`, par exemple `T1=10:flute=20:no-center-cut` ; un outil `ball` n'a besoin d'aucun mot. Une plongée d'un outil qui ne les déclare pas est signalée comme non évaluée. Il en va de même d'une plongée sur un fond mince, un bord ou une paroi que la grille du brut ne peut pas distinguer du vide, quand l'outil ne pourrait pas la réaliser ; une valeur `--cell` plus petite lit plus finement. Une plongée avec l'axe A indexé, ou après une coupe à une telle position, n'est pas évaluée non plus.

Une avance descendante qui n'est pas verticale n'est lue que dans un seul cas : sa pente dépasse 30 degrés par rapport à l'horizontale, et son outil déclare `no-center-cut` ou aucun des deux mots. Ce n'est pas une rampe pour un tel outil, et ce n'est pas une plongée rectiligne (verticale). Là où elle entre dans la matière, ou en passe trop près pour la grille du brut, elle est signalée comme non évaluée, avec la ligne CN. Une rampe de quelques degrés et une hélice G2 ou G3 ne sont pas lues, et la ligne PASS du contrôle le dit.

Le contrôle doit connaître la position de départ d'une avance suivant Z : X, Y et Z. Il n'en connaît aucune des trois avant le premier mouvement sans `--start`, ni après un mouvement G28, G30 ou G53 dans un décalage d'origine sans `--wcs`. Un axe est de nouveau connu après une ligne G0 ou G1 en G90 qui l'indique, et la position est connue quand les trois le sont. Une avance suivant Z avant cela est signalée comme non évaluée, avec la ligne CN ; donnez `--wcs` et `--start`, ou indiquez X, Y et Z en déplacements rapides avant la plongée. Un palpeur à contact (`probe`) qui avance verticalement dans la matière est aussi signalé comme non évalué, et n'a besoin d'aucun mot `center-cut` ou `flute=`.

### Contrôler par rapport à une tâche de simulation

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Avec `--job`, le brut, les outils, les montages et le décalage d'origine proviennent de la tâche de simulation d'un seul réglage ; `--stock`, `--tools` et `--fixture` sont donc refusés. `--job` accepte aussi le projet `.cc` ou `.camproj` lui-même, avec `--setup` quand le projet a plusieurs réglages : le `camcraft-cli` situé dans le même dossier que `camcraft-sim` écrit la tâche dans un dossier temporaire, qui est supprimé.

Le contrôle refuse un programme qui utilise un autre décalage d'origine que celui de la tâche, ou `G10`, `G52` ou `G92`. Il n'évalue pas ce que la tâche ne décrit pas exactement, et il le dit : un brut donné sous forme de maillage, un outil sans porte-outil complet, et une tâche sans montages ou avec une liste de montages incomplète (une table de la machine sans modèle de montage est une telle liste). Un montage dont le maillage n'est pas fermé est évalué comme sa boîte englobante.

Un foret coupe avec son cône de pointe, à chaque débourrage de son cycle fixe. Un mouvement rapide qui remonte verticalement lit le foret avec ce cône, de sorte que la remontée du foret hors d'un trou se fait sans contact. Tout autre mouvement rapide lit le diamètre entier du foret jusqu'à sa pointe : il peut donc signaler de la matière que la pointe éviterait, par exemple lors d'un retour rapide vers le bas dans un trou percé. Une broche arrêtée qui ne fait que toucher un trou percé n'est pas évaluée. Un outil sans type indiqué dans `tools.json` est évalué comme une fraise deux tailles, hémisphérique ou torique, et une note le nomme.

Le contrôle `entry` s'exécute aussi sur une tâche. Un foret de la tâche coupe au centre. La tâche ne l'indique pas pour un outil d'un autre type ; sa plongée rectiligne dans la matière est donc signalée comme non évaluée.

Un résultat réussi ne signifie **pas** que le programme correspond aux trajectoires d'outil prévues de la tâche, ni qu'il épargne la pièce : ni l'un ni l'autre n'est comparé.

L'ancienne simulation du brut sans interface à partir d'un CLFile est désormais `camcraft-sim cl`. `camcraft-sim cl --help` et `camcraft-sim check --help` affichent les options de chacune des commandes.

**Dialectes.** `--dialect` est l'une des valeurs `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` ou `carvera`, ou bien `--post` le tire d'un post-processeur. Ces règles de lecture ont été ajoutées :

- Un `P` sur `G84` est la temporisation au fond du trou taraudé dans le dialecte FANUC (en millisecondes, l'unité du P de ses cycles fixes), dans le dialecte Tormach et dans le dialecte LinuxCNC (en secondes). La temporisation reste active sur toute la série de trous, comme celle des autres cycles fixes, et un mouvement de taraudage ne change pas. Tous les autres dialectes refusent toujours `P` sur `G84`, en indiquant la ligne. Le nom `linuxcnc` correspondait auparavant au simple lecteur `rs274`. Ainsi, le dialecte LinuxCNC lit le cycle fixe de taraudage que `linuxcnc.cps` écrit, et le dialecte Tormach relit la sortie de taraudage de `tormach.cps`.
- `G97` est lu dans les dialectes LinuxCNC, Tormach et FANUC, où `S` reste en rpm, et il est refusé dans les autres avec un message qui le nomme. `G92.1` est lu dans les dialectes RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG et Carvera, et refusé dans les dialectes FANUC et Haas. Le lecteur contrôle `G92.1` par rapport aux autres mots du groupe 0, ainsi qu'un bloc comportant deux mots de mode de broche. `G96`, `G92`, `G92.2` et `G92.3` sont refusés avec un message qui les nomme. Sur Carvera, les mots d'axe dans un bloc de réinitialisation ne provoquent aucun mouvement, et un bloc de réinitialisation avec un code de mouvement explicite est refusé. Le préambule que le post-processeur LinuxCNC écrit est donc relu en entier.

**Un axe A indexé.** `--indexed-a +X` (ou `-X` pour le sens inversé) indique que la machine a un axe A autour de X passant par Y0 Z0 du décalage d'origine, comme le font les opérations 4e axe de CamCraft. Un mot A seul dans un bloc (G0, G1 ou aucun code de mouvement) fait tourner la pièce et ne déplace aucun point de l'outil ; G91 ajoute à l'indexage. Un nouvel indexage commence une nouvelle section. `--stock` définit le brut à A0. Les mouvements de coupe à un indexage A différent de 0 sont évalués par rapport au brut et à la règle du porte-outil dans le repère de la pièce (un constat indique, par exemple, "part frame, A90" (repère de la pièce)), et par rapport aux courses en X, Y et Z aux valeurs de leurs mots de programme. Les montages et le modèle de machine ne sont pas évalués pour ces mouvements, et une section indexée dont le décalage d'origine diffère en Y ou en Z de celui du brut est signalée comme non évaluée dans la vérification du brut. Est refusé, avec indication de la ligne, un bloc qui comporte un mot A accompagné de X, Y ou Z, d'un mot d'arc, d'un changement d'outil ou d'un mot de plan, d'unités ou de compensation de fraise, un arc ou un cycle fixe à un indexage différent de 0, ou un mot B ou C quel qu'il soit.

**Un modèle de machine URDF.** `--machine <file.mch>` lit le fichier machine. Lorsque ce fichier indique `kinematics.default.urdf`, le modèle de machine est construit à partir du fichier URDF, qui est lu dans le dossier du fichier `.mch`, et ses maillages le sont dans le dossier du fichier URDF. Le chargeur accepte les corps (« links » URDF) de type boîte, cylindre, sphère et maillage STL ou OBJ, convertit les mètres en mm et les radians en degrés, et positionne le modèle d'après la lettre des axes. Un fichier URDF ou un maillage manquant, illisible ou non valide provoque un refus avec le code de sortie 1, sans jamais de repli sur le modèle généré ; un `.mch` sans `urdf` conserve le modèle généré. La détection de collision des éléments de la machine porte sur les corps URDF et évalue chaque mouvement comme un balayage, et un constat indique le premier point de contact. La valeur `travel` du fichier machine reste la limite pour le programme. Un mouvement au-delà d'une butée d'articulation URDF échoue, avec indication de la ligne, en tant que limite mécanique, et rien n'est ramené à la butée. Une limite URDF en désaccord avec le fichier machine donne lieu à une note.

## Serveur pour agents

`camcraft-cli mcp` démarre un serveur Model Context Protocol sur stdio pour un agent d'IA ; `--connect <host:port>` fait le pont vers une fenêtre en cours d'exécution démarrée avec `--mcp-port`. Les exemples ci-dessus ne le couvrent pas.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
