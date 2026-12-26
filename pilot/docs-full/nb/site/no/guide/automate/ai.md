+++
title = "Bruk KI med CamCraft"
description = "Sett opp AI Chat eller en ekstern MCP-agent, lag en CAM-jobb, angre endringer og bekreft postprosesseringen."
weight = 3
aliases = ["guide/ai/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Bruk **AI Chat** for en modell i appen, eller koble en ekstern MCP-agent til det åpne vinduet. Begge bruker dokumentkommandoene og sikkerhetskontrollene. Et svar fra KI er et forslag. Inspiser kortene for verktøykallene, geometrien og verktøybanene før du godtar et program.

## Sett opp panelet i appen

Bruk den native skrivebordsappen. Åpne **View > Panels > AI Chat**. Velg **Provider**, velg en modell fra **Choose model** eller skriv inn navnet i **Model**, og skriv i **Prompt**. Velg **Send** for å starte en runde. **Cancel** stopper videre arbeid; inspiser kortene for de fullførte verktøykallene etterpå.

### Skyleverandører

En API-nøkkel er en hemmelighet som lar CamCraft bruke kontoen din hos leverandøren. Hold den hemmelig, som et passord. Ikke legg den inn i en chatmelding eller en prosjektfil. Bruk av skytjenester kan koste penger, utover et chatabonnement.

Velg en skytjeneste i **Provider**, og velg deretter **Set API key...**. Lim inn nøkkelen i passordfeltet og velg **Save key** (eller **Cancel key entry** for å lukke uten å lagre). CamCraft lagrer nøkkelen i operativsystemets nøkkelring. Feltet tømmes etter lagring, avbrytelse eller bytte av leverandør. CamCraft viser aldri den lagrede nøkkelen. Hvis du vil erstatte den, bruker du **Set API key...** på nytt.

Statusen vises når du velger en leverandør. **Ready (key from keychain)** eller **Ready (key from environment; overrides the keychain)** betyr at CamCraft fant en nøkkel. Det beviser ikke at nøkkelen virker eller at kontoen har kreditter. **No key - Set API key...** betyr at du må legge til en nøkkel. **Test** forblir deaktivert til CamCraft finner en nøkkel. Velg **Test** for å kontrollere tilgangen med en liten forespørsel til den valgte modellen. CamCraft fjerner mellomrom rundt teksten i **Model**. Et tomt **Model**-felt bruker leverandørens standardmodell og viser ID-en som hint i feltet. Resultatet oppgir navnet på modellen som ble testet. Hvis du redigerer **Model** etter en test, viser statusen `Model changed. Click Test to test this model.`. Åpne **API key help** i panelet for leverandørens lenker om nøkler, fakturering og forbruksgrenser. En mislykket test viser årsaken (for eksempel en avvist nøkkel, en ukjent modell, fakturering, en hastighetsgrense eller nettverket), modellen og verten, hva du kan prøve, og feilteksten fra leverandøren. Nøkkelen vises aldri. Appens logg får den samme teksten, så du kan legge den ved i en feilrapport. Leverandøren kan fakturere denne forespørselen. Fjern avmerkingen for **Offline only** i **Settings > AI** før en test mot skyen. **Remove** sletter bare oppføringen i nøkkelringen. Den tilbakekaller ikke nøkkelen hos leverandøren og fjerner ingen miljøvariabel.

#### Skaff en Anthropic-nøkkel

1. Logg inn i [Anthropic-konsollen](https://platform.claude.com/settings/keys), og åpne deretter **Settings > API keys**.
2. Velg **Create key**. Gi den et navn, for eksempel **CamCraft on my Mac**. Da er det lettere å tilbakekalle bare denne nøkkelen senere. Hvis konsollen spør **Where does your code run?**, velger du **Somewhere else - Use an API key**. De andre valgene gir ingen nøkkel.
3. Kopier nøkkelen med en gang. Den begynner med `sk-ant-`, og konsollen viser den bare én gang.
4. Lim den inn i **Set API key...** i CamCraft og lagre den.
5. Hold den hemmelig. Slett den på den samme siden for API-nøkler for å tilbakekalle den.
6. Kontroller [fakturering](https://platform.claude.com/settings/billing) og [forbruksgrenser](https://platform.claude.com/settings/spend-limits) før bruk. Forespørsler til skyen forbruker kreditter.

Se Anthropics [instruksjoner for API-nøkler](https://platform.claude.com/docs/en/get-api-key).

#### Skaff en OpenAI-nøkkel

1. Logg inn på [siden for API-nøkler hos OpenAI](https://platform.openai.com/api-keys).
2. Opprett en hemmelig nøkkel. Gi den et navn, for eksempel **CamCraft on my Mac**.
3. Kopier den med en gang. Lagre hemmeligheten når siden viser den.
4. Lim den inn i **Set API key...** i CamCraft og lagre den.
5. Hold den hemmelig. Slett den på den samme siden for API-nøkler for å tilbakekalle den.
6. Kontroller [API-fakturering](https://platform.openai.com/settings/organization/billing/overview) og [grenser](https://platform.openai.com/settings/organization/limits) før bruk. Et ChatGPT-abonnement gir ikke API-kreditter.

#### Skaff en Gemini-nøkkel

Et abonnement på Gemini-appen omfatter ingen API-nøkkel. Opprett nøkkelen i Google AI Studio med Google-kontoen din.

1. Logg inn i [Google AI Studio](https://aistudio.google.com/api-keys).
2. Opprett en API-nøkkel for Google Cloud-prosjektet ditt. Gi den et navn som identifiserer denne datamaskinen.
3. Kopier nøkkelen og hold den hemmelig.
4. Lim den inn i **Set API key...** i CamCraft og lagre den.
5. Slett nøkkelen på den samme siden for API-nøkler for å tilbakekalle den.
6. Les [fakturering for Gemini API](https://ai.google.dev/gemini-api/docs/billing). Kontroller prosjektets fakturering og kvoter før bruk.

#### Nøkler i miljøvariabler og valg av modell

| Valg av leverandør | Påloggingsinformasjon | Standardmodell | Oppsett |
|---|---|---|---|
| Anthropic (sky) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Velg denne forhåndsinnstillingen for å bruke standardmodellen, eller velg eller skriv inn en annen Claude-modell-ID i **Model**. |
| OpenAI (ChatGPT-modeller) | OPENAI_API_KEY | `gpt-6.2-sol` | Bruker Responses API. En modell som bare støtter Chat Completions, kan ikke brukes. |
| Gemini (sky) | GEMINI_API_KEY | `gemini-4-hydrogen` | Velg denne forhåndsinnstillingen for å bruke standardmodellen, eller velg eller skriv inn en annen Google Gemini-modell-ID. |

Fjern avmerkingen for **Offline only** i **Settings > AI** for å bruke en skyleverandør. Send en forespørsel som bare leser: «Les den gjeldende jobben og fortell meg hvilken oppspenning som er aktiv. Ikke endre noe.» Kontroller at oppspenningen i svaret stemmer med Browser.

Appen leser først miljøvariabelen hvis den ikke er tom, deretter operativsystemets nøkkelring. En nøkkel fra miljøet overstyrer en lagret nøkkel, også en erstatning du lagrer. Fjern variabelen fra miljøet appen startes i, for å bruke den lagrede nøkkelen. Start appen på nytt etter at du har endret oppstartsmiljøet. En app som startes fra Dock, mottar normalt ikke variabler fra skallet ditt.

Tjenesten i nøkkelringen er **camcraft-ai**. Kontoene er **anthropic**, **openai** og **gemini**. Den native lagringen bruker macOS Keychain, Windows Credential Manager eller freedesktop Secret Service på Linux. CamCraft melder fra om en feil ved tilgang til nøkkelringen og navngir feilen. Nøkler lagres ikke i CAM-prosjektet eller i innstillingsfilen.

#### Spørsmål om tillatelse fra operativsystemets nøkkelring

Ved første **Send** etter at du har lagret en nøkkel, kan macOS melde at CamCraft vil bruke fortrolig informasjon som er lagret i **camcraft-ai**. Systemet kan be om passordet til nøkkelringen **login**. Dette er normalt innloggingspassordet til Mac-en din. Skriv det inn i dialogen fra macOS, aldri i nøkkelfeltet i CamCraft. Velg **Always Allow** for å tillate senere lesinger. **Allow** tillater én lesing, så macOS kan spørre igjen ved neste **Send**. En klarhetskontroll eller **Test** kan også utløse dette spørsmålet.

CamCraft er ikke kodesignert. Etter en oppdatering kan macOS spørre igjen fordi programmet er endret. Dette er forventet.

Windows lagrer nøkkelen i **Credential Manager**. Windows kan be om tillatelse eller autentisering av kontoen, eller gi tilgang uten å spørre. Linux bruker **Secret Service**, for eksempel en nøkkelring i skrivebordsmiljøet. Skrivebordsmiljøet kan be deg om å låse opp nøkkelringen eller godkjenne tilgangen. Hvis ingen Secret Service er tilgjengelig, melder CamCraft at lagring ikke er tilgjengelig.

### Ollama og modus for kun frakoblet bruk

Installer Ollama fra [nedlastingssiden](https://ollama.com/download), og start programmet. Følg [hurtigstartveiledningen](https://docs.ollama.com/quickstart) for å installere en modell. Kjør for eksempel `ollama pull ornith-1.5:35b` i Terminal. Velg en modell som får plass i minnet på datamaskinen din.

Ollama kjører på http://localhost:11434. Panelet bruker det OpenAI-kompatible endepunktet på http://localhost:11434/v1. CamCraft starter ikke Ollama. Start Ollama-appen eller kjør `ollama serve` først. Hvis Ollama-appen ligger i menylinjen, kjører serveren allerede. Hvis appen ikke kjører, starter du serveren med `ollama serve`. Kontroller den med `curl http://localhost:11434/api/version` eller `ollama list`. På Linux kontrollerer `systemctl status ollama` den installerte tjenesten. Statusen oppgir at serveren er utilgjengelig eller at en modell ikke er installert, før du sender en prompt. Så lenge serveren er utilgjengelig, kontrollerer CamCraft den på nytt hvert 5. sekund. **Test** viser **Testing...** og deretter et resultat som er bestått eller mislykket. Start Ollama hvis serveren er utilgjengelig. Installer nøyaktig den modellen som er oppgitt i **Model**, hvis den mangler, og velg deretter **Test** på nytt.

1. Velg **Offline local (Ollama)** (eller **Local Prompt-JSON** eller **Local Q&A (Read-Only)**).
2. La **Model** stå tomt (`Automatic: installed tool-capable model`), eller velg en installert modell fra **Choose model**, eller skriv det nøyaktige navnet i **Model**. Velg **Get Ollama models** for å bla i Ollama-biblioteket, eller åpne **Ollama setup** for lenker til nedlasting og installasjon.
3. Kryss av for **Offline only** i **Settings > AI**. AI Chat har en lenke dit.
4. Send den skrivebeskyttede forespørselen ovenfor.

Når **Model** er tomt på en lokal forhåndsinnstilling, kaller **Send** `GET /api/tags` og kontrollerer hver installerte modell i serverens rekkefølge med `POST /api/show`. CamCraft velger den første installerte modellen som støtter verktøy, og beholder bekreftelsesmodusen til den valgte forhåndsinnstillingen. Et uttrykkelig navn i **Model** blir stående slik det er skrevet inn, og erstattes aldri automatisk. Hvis undersøkelsen av egenskapene til én modell mislykkes, kontrollerer CamCraft de øvrige installerte modellene. Søket stopper ved 5 s per forespørsel og 20 s totalt. Når søket har kontrollert alle installerte modeller uten å finne en modell som støtter verktøy, oppgir CamCraft hvorfor og foreslår `ollama pull ornith-1.5:35b`. Hvis den totale tidsrammen utløper, ber den deg om å skrive inn et modellnavn i **Model**. Hvis forespørselen om modellisten mislykkes, ber den deg om å starte Ollama og sende på nytt. Hvis en chatforespørsel mislykkes etter automatisk valg, oppgir feilmeldingen den `automatic model` som ble valgt.

Sett disse miljøvariablene før `ollama serve`:

| Variabel | Virkning |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Endrer porten. Klienten ville trenge `http://127.0.0.1:11500/v1`. Panelet har ikke noe felt for endepunkt ennå; behold standardadressen for CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Gjør serveren tilgjengelig for andre datamaskiner. Alle på det nettverket kan bruke den. CamCrafts lokale panel kobler bare til loopback; det kan ikke koble til en ekstern GPU-server ennå. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Gir verktøylisten mer plass i konteksten. Bruk den hvis datamaskinen har nok minne. En liten kontekst kan avkorte verktøyene. |
| `OLLAMA_KEEP_ALIVE=30m` | Holder modellen lastet mellom meldingene. Dette unngår at den lastes på nytt ved hver Send. |

Med **Offline local (Ollama)** spør CamCraft Ollama ved hver **Send** om hva den navngitte modellen kan gjøre. En modell med verktøy endrer prosjektet. En modell uten verktøy foreslår endringer, og du bekrefter hver enkelt. En modell som ikke kan chatte, avvises med en melding som oppgir navnet på modellen. **Local Prompt-JSON** spør alltid før hver redigering av dokumentet. **Local Q&A (Read-Only)** kjører ingen verktøy og viser et banner. Disse to beholder modusen sin for alle Ollama-modeller.

Det lokale verktøysettet omfatter `rename_operation`, `edit_tool` og `set_work_material`. En lokal modell kan derfor gi en bearbeiding nytt navn, redigere et verktøy og angi materialet i arbeidsstykket. Disse verktøyene beholder de vanlige kontrollene, bekreftelsen og angrefunksjonen.

**Offline only** ligger i **Settings > AI** og lagres i appens innstillinger. Det stopper forhåndsinnstillinger for skytjenester før en forespørsel forlater appen. HTTP-klienten begrenser også tilkoblingen til loopback-endepunkter. Det konfigurerer ikke en ekstern agent: angi modellen og nettverkspolicyen for den agenten separat.

### Andre lokale kjøremiljøer: nåværende begrensning

Leverandørbiblioteket definerer disse endepunktene:

| Kjøremiljø | Endepunkt | Begrensning for konfigurasjon i panelet som leveres |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Kjøremiljøets basisadresse er http://127.0.0.1:8888. Det finnes ingen valgbar forhåndsinnstilling i panelet. |
| LM Studio | http://localhost:1234/v1 | Det finnes ingen valgbar forhåndsinnstilling i panelet. |
| llama-server | http://127.0.0.1:8080/v1 | Bibliotekets forhåndsinnstilling for verktøykall forventer at kjøremiljøet startes med **--jinja**. Det finnes ingen valgbar forhåndsinnstilling i panelet. |

Panelet har ikke noe felt for endepunkt. Alle tre lokale valg i panelet kobler til Ollama. Å starte Unsloth Studio, LM Studio eller llama-server får ikke panelet til å koble til det. Det finnes ingen støttet konfigurasjon i panelet for disse kjøremiljøene i denne versjonen. Bruk en kompatibel ekstern MCP-agent hvis den støtter kjøremiljøet ditt. Konfigurer den tilkoblingen i den eksterne agenten. Flagget **--jinja** tilhører llama-server, ikke CamCraft.

### Hva en chatrunde i Native-modus sender

I Native-modus sender hver runde verktøylisten og en kort systemprompt i tre deler: de felles MCP-reglene (teksten som `camcraft-cli mcp prompt` skriver ut), reglene for chatten og én linje om det åpne dokumentet. Chatreglene sier at `params` er ett flatt objekt som aldri pakkes inn i navnet på typen, at `source` er `"stock"` eller et modell- eller profilnavn fra dokumentet, at `edit_operation` skal brukes i stedet for å slette og legge til, og at du skal spørres før en sletting. Dokumentlinjen oppgir enhetene, modellene, profilene, verktøyene og bearbeidingene (bearbeidingene med typene sine), høyst tjue navn i hver liste og deretter "and N more (see get_job)" (og N til). Prompten er begrenset til 4,000 (fire tusen) tegn fordi den følger med i hver forespørsel. Med disse navnene gjetter en modell færre navn og parameterstrukturer. Modusene Prompt-JSON og Read-Only er ikke endret.

Med **Offline local (Ollama)** følger modusen for en runde modellen. Før den bygger verktøydataene, og så lenge forhåndsinnstillingen ikke låser en modus, spør arbeidsprosessen Ollama om modellen én gang for hver runde: en modell med verktøy får Native, og en chatmodell uten verktøy får Prompt-JSON. En feil i denne undersøkelsen stopper runden, og en modell som ikke kan chatte, avvises med en melding som oppgir navnet på modellen. **Local Prompt-JSON** og **Local Q&A (Read-Only)** beholder sin egen modus, og undersøkelsen velger aldri skrivebeskyttet modus. Leverandørlisten har én OpenAI-rad, **OpenAI (ChatGPT models)**.

### Eksterne MCP-servere i innstillingene

Innstillingsfilen kan liste opp eksterne MCP-servere i `externalMcpServers`. Hver oppføring har en `id` (navnerommet for verktøyene, som da heter `<id>__<tool>`), en `command` som startes direkte uten skall, tilhørende `args` og `enabled`, som er av som standard; CamCraft starter bare en oppføring med `enabled: true`. CamCraft har en stdio-klient for dem, men det finnes ingen innstillingsside for dem, og chatpanelet bruker dem ikke ennå. Underprosessen får et tømt miljø: bare en kort liste med navn slipper gjennom (PATH, HOME, USER, LANG, den midlertidige mappen og skjermen, med tilsvarende navn i Windows), pluss de navnene som oppføringen lister opp i `passEnv`. `passEnv` inneholder bare variabelnavn, aldri verdier. En kommandolinje som ser ut til å inneholde en hemmelighet, avvises. En oppføring kan også inneholde `trustedHash`, `allowCloudData` og `allowReadOnlyAuto`; CamCraft lagrer dem og utfører ingenting på grunnlag av dem ennå. En oppføring som CamCraft avviser, utelates fra listen som CamCraft bruker, med en merknad når innstillingene lastes. Filen beholder teksten i oppføringen uendret til du selv redigerer listen.

## Koble til en ekstern agent

Følg [Sette opp en MCP-klient](@/guide/automate/mcp.md#setting-up-an-mcp-client) for installerte stier til de kjørbare filene og komplette eksempler for headless eller tilkoblet modus for Claude Code, Claude Desktop, Codex CLI og Cursor. Den siden forklarer også konfigurasjonsfiler, bruk av anførselstegn, omstarter og tilkoblingsfeil. Andre klienter, for eksempel Gemini CLI eller Antigravity CLI, må ha støtte for lokal MCP over stdio; følg deres gjeldende konfigurasjonsanvisninger med den samme broen.

Velg **tilkoblet** modus for en jobb du kan følge med på. Oppsettet starter `camcraft-ui --mcp-port 7777`, og deretter starter klienten `camcraft-cli mcp --connect 127.0.0.1:7777` med de installerte stiene. Agenten deler det åpne dokumentet og angreloggen til dokumentet. Headless-modus har et eget dokument, ikke det som er i vinduet. Bekreft tilkoblingen med den [første kontrollen](#first-check) før du redigerer noe. Appen lytter bare på loopback og betjener én klient om gangen. Koble fra den første klienten før du kobler til en annen. En inaktiv klient kobles fra etter fem minutter uten en fullstendig forespørsel.

### Skripting i headless-modus

For et uavhengig dokument uten appvindu registrerer du den samme serveren med bare argumentet **mcp**, eller starter:

```text
camcraft-cli mcp
```

Serveren leser én JSON-RPC-melding per linje fra standard inndata. Den skriver protokollsvar til standard utdata. Et skript må holde prosessen i gang under hele jobben, sende forespørslene i rekkefølge og kontrollere hvert svar før det sender en forespørsel som avhenger av det.

Initialiser økten, send varselet om at initialiseringen er utført, og be deretter om det gjeldende skjemaet:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Eksemplene nedenfor er enkeltstående `tools/call`-forespørsler. En ekstern agent lager dem vanligvis for deg. Et headless-skript kan sende dem direkte. Headless-modus har ingen bekreftelsesdialog i panelet, så den som kjører skriptet, må ha kontroll over filstier og postprosessering. Lagre prosjektet før prosessen avsluttes hvis du trenger å beholde dokumentet.

## Fire gjennomgåtte CAM-oppgaver

Bruk en STEP-brakett med en plan bunn i en lomme til dette eksemplet. Kontroller enhetene, justeringen og dimensjonene før du starter. Emnet i eksemplet er 100 × 60 × 25 mm, sentrert i XY, fra Z=0 til Z=25. Det må omslutte den faktiske delen din. Tilpass disse dimensjonene og WCS til råemnet og fiksturen din. Bruk et nytt dokument til øvelsen.

Hver JSON-blokk nedenfor er en egen forespørsel. Erstatt modellstien, katalognavnet og ID-en til geometrielementet med virkelige verdier fra økten din. Forespørslene viser verktøyargumentene; de hevder ikke at en bestemt brakett, fres eller maskin er trygg.

## 1. Importer en modell og opprett en oppspenning og et emne

Ledetekst i panelet: «Importer bracket.step som bracket. Opprett en oppspenning med navnet Top. Angi et bokseformet emne på 100 x 60 x 25 mm. Sett arbeidsstykkets origo midt på toppen av det. Vis meg resultatet og stopp før du legger til en operasjon.»

Importen ber om filtilgang. Kontroller filstien og velg **Allow**, eller **Deny** hvis den er feil.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Kontroller den aktive oppspenningen, modellens plassering, emnet og WCS i vinduet. En deklarert oppspenning blir aktiv. Kommandoer for emne og WCS virker på denne oppspenningen. En annen modellposisjon krever en annen plassering eller innretting av emnet; boksens dimensjoner alene retter ikke inn delen.

## 2. Lag en lomme på en valgt flate, generer verktøybaner og les advarsler

Velg den plane bunnen i lommen i visningsvinduet. Kryss av for **Attach selection** før du sender: «Legg til en 2D Pocket med navnet Pocket floor på denne flaten. Bruk en egnet endefres fra katalogen. Generer den, verifiser den og rapporter alle advarsler. Ikke postprosesser.»

Les det faktiske utvalget og undersøk de tilgjengelige verktøyene og parameterne:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Bruk et virkelig katalognavn på en fres som passer i lommen. Operasjonen som vises som **2D Pocket**, bruker typen **Pocket**. Bekreft de gjeldende parameterne i operasjonslisten som returneres.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopier **model** og **id** for den valgte flaten fra **geometry_picks**. Alternativt kan du bruke den tilsvarende flateraden fra `list_features`. Erstatt ID-en nedenfor; gjett aldri en. Ikke kopier et visningsnavn (**name**) inn i ID-feltet. Hodeløs modus har ikke noe utvalg i visningsvinduet, så bruk listen over geometrielementer og kontroller den tiltenkte geometrien før generering.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Les hver oppføring i **findings**: **op**, **move**, **kind**, **message** og **blocks_post**. Funn på programnivå kan være uten operasjon eller bevegelse. Et verktøykall som ble fullført uten feil, beviser ikke at programmet er trygt. Løs blokkerende funn og kontroller den genererte banen over delen. Se [Lese en avvisning](@/guide/reference/refusals.md).

## 3. Endre en parameter og angre runden

Les først `get_job` og parameterskjemaet for typen. Noter den gjeldende matingen. Spør i en egen runde i panelet: «Endre matingen for Pocket floor til 300 mm/min. Ikke gjør noen annen endring. Fortell meg den forrige og den nye verdien.»

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Kontroller den nye verdien og statusen som utdatert. Velg **Undo Turn** på den fullførte runden for å tilbakestille endringene i den samlet. Denne knappen er bare tilgjengelig så lenge rundens endringer fortsatt er de nyeste oppføringene i historikken. En senere manuell endring deaktiverer den; ikke forvent at den overskriver senere arbeid. Les jobben på nytt for å bekrefte den opprinnelige matingen.

For en ekstern agent angrer `undo` den siste kommandoen, ikke en navngitt runde i chatten. I dette eksemplet med én endring gjenoppretter ett kall matingen:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Ikke send dette kallet i tillegg etter at du har brukt **Undo Turn**. Det ville angre en tidligere kommando. Generer på nytt og verifiser etter en parameterendring eller angring når operasjonen er utdatert.

## 4. Verifiser et program og postprosesser G-kode med bekreftelse i panelet

Velg først riktig maskin og postprosessor for den virkelige styringen. Bruk oppspennings- og maskinsidene til å kontrollere vandring, verktøy, holdere, fiksturer, nullpunktsforflytning og grenser. Maskinendringer krever også godkjenning. Ikke bruk en beleilig postprosessor bare for å fjerne en avvisning.

Ledetekst i panelet: «Generer jobben på nytt og verifiser hele programmet. Forklar hvert funn. Hvis det består, foreslå å skrive bracket.nc med postprosessoren jeg har valgt. Vent på bekreftelsen min.»

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Kontroller **ok**-resultatet for hele programmet, **gate**-problemene og **findings**. Løs alle blokkerende funn først. Det neste eksemplet bruker Fanuc bare når det samsvarer med den valgte maskinen og styringen; ellers må du erstatte det med navnet på riktig innebygd postprosessor eller stien til riktig .cps-fil.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panelet viser **Confirmation required**, verktøyet og argumentene til det. Kontroller målfilen og postprosessoren. **Allow** tillater denne forespørselen; **Deny** avviser den. Postprosessering krever alltid godkjenning i den kjørende appen. Godkjenning går ikke utenom postsperren. En utdatert operasjon, innskjæring i delen, kollisjon eller overskredet maskingrense fører fortsatt til at utdataene avvises.

Kontroller filstiene som returneres. Undersøk NC-programmet i G-kodeviseren og prøv det ut på maskinen med verkstedets normale prosedyre før du skjærer. Se [Postprosessering](@/guide/check-and-post/posting.md).

## Personvern og feilsøking

Skyforespørsler sender ledeteksten, verktøybeskrivelsene samt samtalen og verktøyresultatene til den valgte leverandøren. En modell kan lese detaljer i dokumentet gjennom verktøyene sine. Bruk bare en skyleverandør for data du har lov til å sende til den. **Attach selection** må slås på aktivt. **Attach screenshot** er deaktivert fordi opptak av visningsvinduet ikke er tilgjengelig. Frakoblet modus styrer transporten i appen, ikke andre programmer eller deres nettverksaktivitet.

| Symptom | Hva du skal kontrollere |
|---|---|
| En modell kan ikke kalle verktøy | CamCraft bruker foreslåtte endringer for en Ollama-modell uten verktøy, og du bekrefter hver enkelt. Velg en modell med verktøy for å kjøre dem direkte. |
| Et lite kontekstvindu mister tidligere detaljer | Arbeid i korte runder med én oppgave. Be om den gjeldende jobben på nytt og kontroller svarene fra verktøyene. Ikke regn et ufullstendig svar som en fullført endring. |
| En feil om avvist tilkobling eller «could not be reached» | Start først det lokale kjøremiljøet eller lytteren i appen. Kontroller nøyaktig vert og port. De lokale forhåndsinnstillingene i panelet krever Ollama på port 11434. MCP-broen bruker appens separate port, 7777 i denne veiledningen. |
| HTTP 401 eller 403, eller en avvist nøkkel | Kontroller den angitte miljøvariabelen eller nøkkelringkontoen, tilgangen hos leverandøren og modell-ID-en. En utdatert nøkkel i miljøet overstyrer nøkkelringen. Start på nytt etter at du har endret oppstartsmiljøet. Ikke lim inn nøkkelen i samtalen. |
| «offline-only mode blocks cloud provider» (frakoblet modus blokkerer skyleverandøren) | Velg en lokal forhåndsinnstilling, eller fjern avkryssingen for Offline only når bruk av skyen er tilsiktet. |
| Et verktøy blir avvist | Les den oppgitte årsaken og kontroller det gjeldende dokumentet. Et mislykket verktøykall er ikke en vellykket endring. |
| En tilkoblet agent kan ikke åpne et prosjekt | Åpne det selv med File > Open. Aktive økter avviser å erstatte dokumentet gjennom `open_project`. |

Noen leseverktøy, for eksempel `list_features`, godtar `compact` for å holde svarene korte, og lokale modeller får et mindre kjernesett med verktøy. Denne veiledningen beskriver kontrollene, flaggene og verktøyene som er utgitt.

<a id="first-check"></a>

## Første kontroll

For en ekstern klient må du først kontrollere statusen for CamCraft-serveren og verktøylisten i klienten. Listing av verktøy (`tools/list`) krever ingen forespørsel til en modell og intet betalt kall til en leverandør. Hvis du bruker en ledetekst til en agent, kan leverandøren av den fakturere den samtalen:

> Bruk bare CamCraft-serveren. List opp verktøyene i den, og kall deretter `list_operation_types` med `{}`. Rapporter de tilgjengelige operasjonstypene. Ikke importer, rediger, generer, lagre eller postprosesser noe.

Vellykket betyr en verktøyliste som ikke er tom, og et resultat med operasjonstyper, parametere og standardverdier, ikke bare at modellen sier at den er tilkoblet. I tilkoblet modus må du også kalle `get_job` og sammenligne oppspenningen der med det åpne vinduet. Dette leser bare og endrer ingenting. I hodeløs modus er det normalt med en tom, uavhengig jobb. Ingen av kontrollene beviser at et program for maskinering er trygt. Ved feil, bruk [Diagnostikk av tilkoblingen](@/guide/automate/mcp.md#connection-diagnostics). For panelet i appen, bruk ledeteksten som bare leser den gjeldende jobben, i leverandøroppsettet ovenfor; konfigurasjonen for eksterne klienter konfigurerer ikke AI Chat.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
