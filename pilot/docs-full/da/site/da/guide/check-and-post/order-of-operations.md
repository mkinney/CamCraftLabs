+++
title = "Operationernes rækkefølge"
description = "Sådan lægger du rækkefølgen for et jobs operationer, og sådan hjælper CamCraft dig med at kontrollere den."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Rækkefølgen i et program er en bearbejdningsmæssig beslutning, og den er en af de vigtigste færdigheder inden for CAM. De samme operationer i en anden rækkefølge kan give hurtigere snit, holde emnet bedre, give en pænere finish eller knække et værktøj. CamCraft poster operationerne i den rækkefølge, browseren viser dem, så den rækkefølge, du vælger, er den rækkefølge, maskinen kører.

## Principper, og hvorfor

- **Planfræsning først.** Planfræsning giver én plan referenceflade og en kendt Z. Hver efterfølgende dybde måles fra en overflade, du har skåret, ikke fra et groft savsnit.
- **Skrubning før sletning.** Skrubning fjerner det meste af materialet og efterlader et jævnt overmål. Sletgennemløbet tager derefter et snit med let, konstant belastning, som holder udbøjningen og værktøjsslidet stabilt og overfladen ensartet.
- **Tunge snit, mens maskindelen er stiv.** Fjern hovedparten af materialet, mens råemnet stadig er en massiv blok. Tynde vægge, høje forstærkningsribber og små fremspring tages til sidst, for når de først står alene, fjedrer de, vibrerer og kan flytte sig under snittet.
- **Store værktøjer først, derefter små værktøjer til det, de har efterladt.** En stor fræser rydder hurtigt, men kan ikke komme ind i snævre hjørner. En mindre fjerner derefter kun det, der er tilbage, så den bruger kun kort tid i indgreb og får mindre slid.
- **Huller i trin.** Anbor eller centrer først, så boret starter præcist, og derefter bor, og så reivning, udboring, gevindskæring med snittap eller gevindfræsning. Om der skal bores før eller efter en lomme på samme sted, afhænger af spånevakueringen og af gennembruddet: bores der først, får lommefræseren et starthul, og bores der bagefter, møder boret en plan bund i stedet for en afbrudt.
- **Affasninger og afgratning til sidst.** Bryd først en kant, når de flader, der danner den, er færdigbearbejdet, ellers efterlader det næste gennemløb en ny grat eller fjerner affasningen.
- **Værktøjsskift over for gruppering efter feature.** Når alle operationer for ét værktøj udføres samlet, spares der værktøjsskift. Når alle operationer for én feature udføres samlet, kan man spare ompositionering, og skrubning og færdigbearbejdning af en feature ligger tæt på hinanden i tid. Ingen af delene vinder altid: foretræk færre skift, medmindre maskindelen flytter sig eller køler af mellem de gennemløb, der skal passe sammen.
- **Gruppér efter opspænding.** Udfør i den første opspænding alt det, som den anden har brug for til at holde og positionere maskindelen: en ren referenceflade, en retvinklet kant, en positioneringsboring. Se [Opspændinger](@/guide/set-up/setups.md).
- **Drejning.** Plandrej enden, skrub udvendigt, slet udvendigt, drej noter, skær gevind, og stik derefter maskindelen af. Udfør indvendigt arbejde (boring med bor og udboring), før maskindelen svækkes af dybe noter eller et langt udhæng.
- **Fleraksebearbejdning.** Gruppér de gennemløb, der har samme vipnings- eller indekseringsvinkel, og ordn indekseringerne, så drejeaksen bevæger sig så lidt som muligt.

Det er vaner, ikke love. En tynd, lang maskindel kan med fordel færdigbearbejdes midt i programmet, så den forbliver stiv, og et blødt materiale behøver måske slet ikke en separat sletbearbejdning. Vælg efter den maskindel, du har foran dig.

## Sådan understøtter CamCraft rækkefølgen

### Ændring af rækkefølgen

Træk en operation i browseren for at flytte den, eller kald MCP-værktøjet `reorder_operation` for at flytte en operation før eller efter en anden operation i samme opspænding. Begge udfører den samme kommando, der kan fortrydes, så én fortrydelse ruller flytningen tilbage. Flytning af en operation til en anden opspænding afvises: operationen hører til én opspænding, så opret den i stedet dér.

Rækkefølgen gemmes sammen med projektet og er den eneste programrækkefølge. Postningen læser den, og det gør simuleringen og restmaterialet også, så det, du ser i browseren, er det, der postes og simuleres. Se [Postning](@/guide/check-and-post/posting.md).

### Senere operationer ser de tidligere

Om selve operationstyperne, se [Operationer](@/guide/operations/_index.md).

CamCraft udfører snittene i råemnet fremad i programrækkefølgen, så en operation ser det materiale, de tidligere operationer har efterladt:

- **3D Pocket** har en indstilling **Rest roughing**: en afsluttende trinrække, der med halvt trin tager snit i det, som niveaugennemløbene har ladet stå.
- Kontrollerne af rækkevidde og værktøjsholder for **Drill** læser den overflade, som opspændingens tidligere operationer efterlader. Boring efter en lomme vurderes i forhold til lommens bund, ikke råemnets oprindelige top.
- En ny opspænding kan tage sit råemne fra det, som den foregående opspænding efterlader, så verifikationen, restbearbejdningen og kontrollerne af emneholderen i den opspænding ser den bearbejdede maskindel. Se [Overførsel af råemnet til næste opspænding](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Derfor kan flytning af én operation ændre, hvad en anden gør. Efter en ændring af rækkefølgen skal du regenerere operationerne efter den og kontrollere resultatet.

### Afvisninger, der afhænger af rækkefølgen

CamCraft afviser hellere end at tage snit med et dårligt program (se [Sådan læser du en afvisning](@/guide/reference/refusals.md)). Nogle afvisninger følger af rækkefølgen, fordi de vurderer værktøjet i forhold til det materiale, der står på det pågældende tidspunkt:

- Et bor, hvis spor ikke når ned til hullets bund, afvises med en meddelelse som "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (værktøjets spor når ... mm - forbi dette går skaftet med tilspænding ind i uskåret materiale (en kollision)). Da kontrollen læser de tidligere operationers råemne, kan afvisningen forsvinde, hvis boret flyttes til efter en lomme, der har sænket overfladen, og den kan komme tilbage, hvis boret flyttes til før lommen.
- Et skaft eller en værktøjsholder, der står frit i luften, fordi en tidligere operation i opspændingen har ryddet materialet dér, afvises ikke. CamCraft efterprøver hver afvisning af et skaft eller en værktøjsholder mod det, de tidligere operationer har ladet stå, ligesom det gør for ilgange og indstikninger. En afvisning står ved magt for en ilgang, en bevægelse med hældning og den første bevægelse i en cyklus, og overalt hvor det tidligere materiale ikke kan læses. En værktøjsholder over materiale, der stadig står, afvises fortsat.
- En snittap vurderes ved gevindets kerne. En snittap med så grov deling, at der ikke bliver en kerne tilbage, afvises med en meddelelse, der nævner den ved navn ("tap leaves no thread core").

Selve rækkefølgen vurderes også. En snittap eller en gevindfræser læses i forhold til det råemne, som programmet forud for den efterlader: et hul, som ingen tidligere operation i opspændingen har åbnet dybt nok, afvises med en meddelelse, der nævner hullet ("the hole at (x, y) is not drilled yet"). Læg rækkefølgen som anboring, bor og derefter gevindfræsning eller snittap, og brug simuleringen til at bekræfte det.

Et gennemgående hul kan munde ud i fri luft under maskindelen. Når boret er gået gennem en flig og ud i et mellemrum, f.eks. mellemrummet mellem de to flige på en gaffel eller luften under et udhæng, må snittappen eller gevindfræseren køre ned i det mellemrum. Kontrollen læser det materiale, som de tidligere operationer faktisk har efterladt over hullet, ikke kun den øverste overflade. Råemne, som intet bor har åbnet, afvises fortsat.

### Simuleringen som kontrol

Gå trinvist gennem **Simulate** i programrækkefølgen før postningen, og brug **Deviate** til at se, hvor der er materiale tilbage, eller hvor programmet har taget snit ind i maskindelen. En forkert rækkefølge viser sig ofte dér først: et værktøj, der skærer i luft, et sletgennemløb, der møder en tyk skulder, et bor, der går ind i uskåret råemne.

## Et gennemregnet eksempel

En lille plade, 80 x 50 x 20 mm, med en lomme, fire gennemgående huller og en affaset yderkant. Et første udkast i den rækkefølge, operationerne blev oprettet:

| # | Operation | Værktøj |
|---|---|---|
| 1 | Affasning af yderkant | 90 graders affasningsfræser |
| 2 | Lomme (slet, fuld dybde) | 6 mm skaftfræser |
| 3 | Bor fire huller | 8 mm bor |
| 4 | Planfræsning af toppen | 50 mm planfræser |
| 5 | Lomme (skrub) | 12 mm skaftfræser |

Efter omrokering med browseren (eller `reorder_operation`):

| # | Operation | Værktøj |
|---|---|---|
| 1 | Planfræsning af toppen | 50 mm planfræser |
| 2 | Lomme (skrub) | 12 mm skaftfræser |
| 3 | Lomme (slet) | 6 mm skaftfræser |
| 4 | Bor fire huller | 8 mm bor |
| 5 | Affasning af yderkant | 90 graders affasningsfræser |

Hvorfor den anden rækkefølge er bedre:

- Planfræsningen flyttes til starten, så alle senere dybder måles fra den top, som snittet har efterladt.
- Lommen deles i først skrub og derefter slet. Den store fræser fjerner hovedparten, og den lille rydder kun op og sletter, i stedet for at den lille fræser gør det hele.
- Hullerne kommer efter lommen, så boret ikke afbrydes af en skrubbet lommevæg, og dets rækkevidde kontrolleres mod den overflade, der nu står.
- Affasningen kommer til sidst, efter at topfladen og de lommekanter, den bryder, er færdigbearbejdet, så intet senere gennemløb efterlader en grat på den.
- De store værktøjer kører først, og den fine færdigbearbejdning kører til sidst.

For at komme fra den første liste til den anden skal du flytte "Planfræsning af toppen" og skrubningen af lommen øverst, derefter sletningen af lommen og boret, og "Affasning af yderkant" til sidst. Simulér derefter, og kontrollér resultatet, før du postprocesserer.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
