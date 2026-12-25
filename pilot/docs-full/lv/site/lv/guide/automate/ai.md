+++
title = "MI izmantošana ar CamCraft"
description = "Iestatiet AI Chat vai ārēju MCP aģentu, izveidojiet CAM uzdevumu, atsauciet izmaiņas un apstipriniet izvadi ar postprocesoru."
weight = 3
aliases = ["guide/ai/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Izmantojiet **AI Chat**, ja vēlaties lietot MI modeli pašā lietotnē, vai pieslēdziet atvērtajam logam ārēju MCP aģentu. Abos gadījumos tiek izmantotas dokumenta komandas un drošības pārbaudes. MI atbilde ir priekšlikums. Pirms pieņemat programmu, pārbaudiet MI atbildes rīku kartītes, ģeometriju un instrumenta trajektorijas.

## Lietotnes paneļa iestatīšana

Izmantojiet darbvirsmas lietotni. Atveriet **View > Panels > AI Chat**. Izvēlieties **Provider**, izvēlieties modeli no **Choose model** vai ierakstiet tā nosaukumu laukā **Model** un rakstiet laukā **Prompt**. Izvēlieties **Send**, lai sāktu gājienu. **Cancel** aptur turpmāko darbu; pēc tam pārbaudiet pabeigto rīku kartītes.

### Mākoņpakalpojumu sniedzēji

API atslēga ir slepena virkne, kas ļauj CamCraft izmantot jūsu kontu pie pakalpojumu sniedzēja. Glabājiet to slepenībā tāpat kā paroli. Neievietojiet to tērzēšanas uzvednē vai projekta failā. Mākoņpakalpojuma izmantošana var maksāt naudu atsevišķi no tērzēšanas abonementa.

Izvēlieties mākoņpakalpojuma **Provider**, pēc tam izvēlieties **Set API key...**. Ielīmējiet atslēgu paroles laukā un izvēlieties **Save key** (vai **Cancel key entry**, lai aizvērtu bez saglabāšanas). CamCraft glabā atslēgu operētājsistēmas atslēgu saišķī. Lauks tiek notīrīts pēc saglabāšanas, atcelšanas vai pakalpojumu sniedzēja maiņas. CamCraft nekad nerāda saglabāto atslēgu. Lai to nomainītu, vēlreiz izmantojiet **Set API key...**.

Statuss parādās, kad izvēlaties pakalpojumu sniedzēju. **Ready (key from keychain)** vai **Ready (key from environment; overrides the keychain)** nozīmē, ka CamCraft ir atradis atslēgu. Tas nepierāda, ka atslēga darbojas vai ka kontā ir kredīti. **No key - Set API key...** nozīmē, ka jums jāpievieno atslēga. **Test** paliek neaktīva, kamēr CamCraft neatrod atslēgu. Izvēlieties **Test**, lai pārbaudītu piekļuvi ar nelielu pieprasījumu izvēlētajam modelim. CamCraft noņem atstarpes ap **Model** tekstu. Ja **Model** ir tukšs, tiek izmantots pakalpojumu sniedzēja noklusējuma modelis, un tā identifikators tiek rādīts kā lauka padoms. Rezultātā ir nosaukts pārbaudītais modelis. Ja pēc pārbaudes rediģējat **Model**, statusā ir teksts `Model changed. Click Test to test this model.`. Atveriet panelī **API key help**, lai atrastu saites par pakalpojumu sniedzēja atslēgu, norēķiniem un tēriņu limitiem. Neveiksmīga pārbaude parāda cēloni (piemēram, noraidīta atslēga, nezināms modelis, norēķini, pieprasījumu biežuma ierobežojums vai tīkls), modeli un resursdatoru, ko mēģināt darīt, un pakalpojumu sniedzēja kļūdas tekstu. Atslēga nekad netiek rādīta. Lietotnes žurnālā nonāk tas pats teksts, tāpēc varat to pievienot kļūdas ziņojumam. Pakalpojumu sniedzējs var iekasēt maksu par šo pieprasījumu. Pirms mākoņpakalpojuma pārbaudes noņemiet atzīmi **Offline only** sadaļā **Settings > AI**. **Remove** izdzēš tikai atslēgu saišķa ierakstu. Tas neatsauc atslēgu pie pakalpojumu sniedzēja un nenoņem vides mainīgo.

#### Anthropic atslēgas iegūšana

1. Pierakstieties [Anthropic konsolē](https://platform.claude.com/settings/keys), pēc tam atveriet **Settings > API keys**.
2. Izvēlieties **Create key**. Piešķiriet tai nosaukumu, piemēram, **CamCraft on my Mac**. Tas vēlāk palīdzēs atsaukt tikai šo atslēgu. Ja konsole jautā **Where does your code run?**, izvēlieties **Somewhere else - Use an API key**. Pārējās izvēles nedod atslēgu.
3. Uzreiz nokopējiet atslēgu. Tā sākas ar `sk-ant-`, un konsole to parāda tikai vienu reizi.
4. Ielīmējiet to CamCraft laukā **Set API key...** un saglabājiet.
5. Glabājiet to slepenībā. Lai to atsauktu, izdzēsiet to tajā pašā API atslēgu lapā.
6. Pirms lietošanas pārbaudiet [norēķinus](https://platform.claude.com/settings/billing) un [tēriņu limitus](https://platform.claude.com/settings/spend-limits). Mākoņa pieprasījumi patērē kredītus.

Skatiet Anthropic [norādījumus par API atslēgām](https://platform.claude.com/docs/en/get-api-key).

#### OpenAI atslēgas iegūšana

1. Pierakstieties [OpenAI API atslēgu lapā](https://platform.openai.com/api-keys).
2. Izveidojiet slepeno atslēgu. Piešķiriet tai nosaukumu, piemēram, **CamCraft on my Mac**.
3. Uzreiz to nokopējiet. Saglabājiet slepeno atslēgu, kad lapa to parāda.
4. Ielīmējiet to CamCraft laukā **Set API key...** un saglabājiet.
5. Glabājiet to slepenībā. Lai to atsauktu, izdzēsiet to tajā pašā API atslēgu lapā.
6. Pirms lietošanas pārbaudiet [API norēķinus](https://platform.openai.com/settings/organization/billing/overview) un [limitus](https://platform.openai.com/settings/organization/limits). ChatGPT abonements nenodrošina API kredītus.

#### Gemini atslēgas iegūšana

Gemini lietotnes abonementā API atslēga nav iekļauta. Izveidojiet atslēgu Google AI Studio ar savu Google kontu.

1. Pierakstieties [Google AI Studio](https://aistudio.google.com/api-keys).
2. Izveidojiet API atslēgu savam Google Cloud projektam. Piešķiriet tai nosaukumu, kas identificē šo datoru.
3. Nokopējiet atslēgu un glabājiet to slepenībā.
4. Ielīmējiet to CamCraft laukā **Set API key...** un saglabājiet.
5. Lai atsauktu atslēgu, izdzēsiet to tajā pašā API atslēgu lapā.
6. Izlasiet [Gemini API norēķinu informāciju](https://ai.google.dev/gemini-api/docs/billing). Pirms lietošanas pārbaudiet projekta norēķinus un kvotas.

#### Vides atslēgas un modeļa izvēle

| Pakalpojumu sniedzēja izvēle | Akreditācijas dati | Noklusējuma modelis | Iestatīšana |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Izvēlieties šo sākumiestatījumu, lai izmantotu noklusējuma modeli, vai laukā **Model** izvēlieties vai ierakstiet cita Claude modeļa identifikatoru. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Izmanto Responses API. Modeli, kas atbalsta tikai Chat Completions, izmantot nevar. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Izvēlieties šo sākumiestatījumu, lai izmantotu noklusējuma modeli, vai izvēlieties vai ierakstiet cita Google Gemini modeļa identifikatoru. |

Lai izmantotu mākoņpakalpojumu sniedzēju, noņemiet atzīmi **Offline only** sadaļā **Settings > AI**. Nosūtiet tikai lasīšanas pieprasījumu: „Nolasi pašreizējo apstrādes uzdevumu un pasaki, kurš uzstādījums ir aktīvs. Neko nemaini.” Pārbaudiet, vai atbildē minētais uzstādījums atbilst Browser.

Lietotne vispirms nolasa netukšo vides mainīgo, pēc tam operētājsistēmas atslēgu saišķi. Vides atslēga ir prioritāra pār saglabāto atslēgu, arī pār jaunu atslēgu, ko saglabājat tās vietā. Lai izmantotu saglabāto atslēgu, noņemiet mainīgo no lietotnes palaišanas vides. Pēc palaišanas vides maiņas restartējiet lietotni. No Dock palaista lietotne parasti nesaņem mainīgos no jūsu čaulas.

Atslēgu saišķa pakalpojums ir **camcraft-ai**. Konti ir **anthropic**, **openai** un **gemini**. Sistēmas krātuvei izmanto macOS Keychain, Windows Credential Manager vai freedesktop Secret Service operētājsistēmā Linux. Ja piekļuve atslēgu saišķim neizdodas, CamCraft ziņo par šo kļūmi, to nosaucot. Atslēgas netiek glabātas ne CAM projektā, ne preferenču failā.

#### Operētājsistēmas atslēgu saišķa atļauju uzvednes

Pirmajā **Send** reizē pēc atslēgas saglabāšanas macOS var paziņot, ka CamCraft vēlas izmantot konfidenciālu informāciju, kas glabājas **camcraft-ai**. Tā var prasīt **login** atslēgu saišķa paroli. Parasti tā ir jūsu Mac pierakstīšanās parole. Ievadiet to macOS uzvednē, nekad CamCraft atslēgas laukā. Izvēlieties **Always Allow**, lai atļautu turpmākās nolasīšanas. **Allow** atļauj tikai vienu nolasīšanu, tāpēc nākamajā **Send** reizē macOS var jautāt vēlreiz. Šo uzvedni var izraisīt arī gatavības pārbaude vai **Test**.

CamCraft nav parakstīts ar koda parakstu. Pēc atjauninājuma macOS var jautāt vēlreiz, jo lietotne ir mainījusies. Tas ir sagaidāms.

Windows glabā atslēgu **Credential Manager**. Windows var prasīt atļauju vai konta autentifikāciju, vai arī atļaut piekļuvi bez uzvednes. Linux izmanto **Secret Service**, piemēram, darbvirsmas atslēgu saišķi. Darbvirsma var lūgt atbloķēt atslēgu saišķi vai apstiprināt piekļuvi. Ja neviens Secret Service nav pieejams, CamCraft ziņo, ka krātuve nav pieejama.

### Ollama un tikai bezsaistes režīms

Instalējiet Ollama no [lejupielādes lapas](https://ollama.com/download), pēc tam palaidiet to. Lai instalētu modeli, sekojiet [īsajai pamācībai](https://docs.ollama.com/quickstart). Piemēram, programmā Terminal izpildiet `ollama pull ornith-1.5:35b`. Izvēlieties modeli, kas ietilpst jūsu datora atmiņā.

Ollama darbojas adresē http://localhost:11434. Panelis izmanto tā ar OpenAI saderīgo galapunktu adresē http://localhost:11434/v1. CamCraft nepalaiž Ollama. Vispirms palaidiet lietotni Ollama vai izpildiet `ollama serve`. Ja lietotne Ollama ir jūsu izvēlņu joslā, serveris jau darbojas. Ja lietotne nedarbojas, palaidiet serveri ar `ollama serve`. Pārbaudiet to ar `curl http://localhost:11434/api/version` vai `ollama list`. Operētājsistēmā Linux `systemctl status ollama` pārbauda instalēto pakalpojumu. Statusā ir nosaukts nepieejams serveris vai neinstalēts modelis, pirms nosūtāt uzvedni. Kamēr serveris nav pieejams, CamCraft to atkārtoti pārbauda ik pēc 5 sekundēm. **Test** parāda **Testing...** un pēc tam rezultātu: izdevies vai neizdevies. Ja serveris nav pieejams, palaidiet Ollama. Ja trūkst modeļa, instalējiet tieši to modeli, kas nosaukts laukā **Model**, un pēc tam vēlreiz atlasiet **Test**.

1. Izvēlieties **Offline local (Ollama)** (vai **Local Prompt-JSON**, vai **Local Q&A (Read-Only)**).
2. Atstājiet lauku **Model** tukšu (`Automatic: installed tool-capable model`), izvēlieties instalētu modeli sarakstā **Choose model** vai ierakstiet tā precīzo nosaukumu laukā **Model**. Atlasiet **Get Ollama models**, lai pārlūkotu Ollama bibliotēku, vai atveriet **Ollama setup**, kur ir lejupielādes un instalēšanas saites.
3. Atzīmējiet **Offline only** sadaļā **Settings > AI**. Logā AI Chat ir saite uz to.
4. Nosūtiet iepriekš minēto tikai lasīšanas pieprasījumu.

Ja lokālā priekšiestatījumā lauks **Model** ir tukšs, **Send** izsauc `GET /api/tags` un servera secībā pārbauda katru instalēto modeli ar `POST /api/show`. CamCraft atlasa pirmo instalēto modeli, kas atbalsta rīkus, un saglabā atlasītā priekšiestatījuma apstiprināšanas režīmu. Laukā **Model** skaidri norādīts nosaukums paliek tāds, kā ievadīts, un nekad netiek automātiski aizstāts. Ja viena modeļa spēju pārbaude neizdodas, CamCraft pārbauda atlikušos instalētos modeļus. Modeļu meklēšana apstājas pēc 5 s vienam pieprasījumam un 20 s kopā. Ja meklēšanā ir pārbaudīti visi instalētie modeļi un nav atrasts neviens, kas atbalsta rīkus, CamCraft paziņo iemeslu un iesaka `ollama pull ornith-1.5:35b`. Ja kopējais laika limits ir beidzies, tas lūdz ievadīt modeļa nosaukumu laukā **Model**. Ja modeļu saraksta pieprasījums neizdodas, tas lūdz palaist Ollama un nosūtīt vēlreiz. Ja tērzēšanas pieprasījums neizdodas pēc automātiskas atlases, kļūdas ziņojumā ir nosaukts izvēlētais `automatic model`.

Pirms `ollama serve` iestatiet šos vides mainīgos:

| Mainīgais | Ietekme |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Maina portu. Klientam būtu nepieciešama adrese `http://127.0.0.1:11500/v1`. Panelī vēl nav galapunkta lauka; CamCraft vajadzībām saglabājiet noklusējuma adresi. |
| `OLLAMA_HOST=0.0.0.0:11434` | Padara serveri pieejamu citiem datoriem. To var izmantot ikviens šajā tīklā. CamCraft lokālais panelis savienojas tikai ar atgriezeniskās cilpas (loopback) adresi; tas vēl nevar savienoties ar attālu GPU serveri. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Piešķir rīku sarakstam vairāk vietas kontekstā. Izmantojiet to, ja datoram ir pietiekami daudz atmiņas. Mazs konteksts var apraut rīku aprakstus. |
| `OLLAMA_KEEP_ALIVE=30m` | Patur modeli ielādētu starp ziņojumiem. Tā modelis nav jāielādē no jauna katrā Send reizē. |

Izmantojot **Offline local (Ollama)**, CamCraft katrā **Send** reizē vaicā Ollama, ko spēj nosauktais modelis. Modelis ar rīkiem maina projektu. Modelis bez rīkiem piedāvā izmaiņas, un jūs apstiprināt katru no tām. Modeli, kas nevar tērzēt, CamCraft noraida, nosaucot šo modeli. **Local Prompt-JSON** vienmēr pajautā pirms katras dokumenta rediģēšanas. **Local Q&A (Read-Only)** neizpilda nekādus rīkus un parāda joslu ar paziņojumu. Šie divi saglabā savu režīmu ar jebkuru Ollama modeli.

Lokālo rīku kopā ietilpst `rename_operation`, `edit_tool` un `set_work_material`. Tāpēc lokāls modelis var pārdēvēt operāciju, rediģēt griezējinstrumentu un iestatīt sagataves materiālu. Šiem rīkiem paliek to parastās pārbaudes, apstiprināšana un atsaukšana.

**Offline only** atrodas sadaļā **Settings > AI** un tiek saglabāts lietotnes preferencēs. Tas bloķē mākoņa priekšiestatījumus, pirms pieprasījums iziet no lietotnes. Arī HTTP klients ierobežo savienojumu ar atgriezeniskās cilpas (loopback) galapunktiem. Tas nekonfigurē ārēju aģentu: šī aģenta modeli un tīkla politiku iestatiet atsevišķi.

### Citas lokālās izpildvides: pašreizējais ierobežojums

Nodrošinātāju bibliotēka definē šādus galapunktus:

| Izpildvide | Galapunkts | Iestatīšanas ierobežojums piegādātajā panelī |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Izpildvides bāzes adrese ir http://127.0.0.1:8888. Panelī nav atlasāma priekšiestatījuma. |
| LM Studio | http://localhost:1234/v1 | Panelī nav atlasāma priekšiestatījuma. |
| llama-server | http://127.0.0.1:8080/v1 | Bibliotēkas rīku izsaukšanas priekšiestatījums paredz, ka izpildvide tiek palaista ar **--jinja**. Panelī nav atlasāma priekšiestatījuma. |

Panelī nav galapunkta lauka. Visas trīs paneļa lokālās izvēles savienojas ar Ollama. Unsloth Studio, LM Studio vai llama-server palaišana neliek panelim ar to savienoties. Šajā versijā panelī nav atbalstītas iestatīšanas šīm izpildvidēm. Izmantojiet saderīgu ārēju MCP aģentu, ja tas atbalsta jūsu izpildvidi. Šo savienojumu konfigurējiet ārējā aģentā. Karodziņš **--jinja** pieder llama-server, nevis CamCraft.

### Ko nosūta Native tērzēšanas gājiens

Native režīmā katrā gājienā tiek nosūtīts rīku saraksts un īsa sistēmas uzvedne no trim daļām: kopīgie MCP noteikumi (teksts, ko izdrukā `camcraft-cli mcp prompt`), tērzēšanas noteikumi un viena rinda par atvērto dokumentu. Tērzēšanas noteikumos ir teikts, ka `params` ir viens plakans objekts, kas nekad netiek ietverts veida nosaukumā, ka `source` ir `"stock"` vai modeļa vai profila nosaukums no dokumenta, ka jāizmanto `edit_operation`, nevis dzēšana un pievienošana, un ka pirms dzēšanas modelim ir jāprasa jūsu atļauja. Dokumenta rindā ir nosauktas mērvienības, modeļi, profili, instrumenti un operācijas (operācijas kopā ar to veidiem), katrā sarakstā ne vairāk kā divdesmit nosaukumi un pēc tam "and N more (see get_job)". Uzvednes garums ir ierobežots līdz 4,000 (četriem tūkstošiem) rakstzīmju, jo tā tiek sūtīta līdzi katrā pieprasījumā. Ar šiem nosaukumiem modelim mazāk nosaukumu un parametru formu ir jāmin. Prompt-JSON un Read-Only režīmi nav mainīti.

Ar **Offline local (Ollama)** gājiena režīms ir atkarīgs no modeļa. Pirms rīku datu sagatavošanas un kamēr priekšiestatījums nenosaka fiksētu režīmu, fona process vienreiz katrā gājienā vaicā Ollama par modeli: modelis ar rīkiem saņem Native režīmu, bet tērzēšanas modelis bez rīkiem saņem Prompt-JSON. Pārbaudes kļūda aptur gājienu, un modeli, kas nevar tērzēt, CamCraft noraida, nosaucot šo modeli. **Local Prompt-JSON** un **Local Q&A (Read-Only)** saglabā savu režīmu, un pārbaude nekad neizvēlas tikai lasīšanas režīmu. Nodrošinātāju sarakstā ir viena OpenAI rinda: **OpenAI (ChatGPT models)**.

### Ārējie MCP serveri preferencēs

Preferenču failā laukā `externalMcpServers` var uzskaitīt ārējus MCP serverus. Katram ierakstam ir `id` (tā rīku nosaukumvieta; rīku nosaukumiem tad ir forma `<id>__<tool>`), `command`, ko palaiž tieši, bez čaulas, tā `args` un `enabled`, kas pēc noklusējuma ir izslēgts; CamCraft palaiž tikai ierakstu ar `enabled: true`. CamCraft ir tiem paredzēts stdio klients, taču tiem nav iestatījumu lapas, un tērzēšanas panelis tos vēl neizmanto. Bērnprocess saņem attīrītu vidi: tiek nodots tikai īss nosaukumu saraksts (PATH, HOME, USER, LANG, pagaidu mape un displejs, kā arī to Windows ekvivalenti) un nosaukumi, ko ieraksts uzskaita laukā `passEnv`. `passEnv` satur tikai mainīgo nosaukumus, nekad vērtības. Komandrindu, kurā, šķiet, ir noslēpums, noraida. Ierakstā var būt arī `trustedHash`, `allowCloudData` un `allowReadOnlyAuto`; CamCraft tos saglabā, bet pagaidām neko ar tiem nedara. Ierakstu, ko CamCraft noraida, neiekļauj sarakstā, ko CamCraft izmanto, un, ielādējot preferences, par to parāda piezīmi. Failā ieraksta teksts saglabājas nemainīts, līdz jūs pats rediģējat sarakstu.

## Ārēja aģenta pievienošana

Instalēto izpildfailu ceļus un pilnus piemērus bezloga režīmam vai pievienotajam režīmam ar Claude Code, Claude Desktop, Codex CLI un Cursor skatiet sadaļā [MCP klienta iestatīšana](@/guide/automate/mcp.md#setting-up-an-mcp-client). Tajā lapā ir izskaidroti arī konfigurācijas faili, pēdiņu lietošana, restartēšana un savienojuma kļūmes. Citiem klientiem, piemēram, Gemini CLI vai Antigravity CLI, nepieciešams lokāla stdio MCP atbalsts; izmantojiet to pašreizējos konfigurēšanas norādījumus ar to pašu tiltu.

Uzdevumam, kuru varat vērot, izvēlieties **attached** režīmu. Šī konfigurācija palaiž `camcraft-ui --mcp-port 7777`, pēc tam klients palaiž `camcraft-cli mcp --connect 127.0.0.1:7777`, izmantojot instalētos ceļus. Aģents koplieto atvērto dokumentu un tā atsaukšanas vēsturi. Bezloga režīmā tiek turēts atsevišķs dokuments, nevis tas, kas ir logā. Pirms rediģēšanas apstipriniet savienojumu ar [pirmo pārbaudi](#first-check). Lietotne klausās tikai atgriezeniskās cilpas (loopback) adresē un vienlaikus apkalpo vienu klientu. Pirms cita klienta pievienošanas atvienojiet pirmo. Dīkstāvē esošu klientu atvieno pēc piecām minūtēm bez pilna pieprasījuma.

### Skriptēšana bezloga režīmā

Lai strādātu ar neatkarīgu dokumentu bez lietotnes loga, reģistrējiet to pašu serveri tikai ar argumentu **mcp** vai palaidiet:

```text
camcraft-cli mcp
```

Serveris no standarta ievades lasa vienu JSON-RPC ziņojumu katrā rindā. Protokola atbildes tas raksta standarta izvadē. Skriptam ir jāuztur process darbībā visu uzdevuma laiku, jāsūta pieprasījumi pēc kārtas un jāpārbauda katra atbilde, pirms tas nosūta no tās atkarīgu pieprasījumu.

Inicializējiet sesiju, nosūtiet paziņojumu initialized un pēc tam pieprasiet pašreizējo shēmu:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Tālāk redzamie piemēri ir atsevišķi `tools/call` pieprasījumi. Parasti ārējs aģents tos izveido jūsu vietā. Bezloga režīma skripts var tos nosūtīt tieši. Bezloga režīmā nav paneļa apstiprinājuma uzvednes, tāpēc skripta operatoram ir jākontrolē failu ceļi un pēcapstrāde (posting). Ja dokuments jāsaglabā, saglabājiet projektu, pirms process beidzas.

## Četri izstrādāti CAM uzdevumu piemēri

Šim piemēram izmantojiet STEP kronšteinu ar plakanu kabatas apakšu. Pirms sākat, pārbaudiet tā mērvienības, izlīdzinājumu un izmērus. Piemēra sagatave ir 100 × 60 × 25 mm, centrēta XY plaknē, no Z=0 līdz Z=25. Tai jāaptver jūsu faktiskā detaļa. Pielāgojiet šos izmērus un WCS savai sagatavei un palīgierīcei. Vingrinājumam izmantojiet jaunu dokumentu.

Katrs tālāk dotais JSON bloks ir atsevišķs pieprasījums. Modeļa ceļu, kataloga nosaukumu un elementa ID aizstājiet ar īstām vērtībām no savas sesijas. Pieprasījumi parāda rīku argumentus; tie neapgalvo, ka konkrēts kronšteins, griezējinstruments vai darbgalds ir drošs.

## 1. Importējiet modeli un izveidojiet uzstādījumu un sagatavi

Uzvedne panelī: „Importē bracket.step ar nosaukumu bracket. Izveido uzstādījumu ar nosaukumu Top. Iestati kastes formas sagatavi 100 × 60 × 25 mm. Novieto darba koordinātu sistēmas nulles punktu sagataves augšpuses centrā. Parādi man rezultātu un apstājies, pirms pievieno operāciju.”

Importēšana prasa piekļuvi failam. Pārbaudiet tā ceļu un izvēlieties **Allow** vai, ja ceļš ir nepareizs, **Deny**.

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

Logā pārbaudiet aktīvo uzstādījumu, modeļa novietojumu, sagatavi un WCS. Deklarēts uzstādījums kļūst aktīvs. Sagataves un WCS komandas darbojas ar šo uzstādījumu. Citādam modeļa novietojumam ir vajadzīgs citāds sagataves novietojums vai salāgošana; kastes izmēri vien detaļu nesalāgo.

## 2. Izveidojiet kabatu atlasītai skaldnei, ģenerējiet instrumenta trajektorijas un izlasiet brīdinājumus

Skatlogā atlasiet plakano kabatas dibenu. Pirms nosūtīšanas atzīmējiet **Attach selection**: „Pievieno šai skaldnei 2D Pocket operāciju ar nosaukumu Pocket floor. Izmanto piemērotu gala frēzi no kataloga. Ģenerē to, pārbaudi to un ziņo par katru brīdinājumu. Nepalaid postprocesoru.”

Nolasiet faktisko atlasi un apskatiet pieejamos rīkus un parametrus:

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

Izmantojiet īstu kataloga nosaukumu griezējinstrumentam, kas der šai kabatai. Parādītā **2D Pocket** operācija izmanto veidu **Pocket**. Pārbaudiet tās pašreizējos parametrus atgrieztajā operāciju sarakstā.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Nokopējiet atlasītās skaldnes **model** un **id** no **geometry_picks**. Varat arī izmantot atbilstošo skaldnes rindu no `list_features`. Aizstājiet tālāk doto ID; nekad nemēģiniet ID uzminēt. Nekopējiet attēlojamo nosaukumu **name** ID laukā. Režīmā bez loga nav atlases skatlogā, tāpēc izmantojiet elementu sarakstu un pirms ģenerēšanas pārbaudiet paredzēto ģeometriju.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Izlasiet katru **findings** ierakstu: **op**, **move**, **kind**, **message** un **blocks_post**. Konstatējumiem visas programmas līmenī var nebūt ne operācijas, ne pārvietojuma. Veiksmīgi pabeigts rīka izsaukums nepierāda, ka programma ir droša. Novērsiet bloķējošos konstatējumus un apskatiet ģenerēto trajektoriju kopā ar detaļu. Skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

## 3. Mainiet parametru un atsauciet soli

Vispirms nolasiet `get_job` un operācijas veida parametru shēmu. Pierakstiet pašreizējo padevi. Atsevišķā solī panelī lūdziet: „Nomaini operācijas Pocket floor padevi uz 300 mm/min. Neveic citas izmaiņas. Pasaki man iepriekšējo un jauno vērtību.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Pārbaudiet jauno vērtību un novecojuma statusu. Pie šī pabeigtā soļa izvēlieties **Undo Turn**, lai visas tā izmaiņas atsauktu kopā. Šī poga ir pieejama tikai tik ilgi, kamēr šī soļa izmaiņas ir pēdējie vēstures ieraksti. Vēlāka manuāla rediģēšana to atspējo; negaidiet, ka tā pārrakstīs vēlāk paveikto. Vēlreiz nolasiet darbu, lai pārliecinātos, ka ir sākotnējā padeve.

Ārējam aģentam `undo` atsauc pēdējo komandu, nevis konkrēti nosauktu tērzēšanas soli. Šajā piemērā ar vienu izmaiņu viens izsaukums atjauno padevi:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Ja esat izmantojis **Undo Turn**, nesūtiet vēl arī šo izsaukumu. Tas atsauktu kādu agrāku komandu. Pēc parametra maiņas vai atsaukšanas vienmēr, kad operācija ir novecojusi, ģenerējiet to no jauna un pārbaudiet.

## 4. Pārbaudiet programmu un ar postprocesoru izvadiet G-kodu ar apstiprinājumu panelī

Vispirms izvēlieties pareizo darbgaldu un postprocesoru reālajai vadības sistēmai. Uzstādījuma un darbgalda lapās pārbaudiet ass gājienu, griezējinstrumentus, instrumentu turētājus, palīgierīces, darba koordinātu sistēmas nulles punktu un ierobežojumus. Arī darbgalda izmaiņām ir nepieciešams apstiprinājums. Neizmantojiet ērtu postprocesoru tikai tāpēc, lai atbrīvotos no atteikuma.

Uzvedne panelī: „Ģenerē darbu no jauna un pārbaudi visu programmu. Paskaidro katru konstatējumu. Ja pārbaude ir izturēta, piedāvā ierakstīt bracket.nc ar manis izvēlēto postprocesoru. Gaidi manu apstiprinājumu.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Pārbaudiet visas programmas **ok** rezultātu, **gate** problēmas un **findings**. Vispirms novērsiet visus bloķējošos konstatējumus. Nākamajā piemērā Fanuc izmantots tikai gadījumam, kad tas atbilst izvēlētajam darbgaldam un vadības sistēmai; pretējā gadījumā aizstājiet to ar pareizo iebūvētā postprocesora nosaukumu vai .cps faila ceļu.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panelī tiek parādīts **Confirmation required**, rīks un tā argumenti. Pārbaudiet izvades vietu un postprocesoru. **Allow** atļauj šo pieprasījumu; **Deny** to noraida. Darbojošā lietotnē postprocesora izvadei vienmēr ir nepieciešams apstiprinājums. Apstiprinājums neļauj apiet pārbaudi pirms postprocesora izvades. Novecojusi operācija, nevēlama instrumenta iegriešanās detaļā, sadursme vai pārsniegts darbgalda ierobežojums joprojām liedz izvadi.

Pārbaudiet atgrieztos failu ceļus. Apskatiet NC programmu G-koda skatītājā un pirms griešanas pārbaudiet to darbgaldā pēc parastās darbnīcas procedūras. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md).

## Privātums un problēmu novēršana

Mākoņa pieprasījumi nosūta izvēlētajam pakalpojuma sniedzējam uzvedni, rīku aprakstus, pašu sarunu un rīku rezultātus. Modelis ar saviem rīkiem var nolasīt informāciju par dokumentu. Mākoņa pakalpojuma sniedzēju izmantojiet tikai tiem datiem, kurus drīkstat tam sūtīt. **Attach selection** jāieslēdz pašam. **Attach screenshot** ir atspējots, jo skatloga uzņemšana nav pieejama. Bezsaistes režīms kontrolē lietotnē iebūvēto datu pārraidi, nevis citas programmas vai to tīkla darbības.

| Simptoms | Kas jāpārbauda |
|---|---|
| Modelis nevar izsaukt rīkus | Ollama modelim bez rīku atbalsta CamCraft izmanto ierosinātās izmaiņas, un jūs apstiprināt katru no tām. Lai rīki tiktu izpildīti tieši, izvēlieties modeli ar rīku atbalstu. |
| Mazs konteksta logs zaudē agrāko informāciju | Strādājiet īsos soļos, katrā ar vienu uzdevumu. Vēlreiz pieprasiet pašreizējo darbu un apskatiet rīku atbildes. Neuzskatiet nepilnīgu atbildi par pabeigtu izmaiņu. |
| Atteikta savienojuma kļūda vai “could not be reached” (nevarēja sasniegt) | Vispirms palaidiet lokālo izpildvidi vai lietotnes klausītāju. Pārbaudiet precīzu resursdatoru un portu. Paneļa lokālajiem priekšiestatījumiem ir vajadzīga Ollama portā 11434. MCP tilts izmanto lietotnes atsevišķo portu, šajā pamācībā 7777. |
| HTTP 401 vai 403, vai noraidīta atslēga | Pārbaudiet nosaukto vides mainīgo vai atslēgu krātuves kontu, piekļuvi pakalpojuma sniedzējam un modeļa ID. Novecojusi vides atslēga ir prioritāra pār atslēgu krātuvi. Pēc palaišanas vides maiņas restartējiet. Neielīmējiet atslēgu sarunā. |
| “offline-only mode blocks cloud provider” (bezsaistes režīms bloķē mākoņa pakalpojuma sniedzēju) | Izvēlieties lokālu priekšiestatījumu vai noņemiet atzīmi Offline only, ja ir paredzēts izmantot mākoni. |
| Rīks tiek noraidīts | Izlasiet norādīto iemeslu un apskatiet pašreizējo dokumentu. Neizdevies rīka izsaukums nav veiksmīga izmaiņa. |
| Darbojošai lietotnei pievienots aģents nevar atvērt projektu | Atveriet to pats ar File > Open. Sesijas darbojošā lietotnē neļauj aizstāt dokumentu ar `open_project`. |

Daži lasīšanas rīki, piemēram, `list_features`, pieņem `compact`, lai atbildes būtu īsas, un lokālie modeļi saņem mazāku pamata rīku kopu. Šajā pamācībā aprakstītas vadīklas, karodziņi un rīki, kas jau ir izlaisti.

<a id="first-check"></a>

## Pirmā pārbaude

Ārējā klientā vispirms apskatiet tā CamCraft servera statusu un rīku sarakstu. Rīku uzskaitīšanai (`tools/list`) nav vajadzīgs ne modeļa pieprasījums, ne maksas izsaukums pakalpojuma sniedzējam. Ja izmantojat aģenta uzvedni, tā pakalpojuma sniedzējs var iekasēt maksu par šo sarunu:

> Izmanto tikai CamCraft serveri. Uzskaiti tā rīkus, pēc tam izsauc `list_operation_types` ar `{}`. Ziņo par pieejamajiem operāciju veidiem. Neko neimportē, nerediģē, neģenerē, nesaglabā un neizvadi ar postprocesoru.

Veiksmīgs rezultāts ir netukšs rīku saraksts un atbilde ar operāciju veidiem, parametriem un noklusējuma vērtībām, nevis tikai modeļa apgalvojums, ka tas ir pievienojies. Pievienotajā režīmā izsauciet arī `get_job` un salīdziniet tā uzstādījumu ar atvērto logu. Šis izsaukums tikai nolasa datus. Režīmā bez loga tukšs neatkarīgs darbs ir normāla parādība. Neviena no šīm pārbaudēm nepierāda, ka apstrādes programma ir droša. Kļūmju gadījumā izmantojiet [Savienojuma diagnostika](@/guide/automate/mcp.md#connection-diagnostics). Lietotnē iebūvētajam panelim izmantojiet iepriekš pakalpojuma sniedzēja iestatīšanas aprakstā doto pašreizējā darba uzvedni, kas tikai nolasa datus; ārējā klienta konfigurācija nekonfigurē AI Chat.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
