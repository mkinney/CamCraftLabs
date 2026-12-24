+++
title = "Indkøring af et program"
description = "Simulering, verificering og hvad dens afvisninger betyder, tørkørsel, enkeltblok og kontrol af det første emne."
weight = 7
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Principperne

Et program er en påstand om, at en bane er sikker og fjerner det rigtige materiale. Afprøv det i etaper, der hver især er billigere end et sammenstød:

1. **Simulate** bearbejdningen af råemnet, og sammenlign resultatet med modellen.
2. **Tørkørsel** på maskinen med spindlen slukket og værktøjet godt over maskindelen (for eksempel med hævet Z-forskydning), mens du holder øje med hele banen for alt uventet.
3. **Enkeltblok** ved de første snit: én linje ad gangen, med override for tilspænding og ilgang skruet ned, en hånd på stopknappen og øje med den resterende vandring.
4. **Første emne.** Skær én maskindel, mål den, og kør først derefter serien.

Software kontrollerer de oplysninger om model, råemne, værktøj og maskine, den har fået. Den kan ikke se et spændejern, du har glemt at indtaste, eller en forkert værktøjslængde.

## Hvad CamCraft gør

- **Simulate** afspiller programmet mod råemnet. **Deviate** farver de steder, hvor der er materiale tilbage, eller hvor programmet har skåret ind i maskindelen, og **Frame rest** og **Frame gouge** går til det værste sted for hver af dem. **Paths** viser de cachelagrede værktøjsbaner samlet.
- **Verify** kører ved **Post**. Den skriver kun programmet, når alle operationer er genereret og aktuelle, ingen har en blokerende advarsel, og hele programmet består: ingen overskæring ind i maskindelen, ingen bevægelse rammer en emneholder, ingen ilgang går gennem råemnet, og ingen bevægelse overskrider en grænse, som den monterede maskine angiver. Se [Postprocessering](@/guide/check-and-post/posting.md).
- **Hvad en afvisning betyder.** Meddelelsen nævner operationen og problemet. En afvisning på grund af overskæring betyder, at den simulerede fræser har fjernet materiale fra modellen; en afvisning på grund af en advarsel nævner de markerede bevægelser, som er fremhævet i visningsvinduet. Tabellen over almindelige meddelelser findes i [Sådan læses en afvisning](@/guide/reference/refusals.md) og [Fejlfinding](@/guide/reference/troubleshooting.md).
- **Hvorfor afvise i stedet for at advare.** En advarsel i en dialogboks bliver klikket væk, og programmet bliver postet alligevel. Hvor outputtet kan føre værktøjet ind i maskindelen eller en emneholder, skriver CamCraft intet og lader en eventuel eksisterende fil være urørt. Vejledende bemærkninger vises på operationen uden at holde postningen tilbage. Eksempler er kamkvalitet, sondens søgeafstand, spornes rækkevidde, valg af indkørsel og indgreb. Læs disse bemærkninger, før du skærer; en bemærkning erstatter ikke kollisionskontrollerne.
- **"Not judged" (ikke vurderet) er ikke det samme som "fine" (i orden).** En scanning efter skjult materiale, der rammer sit budget, rapporteres som ikke vurderet og holder postningen tilbage. Den tæller aldrig som nul resterende materiale. Hvis programmets råemnesimulering ikke kan gennemføres, rapporterer den årsagen. Postningen kan kun fortsætte, når aktuelle kontroller af operationerne dækker programmet, og de øvrige krævede kontroller bestås; ellers afvises den. I Envelope-tilstand kontrolleres et lige snit med en opretstående (ikke vippet) flad skaftfræser eller bull-nose for overskæringer mod den massive model; ethvert buesnit eller vippet snit med disse værktøjer afvises for en sikkerheds skyld som en overskæring. For en 3D Finish Waterline med disse fræsere måler Envelope derefter det resterende materiale: trinmærker mellem niveauerne vises som en bemærkning om kamme, og materiale i et hjørne, der er snævrere end fræseren, navngives (MCP-type `rest_unformed`) og holder postningen tilbage. For ethvert andet snit med en flad fræser eller bull-nose måler Envelope ikke det resterende materiale. Når geometrikontrollen for det opretstående værktøj er gennemført, rapporterer den `flat or bull-nose rest unmeasured from move <n>` (MCP-type `rest_unjudged`) og holder postningen tilbage i stedet for at regne det resterende materiale som nul. Et buesnit eller vippet snit, der ikke kan vurderes, rapporterer i stedet en overskæring uden denne restadvarsel. (3D Finish accepterer en flad skaftfræser eller bull-nose udelukkende i sit Waterline-mønster; de øvrige Envelope-operationer til fræsning kræver stadig kuglefræsere.)
- **Materiale, som en kugle ikke kan nå.** I et gennemløb med en opretstående (ikke vippet) kuglefræser gælder følgende for materiale, der er skjult under maskindelens eget materiale – en lukket tværboring, et modslip – og som kuglen ikke kan berøre i nogen position ovenfra uden at skære i maskindelen over det: Det navngives med sin dybde og placering (MCP-type `beyond_reach`) og holder ikke postningen tilbage: en anden opspænding eller en modslipsfræser skal fjerne det. I et vippet gennemløb forbliver dette materiale gennemløbets resterende materiale og holder postningen tilbage; på en kuglefræser med hals slutter rækkevidden ved halsen, så materiale under et overhæng, som halsen kunne passere under, holder også postningen tilbage.
- **Setup sheets** viser hver opspændings værktøjer i skifterækkefølge med anslået tid til operatøren.

En grøn kontrol er ingen garanti. Udfør ovenstående trin med tørkørsel, enkeltblok og første emne på ethvert nyt program.

## Råemnesimulering i CamCraft

Disse punkter beskriver, hvad råemnesimuleringen gør i denne udgivelse:

- Når rækken Stock for den aktive opspænding er skjult i Browser, står der på linjen under simuleringens afspilningskontroller: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Råemnet er skjult, så fjernelsen af materiale vises ikke. Vis rækken Stock i Browser for at se den.)
- Når programmet har mere end én opspænding, viser simuleringen det ubearbejdede råemne. Det er kun til visning. På afspilningskortet står der "Uncut stock shown (display only)" (ubearbejdet råemne vist, kun til visning), og linjen over visningen nævner det råemne, som operationerne bruger, for eksempel "the operations of Setup2 use what Setup1 leaves behind" (operationerne i den senere opspænding bruger det, som den tidligere efterlader). Indstillingssiden for en sådan opspænding siger det også.
- Field-motoren udfører lange snit og dybe indstikninger med et bredt værktøj i stykker. En kort bevægelse med et bredt værktøj skærer også. Før afviste field-motoren bevægelser, som column-motoren skar.
- En råemneside, der er nogle få flydende-tal-trin længere end et helt antal celler, får ingen ekstra søjle, skive eller vurderingscelle.
- En bund skabt af et snit, som ligger på samplinggitteret, bliver med marching tetrahedra til et gitter, der danner et gyldigt lukket massivt legeme, også når dens samples aflæser meget små værdier med begge fortegn.
- Kontrollen af lukkede gitre afviser en kant på fire eller flere facetter, ikke kun ved et ulige antal. Et sådant gitter falder tilbage til marching tetrahedra.
- Eksport af råemnet skriver et bearbejdet råemnegitter som et lukket massivt legeme, også hvor dets hjørner ligger tættere end STL-filens flydende-tal-præcision. Den sammensmelter og kontrollerer de hjørner, der falder sammen i filen, før den skriver.
- En lodret ilgang ved fræsning, der krydser den færdige maskindel, blokeres. Ældre finish-cacher skal genereres igen.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
