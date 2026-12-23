+++
title = "Indekseret bearbejdning: 3+1 og 3+2"
description = "Drej drejeaksen til en fast vinkel, og tag derefter snit med almindelige 3-aksede operationer."
weight = 2
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Ved indekseret bearbejdning holdes drejeakserne stille, mens værktøjet skærer. Værktøjet eller maskindelen holdes i én orientering under hele operationen, så selve snittet er almindelig 3-akset bearbejdning. Brug det til flere flader på én maskindel i én opspænding, til at nå en skrå flade og til kortere værktøjer ved dybe features.

CamCraft har ét betjeningselement til begge slags: gruppen **Tilted plane (3+2)** på en planar operation. Det er ikke en separat maskintilstand.

## Sådan sættes det op

1. Monter en maskinfil med den drejeakse, du har brug for (se [listen over medfølgende maskiner](@/guide/multi-axis/_index.md)).
2. Tilføj en planar operation. Disse accepterer vipningen: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer og Circular. Boring, 3D-operationerne og operationerne til fleraksebearbejdning, drejning, Trochoidal Slot, Probe og Plasma har ikke nogen vipning.
3. Sæt hak ved **Tilted plane (3+2)** i operationens egenskaber. Angiv **Tool axis A** og **Tool axis B** (grader) og **Plane origin** X, Y og Z (det punkt, som snitplanet er forankret i, i verdenskoordinater i mm). A er begrænset til -90..90 og B til -180..180, når kommandoen oprettes; alt andet afvises. C overlades til maskinen.
4. Hver bevægelse i operationen holder den ene stilling. Operationens valg, forskydninger og begrænsninger aflæses i det vippede plan med planets egne X og Y.

Hver operation har sin egen vipning, så én opspænding kan rumme flere indekseringer: angiv en forskellig vipning på hver operation. En ændring af vipningen er en almindelig parameterredigering, der kan fortrydes.

**3+1** er en vipning med A angivet og B på nul på en maskine med ét A-bord (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** angiver både A og B på en maskine med to drejeakser (`tilthead.mch`).

## Nulpunktforskydningen ved hver indeksering

På en maskine med en drejeakse i bordet placeres nulpunktforskydningen i opspændingens koordinatsystem, og den indekserede postprocessor drejer bordet om drejeaksens centerlinje. `tormach.cps` og `haas.cps` skriver deres vippede bane i det indekserede koordinatsystem, så nulpunktforskydningens Y0 og Z0 skal ligge på A-centerlinjen; hver af dem oplyser det i en note ved den første indeksering. Kontrollen af indekseringssvinget bygger på den samme antagelse: WCS-referencepunktet ligger på drejeaksens linje. En opspænding, hvis WCS-referencepunkt ligger et andet sted (en første side med emnenulpunktet oven på råemnet), angiver, hvor langt referencepunktet er fra omdrejningspunktet, og kontrollen måler derfra ([Indekseringssving](@/guide/multi-axis/checks.md#index-swing)).

Hvordan en indeksering postprocesseres, afhænger af postprocessoren:

- `tormach.cps` skriver kun A, som `G0 A..` efter en tilbagekørsel til maskinens sikre Z, ved starten af en sektion. På en indekseret flade skriver den intet A-ord på en skærende bevægelse. Den afviser en B- eller C-vipning, en A ud over den angivne vandring, en bue under en vipning (en vippet bane består af korder), en anden bevægelse end en lige `G0` / `G1`, der drejer A, og en vipning på en maskine uden en A om X. En A, der drejer inde i en operation, skrives i `G93` (se [Kontinuerlig 4-akset](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` skriver A på samme måde, som `G53 G0 Z` til maskinens sikre Z og derefter `G0 A..` alene, ved starten af en sektion, med `M11` før og `M10` efter, når indstillingen **Use rotary brake codes** er slået til. Den drejer A tilbage til 0 ved slutningen af programmet. Den afviser en B- eller C-vipning, en A ud over den angivne vandring, en bue, en fast cyklus eller en sondebevægelse på en indekseret A eller en bue, cyklus eller sondebevægelse, der drejer A, en A, der drejer inde i en operation på en maskine, som ikke angiver nogen hastighed for A, og en vipning på en maskine uden en A om X. En A, der drejer inde i en operation, skrives i `G93` (se [Kontinuerlig 4-akset](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` og `doosan-dnm.cps` med `machine.rtcp` sat til true aktiverer `G43.4` og skriver vinklerne (se [Maskiner, kinematik og TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` understøtter indekseret AC-bearbejdning på bord-bord-maskiner med målte pivotdata. Den afviser samtidig bevægelse af drejeakserne. Brug kun eksempel-trunnionen, efter at du har erstattet dens opdigtede mål med målte værdier.
- Andre postprocessorer afviser vipningen.

## En DXF i en 3+2-opspænding

Når en anden opspænding overtager råemnet fra modellen og drejer det med en justering af emnet (for eksempel A -90), står råemnets gamle topflade på siden. `import_dxf` i den opspænding lægger profilen på opspændingens eget topplan: højden er den højeste Z for det drejede råemne i opspændingens koordinatsystem, hvilket er den råemnetop, som `get_job` viser. Planet skal være fladt i opspændingens koordinatsystem, så drejningen sker kun om Z. XY-referencepunktet og drejningen om Z er dem, som råemnet havde før justeringen, så justeringen flytter ikke profilen. Et råemne fra modellen, der er vippet, uden at en justering forklarer vipningen, og et råemne uden en afgrænset top afvises, og de nævnes ved navn. `import_svg`, `insert_text` og `insert_outline_text` angiver samme årsag, når råemnet ikke har en flad top. Et opretstående råemne og enhver almindelig 3-akset opspænding beholder deres placering.

## Hvad der kontrolleres

- Maskinkontrollen ved postprocessering: en vipning på en maskine, der ikke angiver nogen vippende drejeakse, en vinkel uden for en drejeakses vandring og en stilling, som maskinens eneste drejeakse ikke kan nå, nævnes hver især og blokerer postprocesseringen.
- Fræserkorrektur i styringen følger ikke med på en vippet 2D-kontur: vælg **In computer**.
- Værktøjets skaft og værktøjsholderen mod emnet og emneholderne langs vippede bevægelser.
- Svinget ved indeksering: se [Kontroller](@/guide/multi-axis/checks.md).

![Usikkert CamCraft-eksempel på indekseret planfræsning med advarsler om overskæring over et rektangulært emne](../../../images/guide/op-indexed-3plus2.png)

**Usikkert eksempel. Må ikke postprocesseres eller bearbejdes.** Skærmbilledet viser en tidligere bane for `Indexed Face1` i `examples/guide-multiaxis.camproj`. Det viser **30 advarsler om overskæring**, hvor fræseren trænger ind i den beskyttede sletbearbejdede overflade, og **1 advarsel om for lav første ilgangsbevægelse**. Efter et værktøjsskift kan den første ilgangsbevægelse krydse enhver del af råemnet. På skærmbilledet ligger det højeste hjørne 11.114 mm fra planets referencepunkt målt langs den vippede værktøjsakse, og højden for sikkerhedsafstanden er kun 10 mm langs den akse.

Den gemte operation sætter nu højden for sikkerhedsafstanden til 34 mm og Top Z til 30 mm, med en skæredybde på 1.5 mm. I operationens højdereference ligger råemnets højeste hjørne ved 31.114 mm. Det første snit fjerner højst 1.114 mm af råemnet, og højden for sikkerhedsafstanden ligger over det hjørne. Den genberegnede bane har stadig **51 advarsler om overskæring**, hvor den krydser den beskyttede sletbearbejdede overflade. Post afviser projektet, så længe disse advarsler er der.

Til en opspænding, der skal bearbejdes, skal du sætte højden for sikkerhedsafstanden over råemnet og alle emneholdere. Ret det vippede plan og dets referencepunkt ind efter den tilsigtede flade, og korriger derefter snitdybden og skærebegrænsningen, så fræseren går fri af den beskyttede færdige model. Genberegn værktøjsbanen, og kontrollér, at der ikke er advarsler om overskæring eller kollision, før du postprocesserer eller bearbejder. Et program med en vippet stilling, som råemnesimuleringen melder som "not judged" (ikke vurderet), har ikke bestået en sikkerhedskontrol. Se [Kontroller](@/guide/multi-axis/checks.md).

## Opskrift: en blok med tre sider, 3+1

På en maskine med et A-bord (for eksempel filen til Tormach microARC 4).

1. Spænd blokken fast på drejeaksen, og placer nulpunktforskydningen på dens centerlinje.
2. Op 1: 2D-lomme eller planfræsning på toppen, ingen vipning (A0).
3. Op 2: kopiér den, markér **Tilted plane (3+2)**, A = 90, B = 0, og sæt planets referencepunkt til punktet på den flade.
4. Op 3: det samme med A = -90.
5. Kør hver operation, og derefter Post.

På et bord med kun en A-akse når dette betjeningselement til vippet plan A-vinkler fra -90 til 90 grader. For at nå den modsatte flade skal du bruge en anden opspænding med justeringen **Flip over X** af emnet. Brug plane operationer uden et vippet plan i den justerede opspænding; en kombination af justering af opspændingen og et vippet plan afvises.

## Opskrift: et skråt hul, 3+2

CamCrafts boreoperation har ingen vipning, så et hul, der afviger fra lodret, udføres med snit som en cirkel: på en maskine med vippehoved skal du tilføje en **Circular**-operation (en cirkulær lomme om et angivet centrum og med en angivet radius), markere **Tilted plane (3+2)**, indstille A og B, så værktøjsaksen løber langs hullet, sætte planets referencepunkt på hullets indkørselspunkt og indstille dybden. En borecyklus i en vinkel er ikke implementeret.

## Ikke implementeret

- Vippede borecyklusser.
- Vurdering af et vippet program i råemnesimuleringen: et program med en vippet stilling meldes udtrykkeligt som "not judged" (ikke vurderet) i stedet for at blive vurderet, som om værktøjet stod lodret. Kontrollerne af rækkevidde og skaft ovenfor køres stadig.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
