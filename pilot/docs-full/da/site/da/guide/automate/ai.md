+++
title = "Brug AI med CamCraft"
description = "Opsæt AI Chat eller en ekstern MCP-agent, opret et CAM-job, fortryd ændringer, og bekræft postprocessering."
weight = 3
aliases = ["guide/ai/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Brug **AI Chat** til en model i appen, eller tilslut en ekstern MCP-agent til det åbne vindue. Begge bruger dokumentkommandoerne og sikkerhedskontrollerne. Et svar fra AI er et forslag. Undersøg kortene for dens værktøjskald, geometrien og værktøjsbanerne, før du accepterer et program.

## Opsæt panelet i appen

Brug den native desktopapp. Åbn **View > Panels > AI Chat**. Vælg **Provider**, vælg en model i **Choose model**, eller skriv dens navn i **Model**, og skriv i **Prompt**. Vælg **Send** for at starte en tur. **Cancel** stopper det videre arbejde; undersøg bagefter kortene for de gennemførte værktøjskald.

### Cloududbydere

En API-nøgle er en hemmelighed, der lader CamCraft bruge din konto hos udbyderen. Hold den hemmelig, ligesom en adgangskode. Skriv den ikke i en chatprompt eller en projektfil. Brug af cloudtjenester kan koste penge ud over et chatabonnement.

Vælg en cloududbyder i **Provider**, og vælg derefter **Set API key...**. Indsæt nøglen i adgangskodefeltet, og vælg **Save key** (eller **Cancel key entry** for at lukke uden at gemme). CamCraft gemmer nøglen i operativsystemets nøglering. Feltet ryddes, når du gemmer, annullerer eller skifter udbyder. CamCraft viser aldrig den gemte nøgle. Vil du erstatte den, skal du bruge **Set API key...** igen.

Status vises, når du vælger en udbyder. **Ready (key from keychain)** eller **Ready (key from environment; overrides the keychain)** betyder, at CamCraft har fundet en nøgle. Det beviser ikke, at nøglen virker, eller at der er kredit på kontoen. **No key - Set API key...** betyder, at du skal tilføje en nøgle. **Test** er deaktiveret, indtil CamCraft finder en nøgle. Vælg **Test** for at kontrollere adgangen med en lille forespørgsel til den valgte model. CamCraft fjerner mellemrum omkring teksten i **Model**. Et tomt felt **Model** bruger udbyderens standardmodel og viser dens ID som hjælpetekst i feltet. Resultatet angiver den model, der blev testet. Hvis du redigerer **Model** efter en test, viser status `Model changed. Click Test to test this model.`. Åbn **API key help** i panelet for at få links om udbyderens nøgler, fakturering og forbrugsgrænser. En mislykket test viser årsagen (f.eks. en afvist nøgle, en ukendt model, fakturering, en hastighedsbegrænsning eller netværket), modellen og værten, hvad du kan prøve, og udbyderens fejltekst. Nøglen vises aldrig. Appens log får den samme tekst, så du kan føje den til en fejlrapport. Udbyderen kan opkræve betaling for denne forespørgsel. Fjern markeringen i **Offline only** i **Settings > AI** før en cloudtest. **Remove** sletter kun posten i nøgleringen. Det tilbagekalder ikke nøglen hos udbyderen og fjerner ikke en miljøvariabel.

#### Hent en Anthropic-nøgle

1. Log ind på [Anthropic-konsollen](https://platform.claude.com/settings/keys), og åbn derefter **Settings > API keys**.
2. Vælg **Create key**. Giv den et navn, f.eks. **CamCraft on my Mac**. Det hjælper dig med senere at tilbagekalde kun denne nøgle. Hvis konsollen spørger **Where does your code run?**, skal du vælge **Somewhere else - Use an API key**. De andre valg giver ikke en nøgle.
3. Kopiér nøglen med det samme. Den begynder med `sk-ant-`, og konsollen viser den kun én gang.
4. Indsæt den i **Set API key...** i CamCraft, og gem den.
5. Hold den hemmelig. Slet den på den samme side med API-nøgler for at tilbagekalde den.
6. Kontrollér [fakturering](https://platform.claude.com/settings/billing) og [forbrugsgrænser](https://platform.claude.com/settings/spend-limits) før brug. Forespørgsler til cloudtjenesten bruger kredit.

Se Anthropics [vejledning til API-nøgler](https://platform.claude.com/docs/en/get-api-key).

#### Hent en OpenAI-nøgle

1. Log ind på [OpenAI's side med API-nøgler](https://platform.openai.com/api-keys).
2. Opret en hemmelig nøgle. Giv den et navn, f.eks. **CamCraft on my Mac**.
3. Kopiér den med det samme. Gem hemmeligheden, når siden viser den.
4. Indsæt den i **Set API key...** i CamCraft, og gem den.
5. Hold den hemmelig. Slet den på den samme side med API-nøgler for at tilbagekalde den.
6. Kontrollér [API-fakturering](https://platform.openai.com/settings/organization/billing/overview) og [grænser](https://platform.openai.com/settings/organization/limits) før brug. Et ChatGPT-abonnement giver ikke kredit til API'et.

#### Hent en Gemini-nøgle

Et abonnement på Gemini-appen omfatter ikke en API-nøgle. Opret nøglen i Google AI Studio med din Google-konto.

1. Log ind på [Google AI Studio](https://aistudio.google.com/api-keys).
2. Opret en API-nøgle til dit Google Cloud-projekt. Giv den et navn, der identificerer denne computer.
3. Kopiér nøglen, og hold den hemmelig.
4. Indsæt den i **Set API key...** i CamCraft, og gem den.
5. Slet nøglen på den samme side med API-nøgler for at tilbagekalde den.
6. Læs [fakturering for Gemini API](https://ai.google.dev/gemini-api/docs/billing). Kontrollér projektets fakturering og kvoter før brug.

#### Nøgler fra miljøvariabler og valg af model

| Valg af udbyder | Legitimationsoplysning | Standardmodel | Opsætning |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Vælg denne forudindstilling for at bruge standardmodellen, eller vælg eller skriv et andet Claude-model-ID i **Model**. |
| OpenAI (ChatGPT-modeller) | OPENAI_API_KEY | `gpt-6.2-sol` | Bruger Responses API. En model, der kun understøtter Chat Completions, kan ikke bruges. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Vælg denne forudindstilling for at bruge standardmodellen, eller vælg eller skriv et andet Google Gemini-model-ID. |

Fjern markeringen i **Offline only** i **Settings > AI** for at bruge en cloududbyder. Send en forespørgsel, der kun læser: “Læs det aktuelle job, og fortæl mig, hvilken opspænding der er aktiv. Ændr ingenting.” Kontrollér, at den returnerede opspænding stemmer overens med Browser.

Appen læser først miljøvariablen, hvis den ikke er tom, og derefter operativsystemets nøglering. En nøgle fra en miljøvariabel tilsidesætter en gemt nøgle, også en erstatningsnøgle, som du gemmer. Fjern variablen fra appens startmiljø for at bruge den gemte nøgle. Genstart appen, når du har ændret dens startmiljø. En app, der startes fra Dock, modtager normalt ikke variabler fra din shell.

Tjenesten i nøgleringen er **camcraft-ai**. Kontiene er **anthropic**, **openai** og **gemini**. Den native lagring bruger macOS Keychain, Windows Credential Manager eller freedesktop Secret Service på Linux. CamCraft melder en fejl ved adgang til nøgleringen og nævner den ved navn. Nøgler gemmes ikke i CAM-projektet eller i indstillingsfilen.

#### Anmodninger om tilladelse fra operativsystemets nøglering

Ved den første **Send**, efter at du har gemt en nøgle, kan macOS meddele, at CamCraft vil bruge fortrolige oplysninger, der er gemt i **camcraft-ai**. macOS kan bede om adgangskoden til nøgleringen **login**. Det er normalt din adgangskode til login på din Mac. Indtast den i macOS-dialogen, aldrig i CamCrafts nøglefelt. Vælg **Always Allow** for at tillade senere læsninger. **Allow** tillader én enkelt læsning, så macOS kan spørge igen ved næste **Send**. En kontrol af, om udbyderen er klar, eller **Test** kan også udløse denne anmodning.

CamCraft er ikke kodesigneret. Efter en opdatering kan macOS spørge igen, fordi applikationen er ændret. Det er forventet.

Windows gemmer nøglen i **Credential Manager**. Windows kan bede om tilladelse eller kontogodkendelse, eller det kan give adgang uden at spørge. Linux bruger **Secret Service**, f.eks. en nøglering i skrivebordsmiljøet. Skrivebordsmiljøet kan bede dig om at låse nøgleringen op eller godkende adgang. Hvis ingen Secret Service er tilgængelig, melder CamCraft, at lagringen ikke er tilgængelig.

### Ollama og ren offlinetilstand

Installer Ollama fra [downloadsiden](https://ollama.com/download), og start det derefter. Følg [hurtigstartvejledningen](https://docs.ollama.com/quickstart) for at installere en model. Kør f.eks. `ollama pull ornith-1.5:35b` i Terminal. Vælg en model, der kan være i din computers hukommelse.

Ollama kører på http://localhost:11434. Panelet bruger dets OpenAI-kompatible endpoint på http://localhost:11434/v1. CamCraft starter ikke Ollama. Start først Ollama-appen, eller kør `ollama serve`. Hvis Ollama-appen findes i din menulinje, kører serveren allerede. Hvis appen ikke kører, skal du starte serveren med `ollama serve`. Kontrollér den med `curl http://localhost:11434/api/version` eller `ollama list`. På Linux kontrollerer `systemctl status ollama` den installerede tjeneste. Statussen nævner en utilgængelig server eller en ikke-installeret model, før du sender en prompt. Så længe serveren er utilgængelig, kontrollerer CamCraft den igen hvert 5. sekund. **Test** viser **Testing...** og derefter et bestået eller fejlet resultat. Start Ollama, hvis serveren er utilgængelig. Installér præcis den model, der er angivet i **Model**, hvis den mangler, og vælg derefter **Test** igen.

1. Vælg **Offline local (Ollama)** (eller **Local Prompt-JSON** eller **Local Q&A (Read-Only)**).
2. Lad **Model** være tomt (`Automatic: installed tool-capable model`), eller vælg en installeret model fra **Choose model**, eller skriv dens nøjagtige navn i **Model**. Vælg **Get Ollama models** for at gennemse Ollama-biblioteket, eller åbn **Ollama setup** for at få links til download og installation.
3. Sæt flueben ved **Offline only** i **Settings > AI**. AI Chat har et link dertil.
4. Send den skrivebeskyttede forespørgsel ovenfor.

Når **Model** er tomt i en lokal forudindstilling, kalder **Send** `GET /api/tags` og kontrollerer hver installeret model i serverens rækkefølge med `POST /api/show`. CamCraft vælger den første installerede model, der understøtter værktøjer, og beholder samtidig den valgte forudindstillings bekræftelsestilstand. Et udtrykkeligt navn i **Model** bliver stående, som det er indtastet, og erstattes aldrig automatisk. Hvis undersøgelsen af én models egenskaber mislykkes, kontrollerer CamCraft de øvrige installerede modeller. Søgningen efter modeller stopper ved 5 s pr. forespørgsel og 20 s i alt. Når søgningen har kontrolleret alle installerede modeller uden at finde en model, der understøtter værktøjer, oplyser CamCraft hvorfor og foreslår `ollama pull ornith-1.5:35b`. Hvis det samlede tidsbudget udløber, beder programmet dig om at indtaste et modelnavn i **Model**. Hvis forespørgslen om modellisten mislykkes, beder det dig om at starte Ollama og sende igen. Hvis en chatforespørgsel mislykkes efter automatisk valg, nævner fejlmeddelelsen den `automatic model`, der blev valgt.

Indstil disse miljøvariabler før `ollama serve`:

| Variabel | Virkning |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Ændrer porten. Klienten skal så bruge `http://127.0.0.1:11500/v1`. Panelet har endnu ikke et felt til endpoint; behold standardadressen til CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Gør serveren tilgængelig for andre computere. Alle på det netværk kan bruge den. CamCrafts lokale panel opretter kun forbindelse til loopback; det kan endnu ikke oprette forbindelse til en ekstern GPU-server. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Giver værktøjslisten mere plads i konteksten. Brug den, hvis computeren har nok hukommelse. En lille kontekst kan afskære værktøjerne. |
| `OLLAMA_KEEP_ALIVE=30m` | Holder modellen indlæst mellem meddelelser. Derved undgås en genindlæsning ved hver Send. |

Med **Offline local (Ollama)** spørger CamCraft ved hver **Send** Ollama om, hvad den navngivne model kan. En model med værktøjer ændrer projektet. En model uden værktøjer foreslår ændringer, og du bekræfter hver enkelt. En model, der ikke kan chatte, afvises med en meddelelse, der nævner modellen. **Local Prompt-JSON** spørger altid før hver redigering af dokumentet. **Local Q&A (Read-Only)** kører ingen værktøjer og viser et banner. Disse to beholder deres tilstand for hver Ollama-model.

Det lokale værktøjssæt omfatter `rename_operation`, `edit_tool` og `set_work_material`. En lokal model kan derfor omdøbe en operation, redigere et værktøj og indstille emnets materiale. Disse værktøjer beholder deres sædvanlige kontroller, bekræftelse og fortrydelse.

**Offline only** findes i **Settings > AI** og gemmes i appens indstillinger. Den blokerer forudindstillinger til skyen, før en forespørgsel forlader appen. HTTP-klienten begrænser også forbindelsen til loopback-endpoints. Den konfigurerer ikke en ekstern agent: indstil den agents model og netværkspolitik separat.

### Andre lokale runtimes: nuværende begrænsning

Udbyderbiblioteket definerer disse endpoints:

| Runtime | Endpoint | Begrænsning for opsætning i det leverede panel |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Runtimens basisadresse er http://127.0.0.1:8888. Der er ingen forudindstilling, der kan vælges i panelet. |
| LM Studio | http://localhost:1234/v1 | Der er ingen forudindstilling, der kan vælges i panelet. |
| llama-server | http://127.0.0.1:8080/v1 | Bibliotekets forudindstilling til værktøjskald forventer, at runtimen starter med **--jinja**. Der er ingen forudindstilling, der kan vælges i panelet. |

Panelet har ikke et felt til endpoint. Alle tre lokale valg i panelet opretter forbindelse til Ollama. At starte Unsloth Studio, LM Studio eller llama-server får ikke panelet til at oprette forbindelse til dem. Der er ingen understøttet opsætning af panelet til disse runtimes i denne version. Brug en kompatibel ekstern MCP-agent, hvis den understøtter din runtime. Konfigurér den forbindelse i den eksterne agent. Flaget **--jinja** hører til llama-server, ikke til CamCraft.

### Hvad en chattur i Native-tilstand sender

I Native-tilstand sender hver tur værktøjslisten og en kort systemprompt i tre dele: de fælles MCP-regler (den tekst, som `camcraft-cli mcp prompt` udskriver), chattens regler og én linje om det åbne dokument. Chatreglerne siger, at `params` er ét fladt objekt, der aldrig pakkes ind i typenavnet, at `source` er `"stock"` eller et model- eller profilnavn fra dokumentet, at der skal bruges `edit_operation` i stedet for at slette og tilføje, og at du skal spørges før en sletning. Dokumentlinjen nævner enheder, modeller, profiler, værktøjer og operationer (operationerne med deres typer), højst tyve navne i hver liste og derefter "and N more (see get_job)". Prompten er begrænset til 4,000 (fire tusind) tegn, fordi den følger med hver forespørgsel. Med disse navne gætter en model færre navne og parameterstrukturer. Tilstandene Prompt-JSON og Read-Only er ikke ændret.

Med **Offline local (Ollama)** følger en turs tilstand modellen. Før den opbygger værktøjsdelen af forespørgslen, og så længe forudindstillingen ikke låser en tilstand, spørger arbejdsprocessen Ollama om modellen én gang for hver tur: en model med værktøjer får Native, og en chatmodel uden værktøjer får Prompt-JSON. En fejl ved denne undersøgelse stopper turen, og en model, der ikke kan chatte, afvises med en meddelelse, der nævner modellen. **Local Prompt-JSON** og **Local Q&A (Read-Only)** beholder deres egen tilstand, og undersøgelsen vælger aldrig skrivebeskyttet tilstand. Udbyderlisten har én OpenAI-række, **OpenAI (ChatGPT models)**.

### Eksterne MCP-servere i indstillingerne

Indstillingsfilen kan angive eksterne MCP-servere i `externalMcpServers`. Hver post har et `id` (navnerummet for dens værktøjer, som derefter hedder `<id>__<tool>`), en `command`, der startes direkte uden shell, dens `args` og `enabled`, som er slået fra som standard; CamCraft starter kun en post med `enabled: true`. CamCraft har en stdio-klient til dem, men der er ingen indstillingsside til dem, og chatpanelet bruger dem endnu ikke. Underprocessen får et ryddet miljø: kun en kort liste af navne videregives (PATH, HOME, USER, LANG, den midlertidige mappe og skærmen, med deres tilsvarende navne i Windows) plus de navne, som posten angiver i `passEnv`. `passEnv` indeholder kun variabelnavne, aldrig værdier. En kommandolinje, der ser ud til at indeholde en hemmelighed, afvises. En post kan også indeholde `trustedHash`, `allowCloudData` og `allowReadOnlyAuto`; CamCraft gemmer dem og handler endnu ikke på dem. En post, som CamCraft afviser, udelades af den liste, som CamCraft bruger, med en bemærkning, når indstillingerne indlæses. Filen beholder postens tekst uændret, indtil du selv redigerer listen.

## Tilslut en ekstern agent

Følg [Opsætning af en MCP-klient](@/guide/automate/mcp.md#setting-up-an-mcp-client) for stier til de installerede programfiler og komplette eksempler i headless- eller tilsluttet tilstand til Claude Code, Claude Desktop, Codex CLI og Cursor. Den side forklarer også konfigurationsfiler, brug af anførselstegn, genstarter og forbindelsesfejl. Andre klienter, f.eks. Gemini CLI eller Antigravity CLI, kræver understøttelse af lokal stdio-MCP; brug deres aktuelle konfigurationsvejledning med den samme bro.

Vælg **tilsluttet** tilstand til en opgave, du kan følge med i. Opsætningen starter `camcraft-ui --mcp-port 7777`, og derefter starter klienten `camcraft-cli mcp --connect 127.0.0.1:7777` med de installerede stier. Agenten deler det åbne dokument og dets fortrydelseshistorik. Headless-tilstand har et separat dokument, ikke det i vinduet. Bekræft forbindelsen med den [første kontrol](#first-check) før en redigering. Appen lytter kun på loopback og betjener én klient ad gangen. Afbryd den første klient, før du tilslutter en anden. En inaktiv klient afbrydes efter fem minutter uden en komplet forespørgsel.

### Headless-scripting

Til et uafhængigt dokument uden appvindue skal du registrere den samme server med kun argumentet **mcp** eller starte:

```text
camcraft-cli mcp
```

Serveren læser én JSON-RPC-meddelelse pr. linje fra standardinput. Den skriver protokolsvar til standardoutput. Et script skal holde processen i live under hele opgaven, sende forespørgsler i rækkefølge og kontrollere hvert svar, før det sender en forespørgsel, der afhænger af det.

Initialisér sessionen, send meddelelsen om, at initialiseringen er udført, og anmod derefter om det aktuelle skema:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Eksemplerne nedenfor er enkeltstående `tools/call`-forespørgsler. En ekstern agent udfører dem normalt for dig. Et headless-script kan sende dem direkte. Headless-tilstand har ingen bekræftelsesdialog i et panel, så den, der kører scriptet, skal have kontrol over filstier og postprocessering. Gem projektet, før processen slutter, hvis du har brug for at beholde dets dokument.

## Fire gennemarbejdede CAM-opgaver

Brug et STEP-beslag med en plan lommebund til dette eksempel. Kontrollér dets enheder, justering og mål, før du begynder. Materialet i eksemplet er 100 × 60 × 25 mm, centreret i XY, fra Z=0 til Z=25. Det skal omslutte din faktiske maskindel. Tilpas disse mål og WCS til dit råemne og din emneholder. Brug et nyt dokument til øvelsen.

Hver JSON-blok nedenfor er en separat anmodning. Erstat modelstien, katalognavnet og feature-ID'et med rigtige værdier fra din session. Anmodningerne viser værktøjernes argumenter; de fastslår ikke, at en bestemt bracket, fræser eller maskine er sikker.

## 1. Importér en model, og opret en opspænding og et råemne

Prompt i panelet: ”Importér bracket.step som bracket. Opret en opspænding med navnet Top. Angiv et kasseformet råemne på 100 gange 60 gange 25 mm. Placér emnets referencepunkt midt på råemnets top. Vis mig resultatet, og stop, før du tilføjer en operation.”

Importen beder om filadgang. Kontrollér stien, og vælg **Allow**, eller **Deny**, hvis den er forkert.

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

Kontrollér den aktive opspænding, modellens placering, råemnet og WCS i vinduet. En oprettet opspænding bliver aktiv. Kommandoer for råemne og WCS virker på den opspænding. En anden modelposition kræver en anden placering eller justering af råemnet; kassens mål alene justerer ikke maskindelen.

## 2. Lav en lomme på en valgt flade, generér værktøjsbaner, og læs advarslerne

Vælg den plane lommebund i visningsområdet. Markér **Attach selection**, før du sender: ”Tilføj en 2D Pocket med navnet Pocket floor på denne flade. Brug en passende skaftfræser fra kataloget. Generér den, verificér den, og rapportér alle advarsler. Postprocessér ikke.”

Læs det faktiske valg, og gennemse de tilgængelige værktøjer og parametre:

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

Brug et rigtigt katalognavn på en fræser, der passer til lommen. Den viste operation **2D Pocket** bruger typen **Pocket**. Bekræft dens aktuelle parametre i den returnerede liste over operationer.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopiér den valgte flades **model** og **id** fra **geometry_picks**. Du kan også bruge den tilsvarende række for fladen fra `list_features`. Erstat ID'et nedenfor; gæt aldrig et. Kopiér ikke et vist **name** ind i ID-feltet. Headless-tilstand har intet valg i visningsområdet, så brug feature-listen, og kontrollér den tilsigtede geometri før genereringen.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Læs hvert element i **findings**: **op**, **move**, **kind**, **message** og **blocks_post**. Fund på programniveau kan være uden operation eller bevægelse. Et værktøjskald, der er gennemført uden fejl, beviser ikke, at programmet er sikkert. Løs de blokerende fund, og kontrollér den genererede bane hen over maskindelen. Se [Sådan læser du et afslag](@/guide/reference/refusals.md).

## 3. Ændr en parameter, og fortryd runden

Læs først `get_job` og parameterskemaet for operationstypen. Notér den aktuelle tilspænding. Skriv i en separat runde i panelet: ”Ændr tilspændingen for Pocket floor til 300 mm/min. Foretag ingen andre ændringer. Fortæl mig den tidligere og den nye værdi.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Kontrollér den nye værdi og forældet-status. Vælg **Undo Turn** på den afsluttede runde for at fortryde alle dens ændringer på én gang. Knappen er kun tilgængelig, så længe rundens redigeringer stadig er de seneste punkter i historikken. En senere manuel redigering deaktiverer den; forvent ikke, at den overskriver senere arbejde. Læs jobbet igen for at bekræfte den oprindelige tilspænding.

For en ekstern agent fortryder `undo` den sidste kommando, ikke en bestemt chatrunde. I dette eksempel med én redigering gendanner ét kald tilspændingen:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Send ikke også det kald efter at have brugt **Undo Turn**. Det ville fortryde en tidligere kommando. Regenerér og verificér efter en parameterændring eller fortrydelse, hver gang operationen er forældet.

## 4. Verificér et program, og postprocessér G-kode med bekræftelse i panelet

Vælg først den korrekte maskine og postprocessor til den faktiske styring. Brug siderne for opspænding og maskine til at kontrollere vandring, værktøjer, værktøjsholdere, emneholdere, nulpunktforskydning og grænser. Ændringer af maskinen kræver også godkendelse. Brug ikke en bekvem postprocessor blot for at fjerne et afslag.

Prompt i panelet: ”Regenerér jobbet, og verificér hele programmet. Forklar hvert fund. Hvis det består, så foreslå at skrive bracket.nc med den postprocessor, jeg har valgt. Vent på min bekræftelse.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Kontrollér resultatet **ok** for hele programmet, problemerne under **gate** og **findings**. Løs alle blokerende fund først. Det næste eksempel bruger kun Fanuc, når den passer til den valgte maskine og styring; ellers skal du erstatte den med navnet på din korrekte indbyggede postprocessor eller stien til en .cps-fil.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panelet viser **Confirmation required**, værktøjet og dets argumenter. Kontrollér destinationen og postprocessoren. **Allow** tillader denne anmodning; **Deny** afviser den. Postprocessering kræver altid godkendelse i den kørende app. Godkendelse omgår ikke postprocessorens spærre. En forældet operation, en utilsigtet indskæring i emnet (gouge), en kollision eller en overskredet maskingrænse afviser stadig outputtet.

Kontrollér de returnerede filstier. Gennemse NC-programmet i G-kodevisningen, og afprøv det på maskinen efter værkstedets normale procedure, før du skærer. Se [Postprocessering](@/guide/check-and-post/posting.md).

## Privatliv og fejlfinding

Anmodninger til skyen sender prompten, værktøjsbeskrivelserne samt samtalen og værktøjsresultaterne til den valgte udbyder. En model kan læse oplysninger om dokumentet gennem sine værktøjer. Brug kun en cloududbyder til data, som du må sende til den. **Attach selection** skal aktivt tilvælges. **Attach screenshot** er deaktiveret, fordi det ikke er muligt at optage visningsområdet. Offline-only-tilstanden styrer transporten i selve appen, ikke andre programmer eller deres netværksaktivitet.

| Symptom | Det skal du kontrollere |
|---|---|
| En model kan ikke kalde værktøjer | CamCraft bruger foreslåede ændringer til en Ollama-model uden værktøjer, og du bekræfter hver enkelt. Vælg en model med værktøjer for at køre dem direkte. |
| Et lille kontekstvindue mister tidligere detaljer | Arbejd i korte runder med én opgave. Bed om det aktuelle job igen, og kontrollér værktøjernes svar. Betragt ikke et ufuldstændigt svar som en gennemført redigering. |
| En fejl om afvist forbindelse eller “could not be reached” | Start først den lokale runtime eller appens lytter. Kontrollér den nøjagtige vært og port. Panelets lokale forudindstillinger kræver Ollama på port 11434. MCP-broen bruger appens separate port, 7777 i denne vejledning. |
| HTTP 401 eller 403 eller en afvist nøgle | Kontrollér den navngivne miljøvariabel eller nøgleringskonto, adgangen hos udbyderen og model-ID'et. En forældet nøgle i miljøet tilsidesætter nøgleringen. Genstart efter at have ændret startmiljøet. Indsæt ikke nøglen i samtalen. |
| “offline-only mode blocks cloud provider” | Vælg en lokal forudindstilling, eller fjern markeringen i Offline only, når det er meningen at bruge skyen. |
| Et værktøj bliver afvist | Læs den begrundelse, som afslaget angiver, og kontrollér det aktuelle dokument. Et mislykket værktøjskald er ikke en gennemført redigering. |
| En agent i en kørende session kan ikke åbne et projekt | Åbn det selv med File > Open. Kørende sessioner afviser at erstatte dokumentet via `open_project`. |

Nogle læseværktøjer, såsom `list_features`, tager `compact` for at holde svarene korte, og lokale modeller får et mindre kernesæt af værktøjer. Denne vejledning beskriver de betjeningselementer, flag og værktøjer, der er udgivet.

<a id="first-check"></a>

## Første kontrol

For en ekstern klient skal du først kontrollere dens status for CamCraft-serveren og dens værktøjsliste. Visning af værktøjslisten (`tools/list`) kræver ingen modelanmodning og intet betalt kald til en udbyder. Hvis du bruger en prompt til en agent, kan dens udbyder fakturere den samtale:

> Brug kun CamCraft-serveren. Vis dens værktøjer, og kald derefter `list_operation_types` med `{}`. Rapportér de tilgængelige operationstyper. Du må ikke importere, redigere, generere, gemme eller postprocessere noget.

Succes betyder en værktøjsliste, der ikke er tom, og et resultat med operationstyper, parametre og standardværdier, ikke blot at modellen siger, at den har forbindelse. I tilsluttet tilstand skal du også kalde `get_job` og sammenligne dens opspænding med det åbne vindue. Dette kald læser kun og ændrer intet. I headless-tilstand er et tomt, uafhængigt job normalt. Ingen af de to kontroller beviser, at et bearbejdningsprogram er sikkert. Ved fejl skal du bruge [Diagnosticering af forbindelsen](@/guide/automate/mcp.md#connection-diagnostics). Til panelet i appen skal du bruge den prompt om det aktuelle job, der kun læser, i opsætningen af udbyderen ovenfor; konfigurationen af den eksterne klient konfigurerer ikke AI Chat.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
