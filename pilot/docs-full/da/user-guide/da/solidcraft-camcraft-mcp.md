> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Styr SolidCraft og CamCraft med én ekstern agent

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Én ekstern MCP-klient, f.eks. Claude Code, kan oprette forbindelse til begge desktopapps i én samtale. SolidCraft laver maskindelen. CamCraft importerer den gemte geometri og programmerer dens snit. Dette er ikke CamCrafts indbyggede AI Chat, der fungerer som SolidCraft-klient.

Denne vejledning bruger lokale filer og to synlige desktopvinduer. Den stopper ved softwareverifikation. Den kører ikke en maskine og fastslår ikke maskinsikkerheden. Kommandoeksemplerne er kontrolleret mod kildekode og hjælpetekst, ikke afprøvet som en komplet session med to apps. Brug værktøjsskemaerne fra dine installerede versioner.

## Forbind begge vinduer

Installer først begge desktopapps og deres tilhørende CLI'er. Læg CLI'erne på `PATH`, eller brug deres fulde stier til de eksekverbare filer nedenfor. Opret en særskilt lokal mappe til dette eksempel. Mappen skal findes, før SolidCraft starter. Erstat `/home/USER/cad-cam-demo` med mappens absolutte sti alle steder nedenfor. Giv ikke en agent adgang til hele din hjemmemappe.

Start appene i separate terminaler:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Det er to forskellige loopback-porte, ikke HTTP-URL'er. Hold dem lokale; videresend dem ikke til en anden computer, og eksponer dem ikke offentligt. SolidCraft læser kontroltokenet fra den fil, som dets app opretter for den pågældende port. Kopier ikke tokenet ind i en chat eller en klientkonfiguration. Se den offentlige [MCP-dokumentation](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) om sandboxede pakker og om, hvordan tokenfilen findes.

For Claude Code skal du flette disse poster ind i projektets `.mcp.json`. Bevar eventuelle eksisterende poster. Erstat om nødvendigt navnene på de eksekverbare filer med fulde stier. I Windows skal omvendte skråstreger i JSON-stier escapes som `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Genstart klienten, og godkend de to serverposter. Hver server mod klienten taler MCP over stdio. Hver CLI danner bro til sit eget appvindue. For en anden MCP-klient skal du bruge dens konfigurationsformat for stdio-servere med de samme kommandoer og argumentarrays; `.mcp.json` er specifik for Claude Code. Registrer ikke disse porte som Streamable HTTP-endpoints.

Brug klientens værktøjsliste til at bekræfte begge forbindelser. Bed SolidCraft om `version {}` og `inspect_design {}`. Bed CamCraft om `get_job {}`. Bekræft, at svarene beskriver de tilsigtede vinduer, før du foretager ændringer. Klienten kan sætte et servernavn foran værktøjsnavnene. I denne vejledning angiver **SolidCraft** og **CamCraft** serveren; navnene i kode er de værktøjer, som hver server udgiver, før klientspecifikke præfikser.

Uden `--connect` opretter CamCraft et separat headless-dokument. Dets vindue viser ikke disse redigeringer. Dets headless-server registrerer modellinks, men kører ikke vinduets filovervågning.

## Eksempel: en plade med ét gennemgående hul

Brug tomme eksempeldokumenter, ikke et eksisterende job. Gem alt eksisterende arbejde, før du starter. Sig til agenten:

> Brug SolidCraft til at lave én plade i millimeter, 40 gange 30 gange 10, med ét gennemgående 6 mm hul ved X20 Y15. Gem den lokalt. Importer den i CamCraft, og forbered én boreoperation på et råemne, der allerede har de rette mål. Generer og verificer, men postprocesser ikke. Spørg før ændringer af maskine eller postprocessor. Stop ved enhver fejl eller ethvert uventet mål. Send ikke skærmbilleder eller CAD-data til en cloududbyder uden min udtrykkelige tilladelse.

### 1. Lav og gem maskindelen i SolidCraft

Kontroller, at SolidCrafts dokumentenheder er millimeter. Brug dets værktøj `describe_command` med `{"id":"solid.box"}` og `{"id":"solid.hole"}` til at kontrollere de installerede kommandokontrakter. Den offentlige [modelleringsreference](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) dokumenterer disse kommandoformer. Send hver række til **SolidCraft** i rækkefølge:

| Værktøj | Argumenter |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Kassen starter i sit laveste hjørne, ikke i sit centrum. Et hul uden `depth` går helt igennem. Kontroller, at der er ét færdigt emne, grænser fra [0,0,0] til [40,30,10] og hullet gennem topfladen. Undersøg feature-fejl, før du gemmer. Lad den native modelcache være aktiveret, når du gemmer `.sc`. Betragt ikke et værktøjs meddelelse om, at det lykkedes, som bevis for formen.

CamCraft læser `.sc`- og `.solidcraft`-containere, men kun deres cachelagrede endelige geometri. Det afspiller ikke SolidCrafts parametre, skitser eller feature-historik igen. Den nuværende læser kræver:

- ét færdigt B-rep-emne, ikke flere emner, et gitteremne eller en instans i en sammensat enhed;
- et emne i designets rod, ikke et emne i en komponent. CamCraft afviser et emne fra et linket design, en placeret kopi eller en flyttet komponent og nævner det ved navn. Det anvender endnu ikke komponentens placering (#6707).
- dokumentenhederne `mm`, `cm`, `m`, `in` eller `ft` (modellen har sin sande størrelse i hver af dem);
- en gyldig cache, hvis SHA-256-digests for dokument og payload stemmer overens;
- et understøttet container-/cachelayout og emnekodningen `SCBREP05`.

De nuværende cachelayouts er `solidcraft-model-cache/8` og `solidcraft-model-cache/10` med producenten `solidcraft-truck-adapter/4`. En nyere SolidCraft-fil kan være inkompatibel, selv når dens filendelse er `.sc`. Læs en afvisning; omgå den ikke, og omdøb ikke filendelsen.

Hvis native import afvises, skal du bruge **SolidCraft** `export` med `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Brug derefter den STEP-sti til CamCraft-importen og linket nedenfor. Eksporter kun den tilsigtede maskindel, når designet har andre emner; brug SolidCrafts eksportfilter `bodies` med de faktiske emnenavne. STEP er en overdragelse af geometri, ikke en overførsel af parametrisk historik eller historik på tværs af apps. En STEP-kopi af et design med komponenter (et linket design, en placeret kopi eller en flyttet komponent) er en STEP-fil med en sammensat enhed. CamCraft afviser den og nævner den ved navn, når den sammensatte enhed flytter, drejer eller gentager en maskindel, fordi det endnu ikke anvender placeringer i sammensatte enheder (#6707).

### 2. Importer og undersøg linket i CamCraft

Send disse kald til **CamCraft**. Tillad i vinduet læsning af netop den fil, når du bliver bedt om det:

| Værktøj | Argumenter |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

En import fra en fil linker allerede modellen. Undersøg `models[].source` i `get_job`: Det registrerer `path` og `sha256`. Bekræft målene og orienteringen i vinduet. Et navn, der allerede bruges af en model, opdaterer den model, så genbrug ikke `Plate` til en urelateret maskindel.

Hvis du udtrykkeligt vil linke en eksisterende model, skal du bruge **CamCraft** `set_model_link` med `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Dette registrerer den aktuelle fils digest; det importerer **ikke** filen. Brug `import_model` til at synkronisere afvigende geometri, før du opretter et link. Hvis du vil stoppe overvågningen, skal du bruge `{"model":"Plate","path":null}` med det samme værktøj. `set_model_link` findes i det register, der samles af `tools.rs::all()`. `LinkWatch` er en intern vinduestjeneste, ikke et MCP-værktøj, der skal kaldes.

### 3. Lav boreoperationen i CamCraft

Dette eksempel starter med et råemne, der allerede har samme størrelse som pladens ydre kasse. Det udfører ikke planfræsning af materialet og fræser ikke dets yderside. Undersøg først eksemplets maskinvalg, og godkend det manuelt. Det er en softwareskabelon, ikke en bekræftet definition af din fysiske maskine.

| Værktøj | Argumenter |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Bekræft, at `DR-0600` er et 6 mm bor i det installerede katalog. Kontroller dets rækkevidde, værktøjsholder, tilspændinger, spindelomdrejningstal, hulkoordinater, dybder, gennembrud, materiale og WCS før generering. WCS er her pladens øverste hjørne. `detect_holes` udfylder en eksisterende operation af typen Drill (boring), Bore (udboring) eller Thread (gevind); argumentet er operationens `name`, ikke modellen. Kontroller, at den fandt netop det tilsigtede hul. Fortsæt ikke med en tom eller uventet hulliste.

For en maskindel med lommer viser **CamCraft** `detect_pockets` med `{"model":"Plate"}` i stedet genkendte lommer og noter uden at oprette en operation. Efter undersøgelsen skal du kalde det med den returnerede features `index` som `create`, et kompatibelt værktøj i dokumentet som `tool` og et operationsnavn som `name`. For eksempel er `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` kun gyldig, efter at det værktøj er tilføjet, og feature 0 er bekræftet. Pladen med det gennemgående hul kræver ingen lommeoperation. Genkendelsen bruger geometri og er ikke et løfte om, at hver CAD-feature svarer til en CAM-operation.

### 4. Generer, verificer og gem i CamCraft

| Værktøj | Argumenter |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Læs alle genereringsnoter og verifikationsfund. `verify` rapporterer `ok`, `held_by`, fund for operationerne og en `gate` på programniveau. En vellykket MCP-udveksling er ikke en bestået verifikation. Stop ved en afvisning, en forældet bane, en blokerende advarsel eller en ikke-bestået gate. Ret årsagen, og verificer igen; fjern ikke en sikkerhedskontrol for at få verifikationen til at bestå. Godkend skrivningen af projektet, når du bliver bedt om det. Hold det gemte `.cc`-projekt adskilt fra CAD-filen.

## Ændr CAD-filen uden at ændre programmet i det skjulte

Gem en bevidst geometriændring i SolidCraft til den samme `.sc`-sti. Ved STEP-alternativet skal du eksportere STEP igen til den samme linkede STEP-sti; det ændrer ikke STEP-filen kun at gemme `.sc`.

Mens CamCrafts projekt er åbent i skrivebordsvinduet, kontrollerer `LinkWatch` de tilknyttede filer cirka en gang i sekundet. Den kontrollerer filens digest, når størrelsen eller ændringstidspunktet er ændret. En ny SHA-256 sætter en genimport under samme modelnavn i kø via `UpdateModel`. Berørte operationer bliver **Stale**; materiale, der er lavet ud fra den model, opdateres også. Intet genereres eller postprocesseres af sig selv. En manglende eller ulæselig kilde lader den gamle model blive stående og rapporterer problemet. Vent, til importen er færdig, og undersøg modellens og operationernes tilstand med `get_job`, før du fortsætter.

Kontrollér feature-valgene igen, og kør `detect_holes` igen efter en ændring af et hul. Ved en ændring af en lomme skal du undersøge `detect_pockets` igen og gennemgå dens operationsgeometri og dybder. Generér og verificér derefter udtrykkeligt igen. CamCraft uden brugerflade har ingen automatisk overvågning: gentag selv `import_model` med samme modelnavn. Absolutte stier undgår tvetydighed; vinduesrelative links opløses i forhold til det gemte projekts mappe.

## Valg af flader følger SolidCraft-navne

Et SolidCraft `.sc`-design (modelcacheformat 10) gemmer SolidCraft-navnet på hver flade sammen med modellens facetter. En fil i format 10, hvis navne ikke passer til facetterne, importeres som før, med én bemærkning.

Ved en genimport af modellen følger en operations valg af en flade eller et patch sin flade efter SolidCraft-navnet. Et valg følger kun med, når navnene ikke giver anledning til tvivl: præcis én ny flade af samme slags har de samme navne. Opfølgningen er en del af opdateringens fortryd-trin.

En operation med et valg, der er fulgt med, får en gennemgangslinje. Gennemgangslinjen holder postprocesseringen tilbage, indtil du markerer operationen som gennemgået. Hvert valg, der ikke kan følge med, nævnes i genimportmeddelelsen og i nøglen `picks` i resultatet af `import_model`. Vælg de flader igen. Projektfilen gemmer modellens kildefladeregistrering under den valgfrie nøgle `source_faces`.

## Grænser for fortrydelse, godkendelse og privatliv

- **To fortrydelsesstakke:** CamCraft `undo {}` ændrer kun CamCrafts historik. SolidCraft `undo {}` ændrer kun SolidCrafts historik. En samtale er ikke en distribueret transaktion. **Undo Turn** i CamCrafts AI Chat fortryder ikke en ekstern klients ændringer i SolidCraft. Undersøg begge apps, før du fortryder; en person kan have foretaget redigeringer mellem agentens kald.
- **Filerne er adskilte:** at fortryde en import fortryder ikke en lagring i SolidCraft. Vinduets overvågning anvender ikke straks det samme fildigest igen efter en fortrydelse; en ny filændring kan udløse endnu en import. Gem den gendannede CAD-geometri udtrykkeligt, hvis det er den tilsigtede fælles tilstand.
- **Manuel bekræftelse:** lad den eksterne klients godkendelsesfunktioner være slået til. Kræv udtrykkelig bekræftelse for `post`, `load_machine` og `edit_machine`, med de nøjagtige argumenter synlige. CamCrafts godkendelsesspærre for det aktive vindue godkender aldrig disse kald automatisk. Ændringer af filer og grænser kan også udløse en forespørgsel. Når et spærret kald køres mod det aktive vindue, åbner CamCraft en `"Approve <tool>?"`-dialog i CamCraft-vinduet og afviser kaldet, indtil du godkender det dér, hvorefter klienten skal sende det samme kald igen med de samme argumenter (hvis en anden CamCraft-dialog er åben, skal du først lukke den og prøve igen). En server uden brugerflade leverer ikke denne godkendelsesbrugerflade i et vindue; gå ikke ud fra, at den gør det. Denne gennemgang foretager intet `post`-kald. Før en senere postprocessering skal en person bekræfte maskinen, styringen, postprocessoren, emneopspændingen, værktøjerne, nulpunktsforskydningerne og værktøjslængdekorrekturerne samt outputstien. Verifikation i software kan ikke certificere en maskine.
- **Privatliv i skyen:** en lokal MCP-forbindelse gør ikke den eksterne agent lokal. Argumenter til og svar fra værktøjerne kan sende CAD-parametre, navne, mål, filstier og skærmbilleder til agentens modeludbyder. Indhent udtrykkelig tilladelse for de data, før du bruger en cloudmodel. Brug ellers en agent og model, der reelt er lokal/offline. Kontrollér klientens egne indstillinger for netværk, logning og opbevaring. Behold CAD-overdragelsesfiler på lokal disk; indsæt ikke deres rå bytes i samtalen.
- **Ingen nedarvet privatlivsspærre:** CamCrafts `ai_offline_only` i appen, kontakterne for markering/skærmbilleder og grænserne for udbydersvar styrer ikke en ekstern klient. Gå ikke ud fra, at den fjerner billedblokke eller håndhæver en foreslået cloudpolitik pr. server. Deaktivér værktøjer, der returnerer billeder, i den eksterne klient, medmindre de er godkendt. Gennemgå også skrivebeskyttede kald: at læse et design kan afsløre det, selv når ingen fil ændres.

## Kilder og yderligere læsning

CamCraft-kontrakterne er kontrolleret ved `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Værktøjsregister og skemaer](../../crates/app/src/mcp/tools.rs), dets [værktøj til modellinks](../../crates/app/src/mcp/model_link_tools.rs) og den [genererede værktøjsreference](../agents/mcp-tools.md).
- [CLI-bro](../../crates/app/src/mcp/bridge.rs), [startindstillinger](start-options.md) og [godkendelsesspærre for det aktive vindue](../../crates/app/src/mcp/live.rs).
- [Indbygget SolidCraft-læser](../../crates/kernel/src/solidcraft/mod.rs), [cachebegrænsninger](../../crates/kernel/src/solidcraft/cache.rs) og [vinduets linkovervågning](../../crates/ui/src/model_link_watch.rs).

SolidCrafts offentlige MCP-dokumentation og modelleringsreference er linket ovenfor ved `69ac4646de58dc64befd804157e95120a1622803`. Læs dem for ændringer i den installerede version. Det er grænsefladereferencer, ikke dokumentation for, at denne gennemgang er blevet kørt på begge programmer.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
