+++
title = "Évacuation des copeaux et fluide de coupe"
description = "Sortir les copeaux des coupes profondes, et les réglages de fluide de coupe que CamCraft écrit."
weight = 5
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Les principes

**Les copeaux doivent quitter la coupe.** Un copeau qui reste dans une poche ou une rainure profonde est coupé une nouvelle fois. Cela échauffe l'arête, marque la surface et peut bloquer l'outil. Le risque augmente avec la profondeur, avec les rainures étroites (où les copeaux n'ont nulle part où aller) et avec les matières collantes.

**Poches et rainures profondes.** Coupez par paliers de profondeur limitée plutôt que sur toute la longueur taillée. Dans une rainure, les copeaux n'ont que le canal de la goujure pour s'échapper : utilisez donc une coupe plus légère, une profondeur de passe plus faible ou un outil avec moins de goujures.

**Perçage avec débourrage.** Dans un trou profond, le foret se rétracte partiellement ou complètement entre les débourrages, afin que les copeaux soient évacués et que le fluide de coupe puisse atteindre la pointe. Un trou dont la profondeur dépasse quelques diamètres en a généralement besoin.

**Air, brouillard ou arrosage.** L'arrosage au fluide de coupe refroidit et chasse les copeaux, et convient à l'acier et aux coupes profondes. Le brouillard est plus léger. Un jet d'air chasse les copeaux et évite le choc thermique d'un fluide de coupe intermittent sur le carbure, un choix courant pour l'aluminium et les plastiques. Le fluide de coupe à travers l'outil arrive à la pointe d'un trou profond.

## Ce que fait CamCraft

- **Perçage avec débourrage.** Le champ **Cycle** de l'opération de perçage au foret propose **Peck** pour briser les copeaux et **Deep peck (full retract)** pour un retrait complet entre les débourrages, à côté des cycles fixes de perçage, de taraudage et d'alésage. **Peck depth** définit l'incrément. **Dwell at bottom** s'applique aux cycles qui le prennent en charge.
- **Stepdown** limite la profondeur par niveau dans les poches et les rainures.
- **Coolant** se choisit pour chaque opération : **Off**, **Flood**, **Mist**, **Air** ou **Through tool**. Le post-processeur active le code propre à la machine pour l'opération. **Air** est un jet d'air qui chasse les copeaux sans liquide. Un choix pour lequel la machine ne déclare aucun code, comme l'air sur une machine dont le fichier ne déclare pas l'air, ou le fluide de coupe à travers l'outil sur une machine qui n'en est pas équipée, bloque le post-traitement, avec un message qui nomme ce choix, au lieu d'être écrit au hasard. Les modes de fluide de coupe sont déclarés par le fichier machine ; voir [Types de machines](@/guide/check-and-post/machines.md). Une machine dont le seul fluide de coupe est l'air démarre les nouvelles opérations sur **Air**.
- **La valeur par défaut vient de la machine.** Une nouvelle opération démarre avec le fluide de coupe que son fichier machine déclare par défaut. Les défonceuses Grbl, grblHAL, TinyG et Sienci AltMill démarrent les nouvelles opérations sur **Off** : la plupart des défonceuses de loisir n'ont pas d'arrosage au fluide de coupe, et leur borne M8 n'est souvent pas câblée ou commande autre chose. Flood et Mist restent proposés pour une défonceuse qui en dispose. Un fichier machine qui ne déclare aucune valeur par défaut démarre les nouvelles opérations sur **Flood**, ou sur son premier fluide de coupe s'il ne déclare pas d'arrosage. Une opération conserve le fluide de coupe qu'elle enregistre ; un document existant est donc post-traité comme avant.
- **Un document conserve sa propre copie de la machine.** Un document enregistré avant l'existence de cette valeur par défaut démarre toujours les nouvelles opérations sur **Flood**. Choisissez à nouveau la machine dans le sélecteur de machine pour obtenir sa valeur par défaut.

CamCraft ne modélise pas les copeaux, il ne peut donc pas vous dire qu'une rainure va se bourrer. Surveillez la première coupe.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
