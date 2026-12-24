+++
title = "Bidrag med AI-agenter"
description = "Kom i gang med Claude Code på CamCraft, forløbet fra issue til merge, og hvad vi lærte af at køre agenter på flere maskiner."
weight = 5
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

De fleste ændringer i CamCraft skrives af AI-kodningsagenter (Claude Code, Codex og andre), som bidragydere kører på deres egne maskiner. Denne side handler om den praktiske side: hvordan man begynder, hvordan arbejdet går fra et issue til `main`, og de faldgruber, vi stødte på. Selve reglerne står i [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); hvor denne side og `AGENTS.md` afviger fra hinanden, er det `AGENTS.md`, der gælder.

Spørgsmål og koordinering foregår på [CamCrafts Discord](https://discord.gg/bBWjkAgX5).

## Din første time

1. **Sig hej** på [CamCrafts Discord](https://discord.gg/bBWjkAgX5): hvilken CNC-maskine du har, og hvad du gerne vil arbejde på.
2. **Det skal du bruge:**
   - en GitHub-konto og [GitHub CLI](https://cli.github.com/) med login (`gh auth login`) - agenter bruger det til at læse issues og åbne PR'er;
   - [Rust](https://rustup.rs/) stable og `git`; på Linux kræver GUI-buildet også `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` og `libx11-dev` (navne i Debian/Ubuntu);
   - en AI-kodningsagent. Claude Code kræver et betalt Claude-abonnement eller API-kreditter; et Pro-abonnement er nok til at begynde, ved tungere brug skal man have et Max-abonnement. Andre agenter (Codex og lignende) virker også - de læser den samme `AGENTS.md`;
   - ledig diskplads: ca. 30 GB til at begynde med, mere for hvert ekstra worktree (se nedenfor).
3. **Fork, klon, byg:** fork `NeoTech/Camcraft` på GitHub, klon din fork, tilføj originalen som `upstream`, og se det derefter køre:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Det første build tager et stykke tid; de senere er hurtige. `/fork-sync`-skillen holder din forks `main` og procesfiler på linje med projektet.
4. **Find et første issue:** åbne fejl, som ingen har taget, med en label for lille indsats - [P3/P7-fejl, indsats low eller medium](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Læs issuet og dets kommentarer, og tag det derefter med en kommentar.
5. **Bed din agent om at gøre det:** i Claude Code kører `/work-issue <number>` hele forløbet nedenfor. Læs agentens udkast til PR, før du markerer det som klar.

## Kom i gang med Claude Code

1. Installér [Claude Code](https://claude.com/claude-code) og en Rust stable-toolchain, og fork og klon derefter repositoriet.
2. Start Claude Code i klonen. Det læser automatisk `AGENTS.md`, og projektets skills i `.claude/skills/` kan bruges som skråstregkommandoer:
   - `/work-issue` - tag ét issue, opret en branch fra den nyeste `main`, ret det med en test, der fastlåser rettelsen, kør den hurtige gate, åbn et udkast til PR.
   - `/gh-issues` - læs, opret og opdatér issues på den måde, projektet forventer.
   - `/gate` - kør et testgate-niveau.
3. Valgfrit: CamCraft har en MCP-server (`camcraft-cli mcp`), så en agent kan styre et CAM-dokument uden brugerflade for at genskabe en fejl eller kontrollere et resultat ([AI og automatisering](@/guide/automate/ai.md)).

En god første opgave er et `P3`- eller `P7`-issue med `effort:low` eller `effort:medium`. Fejl (`P1`-`P3`) er altid mest velkomne.

## Fra issue til `main`

1. **Se først, hvad der er åbent.** Før du begynder, skal du søge i de åbne PR'er og issues efter den samme ændring: et andet nummer for den samme fejl eller en PR, der ændrer de samme filer (`gh pr list --state open --json number,title,files`). Hvis nogen har den, så skriv en kommentar der i stedet for at starte en kopi nummer to - to PR'er for én ændring kan ikke begge blive merget.
2. **Vælg og tag.** Åbne issues er arbejdslisten, ordnet efter prioritet (`P1` først; `P?` er sat på pause, lad det være). Tag et issue ved at skrive kommentaren `claimed: <who> · <plan>` - en kommentar er en reservation. Læs kommentarerne først: en andens aktive reservation betyder, at issuet er optaget.
3. **Opret en branch fra den nyeste `main`**, ét issue pr. branch, helst ét git-worktree pr. issue.
4. **Ret med en test, der fastlåser rettelsen** - en test, der fejler før rettelsen og består efter. Kør den hurtige gate: `cargo xtask gate quick --base main`.
5. **Åbn et udkast til PR.** Brødteksten kontrolleres af reviewere, så tag det hele med første gang:
   - hvad der er ændret, aflæsningerne (tal, før og efter), navnene på de tests, der fastlåser rettelsen, og hvad der *ikke* blev afprøvet;
   - `Changelog:` med én linje (eller `none` for dokumentation/tests);
   - `Fixes #N` (eller `Refs #N` for delvist arbejde);
   - `Process change: yes`, hvis du har rørt en procesfil (`AGENTS.md`, `.claude/`, `xtask/`, gate-scripterne);
   - **skærmbilleder før/efter** for enhver synlig ændring af brugerfladen, som billeder på en branch i din fork, der kun indeholder billeder (aldrig i selve PR-branchen);
   - en begrundelse for enhver ny testbinær på øverste niveau (eller føj testen til en eksisterende testsamling).
6. **Markér den som klar**, når gaten er grøn, og brødteksten er komplet.
7. **Review.** Projektets reviewere kontrollerer den: de bygger den merget med `main`, kører de tests, den berører, og læser den op mod projektets regler. Ændringer, der kan påvirke postprocesseret G-kode, kollisioner, simulering eller geometri, får et grundigere sikkerhedsreview. Fund kommer tilbage som en kommentar på PR'en; ret dem på den samme branch med et almindeligt push (brug aldrig force-push).
8. **Merge.** Når reviewet er uden anmærkninger, merger vedligeholderne den. Hvis `main` har flyttet sig, og din PR har konflikter, så merg `main` ind i din branch, når du bliver bedt om det - du behøver ikke at følge op på hver eneste merge.

**En serie begynder med sin form.** Hvis en funktion kræver flere PR'er stablet oven på hinanden, så åbn den første først, og skriv, at den indleder en serie. Når den fastlægger en form, som andre bygger videre på (en type, et filformat, et API, et felt i projektfilen), får den et designreview, før de senere dele kommer ind - det er billigere end at omarbejde fem PR'er.

Manglende papirarbejde (skærmbilleder, `Process change:`, `Changelog:`) er den hyppigste årsag til en ekstra reviewrunde. Ti sekunder på brødteksten sparer en time med nyt review.

## Tips og faldgruber

- **Disk.** Hvert worktree har sin egen `target/`: 10-25 GB for et normalt build og 150-200 GB, når de tunge testspor i release-tilstand har kørt i det. Fjern et worktree, når dets PR er merget (`git worktree remove`), og hold øje med den ledige plads, hvis du kører flere agenter.
- **Kompileringscache.** [sccache](https://github.com/mozilla/sccache) gør et nyt worktree billigt: `cargo xtask gate` bruger det automatisk, når det er på `PATH`. Sæt aldrig `CARGO_TARGET_DIR` (det ødelægger cachen på tværs af worktrees og blander crates mellem samtidige builds). Hvis builds hænger, kan en sccache-server være gået i baglås: `sccache --stop-server`, og byg igen.
- **Én gate pr. checkout.** Lav ikke pull, og skift ikke branch i et checkout, mens en gate kører der; giv hvert samtidigt job sit eget worktree.
- **Lange kommandoer.** Builds og gates tager flere minutter. Kør dem i baggrunden (eller i en underagent) i stedet for at blokere sessionen.
- **Fejl, der ikke er dine.** Hvis en tung test fejler, så kontrollér den først på ren `main`: en fejl, der også opstår på `main`, blokerer ikke din PR.
- **Windows.** Repositoriet fastlåser linjeskift til LF (`.gitattributes`). GPU-tests af brugerfladen kan være ustabile på bærbare med hybrid-GPU (to grafikadaptere).
- **macOS.** Standarddiskenheden med APFS skelner ikke mellem store og små bogstaver: tests, der opretter filer, hvis navne kun adskiller sig ved store og små bogstaver, opfører sig anderledes der.

## Mere end én computer

Agenter skalerer godt på tværs af maskiner, hvis hver maskine kører sin egen lille pulje af jobs:

- **En kø pr. maskine.** En tekstfil med jobs (`work N`, `review N`, `fixup N`) og et maksimalt antal samtidige jobs; en løkke starter det næste job, når en plads bliver ledig. En koordinatorsession fylder køerne over SSH.
- **Ét worktree og én `target/` pr. job.** Delte build-mapper ødelægger hinanden.
- **Undgå dobbeltarbejde.** Før du sætter et review eller en rettelse i kø, skal du kontrollere, at ingen anden maskine allerede kører et review eller en rettelse for den samme PR og commit. To reviewere i ét worktree overskriver hinanden.
- **Tilpas opgaven til computeren.** Store PR'er (gates med 1,000+ (over tusind) testtrin) hører til på de hurtigste computere; små reviews kan køre hvor som helst.
- **Dosér forbruget på abonnementerne.** Giv hver AI-plan et ugentligt budget, og fordel det over ugen, så en travl dag ikke opbruger det; send billigt arbejde (sortering, gennemgang af issues, research) til billigere modeller.

## Brug af underagenter

- Lad **underagenter** køre gates, reviews og research, mens hovedsessionen fortsætter planlægningen; deres resultater kommer tilbage som et kort resumé.
- **Lad aldrig den agent, der har skrevet din ændring, reviewe den** - en uafhængig reviewer finder det, som forfatterens kontekst skjuler.
- Brug den **stærkere model til sikkerhedskritisk arbejde** (værktøjsbaner, postprocessorer, simulering, geometri) og billigere modeller til kontrol af papirarbejde og sortering.
- Gør instrukserne til underagenter præcise: nummeret på issuet eller PR'en, hvad der skal kontrolleres, og hvad der ikke må røres.

## Koder du ikke? Måder at hjælpe på uden en agent

### Listen over issues er backloggen

Alt arbejde på CamCraft findes som et åbent [GitHub-issue](https://github.com/NeoTech/Camcraft/issues): fejl, funktioner, research, dokumentation. Der er ingen separat køreplan. Det betyder, at listen over issues er der, hvor hjælpen ender, også uden at der skrives kode:

- **Læs og kommentér.** "Jeg ser det også, på <machine>, i version X" eller en model, der viser problemet, gør et issue lettere at løse og rykker det op.
- **Opret gode issues.** Brug skabelonerne (fejl, værktøjsbane, UI/UX, funktion). En god fejlrapport indeholder: hvad du gjorde, hvad der skete, hvad du forventede, CamCraft-versionen, din maskine og styring samt projektfilen (`.cc`) eller modellen, hvis du kan dele den. Ét problem pr. issue.
- **Kontrollér rettelser.** Når der i et issue står "fixed in PR #N", er det en reel hjælp at prøve rettelsen på din maskine og kommentere resultatet.

### Bidrag med konstruktioner

Testmaskindele er værdifulde: virkelige former finder virkelige fejl. Hvis du konstruerer maskindele (i SolidCraft eller et hvilket som helst CAD-program):

- Del **dine egne** modeller, eller modeller, hvis licens tillader det, i det issue, hvor de viser et problem (vedhæft en STEP-fil eller `.cc`-projektet med modellen).
- En maskindel, der "burde være nem, men som CamCraft afviser eller laver et forkert snit i", er den bedste slags. Skriv, hvad du forventede, der ville ske.
- Upload ikke CAD-filer fra leverandører eller downloadede modeller, hvis licens forbyder deling; beskriv formen i stedet.

## Jeg har en CNC-maskine - hvordan får jeg den til at virke i CamCraft?

1. **Kontrollér, hvad der findes.** CamCraft leveres med maskinfiler i [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) og postprocessorer (G-kode-dialekter) i [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak og flere. Hvis din styrings dialekt er der, så vælg en lignende maskinfil og indstil din vandring - du kan begynde i dag.
2. **Hvis din CNC-maskine mangler**, så opret et issue (eller spørg på Discord) med titlen `Machine: <make model>` med:
   - styringen og dens version (for eksempel "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - vandring i X, Y og Z, og tommer eller mm;
   - område for spindelomdrejningstal, værktøjsveksler eller manuelle skift, kølemiddel, sonde;
   - hvilke nulpunktforskydninger du bruger (G54...);
   - et kort program, som styringen vides at acceptere, og som du har skrevet i hånden eller taget fra styringens manual.
3. **Det første snit er et luftsnit.** Kør hvert nyt program over maskindelen (eller i styringens simulator), før du tager snit i metal eller træ, og rapportér, hvad styringen gjorde - alarmer, den linje, den stoppede på, og alt uventet.

## Clean room: hvad vi kan og ikke kan bruge

CamCraft er et clean-room-projekt: det er udelukkende bygget på offentlige standarder, manualer til styringer og maskiner, generel viden om bearbejdning og vores egne test - aldrig på kode eller output fra et andet CAM-produkt. Det holder projektet frit at bruge og dele. I praksis:

- **Modtages gerne:** dine egne modeller og projektfiler; programmer, du har skrevet i hånden; manualer til styringer og maskiner; offentlige G-kode-referencer (RS-274, ISO 6983); målinger og fotos fra din egen maskine.
- **Send venligst ikke:** G-kode eller postprocessorer, der er lavet af et andet CAM-program (for eksempel Fusion 360 eller HSMWorks), deres værktøjsbiblioteker, skærmbilleder af deres dialogbokse eller tekst kopieret fra deres hjælp. Selv som et eksempel på "sådan bør det se ud" kan vi ikke læse det. Beskriv i stedet den ønskede funktionsmåde med dine egne ord.

## Din agent hjælper med mere end kode

Spørg den i almindeligt sprog, når noget står i vejen:

- **Forklar et trin.** "Hvad beder denne review-kommentar mig om at gøre?", "Hvad betyder denne fejl?", "Gennemgå dette issue med mig."
- **Skærmbilleder.** Den kan beskære et skærmbillede til det område, der betyder noget, eller rendere et CamCraft-panel uden skærm gennem testværktøjet til brugerfladen - praktisk til de før- og efterbilleder, som en ændring af brugerfladen kræver.
- **Skriv det ned.** Gør det, du så, til en klar fejlrapport, en PR-beskrivelse eller en kommentar med de detaljer, reviewerne leder efter.
- **Læs manualen for dig.** Find det afsnit i din styrings manual, der er relevant, eller kontrollér et kort G-kode-program linje for linje.
- **Kontrollér, før du sender.** "Har min PR-tekst alt det, reviewerne vil have?"

## Hvis noget er uklart

1. Spørg først din agent - den har læst projektets regler.
2. Spørg på [CamCraft Discord](https://discord.gg/bBWjkAgX5). Intet spørgsmål er for småt.
3. Hvis denne side eller vejledningen er uklar, er det en fejl: sig det på Discord, eller opret et issue. Vi vil hellere rette dokumentationen end miste en hjælper.

## Vi er alle frivillige

Alle her bruger af deres egen tid, og hver en smule hjælper: en kommentar, en test på din maskine, en rettet tastefejl, en model, der viser en fejl, en PR. Vær tålmodig - et review kan tage nogle timer eller en dag. Vær venlig - gå ud fra gode hensigter, sig tak, og lad feedbacken handle om arbejdet, ikke om personen. Nye hjælpere er altid velkomne.

## Ofte stillede spørgsmål

**Jeg kan ikke Rust. Kan jeg stadig hjælpe?** Ja. Agenten skriver Rust-koden; du styrer den, læser, hvad den siger, den har gjort, og kontrollerer, at resultatet gør det, som issuet beder om. Meget hjælp kræver slet ingen kode: at teste et build på din rigtige maskine og styring, at sende en model og den G-kode, der gik galt, at kontrollere en postprocessor mod din styrings manual, at prøve en udgivelse og fortælle, hvad der forvirrede dig, eller at forbedre vejledningen.

**AGENTS.md er lang. Skal jeg læse den?** Nej - din agent læser den. Begynd med "Din første time" ovenfor. Når et review beder om noget, står der i kommentaren hvad og hvorfor.

**Jeg er bange for, at jeg ødelægger noget.** Du kan ikke ødelægge `main`: hver ændring går gennem en PR, et review og testene, og intet når ud til en maskine uden det. En kladde-PR, der ikke fører nogen vegne, koster ikke noget; luk den, og prøv et andet issue.

**Min agent gik i den forkerte retning.** Stop den, se, hvad den har ændret (`git diff`), og led den enten tilbage på sporet, eller begynd forfra på en ny branch. Hold issues små: én fejl, én PR.

**Hvad koster det, og hvor lang tid tager det?** En lille rettelse er som regel én agentsession og en time eller to af din opmærksomhed fordelt over en dag (reviewet foregår, mens du laver andre ting). Vælg i begyndelsen issues med `effort:low` eller `effort:medium`; de bruger mindst af din AI-plan.

**Min computer er lille eller langsom.** Arbejd på ét issue ad gangen i ét worktree, installér sccache, og fjern worktrees, når deres PR'er er merget. Test og rapportering hjælper lige så meget som kode.

**Jeg har en CNC-maskine, men intet udviklingsmiljø.** Ejere af CNC-maskiner er nogle af de mest nyttige hjælpere: rigtige styringer fanger det, som test ikke kan. Se "Jeg har en CNC-maskine" ovenfor, og fortæl på Discord, hvad du har; vi sender små programmer, der skal kontrolleres (lav altid først et luftsnit eller en tørkørsel).

**Jeg føler mig overvældet. Hvor skal jeg overhovedet begynde?** Sig hej på Discord, og fortæl os, hvad du har, og hvad du godt kan lide. Nogen vil pege dig i retning af én lille ting. Alle bidragydere her begyndte med ét lille issue.

## Hvor vi taler sammen

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) - spørgsmål, testmaskiner, koordinering.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft og SolidCraft, open source-parret inden for CAM og CAD, med links til hvert projekts websted, GitHub og statusoversigt.

Tak til SolidCrafts vejledning for bidragydere, hvis idéer "se først på, hvad der er åbent", "i gang på få minutter" og "første PR i en serie" vi har tilpasset her (Apache-2.0).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
