+++
title = "Ordliste"
description = "Hvad CamCrafts begreber betyder, med de ord, appen bruger, og med den side i vejledningen, der dækker hvert af dem."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Hvert opslag fortæller, hvordan CamCraft bruger begrebet, og linker til den side i vejledningen, der behandler det i dybden. Begreberne står i alfabetisk rækkefølge.

**Adaptive.** En type 2D-fræsningsoperation, der skrubber et område i adaptive gennemløb, og også en af strategierne til 3D-lommer. Se [Operationer](@/guide/operations/_index.md).

**Capabilities.** Den maske, som en `.cps`-postprocessor erklærer i sit manifest: 1 for fræsning og 2 for drejning. En postprocessor, der ikke erklærer nogen maske, læses som en, der ikke kan dreje, så CamCraft aldrig gætter på, hvad en dialekt kan. Se [Postning](@/guide/check-and-post/posting.md#post-processors).

**Videreført råemne.** Det materiale, en opspænding efterlader. En senere opspænding kan bruge det som kilde til sit råemne i stedet for det rå emne, så verificering og restbearbejdning ser det materiale, der allerede er fjernet. Nye opspændinger kan også overføre råemne og nulpunktforskydning fra den aktive opspænding. Se [Opspændinger](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Kollision.** En bevægelse, der rammer en emneholder. Postprocessoren kontrollerer hele programmet for kollisioner og nægter at skrive det, når en bevægelse rammer en. Se [Postning](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL-data.** Data for værktøjets position (cutter location): den neutrale liste over værktøjspositioner, som CAM danner, før en postprocessor omsætter den til G-kode. Se [Fra model til maskine](@/guide/model-to-machine.md#the-five-steps).

**Dialekt.** Styringens egen variant af G-kode, som et postprocessorscript skriver. Siden Post tilbyder dialekterne ved navn. Se [Postning](@/guide/check-and-post/posting.md#post-processors).

**Prøvekørsel.** Kørsel af et program uden at tage snit (kørsel i luften) for at finde alarmer og forkerte bevægelser på en sikker måde. Se [Fra model til maskine](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** En separat konverter fra native CAD-filer til SolidCraft-design (`.sc`). Den er ikke en del af CamCraft. Se [Fra model til maskine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Beregner en operations værktøjsbane og kontrollerer den. En generering, der ikke kan lave en sikker bane, stopper med en meddelelse, der nævner den indstilling eller geometri, der er skyld i det, og efterlader aldrig en delvis bane. Se [Operationer](@/guide/operations/_index.md#generating).

**Fejlsnit (gouge).** Materiale, der fjernes fra maskindelen, hvor programmet skærer ind i modellen. Postprocessoren afviser et program med et fejlsnit, og Deviate viser, hvor det er. Se [Sådan læser du en afvisning](@/guide/reference/refusals.md#common-post-refusals).

**Værktøjsholder.** Den værktøjsholder, der fastspænder fræseren. En holderprofil tegnes i værktøjseditoren eller hentes fra holderbiblioteket, og en holder, der rammer maskindelen, markeres med en advarsel på operationen. Vejledningen har flere oplysninger i [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md#holders-and-profiles).

**Holderkrop.** Holderens krop, den del over holderens næse, som fanen Body i værktøjseditoren tegner. Den kontrolleres mod maskindelen på samme måde som resten af holderen. Se [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Drevne værktøjer.** Et drevet værktøj i revolveren på en drejebænk eller en dreje-fræsemaskine. Når en bane angiver C-vinkler for spindlen, er det bearbejdning med drevet værktøj: S-ordet driver det drevne værktøj, og emnet drejer kun om C. Se [Opspændinger](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` stiller CamCraft til rådighed som en MCP-server, så en AI-agent kan styre programmet uden brugerflade gennem de samme kommandoer, der kan fortrydes, som vinduet bruger. Se [Postning](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** I CamCraft en drejebænk (et multitasking-drejecenter), der også fræser med drevne værktøjer, normalt på en C-akse, så den både fræser og drejer i én opspænding. Mill-turning i gruppen Setup viser operationsgrupperne for både fræsning og drejning. Den indbyggede maskine er `millturn.mch` (Multitasking 5-axis). Det samme ord bruges undertiden om drejning på en fræsemaskine, som er en anden opspænding: se det opslag. Se [Opspændinger](@/guide/set-up/setups.md#machines).

**Model.** Et importeret 3D-gitter, en STEP-fil eller et SolidCraft-design (STL, OBJ, STEP, `.sc` eller `.solidcraft`), der beskriver maskindelen. Importér det med **Model** i gruppen File. Se [Første kørsel](@/guide/getting-started/first-run.md#a-first-toolpath).

**Native fil.** Et CAD-programs egen fil (`.f3d`, `.sldprt`) med dens redigerbare feature-historik. CamCraft åbner den ikke: eksportér STEP, eller konvertér den med Dutchman. Se [Fra model til maskine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operation.** Et bearbejdningstrin: et værktøj, et område, der skal tages snit i, og hvordan snittet udføres, indstillet på operationens faner Geometry, Heights, Passes, Lead in / Lead out, Feeds og (for nogle få typer) Machine. Se [Operationer](@/guide/operations/_index.md).

**Maskindel.** Det fysiske emne, der bearbejdes. Modellerne beskriver det, der tages snit i råemnet for at fremstille det, og Deviate sammenligner det bearbejdede råemne med det. Se [Første kørsel](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** En postprocessor: et `.cps`-script, der omsætter operationerne til NC-programmet for én bestemt styring. En opspænding vælger sin postprocessor på siden Post eller indlæser sin egen med **Load post (.cps)**. Se [Postning](@/guide/check-and-post/posting.md#post-processors).

**Reduceret nøjagtighed.** En STEP-model, der er importeret med et grovere gitter, end importfunktionen lover. Modelsiden markerer det, og programmets kontrol før postning nægter at poste på grundlag af resultater, den ikke kan stå inde for, indtil modellen importeres igen med et højere trinbudget. Se [Første kørsel](@/guide/getting-started/first-run.md#a-first-toolpath).

**Afvisning.** CamCraft siger nej til en handling, som det ikke kan gøre sikker. En afvist postning, ændring eller generering skriver intet og angiver årsagen; det er ikke et nedbrud. Se [Sådan læser du en afvisning](@/guide/reference/refusals.md).

**Restmateriale.** Det materiale, der endnu ikke er fjernet efter de tidligere operationer, og som senere operationer og restbearbejdning arbejder ud fra. **Frame rest** flytter visningen til det værste sted, hvor der ikke er taget snit. Se [Operationer](@/guide/operations/_index.md#checking).

**Opspænding.** Én måde, maskindelen holdes på i én maskine: dens råemne, nulpunktforskydning, maskine, postprocessor, emneholdere, værktøjer og operationer. Se [Opspændinger](@/guide/set-up/setups.md).

**Opspændingsark.** En tekstside for én opspænding med en liste over dens værktøjer i skifterækkefølge, længderne af snit og ilgang og den anslåede tid. **Export setup sheets…** skriver dem; det gør postning ikke. Se [Opspændinger](@/guide/set-up/setups.md#setup-sheets).

**Single block.** En tilstand i styringen, der kører én blok og derefter venter. Det er den sikre måde at gå trinvist igennem et nyt program på. Se [Indkøring af programmet](@/guide/fundamentals/proving-out.md).

**Forældet.** En operation, hvis værktøjsbane ikke længere passer til dens input: modellen, råemnet, værktøjet, nulpunktforskydningen eller dens egne indstillinger er ændret, efter at den blev genereret. En forældet operation blokerer postning, indtil den genereres igen. Se [Operationer](@/guide/operations/_index.md#generating).

**Fremrykdybde.** Dybden af snittet pr. gennemløb langs værktøjsaksen, en indstilling på fanen Passes. Se [Operationer](@/guide/operations/_index.md#the-settings-tabs).

**Sideværts fremrykning.** Den sideværts afstand mellem nabogennemløb, en indstilling på fanen Passes. Auto anvender kamhøjdereglen, hvor operationstypen tilbyder det. Se [Operationer](@/guide/operations/_index.md#the-settings-tabs).

**Udhæng.** Længden fra værktøjets spids til endefladen på holderens næse: delen med spånspor plus skaftet, vist på værktøjets holderprofil. Se [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md#holders-and-profiles).

**Råemne.** Den rå blok, som snittene skærer maskindelen ud af: en kasse, en cylinder eller en kopi af en model, indstillet med **Stock** i gruppen Setup. Verify og simulering tager snit i det. Se [Opspændinger](@/guide/set-up/setups.md).

**Sletspån.** Materiale, der efterlades på maskindelen, så en senere operation kan fjerne det, indstillet som **Stock to leave** på fanen Passes. Se [Operationer](@/guide/operations/_index.md#the-settings-tabs).

**Værktøjsnummer.** Det `T`-nummer, som et program kalder (også kaldet magasinpladsnummeret). Det skal passe til det værktøj, der er isat på den plads i maskinen, og til værktøjets række i styringens værktøjstabel. Se [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md).

**Værktøjskorrektion.** Et værktøjs målte længde (`H`) og radius (`D`), gemt i styringen under dets værktøjsnummer. Se [Fra model til maskine](@/guide/model-to-machine.md#at-the-machine).

**Værktøjsspindel.** Den spindel, der drejer fræseren, i modsætning til emnespindlen, der holder centrerpatronen. S i en postprocessor til fræsning driver den. Se [Opspændinger](@/guide/set-up/setups.md#machines).

**Værktøjsbane.** De fræserbevægelser, en operation genererer og gemmer i cachen på operationen. **Paths** viser alle gemte værktøjsbaner på én gang. Se [Operationer](@/guide/operations/_index.md#generating).

**Drejning på en fræsemaskine.** En fræsemaskine brugt som drejebænk: maskindelen roterer i fræsemaskinens spindel, drejeværktøjerne står på bordet, og hvert værktøj har sin egen nulpunktforskydning. Nogle værksteder kalder også dette "mill-turn", men det er ikke CamCrafts type Mill-turn (drevne værktøjer på en drejebænk). CamCraft har en tilstand til det med maskindelen i spindlen på en fræseopspænding, som kun kan indstilles via MCP. Spændetangens næse og de tilstødende værktøjer på bordet kontrolleres endnu ikke for kollisioner: kontrollér selv de sikkerhedsafstande.

**Verify.** Kontrollen af hele programmet, før det skrives: det simulerede råemne har ingen fejlsnit, ingen bevægelse rammer en emneholder, og ingen bevægelse overskrider en grænse, som den monterede maskine angiver. Se [Postning](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Det emnekoordinatsystem, programmet er skrevet i. Hver opspænding har sit eget, og postprocessoren betegner det G54 til G59. Se [Opspændinger](@/guide/set-up/setups.md#work-offset).

**Nulpunktforskydning.** Placeringen af WCS på råemnet, indstillet med **Origin** i gruppen Setup. Højder, der måles fra nulpunktforskydningen, aflæser opspændingens forskydning. Se [Opspændinger](@/guide/set-up/setups.md#work-offset).

**Emnespindel.** Den spindel, der holder centrerpatronen på en drejebænk eller dreje-fræsemaskine. Et afsnit med drejning åbnes på den, og en hastighed med konstant omdrejningstal (G97) over opspændingens grænse for centrerpatronen afvises i stedet for at blive begrænset. Se [Opspændinger](@/guide/set-up/setups.md#machines).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
