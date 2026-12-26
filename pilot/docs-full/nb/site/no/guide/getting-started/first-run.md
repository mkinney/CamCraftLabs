+++
title = "Første gangs bruk"
description = "Vinduet, båndet og en første verktøybane."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Prøv det først i nettleseren

Når utgivelsen på dette nettstedet har en nettleserversjon, åpner [CamCraft i nettleseren](@/app.md) den uten at noe må installeres (den krever en nettleser med WebGL2: en aktuell Chrome, Firefox, Edge eller Safari), slik at du kan se deg om i vinduet som beskrives nedenfor. Hvis utgivelsen ikke har det, står det på den siden, og forsiden sier hva som gjelder. Nettleserversjonen åpner en modell eller et prosjekt med nettleserens filvelger. Save og Save As laster ned prosjektet. Post laster ned programmet når Output er satt til ett samlet program; én fil for hver operasjon avvises. Oppspenningsarket, verktøylisten, STL-filen av det maskinerte emnet og eksporten av verktøybiblioteket lastes også ned som filer. Filkommandoer som trenger en mappe eller en filvelger som nettleseren ikke har ennå (nylige filer, temafiler, fiksturfiler og fiksturbiblioteket, og noen få eksporter som Agie-inspeksjonsfilen, profil-DXF og holderfiler), er grået ut, eller de avvises med årsaken på statuslinjen. Til reelt arbeid installerer du en [skrivebordsversjon](@/guide/getting-started/install.md).

## Vinduet

Hurtigtastene på denne siden er skrevet med Ctrl. På macOS trykker du Cmd i stedet (Cmd+N, Cmd+O og så videre): Der knytter CamCraft dem til kommandotasten.

- **Applikasjonslinjen** er den mørke stripen helt øverst. Til venstre har den CamCraft-navnet og menyene **File**, **Edit**, **View**, **Operations**, **Window** og **Help**; deretter hurtighandlingene **Save**, **Undo** og **Redo**, knappen **Home** (startsiden, nedenfor) og en fane for det åpne dokumentet med en lukkeknapp. Til høyre har den **Donate**, **Feedback**, **Help** og **Settings**. Hver meny er bygget fra den samme kommandotabellen som båndet, så en kommando ligger bare i én meny, og en rad som åpner en dialogboks, slutter med "…". **Operations** viser Setups, Stock og Origin, én undermeny for hver operasjonsseksjon, Generate, og Simulate, Paths og Deviate. **View** har undermenyen **Panels** (vis eller skjul panelene for utforskeren, egenskaper, maskiner og AI Chat, paneloppsett, tilbakestill vinduslayouten) og undermenyen **Theme** (temaene, **Browse…** og fargesynmodusene). Når vinduet er for smalt, flyttes menyene som ikke får plass, inn bak menyen **More**.
- **Båndet** er et kort under applikasjonslinjen. Fanene følger rekkefølgen i arbeidet: **Setup**, én fane for hver operasjonsseksjon som maskinen kan kjøre, **Simulate** og **Post**. En maskin for fresing har Setup, 2D, 3D, Drill, Multi-axis, Simulate og Post; en dreiebenk har Setup, Drill, Turn, Simulate og Post. Når du åpner en operasjon, velges fanen for seksjonen den hører til. Hver gruppe har navnet sitt under knappene (på fanen Setup: File, Setup, Edit og View; på en seksjonsfane: Create, Toolpath, Inspect og Output; på Simulate: Playback, Stock og View; på Post: Output og File). Klikk på navnet til en gruppe for å åpne en meny med alle kommandoene i gruppen. I et vindu som er minst 800 punkter høyt, har knappene tekst; i et lavere vindu viser raden bare ikoner, og verktøytipset til hver knapp angir kommandoen. I et smalt vindu blir knappene smalere, deretter slås en gruppe sammen til én knapp, og deretter inn i menyen **»** i enden av raden; ingen kommando faller bort. Venstre og høyre piltast flytter mellom fanene.
  - **Setup:** Gruppen File har {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importer en modell, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (et prosjekt, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) og **Save As** (Ctrl+Shift+S). Gruppen Setup har {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (nullpunktsforflytningen) og {{ <icon name="tools" /> }} **Tools**. Gruppen Edit har **Undo** (Ctrl+Z) og **Redo** (Ctrl+Y). Gruppen View har **Panels** og **Theme**. **Panels** viser eller skjuler Browser, Properties, Machines og AI Chat. **Panel setups...** lagrer panelplasseringer; **Reset layout** gjenoppretter standardlayouten.
  - **Maskinmodusen** (Milling, Turning, Mill-turning) er én knapp til venstre i faneraden. Klikk på den, og deretter på en rad, for å bytte arbeidsområde.
  - **Operasjonsfanene** avhenger av maskinmodusen. Fresing har **2D**, **3D**, **Drill** og **Multi-axis**; en dreiebenk har **Turn**. Gruppen Create viser operasjonene. Høyreklikk på en operasjon for å feste den (opptil fire festede). Gruppen Toolpath har {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) og **Delete**. Inspect har {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) og {{ <icon name="act-frame-all" /> }} **Frame** (F). Output har **Post** (Ctrl+P).
  - En seksjonsfane viser operasjonene sine på en rad. Hvis fanen er for smal, slås de siste sammen bak en **More**-knapp som viser alle sammen. En operasjon som er grået ut, forklarer hvorfor i verktøytipset.
  - **Simulate:** Spill av verktøybanen med **Simulate**, sammenlign det maskinerte emnet med **Deviate**, vis **Paths**, eller bruk **Frame** på scenen.
  - **Post:** {{ <icon name="act-post" /> }} **Post** skriver programmet; **Save** og **Save As** lagrer prosjektet.
  - **Search commands** er feltet i høyre ende av faneraden. Trykk **S** (når ingen tekstfelt har tastaturfokus) eller klikk på feltet, skriv en del av et navn, en fane, en gruppe eller en menybane, og trykk Enter eller klikk på en rad for å kjøre kommandoen, uansett hvilken fane den ligger på. En kommando som ikke kan kjøres nå, vises grået ut.
  - **Fold** slår sammen båndet til faneraden, slik at visningen får plassen til kommandoraden; **Open** henter den tilbake. CamCraft husker valget til neste oppstart.
- **Utforskeren** viser innholdet i dokumentet: {{ <icon name="tree-part" /> }} modeller, {{ <icon name="tree-setup" /> }} oppspenninger med tilhørende {{ <icon name="tree-stock" /> }} emne, {{ <icon name="tree-machine" /> }} maskin, {{ <icon name="act-post" /> }} postprosessor, {{ <icon name="tree-fixture" /> }} fiksturer og {{ <icon name="tools" /> }} verktøy, og {{ <icon name="tree-op-group" /> }} operasjonene.
  - Hver operasjonsrad har et statusord: **current**, **never** (ikke generert ennå), **stale**, **review**, **refused** (postprosessoren avviser den) eller **blocked**. En rad uten merknader eller en rad med advarsel viser ordet i enden av raden; en stale- eller review-rad, eller en med advarsler, har også et varselmerke. En refused- eller blocked-rad, eller en der genereringen mislyktes, har et feilmerke og en "Show ... in Issues"-knapp (med navnet på operasjonen) i stedet for ordet. Knappen åpner Issues-kortet ved raden for operasjonen, der årsaken oppgis. Pekerteksten begynner med statusordet og operasjonstypen, og inneholder advarslene for raden.
  - Rader slås sammen med pilene sine, og øyet på en rad skjuler eller viser den. Radioknappen på en oppspenningsrad gjør den til den aktive oppspenningen. Dra en operasjon for å endre programrekkefølgen: Slipper du den på de øverste 30 prosentene av en rad, havner den før den raden, og slipper du den på resten, havner den etter.
  - Tastaturet virker i treet: Piltastene går gjennom radene, venstre og høyre piltast slår sammen og utvider, Enter åpner en rad slik et klikk gjør, og F2 gir en modellgruppe nytt navn.
  - Dokumentets verktøy hører til vinduet **Tool library** - Tools-cellen på båndet, eller View-menyen i denne utforskeren: Det viser alle verktøy og åpner, redigerer og sletter et verktøy. Under en oppspenning viser **Tools in this setup** verktøyene som operasjonene i oppspenningen bruker, med verktøynumrene deres.
  - Maskinraden viser **not set** med et varselmerke når oppspenningen ikke har noen maskin; et klikk åpner maskinsiden.
  - Så lenge programmet ikke har noen operasjon, står det et hint nederst i utforskeren: "Setup first: machine, stock and work zero, then the operations in program order." (Oppspenningen først: maskin, emne og arbeidsstykkets nullpunkt, deretter operasjonene i programrekkefølge.)
  - Den samme statusen, det samme antallet advarsler og det samme antallet avvisninger fra postprosessoren vises i Properties-feltet, pillene, utforskerraden og statuslinjen. En operasjon som postprosessoren avviser, viser aldri "OK" eller "up to date".
- **Egenskapspanelet** viser siden for det du har valgt. For et verktøy viser det innstillingene for det verktøyet; du blar i verktøybiblioteket i det separate vinduet **Tool library** (se [Verktøy](@/guide/set-up/tools.md)).
- **Visningsområdet** viser modellen, emnet, verktøybanene og simuleringen. Det er plassen som utforsker- og egenskapskortene lar stå ledig, og det tegnes under dem. Det har ingen fanelinje.
- **Meldinger** vises som små varsler nederst til høyre i visningsområdet. En vanlig melding forsvinner etter noen sekunder; en avvisning eller en advarsel blir stående til du lukker den. En avvist postprosessering og en mislykket import blir også liggende i **Issues**-kortet.
- **Statusstripen** nederst viser tre merker til høyre: **enhetene**, **nullpunktsforflytningen** som postprosessoren for oppspenningen bruker (for eksempel G54, eller `preset 1` på en Heidenhain-postprosessor) og **postprosessoren**. Hold pekeren over et merke for å lese hva det er. Stripen viser ikke antall operasjoner. **Regenerate all stale** kjører i bakgrunnen med et fremdriftskort og **Cancel**, og vinduet kan fortsatt brukes.

### Kort, sammenslåing og piller

Utforskeren, egenskapspanelet og de andre panelene er kort med avrundede hjørner, et lite mellomrom mellom seg og en myk skygge. Arbeidsområdet kjører på SolidCrafts panelvert: Du kan åpne, lukke, slå sammen, endre størrelsen på, stable og la et kort flyte, og lagre layouten som et paneloppsett (**View > Panels**). Paneloppsett som er lagret av en eldre versjon, konverteres når de lastes inn. Et oppsett som ikke kan konverteres, avvises med en melding som navngir det, og standardlayouten beholdes; innlasting skriver aldri om den lagrede filen, så en eldre versjon kan fortsatt lese den.

Når du folder sammen et sidekort, blir det stående på plassen sin som en overskriftsstripe: grepet, tittelen med tilstanden som tekst og en utvidelsespil, øverst i kolonnen og med samme bredde som det åpne kortet. Resten av kolonnen går til visningen. Ett klikk på pilen åpner kortet igjen på samme plass og i samme størrelse. Et klikk eller en draing på en sammenfoldet stripe velger ikke noe og roterer ikke visningen. En sammenfolding er en visningstilstand: den er ikke en kommando og legger ikke noe til i Undo.

### I visningsområdet

- **Display-pillen** nederst i midten er verktøylinjen i visningsområdet. Den inneholder **Display** og, som standard, visningsknappene: visning forfra, ovenfra, fra høyre og isometrisk, rotering av visningen, panorering, zoom og tilpass alt. Verktøybaner og trådmodellbryteren ligger ikke på standardlinjen. Vis verktøybanene med **Paths** i gruppen Inspect på båndet, og velg trådmodellvisningen i menyen Display, under **Display mode**. Du kan legge begge knappene tilbake på linjen. Høyreklikk på verktøylinjen, eller åpne **Settings > Viewport toolbar**, for å legge til en knapp (andre visninger, projeksjon, verktøybaner, trådmodell, Generate, Simulate, Post), fjerne en, flytte en til venstre eller høyre eller gjenopprette standardknappene. Linjen har plass til opptil 12 knapper. Valget lagres for deg, ikke i prosjektet. De andre verktøyene (Move, Rotate, velg gjennom, Orbit, Pan, Zoom, verdensakser, projeksjon) ligger i menyen Display, i gruppen **Tools** øverst. I en smal visning krymper pillen til bare Display-knappen, og menyen dens viser verktøylinjeknappene som rader. Den er synlig helt ned til en visning som er 128 punkter bred og 260 punkter høy; under det viser visningen verken pille eller visningskompass.
- **Measure features** (en rad i gruppen **Look at** i menyen Display, tasten **I** eller **Measure** i Search commands) åpner panelet **Measure**. Raden er avmerket mens verktøyet er på; velg den eller trykk **I** igjen for å lukke verktøyet. Klikk på en flate, en kant eller et punkt på en del, en fikstur eller emnet: ett valg leser av elementet (en flates høyde, areal og normal, et hulls diameter og dybde, en kants lengde, et punkts X Y Z), og et valg nummer to legger til dX, dY, dZ, den rette avstanden og, for to parallelle plane flater, gapet mellom dem. Avlesningene er i WCS for den aktive oppspenningen (standard) eller i World, og de sier hvor nøyaktig modellens gitternett er. Måling endrer ingenting og legger ikke til noe angretrinn. Over MCP gir `measure` de samme avlesningene.
- **Hintlinjen** under pillen angir den aktive inndatakilden. I hvile viser den musehandlingene. En berøringsskjermbevegelse viser trykk, rotering med én finger, panorering med to fingre og knipezoom. En bevegelse på en presisjonsstyreflate viser panorering og knipezoom. Linjen angir også kameramodusen mens du drar.
- **Høydeforklaringen** øverst til venstre viser høydene for den åpne operasjonen, hver med sin farge og verdi. En Z-høyde vises i visningen som et flatt plan. I en operasjon med roteringsakse vises en høyde som er en radius, som en gjennomsiktig sylinder om rotasjonsaksen, og verdien begynner med "R".
- **Forklaringen Move types** øverst til venstre viser bevegelsestypene i verktøybanene som visningen viser (Feed (mating), Plunge (innstikk), Rapid (hurtiggang)), hver med sin banefarge. Den vises når banene vises, og i fanen Simulate. Den viker for høydeforklaringen så lenge gruppen Heights i en operasjon er åpen, så de to kortene står aldri sammen.
- **Retningspiler** på en bane er små fylte piler i en annen farge (blågrønn i det mørke visningsområdet). Størrelsen er omtrent den samme på alle zoomnivåer, og en lang bane har én pil for en lang strekning med mating.
- **Visningskompasset** øverst til høyre i visningen har seks aksespisser. Klikk på en spiss for å se langs den aksen; klikk på den igjen for å se fra motsatt side. **Home** rammer inn hele scenen, og når du drar på kompasset, roterer du visningen. Den isometriske visningen er knappen **Iso** på verktøylinjen. En tekst under kompasset angir den aktive nullpunktsforflytningen og visningen.
- **Standardvisningen** ser fra operatørsiden, forfra og ovenfra (+X, -Y, +Z).
- **WCS page** forklarer i pekerteksten til en nedtonet kvartomdreiningsknapp hvorfor den er nedtonet. Radene Flip X, Flip Y og Flip Z ser ut som knapper.

### Utseende og kontrast

Grensesnittet bruker SolidCrafts fargepalett, IBM Plex-skriftene og kontrastregelen derfra: brødtekst har en kontrast på minst 4.5:1 og sekundære etiketter minst 3:1 i de innebygde temaene. Den åpne operasjonsfanen og de aktive primærknappene bruker en mørkere aksentfarge som fyll, slik at etikettene deres oppfyller denne regelen. Pillen **Donate** er et vanlig element på programlinjen, i linjens egen nyanse, slik at **Generate** forblir den eneste primærhandlingen. Advarsler, feil og vellykkede resultater beholder sine egne farger. Vinduer, dialogbokser og menyer har en hårfin kantlinje, rundere hjørner og en skygge, og skjemaelementene (avmerkingsbokser, knapper, rullegardinlister, tallfelt) er de fra komponentsettet; et tallfelt som du forlater uten å skrive noe, beholder den nøyaktige verdien sin.

Hold pekeren over en knapp på båndet for å lese hva den gjør. En nedtonet operasjon forklarer hvorfor i verktøytipset, for eksempel "No tool yet - add one (Setup > Tools)" (inget verktøy ennå – legg til et) eller "No stock yet - set up stock first (Setup > Stock)" (inget emne ennå – definer emnet først).

Alle hurtigtaster og musebevegelser for Windows, Linux og macOS står på siden [Tastatur og mus](@/guide/getting-started/keyboard-and-mouse.md).

### Startsiden

Når du starter CamCraft uten å angi en fil, åpner programmet på nytt prosjektet som var åpent ved forrige normale avslutning, hvis **Reopen the last project at start** er slått på (Settings > Appearance). Ellers vises startsiden i stedet for panelene. Siden viser de siste prosjektene dine, med de nyeste først. Klikk på et prosjekt for å åpne det. En prosjektfil som ikke lenger finnes der, er nedtonet og merket **(missing)**; hold pekeren over den for å se hvor den lå. Siden har også **Open project…**, **New project** og **Back to the project**.

Knappen **Home** på programlinjen viser siden igjen når som helst. Trykk på den en gang til, eller velg **Back to the project**, for å gå tilbake til dokumentet. Siden lukkes av seg selv når dokumentet endres, for eksempel når et prosjekt åpnes. Hvis du åpner et prosjekt fra siden, blir du først spurt hvis du har ulagrede endringer, slik som ved all åpning av prosjekter. Båndet viser versjonsnummeret når det er plass.

### Åpne et eksempelprosjekt

En utgivelsespakke leveres med eksempelprosjekter i mappen `examples` ved siden av programmet. Velg {{ <icon name="file-import" /> }} **Open** i gruppen File i fanen **Setup**, deretter **Open example**, og velg et prosjekt. Listen viser prosjektfilene (`.cc` og `.camproj`) i den mappen, sortert etter navn. Hvis mappen ikke inneholder noen, står det **No example projects** i oppføringen. Oppføringen finnes ikke når mappen mangler, og heller ikke i nettleserversjonen. Hvis du åpner et eksempel, blir du først spurt hvis du har ulagrede endringer, slik som ved all åpning av prosjekter.

### Åpne en fil fra kommandolinjen

Den kjørbare skrivebordsfilen godtar én fil på kommandolinjen:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

En modellfil importeres; en prosjektfil åpnes. Alternativer kan følge med filbanen. En uleselig fil, en ukjent filendelse eller flere filbaner gir statusmeldingen `open refused` og etterlater et tomt prosjekt. Se [Kommandolinje](@/guide/automate/cli.md#open-a-file-in-the-window) for støttede filendelser og forskjellen fra verktøyet uten grafisk grensesnitt. Når et prosjekt åpnes uten grafisk grensesnitt, og den koblede modellfilen er endret siden forrige lagring, åpnes prosjektet likevel: den endrede filen importeres på nytt, og åpningen regnes ikke som mislykket.

### Det du ser etter at du har åpnet et dokument

Når du åpner et dokument, rammer kameraet inn den åpnede delen og emnet, slik at rotering av visningen skjer om delen og ikke om målpunktet i den forrige visningen. Trykk F for å ramme inn på nytt når som helst. For en dreiebenk legger visningsområdet spindelaksen fra venstre mot høyre med tverrsleiden opp (en fres-dreiemaskin, som er en dreiebenk med drevne verktøy, beholder visningen for fresing). Dette endrer bare visningen, ikke nullpunktsforflytningen eller det postprosesserte programmet.

### Oppdateringsvarsler

Skrivebordsappen sjekker GitHub Releases ved oppstart, høyst én gang i løpet av 24 timer. Når den finner en nyere versjon, vises **Update available: vX.Y.Z** i båndet. Velg den for å åpne versjonsmerknadene i nettleseren. Hvis du vil slå av kontrollen ved oppstart, fjerner du merket for **Check for updates** i **Settings**.

### Om programmet

**Settings** har en **Om programmet**-del: hva CamCraft er, lenker til vedlikeholderen og kodelageret, **Version**, **Build time** og **Source commit** for bygget, lenker til merknadene om tredjepartsprogramvare og CamCraft-lisensen, og en **Contributors**-liste med offentlige GitHub-brukernavn. Listen er lagret i bygget og vises uten nettforbindelse; et bygg uten den sier fra om det. Roboter, vedlikeholderen og brukernavn på reservasjonslisten er ikke oppført. CamCraft er uavhengig av Autodesk, som eier varemerket HSMWorks.

### Temaer og skjermlesere

Båndmenyen, gruppetekstene i den, operasjonsfanene og modelltreet henter størrelser og farger fra temaet, slik at tekst og symboler er lette å lese i både Horizon Day og Teal Night. Radene i modelltreet, øyebryterne deres og radene i kontekstmenyen har tilgjengelighetsetiketter, slik at en skjermleser eller en automatisert test kan navngi dem.

Temalisten på siden **Appearance** i **Settings** har **Dark** og **Light** først, deretter de innebygde temaene med SolidCraft-utseende, for eksempel Nord, Gruvbox, Tokyo Night og SolidCraft 95. De korte temalistene (**View > Theme** og temaknappen i båndmenyen) slutter med **More themes…**, som åpner den siden. Et tema endrer vinduene, menyene og panelene; 3D-visningen beholder bakgrunnen fra Dark eller Light, slik at verktøybaner, bevegelser og advarsler vises likt i alle temaer. **Browse…** laster inn en temafil i CamCrafts eget format eller i SolidCrafts temaformat. Et tema som den aktive fargesynsmodusen ikke kan lese, avvises når du velger det, med en melding som nevner temaet ved navn ("theme not selected: ..."), og ingenting endres.

### Linjebredde og kantutjevning

Åpne **Settings** på programlinjen, og velg deretter **Graphics** for å angi hvordan visningen tegnes:

- **Line width** (1, 1.5, 2 eller 3 pt; 1.5 er standard) angir bredden på verktøybaner, høydeplan, omriss og akser. Disse linjene har alltid glatte kanter.
- **Anti-aliasing** (Off, 2x eller 4x; 4x er standard) jevner ut kantene på modeller og emne. 4x bruker mest grafikkminne; velg en lavere verdi på en treg integrert grafikkbrikke. Et antall som grafikkenheten ikke tilbyr, vises, men kan ikke velges.

Begge valgene lagres og gjelder også ved neste oppstart.

Vinduet **Settings** har en sideliste til venstre og et søkefelt som finner en innstilling på alle sider. Et valg vises med en gang, men det lagres først når du klikker på **Apply** eller **OK**. **Cancel**, eller Esc, tilbakestiller alle endringer. **Restore page defaults** setter den åpne siden tilbake til standardverdiene. Innstillingene er ikke med i angreloggen.

## Issues-kortet

**Issues card** er vinduet for informasjon og feil under visningen. Det er et kort i panelverten på lik linje med de andre, så du kan dokke det, folde det sammen og la det flyte. Et nytt oppsett starter med kortet lukket, og et lukket kort vises som en pille. Faneraden har tre faner: **Issues**, med antallet åpne problemer; **Jobs**, med antallet genereringer som kjører og venter; og **Checks**. Kortet åpnes på Issues.

### Issues

Fanen Issues har én rad for hvert åpne problem. Hver rad er et rapportkort: tittelen er årsaken i én setning, undertittelen er ordet for nivået (failed, stale, review eller note), og den har én knapp for å rette problemet. Brett ut en rad for å se detaljene; **Copy details** kopierer hele årsaken, og årsaken vises også i teksten når du holder pekeren over raden. Knappen **Report** på kortet åpner vinduet for å rapportere et problem. Knappen **Delete** på kortet sletter ingenting: et problem forsvinner når årsaken er rettet, og statuslinjen sier fra om det. Mislykkede rader kommer først, og tallet på fanen teller alle rader.

| Årsaken | Knappen | Hva det gjør |
|---|---|---|
| Verktøyet passer ikke til operasjonen | **Choose tool** | Åpner operasjonssiden ved raden Tool (verktøy) |
| Postprosessoren avviser operasjonen | **Show warnings** | Åpner operasjonssiden |
| Den siste genereringen av operasjonen mislyktes (en lagret Failed-tilstand, se [Lese en avvisning](@/guide/reference/refusals.md)) | **Regenerate** | Genererer operasjonen på nytt, slik Generate-knappen for operasjonen gjør |
| Et **Post refused**-vindu står åpent | **Show refusal** | Henter det vinduet frem foran de andre |
| Verktøybanen er utdatert | **Regenerate** | Genererer operasjonen på nytt, slik Generate-knappen for operasjonen gjør |
| Operasjonen har advarsler du bør lese | **Show warnings** | Åpner operasjonssiden |
| Operasjonen har bare merknader om innkjøring | **Show warnings** | Åpner operasjonssiden |
| En oppspenning mangler maskin | **Choose machine** | Åpner Machine-siden for den oppspenningen |

En operasjon som aldri har blitt generert, har ingen rad; modelltreet viser den som **never**. Radene leser den samme operasjonstilstanden som modelltreet, Properties-båndet og statuslinjen, så de fire er aldri uenige. Kortet er det ene stedet som oppgir årsaken til en feil: en mislykket generering åpner kortet ved raden sin, og båndet og raden i modelltreet viser til den. En rad for en avvisning blir stående etter at du har redigert dokumentet, og den legger til "The document has changed since." (dokumentet er endret siden). Raden forsvinner når en postprosessering lykkes, når du lukker **Post refused**-vinduet, eller når du åpner eller starter et annet dokument.

### Jobs

Fanen Jobs har én rad for genereringen som kjører: operasjonen, tiden den har kjørt, hvor langt den har kommet (i prosent, eller et trinn når generatoren ikke oppgir en totalsum), en fremdriftslinje og **Cancel**. Hver jobb som venter, har også en rad med **Cancel**. Cancel på en rad stopper bare den jobben, og køen fortsetter; **Cancel generation** i overlegget på visningen stopper fortsatt jobben som kjører, og forkaster køen. Under dem viser fanen de mislykkede og avviste operasjonene (hver av dem sier "see Issues" (se Issues)), en feil som ingen operasjonstilstand registrerer, med hele årsaken, og de siste genereringene som ble fullført og avbrutt. Fanetittelen teller mislykkede og avviste hver for seg, for eksempel "Jobs 0 · 1 failed". En postprosessering som kjører, har den første raden.

### Checks

Fanen Checks har tre rader: **Collision**, **Machine travel** og **Fixture**. Hver av dem viser passed (bestått), failed (ikke bestått) eller did not run (ikke kjørt). En kontroll består bare når alle operasjoner har en oppdatert verktøybane og ingenting ble funnet; ellers ble den ikke kjørt, og den sier hvor mange. Uten maskin blir kontrollene av vandring og fikstur ikke kjørt. Raden Fixture teller kroppene sine. Hvis den ikke finner noen kollisjon og hopper over en kropp, viser den **partly checked** og "Not checked: ghost (no geometry to read)." (ikke kontrollert: ingen geometri å lese). En kontroll som ikke består, vises i fanetittelen ("Checks · 1 failed"). Sperren ved postprosessering gjelder fortsatt.

### Issues-pillen

Fold sammen eller lukk kortet, så blir det til **Issues pill** nederst til venstre i visningen. Pillen viser "Issues" og deretter et symbol og antallene som tekst, for eksempel "1 failed · 1 note". Et **Post refused**-vindu som står åpent, telles for seg som "refused", slik at antallet "failed" er likt antallet mislykkede og avviste operasjoner i pillen for modelltreet. Ett klikk på pillen åpner kortet igjen. Lukkeknappen på pillen fjerner den ikke ("Issues cannot be cleared" (problemer kan ikke fjernes)): problemene forsvinner når årsakene er rettet.

<a id="a-first-toolpath"></a>

## En første verktøybane

1. **Importer en modell.** Klikk på {{ <icon name="folder-open" /> }} **Model** og velg en STL-, OBJ- eller STEP-fil. Hvis et importert gitternett har hull, har siden for modellen **Repair mesh**, som sveiser sammen hjørnepunkter, fyller hull og rapporterer hva den endret. Lukkede STL- og OBJ-skall med innovervendt omløpsretning vendes utover ved import, slik at volumkontrollene for dem bruker utsiden av delen. Et lukket STEP-skall som får manglende vegger når det gjøres om til gitternett, kan lastes inn som **Incomplete** for visning og oppspenning. Siden for det nevner hullet; alle operasjoner på det avvises ved postprosessering. Eksporter en feilfri modell på nytt, eller importer en STL; å øke fasettgrensen reparerer ikke manglende vegger.
2. **Angi emnet.** Klikk på {{ <icon name="tree-stock" /> }} **Stock**. Emnet er en boks, en sylinder eller en kopi av en modell.
3. **Plasser nullpunktsforflytningen.** Klikk på {{ <icon name="tree-wcs" /> }} **Origin** for å angi arbeidskoordinatsystemet (WCS) som programmet skrives i.
4. **Legg til et verktøy.** Klikk på {{ <icon name="tools" /> }} **Tools**, deretter på **New tool…**. Fyll inn skjæreverktøyets type og størrelse, og velg så **Add tool**. Se [Verktøy og verktøybiblioteker](@/guide/set-up/tools.md) om verktøyholdere, verktøynummer og import og eksport av `.camtools`-biblioteker.
5. **Legg til en operasjon.** Velg en fra en operasjonsgruppe, for eksempel {{ <icon name="op-face" /> }} **Face** på fanen **2D**. Siden for den åpnes med faner: Geometry, Heights, Passes, Lead in / Lead out, Feeds (matehastigheter) (og Machine for noen få typer). En type viser bare de fanene den har innstillinger for.
6. **Generer.** Klikk på {{ <icon name="act-generate" /> }} **Generate** nederst på siden. **Apply** lagrer redigerte innstillinger uten å generere; **Clear toolpath** fjerner banen, men beholder operasjonen.
7. **Kontroller den.** Bruk {{ <icon name="act-simulate" /> }} **Simulate** til å spille av programmet mot emnet, og {{ <icon name="tree-stock" /> }} **Deviate** til å sammenligne det bearbeidede emnet med modellen.
8. {{ <icon name="device-floppy" /> }} **Save** prosjektet (`.cc`) og {{ <icon name="act-post" /> }} [postprosesser](@/guide/check-and-post/posting.md) det.

Flere oppgaver: [Vanlige arbeidsflyter](@/guide/getting-started/workflows.md).

Komplette første deler på én maskin hver: [Din første del på router](@/guide/getting-started/first-router-part.md) (en routerjobb i platemateriale) og [Din første 4-aksede del](@/guide/getting-started/first-4axis-part.md) (indeksert 3+1-bearbeiding på en Tormach 770MX med en microARC 4). På den samme maskinen kan du med [Ditt første kontinuerlige 4-akseprogram](@/guide/getting-started/first-continuous-4axis-part.md) postprosessere et program som dreier A under bevegelsene med mating, og kjøre det som ledig kutt.

## Angre

Hver endring i dokumentet er en kommando, så Ctrl+Z og Ctrl+Y (Cmd+Z og Cmd+Y på macOS) går trinnvis gjennom importer, emne, verktøy, operasjonsinnstillinger og oppspenninger. Temaendringer, flytting av visningen, det å holde pekeren over noe og avspillingsposisjonen i simuleringen er ikke en del av loggen.

Før du importerer en modell, les [Enheter og koordinater](@/guide/reference/units-and-coordinates.md): en STL- eller OBJ-fil har ingen enhet, og en feil på 25.4 ganger er lett å overse.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
