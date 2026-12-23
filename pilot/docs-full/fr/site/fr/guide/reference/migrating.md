+++
title = "Venir d'un autre système de FAO"
description = "Ce que vous pouvez reprendre dans CamCraft depuis votre système de FAO actuel, comment le faire et ce que vous devez refaire."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

CamCraft lit ses propres formats et des formats neutres. Il ne lit pas les fichiers de tableau d'outils, les fichiers de projet ni les post-processeurs d'un autre système de FAO, et rien ici ne le lui demande. Vous transférez une pièce et une liste d'outils dans des formats simples, et vous recréez le reste. Cette page détaille la démarche, en commençant par les outils.

## Mise à niveau vers 0.26.0

CamCraft 0.26.0 enregistre les projets au format **78**. Il ouvre les anciens projets pris en charge et les convertit au chargement. Les versions plus anciennes, y compris 0.25.0, refusent un projet enregistré par 0.26.0. Conservez une copie plus ancienne si une autre personne a encore besoin d'une version plus ancienne. Ce changement de format inclut la signification de la largeur de corde pour l'ébavurage, l'ordre de création des réglages et les réservations d'outils enregistrées.

Générez à nouveau chaque opération **part-off** avant de post-traiter un ancien projet. La saignée de tronçonnage se trouve désormais entièrement du côté de la barre par rapport au plan de tronçonnage ; une trajectoire mise en cache auparavant ne peut pas être post-traitée tant qu'elle n'a pas été régénérée.

Des versions ultérieures ont de nouveau modifié le format de projet. Les notes de version énumèrent chaque changement, et une version plus ancienne de CamCraft refuse un projet plus récent.

Pour un fichier **STEP** sans unité de longueur, l'application de bureau demande si le modèle a été dessiné en **millimètres** ou en **pouces**. Choisissez l'unité voulue ; avec Cancel, rien n'est importé. CamCraft ne suppose plus que l'unité est le millimètre. Les importations par MCP et par script doivent indiquer `units` (`"mm"` ou `"in"`). Consultez [Unités et coordonnées](@/guide/reference/units-and-coordinates.md#imported-models) pour les règles d'unités existantes et les limites applicables aux porte-outils et aux montages.

## Outils

La marche à suivre est la suivante : exportez la liste d'outils de votre système de FAO actuel dans un format neutre (la plupart des systèmes peuvent écrire une liste d'outils en CSV ou sous forme de feuille de calcul), faites correspondre ses colonnes aux champs d'outil de CamCraft, écrivez un fichier de tableau d'outils CamCraft, puis importez-le.

Une table d'outils Tormach PathPilot (`.csv`) ou une table Hurco WinMax (`.TCM`) ne nécessite aucun fichier de ce type : CamCraft l'importe directement. Consultez [Tables d'outils des machines](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Le fichier de tableau d'outils

Un tableau d'outils est un fichier JSON au format `camcraft-tools` propre à CamCraft, version 1. L'application propose l'extension `.camtools` ; un nom en `.json` convient aussi. Il se présente ainsi :

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` doit être exactement tel qu'indiqué. `version` vaut 1 pour cette forme simple ; CamCraft lit les versions 1 à 11 (un outil avec un `max_chip_load` indiqué fait passer le fichier en version 11). `units` est facultatif et, s'il est présent, doit valoir `"mm"` : toutes les longueurs du fichier sont en millimètres, quelles que soient les unités affichées par l'application. Si vos fiches d'outils sont en pouces, convertissez-les en millimètres avant d'écrire le fichier.
- Chaque outil doit avoir un `name` non vide et unique. Un nom répété, une définition manquante ou une définition qui échoue au contrôle de cohérence de CamCraft entraîne le refus de tout le fichier, et le message nomme l'élément en cause ; rien n'est importé à moitié.
- Une simple liste d'objets `{name, definition}` sans la structure englobante est également acceptée.

La `definition` d'un outil contient les champs suivants. Chaque champ est obligatoire sauf s'il est indiqué comme facultatif ; mettez `0` lorsqu'un champ ne s'applique pas au type d'outil :

| Champ | Signification |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, les types de tournage `turning`, `groove`, `thread` et `form`, et d'autres encore ; pour un type qui ne figure pas ici, copiez le mot depuis l'exportation d'un outil de ce type (voir ci-dessous). |
| `diameter` | Diamètre de coupe, en mm. Doit être supérieur à 0 et au plus égal à 500. |
| `corner_r` | Rayon d'angle, en mm. `0` pour une fraise à queue à bout plat ; au plus la moitié du diamètre. |
| `tip_angle` | Angle de pointe (angle inclus) en degrés, lu par les forets (par exemple `118`). Facultatif, vaut `0` par défaut. |
| `pitch` | Pas du filetage en mm par tour, lu par les tarauds. Facultatif, vaut `0` par défaut. |
| `flute_len` | Longueur des goujures de coupe, en mm. |
| `shank_d`, `shank_len` | Diamètre et longueur de la queue, en mm. |
| `holder_d`, `holder_len` | Diamètre et longueur du cylindre du porte-outil, en mm : le corps simple du porte-outil utilisé par les contrôles de collision. |
| `material_group` | Libellé textuel du matériau auquel correspondent les vitesses conseillées. |
| `rpm`, `feed` | Vitesse de broche (rpm) et avance (mm/min) conseillées. |

Les champs facultatifs comprennent `flutes` (le nombre d'arêtes de coupe, lu par la suggestion d'avance par dent) et `number` (le numéro d'outil dans la commande ; sans lui, le post-processeur attribue à l'outil sa position dans la liste comme numéro).

Le moyen le plus rapide de voir tous les champs d'un type dont vous avez besoin est d'ajouter un outil de ce type dans l'application, de lancer **Export library...** sur la page **Tool library** et d'ouvrir le fichier ; l'exportation est un JSON indenté que vous pouvez lire et modifier à la main.

### Un exemple détaillé : du CSV vers `camcraft-tools`

Supposons que l'exportation de votre liste d'outils se présente ainsi (longueurs en mm ; les noms des colonnes sont ceux qu'écrit votre système, vous ne faites leur correspondance qu'une fois) :

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Le fichier CamCraft correspondant contient les trois mêmes outils :

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Notez les choix que la conversion a dû faire. La colonne `stick_out` est devenue `shank_len` ; les dimensions du porte-outil ne figurent pas dans le CSV, donc le script met un cylindre de porte-outil par défaut (ici 40 mm sur 50 mm) que vous remplacez ensuite par vos porte-outils réels ; `tip_angle` est l'angle de pointe d'un foret, que le CSV ne contenait pas, donc le script indique 118 degrés. Vérifiez chacun de ces points avec votre fiche d'outils.

Un court script effectue la conversion. Il s'agit de Python 3, sans paquet supplémentaire :

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Exécutez-le avec `python convert.py tools.csv shop.camtools`. Si votre fiche d'outils est en pouces, multipliez dans le script les longueurs par 25.4 et les avances (en pouces par minute) par 25.4. Vérifiez le résultat du script en l'important : CamCraft refuse un fichier qu'il ne comprend pas et nomme l'outil et le champ en cause.

### Importer le tableau d'outils

Sur la page **Tool library**, choisissez **Import library...** et sélectionnez le fichier. À côté du bouton, un choix de mode indique que faire des noms que le document contient déjà :

- **Add (rename duplicates)** : n'écrase jamais rien. Un outil identique à un outil que vous avez déjà est ignoré ; un outil de même nom mais différent est ajouté sous un nouveau nom tel que `Name (2)`.
- **Update same-named** : un outil de même nom reçoit sur place la définition du fichier et conserve son numéro d'outil, de sorte que les opérations qui l'utilisent restent liées à lui et apparaissent comme périmées jusqu'à ce que vous les régénériez. Les noms absents du document sont ajoutés.
- **Replace library** : le fichier devient l'ensemble complet des outils du document. Les outils absents du fichier sont supprimés ; si une opération utilise l'un d'eux, toute l'importation est refusée et rien ne change.

L'importation indique ce qu'elle a fait (ajoutés, renommés, ignorés, mis à jour et, pour Replace, supprimés), et chaque importation constitue une seule étape d'annulation. La même importation est disponible depuis un script avec `cam.importTools(path, "add" | "update" | "replace")`, et `cam.exportTools(path)` réécrit les outils du document dans un fichier de tableau d'outils, ce qui constitue aussi une sauvegarde pratique. Exécutez un script avec `camcraft-cli script` ; les commandes sont listées dans `assets/scripts/cam.d.ts`.

### Porte-outils

Un outil commence avec le simple cylindre de porte-outil défini par `holder_d` et `holder_len`. Un outil peut aussi comporter un profil de porte-outil dessiné ou un modèle de porte-outil placé, que l'on définit dans la section Body de l'éditeur d'outil (**Import body...**). Un fichier de tableau d'outils contient ces corps sous une clé `body` et les importe par défaut (`holders` vaut vrai dans `cam.importTools` ; passez `false` pour les laisser de côté, et le récapitulatif compte alors les porte-outils laissés de côté). Un modèle de porte-outil importé d'un fichier STEP de fournisseur est soumis aux mêmes contrôles d'unités et de placement que ceux décrits dans le [guide des montages de fournisseurs](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Vérifiez avant de couper

Après l'importation, comparez quelques outils avec votre fiche d'outils : diamètre, longueur taillée, porte-à-faux et numéro d'outil. Les numéros d'outil comptent le plus. Un outil sans `number` reçoit du post-processeur sa position dans la liste comme numéro, et CamCraft refuse de post-traiter un programme dans lequel deux outils sortiraient avec le même numéro.

## Modèles

Importez la pièce avec **File > Model**. STEP est le format à privilégier ; les maillages STL et OBJ sont aussi acceptés. Le modèle est stocké en millimètres. Un fichier STEP qui déclare des pouces est lu en pouces et affiché en millimètres ; vérifiez donc une cote connue avec votre plan : si elle est fausse d'un facteur 25.4, corrigez le fichier avant de continuer.

Un modèle STEP est converti en un maillage de triangles. La limite de ce maillage est le budget de facettes STEP, 30 millions de triangles par défaut. Un modèle trop grand pour ce budget est importé sous forme réduite, et CamCraft indique avec quelle précision ses surfaces sont approchées : les contrôles effectués par rapport à ce modèle sont plus stricts, et les opérations sur un modèle trop grossier pour être contrôlé sont refusées au post-traitement. Pour lever ce refus, importez-le de nouveau avec un budget plus grand : réglez **STEP facet budget (next import)** sur la page du modèle avant l'importation, ou transmettez-le depuis un script, `cam.import(path, name, facetBudget)`. Dans les deux cas, les valeurs acceptées vont de 1 000 à 60 000 000.

## Machines et post-processeurs

Dans **Setup**, choisissez la machine et le post-processeur intégrés les plus proches de votre machine ; consultez [Réglages](@/guide/set-up/setups.md) et [Post-traitement](@/guide/check-and-post/posting.md). CamCraft fournit des fichiers machine (`.mch`) pour des fraiseuses génériques, un tour et une machine de fraisage-tournage (un tour avec outils motorisés), ainsi que pour plusieurs machines Tormach et autres, et des post-processeurs (scripts `.cps`) pour Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera et Fanuc Lathe. Pour une machine qui n'en a pas, le guide du contributeur [Intégration d'une machine](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) indique ce qu'un fichier machine consigne et d'où proviennent ses données.

Le post-processeur de votre système actuel n'est pas repris, et il ne faut pas recopier ce qu'il génère. Recréez la machine dans un fichier `.mch` à partir du manuel de votre propre machine, et utilisez ou écrivez un post-processeur CamCraft. Rien n'est importé des fichiers machine ou de post-processeur d'un autre système.

Le premier programme que CamCraft génère pour une machine se valide comme avec tout nouveau post-processeur : lisez le code G, faites un essai à vide avec la broche arrêtée et Z relevé, puis exécutez-le bloc par bloc avant qu'il ne coupe quoi que ce soit. La réussite des contrôles de CamCraft ne certifie pas que votre machine est sûre.

## Concepts

Votre système actuel a ses propres noms pour ces notions ; ceux de CamCraft sont les suivants :

| Notion | Dans CamCraft |
|---|---|
| Une mise en position avec maintien et une orientation de la pièce | Un **réglage**, avec sa propre machine et son propre post-processeur si vous le souhaitez |
| Le système de coordonnées pièce | Le **décalage d'origine** du réglage, défini depuis **Setup > Origin** |
| La matière première | **Stock**, qui peut être repris d'un réglage précédent |
| Une étape d'usinage | Une **operation**, dans la liste du réglage |
| Un outil coupant | Un **tool** dans le tableau d'outils, avec un numéro dans la commande |
| Le générateur de fichiers CN | Un **post-processeur** (`.cps`), exécuté avec les données `.mch` de la machine |

CamCraft refuse le post-traitement lorsqu'il ne peut pas démontrer qu'un programme est sûr au regard du modèle, du brut, des montages et des données machine qu'il connaît. Cela peut sembler plus strict que ce dont vous avez l'habitude ; consultez [Quand CamCraft refuse](@/guide/reference/refusals.md).

## Ce qui n'est pas repris

Les trajectoires d'outil et les programmes CN existants ne sont pas importés. Les opérations sont générées à nouveau dans CamCraft à partir de la pièce, et le programme est à nouveau post-traité. Les avances, les vitesses et chaque paramètre d'opération sont saisis à nouveau ; gardez votre ancienne fiche de réglage à côté de l'écran pendant ce temps. Les machines et les post-processeurs sont recréés comme décrit ci-dessus.

## Liste de contrôle pour un premier travail

1. Installez et vérifiez l'application ([Installation](@/guide/getting-started/install.md), [Premier lancement](@/guide/getting-started/first-run.md)).
2. Importez votre liste d'outils et comparez-la avec votre fiche d'outils.
3. Importez la pièce et vérifiez une cote, y compris son unité.
4. Définissez la machine, le post-processeur, le brut et le décalage d'origine ([Réglages](@/guide/set-up/setups.md)).
5. Ajoutez des opérations et générez-les ; lisez les diagnostics.
6. Post-traitez ([Post-traitement](@/guide/check-and-post/posting.md)). Un refus est un résultat, pas une anomalie : lisez-le ([Refus](@/guide/reference/refusals.md)).
7. Lisez le code G. Faites un essai à vide avec la broche à l'arrêt et Z relevé, puis exécutez bloc par bloc sur la commande avant de couper de la matière.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
