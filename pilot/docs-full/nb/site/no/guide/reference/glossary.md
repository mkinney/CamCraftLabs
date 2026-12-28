+++
title = "Ordliste"
description = "Hva begrepene i CamCraft betyr, med ordene appen bruker, og siden i veiledningen som dekker hvert av dem."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Hver oppføring forklarer hvordan CamCraft bruker begrepet og lenker til siden i veiledningen som dekker det grundig. Begrepene er oppført alfabetisk.

**Adaptive.** En operasjonstype i Milling 2D for fresing som grovbearbeider et område i adaptive passeringer, og også en av strategiene i 3D Pocket (lomme). Se [Operasjoner](@/guide/operations/_index.md).

**Egenskaper.** Masken som en `.cps`-post erklærer i manifestet sitt: 1 for fresing og 2 for dreiing. En post som ikke erklærer noen maske, leses som at den ikke støtter dreiing, slik at CamCraft aldri gjetter hva en dialekt kan. Se [Posting](@/guide/check-and-post/posting.md#post-processors).

**Videreført emne.** Materialet som en oppspenning etterlater. En senere oppspenning kan bruke det som kilde for emnet i stedet for råemnet, slik at verifisering og restbearbeiding ser materialet som allerede er fjernet. Nye oppspenninger kan også overta emnet og nullpunktsforflytningen fra den aktive oppspenningen. Se [Oppspenninger](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Kollisjon.** En bevegelse som treffer en fikstur. Posten kontrollerer hele programmet for kollisjoner og nekter å skrive det når en bevegelse treffer en. Se [Posting](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL-data.** Data om fresens posisjon (cutter location): den nøytrale listen over verktøyposisjoner som CAM lager før en post gjør den om til G-kode. Se [Fra modell til maskin](@/guide/model-to-machine.md#the-five-steps).

**Dialekt.** Styringens egen variant av G-kode, som et postskript skriver. Post-siden tilbyr dialektene etter navn. Se [Posting](@/guide/check-and-post/posting.md#post-processors).

**Tørrkjøring.** Å kjøre et program uten å ta snitt (prøvekjøring i luft) for å finne alarmer og feil bevegelser på en trygg måte. Se [Fra modell til maskin](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Et separat konverteringsprogram fra native CAD-filer til SolidCraft-konstruksjoner (`.sc`). Det er ikke en del av CamCraft. Se [Fra modell til maskin](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Beregner verktøybanen til en operasjon og kontrollerer den. En generering som ikke kan lage en sikker bane, stopper med en melding som navngir innstillingen eller geometrien som er årsak til feilen, og etterlater aldri en delvis bane. Se [Operasjoner](@/guide/operations/_index.md#generating).

**Overskjæring.** Materiale som fjernes fra delen der programmet tar snitt inn i modellen. Posten avviser et program med en overskjæring, og Deviate viser hvor den er. Se [Lese en avvisning](@/guide/reference/refusals.md#common-post-refusals).

**Verktøyholder.** Verktøyholderen som spenner fast fresen. En holderprofil tegnes i verktøyeditoren eller hentes fra holderbiblioteket, og en holder som treffer delen, flagges med en advarsel på operasjonen. Veiledningen har detaljer i [Verktøy og verktøybiblioteker](@/guide/set-up/tools.md#holders-and-profiles).

**Holderkropp.** Kroppen til holderen, partiet over nesen, som tegnes i Body-fanen i verktøyeditoren. Den kontrolleres mot delen på samme måte som resten av holderen. Se [Verktøy og verktøybiblioteker](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Drevne verktøy.** Et drevet verktøy i revolveren på en dreiebenk eller en mill-turn-maskin. Når en bane angir C-vinkler for spindelen, er det arbeid med drevet verktøy: S-ordet driver det drevne verktøyet, og arbeidsstykket roterer bare om C. Se [Oppspenninger](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` tilbyr CamCraft som en MCP-server, slik at en AI-agent kan styre det uten grensesnitt gjennom de samme kommandoene, som kan angres, som vinduet bruker. Se [Posting](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** I CamCraft en dreiebenk (et multitasking-dreiesenter) som også freser med drevne verktøy, vanligvis på en C-akse, slik at den utfører fresing og dreiing i én oppspenning. Mill-turning i Setup-gruppen viser både operasjonsgruppene for fresing og for dreiing. Den innebygde maskinen er `millturn.mch` (Multitasking 5-axis). Det samme ordet brukes noen ganger om dreiing på en fresemaskin, som er en annen oppspenning: se den oppføringen. Se [Oppspenninger](@/guide/set-up/setups.md#machines).

**Modell.** Et importert 3D-gitternett, en STEP-fil eller en SolidCraft-konstruksjon (STL, OBJ, STEP, `.sc` eller `.solidcraft`) som beskriver delen. Importer den med **File > Import model…**. Se [Første gangs bruk](@/guide/getting-started/first-run.md#a-first-toolpath).

**Nativ fil.** Et CAD-programs egen fil (`.f3d`, `.sldprt`), med redigerbar funksjonshistorikk. CamCraft åpner den ikke: eksporter STEP, eller konverter den med Dutchman. Se [Fra modell til maskin](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operasjon.** Ett bearbeidingstrinn: et verktøy, et område der det skal tas snitt, og hvordan snittet skal tas, angitt i fanene Geometry, Heights, Passes, Lead in / Lead out, Feeds og (for noen få typer) Machine. Se [Operasjoner](@/guide/operations/_index.md).

**Del.** Det fysiske stykket som bearbeides. Modellene beskriver den, det tas snitt i emnet for å lage den, og Deviate sammenligner det bearbeidede emnet med den. Se [Første gangs bruk](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** En postprosessor: et `.cps`-skript som gjør operasjonene om til NC-programmet for én bestemt styring. En oppspenning velger posten sin på Post-siden, eller laster inn sin egen med **Load post (.cps)**. Se [Posting](@/guide/check-and-post/posting.md#post-processors).

**Redusert nøyaktighet.** En STEP-modell importert med et grovere gitternett enn importfunksjonen lover. Modellsiden flagger det, og programsperren nekter å poste på grunnlag av vurderinger den ikke kan stå inne for, før modellen er importert på nytt med et høyere stegbudsjett. Se [Første gangs bruk](@/guide/getting-started/first-run.md#a-first-toolpath).

**Avvisning.** CamCraft avslår en handling det ikke kan gjøre sikker. En avvist posting, endring eller generering skriver ingenting og oppgir årsaken; det er ikke en krasj. Se [Lese en avvisning](@/guide/reference/refusals.md).

**Restmateriale.** Materialet som fortsatt ikke er skåret bort etter de tidligere operasjonene, og som senere operasjoner og restbearbeiding arbeider ut fra. **Frame rest** flytter visningen til det verste stedet som ikke er skåret. Se [Operasjoner](@/guide/operations/_index.md#checking).

**Oppspenning.** Én måte delen holdes på i én maskin: emnet, nullpunktsforflytningen, maskinen, posten, fiksturene, verktøyene og operasjonene. Se [Oppspenninger](@/guide/set-up/setups.md).

**Oppspenningsark.** En tekstside for én oppspenning med en liste over verktøyene i den rekkefølgen de skiftes, med lengder for snitt og hurtiggang og beregnet tid. **Export setup sheets…** skriver dem; posting gjør det ikke. Se [Oppspenninger](@/guide/set-up/setups.md#setup-sheets).

**Enkeltblokk.** En modus i styringen som kjører én linje og deretter venter. Det er den trygge måten å gå trinnvis gjennom et nytt program på. Se [Prøvekjøring](@/guide/fundamentals/proving-out.md).

**Utdatert.** En operasjon der verktøybanen ikke lenger stemmer med inndataene: modellen, emnet, verktøyet, nullpunktsforflytningen eller operasjonens egne innstillinger er endret etter at banen ble generert. En utdatert operasjon blokkerer posting til den er generert på nytt. Se [Operasjoner](@/guide/operations/_index.md#generating).

**Kuttdybde.** Dybden på snittet per passering langs verktøyaksen, en innstilling i Passes-fanen. Se [Operasjoner](@/guide/operations/_index.md#the-settings-tabs).

**Kuttbredde.** Avstanden sideveis mellom tilstøtende passeringer, en innstilling i Passes-fanen. Auto bruker kamhøydeloven der typen tilbyr det. Se [Operasjoner](@/guide/operations/_index.md#the-settings-tabs).

**Utstikk.** Lengden fra verktøyspissen til neseflaten på holderen: sponsporet pluss skaftet, vist på holderprofilen til verktøyet. Se [Verktøy og verktøybiblioteker](@/guide/set-up/tools.md#holders-and-profiles).

**Emne.** Den rå blokken som delen skjæres ut av: en boks, en sylinder eller en kopi av en modell, angitt med **Stock** i Setup-gruppen. Verify og simuleringen tar snitt i det. Se [Oppspenninger](@/guide/set-up/setups.md).

**Arbeidsmonn.** Materiale som blir stående på delen, og som en senere operasjon skal fjerne, angitt som **Stock to leave** i Passes-fanen. Se [Operasjoner](@/guide/operations/_index.md#the-settings-tabs).

**Verktøynummer.** `T`-nummeret som et program kaller opp (også kalt plassnummeret). Det må stemme med verktøyet som er satt inn på den plassen i maskinen, og med raden for verktøyet i verktøytabellen i styringen. Se [Verktøy og verktøybiblioteker](@/guide/set-up/tools.md).

**Verktøyforskyvning.** Den målte lengden (`H`) og radiusen (`D`) til et verktøy, lagret i styringen under verktøyets verktøynummer. Se [Fra modell til maskin](@/guide/model-to-machine.md#at-the-machine).

**Verktøyspindel.** Spindelen som roterer fresen, i motsetning til arbeidsspindelen som holder chucken. S fra en post for fresing driver den. Se [Oppspenninger](@/guide/set-up/setups.md#machines).

**Verktøybane.** Fresebevegelsene som en operasjon genererer og mellomlagrer på operasjonen. **Paths** viser alle mellomlagrede verktøybaner samtidig. Se [Operasjoner](@/guide/operations/_index.md#generating).

**Dreiing på en fresemaskin.** En fresemaskin brukt som dreiebenk: delen roterer i spindelen på fresemaskinen, dreieverktøyene står på maskinbordet, og hvert verktøy har sin egen nullpunktsforflytning. Noen verksteder kaller dette også «mill-turn», men det er ikke CamCrafts type Mill-turn (drevne verktøy på en dreiebenk). CamCraft har en modus med delen i spindelen for dette i en oppspenning for fresemaskin, som bare kan settes via MCP. Nesen på spennhylsen og de tilstøtende verktøyene på bordet kontrolleres ennå ikke for kollisjoner: kontroller disse sikkerhetsavstandene selv.

**Verify.** Kontrollen av hele programmet før det skrives: det simulerte emnet har ingen overskjæring, ingen bevegelse treffer en fikstur, og ingen bevegelse overskrider en grense som den monterte maskinen angir. Se [Posting](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Arbeidskoordinatsystemet som programmet er skrevet i. Hver oppspenning har sitt eget, og posten merker det G54 til G59. Se [Oppspenninger](@/guide/set-up/setups.md#work-offset).

**Nullpunktsforflytning.** Plasseringen av WCS på emnet, angitt med **Origin** i Setup-gruppen. Høyder målt fra nullpunktsforflytningen leser forskyvningen til oppspenningen. Se [Oppspenninger](@/guide/set-up/setups.md#work-offset).

**Arbeidsspindel.** Spindelen som holder chucken på en dreiebenk eller en mill-turn-maskin. En seksjon med dreiing starter på den, og et konstant turtall (G97) over det chucken i oppspenningen er godkjent for, blir avvist i stedet for å bli begrenset. Se [Oppspenninger](@/guide/set-up/setups.md#machines).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
