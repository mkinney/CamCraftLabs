+++
title = "Værktøjsbanestrategi"
description = "Adaptiv og konventionel skrubning, medløbs- og modløbsfræsning, strategier for færdigbearbejdning og restbearbejdning."
weight = 3
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Principperne

**Konventionel skrubning** rydder en lomme i parallelforskudte ringe eller i et raster. I hjørner, og når en ring lukkes, går værktøjet pludselig i indgreb med mere materiale, så belastningen stiger brat. Tilspænding og dybde skal indstilles efter det værste punkt.

**Adaptiv skrubning (konstant indgreb)** former banen, så værktøjets indgreb overalt holder sig nær en fastsat grænse, med buer i stedet for skarpe sving. Da belastningen er jævn, tillader den et dybere aksialt snit og en højere tilspænding og fordeler sliddet over hele sporlængden.

**Medløbsfræsning kontra modløbsfræsning.** Ved medløbsfræsning roterer værktøjet med tilspændingen i kontaktpunktet: spånen begynder tyk og ender tynd. Det giver normalt en bedre overflade og mindre gnidning og trækker værktøjet ind i snittet, så det kræver en maskine uden slør. Modløbsfræsning begynder tyndt og ender tykt og skubber værktøjet væk. Ved skrubning af en hård glødeskal på overfladen foretrækkes den undertiden. Medløb er det sædvanlige standardvalg.

**Valg af strategi for færdigbearbejdning efter overflade.** Stejle vægge egner sig til gennemløb, der følger konstante Z-niveauer (waterline). Flade og svagt skrånende områder egner sig til gennemløb, der følger overfladen i et raster, fordi afstanden ved waterline-gennemløb vokser, når overfladen bliver fladere. Bunde egner sig til et enkelt plant gennemløb. De fleste 3D-maskindele kræver begge dele: del op efter hældning, så hver strategi bearbejder de overflader, den er god til.

**Restbearbejdning.** Efter et stort værktøj står der materiale tilbage i hjørner og smalle områder. En senere operation med et mindre værktøj kan begrænses til netop de områder i stedet for at bearbejde det hele igen.

## Hvad CamCraft gør

- **Adaptive** er en operationstype (2D). Dens **Method** vælger **Spiral** eller **Trochoidal**, med **Optimal load** og **Stock to leave** på fanen Passes. Metoden Trochoidal tilbyder også **Max engagement**, **Loop width** og **Return** (**Auto**, **Microlift** eller **Retract**). **Forward step** hører til den separate operation Trochoidal Slot. 3D-lommen har også en adaptiv strategi pr. niveau.
- **Climb milling** er et afkrydsningsfelt på fanen Feeds for typerne af fræsning.
- **3D Finish** tilbyder Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph og Flow. **Steep and shallow** deler overfladen op efter hældning, med en indstilling for hver side.
- **Rest roughing** er et afkrydsningsfelt på 3D-lommen: en afsluttende trinrække fræser det, som niveauerne lader stå. På tværs af opspændinger kan råemnet føres videre fra den forrige opspænding, så senere kontroller ser, hvad den tidligere har efterladt.
- Pencil-færdigbearbejdning følger de konkave hjørner, som en større referencekuglefræser lader stå.

Den fulde liste over typer og deres indstillinger findes på siden [Operationer](@/guide/operations/_index.md); deres rækkefølge behandles i [Operationernes rækkefølge](@/guide/check-and-post/order-of-operations.md).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
