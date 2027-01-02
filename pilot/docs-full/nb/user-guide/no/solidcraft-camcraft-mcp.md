> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Styr SolidCraft og CamCraft med én ekstern agent

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Én ekstern MCP-klient, for eksempel Claude Code, kan koble seg til begge skrivebordsappene i én samtale. SolidCraft lager delen. CamCraft importerer den lagrede geometrien og programmerer snittene i den. Dette er ikke CamCrafts innebygde AI Chat som opptrer som SolidCraft-klient.

Denne veiledningen bruker lokale filer og to synlige skrivebordsvinduer. Den går ikke lenger enn til verifisering i programvaren. Den kjører ikke en maskin og fastslår ikke at maskinen er sikker. Kommandoeksemplene er kontrollert mot kildekode og hjelpetekst, men ikke prøvd som en komplett økt med to apper. Bruk verktøyskjemaene i de versjonene du har installert.

## Koble til begge vinduene

Installer først begge skrivebordsappene og de tilhørende CLI-ene. Legg CLI-ene i `PATH`, eller bruk de fullstendige banene til de kjørbare filene nedenfor. Opprett en egen lokal mappe for dette eksemplet. Mappen må finnes før SolidCraft starter. Erstatt `/home/USER/cad-cam-demo` med den absolutte banen til mappen overalt nedenfor. Ikke gi en agent tilgang til hele hjemmemappen din.

Start appene i hver sin terminal:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Dette er to forskjellige loopback-porter, ikke HTTP-URL-er. Hold dem lokale; ikke videresend dem til en annen datamaskin og ikke eksponer dem offentlig. SolidCraft leser kontrolltokenet fra filen som appen skriver for den porten. Ikke kopier tokenet inn i en chat eller en klientkonfigurasjon. Se den offentlige [MCP-dokumentasjonen](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) om pakker i sandkasse og hvordan tokenfilen blir funnet.

For Claude Code fletter du disse oppføringene inn i prosjektets `.mcp.json`. Behold eventuelle eksisterende oppføringer. Erstatt om nødvendig navnene på de kjørbare filene med fullstendige baner. På Windows skriver du omvendte skråstreker i JSON-baner som `\\`.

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

Start klienten på nytt og godkjenn de to serveroppføringene. Hver server mot klienten snakker MCP over stdio. Hver CLI danner en bro til vinduet i sin egen app. For en annen MCP-klient bruker du klientens konfigurasjonsformat for stdio-servere med de samme kommandoene og argumentlistene; `.mcp.json` gjelder bare Claude Code. Ikke registrer disse portene som Streamable HTTP-endepunkter.

Bruk verktøylisten i klienten til å bekrefte begge tilkoblingene. Be SolidCraft om `version {}` og `inspect_design {}`. Be CamCraft om `get_job {}`. Bekreft at svarene beskriver de vinduene du mener, før du gjør endringer. Klienten kan sette et servernavn foran verktøynavnene. I denne veiledningen angir **SolidCraft** og **CamCraft** serveren; navnene i kode er verktøyene som hver server publiserer, uten klientens prefikser.

Uten `--connect` oppretter CamCraft et eget dokument uten grensesnitt. Vinduet i appen viser ikke disse endringene. Serveren uten grensesnitt registrerer modellkoblinger, men kjører ikke filovervåkingen til vinduet.

## Eksempel: en plate med ett gjennomgående hull

Bruk tomme eksempeldokumenter, ikke en eksisterende jobb. Lagre alt eksisterende arbeid før du begynner. Si til agenten:

> Bruk SolidCraft til å lage en plate i millimeter, 40 ganger 30 ganger 10, med ett 6 mm gjennomgående hull i X20 Y15. Lagre den lokalt. Importer den i CamCraft og klargjør én boreoperasjon på et ferdig dimensjonert råemne. Generer og verifiser, men ikke postprosesser. Spør før du endrer maskin eller postprosessor. Stopp ved hver feil eller uventet dimensjon. Ikke send skjermbilder eller CAD-data til en skyleverandør uten uttrykkelig tillatelse fra meg.

### 1. Lag og lagre delen i SolidCraft

Kontroller at dokumentenhetene i SolidCraft er millimeter. Bruk verktøyet `describe_command` i SolidCraft med `{"id":"solid.box"}` og `{"id":"solid.hole"}` til å kontrollere de installerte kommandokontraktene. Den offentlige [modelleringsreferansen](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) dokumenterer disse kommandoformene. Send hver rad til **SolidCraft**, i rekkefølge:

| Verktøy | Argumenter |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Boksen starter i det laveste hjørnet, ikke i sentrum. Et hull uten `depth` går helt gjennom. Kontroller at det er én endelig kropp, at den strekker seg fra [0,0,0] til [40,30,10], og at hullet går gjennom toppflaten. Se etter feil i de enkelte CAD-funksjonene i modellen før du lagrer. La den innebygde modellbufferen være aktivert når du lagrer `.sc`. Ikke ta en suksessmelding fra et verktøy som bevis på formen.

CamCraft leser `.sc`- og `.solidcraft`-beholdere, men bare den bufrede sluttgeometrien i dem. Programmet spiller ikke av parameterne, skissene eller funksjonshistorikken fra SolidCraft på nytt. Den nåværende leseren krever:

- én endelig B-rep-kropp, ikke flere kropper, en gitternettkropp eller en forekomst i en sammenstilling;
- en kropp i roten av designet, ikke en kropp i en komponent. CamCraft avviser en kropp fra et koblet design, en plassert kopi eller en flyttet komponent, og nevner den ved navn. CamCraft tar ennå ikke hensyn til plasseringen av komponenten (#6707).
- dokumentenhetene `mm`, `cm`, `m`, `in` eller `ft` (modellen har sin sanne størrelse i hver av dem);
- en gyldig buffer der SHA-256-sjekksummene for dokument og nyttelast stemmer;
- et støttet oppsett for beholder og buffer og kroppskodingen `SCBREP05`.

De nåværende bufferoppsettene er `solidcraft-model-cache/8` og `solidcraft-model-cache/10`, med produsenten `solidcraft-truck-adapter/4`. En fil lagret med en nyere SolidCraft kan være inkompatibel selv om filtypen er `.sc`. Les avslagsmeldingen; ikke omgå avslaget og ikke endre filtypen.

Hvis import av SolidCrafts eget format avvises, bruker du **SolidCraft** `export` med `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Bruk deretter den STEP-banen til importen i CamCraft og koblingen nedenfor. Eksporter bare den delen du mener, når designet har andre kropper; bruk eksportfilteret `bodies` i SolidCraft med de faktiske kroppsnavnene. STEP er en overlevering av geometri, ikke en overføring av parametere eller historikk mellom appene. En STEP-kopi av et design med komponenter (et koblet design, en plassert kopi eller en flyttet komponent) er en STEP-fil av en sammenstilling. CamCraft avviser den og nevner den ved navn når sammenstillingen flytter, dreier eller gjentar en del, fordi CamCraft ennå ikke tar hensyn til plasseringer i sammenstillinger (#6707).

### 2. Importer og undersøk koblingen i CamCraft

Send disse kallene til **CamCraft**. Tillat lesing av akkurat denne filen i vinduet når du blir spurt:

| Verktøy | Argumenter |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

En import fra en fil kobler allerede modellen. Undersøk `models[].source` i `get_job`: der registreres `path` og `sha256`. Bekreft dimensjonene og orienteringen i vinduet. Et navn som allerede brukes av en modell, oppdaterer den modellen, så ikke bruk `Plate` på nytt for en del som ikke har noe med den å gjøre.

Hvis du vil koble en eksisterende modell eksplisitt, bruker du **CamCraft** `set_model_link` med `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Dette registrerer den gjeldende sjekksummen til filen; filen blir **ikke** importert. Bruk `import_model` til å synkronisere avvikende geometri før du setter en kobling. Hvis du vil stoppe overvåkingen, bruker du `{"model":"Plate","path":null}` med samme verktøy. `set_model_link` finnes i registeret som settes sammen av `tools.rs::all()`. `LinkWatch` er en intern vindustjeneste, ikke et MCP-verktøy som skal kalles.

### 3. Lag boreoperasjonen i CamCraft

Dette eksemplet starter med et råemne som allerede har samme mål som platens ytre boks. Det utfører ikke planfresing av emnet og freser ikke utsiden av det. Undersøk først maskinvalget i eksemplet, og godkjenn det manuelt. Det er en mal i programvaren, ikke en bekreftet definisjon av den fysiske maskinen din.

| Verktøy | Argumenter |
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

Bekreft at `DR-0600` er et 6 mm bor i den installerte katalogen. Kontroller rekkevidden, verktøyholderen, matehastighetene, turtallet, hullkoordinatene, dybdene, gjennombruddet, emnet og WCS før generering. WCS er her platens øvre hjørne. `detect_holes` fyller ut en eksisterende Drill- (boring), Bore- (utboring) eller Thread-operasjon (gjenge); argumentet er `name` til operasjonen, ikke modellen. Kontroller at den fant akkurat det hullet du mener. Ikke fortsett med en tom eller uventet hulliste.

For en del med lommer bruker du i stedet **CamCraft** `detect_pockets` med `{"model":"Plate"}`, som viser gjenkjente lommer og noter uten å opprette en operasjon. Etter at du har undersøkt resultatet, kaller du den med den returnerte funksjonens `index` som `create`, et kompatibelt `tool` i dokumentet og et `name` for operasjonen. For eksempel er `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` gyldig først etter at det verktøyet er lagt til og funksjon 0 er bekreftet. Platen med det gjennomgående hullet trenger ingen lommeoperasjon. Gjenkjenningen bruker geometri og er ikke et løfte om at hver CAD-funksjon tilsvarer en CAM-operasjon.

### 4. Generer, verifiser og lagre i CamCraft

| Verktøy | Argumenter |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Les hver merknad fra genereringen og hvert funn fra verifiseringen. `verify` rapporterer `ok`, `held_by`, funn for operasjonene og en `gate`-sperre på programnivå. En vellykket MCP-utveksling er ikke en bestått verifisering. Stopp ved et avslag, en utdatert bane, en blokkerende advarsel eller en sperre som ikke er bestått. Rett opp årsaken og verifiser på nytt; ikke fjern en sikkerhetskontroll for å få bestått. Godkjenn skrivingen av prosjektet når du blir spurt. Hold det lagrede `.cc`-prosjektet atskilt fra CAD-filen.

## Endre CAD-filen uten å endre programmet i det stille

Lagre en bevisst geometriendring i SolidCraft til den samme `.sc`-banen. Hvis du bruker STEP-reserveløsningen, eksporterer du STEP på nytt til den samme koblede STEP-banen; å lagre bare `.sc` endrer ikke den STEP-filen.

Mens CamCraft-prosjektet er åpent i skrivebordsvinduet, kontrollerer `LinkWatch` koblede filer omtrent én gang i sekundet. Den kontrollerer kontrollsummen etter en endring i størrelse eller endringstidspunkt. En ny SHA-256 setter en ny import under samme modellnavn i kø gjennom `UpdateModel`. Berørte bearbeidinger blir **Stale**; emner som er laget fra den modellen, oppdateres også. Ingenting regenereres eller postprosesseres av seg selv. En manglende eller uleselig kildefil lar den gamle modellen bli stående og rapporterer problemet. Vent til importen er ferdig, og inspiser tilstanden til modellen og bearbeidingene med `get_job` før du fortsetter.

Kontroller de valgte funksjonene på nytt, og kjør `detect_holes` igjen etter en endring av hull. Ved en endring av en lomme må du inspisere `detect_pockets` igjen og gå gjennom geometrien og dybdene i bearbeidingen for den. Deretter må du uttrykkelig generere og verifisere på nytt. Hodeløs CamCraft har ingen automatisk overvåking: gjenta selv `import_model` med det samme modellnavnet. Absolutte filstier gjør at det ikke oppstår tvetydighet; vindusrelative koblinger tolkes ut fra mappen til det lagrede prosjektet.

## Valgte flater følger SolidCraft-navnene

En SolidCraft-konstruksjon i `.sc`-format (modellbufferformat 10) lagrer SolidCraft-navnet på hver flate ved siden av fasettene i modellen. En fil i format 10 der navnene ikke passer til fasettene, importeres som før, med én merknad.

Når modellen importeres på nytt, følger et valg av flate eller flatestykke (patch) i en bearbeiding flaten sin etter SolidCraft-navnet. Et valg følger bare med når navnene ikke gir rom for tvil: nøyaktig én ny flate av samme type har de samme navnene. Denne oppfølgingen er en del av angretrinnet for oppdateringen.

En bearbeiding med et valg som har fulgt med, får en linje for gjennomgang. Linjen for gjennomgang holder tilbake postprosesseringen til du merker bearbeidingen som gjennomgått. Hvert valg som ikke kan følge med, navngis i meldingen om ny import og i nøkkelen `picks` i resultatet fra `import_model`. Velg disse flatene på nytt. Prosjektfilen lagrer oppføringen over kildeflatene i modellen under den valgfrie nøkkelen `source_faces`.

## Grenser for angring, godkjenning og personvern

- **To angrestakker:** CamCraft `undo {}` endrer bare historikken i CamCraft. SolidCraft `undo {}` endrer bare historikken i SolidCraft. En samtale er ikke en distribuert transaksjon. **Undo Turn** i CamCrafts AI Chat angrer ikke endringer som en ekstern klient har gjort i SolidCraft. Inspiser begge appene før du angrer; en person kan ha gjort endringer mellom kallene fra agenten.
- **Filene er atskilte:** å angre en import angrer ikke en lagring i SolidCraft. Overvåkingen i vinduet tar ikke straks i bruk den samme filkontrollsummen på nytt etter en angring; en annen filendring kan utløse en ny import. Lagre gjenopprettet CAD-geometri uttrykkelig hvis det er den tilsiktede felles tilstanden.
- **Manuell bekreftelse:** la godkjenningskontrollene i den eksterne klienten være slått på. Krev uttrykkelig bekreftelse for `post`, `load_machine` og `edit_machine`, med de nøyaktige argumentene synlige. Godkjenningssperren i CamCrafts aktive vindu godkjenner aldri disse kallene automatisk. Endringer av filer og grenser kan også gi en forespørsel. Når et kall med sperre kjøres mot det aktive vinduet, åpner CamCraft en `"Approve <tool>?"`-dialogboks i CamCraft-vinduet og avviser kallet til du godkjenner det der, og deretter må klienten sende det samme kallet på nytt med de samme argumentene (hvis en annen CamCraft-dialogboks er åpen, må du lukke den først og prøve på nytt). En hodeløs server har ikke dette godkjenningsgrensesnittet i et vindu; ikke gå ut fra at den har det. Denne gjennomgangen utfører ingen `post`-kall. Før en senere postprosessering må en person bekrefte maskinen, styringen, postprosessoren, emneoppspenningen, verktøyene, forskyvningene og utdatastien. Verifisering i programvare kan ikke sertifisere en maskin.
- **Personvern i skyen:** en lokal MCP-tilkobling gjør ikke den eksterne agenten lokal. Verktøyargumenter og svar kan sende CAD-parametere, navn, dimensjoner, filstier og skjermbilder til agentens modelleverandør. Innhent uttrykkelig tillatelse for disse dataene før du bruker en skymodell. Bruk ellers en agent og en modell som virkelig er lokale/frakoblet. Kontroller klientens egne innstillinger for nettverk, logging og lagringstid. Oppbevar CAD-filer for overlevering på lokal disk; ikke lim inn de rå bytene deres i samtalen.
- **Ingen arvet personvernsperre:** `ai_offline_only` i CamCraft-appen, bryterne for utvalg/skjermbilder og leverandørens grenser for svar styrer ikke en ekstern klient. Ikke gå ut fra at den fjerner bildeblokker eller håndhever en foreslått skyregel for hver server. Deaktiver verktøy som returnerer bilder, i den eksterne klienten med mindre de er godkjent. Gå også gjennom kall som bare leser: å lese en konstruksjon kan røpe den selv om ingen fil endres.

## Kilder og videre lesning

CamCraft-kontraktene er kontrollert ved `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Verktøyregister og skjemaer](../../crates/app/src/mcp/tools.rs), tilhørende [verktøy for modellkobling](../../crates/app/src/mcp/model_link_tools.rs) og den [genererte verktøyreferansen](../agents/mcp-tools.md).
- [CLI-bro](../../crates/app/src/mcp/bridge.rs), [oppstartsalternativer](start-options.md) og [godkjenningssperre i aktivt vindu](../../crates/app/src/mcp/live.rs).
- [Innebygd SolidCraft-leser](../../crates/kernel/src/solidcraft/mod.rs), [begrensninger for bufferen](../../crates/kernel/src/solidcraft/cache.rs) og [overvåking av koblinger i vinduet](../../crates/ui/src/model_link_watch.rs).

SolidCrafts offentlige MCP-dokumentasjon og modelleringsreferanse er lenket ovenfor ved `69ac4646de58dc64befd804157e95120a1622803`. Les dem for endringer i den installerte versjonen. Dette er grensesnittreferanser, ikke bevis på at denne gjennomgangen er kjørt i begge applikasjonene.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=no&commit=485ba2026fa8702e87091060be95f53cab10e857) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=no&commit=485ba2026fa8702e87091060be95f53cab10e857).
