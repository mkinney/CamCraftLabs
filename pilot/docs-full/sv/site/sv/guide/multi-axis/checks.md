+++
title = "Kontroller av fleraxligt arbete"
description = "Räckvidd och rörelseområde, lutningstoleransen, kollision med verktyg och verktygshållare, svängning för att indexera, och vad som nekas eller bara ger en varning."
weight = 5
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Allt som en kontroll flaggar som osäkert stoppar postningen. Kontrollerna nedan körs för fleraxligt arbete. Var och en anger vad den omfattar och vad den inte omfattar.

## Maskinkontroll: räckvidd och rörelseområde per axel

Innan ett program postas bedömer maskinkontrollen de cachade rörelserna i varje operation mot den monterade maskinens fil, en mening per problem. För lutade rörelser och rörelser med rotationsaxel säger den:

- rörelsen lutar verktyget men maskinen anger ingen lutningsbar rotationsaxel;
- rörelsen kommenderar en bokstav för en rotationsaxel som maskinen inte anger någon axel för;
- den kommenderade vinkeln ligger utanför den rotationsaxelns rörelseområde (området skrivs ut);
- en ensam rotationsaxel kring X kan inte nå positionen, bedömt utifrån verktygsaxeln;
- en C-vridning av spindeln på en maskin utan C-axel, eller utanför dess rörelseområde.

En maskin som inte anger något rörelseområde för en axel kontrolleras inte för det ("the unstated-limit law" (regeln om ej angiven gräns)). Kontrollera talen i din maskinfil mot maskinens manual. Om antalet problem överskrider rapportens maxantal räknas resten.

Ett nekande på grund av rörelseområdet på en AC-maskin anger programmets ursprungliga rörelse, så att du kan hitta den i verktygsbanan.

## Lutningstolerans

Reglerna för räckvidd behandlar ett verktyg som upprätt när dess lutning från +Z är inom 1e-9 radianer (`UPRIGHT_TILT_RAD`). En rörelse som lutar enbart på grund av flyttalsbrus (omkring 1e-10 grader, som en roterad uppställning kan ge) bedöms därför som upprätt och ger ingen falsk kollision med verktygshållaren. En verklig lutning som är större än så följer den bana i koden som gäller för lutat verktyg.

## Kollision med skaft, verktygshållare och fixtur

Längs lutade rörelser kontrollerar verifieraren verktygets skaft och verktygshållare mot det oskurna detaljämnet och detaljen, och fixturbanden mot verktyget, i varje rörelses position. En träff rapporteras som en skaftträff (en gång per rörelse). Shank avoid i de 5-axliga operationerna flyttar positionen bort från en sådan träff inom konen för Max tilt innan den rapporteras.

En Rotary Flow på en vridande A-axel får inte längre ett falskt nekande "spindle housing strikes a fixture" (spindelhuset slår i en fixtur) när den radiella positionen korsar A-linjens ekvator.

## Uppspelning på en rotationsaxel som vrider arbetsstycket

På en maskin med en rotationsaxel som vrider arbetsstycket (till exempel ett A-bord) ritar simuleringsuppspelningen den verkliga kinematiken. Detaljen, detaljämnet och fastspänningsdonen vrids kring den angivna rotationsaxelns linje. Verktyget förblir upprätt. Tidigare versioner ritade verktyget svängt kring sin egen spets. Detta är bara en ändring av visningen: ingen kontroll läser den. Det spårade detaljämne som uppspelningen visar i stället för den vanliga lådan för detaljämnet vrids också med arbetsstycket, så lådan, detaljen och det spårade detaljämnet efter skärning står i samma referensram, i stället för att detaljämnet står kvar medan detaljen vrids.

## Uppspelning på en maskin med lutningsbart huvud

På en maskin med lutningsbart huvud där den ena rotationsaxeln bär den andra skriver postprocessorn, och rörelseområdeskontrollen bedömer, de vinklar för de rörliga lederna som den lutningsbara kedjan löser ut. Simuleringens återuppspelning läser samma lösning: rotationsaxelns band och sträckornas tider använder ledvinklarna, och avläsningen vid uppspelningskontrollerna anger dessa vinklar, inte strömmens A- och B-bokstäver. En maskin utan lutningsbar kedja är oförändrad. Detta är endast en uppskattning för visning och tid; de postade orden ändras inte.

<a id="index-swing"></a>

## Svängning för att indexera

Innan en rotationsaxel som vrider arbetsstycket (ett A- eller B-bord) börjar indexera gör postprocessorn en återdragning av verktyget till maskinens säkra Z. Postningsspärren kontrollerar sedan att verktygsspetsen på den höjden går fri, med en marginal på 5 mm, från den radie som detaljämnet, detaljerna och fastspänningsdonen som vrids med rotationsaxeln sveper kring rotationsaxelns linje. Vid för litet säkerhetsavstånd nekas postningen, och meddelandet anger vid namn vad det gäller.

- Den behöver rotationsaxelns `nose_to_axis` (avståndet från spindelns nos till centrumlinjen vid säkert Z) i maskinfilen. Ett ej angivet eller ogiltigt värde leder till nekande, eftersom spärren inte kan visa att vridningen går fri.
- Den mäter svepningen från uppställningens vridpunkt: en punkt på rotationsaxelns linje (för två rotationsaxlar som vrider arbetsstycket, punkten där deras linjer möts). En uppställning anger var origo för dess arbetsstyckskoordinatsystem (WCS) ligger i förhållande till den vridpunkten: WCS-origo minus vridpunkten, i mm längs dokumentets axlar. `[0, 0, 0]` anger att origo ligger på vridpunkten.
  - **På uppställningssidan.** Klicka på uppställningens rad **Machine**. Under raderna för rotationsaxelns centrumlinje visar **WCS origin from the rotary pivot** `not stated` tills uppställningen anger värdet. Markera **This setup states its WCS origin from the rotary pivot**: värdet börjar på X 0, Y 0, Z 0 (origo på vridpunkten), och sidan anger det. Skriv in ett annat X, Y eller Z i fälten, i dokumentets enhet. Varje ändring är ett ångrasteg, och om du avmarkerar rutan rensas värdet. Ett fält avvisar text som inte är ett ändligt tal, och ett värde över 100000 mm, och anger varför; värdet förblir som det var.
  - **Via MCP.** `set_setup_wcs_from_pivot` tar `[x, y, z]`, och `null` rensar värdet. En koordinat som inte är ändlig eller är över 100000 mm, och ett anrop som inte ändrar något, avvisas. `get_rotary_stack` läser tillbaka värdet som `stated_wcs_from_pivot`.

  Kontrollen av det som sveper runt mot monteringsytan och fasta fixturer (nedan) använder samma vridpunkt. Postprocessorn avvisar en uppställning som inte anger något (`rotary pivot not stated`): en avläsning kring origo för arbetsstyckskoordinatsystemet (WCS) kan bli för hög eller för låg när arbetsstyckets nollpunkt ligger på detaljämnets ovansida eller på en platta.
- Den bedömer en vågrät rotationsaxellinje (A kring X, B kring Y). En lodrät (C) behåller alla höjder. En lutande linje avvisas med ett meddelande som namnger den.
- Den gäller inte en rotationsaxel som bär huvudet (ett lutningsbart huvud).

Spärren kontrollerar också det som sveper runt mot rotationsaxelns monteringsyta och fasta fixturer. Maskinens `axis_to_table` anger avståndet från rotationsaxelns centrumlinje till dess monteringsyta. En kollision gör att postningen avvisas. En monteringsyta vars höjd inte är angiven, eller fasta ståldelar som radiekontrollen inte kan bedöma, ger ett namngivet resultat "not judged" (inte bedömt). Kontrollera själv dessa säkerhetsavstånd; "not judged" (inte bedömt) är inte ett godkännande av säkerheten.

## Avvisas eller ger bara en varning

| Villkor | Resultat |
|---|---|
| Lutning på en maskin utan lutningsbar rotationsaxel | Avvisas av maskinkontrollen och postprocessorn |
| Rotationsaxelns vinkel utanför maskinens rörelseområde | Avvisas |
| Lutning (lutningsbar axel) utanför de indexerade eller simultana lägen som den valda postprocessorn stöder | Avvisas av postprocessorn; en räknad varning blockerar postningen |
| För litet säkerhetsavstånd vid indexeringssvängningen, eller `nose_to_axis` inte angivet | Avvisas med ett meddelande som namnger orsaken |
| Skaft eller verktygshållare inne i detaljen eller detaljämnet | Varning som blockerar postningen |
| Materialsimulering av ett program med vinklade verktygslägen | "Not judged" (inte bedömt), uttryckligen angivet: kolumnmotorn kan inte bedöma ett lutat verktyg, så inget godkännande utlovas |
| Det som sveper runt mot en angiven monteringsyta eller en fast fixtur som spärren kan bedöma | En kollision gör att postningen avvisas; okänd geometri ger "not judged" (inte bedömt) |
| Angiven spindelkropp mot fixturgeometri | En upptäckt kollision blockerar postningen |
| Spindeln eller hela maskinkroppen mot detaljen och detaljämnet | Kontrolleras inte av kontrollen mellan spindel och fixtur |

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
