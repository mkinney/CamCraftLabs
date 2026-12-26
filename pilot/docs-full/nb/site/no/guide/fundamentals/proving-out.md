+++
title = "Innkjøring av et program"
description = "Simulering, verifisering og hva avvisningene betyr, tørrkjøring, blokk for blokk og kontroll av første del."
weight = 7
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Prinsippene

Et program er en påstand om at en bane er sikker og fjerner riktig materiale. Bevis det i trinn, der hvert trinn er billigere enn en kollisjon:

1. **Simulate**: simuler snittene i emnet, og sammenlign resultatet med modellen.
2. **Tørrkjøring** på maskinen med spindelen av og verktøyet godt over delen (for eksempel med Z-forskyvningen hevet), mens du følger med på hele banen etter noe uventet.
3. **Kjør blokk for blokk** i de første snittene: én linje om gangen, med overstyringen for matehastighet og hurtiggang skrudd ned, en hånd på stoppknappen, og følg med på gjenstående avstand.
4. **Første del.** Bearbeid én del, mål den, og kjør først deretter hele serien.

Programvaren kontrollerer de opplysningene om modell, emne, verktøy og maskin som den har fått. Den kan ikke se en klemme du har glemt å legge inn, eller en feil verktøylengde.

## Hva CamCraft gjør

- **Simulate** spiller av programmet mot emnet. **Deviate** fargelegger der det er igjen materiale, eller der programmet har skåret inn i delen, og **Frame rest** og **Frame gouge** går til det verste stedet for hver av dem. **Paths** viser de bufrede verktøybanene samlet.
- **Verify** kjøres ved **Post**. Den skriver programmet bare når alle operasjoner er generert og oppdatert, ingen av dem har en blokkerende advarsel, og hele programmet består: ingen overskjæring i delen, ingen bevegelse treffer en fikstur, ingen hurtiggang går gjennom emnet, og ingen bevegelse overskrider en grense som den monterte maskinen angir. Se [Posting](@/guide/check-and-post/posting.md).
- **Hva en avvisning betyr.** Meldingen navngir operasjonen og problemet. En avvisning på grunn av overskjæring betyr at det simulerte skjæreverktøyet har fjernet materiale fra modellen; en avvisning på grunn av en advarsel navngir de flaggede bevegelsene, som er merket i visningsvinduet. Tabellen over vanlige meldinger finnes i [Tolke en avvisning](@/guide/reference/refusals.md) og [Feilsøking](@/guide/reference/troubleshooting.md).
- **Hvorfor avvise i stedet for å advare.** En advarsel i en dialogboks blir klikket bort, og programmet blir postet likevel. Der utdataene kan føre verktøyet inn i delen eller en fikstur, skriver CamCraft ingenting og lar en eventuell eksisterende fil være urørt. Veiledende merknader vises på bearbeidingen uten å holde tilbake postingen. Eksempler er kamkvalitet, søkeavstand for touch-probe, rekkevidden til skjærene, valg av innkjøring og inngrep. Les disse merknadene før du bearbeider; en merknad erstatter ikke kollisjonskontrollene.
- **"Not judged" (ikke vurdert) er ikke "fine" (i orden).** Et søk etter skjult materiale som når beregningsgrensen sin, rapporteres som ikke vurdert og holder tilbake postingen. Det regnes aldri som null gjenværende materiale. Hvis emnesimuleringen av programmet ikke kan fullføres, rapporterer den årsaken. Postingen kan bare fortsette når gjeldende kontroller av bearbeidingene dekker programmet og de andre nødvendige kontrollene er bestått; ellers avvises den. I Envelope-modus kontrolleres et rett snitt med en loddrettstående flat endefres eller torusfres for overskjæring mot modellens volumkropp; ethvert buesnitt eller skråstilt snitt med disse verktøyene blir for sikkerhets skyld avvist som overskjæring. For en 3D Finish Waterline med disse fresene måler Envelope deretter det gjenværende emnet: trinnmerker mellom nivåene vises som en merknad om kammer, og emne i et hjørne som er trangere enn fresen, oppgis (MCP-type `rest_unformed`) og holder tilbake postingen. For alle andre snitt med flat endefres eller torusfres måler ikke Envelope gjenværende emne. Etter at den loddrette geometrikontrollen er fullført, rapporterer den `flat or bull-nose rest unmeasured from move <n>` (MCP-type `rest_unjudged`) og holder tilbake postingen i stedet for å regne gjenværende emne som null. Et buesnitt eller skråstilt snitt som ikke kan vurderes, rapporterer i stedet overskjæring, uten denne advarselen om gjenværende emne. (3D Finish godtar en flat endefres eller torusfres bare i mønsteret Waterline; de andre Envelope-bearbeidingene for fresing krever fortsatt kulefres.)
- **Emne som en kule ikke når.** I en passering med loddrettstående kulefres kan emne være skjult under delens eget materiale – en lukket tverrboring, et undersnitt – slik at kulen ikke kan berøre det i noen stilling ovenfra uten å skjære i delen over. Slikt emne oppgis med dybde og plassering (MCP-type `beyond_reach`) og holder ikke tilbake postingen: det må bearbeides i en annen oppspenning eller med en undersnittfres. I en skråstilt passering forblir dette emnet en del av passeringens gjenværende emne og holder tilbake postingen; på en kulefres med hals slutter rekkevidden ved halsen, så emne under et tak som halsen kunne ha gått inn under, holder også tilbake postingen.
- **Setup sheets** viser for operatøren verktøyene i hver oppspenning i den rekkefølgen de skiftes, med beregnet tid.

En grønn kontroll er ingen garanti. Utfør trinnene ovenfor med tørrkjøring, enkeltblokk og førstedelskontroll på alle nye program.

## Emnesimulering i CamCraft

Disse punktene beskriver hva emnesimuleringen gjør i denne versjonen:

- Når Stock-raden for den aktive oppspenningen er skjult i Browser, står det på linjen under avspillingskontrollene for simuleringen: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Emnet er skjult, så fjerningen av materiale vises ikke. Vis Stock-raden i Browser for å se den.)
- Når programmet har mer enn én oppspenning, viser simuleringen det ubearbeidede emnet. Dette gjelder bare visningen. Avspillingskortet viser "Uncut stock shown (display only)" (ubearbeidet emne vises, kun visning), og linjen over visningen angir hvilket emne bearbeidingene bruker, for eksempel "the operations of Setup2 use what Setup1 leaves behind" (bearbeidingene i den andre oppspenningen bruker det den første etterlater). Innstillingssiden for en slik oppspenning sier det også.
- Feltmotoren skjærer lange passeringer og dype innstikk med et bredt verktøy stykkevis. En kort bevegelse med et bredt verktøy skjærer også. Tidligere avviste feltmotoren bevegelser som kolonnemotoren skar.
- En emneside som er noen få flyttallssteg lengre enn et helt antall celler, får ingen ekstra kolonne, skive eller vurderingscelle.
- En bunn fra et snitt som ligger på samplingsgitteret, blir med marching tetrahedra til et gitternett som danner en gyldig, lukket volumkropp, også når samplene har ørsmå verdier med begge fortegn.
- Kontrollen av lukket gitternett avviser en kant som ligger på fire eller flere fasetter, ikke bare et odde antall. Et slikt gitternett faller tilbake til marching tetrahedra.
- Eksport av emnet skriver gitternettet for et bearbeidet emne som en lukket volumkropp, også der hjørnene ligger tettere enn flyttallspresisjonen i STL-filen. Den sveiser og kontrollerer hjørnene som smelter sammen i filen, før den skriver.
- En vertikal hurtiggang ved fresing som krysser den ferdige delen, blokkeres. Eldre cacher for finbearbeiding må genereres på nytt.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
