> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Waar de werkoorsprong ligt, en hoe u die wijzigt

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Elke opspanning heeft één werkoorsprong (coördinatenstelsel). Het is het punt dat het programma X0 Y0 Z0 noemt, en het punt dat u op de machine aanstipt. Als het nulpunt van de machine en de oorsprong van CamCraft niet hetzelfde punt zijn, snijdt het programma op de verkeerde plaats, bijvoorbeeld in de lucht boven het stuk. Controleer het vóór de eerste snede.

## Waar CamCraft zegt dat de oorsprong ligt

- **De pagina van het coördinatenstelsel** (klik op de rij **WCS** van de opspanning in de browser). De regel onder het kopje zegt in woorden waar de oorsprong ligt, bijvoorbeeld `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Het blad van de opspanning** heeft dezelfde woorden op de regel `origin:`, onder de getallen van het coördinatenstelsel.
- **Het beeldvenster** tekent de oorsprong als het assenkruis van het coördinatenstelsel.

De woorden lezen de oorsprong af tegen de materiaalbox, of tegen de grenzen van het model als er geen materiaal is. Links en rechts lopen langs X, voor en achter langs Y (u staat aan de voorkant, op -Y), en onder en boven langs Z. Een oorsprong die niet op een hoek, het midden van een rand of het midden van de box ligt, wordt in plaats daarvan gegeven als afstanden vanaf de linkerzijde, de voorkant en de bovenkant van de box.

De woorden benoemen het materiaal altijd zoals het op de opspantafel zit, gezien vanaf de voorkant van de machine. Dit geldt bij een opspanning waarvan het stuk is uitgelijnd of opnieuw opgespannen (omgeklapt of geroteerd), en bij een geroteerde werkoorsprong: de materiaalbox wordt op de opspantafel geplaatst, en het roteren van de oorsprong verandert de assen van het programma, niet de hoek waarop het nulpunt ligt.

De oorsprong van een nieuwe opspanning ligt op de wereldoorsprong totdat u die plaatst.

## Zo wijzigt u het

Op de pagina van het coördinatenstelsel, ofwel:

- klik op een van de negen **Anchor on** punten (na het kiezen van het Z-niveau ervan), waarmee de oorsprong meteen wordt geplaatst; of
- typ de **X / Y / Z origin** en de hoeken, klik daarna op **Set origin** onderaan de pagina, naast **Close**. De knop is uitgegrijsd zolang niets wat is getypt wacht om te worden toegepast.

Zolang getypte waarden nog niet zijn toegepast, toont de voettekst **Origin not applied**. Het sluiten van de pagina past ze niet toe. De kwartslagen en **Level** worden meteen toegepast.

De keuzelijst voor de nulpuntverschuiving (G54-G59) onder de pagina kiest alleen het woord dat de post schrijft. Die verplaatst de oorsprong niet.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=nl&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=nl&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
