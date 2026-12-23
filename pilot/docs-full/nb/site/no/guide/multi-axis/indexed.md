+++
title = "Indeksert bearbeiding: 3+1 og 3+2"
description = "Drei roteringsaksen til en fast vinkel, og ta deretter snitt med vanlige 3-akseoperasjoner."
weight = 2
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Ved indeksert bearbeiding holdes roteringsaksene i ro mens verktøyet skjærer. Verktøyet eller delen holdes i én orientering under hele operasjonen, så selve snittet er vanlig 3-aksebearbeiding. Bruk det for flere flater på én del i én oppspenning, for å nå en skråstilt flate og for kortere verktøy på dype detaljer.

CamCraft har én kontroll for begge typene: gruppen **Tilted plane (3+2)** på en plan operasjon. Det er ikke en egen maskinmodus.

## Slik setter du det opp

1. Monter en maskinfil med den roteringsaksen du trenger (se [listen over medfølgende filer](@/guide/multi-axis/_index.md)).
2. Legg til en plan operasjon. Disse godtar tiltingen: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer og Circular. Boring, 3D- og flerakseoperasjonene, dreiing, Trochoidal Slot, Probe og Plasma har ingen tilting.
3. Huk av for **Tilted plane (3+2)** i egenskapene til operasjonen. Angi **Tool axis A** og **Tool axis B** (grader) og **Plane origin** X, Y og Z (punktet som snittplanet er forankret i, i mm i verdenskoordinater). A er begrenset til -90..90 og B til -180..180 når kommandoen opprettes; alt annet avvises. C overlates til maskinen.
4. Hver bevegelse i operasjonen holder den ene stillingen. Operasjonens valg, forskyvninger og begrensninger leses i det tiltede planet, med planets egne X og Y.

Hver operasjon har sin egen tilting, så én oppspenning kan inneholde flere indekseringer: angi en annen tilting på hver operasjon. Å endre tiltingen er en vanlig parameterendring som kan angres.

**3+1** er en tilting med A angitt og B på null på en maskin med ett A-bord (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** angir både A og B på en maskin med to roteringsakser (`tilthead.mch`).

## Nullpunktsforflytningen ved hver indeksering

På en maskin med roteringsakse i bordet plasseres nullpunktsforflytningen i oppspenningens koordinatsystem, og den indekserte postprosessoren dreier bordet om senterlinjen til roteringsaksen. `tormach.cps` og `haas.cps` skriver den tiltede banen i det indekserte koordinatsystemet, så Y0 og Z0 for nullpunktsforflytningen må ligge på A-senterlinjen; begge sier dette i en merknad ved den første indekseringen. Kontrollen av indekssving bygger på samme antakelse: WCS-origo ligger på linjen til roteringsaksen. En oppspenning der WCS-origo er et annet sted (en første side med arbeidsnullpunktet på toppen av emnet), oppgir hvor langt origo er fra dreiepunktet, og kontrollen måler derfra ([Indekssving](@/guide/multi-axis/checks.md#index-swing)).

Hvordan en indeksering postes, avhenger av postprosessoren:

- `tormach.cps` skriver A alene, som `G0 A..` etter en retur til maskinens sikre Z, i starten av en seksjon. På en indeksert flate skriver den ikke noe A-ord på en skjærende bevegelse. Den avviser en B- eller C-tilting, en A utenfor oppgitt vandring, en bue under tilting (en tiltet bane består av korder), en annen bevegelse enn en rett `G0` / `G1` som dreier A, og en tilting på en maskin uten A om X. En A som dreier inne i en operasjon, skrives i `G93` (se [Kontinuerlig 4-akset](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` skriver A på samme måte, som `G53 G0 Z` til maskinens sikre Z og deretter `G0 A..` alene, i starten av en seksjon, med `M11` før og `M10` etter når valget **Use rotary brake codes** er på. Den dreier A tilbake til 0 på slutten av programmet. Den avviser en B- eller C-tilting, en A utenfor oppgitt vandring, en bue, en fast syklus eller en touch-probe-bevegelse enten på en indeksert A eller når bevegelsen dreier A, en A som dreier inne i en operasjon på en maskin som ikke oppgir noen A-hastighet, og en tilting på en maskin uten A om X. En A som dreier inne i en operasjon, skrives i `G93` (se [Kontinuerlig 4-akset](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` og `doosan-dnm.cps` med `machine.rtcp` satt til true aktiverer `G43.4` og skriver vinklene (se [Maskiner, kinematikk og TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` støtter indeksert AC-arbeid av typen bord-bord med oppmålte pivotdata. Den avviser simultan bevegelse i roteringsaksene. Bruk eksempeltrunnionen først etter at de oppdiktede dimensjonene er erstattet med målte verdier.
- Andre postprosessorer avviser tiltingen.

## En DXF i en 3+2-oppspenning

Når en andre oppspenning overtar emnet fra modellen og dreier det med en delinnretting (for eksempel A -90), står den gamle toppflaten på emnet på høykant. `import_dxf` inn i den oppspenningen legger profilen på oppspenningens eget toppplan: høyden er den høyeste Z-verdien til det dreide emnet i oppspenningens koordinatsystem, som er emnetoppen som `get_job` viser. Planet må være flatt i oppspenningens koordinatsystem, så dreiningen er bare om Z. XY-origoet og dreiningen om Z er de som emnet hadde før innrettingen, så innrettingen flytter ikke profilen. Et emne fra modellen som er tiltet uten en innretting som forklarer tiltingen, og et emne uten en endelig topp, avvises, og meldingen navngir dem. `import_svg`, `insert_text` og `insert_outline_text` oppgir samme årsak når emnet ikke har en flat topp. Et oppreist emne og hver vanlige 3-aksede oppspenning beholder plasseringen sin.

## Hva som kontrolleres

- Maskinkontrollen ved posting: en tilting på en maskin som ikke oppgir noen tiltende roteringsakse, en vinkel utenfor vandringen til en roteringsakse, og en stilling som maskinens eneste roteringsakse ikke kan nå, blir hver navngitt og blokkerer posten.
- Verktøykorrigering i styringen følger ikke med på en tiltet 2D-kontur: velg **In computer**.
- Verktøyskaft og holder mot delen og fiksturene langs tiltede bevegelser.
- Indekseringssvingen: se [Kontroller](@/guide/multi-axis/checks.md).

![Usikkert CamCraft-eksempel på indeksert planfresing med advarsler om innskjæring over et rektangulært arbeidsstykke](../../../images/guide/op-indexed-3plus2.png)

**Usikkert eksempel. Må ikke postes eller maskineres.** Skjermbildet viser en tidligere bane for `Indexed Face1` i `examples/guide-multiaxis.camproj`. Det viser **30 advarsler om innskjæring** der fresen trenger inn i den beskyttede ferdige overflaten, og **1 advarsel om for lav første forflytning**. Etter et verktøyskifte kan den første forflytningen krysse en hvilken som helst del av emnet. I skjermbildet ligger det høyeste hjørnet 11.114 mm fra planets origo langs den tiltede verktøyaksen, og høyden for sikkerhetsavstand er bare 10 mm langs den aksen.

Den lagrede operasjonen setter nå høyden for sikkerhetsavstand til 34 mm og Top Z til 30 mm, med en kuttdybde på 1.5 mm. I operasjonens høydereferanse ligger det høyeste hjørnet på emnet på 31.114 mm. Det første snittet fjerner høyst 1.114 mm av emnet, og høyden for sikkerhetsavstand er over dette hjørnet. Den regenererte banen har fortsatt **51 advarsler om innskjæring** der den krysser den beskyttede ferdige overflaten. Post avviser prosjektet så lenge disse advarslene står.

For en oppspenning til maskinering må du sette høyden for sikkerhetsavstand over emnet og alle fiksturer. Rett inn det tiltede planet og dets origo mot den tiltenkte flaten, og korriger deretter snittdybden og skjærebegrensningen slik at fresen går klar av den beskyttede ferdige modellen. Regenerer verktøybanen, og kontroller at det ikke er noen advarsler om innskjæring eller kollisjon før posting eller maskinering. Et program med tiltet stilling som emnesimuleringen rapporterer som "not judged" (ikke vurdert), har ikke bestått en sikkerhetskontroll. Se [Kontroller](@/guide/multi-axis/checks.md).

## Oppskrift: en tresidig blokk, 3+1

På en maskin med et A-bord (for eksempel filen for Tormach microARC 4).

1. Spenn fast blokken på roteringsaksen, og plasser nullpunktsforflytningen på senterlinjen til aksen.
2. Op 1: 2D-lomme eller planfresing på toppen, uten tilting (A0).
3. Op 2: kopier den, kryss av for **Tilted plane (3+2)**, A = 90, B = 0, og sett Plane origin (planets origo) til punktet på den flaten.
4. Op 3: det samme med A = -90.
5. Kjør hver operasjon, og deretter Post.

På et bord med én A-akse når denne innstillingen for tiltet plan A-vinkler fra -90 til 90 grader. For å nå den motsatte flaten må du bruke en andre oppspenning med delinnrettingen **Flip over X**. Bruk plane operasjoner uten tiltet plan i den innrettede oppspenningen; å kombinere oppspenningsinnretting med et tiltet plan blir avvist.

## Oppskrift: et skrått hull, 3+2

Drill-operasjonen i CamCraft har ingen tilting, så et hull som ikke er loddrett, skjæres som en sirkel: på en maskin med tilthode legger du til en **Circular**-operasjon (en sirkulær lomme om et oppgitt senter og en oppgitt radius), krysser av for **Tilted plane (3+2)**, setter A og B slik at verktøyaksen går langs hullet, setter Plane origin (planets origo) i punktet der hullet begynner på flaten, og setter dybden. En boresyklus i vinkel er ikke implementert.

## Ikke implementert

- Tiltede boresykluser.
- Vurdering av et tiltet program i emnesimuleringen: et program med tiltet stilling rapporteres uttrykkelig som "not judged" (ikke vurdert) i stedet for å bli vurdert som om verktøyet sto loddrett. Kontrollene av rekkevidde og skaft ovenfor kjøres fortsatt.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
