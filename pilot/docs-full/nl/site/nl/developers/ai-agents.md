+++
title = "Bijdragen met AI-agents"
description = "Aan de slag met Claude Code aan CamCraft, de weg van issue tot merge, en wat we hebben geleerd van agents op meerdere machines."
weight = 5
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

De meeste wijzigingen in CamCraft worden geschreven door AI-codeeragents (Claude Code, Codex en andere) die bijdragers op hun eigen machines draaien. Deze pagina gaat over de praktijk: hoe u begint, hoe het werk van een issue naar `main` gaat, en de valkuilen die we zijn tegengekomen. De regels zelf staan in [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); waar deze pagina en `AGENTS.md` van elkaar verschillen, heeft `AGENTS.md` gelijk.

Vragen en afstemming gaan via de [CamCraft Discord](https://discord.gg/bBWjkAgX5).

## Uw eerste uur

1. **Zeg hallo** op de [CamCraft Discord](https://discord.gg/bBWjkAgX5): welke CNC-machine u hebt en waaraan u zou willen werken.
2. **Wat u nodig hebt:**
   - een GitHub-account en de [GitHub CLI](https://cli.github.com/), aangemeld (`gh auth login`) - agents gebruiken deze om issues te lezen en PR's te openen;
   - [Rust](https://rustup.rs/) stable en `git`; op Linux heeft de GUI-build ook `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` en `libx11-dev` nodig (namen in Debian/Ubuntu);
   - een AI-codeeragent. Claude Code vereist een betaald Claude-abonnement of API-tegoed; een Pro-abonnement is genoeg om te beginnen, bij intensiever gebruik is een Max-abonnement wenselijk. Andere agents (Codex en dergelijke) werken ook - ze lezen dezelfde `AGENTS.md`;
   - vrije schijfruimte: ongeveer 30 GB om te beginnen, meer per extra worktree (zie hieronder).
3. **Forken, klonen, bouwen:** fork `NeoTech/Camcraft` op GitHub, kloon uw fork, voeg het origineel toe als `upstream` en zie het dan draaien:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   De eerste build duurt een tijdje; latere builds zijn snel. De skill `/fork-sync` houdt de `main` en de procesbestanden van uw fork gelijk met het project.
4. **Zoek een eerste issue:** open, niet-geclaimde bugs met een label voor een kleine inspanning - [P3/P7-bugs, inspanning laag of gemiddeld](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Lees het issue en de reacties erop en claim het dan met een reactie.
5. **Vraag uw agent om het te doen:** in Claude Code voert `/work-issue <number>` de hele onderstaande werkwijze uit. Lees de concept-PR van de agent voordat u deze als gereed markeert.

## Aan de slag met Claude Code

1. Installeer [Claude Code](https://claude.com/claude-code) en een stabiele Rust-toolchain en fork en kloon daarna de repository.
2. Start Claude Code in de kloon. Het leest `AGENTS.md` automatisch, en de projectskills in `.claude/skills/` zijn beschikbaar als slash-commando's:
   - `/work-issue` - claim één issue, maak een branch vanaf de nieuwste `main`, los het op met een test die de oplossing vastlegt (pinning test), draai de snelle gate en open een concept-PR.
   - `/gh-issues` - issues lezen, aanmaken en bijwerken op de manier die het project verwacht.
   - `/gate` - een niveau van de test-gate draaien.
3. Optioneel: CamCraft heeft een MCP-server (`camcraft-cli mcp`), zodat een agent een CAM-document zonder gebruikersinterface kan aansturen om een bug te reproduceren of een resultaat te controleren ([AI en automatisering](@/guide/automate/ai.md)).

Een goede eerste taak is een `P3`- of `P7`-issue met `effort:low` of `effort:medium`. Bugs (`P1`-`P3`) zijn altijd het meest welkom.

## Van issue tot `main`

1. **Kijk eerst wat er openstaat.** Zoek voordat u begint in de open PR's en issues naar dezelfde wijziging: een ander nummer voor dezelfde bug, of een PR die dezelfde bestanden wijzigt (`gh pr list --state open --json number,title,files`). Als iemand er al mee bezig is, reageer dan daar in plaats van een tweede exemplaar te beginnen - twee PR's voor één wijziging kunnen niet allebei worden gemerged.
2. **Kies en claim.** Open issues vormen de werklijst, geordend op prioriteit (`P1` eerst; `P?` is gepauzeerd, blijf daarvan af). Claim een issue met de reactie `claimed: <who> · <plan>` - een reactie geldt als claim. Lees eerst de reacties: een nog geldende claim van iemand anders betekent dat het issue bezet is.
3. **Maak een branch vanaf de nieuwste `main`**, één issue per branch, bij voorkeur één git-worktree per issue.
4. **Los het op met een vastleggende test (pinning test)** - een test die vóór de oplossing faalt en erna slaagt. Draai de snelle gate: `cargo xtask gate quick --base main`.
5. **Open een concept-PR.** De beschrijving wordt door reviewers gecontroleerd, dus zet er de eerste keer alles in:
   - wat er is gewijzigd, de meetwaarden (getallen, vóór en na), de namen van de vastleggende tests en wat *niet* is uitgeprobeerd;
   - `Changelog:` met één regel (of `none` voor documentatie/tests);
   - `Fixes #N` (of `Refs #N` voor gedeeltelijk werk);
   - `Process change: yes` als u een procesbestand hebt aangeraakt (`AGENTS.md`, `.claude/`, `xtask/`, de gate-scripts);
   - **screenshots van vóór en na** voor elke zichtbare wijziging in de gebruikersinterface, als afbeeldingen op een branch van uw fork die alleen afbeeldingen bevat (nooit in de PR-branch zelf);
   - een reden voor elke nieuwe testbinary op het hoogste niveau (of voeg de test toe aan een bestaande testsuite).
6. **Markeer de PR als gereed** wanneer de gate groen is en de beschrijving volledig is.
7. **Review.** De reviewers van het project controleren de PR: ze bouwen deze samengevoegd met `main`, draaien de tests die de PR raakt en toetsen deze aan de projectregels. Wijzigingen die invloed kunnen hebben op geposte G-code, botsingen, simulatie of geometrie krijgen een grondigere veiligheidsreview. Bevindingen komen terug als reactie op de PR; verhelp ze op dezelfde branch met een gewone push (nooit force-push).
8. **Merge.** Zodra de review geen bevindingen meer oplevert, mergen de maintainers de PR. Als `main` is opgeschoven en uw PR conflicten heeft, merge dan `main` in uw branch wanneer daarom wordt gevraagd - u hoeft niet achter elke merge aan te gaan.

**Een reeks begint met zijn opzet.** Als een feature meerdere gestapelde PR's nodig heeft, open dan eerst de eerste en vermeld dat deze een reeks begint. Wanneer die eerste PR een vorm vastlegt waarop andere voortbouwen (een type, een bestandsformaat, een API, een veld in het projectbestand), krijgt deze een ontwerpreview voordat de latere delen worden opgenomen - dat is goedkoper dan vijf PR's herwerken.

Ontbrekende administratie (screenshots, `Process change:`, `Changelog:`) is de meest voorkomende reden voor een tweede reviewronde. Tien seconden aandacht voor de beschrijving bespaart een uur opnieuw reviewen.

## Tips en valkuilen

- **Schijfruimte.** Elke worktree heeft een eigen `target/`: 10-25 GB voor een normale build, en 150-200 GB zodra de zware testreeksen (heavy lanes) in releasemodus erin zijn gedraaid. Verwijder een worktree zodra de PR ervan is gemerged (`git worktree remove`) en houd de vrije ruimte in de gaten als u meerdere agents draait.
- **Compilatiecache.** [sccache](https://github.com/mozilla/sccache) maakt een nieuwe worktree goedkoop: `cargo xtask gate` gebruikt het automatisch wanneer het op `PATH` staat. Stel `CARGO_TARGET_DIR` nooit in (dat breekt de cache tussen worktrees en vermengt crates tussen gelijktijdige builds). Als builds blijven hangen, kan een sccache-server zijn vastgelopen: voer `sccache --stop-server` uit en bouw opnieuw.
- **Eén gate per checkout.** Haal geen wijzigingen op (pull) en wissel niet van branch in een checkout terwijl daar een gate draait; geef elke gelijktijdige taak een eigen worktree.
- **Lange commando's.** Builds en gates duren minuten. Draai ze op de achtergrond (of in een subagent) in plaats van de sessie te blokkeren.
- **Fouten die niet van u zijn.** Als een zware test faalt, controleer deze dan eerst op een ongewijzigde `main`: een fout die ook op `main` optreedt, blokkeert uw PR niet.
- **Windows.** De repository legt LF-regeleinden vast (`.gitattributes`). GPU-tests van de gebruikersinterface kunnen onbetrouwbaar zijn op laptops met een hybride GPU (twee grafische adapters).
- **macOS.** Het standaard APFS-volume is niet hoofdlettergevoelig: tests die bestanden aanmaken waarvan de namen alleen in hoofdletters en kleine letters verschillen, gedragen zich daar anders.

## Meer dan één computer

Agents laten zich goed over meerdere machines opschalen als elke machine een eigen kleine takenpool draait:

- **Een wachtrij per machine.** Een tekstbestand met taken (`work N`, `review N`, `fixup N`) en een maximumaantal gelijktijdige taken; een lus start de volgende taak wanneer er een plek vrijkomt. Een coördinerende sessie vult de wachtrijen via SSH.
- **Eén worktree en één `target/` per taak.** Gedeelde buildmappen beschadigen elkaar.
- **Voorkom dubbel werk.** Controleer voordat u een review of een fix in de wachtrij zet, of er niet al een andere machine mee bezig is voor dezelfde PR en commit. Twee reviewers in één worktree overschrijven elkaars werk.
- **Stem de taak af op de machine.** Grote PR's (gates met 1,000+ (duizend of meer) teststappen) horen op de snelste machines; kleine reviews kunnen overal draaien.
- **Doseer de abonnementen.** Geef elk AI-abonnement een weekbudget en spreid dat over de week, zodat een drukke dag het niet uitput; stuur goedkoop werk (triage, rondes langs de issues, onderzoek) naar goedkopere modellen.

## Subagents gebruiken

- Laat **subagents** gates, reviews en onderzoek uitvoeren terwijl de hoofdsessie verder plant; hun resultaten komen terug als een korte samenvatting.
- **Review nooit uw eigen wijziging** met de agent die ze heeft geschreven - een onafhankelijke reviewer vindt wat door de context van de auteur verborgen blijft.
- Gebruik het **sterkere model voor veiligheidskritisch werk** (gereedschapsbanen, postprocessors, simulatie, geometrie) en goedkopere modellen voor controles van het papierwerk en triage.
- Houd de opdrachten aan subagents specifiek: het nummer van de issue of PR, wat er gecontroleerd moet worden en waar niet aan gezeten mag worden.

## Geen programmeur? Manieren om te helpen zonder agent

### De issues vormen de backlog

Elk stuk werk aan CamCraft is een openstaande [GitHub-issue](https://github.com/NeoTech/Camcraft/issues): bugs, functies, onderzoek, documentatie. Er is geen aparte roadmap. Dat betekent dat hulp in de issuelijst terechtkomt, zelfs zonder code te schrijven:

- **Lees en reageer.** "Ik zie dit ook, op <machine>, in versie X" of een model dat het probleem laat zien, maakt een issue gemakkelijker op te lossen en schuift het hogerop.
- **Dien goede issues in.** Gebruik de sjablonen (bug, gereedschapsbaan, UI/UX, functie). Een goed bugrapport bevat: wat u deed, wat er gebeurde, wat u verwachtte, de CamCraft-versie, uw machine en besturing, en het projectbestand (`.cc`) of het model als u dat kunt delen. Eén probleem per issue.
- **Controleer oplossingen.** Wanneer een issue "fixed in PR #N" (opgelost in die PR) vermeldt, is het echte hulp om de oplossing op uw machine te proberen en het resultaat in een reactie te melden.

### Draag bij met ontwerpen

Teststukken zijn waardevol: echte vormen vinden echte bugs. Als u stukken ontwerpt (in SolidCraft of een ander CAD-programma):

- Deel **uw eigen** modellen, of modellen waarvan de licentie dat toestaat, bij de issue waarin ze een probleem laten zien (voeg een STEP-bestand toe, of het `.cc`-project met het model erin).
- Een stuk dat "gemakkelijk zou moeten zijn, maar dat CamCraft weigert of verkeerd snijdt" is het beste soort. Vermeld wat u verwachtte dat er zou gebeuren.
- Upload geen CAD-bestanden van leveranciers of gedownloade modellen waarvan de licentie delen verbiedt; beschrijf in plaats daarvan de vorm.

## Ik heb een CNC-machine - hoe krijg ik die werkend in CamCraft?

1. **Controleer wat er al is.** CamCraft levert machinebestanden in [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) en postprocessors (G-code-dialecten) in [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak en meer. Staat het dialect van uw besturing erbij, kies dan een vergelijkbaar machinebestand en stel uw slag in - u kunt vandaag beginnen.
2. **Als uw CNC-machine ontbreekt**, open dan een issue (of vraag het op Discord) met de titel `Machine: <make model>` en vermeld:
   - de besturing en de versie ervan (bijvoorbeeld "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - de slag in X, Y en Z, en inch of mm;
   - het bereik van het spiltoerental, gereedschapswisselaar of handmatige wissels, koelvloeistof, sonde;
   - welke nulpuntverschuivingen u gebruikt (G54...);
   - een kort programma waarvan bekend is dat de besturing het accepteert, dat u met de hand hebt geschreven of uit de handleiding van de besturing hebt overgenomen.
3. **De eerste snede is een lege snede.** Voer elk nieuw programma boven het stuk uit (of in de simulator van de besturing) voordat u metaal of hout gaat snijden, en meld wat de besturing deed - alarmen, de regel waarop ze stopte, alles wat onverwacht was.

## Cleanroom: wat we wel en niet kunnen gebruiken

CamCraft is een cleanroomproject: het is uitsluitend gebouwd op basis van openbare normen, handleidingen van besturingen en machines, algemene verspaningskennis en onze eigen tests - nooit op basis van de code of uitvoer van een ander CAM-product. Daardoor blijft het project vrij te gebruiken en te delen. In de praktijk:

- **Welkom:** uw eigen modellen en projectbestanden; programma's die u met de hand hebt geschreven; handleidingen van besturingen en machines; openbare G-code-referenties (RS-274, ISO 6983); metingen en foto's van uw eigen machine.
- **Stuur het volgende niet:** G-code of postprocessors die door een ander CAM-programma zijn gemaakt (bijvoorbeeld Fusion 360 of HSMWorks), hun gereedschapsbibliotheken, schermafbeeldingen van hun dialoogvensters of tekst die uit hun helpfunctie is gekopieerd. Zelfs als voorbeeld van "zo zou het eruit moeten zien" kunnen we het niet lezen. Beschrijf in plaats daarvan in uw eigen woorden het gedrag dat u wilt.

## Uw agent helpt met meer dan code

Vraag het de agent, in gewone woorden, telkens als iets in de weg zit:

- **Leg een stap uit.** "Wat vraagt deze reviewopmerking mij te doen?", "Wat betekent deze foutmelding?", "Loop deze issue met mij door."
- **Schermafbeeldingen.** De agent kan een schermafbeelding bijsnijden tot het gedeelte dat ertoe doet, of een CamCraft-paneel zonder zichtbaar venster renderen via het UI-testharnas - handig voor de voor/na-afbeeldingen die bij een UI-wijziging nodig zijn.
- **Schrijf het uit.** Maak van wat u zag een duidelijk bugrapport, een PR-beschrijving of een reactie, met de details waar reviewers naar kijken.
- **Laat de handleiding voor u lezen.** Zoek het gedeelte van de handleiding van uw besturing dat ertoe doet, of controleer een kort G-code-programma regel voor regel.
- **Controleer voordat u verstuurt.** "Staat in de tekst van mijn PR alles wat de reviewers willen?"

## Als iets onduidelijk is

1. Vraag het eerst aan uw agent - die heeft de projectregels gelezen.
2. Vraag het op de [CamCraft Discord](https://discord.gg/bBWjkAgX5). Geen vraag is te klein.
3. Als deze pagina of de gids onduidelijk is, is dat een bug: meld het op Discord of open een issue. We verbeteren liever de documentatie dan dat we een helper verliezen.

## We zijn allemaal vrijwilligers

Iedereen hier geeft van de eigen tijd, en alle beetjes helpen: een reactie, een test op uw machine, een verbeterde typfout, een model dat een bug laat zien, een PR. Wees geduldig - een review kan een paar uur of een dag duren. Wees vriendelijk - ga uit van goede bedoelingen, bedank mensen en houd feedback gericht op het werk, niet op de persoon. Nieuwe helpers zijn altijd welkom.

## Veelgestelde vragen

**Ik ken Rust niet. Kan ik toch helpen?** Ja. De agent schrijft de Rust-code; u stuurt de agent, leest wat die zegt te hebben gedaan en controleert of het resultaat doet wat de issue vraagt. Voor veel hulp is helemaal geen code nodig: een build testen op uw echte machine en besturing, een model en de G-code die fout ging insturen, een postprocessor controleren aan de hand van de handleiding van uw besturing, een release uitproberen en vertellen wat u in de war bracht, of de gids verbeteren.

**AGENTS.md is lang. Moet ik het lezen?** Nee - uw agent leest het. Begin met "Uw eerste uur" hierboven. Als een review ergens om vraagt, staat in de opmerking wat en waarom.

**Ik ben bang dat ik iets kapotmaak.** U kunt `main` niet kapotmaken: elke wijziging gaat via een PR, een review en de tests, en zonder dat bereikt niets een machine. Een concept-PR die nergens toe leidt, kost niets; sluit die en probeer een andere issue.

**Mijn agent is de verkeerde kant op gegaan.** Stop de agent, bekijk wat die heeft gewijzigd (`git diff`), en stuur de agent terug of begin opnieuw op een verse branch. Houd issues klein: één bug, één PR.

**Hoeveel kost het, en hoeveel tijd?** Een kleine oplossing vraagt meestal één agentsessie en een uur of twee van uw aandacht, verspreid over een dag (de review gebeurt terwijl u andere dingen doet). Kies in het begin issues met `effort:low` of `effort:medium`; die verbruiken het minst van uw AI-abonnement.

**Mijn computer is klein of traag.** Werk aan één issue tegelijk in één worktree, installeer sccache en verwijder worktrees nadat hun PR's zijn gemerged. Testen en rapporteren helpen net zo veel als code.

**Ik heb een CNC-machine maar geen ontwikkelomgeving.** Eigenaars van CNC-machines behoren tot de nuttigste helpers: echte besturingen vangen wat tests niet kunnen vangen. Zie "Ik heb een CNC-machine" hierboven en vertel op Discord wat u hebt; we sturen kleine programma's om te controleren (altijd eerst met een lege snede of een proefrun).

**Het is me allemaal te veel. Waar begin ik eigenlijk?** Zeg hallo op Discord en vertel ons wat u hebt en wat u leuk vindt. Iemand zal u op één klein ding wijzen. Elke bijdrager hier is begonnen met één kleine issue.

## Waar u kunt praten

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) - vragen, testmachines, coördinatie.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft en SolidCraft, het open-source duo van CAM en CAD, met links naar de website, GitHub en het statusdashboard van elk project.

Met dank aan de gids voor bijdragers van SolidCraft, waarvan we de ideeën "kijk eerst wat er openstaat", "binnen enkele minuten aan de slag" en "eerste PR van een reeks" hier in aangepaste vorm hebben overgenomen (Apache-2.0).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
