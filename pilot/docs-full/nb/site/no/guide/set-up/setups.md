+++
title = "Oppspenninger"
description = "Emne, nullpunktsforflytninger, maskiner, postprosessorer og fiksturer, for hver oppspenning."
weight = 1
aliases = ["guide/setups/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

En oppspenning inneholder emnet, nullpunktsforflytningen, maskinen, postprosessoren, fiksturene og verktøyene for én fastspenning. **Create first setup** (Setup > Setups) gjør dokumentets emne og nullpunktsforflytning til en eksplisitt oppspenning. **New setup** legger til en til. En tom oppspenning uten arvet maskin bruker maskinen som er valgt med **Set as default** i Machines Library. Mislykkede og undertrykte operasjoner teller med. **Issues** forklarer standardvalg som er hoppet over eller avvist, så lenge oppspenningen er i det åpne prosjektet og ikke har noen maskin.

## Oppspenningen i prosjekttreet

Hver oppspenning vises i prosjekttreet. Klikk på oppspenningens egen rad {{ <icon name="tree-setup" /> }} for å åpne **Settings**-siden for den: om den er den aktive oppspenningen, hvor emnet kommer fra, hvordan delen er innrettet, og WCS-betegnelsen som postprosessoren skriver. Under den ligger radene for oppspenningen:

- {{ <icon name="tree-wcs" /> }} **WCS:** oppspenningens nullpunktsforflytning.
- {{ <icon name="tree-stock" /> }} **Stock:** oppspenningens emne.
- {{ <icon name="tree-op-group" /> }} **Operations:** oppspenningens operasjoner.
- {{ <icon name="tree-machine" /> }} **Machine:** oppspenningens maskin. Den kan følge dokumentets maskin eller ha sin egen. **Load machine (.mch)** laster inn en maskinfil. I nettleseren varer en maskin- eller postprosessorfil som du laster inn, bare ut økten, og den er merket **(this session)** i listene. Hvis du laster inn en fil med et maskinnavn som allerede er i bruk, men med en annen tekst, blir den avvist, og originalen er fortsatt tilgjengelig. En enkelt maskin- eller postprosessorfil på over 32 MiB blir avvist før nettleseren leser den. På en maskin som dreier arbeidsstykket på en roteringsakse, oppgir denne siden også oppspenningens WCS-origo målt fra roteringsaksens dreiepunkt, noe postprosessoren trenger: se [Indekseringssving](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** postprosessoren som oppspenningen skriver med: en innebygd postprosessor, eller **Load post (.cps)** for et eget skript.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** skrustikker, klemmer og annen emneoppspenning, importert eller plassert fra fiksturbiblioteket. Se [Emneoppspenning og fiksturer](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** verktøyene som operasjonene i denne oppspenningen bruker, i den rekkefølgen de skiftes.

![Oversikt over en oppspenning i CamCraft som viser prosjekttreet, delen, omrisset av emnet, nullpunktsforflytningen og genererte 2D-verktøybaner](../../../images/guide/setup-overview.png)

## Grupper i prosjekttreet

Modeller kan organiseres i varige **modellgrupper** i prosjekttreet. En gruppe har en fast nøkkel (`ModelGroup1`, `ModelGroup2`, ...) som aldri endres, og et visningsnavn som du kan endre. En modell tilhører høyst én gruppe, og en gruppe inneholder ingen geometri: den er aldri kilden til en operasjon, og den endrer verken emnet, simuleringen eller utdataene fra postprosessoren.

Høyreklikk på en modell, og velg under **Group** enten **Add to group…** (den tilbyr **New model group…** og de eksisterende gruppene), **Move to group…** eller **Remove from group**. Høyreklikk på en grupperad for **Rename**, **Add models…**, **Hide group** eller **Show group**, og **Delete group (keep models)**. En grupperad åpner siden Model Group; den velger gruppen og ikke medlemmene. En utvidelsesknapp på raden viser eller skjuler medlemmene. **Hide group** skjuler medlemmene i visningen i tillegg til hver modells eget øye, slik at en modell du hadde skjult, forblir skjult når gruppen vises igjen. Når du sletter en gruppe, beholdes modellene i den, og når du angrer slettingen av en modell, settes den tilbake på plassen sin i gruppen.

Grupper lagres i prosjektfilen, og en fil uten grupper er uendret. MCP-verktøyene `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` og `remove_model_from_group` gjør det samme som prosjekttreet, hver som ett angretrinn. Transformering av grupper, kopier, matriser og nestede grupper er ikke en del av denne versjonen.

<a id="place-a-dxf-profile"></a>

## Plassere en DXF-profil

En DXF-tegning er en profil på emnet i én oppspenning, ikke en volummodell. Opprett emnet først. Åpne **DXF profiles** på **Stock**-siden, og velg **Add DXF profile…**. I skrivebordsappen kan du også slippe én `.dxf`-fil på vinduet for å importere den til emnet i den aktive oppspenningen. Et slipp uten emne blir avvist: "make a stock first (Setup > Stock)" (lag et emne først). Slipp i nettleseren blir avvist; bruk skrivebordsappen til denne arbeidsflyten.

Automatiseringskommandoene `import_dxf` (MCP) og `cam.importDxf(path, { setup, units, join_tol, name })` (skript) plasserer den på toppen av emnet i emnets origo. For bokseformet og sylindrisk emne er dette origoet XY-senteret. Et emne som flyttes eller får ny størrelse, tar med seg profilen sin.

Hver profilrad har **Profile X**, **Profile Y** og **Profile angle (deg)**. Velg **Place profile** for å bruke plasseringen, **Hide profile** eller **Show profile** for å endre synligheten, eller **Delete profile** for å fjerne den. For eksempel vil X 10 mm, Y 5 mm og vinkel 90 plassere tegningen 10 mm på tvers og 5 mm på langs av emneflaten, dreid en kvart omdreining. Tilsvarende i automatiseringen er `move_dxf_profile`. Profilen blir liggende på den flaten; den har ingen egen Z-bevegelse. Import, plassering og sletting kan angres; skjuling hører til visningstilstanden.

En tegning uten enheter venter ved **DXF units** og viser bredden og høyden med begge tolkningene. Velg **Millimeters** eller **Inches** ut fra enhetene tegningen er ment å ha. **Cancel** plasserer ingenting; CamCraft gjetter aldri på enhetene. Automatiseringen avviser importen til enhetene er oppgitt. Les importsammendraget for å se hvilke DXF-elementer som er hoppet over.

To feil i en tegning gjør ikke lenger at hele omrisset går tapt. Et gjentatt hjørnepunkt i en polylinje (et segment med null lengde) hoppes over og telles i importsammendraget som "zero-length polyline segment", mens det tidligere førte til at tegningen ble avvist. En linje eller bue der endene ligger innenfor sammenføyningstoleransen, avvises alene med en melding som navngir den, og naboene kobles sammen bare der deres egne ender ligger innenfor toleransen, slik at resten av et lukket omriss beholder sløyfen sin og et større gap forblir åpent.

**Redigere kjedene i en profil.** Hver rad for en DXF- eller SVG-profil på emnesiden har to handlinger, de samme kommandoene som MCP-verktøyene, og de kan angres. Merk av kjeder, skriv inn et mållag og velg **Move chains to layer**: et nytt lagnavn oppretter laget. **Split into parts** gjør profilen om til én profil for hver del. En avvisning ("DXF profile chains not moved: ..." eller "DXF profile not split: ...") vises på siden og endrer ingenting: for eksempel et tomt lagnavn, ingen avmerket kjede eller en profil med bare én del.

DXF-importen utvider blokker. Hver INSERT plasserer linjene, buene, sirklene, splinene og ellipsene i blokken sin. Plasseringen kan flytte, dreie, skalere og speile blokken, og kan gjenta den i rader og kolonner. Nestede blokker leses ned til 8 nivåer. Ulik skalering, samt splines og ellipser i hver plasserte størrelse, blir til tangerende buer innenfor 1 µm. En blokk som inneholder seg selv, en manglende blokk og for mange kopier avvises med en melding som navngir dem. En skadet fil som skjuler en MPOLYGON eller en post for en 3D-overflate i en seksjon uten geometri, blir avvist, ikke lest uten den posten.

**Støttede operasjoner:** 2D Contour (kontur), 2D Chamfer (fas), Trace (sporing) og Engrave (gravering) kan generere fra en hel profil eller fra valgte kjeder eller lag. Chamfer krever lukkede kjeder. 2D Pocket (lomme), 2D Adaptive (adaptiv) og 2D Offset (forskyvning) krever valgte lukkede kjeder eller lag og avviser en hel profil som kilde. Slot (not) og Trochoidal slot (virvelfresing av not) krever én valgt kjede; Wire Contour (trådkontur) krever én valgt lukket kjede. Hver type beholder sine egne kontroller av verktøy, emne og geometri. Andre typer avviser generering fra profil med en melding som navngir typen. Se [DXF-profiler](@/guide/operations/operations-2d.md#dxf-profiles) for de øvrige begrensningene ved fresing. En 3D-operasjon trenger en volummodell. Høydene for modelltopp og modellbunn har ingen verdi for en profil; bruk referanser til emnet eller faste referanser.

**Filendring som bryter kompatibiliteten:** profiler krever prosjektformat versjon 71 eller nyere. En programversjon som bare leser versjon 70 eller eldre, avviser en nyere fil i stedet for å åpne oppspenningen uten profilene. Ta vare på en eldre kopi når du må gå tilbake til en eldre programversjon.

## Inntastet tekst som omrissformer

Omrisstekst lager lukkede bokstavformer i en **TrueType**-skrift. Den er forskjellig fra enkeltstrekene som brukes til å gravere tekst. En indre sløyfe i en bokstav, som hullet i O, forblir et hull. Formene lagres i prosjektet som en profil på toppen av oppspenningens emne; skriften trengs ikke for å åpne den profilen igjen.

Skrivebordsappen har ennå ingen dialogboks for omrisskrift og ingen skriftvelger. Opprett emnet først, og bruk deretter en [MCP-agent](@/guide/automate/mcp.md) som er koblet til appen, til å kalle `insert_outline_text`. Verktøyargumentene nedenfor plasserer for eksempel den venstre enden av grunnlinjen 10 mm bortover og 5 mm langs toppen av emnet, målt fra origo. Erstatt skriftens filsti med en fil på datamaskinen som kjører CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` er skriftens versalhøyde i mm, fra 0.5 til 1000. `angle` dreier grunnlinjen mot klokken, i grader, sett ovenfra. `letter_spacing` legger til et mellomrom i mm mellom bokstavene. Bruk en `.ttf`-fil eller en `.otf`-fil med TrueType-omriss. CFF-omriss, skriftsamlinger, manglende tegn, omriss som krysser eller berører hverandre, og tom tekst avvises med en melding som navngir dem. Oppspenningen må ha et emne.

Resultatet vises sammen med de andre **DXF profiles** på emnesiden. Bruk **Profile X**, **Profile Y**, **Profile angle (deg)** og **Place profile** til å flytte det som beskrevet ovenfor. Innsettingen er ett angretrinn. Når prosjektet lagres, beholdes de lukkede formene. De støttede profiloperasjonene og begrensningene deres ovenfor gjelder også for omrisstekst, inkludert regelen for overlapping av samplede områder for 2D Chamfer (fas). For eksempel kan 2D Contour (kontur) følge omrisset av en bokstav, eller 2D Chamfer kan fase den lukkede kanten; ingen av operasjonene behandler omrisset som en massiv del eller gir tillatelse til å ta snitt i en del som skal beholdes. En 2D Pocket (lomme), Adaptive eller Offset (forskyvning) rydder de valgte lukkede kjedene i bokstavene. En indre sløyfe i en bokstav (for eksempel i "O") er en øy bare når den også er valgt.

## Inntastet tekst for gravering

Skriv inn teksten på operasjonssiden for Engrave (gravering): se [Engrave: inntastet tekst](../../operations/operations-2d/#typed-text). På siden **Stock**, i gruppen for profiler, åpner **Add text…** det samme skjemaet. **Insert text** lager en profil, og handlingen kan angres; velg profilen som **Source** for en Engrave-operasjon. Kontrollen er deaktivert så lenge oppspenningen ikke har noe emne, og en avvist tekst blir stående i skjemaet slik at du kan rette den. Når du åpner eller starter et annet prosjekt, slettes tekstutkastet.

## Koblede modeller

Når en modell importeres fra en fil i skrivebordsappen, registreres en kobling til kildefilen. Når filen endres, importerer CamCraft den på nytt med den vanlige importkommandoen. Dette bevarer modellens identitet og gjør avhengige verktøybaner utdaterte. Generer jobben på nytt og verifiser den etter en endring i kilden. Som standard blir ingenting generert eller postprosessert automatisk. Importen er ett angretrinn. Angre beholder den gamle modellen til filen endres igjen. Hvis filen mangler eller ikke kan leses, beholdes modellen, og problemet meldes på statuslinjen.

For at verktøybanene skal følge med uten at du klikker, slår du på **Regenerate toolpaths when a linked model changes** på siden **Tools and import** under **Settings**. Valget er slått av som standard. Når det er på, venter CamCraft til filen har vært uendret i omtrent ett sekund, importerer den på nytt og regenererer deretter operasjonene som endringen gjorde Stale, slik **Regenerate all stale** gjør. En operasjon som var Stale før endringen, overlates til deg. En operasjon som ikke kan regenereres, beholder den gamle verktøybanen, forblir Stale og navngis på statuslinjen. Ingenting blir postprosessert eller lagret. Regenereringen er et eget angretrinn etter importen. Hvis filen endres mens en regenerering pågår, lar CamCraft den fullføre, og deretter importeres filen og det regenereres på nytt.

En modell fra en SolidCraft-fil av typen `.sc` beholder valgene sine gjennom en slik ny import der det er mulig. Et valg av en flate eller et flateutsnitt følger flaten med samme SolidCraft-navn, og et valg av en kantkjede følger kjeden som går mellom de samme navngitte flatene på hver side. Et valg følger bare med når navnene ikke etterlater noen tvil. Et valg som ikke kan følge med, blir stående som det var, rapporten fra den nye importen navngir det (en kant for eksempel som `edge 'F2:bottom | F2:side:a'`), operasjonen vises som at den må gjennomgås, og genereringen avviser fortsatt det tapte valget med en melding som navngir det.

**Save As** til en annen mappe lar hver relative kobling peke til samme fil. Før lagringen skriver CamCraft hver relative kobling på nytt i forhold til den nye mappen (`parts/x.stl` lagret fra `old/` til `new/` blir til `../old/parts/x.stl`), som ett angretrinn som legges inn i historikken bare når lagringen lykkes. En mislykket lagring setter koblingene tilbake. Absolutte koblinger og en lagring til samme mappe endres ikke, og det gjør heller ikke den første lagringen av et prosjekt som aldri har vært lagret. En kobling som ikke kan skrives relativt (en fil på en annen stasjon eller en mappe som ikke kan leses), blir til den absolutte stien. Vinduet, skriptet `cam.save` og MCP `save_project` gjør alle dette, og statuslinjen viser hvor mange koblinger som ble skrevet på nytt.

For å stoppe oppdateringer høyreklikker du på modellen i modelltreet i CamCraft og velger **Unlink from** etterfulgt av filnavnet. Angre gjenoppretter koblingen. MCP `set_model_link` kan koble til en annen sti eller fjerne koblingen. En kildefil som er flyttet, trenger en ny kobling; vinduet har ennå ingen Link to file-kontroll. Se [åpne en fil fra kommandolinjen](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Nullpunktsforflytning

Hver oppspenning har ett {{ <icon name="tree-wcs" /> }} arbeidskoordinatsystem. G54 til G59 er bare betegnelsen som postprosessoren skriver for det. Høyder som måles fra nullpunktsforflytningen, leser oppspenningens nullpunktsforflytning.

På WCS-siden godtar **Pick markers in viewport** boksmarkørene, hjørnene på delen og sentrum for runde kanter. En boksmarkør har prioritet når punkter overlapper. Et klikk på et hjørne på delen plasserer origo der; en rund kant gir sentrum sitt.

I en oppspenning for fresing deaktiverer WCS-siden **Tilt about X (roll)**, **Tilt about Y (pitch)** og knappene **Turn X+**, **Turn X-**, **Turn Y+** og **Turn Y-**, fordi fresing tar snitt langs maskinens Z-akse og genereringen avviser en nullpunktsforflytning som er vippet bort fra Z. Et hint viser til **Part alignment** på oppspenningssiden, som dreier delen i stedet. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** og **Level** forblir aktive. En inntastet verdi tas i bruk når du går ut av feltet, som ett angretrinn. På en dreiebenk forblir vippefeltene og alle seks dreieknappene aktive. Hvis en eksisterende nullpunktsforflytning for fresing allerede er vippet, varsler siden om at genereringen vil avvise den: klikk på **Level**, og drei deretter delen med Part alignment.

Justeringskontrollene i oppspenningen kan justere en del ut fra flater, akser, tre punkter eller en sylindervegg. For en sylinder velger du **Pick wall**, velger den buede veggen, velger målaksen og eventuelt vinkel eller vending, og velger deretter **Apply cylinder**. **Place origin** kan bruke en emneboks, en modellboks eller et valgt hjørnepunkt og samtidig beholde WCS-rotasjonen. Disse endringene kan angres. MCP tilbyr de samme kommandoene for sylinder og origo.

Når en akse i nullpunktsforflytningen er snudd, viser WCS-siden postprosessorens avslag for den vendingen hvis postprosessoren avviser den. Bare når postprosessoren tillater vendingen, sier siden at programmet er speilvendt. Uten noen snudd akse viser siden ingen merknad om vending.

Face (planfresing), Contour (kontur), Pocket (lomme) og 2D Adaptive kan generere valgte geometrielementer i en justert oppspenning for fresing. **3D Pocket**, **3D Adaptive** og **3D Finish** virker også der, inkludert områdekontroller og valgte begrensninger i oppspenningens koordinatramme. Ekstra områdekontroller på 2D-typene, tilting kombinert med valg i modellen og uverifiserte operasjonstyper får fortsatt avslag som navngir dem. Hold hvert valg sammen med den oppspenningen det er ment for; hvis justeringen endres, blir de berørte banene utdaterte.

<a id="carrying-stock-to-the-next-setup"></a>

## Overføre emnet til neste oppspenning

**New setup** med **Carry stock and WCS over** avkrysset starter den nye oppspenningen fra en kopi av emnet og plasseringen av nullpunktsforflytningen i den aktive oppspenningen; flytt kopien for å beskrive hvordan delen spennes opp på nytt.

Kopien lages én gang. Hvis emnet i den første oppspenningen gjøres større senere, og den nye oppspenningen fortsatt bruker sin egen, uredigerte kopi, holdes postprosesseringen tilbake: meldingen navngir begge oppspenningene og hvor langt det større emnet stikker utenfor kopien. Angi emnet i den nye oppspenningen på nytt, eller la det overta det oppspenningen før etterlater. En kopi av en kopi sammenlignes med det første emnet den kom fra. Et emne som du angir selv, sammenlignes ikke.

På Settings-siden for enhver oppspenning etter den første kan emnekilden i stedet være det oppspenningen før etterlater. Verifiseringen, restbearbeidingen og fiksturkontrollene i den oppspenningen ser da materialet den tidligere oppspenningen etterlot, ikke råemnet. CamCraft avviser det valget med en melding som navngir det, når CamCraft ikke kan verifisere overføringen, for eksempel mellom oppspenninger på ulike maskiner.

En oppspenning fra siden kan overføre det tidligere emnet gjennom enhver dreining om X, Y eller Z, ikke bare en kvart omdreining (90 grader): en vugge-tilt på 30 grader og en skrå dreining overføres også. Det som fortsatt avvises, med en melding som navngir det, er en overføring mellom oppspenninger på ulike maskiner, en dreining som speilvender delen, en overføring på en maskin som ikke er en fresemaskin, og en skrå dreining på et emne som høydefeltsimuleringen holder. For en overføring fra siden beholder søylesimuleringen en konservativ omhylling: den kan beholde ekstra materiale, men fjerner aldri materiale bare fordi oppspenningen dreide. Les merknaden om overføringen i verifikasjonsrapporten.

Når snitthistorikken er for stor til å leses nøyaktig (antall søyler ganger antall snitt overstiger ti millioner), som etter en grovbearbeiding av hele modellen, overføres en sidelengs oppspenning som søyleomhyllingen og avvises ikke. Omhyllingen er aldri mindre enn kroppen og høyst én celle større på en rotert flate, og snittene etter rotasjonen går inn i søylene. Neste oppspenning vurderes ikke lenger mot den rå blokken, så kontrollene av verktøyholder og skaft i den flagger ikke uskåret emne som delen. Ethvert annet avslag fra den nøyaktige lesingen, for eksempel ikke-endelig geometri, avviser fortsatt med en melding som navngir årsaken.

Et bokseformet emne som beholder snitthistorikken sin, beholder også de maskinerte veggene og hulrommene gjennom en dreining fra siden, enten den er en kvart omdreining eller ikke, ikke bare søylehøydene. Overføringen beholder geometrien fra verktøysveipet og leser separate materialintervaller langs de nye søylene, og senere snitt, emnebeskjæringer og videre rotasjoner beholder dem. Fiksturkontrollene bruker disse intervallene, slik at en fikstur kan berøre en ferdig vegg eller sitte i et hulrom uten en falsk kollisjon. Et senere snitt gjennom delen blir fortsatt fanget opp.

Konklusjonen beholder en overskjæring gjort før rotasjonen, selv om omhyllingen skjuler den i den nye visningen. Før overskjæringene beholdes, godskriver den de deklarerte fasene, avgradingene og merkingene i oppspenningen som forlates, også når neste oppspenning starter fra en ny blokk. Et snitt som går dypere enn den deklarerte fasen, avgradingen eller merkingen, forblir en overskjæring; en senere oppspenning kan ikke slette det.

## Kun råemne

Et emne laget fra en modell kan være et støpestykke eller et råemne som allerede slik det kommer inn, ligger lavere enn delen. Kryss av for **The source model is raw stock only (not judged as the part)** på Stock-siden når kildemodellen er dette råemnet og den ferdige delen er en egen modell. Postprosessorens kontroll av overskjæring vurderer da ikke kildemodellen som delen. En operasjon som maskinerer kildemodellen, vurderer den igjen. CamCraft sier fra med navn når et merke ikke lenger stemmer med modellen sin.

Når merket er på, vil et emne som allerede ligger lavere enn delen ved sine inngående høyder, fortsatt holde postprosesseringen tilbake, som en overskjæring. For å godta det emnet for økten må du bekrefte de arvede underskuddene: postprosessoren sammenligner da emnet den mottar, med emnet programmet etterlater, på samme simuleringsrutenett, og rapporterer som en merknad antallet celler som blir stående på sine inngående høyder, den største dybden og hvor den ligger. Et nytt eller dypere underskudd holder fortsatt postprosesseringen tilbake. Bekreftelsen er tilgjengelig via MCP: `set_raw_stock_only` med `report_inherited_deficits`. Den varer bare ut økten; når prosjektet åpnes, slettes den, mens merket beholdes.

Bekreftelsen har et snevert virkeområde. Den rapporterer de uendrede underskuddene bare for én oppreist oppspenning på den søylebaserte emnemotoren. Den klarerer dem ikke i disse tilfellene:

- emnegjennomgangen strekker seg over mer enn én oppspenning;
- en planlagt operasjon bruker en fres for undersnitt;
- programmet har en brenner: brenneren fjerner materiale som søyleemnet aldri ser;
- en touch-probe kjører i en annen oppspenning.

Et trådprogram leser aldri merknaden. Emnesimuleringen avviser et trådsnitt i alle tilfeller og navngir trådreglene, fordi det er trådreglene som verifiserer det.

Et program med bare touch-prober eller brennere gjør ingen snitt, så operasjonene i det vurderer ikke noe emne. Emnegjennomgangen vurderer det programmet, og postprosessoren avviser det med en melding som navngir det, når gjennomgangen ikke kan overføre emnet mellom oppspenningene.

Utenfor dette virkeområdet gjelder den fullstendige kontrollen av overskjæring fortsatt.

## Veiledet oppspenning: Ny oppspenning

På **Setups**-siden (**Setup > Setups**) klikker du **Guided setup…** for å åpne vinduet **Veiledet oppspenning: Ny oppspenning**. Det går gjennom fire trinn (eller to når **Set stock and WCS now** er av), og oppretter og aktiverer den nye oppspenningen i ett angretrinn:

1. **Machine**: velg **Machine** og **Post processor** for denne oppspenningen uten å endre maskinen i dokumentet eller noen annen oppspenning. Listen **Post processor** inneholder postprosessorene som støtter den valgte maskinen, og starter med maskinfilens egen postprosessor (når det er en innebygd postprosessor som støtter maskinen og er en annen enn dokumentets postprosessor). Fjern avkrysningen for **Set stock and WCS now** (på som standard) for å hoppe over sidene Stock og Work origin: oppspenningen bruker da standardverdiene, og en blokk eller et origo som er skrevet inn tidligere, tas ikke i bruk.
2. **Stock**: kryss av for **Replace stock with a block** (første oppspenning) eller **Define a block** (senere oppspenning) for å plassere en aksejustert blokk med **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** og **Bottom Z**.
3. **Work origin**: kryss av for **Place the origin at XYZ** for å angi **Origin X**, **Origin Y** og **Origin Z** og samtidig beholde den eksisterende orienteringen (bruk den vanlige editoren for valg i visningsvinduet eller endring av orienteringen).
4. **Review**: kontrollerer sammendraget av oppspenningen før **Finish**. Når du oppretter den første oppspenningen mens det finnes operasjoner som ikke er tilordnet, krysser du av for **I understand these changes affect unassigned operations** for å fortsette.

Veiledningsvinduet har fast høyde på hoveddelen og statusområdet, slik at **Back**, **Next**, **Finish** og **Cancel** holder seg på én rad. Enhver grunn til at du ikke kan fortsette, vises som et vanlig hint, ikke som en feil, og **Next** og **Finish** er primærknappene. Veiledningen i MCP-verktøyet lar postprosessoren være uangitt.

<a id="machines"></a>

## Maskiner

Arbeidsområdeknappen i Setup-gruppen monterer en innebygd maskin for fresing, dreiing, frese-dreiing, plasmaskjæring, trådgnisting, senkgnisting eller laserskjæring, og båndet viser bare operasjonene den maskinen kan kjøre. Frese-dreiing er en dreiebenk med drevne verktøy, ikke dreiing på en fresemaskin: se [Frese-dreiing](@/guide/check-and-post/machines.md#mill-turn). CamCraft leveres også med maskinfiler for flere Tormach-fresemaskiner. Vinduet **Machines**, som åpnes fra Machine-noden til en oppspenning i Browser, velger og redigerer maskinen. Siden **Library** i vinduet blar gjennom, validerer og redigerer `.mch`-maskinfiler. Se [Maskintyper](@/guide/check-and-post/machines.md) for hva hver type tillater.

Vinduet **Machines** har to sider: **This setup** og **Library**. Det åpnes på **This setup**. Library-siden har et søkefelt og kildeknappene **All**, **Shipped**, **My machines**, **In project** og **Favourites**. Tabellen under dem har én gruppe for hver maskintype: fresemaskin, dreiebenk, fres-dreiemaskin, plasma, vannskjæring, laser, trådgnist og senkgnist. **My machines** viser maskinfilene som du har lagt til. En maskinfil som du legger til (ny, kopi, import), får en stjerne, og du kan fjerne den. **Favourites** viser maskinene med stjerne; siden åpnes på den når en maskin har stjerne, ellers på **All**. Maskinen som oppspenningen bruker, blir stående i listen under hver knapp. Et søk eller en kildeknapp åpner hver gruppe som har et treff. Detaljkortet viser egenskapene til den valgte maskinen. **New...** i bunnfeltet viser maskintypene og starter en ny maskinfil av den typen. Bunnfeltet forblir synlig mens du ruller i tabellen eller kortet.

Et enkeltklikk velger en maskin for å se nærmere på den, og endrer ikke oppspenningen. Listen **Use for** øverst på siden viser navnet på den aktive oppspenningen, og knappen i bunnfeltet viser **Use for <setup>** med det navnet. Klikk på knappen, eller dobbeltklikk på en gyldig rad i tabellen som ikke er montert, for å tilordne den valgte maskinen til den aktive oppspenningen i ett angretrinn (Ctrl+Z eller Cmd+Z gjenoppretter den forrige maskinen). Vinduet kan vise en oppspenning som ikke er den aktive. Da viser Library-siden `<setup> is not the active setup`, og knappen og dobbeltklikket skriver fortsatt til den aktive oppspenningens maskin. Hvis den valgte maskinen allerede er montert, er knappen deaktivert, og `Cannot assign:` sier dette. En maskin som ikke består valideringen, viser `Cannot assign - fails validation`; grunnene til avvisningen står som rader i Issues.

Maskinlisten, holderlisten i verktøybibliotekvinduet, materiallistene i radene for skjæredata og listene over kildeverktøy og kildeholdere i verktøyveiviseren har et tekstfelt øverst i den åpne listen. Når du skriver, filtreres oppføringene (uten å skille mellom store og små bokstaver, hvilken som helst del av navnet); piltastene flytter, Enter velger, og Escape lukker listen og beholder den gamle verdien.

En maskinfil oppgir fakta som aksevandring, turtallsområde for spindelen og støtte for stiv gjenging. CamCraft kontrollerer et program mot fakta som den monterte maskinen oppgir, før det postprosesseres. En maskinfil er ingen garanti for at en virkelig maskin er trygg å kjøre: kontroller tallene i den mot håndboken for maskinen din.

## Oppspenninger på forskjellige maskiner

Oppspenninger kan ligge på forskjellige maskiner eller postprosessorer. Hver slik gruppe genereres på sin egen maskin, og Post skriver én NC-fil per maskin og postprosessor, og hver fil kontrolleres mot sin egen maskin.

<a id="setup-sheets"></a>

## Oppspenningsark

Siden Setups viser verktøyene for hver oppspenning i vekslerekkefølge, med lengder for snitt og hurtiggang og den beregnede tiden. **Export setup sheets…** skriver én tekstside per oppspenning. Postprosessering skriver dem ikke.

Hver genererte operasjon viser også sin egen beregnede tid: på raden i Browser ("est 2:06"), i statusfeltet på Properties-siden og på linjen sin under verktøyet i Tool-listen, med tiden for snitt og hurtiggang hver for seg (snittiden omfatter forsinkelsene i syklusene). En operasjon som er foreldet, mislykket, blokkert eller aldri generert, viser ingen tid ("stale" eller "-"), aldri 0. Hver verktøyrad i Tool-listen er summen av verktøyets operasjoner pluss 20 s for hver innlasting av verktøyet, vist som en egen "tool change"-linje (verktøyveksling). Så lenge en operasjon er foreldet, teller den gamle banen fortsatt med i verktøyraden, så operasjonslinjene summerer seg ikke til raden før du genererer operasjonen på nytt. Over MCP gir `get_job` for hver oppdaterte operasjon `est_s`, `est_cut_s` og `est_rapid_s` i sekunder.

Under raden for en operasjon der **Entry positions (pre-drilled)** er på, ber arket operatøren om å bore innkjøringshullene først. Med en oppdatert verktøybane som går ned i borede hull, viser det hver innkjøring: posisjonen, den laveste Z for nedstikket der, diameteren på boret og navnet og verktøyet til Drill-operasjonen. Hvis banen ikke går ned i noe boret hull (for eksempel fordi boret er for smalt), sier arket dette, og at operasjonens innkjøring blir stående. Hvis verktøybanen ikke er oppdatert, sier arket at innkjøringsposisjonene ikke er kjent: generer operasjonen. Posisjonene er stedene der en rett nedkjøring i mating i operasjonen møter en nedkjøring i en tidligere Drill-operasjon i samme oppspenning, innenfor 0.001 mm. En operasjon uten bryteren skriver ikke ut noe.

For hvilken enhet og hvilket nullpunkt hvert tall bruker, se [Enheter og koordinater](@/guide/reference/units-and-coordinates.md).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
