> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Où se trouve l'origine de travail et comment la changer

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Chaque réglage a une origine de travail (système de coordonnées de travail, WCS). C'est le point que le programme appelle X0 Y0 Z0, et le point que vous palpez sur la machine. Si le point zéro de la machine et l'origine de CamCraft ne sont pas le même point, le programme coupe au mauvais endroit, par exemple dans l'air au-dessus de la pièce. Vérifiez-le avant la première coupe.

## Où CamCraft dit que se trouve l'origine

- **La page WCS** (cliquez sur la ligne **WCS** du réglage dans l'explorateur). La ligne sous le titre dit en mots où se trouve l'origine, par exemple `G54 origin: top of stock, front-left corner - the program's zero point`.
- **La feuille de réglage** a les mêmes mots sur sa ligne `origin:`, sous les numéros du système de coordonnées de travail.
- **La zone de visualisation** dessine l'origine comme le trièdre d'axes du système de coordonnées de travail.

Les mots situent l'origine par rapport à la boîte du brut, ou par rapport aux limites du modèle quand il n'y a pas de brut. Gauche et droite suivent X, avant et arrière suivent Y (vous vous tenez à l'avant, en -Y), et bas et haut suivent Z. Une origine qui n'est ni sur un coin, ni au centre d'une arête, ni au centre de la boîte est donnée à la place en distances depuis le côté gauche, l'avant et le dessus de la boîte.

Les mots nomment toujours le brut tel qu'il repose sur la table de la machine, vu de l'avant de la machine. Cela vaut pour un réglage dont la pièce est alignée ou reprise (retournée ou tournée), et avec une origine de travail tournée : la boîte du brut est placée sur la table, et tourner l'origine change les axes du programme, pas le coin où se trouve le point zéro.

L'origine d'un nouveau réglage est à l'origine du repère global tant que vous ne la placez pas.

## Comment la changer

Sur la page WCS, soit :

- cliquez sur l'un des neuf points **Anchor on** (après avoir choisi son niveau Z), ce qui place l'origine aussitôt ; ou
- saisissez les **X / Y / Z origin** et les angles, puis cliquez sur **Set origin** au pied de la page, à côté de **Close**. Le bouton est grisé tant que rien de ce qui a été saisi n'attend d'être appliqué.

Tant que les valeurs saisies ne sont pas appliquées, le pied de page affiche **Origin not applied**. Fermer la page ne les applique pas. Les quarts de tour et **Level** s'appliquent aussitôt.

La liste déroulante de décalage d'origine (G54-G59) sous la page ne choisit que le mot que le post écrit. Elle ne déplace pas l'origine.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=fr&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=fr&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
