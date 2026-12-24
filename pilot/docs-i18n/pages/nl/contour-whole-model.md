> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D-contour op een heel model

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Een **2D Contour** waarbij geen vlakken of randen zijn gekozen, freest rondom het hele stuk. Wanneer het stuk onder Top Z naar buiten groeit (een schouder, een stap, een afschuining), volgt de contour elke lagere, bredere omtrek omlaag tot Bottom Z.

## Een nieuwe omtrek gaat vanaf Top Z in stappen omlaag

De contour kent de omtrek van het ruwmateriaal niet. Hij beschouwt het materiaal buiten het stuk als doorlopend tot Top Z, of tot de bovenkant van het ruwmateriaal wanneer het ruwmateriaal boven Top Z staat. Een omtrek die buiten elke gang uitkomt die eerder is gefreesd, wordt vanaf Top Z omlaag gefreesd, één snijdiepte per keer. De eerste gang van de nieuwe omtrek is nooit begraven op het niveau waar die omtrek verschijnt.

## De dunne strook van een flauwe afschuining

Een omtrek die minder dan 0.05 mm buiten de gangen uitkomt die eerder zijn gefreesd, wordt niet vanaf Top Z in stappen omlaag gebracht. Hij wordt alleen op zijn eigen niveau gefreesd. Die gang neemt ook de dunne strook buiten de eerdere gangen weg, over de volle hoogte vanaf Top Z omlaag tot de gang, in één keer.

Dit gebeurt bij een flauwe afschuining of een lichte lossing: elke diepteband groeit dan met minder dan 0.05 mm. Een gemeten geval: een ronde afschuining die 0.02 mm groeit voor elke mm diepte, met een snijdiepte van 2 mm, laat stroken van 0.04 mm breed achter. De laatste band freest zijn strook 20 mm hoog, vanaf Top Z omlaag tot Bottom Z.

De radiale ingrijping van zo'n gang is onder 0.05 mm, zoals bij een lichte nabewerkingsgang, maar over de hele spaangroeflengte die in het materiaal zit. Als uw gereedschap of materiaal dat niet aankan, gebruik een kleinere snijdiepte, of frees de afschuining met een eigen bewerking.

## Notities die de contour geeft

- "the outline changes between Z a and Z b but has no floor level there" (de omtrek verandert tussen Z a en Z b maar heeft daar geen bodemniveau): een wand tussen twee dieptebanden heeft geen niveau waar het gereedschap vrij van het stuk kan staan. Die wand wordt niet gefreesd. Gebruik een kleinere snijdiepte.
- "the ring at (x, y) has no floor level between Z a and Z b" (de ring bij (x, y) heeft geen bodemniveau tussen Z a en Z b): hetzelfde voor één omtrek van een band die andere omtrekken freest.
- "stock stays near (x, y) between the sweeps of two outlines" (materiaal blijft nabij (x, y) staan tussen de veegbewegingen van twee omtrekken): de contour ruimt het materiaal niet op tussen de gangen rond twee omtrekken.
- "levels below skipped" (niveaus eronder overgeslagen): een omtrek eindigt op massief materiaal van het stuk, en geen latere band freest de niveaus eronder. Waar geen doorsnede van het stuk kan worden bepaald, stopt de contour daar in plaats daarvan met een melding die dit noemt. Een boring die naar onderen smaller wordt, geeft geen dergelijke notitie: de smallere boring wordt in de volgende band gefreesd.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=nl&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=nl&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
