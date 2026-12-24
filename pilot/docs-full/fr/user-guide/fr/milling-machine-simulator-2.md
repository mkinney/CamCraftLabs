> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Tester dans Milling Machine Simulator 2

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Le jeu Milling Machine Simulator 2 propose une "Five-axis CNC mill" (fraiseuse CNC à cinq axes) : une fraiseuse horizontale disposée comme une Grob G550. CamCraft a un fichier machine pour elle et génère ses programmes avec le post-processeur Fanuc. Ce guide explique comment post-traiter un programme, comment l'exécuter dans le jeu la première fois et ce qu'il faut vérifier. Ce travail fait l'objet du ticket #7522. Dites-nous-y ce que vous voyez.

CamCraft n'a pas encore été essayé avec le jeu. Considérez chaque programme comme non testé tant que vous n'avez pas exécuté le kit de passes à vide ci-dessous.

## La machine

- **Fichier machine :** `Horizontal 5-axis A/B (G550-style, MMS2)` dans la bibliothèque de machines (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Axes :** la broche est horizontale, suivant Z. X est horizontal, Y est vers le haut. La table est montée sur un bras pivotant (A, autour de X, -45 à +225 deg). La table rotative (B) est portée par le bras et tourne sans limite.
- **À A0 B0, la table est tournée vers le haut.** B tourne alors autour de la ligne verticale (Y). À A90, la face de la table est tournée vers la broche.
- **Courses :** X 510, Y 825, Z 1350 mm (les valeurs que le jeu affiche).
- **Commande :** code G de type Fanuc avec commande du point central de l'outil sur 5 axes (`G43.4`). Le programme indique la pointe de l'outil dans le décalage d'origine, et la commande fait tourner A et B et déplace X, Y et Z pour que la pointe reste sur la trajectoire. Le jeu définit le décalage d'origine à A0 B0.

Les valeurs qui ne sont pas connues sont marquées EXAMPLE dans le fichier machine, ou ne sont pas indiquées (voir « Questions ouvertes »).

## Préparer la tâche d'usinage dans CamCraft

1. **Machine :** sélectionnez `Horizontal 5-axis A/B (G550-style, MMS2)` pour le réglage. Son post-processeur est `Fanuc`.
2. **Option du post-processeur :** dans les options du post-processeur Fanuc (groupe "Behavior"), réglez **Tool offset words** sur **Mounted tool**. Le jeu prend la longueur et le rayon de l'outil monté dans la broche, le post-processeur écrit donc `G43`, `G43.4` et `G41`/`G42` sans mot `H` ni mot `D`. Avec cette option, le post-processeur refuse la compensation de fraise pour l'usure : le jeu applique le rayon complet de l'outil. En ligne de commande : `--option toolOffsetWords=mounted`.
3. **Décalage d'origine (WCS) :** les X, Y et Z du programme doivent être ceux du jeu à A0 B0. Orientez le système de coordonnées pièce (WCS) du réglage de sorte que :
   - l'axe X du système de coordonnées pièce (WCS) suive l'axe X de la machine (de gauche à droite quand vous êtes face à la table) ;
   - l'axe Y du système de coordonnées pièce (WCS) pointe vers le haut, en sortant de la face de la table (pour une pièce modélisée avec Z vers le haut, l'axe Y du WCS est le +Z du modèle) ;
   - l'axe Z du système de coordonnées pièce (WCS) pointe de la pièce vers la broche (horizontal).

   Vérifiez le trièdre du système de coordonnées pièce (WCS) dans la fenêtre graphique avant de post-traiter. La face supérieure d'une pièce est alors atteinte à A90. Une opération 3 axes à A0 B0 coupe la face de la pièce qui est tournée vers la broche.
4. **Origine :** placez l'origine du système de coordonnées pièce (WCS) sur l'axe B (le centre de la table rotative) quand c'est possible, par exemple au centre de la face supérieure du brut. Le contrôle d'indexage propre à CamCraft suppose que les lignes A et B passent par l'origine. La sortie `G43.4` n'en dépend pas : le jeu maintient la pointe par rapport au décalage d'origine que vous définissez.

## Post-traitement

Post-traitez comme d'habitude et enregistrez le programme dans un fichier `.nc`. Le programme :

- commence par `%` et un numéro `O`, et écrit `G21` (mm) ;
- active `G43.4` avant le premier mouvement incliné, et écrit A et B dans les blocs `G00`/`G01` ; l'avance est en mm/min (`G94`) ;
- écrit les angles A et B de la machine (un A positif tourne la face de la table vers la broche, voir « Questions ouvertes ») ;
- laisse B dépasser 360 deg : B prend le chemin le plus court depuis le dernier angle, de sorte qu'une passe qui franchit B 180 continue jusqu'à 190, sans revenir à -170 ;
- entre les opérations, relève Z avec `G91 G28 Z0` et ramène A et B à zéro. Quand B se trouve à 270 ou 360 à ce moment-là, il revient en arrière d'autant, avec Z relevé.

CamCraft refuse de post-traiter les cas suivants, en les nommant :

- un A hors de la plage -45..225 deg ;
- une coupe qui ferait tourner A ou B bien plus que ne change son axe d'outil. Cela se produit près de A90, où B n'a pas de sens : si une trajectoire passe au-dessus de la ligne centrale de la table avec l'outil aligné sur cette ligne, B doit y faire un demi-tour. Divisez la trajectoire ou inclinez l'outil pour l'écarter de la verticale ;
- un cycle fixe incliné (`G81`-`G89` sous `G43.4`).

## Le charger dans le jeu

Copiez le fichier `.nc` dans le dossier où le jeu lit ses programmes, et ouvrez-le sur la fraiseuse cinq axes. Le jeu affiche les blocs sur son écran.

## Le premier test sûr : le kit de passes à vide

Utilisez d'abord les programmes de `docs/tester-kits/horizontal-ab-5axis-mms2/`. Ils maintiennent la pointe à au moins 10 mm d'un cube de 100 mm et ne coupent jamais. Lisez le README de ce dossier pour savoir ce que fait chaque programme.

1. Placez un cube de 100 mm sur la table, centré sur l'axe B. Utilisez un outil de 10 mm de diamètre et de 80 mm de longueur au maximum.
2. À A0 B0, placez G54 au centre de la face supérieure du cube. **Pour la première exécution, réglez G54 Y 100 mm plus haut que la face.** Tout s'exécute alors 100 mm au-dessus du cube.
3. Exécutez `indexed_faces.nc` en mode **single block** avec les **correcteurs d'avance et d'avance rapide réglés bas**, si le jeu en dispose. Observez chaque bloc avant de lancer le suivant.
4. Quand la première exécution est correcte, remettez G54 Y sur la face et exécutez-le de nouveau. Exécutez ensuite `tcp_cone.nc` de la même façon.

## Ce qu'il faut vérifier

- **Le programme se charge.** Dites-nous si le jeu refuse `%`, la ligne `O0001`, `G43 Z200.` sans `H`, ou tout autre bloc. Indiquez la ligne.
- **Sens +A.** Au premier bloc `A90.`, la face de la table doit tourner vers la broche. Si elle tourne à l'opposé, arrêtez : le signe de A dans le fichier machine est faux pour le jeu.
- **Sens +B.** Dans `indexed_faces.nc`, le bloc `B90.` amène vers la broche la face du cube qui était en +X (à A0 B0). Si c'est la face -X qui arrive, le signe de B est faux.
- **Commande du point central de l'outil.** Dans `tcp_cone.nc`, la pointe doit rester en un même point pendant que A et B tournent. Dans `indexed_faces.nc`, les quatre carrés décrits au-dessus de la face supérieure (B0, B90, B180, B-90) doivent se trouver au même endroit du cube.
- **B continue.** B monte jusqu'à 270 sur les côtés et jusqu'à 360 sur le cône. Il ne doit pas revenir en arrière à 180.
- **Aucune collision.** CamCraft a vérifié le corps de l'outil par rapport au cube uniquement. Il ne connaît pas la forme du bras pivotant, de la table ni du carter de broche. Surveillez-les quand A s'incline vers -45 et vers 90.

## Ce que CamCraft ne vérifie pas ici

- `camcraft-sim` ne peut pas lire les programmes contenant des mots A et B, la simulation du brut ne s'exécute donc pas sur eux. Les tests du kit de test vérifient le corps de l'outil par rapport au cube avec leur propre modèle.
- La vérification machine de CamCraft évalue la course de A, la branche articulaire de chaque mouvement, ainsi que X, Y et Z tels que le programme les indique (la pointe dans le décalage d'origine). Elle n'évalue pas les positions des chariots sous `G43.4` : le jeu convertit la pointe en positions des chariots, et CamCraft ne sait pas où se trouvent les centres de rotation. Un programme qui réussit cette vérification peut quand même atteindre une fin de course d'un chariot dans le jeu.

## Questions ouvertes

Répondez-y sur #7522. Chaque réponse modifie le fichier machine, et certaines modifient le programme.

1. Où se trouve la ligne de l'axe A par rapport au point zéro de la machine, et où se trouve le centre de la table B ? À quelle hauteur le dessus de la table se trouve-t-il au-dessus du centre B ?
2. Dans quel sens la table tourne-t-elle pour +A et pour +B ?
3. Quelles sont les vitesses d'avance rapide et l'avance maximale de X, Y, Z (mm/min) et de A et B (deg/min) ?
4. Où le changement d'outil a-t-il lieu ? Où se trouve le Z0 machine : est-ce la position de retrait, à l'écart de la table ?
5. Le jeu refuse-t-il ou ignore-t-il un mot `H` avec `G43`/`G43.4` et un mot `D` avec `G41`/`G42` ?
6. L'affichage de B repart-il à zéro à 360 deg, ou conserve-t-il une valeur sur plusieurs tours (par exemple 720) ?
7. Quelle est la vitesse de broche maximale, et combien y a-t-il d'emplacements d'outils ?
8. Le jeu accepte-t-il `%` et la ligne du numéro `O` au début du programme ?

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
