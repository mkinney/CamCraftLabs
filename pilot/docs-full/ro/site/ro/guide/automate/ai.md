+++
title = "Folosirea AI cu CamCraft"
description = "Configurați AI Chat sau un agent MCP extern, creați o lucrare CAM, anulați modificări și confirmați rularea post-procesorului."
weight = 3
aliases = ["guide/ai/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Folosiți **AI Chat** pentru un model în interiorul aplicației sau conectați un agent MCP extern la fereastra deschisă. Ambele folosesc comenzile documentului și verificările de siguranță. Un răspuns AI este o propunere. Inspectați cardurile de instrumente, geometria și traiectoriile sculei înainte de a accepta un program.

## Configurarea panoului din aplicație

Folosiți aplicația desktop nativă. Deschideți **View > Panels > AI Chat**. Alegeți **Provider**, selectați un model din **Choose model** sau tastați numele lui în **Model** și scrieți în **Prompt**. Selectați **Send** pentru a începe o rundă. **Cancel** oprește continuarea lucrului; apoi inspectați cardurile de instrumente finalizate.

### Furnizori cloud

O cheie API este un secret care îi permite lui CamCraft să folosească contul dumneavoastră de la furnizor. Păstrați-o secretă, ca pe o parolă. Nu o puneți într-un prompt de chat sau într-un fișier de proiect. Utilizarea în cloud poate costa bani, separat de un abonament de chat.

Alegeți un **Provider** cloud, apoi selectați **Set API key...**. Lipiți cheia în câmpul de parolă și selectați **Save key** (sau **Cancel key entry** pentru a închide fără salvare). CamCraft stochează cheia în keychain-ul sistemului de operare. Câmpul se golește după salvare, anulare sau schimbarea furnizorului. CamCraft nu afișează niciodată cheia stocată. Pentru a o înlocui, folosiți din nou **Set API key...**.

Starea apare când alegeți un furnizor. **Ready (key from keychain)** sau **Ready (key from environment; overrides the keychain)** înseamnă că CamCraft a găsit o cheie. Aceasta nu dovedește că cheia funcționează sau că în cont există credite. **No key - Set API key...** înseamnă că trebuie să adăugați o cheie. **Test** rămâne dezactivat până când CamCraft găsește o cheie. Selectați **Test** pentru a verifica accesul printr-o cerere mică trimisă modelului selectat. CamCraft elimină spațiile din jurul textului din **Model**. Un câmp **Model** gol folosește modelul implicit al furnizorului și afișează acel ID ca indiciu în câmp. Rezultatul numește modelul care a fost testat. Dacă editați **Model** după un test, starea afișează `Model changed. Click Test to test this model.`. Deschideți **API key help** în panou pentru legături despre cheia furnizorului, facturare și limita de cheltuieli. Un test eșuat afișează cauza (de exemplu o cheie respinsă, un model necunoscut, facturarea, o limită de rată sau rețeaua), modelul și gazda, ce puteți încerca și textul de eroare al furnizorului. Cheia nu este afișată niciodată. Jurnalul aplicației primește același text, astfel încât îl puteți adăuga la un raport de eroare. Furnizorul poate factura această cerere. Debifați **Offline only** în **Settings > AI** înainte de un test în cloud. **Remove** șterge numai intrarea din keychain. Nu revocă cheia la furnizor și nu elimină o variabilă de mediu.

#### Obținerea unei chei Anthropic

1. Conectați-vă la [consola Anthropic](https://platform.claude.com/settings/keys), apoi deschideți **Settings > API keys**.
2. Selectați **Create key**. Dați-i un nume, de exemplu **CamCraft on my Mac**. Astfel puteți revoca mai târziu numai această cheie. Dacă consola întreabă **Where does your code run?**, alegeți **Somewhere else - Use an API key**. Celelalte opțiuni nu oferă o cheie.
3. Copiați cheia imediat. Ea începe cu `sk-ant-`, iar consola o afișează o singură dată.
4. Lipiți-o în **Set API key...** în CamCraft și salvați-o.
5. Păstrați-o secretă. Pentru a o revoca, ștergeți-o din aceeași pagină de chei API.
6. Verificați [facturarea](https://platform.claude.com/settings/billing) și [limitele de cheltuieli](https://platform.claude.com/settings/spend-limits) înainte de utilizare. Cererile în cloud consumă credite.

Consultați [instrucțiunile Anthropic pentru chei API](https://platform.claude.com/docs/en/get-api-key).

#### Obținerea unei chei OpenAI

1. Conectați-vă la [pagina de chei API OpenAI](https://platform.openai.com/api-keys).
2. Creați o cheie secretă. Dați-i un nume, de exemplu **CamCraft on my Mac**.
3. Copiați-o imediat. Salvați secretul atunci când pagina îl afișează.
4. Lipiți-o în **Set API key...** în CamCraft și salvați-o.
5. Păstrați-o secretă. Pentru a o revoca, ștergeți-o din aceeași pagină de chei API.
6. Verificați [facturarea API](https://platform.openai.com/settings/organization/billing/overview) și [limitele](https://platform.openai.com/settings/organization/limits) înainte de utilizare. Un abonament ChatGPT nu oferă credite API.

#### Obținerea unei chei Gemini

Un abonament la aplicația Gemini nu include o cheie API. Creați cheia în Google AI Studio cu contul dumneavoastră Google.

1. Conectați-vă la [Google AI Studio](https://aistudio.google.com/api-keys).
2. Creați o cheie API pentru proiectul dumneavoastră Google Cloud. Dați-i un nume care identifică acest computer.
3. Copiați cheia și păstrați-o secretă.
4. Lipiți-o în **Set API key...** în CamCraft și salvați-o.
5. Pentru a revoca cheia, ștergeți-o din aceeași pagină de chei API.
6. Citiți despre [facturarea Gemini API](https://ai.google.dev/gemini-api/docs/billing). Verificați facturarea și cotele proiectului înainte de utilizare.

#### Chei din mediu și selectarea modelului

| Alegerea furnizorului | Date de autentificare | Model implicit | Configurare |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Selectați această presetare pentru a folosi modelul implicit sau alegeți ori tastați alt ID de model Claude în **Model**. |
| OpenAI (modele ChatGPT) | OPENAI_API_KEY | `gpt-6.2-sol` | Folosește Responses API. Un model care acceptă numai Chat Completions nu poate fi folosit. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Selectați această presetare pentru a folosi modelul implicit sau alegeți ori tastați alt ID de model Google Gemini. |

Debifați **Offline only** în **Settings > AI** pentru a folosi un furnizor cloud. Trimiteți o cerere numai de citire: „Citește lucrarea curentă și spune-mi care prindere este activă. Nu modifica nimic.” Verificați că prinderea returnată corespunde cu cea din Browser.

Aplicația citește mai întâi variabila de mediu, dacă nu este goală, apoi keychain-ul sistemului de operare. O cheie din mediu are prioritate față de o cheie stocată, inclusiv față de o cheie înlocuitoare pe care o salvați. Pentru a folosi cheia stocată, eliminați variabila din mediul de lansare al aplicației. Reporniți aplicația după ce îi modificați mediul de lansare. O aplicație pornită din Dock nu primește în mod normal variabilele din shell-ul dumneavoastră.

Serviciul din keychain este **camcraft-ai**. Conturile sunt **anthropic**, **openai** și **gemini**. Stocarea nativă folosește macOS Keychain, Windows Credential Manager sau freedesktop Secret Service pe Linux. Dacă accesul la keychain eșuează, CamCraft raportează eroarea și o numește. Cheile nu sunt stocate în proiectul CAM sau în fișierul de preferințe.

#### Solicitări de permisiune pentru keychain-ul sistemului de operare

La prima apăsare pe **Send** după ce stocați o cheie, macOS poate afișa că CamCraft dorește să folosească informații confidențiale stocate în **camcraft-ai**. Poate cere parola keychain-ului **login**. Aceasta este în mod normal parola de autentificare pe Mac. Introduceți-o în solicitarea macOS, niciodată în câmpul de cheie din CamCraft. Alegeți **Always Allow** pentru a permite citirile ulterioare. **Allow** permite o singură citire, astfel încât macOS poate întreba din nou la următorul **Send**. O verificare a disponibilității sau **Test** poate provoca, de asemenea, această solicitare.

CamCraft nu este semnat digital. După o actualizare, macOS poate întreba din nou, deoarece aplicația s-a schimbat. Acest lucru este de așteptat.

Windows stochează cheia în **Credential Manager**. Windows poate cere permisiunea sau autentificarea contului ori poate permite accesul fără nicio solicitare. Linux folosește **Secret Service**, de exemplu un keyring al mediului desktop. Mediul desktop vă poate cere să deblocați keyring-ul sau să aprobați accesul. Dacă niciun Secret Service nu este disponibil, CamCraft raportează că stocarea nu este disponibilă.

### Ollama și modul exclusiv offline

Instalați Ollama de pe [pagina de descărcare](https://ollama.com/download), apoi porniți-l. Urmați [ghidul de pornire rapidă](https://docs.ollama.com/quickstart) pentru a instala un model. De exemplu, rulați `ollama pull ornith-1.5:35b` în Terminal. Alegeți un model care încape în memoria computerului dumneavoastră.

Ollama rulează la http://localhost:11434. Panoul folosește punctul său de acces compatibil cu OpenAI, la http://localhost:11434/v1. CamCraft nu pornește Ollama. Porniți mai întâi aplicația Ollama sau rulați `ollama serve`. Dacă aplicația Ollama se află în bara de meniu, serverul rulează deja. Dacă aplicația nu rulează, porniți serverul cu `ollama serve`. Verificați-l cu `curl http://localhost:11434/api/version` sau `ollama list`. În Linux, `systemctl status ollama` verifică serviciul instalat. Starea indică, înainte să trimiteți un prompt, dacă serverul nu este disponibil sau dacă un model nu este instalat. Cât timp serverul nu este disponibil, CamCraft îl verifică din nou la fiecare 5 secunde. **Test** afișează **Testing...**, apoi un rezultat reușit sau nereușit. Porniți Ollama dacă serverul nu este disponibil. Instalați exact modelul numit în **Model** dacă acesta lipsește, apoi selectați din nou **Test**.

1. Alegeți **Offline local (Ollama)** (sau **Local Prompt-JSON** ori **Local Q&A (Read-Only)**).
2. Lăsați **Model** necompletat (`Automatic: installed tool-capable model`) sau alegeți un model instalat din **Choose model** ori introduceți numele lui exact în **Model**. Selectați **Get Ollama models** pentru a răsfoi biblioteca Ollama sau deschideți **Ollama setup** pentru legăturile de descărcare și instalare.
3. Bifați **Offline only** în **Settings > AI**. AI Chat conține o legătură către această opțiune.
4. Trimiteți cererea doar de citire de mai sus.

Când **Model** este necompletat la o presetare locală, **Send** apelează `GET /api/tags` și verifică fiecare model instalat, în ordinea dată de server, cu `POST /api/show`. CamCraft selectează primul model instalat care acceptă instrumente, păstrând modul de confirmare al presetării selectate. Un nume explicit în **Model** rămâne așa cum a fost introdus și nu este niciodată înlocuit automat. Dacă testarea capabilităților eșuează pentru un model, CamCraft verifică restul modelelor instalate. Căutarea se oprește la 5 s per cerere și la 20 s în total. Când căutarea verifică toate modelele instalate fără să găsească un model care acceptă instrumente, CamCraft explică motivul și sugerează `ollama pull ornith-1.5:35b`. Dacă bugetul total de timp expiră, vă cere să introduceți un nume de model în **Model**. Dacă cererea pentru lista de modele eșuează, vă cere să porniți Ollama și să trimiteți din nou. Dacă o cerere de chat eșuează după selectarea automată, eroarea indică `automatic model` care a fost ales.

Setați aceste variabile de mediu înainte de `ollama serve`:

| Variabilă | Efect |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Schimbă portul. Clientul ar avea nevoie de `http://127.0.0.1:11500/v1`. Panoul nu are încă un câmp pentru punctul de acces; păstrați adresa implicită pentru CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Expune serverul către alte calculatoare. Oricine din acea rețea îl poate folosi. Panoul local din CamCraft se conectează numai la adresa de loopback; nu se poate conecta încă la un server GPU la distanță. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Oferă listei de instrumente mai mult spațiu de context. Folosiți-o dacă calculatorul are suficientă memorie. Un context mic poate trunchia instrumentele. |
| `OLLAMA_KEEP_ALIVE=30m` | Păstrează modelul încărcat între mesaje. Astfel se evită reîncărcarea la fiecare Send. |

Cu **Offline local (Ollama)**, CamCraft întreabă Ollama, la fiecare **Send**, ce poate face modelul numit. Un model cu instrumente modifică proiectul. Un model fără instrumente propune modificări, iar dumneavoastră confirmați fiecare modificare. Un model care nu poate conversa este refuzat, iar mesajul îi precizează numele. **Local Prompt-JSON** cere întotdeauna confirmare înaintea fiecărei editări a documentului. **Local Q&A (Read-Only)** nu rulează niciun instrument și afișează un banner. Acestea două își păstrează modul pentru orice model Ollama.

Setul local de instrumente include `rename_operation`, `edit_tool` și `set_work_material`. Prin urmare, un model local poate redenumi o operație, poate edita o sculă și poate seta materialul piesei. Aceste instrumente își păstrează verificările obișnuite, confirmarea și anularea.

**Offline only** se află în **Settings > AI** și este salvată în preferințele aplicației. Blochează presetările cloud înainte ca o cerere să iasă din aplicație. De asemenea, clientul HTTP limitează conexiunea la puncte de acces de loopback. Opțiunea nu configurează un agent extern: stabiliți separat modelul și politica de rețea ale acelui agent.

### Alte medii de execuție locale: limitarea actuală

Biblioteca de furnizori definește aceste puncte de acces:

| Mediu de execuție | Punct de acces | Limitarea de configurare în panoul livrat |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Adresa de bază a mediului de execuție este http://127.0.0.1:8888. Nu există o presetare care să poată fi selectată în panou. |
| LM Studio | http://localhost:1234/v1 | Nu există o presetare care să poată fi selectată în panou. |
| llama-server | http://127.0.0.1:8080/v1 | Presetarea din bibliotecă pentru apelarea instrumentelor presupune că mediul de execuție este pornit cu **--jinja**. Nu există o presetare care să poată fi selectată în panou. |

Panoul nu are un câmp pentru punctul de acces. Toate cele trei opțiuni locale din panou se conectează la Ollama. Pornirea Unsloth Studio, LM Studio sau llama-server nu face ca panoul să se conecteze la ele. În această versiune nu există o configurare acceptată în panou pentru aceste medii de execuție. Folosiți un agent MCP extern compatibil, dacă acesta acceptă mediul dumneavoastră de execuție. Configurați acea conexiune în agentul extern. Indicatorul **--jinja** aparține de llama-server, nu de CamCraft.

### Ce trimite un schimb de chat în modul Native

În modul Native, fiecare schimb trimite lista de instrumente și un prompt de sistem scurt, format din trei părți: regulile MCP comune (textul pe care îl afișează `camcraft-cli mcp prompt`), regulile chatului și un rând despre documentul deschis. Regulile chatului spun că `params` este un singur obiect plat, care nu este niciodată încapsulat în numele tipului, că `source` este `"stock"` sau numele unui model ori al unui profil din document, să se folosească `edit_operation` în loc de ștergere și adăugare și să vi se ceară confirmarea înainte de o ștergere. Rândul despre document numește unitățile, modelele, profilurile, sculele și operațiile (operațiile cu tipurile lor), cel mult douăzeci de nume în fiecare listă, apoi "and N more (see get_job)" (și încă altele, vezi get_job). Promptul este limitat la 4,000 (patru mii) de caractere, deoarece însoțește fiecare cerere. Cu aceste nume, un model ghicește mai puține nume și forme de parametri. Modurile Prompt-JSON și Read-Only nu sunt modificate.

La **Offline local (Ollama)**, modul unui schimb depinde de model. Înainte de a construi pachetul de instrumente și cât timp presetarea nu fixează un mod, procesul de lucru întreabă Ollama despre model o dată la fiecare schimb: un model cu instrumente primește modul Native, iar un model de chat fără instrumente primește Prompt-JSON. O eroare la interogarea modelului oprește schimbul, iar un model care nu poate conversa este refuzat, iar mesajul îi precizează numele. **Local Prompt-JSON** și **Local Q&A (Read-Only)** își păstrează propriul mod, iar interogarea nu selectează niciodată modul doar de citire. Lista de furnizori are un singur rând OpenAI, **OpenAI (ChatGPT models)**.

### Servere MCP externe în preferințe

Fișierul de preferințe poate enumera servere MCP externe în `externalMcpServers`. Fiecare intrare are un `id` (spațiul de nume al instrumentelor sale, care apar apoi ca `<id>__<tool>`), o `command` care este pornită direct, fără shell, parametrii `args` și `enabled`, care este dezactivat în mod implicit; CamCraft pornește numai o intrare cu `enabled: true`. CamCraft are un client stdio pentru aceste servere, dar nu există o pagină de setări pentru ele, iar panoul de chat nu le folosește încă. Procesul copil primește un mediu golit: trece numai o listă scurtă de nume (PATH, HOME, USER, LANG, dosarul temporar și afișajul, cu echivalentele lor din Windows), plus numele pe care intrarea le enumeră în `passEnv`. `passEnv` conține numai nume de variabile, niciodată valori. O linie de comandă care pare să conțină un secret este refuzată. O intrare poate conține și `trustedHash`, `allowCloudData` și `allowReadOnlyAuto`; CamCraft le stochează și nu acționează încă pe baza lor. O intrare pe care CamCraft o refuză nu este inclusă în lista pe care o folosește CamCraft, iar la încărcarea preferințelor apare o notă. Fișierul păstrează textul intrării, nemodificat, până când editați dumneavoastră lista.

## Conectarea unui agent extern

Urmați [Configurarea unui client MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) pentru căile executabilelor instalate și pentru exemple complete, fără interfață sau atașate, pentru Claude Code, Claude Desktop, Codex CLI și Cursor. Acea pagină explică și fișierele de configurare, folosirea ghilimelelor, repornirile și erorile de conectare. Alți clienți, cum ar fi Gemini CLI sau Antigravity CLI, au nevoie de suport MCP local prin stdio; folosiți instrucțiunile lor actuale de configurare cu aceeași punte.

Alegeți modul **atașat** pentru o lucrare pe care o puteți urmări. Configurarea pornește `camcraft-ui --mcp-port 7777`, apoi clientul pornește `camcraft-cli mcp --connect 127.0.0.1:7777` cu căile de instalare. Agentul partajează documentul deschis și istoricul său de anulare. Modul fără interfață (headless) păstrează un document separat, nu pe cel din fereastră. Confirmați conexiunea prin [prima verificare](#first-check) înainte de o editare. Aplicația ascultă numai pe loopback și deservește un singur client odată. Deconectați primul client înainte de a atașa altul. Un client inactiv este deconectat după cinci minute fără o cerere completă.

### Scripting fără interfață (headless)

Pentru un document independent, fără fereastra aplicației, înregistrați același server doar cu argumentul **mcp** sau porniți:

```text
camcraft-cli mcp
```

Serverul citește de la intrarea standard câte un mesaj JSON-RPC pe fiecare rând. El scrie răspunsurile protocolului la ieșirea standard. Un script trebuie să mențină procesul activ pe toată durata lucrării, să trimită cererile în ordine și să verifice fiecare răspuns înainte de a trimite o cerere care depinde de el.

Inițializați sesiunea, trimiteți notificarea de inițializare finalizată, apoi cereți schema curentă:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Exemplele de mai jos sunt cereri `tools/call` individuale. În mod normal, un agent extern le face pentru dumneavoastră. Un script fără interfață le poate trimite direct. Modul fără interfață nu are o solicitare de confirmare în panou, așa că operatorul scriptului trebuie să controleze căile fișierelor și postprocesarea. Salvați proiectul înainte ca procesul să se încheie dacă trebuie să-i păstrați documentul.

## Patru sarcini CAM rezolvate

Pentru acest exemplu, folosiți un suport STEP cu un buzunar cu fund plan. Verificați unitățile, alinierea și cotele înainte de a începe. Semifabricatul din exemplu are 100 × 60 × 25 mm, este centrat în XY și se întinde de la Z=0 la Z=25. El trebuie să cuprindă piesa dumneavoastră reală. Adaptați aceste cote și WCS la semifabricatul și dispozitivul de prindere pe care le folosiți. Folosiți un document nou pentru acest exercițiu.

Fiecare bloc JSON de mai jos este o cerere separată. Înlocuiți calea modelului, numele din catalog și ID-ul elementului cu valori reale din sesiunea dumneavoastră. Cererile arată argumentele instrumentelor; ele nu afirmă că un anumit suport, o anumită freză sau o anumită mașină sunt sigure.

## 1. Importați un model și creați o prindere și un semifabricat

Instrucțiune în panou: „Importă bracket.step cu numele bracket. Creează o prindere numită Top. Setează un semifabricat paralelipipedic de 100 pe 60 pe 25 mm. Pune originea piesei de prelucrat în centrul feței de sus a acestuia. Arată-mi rezultatul și oprește-te înainte de a adăuga o operație.”

Importul cere acces la fișier. Verificați calea acestuia și selectați **Allow** sau, dacă este greșită, **Deny**.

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

Verificați în fereastră prinderea activă, amplasarea modelului, semifabricatul și WCS. O prindere declarată devine activă. Comenzile pentru semifabricat și WCS acționează asupra acelei prinderi. O altă poziție a modelului necesită o altă amplasare a semifabricatului sau o altă aliniere; cotele paralelipipedului nu sunt suficiente, singure, pentru a alinia piesa.

## 2. Prelucrați un buzunar pe o față selectată, generați traseele și citiți avertismentele

Selectați în zona de vizualizare fundul plan al buzunarului. Bifați **Attach selection** înainte de trimitere: „Adaugă pe această față o operație 2D Pocket numită Pocket floor. Folosește o freză-deget potrivită din catalog. Generează operația, verific-o și raportează fiecare avertisment. Nu rula post-procesorul.”

Citiți selecția efectivă și examinați sculele și parametrii disponibili:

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

Folosiți un nume real din catalog pentru o freză care încape în buzunar. Operația afișată **2D Pocket** folosește tipul **Pocket**. Confirmați parametrii săi actuali în lista de operații returnată.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Copiați **model** și **id** ale feței selectate din **geometry_picks**. Ca alternativă, folosiți rândul feței corespunzătoare din `list_features`. Înlocuiți ID-ul de mai jos; nu ghiciți niciodată unul. Nu copiați un **name** afișat în câmpul ID. Modul headless nu are selecție în zona de vizualizare, deci folosiți lista de elemente și verificați geometria vizată înainte de generare.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Citiți fiecare intrare din **findings**: **op**, **move**, **kind**, **message** și **blocks_post**. Constatările la nivel de program pot să nu aibă operație sau mișcare. Un apel de instrument încheiat cu succes nu dovedește că programul este sigur. Rezolvați constatările blocante și verificați traseul generat, suprapus pe piesă. Consultați [Citirea unui refuz](@/guide/reference/refusals.md).

## 3. Modificați un parametru și anulați runda

Citiți mai întâi `get_job` și schema de parametri a tipului respectiv. Notați avansul actual. Într-o rundă separată în panou, cereți: „Schimbă avansul operației Pocket floor la 300 mm/min. Nu face nicio altă modificare. Spune-mi valoarea anterioară și pe cea nouă.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Verificați noua valoare și starea de operație neactualizată. Selectați **Undo Turn** pe acea rundă încheiată pentru a anula împreună toate modificările ei. Acest buton este disponibil numai cât timp modificările rundei rămân ultimele intrări din istoric. O editare manuală ulterioară îl dezactivează; nu vă așteptați să suprascrie lucrul ulterior. Citiți din nou lucrarea pentru a confirma avansul inițial.

Pentru un agent extern, `undo` anulează ultima comandă, nu o rundă de chat anume. În acest exemplu cu o singură modificare, un singur apel restabilește avansul:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Nu trimiteți și acel apel după ce ați folosit **Undo Turn**. El ar anula o comandă anterioară. După o modificare de parametru sau o anulare, regenerați și verificați ori de câte ori operația este neactualizată.

## 4. Verificați un program și generați codul G cu post-procesorul, cu confirmare în panou

Alegeți mai întâi mașina corectă și post-procesorul corect pentru sistemul de control real. Folosiți paginile despre prindere și despre mașină pentru a verifica cursele, sculele, portsculele, dispozitivele de prindere, work offset și limitele. Și modificările mașinii necesită aprobare. Nu folosiți un post-procesor convenabil doar pentru a elimina un refuz.

Instrucțiune în panou: „Regenerează lucrarea și verifică întregul program. Explică fiecare constatare. Dacă trece verificarea, propune scrierea fișierului bracket.nc cu post-procesorul pe care l-am selectat. Așteaptă confirmarea mea.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Verificați rezultatul **ok** pentru întregul program, problemele **gate** și **findings**. Rezolvați mai întâi toate constatările blocante. Exemplul următor folosește Fanuc numai dacă acesta corespunde mașinii și sistemului de control alese; în caz contrar, înlocuiți-l cu numele corect al post-procesorului integrat sau cu calea .cps corectă.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panoul afișează **Confirmation required**, instrumentul și argumentele acestuia. Verificați destinația și post-procesorul. **Allow** permite această cerere; **Deny** o refuză. În aplicația activă, post-procesarea necesită întotdeauna aprobare. Aprobarea nu ocolește bariera post-procesorului. O operație neactualizată, o pătrundere nedorită a sculei în piesă (gouge), o coliziune sau o limită a mașinii depășită duc în continuare la refuzul fișierului de ieșire.

Verificați căile fișierelor returnate. Verificați programul NC în vizualizatorul de cod G și validați-l pe mașină prin procedura obișnuită din atelier înainte de așchiere. Consultați [Post-procesarea](@/guide/check-and-post/posting.md).

## Confidențialitate și depanare

Cererile către cloud trimit furnizorului selectat instrucțiunea, descrierile instrumentelor, conversația și rezultatele instrumentelor. Un model poate citi detalii din document prin instrumentele sale. Folosiți un furnizor cloud numai pentru date pe care aveți voie să i le trimiteți. **Attach selection** este opțională și trebuie activată explicit. **Attach screenshot** este dezactivată deoarece capturarea zonei de vizualizare nu este disponibilă. Modul exclusiv offline controlează comunicația din aplicație, nu alte programe sau activitatea lor în rețea.

| Simptom | Ce să verificați |
|---|---|
| Un model nu poate apela instrumente | Pentru un model Ollama fără instrumente, CamCraft folosește modificări propuse, iar dumneavoastră confirmați fiecare modificare. Alegeți un model cu instrumente pentru a le rula direct. |
| O fereastră de context mică pierde detaliile anterioare | Lucrați în runde scurte, cu o singură sarcină. Cereți din nou lucrarea curentă și verificați răspunsurile instrumentelor. Nu considerați un răspuns incomplet drept o modificare finalizată. |
| O eroare de conexiune refuzată sau „could not be reached” (nu s-a putut contacta) | Porniți mai întâi mediul de execuție local sau componenta de ascultare a aplicației. Verificați gazda și portul exacte. Presetările locale din panou necesită Ollama pe portul 11434. Puntea MCP folosește portul separat al aplicației, 7777 în acest ghid. |
| HTTP 401 sau 403 ori o cheie respinsă | Verificați variabila de mediu sau contul din keychain indicat, accesul la furnizor și ID-ul modelului. O cheie învechită din mediu are prioritate față de cea din keychain. Reporniți după modificarea mediului de lansare. Nu lipiți cheia în conversație. |
| „offline-only mode blocks cloud provider” (modul exclusiv offline blochează furnizorul cloud) | Alegeți o presetare locală sau debifați Offline only când intenționați să folosiți cloudul. |
| Un instrument este refuzat | Citiți motivul indicat de instrument și verificați documentul curent. Un apel de instrument eșuat nu este o modificare reușită. |
| Un agent activ nu poate deschide un proiect | Deschideți-l dumneavoastră cu File > Open. Sesiunile active refuză înlocuirea documentului prin `open_project`. |

Unele instrumente de citire, cum ar fi `list_features`, acceptă `compact` pentru a păstra răspunsurile scurte, iar modelele locale primesc un set de bază mai restrâns de instrumente. Acest ghid descrie elementele de interfață, opțiunile din linia de comandă și instrumentele care au fost livrate.

<a id="first-check"></a>

## Prima verificare

Pentru un client extern, verificați mai întâi starea serverului CamCraft și lista de instrumente din client. Listarea instrumentelor (`tools/list`) nu necesită nicio cerere către model și niciun apel plătit la furnizor. Dacă folosiți o instrucțiune pentru agent, furnizorul acestuia poate factura conversația respectivă:

> Folosește numai serverul CamCraft. Listează instrumentele sale, apoi apelează `list_operation_types` cu `{}`. Raportează tipurile de operații disponibile. Nu importa, nu edita, nu genera, nu salva și nu post-procesa nimic.

Succesul înseamnă o listă de instrumente care nu este goală și un rezultat cu tipuri de operații, parametri și valori implicite, nu doar afirmația modelului că s-a conectat. În modul atașat, apelați și `get_job` și comparați prinderea din rezultat cu fereastra deschisă. Acest apel doar citește. În modul headless, o lucrare independentă goală este normală. Niciuna dintre verificări nu dovedește că un program de prelucrare este sigur. În caz de eșec, folosiți [Diagnosticarea conexiunii](@/guide/automate/mcp.md#connection-diagnostics). Pentru panoul din aplicație, folosiți instrucțiunea doar de citire pentru lucrarea curentă din configurarea furnizorului de mai sus; configurația clientului extern nu configurează AI Chat.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
