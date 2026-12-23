> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Opération avec palpeur : où chaque post-processeur conserve le résultat

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

L'opération de palpage touche la pièce avec un palpeur et la mesure. En mode **Bore** et **Boss**, elle mesure le centre de l'élément en X et Y, ainsi que l'erreur de diamètre en X et Y : la largeur mesurée moins le diamètre nominal, dans l'unité du programme (mm ou pouce). Une erreur positive signifie que l'élément est plus grand que le nominal, une erreur négative qu'il est plus petit.

Le programme conserve chaque valeur dans un paramètre de la commande. Le tableau indique les paramètres de chaque post. Pour un alésage ou un bossage, les écarts du centre sont les deux premiers paramètres (X, puis Y), et les erreurs de diamètre sont les deux suivants.

| Post-traitement | Écart du centre X, Y | Erreur de diamètre X, Y | Où lire les valeurs |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Une ligne `DEBUG` pour chaque valeur, sans arrêt |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Une ligne `DEBUG` pour chaque valeur, sans arrêt |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Mesure seule : l'arrêt `#3006` les nomme |
| Haas | `#190`, `#191` | `#192`, `#193` | Mesure seule : l'arrêt `#3006` les nomme |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Mesure seule : l'arrêt `#3006` les nomme |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Mesure seule : l'arrêt `#3006` les nomme |
| Mazak | `#190`, `#191` | `#192`, `#193` | Mesure seule : le commentaire d'arrêt avant `M00` les nomme |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Mesure seule : le `MSG` avant `M0` les nomme |

- Sur le post Haas, le premier paramètre est l'option du post `probeResultVar` (190 lorsqu'elle n'est pas définie). Les erreurs de diamètre suivent les écarts : avec `probeResultVar` à 500, ce sont `#502` et `#503`. Une valeur qui tomberait hors des variables communes (`#100`-`#199`, `#500`-`#999`) ou sur une variable de déclenchement est refusée au moment du post-traitement.
- Les commandes de type Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) et la Siemens 840D n'affichent un message qu'avec un arrêt. Lorsque l'opération définit un décalage d'origine, le programme ne s'arrête pas pour les valeurs : lisez les paramètres sur la page des variables de la commande.
- L'erreur de diamètre est seulement signalée. Elle n'est soumise à aucun test de tolérance, et elle ne modifie ni un décalage d'origine ni une correction d'outil.
- Une rainure ou un rectangle mesuré sur un seul axe n'a qu'un écart et qu'une erreur de diamètre : pour une rainure en Y, ce sont `#190` et `#191`.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
