+++
title = "FAQ"
description = "Des réponses rapides et où trouver de l'aide."
weight = 7
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## CamCraft ne démarre pas sous Windows, ou mon PC se fige. Que dois-je essayer ?

Commencez par le [dépannage Windows](@/guide/reference/windows-troubleshooting.md). Cette page explique les options de moteur graphique, les vérifications à faire pour un PC qui se fige et les éléments à joindre à un signalement de problème. Si CamCraft affiche un message de refus, cherchez-le dans le [Dépannage](@/guide/reference/troubleshooting.md).

## Mon programme post-traité semble incorrect dans un visualiseur de G-code en ligne

Comparez d'abord le programme avec la vue de la trajectoire d'outil dans CamCraft. Si la vue de la trajectoire d'outil semble correcte, vérifiez les paramètres de votre visualiseur avant de signaler un bogue du post-processeur :

- **Mode tour ou diamètre** : désactivez le mode tour/diamètre pour les programmes de fraisage (par exemple, **Diameter Mode (Lathe)** dans NC Viewer divise par deux les valeurs X et déforme les arcs).
- **Unités** : faites correspondre les unités du visualiseur (`mm` ou `inch`) à la sortie de votre post-processeur.
- **Mode de centre d'arc** : faites correspondre `G90.1` (absolu) ou `G91.1` (incrémental) à ce que le post-processeur émet.

Si le programme semble toujours incorrect après la vérification de ces paramètres, joignez à votre rapport de bogue le nom du post-processeur, le fichier du projet et le G-code post-traité.

<a id="support-camcraft"></a>

## Soutenir CamCraft

Soutenez CamCraft via [GitHub Sponsors](https://github.com/sponsors/NeoTech) ou faites un [don sur Ko-fi](https://ko-fi.com/camcraft).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
