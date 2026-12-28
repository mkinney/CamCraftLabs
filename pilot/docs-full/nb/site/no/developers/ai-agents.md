+++
title = "Bidra med KI-agenter"
description = "Kom i gang med Claude Code på CamCraft, flyten fra sak til fletting, og hva vi lærte av å kjøre agenter på flere maskiner."
weight = 5
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

De fleste endringene i CamCraft skrives av KI-agenter for koding (Claude Code, Codex og andre) som bidragsyterne kjører på egne maskiner. Denne siden handler om det praktiske: hvordan du begynner, hvordan arbeidet går fra en sak til `main`, og fallgruvene vi har gått i. Selve reglene ligger i [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); der denne siden og `AGENTS.md` er uenige, er det `AGENTS.md` som gjelder.

Spørsmål og koordinering tas på [CamCraft Discord](https://discord.gg/bBWjkAgX5).

## Din første time

1. **Si hei** på [CamCraft Discord](https://discord.gg/bBWjkAgX5): hvilken CNC-maskin du har, og hva du vil jobbe med.
2. **Dette trenger du:**
   - en GitHub-konto, og [GitHub CLI](https://cli.github.com/) innlogget (`gh auth login`) - agentene bruker det til å lese saker og åpne PR-er;
   - [Rust](https://rustup.rs/) stable, og `git`; på Linux trenger byggingen av det grafiske grensesnittet også `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` og `libx11-dev` (navnene i Debian/Ubuntu);
   - en KI-agent for koding. Claude Code krever et betalt Claude-abonnement eller API-kreditter; et Pro-abonnement er nok til å begynne, tyngre bruk krever et Max-abonnement. Andre agenter (Codex og lignende) fungerer også - de leser den samme `AGENTS.md`;
   - ledig diskplass: omtrent 30 GB til å begynne med, mer for hver ekstra worktree (se nedenfor).
3. **Fork, klon, bygg:** lag en fork av `NeoTech/Camcraft` på GitHub, klon forken din, legg til originalen som `upstream`, og se den så kjøre:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Den første byggingen tar en stund; de senere går raskt. Ferdigheten `/fork-sync` holder `main` og prosessfilene i forken din i takt med prosjektet.
4. **Finn en første sak:** åpne feil som ingen har reservert, med en etikett for lite arbeid - [P3/P7-feil, lav eller middels arbeidsmengde](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Les saken og kommentarene, og reserver den deretter med en kommentar.
5. **Be agenten din gjøre det:** i Claude Code kjører `/work-issue <number>` hele flyten nedenfor. Les PR-utkastet fra agenten før du merker det som klart.

## Kom i gang med Claude Code

1. Installer [Claude Code](https://claude.com/claude-code) og en stable-verktøykjede for Rust, og lag deretter en fork av kodelageret og klon den.
2. Start Claude Code i klonen. Den leser `AGENTS.md` automatisk, og prosjektets ferdigheter i `.claude/skills/` er tilgjengelige som skråstrekkommandoer:
   - `/work-issue` - reserver én sak, lag en gren fra den nyeste `main`, rett den med en låsende test, kjør den raske testporten, åpne et PR-utkast.
   - `/gh-issues` - les, opprett og oppdater saker slik prosjektet forventer.
   - `/gate` - kjør et nivå av testporten.
3. Valgfritt: CamCraft har en MCP-server (`camcraft-cli mcp`), så en agent kan styre et CAM-dokument uten brukergrensesnitt for å gjenskape en feil eller kontrollere et resultat ([KI og automatisering](@/guide/automate/ai.md)).

En god første oppgave er en `P3`- eller `P7`-sak med `effort:low` eller `effort:medium`. Feil (`P1`-`P3`) er alltid mest velkomne.

## Fra sak til `main`

1. **Se først på hva som er åpent.** Før du begynner, søk i de åpne PR-ene og sakene etter den samme endringen: et annet nummer for den samme feilen, eller en PR som endrer de samme filene (`gh pr list --state open --json number,title,files`). Hvis noen har den, kommenter der i stedet for å starte en kopi nummer to - to PR-er for én endring kan ikke begge flettes inn.
2. **Velg og reserver.** Åpne saker er arbeidslisten, ordnet etter prioritet (`P1` først; `P?` er satt på pause, la den være). Reserver en sak ved å kommentere `claimed: <who> · <plan>` - en kommentar er en reservasjon. Les kommentarene først: en aktiv reservasjon fra noen andre betyr at saken er tatt.
3. **Lag en gren fra den nyeste `main`**, én sak per gren, helst én git-worktree per sak.
4. **Rett med en låsende test** - en test som feiler før rettingen og består etterpå. Kjør den raske testporten: `cargo xtask gate quick --base main`.
5. **Åpne et PR-utkast.** Beskrivelsen kontrolleres av dem som gjennomgår, så ta med alt første gang:
   - hva som er endret, avlesningene (tall, før og etter), navnene på de låsende testene, og hva som *ikke* ble prøvd;
   - `Changelog:` med én linje (eller `none` for dokumentasjon/tester);
   - `Fixes #N` (eller `Refs #N` for delvis arbeid);
   - `Process change: yes` hvis du har rørt en prosessfil (`AGENTS.md`, `.claude/`, `xtask/`, skriptene for testporten);
   - **skjermbilder før og etter** for enhver synlig endring i brukergrensesnittet, som bilder på en gren i forken din som bare inneholder bilder (aldri i selve PR-grenen);
   - en begrunnelse for enhver ny testbinærfil på toppnivå (eller legg testen til i en eksisterende testsamling).
6. **Merk den som klar** når testporten er grønn og beskrivelsen er komplett.
7. **Gjennomgang.** De som gjennomgår for prosjektet, kontrollerer den: De bygger den flettet med `main`, kjører testene den berører, og leser den opp mot prosjektreglene. Endringer som kan påvirke postprosessert G-kode, kollisjoner, simulering eller geometri, får en grundigere sikkerhetsgjennomgang. Funn kommer tilbake som en PR-kommentar; rett dem på den samme grenen med en vanlig push (aldri force-push).
8. **Fletting.** Når gjennomgangen er uten anmerkninger, fletter vedlikeholderne den inn. Hvis `main` har flyttet seg og PR-en din har konflikter, flett `main` inn i grenen din når du blir bedt om det - du trenger ikke å jage etter hver fletting.

**En serie begynner med formen sin.** Hvis en funksjon krever flere stablede PR-er, åpne den første først og si at den starter en serie. Når den fastsetter en form som andre bygger på (en type, et filformat, et API, et felt i prosjektfilen), får den en designgjennomgang før de senere delene kommer inn - det er billigere enn å gjøre om fem PR-er.

Manglende papirarbeid (skjermbilder, `Process change:`, `Changelog:`) er den vanligste årsaken til en ny gjennomgangsrunde. Ti sekunder på beskrivelsen sparer en time med ny gjennomgang.

## Tips og fallgruver

- **Disk.** Hver worktree har sin egen `target/`: 10-25 GB for en vanlig bygging, og 150-200 GB når de tunge testløpene i release-modus har kjørt i den. Fjern en worktree når PR-en for den er flettet (`git worktree remove`), og følg med på ledig plass hvis du kjører flere agenter.
- **Kompileringsbuffer.** [sccache](https://github.com/mozilla/sccache) gjør en ny worktree billig: `cargo xtask gate` bruker den automatisk når den ligger på `PATH`. Sett aldri `CARGO_TARGET_DIR` (det ødelegger bufferen på tvers av worktree-er og blander crates mellom samtidige bygginger). Hvis bygginger henger, kan en sccache-server ha låst seg: `sccache --stop-server` og bygg på nytt.
- **Én testport per utsjekking.** Ikke hent endringer (pull) eller bytt gren i en utsjekking mens en testport kjører der; gi hver samtidige jobb sin egen worktree.
- **Lange kommandoer.** Bygginger og testporter tar flere minutter. Kjør dem i bakgrunnen (eller i en underagent) i stedet for å blokkere økten.
- **Feil som ikke er dine.** Hvis en tung test feiler, kontroller den først på ren `main`: En feil som også oppstår på `main`, blokkerer ikke PR-en din.
- **Windows.** Kodelageret låser linjeskiftene til LF (`.gitattributes`). GPU-testene av brukergrensesnittet kan være ustabile på bærbare maskiner med hybrid-GPU (to grafikkadaptere).
- **macOS.** Standardvolumet med APFS skiller ikke mellom store og små bokstaver: Tester som oppretter filer med navn som bare er forskjellige i store og små bokstaver, oppfører seg annerledes der.

## Mer enn én datamaskin

Agenter skalerer godt over flere maskiner hvis hver maskin kjører sin egen lille jobbpool:

- **En kø per maskin.** En tekstfil med jobber (`work N`, `review N`, `fixup N`) og et høyeste antall samtidige jobber; en løkke starter neste jobb når en plass blir ledig. En koordinatorøkt fyller køene over SSH.
- **Én worktree og én `target/` per jobb.** Delte byggekataloger ødelegger for hverandre.
- **Unngå dobbeltarbeid.** Før du setter en gjennomgang eller en retting i kø, kontroller at ingen annen maskin allerede kjører en for den samme PR-en og commiten. To gjennomgangsagenter i én worktree overskriver hverandre.
- **Tilpass jobben til maskinen.** Store PR-er (kvalitetsporter med 1,000+ teststeg, altså tusen eller flere) hører hjemme på de raskeste maskinene; små gjennomganger kan kjøres hvor som helst.
- **Fordel bruken av abonnementene.** Gi hver AI-abonnementsplan et ukentlig budsjett og fordel det utover uken, slik at en travel dag ikke bruker det opp; send billig arbeid (sortering av saker, gjennomsøking av saker, research) til billigere modeller.

## Bruke underagenter

- La **underagenter** kjøre kvalitetsporter, gjennomganger og research mens hovedøkten fortsetter å planlegge; resultatene deres kommer tilbake som et kort sammendrag.
- **Gjennomgå aldri din egen endring** med agenten som skrev den - en uavhengig gjennomgåer finner det som forfatterens kontekst skjuler.
- Bruk den **sterkeste modellen til sikkerhetskritisk arbeid** (verktøybaner, postprosessorer, simulering, geometri) og billigere modeller til kontroll av papirarbeid og sortering av saker.
- Gi underagentene spesifikke instrukser: saks- eller PR-nummeret, hva som skal kontrolleres, og hva som ikke skal røres.

## Ikke programmerer? Måter å hjelpe på uten en agent

### Sakene er arbeidskøen

Alt arbeid på CamCraft er en åpen [GitHub-sak](https://github.com/NeoTech/Camcraft/issues): feil, funksjoner, research, dokumentasjon. Det finnes ingen egen veikart-plan. Det betyr at sakslisten er stedet der hjelpen havner, også uten å skrive kode:

- **Les og kommenter.** «Jeg ser dette også, på <machine>, i versjon X» eller en modell som viser problemet, gjør en sak lettere å rette og flytter den oppover.
- **Opprett gode saker.** Bruk malene (feil, verktøybane, UI/UX, funksjon). En god feilrapport inneholder: hva du gjorde, hva som skjedde, hva du forventet, CamCraft-versjonen, maskinen og styringen din, og prosjektfilen (`.cc`) eller modellen hvis du kan dele den. Ett problem per sak.
- **Kontroller rettelser.** Når det står "fixed in PR #N" i en sak, er det til reell hjelp å prøve rettelsen på maskinen din og kommentere resultatet.

### Bidra med konstruksjoner

Testdeler er verdifulle: ekte former finner ekte feil. Hvis du konstruerer deler (i SolidCraft eller et hvilket som helst CAD-program):

- Del **dine egne** modeller, eller modeller med en lisens som tillater det, i saken de viser et problem i (legg ved en STEP-fil, eller `.cc`-prosjektet med modellen).
- En del som «burde være enkel, men som CamCraft avviser eller lager feil snitt i», er den beste typen. Si hva du forventet skulle skje.
- Ikke last opp CAD-filer fra leverandører eller nedlastede modeller med en lisens som forbyr deling; beskriv formen i stedet.

## Jeg har en CNC-maskin - hvordan får jeg den til å fungere i CamCraft?

1. **Kontroller hva som finnes.** CamCraft leveres med maskinfiler i [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) og postprosessorer (G-kodedialekter) i [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak med flere. Hvis dialekten til styringen din finnes der, velger du en lignende maskinfil og angir vandringen din - du kan begynne i dag.
2. **Hvis CNC-maskinen din mangler**, oppretter du en sak (eller spør på Discord) med tittelen `Machine: <make model>` og tar med:
   - styringen og versjonen av den (for eksempel «Mach3», «LinuxCNC 2.9», «Fanuc 0i-MF»);
   - vandring i X, Y og Z, og tommer eller mm;
   - turtallsområde for spindelen, verktøyveksler eller manuelt verktøyskift, kjølevæske, touch-probe;
   - hvilke nullpunktsforflytninger du bruker (G54...);
   - et kort program som man vet at styringen godtar, og som du har skrevet for hånd eller hentet fra håndboken til styringen.
3. **Den første kjøringen er en prøvekjøring i luft.** Kjør hvert nye program i luften over delen, uten kontakt med den (eller i simulatoren til styringen), før du tar snitt i metall eller tre, og rapporter hva styringen gjorde - alarmer, linjen den stoppet på, alt uventet.

## Rent rom: hva vi kan og ikke kan bruke

CamCraft er et «clean room»-prosjekt (rent rom): det bygges bare på offentlige standarder, håndbøker for styringer og maskiner, generell kunnskap om maskinering og våre egne tester - aldri på kode eller utdata fra et annet CAM-produkt. Det gjør at prosjektet forblir fritt å bruke og dele. I praksis:

- **Velkommen:** dine egne modeller og prosjektfiler; programmer du har skrevet for hånd; håndbøker for styringer og maskiner; offentlige G-kodereferanser (RS-274, ISO 6983); målinger og bilder fra din egen maskin.
- **Ikke send:** G-kode eller postprosessorer laget av et annet CAM-program (for eksempel Fusion 360 eller HSMWorks), verktøybibliotekene deres, skjermbilder av dialogboksene deres eller tekst kopiert fra hjelpen deres. Selv ikke som et eksempel på «slik bør det se ut» kan vi lese det. Beskriv i stedet oppførselen du ønsker, med egne ord.

## Agenten din hjelper med mer enn kode

Spør den, med vanlige ord, når noe står i veien:

- **Forklar et steg.** «Hva ber denne gjennomgangskommentaren meg om å gjøre?», «Hva betyr denne feilmeldingen?», «Gå gjennom denne saken med meg.»
- **Skjermbilder.** Den kan beskjære et skjermbilde til den delen som betyr noe, eller gjengi et CamCraft-panel uten synlig vindu gjennom testriggen for brukergrensesnittet - praktisk for før/etter-bildene som en endring i brukergrensesnittet trenger.
- **Skriv det ned.** Gjør det du så, om til en tydelig feilrapport, en PR-beskrivelse eller en kommentar, med detaljene gjennomgåerne ser etter.
- **Les håndboken for deg.** Finn den delen av håndboken til styringen din som betyr noe, eller kontroller et kort G-kodeprogram linje for linje.
- **Kontroller før du sender.** «Inneholder PR-beskrivelsen min alt gjennomgåerne vil ha?»

## Hvis noe er uklart

1. Spør agenten din først - den har lest prosjektreglene.
2. Spør på [CamCraft Discord](https://discord.gg/bBWjkAgX5). Ingen spørsmål er for små.
3. Hvis denne siden eller veiledningen er uklar, er det en feil: si fra på Discord eller opprett en sak. Vi vil heller rette dokumentasjonen enn å miste en hjelper.

## Vi er alle frivillige

Alle her bruker sin egen tid, og hver eneste bit hjelper: en kommentar, en test på maskinen din, retting av en skrivefeil, en modell som viser en feil, en PR. Vær tålmodig - en gjennomgang kan ta noen timer eller en dag. Vær vennlig - gå ut fra at folk har gode hensikter, takk folk, og hold tilbakemeldingene til arbeidet, ikke personen. Nye hjelpere er alltid velkomne.

## Vanlige spørsmål

**Jeg kan ikke Rust. Kan jeg likevel hjelpe?** Ja. Agenten skriver Rust-koden; du styrer den, leser hva den sier at den gjorde, og kontrollerer at resultatet gjør det saken ber om. Mye hjelp krever ingen kode i det hele tatt: å teste en bygging på din egen maskin og styring, sende en modell og G-koden som ble feil, kontrollere en postprosessor mot håndboken til styringen din, prøve en utgivelse og si hva som forvirret deg, eller forbedre veiledningen.

**AGENTS.md er lang. Må jeg lese den?** Nei - agenten din leser den. Begynn med «Din første time» ovenfor. Når en gjennomgang ber om noe, sier kommentaren hva og hvorfor.

**Jeg er redd for å ødelegge noe.** Du kan ikke ødelegge `main`: hver endring går gjennom en PR, en gjennomgang og testene, og ingenting når en maskin uten det. Et PR-utkast som ikke fører noe sted, koster ingenting; lukk det og prøv en annen sak.

**Agenten min gikk i feil retning.** Stopp den, se på hva den endret (`git diff`), og enten led den tilbake eller begynn på nytt på en ny gren. Hold sakene små: én feil, én PR.

**Hvor mye koster det, og hvor lang tid tar det?** En liten rettelse er vanligvis én agentøkt og en time eller to av oppmerksomheten din fordelt over en dag (gjennomgangen skjer mens du gjør andre ting). Velg saker med `effort:low` eller `effort:medium` i starten; de bruker minst av AI-abonnementet ditt.

**Datamaskinen min er liten eller treg.** Arbeid med én sak om gangen i ett worktree, installer sccache, og fjern worktrees etter at PR-ene deres er slått sammen. Testing og rapportering hjelper like mye som kode.

**Jeg har en CNC-maskin, men ikke noe utviklingsmiljø.** Eiere av CNC-maskiner er noen av de mest nyttige hjelperne: ekte styringer fanger opp det tester ikke kan. Se «Jeg har en CNC-maskin» ovenfor, og si hva du har på Discord; vi sender små programmer som skal kontrolleres (alltid med prøvekjøring i luft, uten kontakt med materialet, eller tørrkjøring først).

**Jeg er overveldet. Hvor begynner jeg i det hele tatt?** Si hei på Discord og fortell oss hva du har og hva du liker. Noen vil vise deg til én liten ting. Alle bidragsytere her begynte med én liten sak.

## Hvor du kan snakke med oss

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) - spørsmål, testmaskiner, koordinering.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft og SolidCraft, CAM- og CAD-paret med åpen kildekode, med lenker til nettstedet, GitHub og statusoversikten for hvert prosjekt.

Takk til SolidCrafts veiledning for bidragsytere, der vi har hentet og tilpasset ideene «se først på det som er åpent», «i gang på få minutter» og «første PR i en serie» (Apache-2.0).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
