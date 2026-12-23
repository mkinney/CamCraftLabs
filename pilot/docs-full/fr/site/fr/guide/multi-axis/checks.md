+++
title = "Vérifications des travaux multiaxes"
description = "Portée et course, tolérance d'inclinaison, collision de l'outil et du porte-outil, débattement à l'indexage, et ce qui est refusé ou seulement signalé par un avertissement."
weight = 5
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Tout ce qu'une vérification signale comme dangereux bloque le post-traitement. Les vérifications ci-dessous s'exécutent pour les travaux multiaxes. Chacune indique ce qu'elle couvre et ce qu'elle ne couvre pas.

## Vérification machine : portée et course par axe

Avant le post-traitement d'un programme, la vérification machine évalue les mouvements en cache de chaque opération par rapport au fichier de la machine montée, avec une phrase par problème. Pour les mouvements inclinés et rotatifs, elle indique :

- le mouvement incline l'outil, mais la machine ne déclare aucun axe rotatif d'inclinaison ;
- le mouvement commande une lettre d'axe rotatif pour laquelle la machine ne déclare aucun axe ;
- l'angle commandé est hors de la course de cet axe rotatif (la vérification affiche la plage) ;
- un axe rotatif seul autour de X ne peut pas atteindre la pose (portée évaluée d'après l'axe de l'outil) ;
- une rotation C de la broche sur une machine sans axe C, ou hors de sa course.

Si une machine ne déclare aucune course pour un axe, cet axe n'est pas vérifié sur ce point ("the unstated-limit law", la règle de la limite non déclarée). Comparez les valeurs de votre fichier machine avec le manuel de la machine. Si le nombre de problèmes dépasse le plafond du rapport, le reste est compté.

Un refus de course sur une machine AC désigne le mouvement d'origine du programme, pour que vous puissiez le retrouver dans la trajectoire d'outil.

## Tolérance d'inclinaison

Les règles de portée considèrent un outil comme vertical quand son inclinaison par rapport à +Z ne dépasse pas 1e-9 radians (`UPRIGHT_TILT_RAD`). Ainsi, un mouvement incliné seulement par le bruit de calcul en virgule flottante (environ 1e-10 degrés, comme peut en produire un réglage pivoté) est évalué comme vertical et ne déclenche pas de fausse collision du porte-outil. Une inclinaison réelle plus grande que cette valeur suit le traitement de l'outil incliné.

## Collision de la queue, du porte-outil et du montage

Le long des mouvements inclinés, le vérificateur contrôle la queue et le porte-outil de l'outil par rapport au brut non usiné et à la pièce, ainsi que les bandes du montage par rapport à l'outil, à la pose de chaque mouvement. Un contact est signalé comme un choc de la queue (une fois par mouvement). Sur les opérations 5 axes, la fonction Shank avoid écarte la pose d'un tel choc, dans les limites du cône Max tilt, avant qu'il ne soit signalé.

Une opération Rotary Flow sur un axe A en rotation ne reçoit plus un faux refus "spindle housing strikes a fixture" (le carter de broche heurte un montage) quand la pose radiale franchit l'équateur de la ligne A.

## Relecture avec une table rotative qui fait tourner la pièce

Sur une machine dont la table rotative fait tourner la pièce (par exemple une table A), la relecture de la simulation dessine la cinématique réelle. La pièce, le brut et le porte-pièce tournent autour de la ligne d'axe rotatif déclarée. L'outil reste vertical. Les versions antérieures dessinaient l'outil basculant autour de sa propre pointe. Il s'agit seulement d'un changement d'affichage : aucune vérification ne le lit. Le brut tracé que la relecture affiche à la place de la simple boîte du brut tourne aussi avec la pièce. Ainsi, la boîte, la pièce et le tracé du brut après coupe sont dans un même repère, au lieu que le brut reste en place pendant que la pièce tourne.

## Relecture sur une machine à tête inclinable

Sur une machine à tête inclinable où un axe rotatif porte l'autre, le post-processeur écrit, et la vérification de course évalue, les angles articulaires que résout la chaîne d'inclinaison. La relecture de la simulation utilise la même résolution : la bande des axes rotatifs et les durées des segments utilisent les angles articulaires, et l'affichage des commandes de lecture indique ces angles, et non les lettres A et B du flux. Une machine sans chaîne d'inclinaison ne change pas. Il s'agit seulement d'un affichage et d'une estimation du temps ; les mots sortis au post-traitement ne changent pas.

<a id="index-swing"></a>

## Débattement à l'indexage

Avant l'indexage d'une table rotative qui fait tourner la pièce (une table A ou B), le post-processeur rétracte l'outil au Z de sécurité de la machine. Le contrôle préalable au post-traitement vérifie ensuite qu'à cette hauteur la pointe de l'outil dégage, avec une marge de 5 mm, le rayon que balaient autour de la ligne de la table rotative le brut, les pièces et le porte-pièce qui tournent avec elle. Un dégagement insuffisant fait refuser le post-traitement, avec un message qui le nomme.

- Il faut la valeur `nose_to_axis` de la table rotative (la distance entre le nez de la broche et l'axe de rotation de la table au Z de sécurité) dans le fichier machine. Une valeur non déclarée ou non valide entraîne un refus, car le contrôle préalable ne peut pas montrer que la rotation se fait sans contact.
- Il mesure le balayage à partir du pivot du réglage : un point de la ligne de la table rotative (pour deux tables rotatives qui font tourner la pièce, le point où leurs lignes se coupent). Un réglage indique où se trouve l'origine de son système de coordonnées pièce (WCS) par rapport à ce pivot : l'origine WCS moins le pivot, en mm selon les axes du document. `[0, 0, 0]` indique que l'origine est sur le pivot.
  - **Sur la page du réglage.** Cliquez sur la ligne **Machine** du réglage. Sous les lignes de l'axe de la table rotative, **WCS origin from the rotary pivot** affiche `not stated` tant que le réglage ne déclare pas la valeur. Cochez **This setup states its WCS origin from the rotary pivot** : la valeur commence à X 0, Y 0, Z 0 (l'origine sur le pivot), et la page l'indique. Saisissez une autre valeur de X, Y ou Z dans les champs, dans l'unité du document. Chaque modification constitue une étape d'annulation, et décocher la case efface la valeur. Un champ refuse un texte qui n'est pas un nombre fini, ainsi qu'une valeur au-delà de 100000 mm, et indique pourquoi ; la valeur reste inchangée.
  - **Via MCP.** `set_setup_wcs_from_pivot` prend `[x, y, z]`, et `null` efface la valeur. Une coordonnée qui n'est pas finie ou qui dépasse 100000 mm, ainsi qu'un appel qui ne change rien, sont refusés. `get_rotary_stack` relit la valeur sous la forme `stated_wcs_from_pivot`.

  Le contrôle du volume balayé par les éléments qui tournent, par rapport à la face de montage et aux montages fixes (ci-dessous), utilise le même pivot. Le post-processeur refuse un réglage qui ne déclare rien (`rotary pivot not stated`) : une lecture par rapport à l'origine du système de coordonnées pièce peut être trop haute ou trop basse lorsque le point zéro pièce se trouve sur le dessus du brut ou sur une plaque.
- Il évalue un axe de table rotative horizontal (A autour de X, B autour de Y). Un axe vertical (C) conserve toutes les hauteurs. Un axe penché est refusé avec un message qui le nomme.
- Il ne s'applique pas à un axe rotatif qui porte la tête (une tête inclinable).

Le contrôle vérifie aussi le volume balayé par les éléments qui tournent par rapport à la face de montage de la table rotative et aux montages fixes. La valeur `axis_to_table` de la machine déclare la distance entre l'axe de la table rotative et sa face de montage. Une collision entraîne le refus du post-traitement. Une hauteur de face de montage non déclarée, ou des pièces fixes en acier que le contrôle radial ne peut pas évaluer, donnent un résultat "not judged" (non évalué) nommé. Vérifiez vous-même ces dégagements ; "not judged" ne vaut pas validation de sécurité.

## Refus ou simple avertissement

| Condition | Résultat |
|---|---|
| Inclinaison sur une machine sans axe rotatif d'inclinaison | Refusé par le contrôle machine et le post-processeur |
| Angle de l'axe rotatif hors de la course de la machine | Refusé |
| Inclinaison hors des modes indexés ou simultanés pris en charge par le post-processeur sélectionné | Refusé par le post-processeur ; un avertissement comptabilisé bloque le post-traitement |
| Dégagement trop faible pour le pivotement d'indexage, ou `nose_to_axis` non déclaré | Refusé avec un message qui nomme la cause |
| Queue ou porte-outil dans la pièce ou le brut | Avertissement qui bloque le post-traitement |
| Simulation du brut pour un programme avec orientations | "Not judged" (non évalué), nommément : le moteur à colonnes ne peut pas évaluer un outil incliné, aucune validation n'est donc annoncée |
| Volume balayé par les éléments qui tournent, par rapport à une face de montage déclarée ou à un montage fixe que le contrôle peut évaluer | Une collision entraîne le refus du post-traitement ; une géométrie inconnue donne "not judged" (non évalué) |
| Corps de broche déclaré par rapport à la géométrie des montages | Une collision détectée bloque le post-traitement |
| Corps de la broche ou de la machine complète par rapport à la pièce et au brut | Non vérifié par le contrôle entre la broche et les montages |

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
