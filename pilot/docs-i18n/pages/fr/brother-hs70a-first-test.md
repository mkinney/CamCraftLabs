> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Tester le post Brother HS-70A

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Le post `brother-hs-wire.cps` ("Brother HS Wire EDM", post d'électro-érosion à fil) et le fichier machine `brother-hs70a.mch` ("Brother HS-70A") sont écrits d'après les manuels Brother, et non d'après une commande en fonctionnement (#7518). Personne n'a encore exécuté leur sortie sur une HS-70A. Cette page indique au premier testeur comment vérifier le programme en toute sécurité, étape par étape, et ce qu'il faut signaler.

Les sources et la page de chaque fait figurent dans `docs/decisions/7518-brother-hs-wire-post.md`.

## Ce que le post écrit

Un poinçon carré de 20 x 20 mm, posté avec les options par défaut, donne ce programme (le `crates/app/tests/golden/nc/brother-hs-wire/punch.nc` de référence) :

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

Le décalage de 0.165 mm est la condition de l'exemple (fil de 0.25 mm, jeu de 0.04 mm).

- `G92 X Y` signifie « le fil se trouve maintenant sur ce point ». Vous placez le fil à cet endroit avant le départ du cycle (jog, recherche de bord ou centrage sur trou, fil vertical), comme le manuel d'utilisation de la HS-70A le décrit pour le point de départ de l'usinage.
- Le programme s'arrête (`M00`) pour vous laisser enfiler le fil et charger la condition, puis de nouveau pour vous laisser couper le fil et retirer la débouchure.
- Pas de mot `F` : la condition fixe la vitesse de coupe.
- Pas de `G41` / `G42` : le décalage du fil (rayon du fil plus distance d'étincelage) est déjà dans la trajectoire. Réglez la correction de la commande sur zéro, ou n'appelez pas de registre de correction.
- Les arcs sont `G2` / `G3` avec `I J` mesurés depuis le début de l'arc.

## Avant le premier essai

1. Ouvrez l'éditeur de machine sur "Brother HS-70A". Saisissez les courses X, Y, U et V de votre machine. Les manuels ne les donnent pas, donc le fichier n'en contient aucune.
2. Remplacez les conditions d'exemple `1` et `2` : réglez le diamètre du fil et la distance d'étincelage de la condition que vous chargerez sur la commande. Le décalage de trajectoire vaut la moitié du diamètre du fil plus cette distance. Avec les nombres de l'exemple, la dimension de la pièce est fausse.
3. Postez un poinçon carré de 20 x 20 mm (Wire Contour, côté Punch, point de départ à 10 mm à l'extérieur du carré) sur une plaque de rebut plane d'environ 10 mm d'épaisseur.

## Étape 1 - vérifier le programme sur l'écran de la commande (sans mouvement)

1. Chargez le fichier dans la commande (voir les questions ci-dessous pour savoir comment). La clé de protection des données doit être sur OFF pour charger ou modifier un programme.
2. Lisez le programme sur l'écran PROGRAM. Cherchez des alarmes quand la commande le lit. Notez le numéro et le texte de chacune.
3. Activez le verrouillage machine ([M.LCK]) et exécutez le programme en mode MEM. Les axes ne bougent pas. Vérifiez sur l'écran graphique ou de position que :
   - la trajectoire est un carré de 20 x 20, et non de 20 x 20 µm ni 1000 fois trop grand (question du point décimal) ;
   - le point de départ est celui qu'indique le commentaire du programme ;
   - le programme s'arrête à chaque `M00` ;
   - l'exécution se termine à `M02` sans alarme.
4. Désactivez le verrouillage machine.

## Étape 2 - essai à vide, fil non enfilé

1. Relevez Z pour que la buse supérieure soit bien dégagée de la plaque.
2. N'enfilez pas le fil. Gardez la puissance d'usinage ([ELEC]) et l'eau coupées.
3. Placez les guides sur le point de départ.
4. Exécutez le programme en mode MEM avec une avance lente (mode d'essai à vide ou vitesse de table la plus basse). À chaque `M00`, appuyez de nouveau sur [START].
5. Regardez les guides suivre le carré. Arrêtez avec [HOLD] si une buse s'approche d'une bride.

## Étape 3 - couper le carré dans une chute

1. Utilisez une condition douce de votre propre table de conditions (faible puissance).
2. Enfilez le fil au point de départ, fil vertical.
3. Exécutez le programme. Au premier `M00`, chargez la condition, puis appuyez sur [START].
4. Après la coupe, au second `M00`, coupez le fil et retirez la débouchure.
5. Mesurez le carré. Indiquez la dimension mesurée ainsi que le fil, la distance d'étincelage et le décalage utilisés.

## Options du post à essayer si la commande refuse un mot

| Option | Par défaut | À essayer quand |
|---|---|---|
| Format des nombres | Point décimal (`X12.5`) | Le carré est 1000 fois trop petit ou la commande refuse le point : choisissez Entier en µm (`X12500`) |
| Point de départ | `G92 X Y` | La commande refuse `G92` : choisissez Décalage d'origine, réglez le point zéro de travail sur la commande |
| Écrire G21 / G20 | activé | La commande refuse `G21` |
| Écrire la ligne O | activé | La commande refuse la ligne `O` dans un fichier |
| Appel de condition | Arrêt `M00` et une note | Vous confirmez que `G210 U<n>` appelle une condition enregistrée |
| Fin de ligne | LF | Le transfert exige CR LF |

## Questions ouvertes

Merci de répondre à chacune dans l'issue ou la PR, avec le texte de l'alarme s'il y en a un.

1. Le HS-70A lit-il un point décimal (`X12.5`) ou des µm entiers (`X12500`) ?
2. Accepte-t-il `G21` et `G20` ?
3. Accepte-t-il `G92 X Y` ? Sinon, quel code définit le point de départ ?
4. Accepte-t-il `%` et une ligne `O` dans un fichier ?
5. Quel code appelle une condition enregistrée (`G210 U<n>`) ? Ou réglez-vous les conditions uniquement sur l'écran ?
6. Avec AWT : quel code M enfile le fil (M522 ?) et quel code M le coupe ?
7. Quel code active la conicité, et quel mot donne l'angle ? (Le post refuse la conicité tant que ce n'est pas connu.)
8. Votre atelier utilise-t-il `G41` / `G42 H<n>` (la correction de fil de la commande) ?
9. La commande accepte-t-elle `M01` ? (Le post écrit `M00` pour chaque arrêt.)
10. Comment les programmes arrivent-ils sur la commande (Ethernet, RS-232C, disquette, USB) ? Quelle fin de ligne, quelle vitesse en bauds et quelle parité ?
11. Quelles sont les courses X, Y, U, V et Z, et l'angle de conicité maximal ?
12. La fonction de chanfrein/arrondi d'angle est-elle active par défaut ?

Quand le test est terminé, signalez-le avec le formulaire d'issue "Machine support report".

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=fr&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=fr&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
