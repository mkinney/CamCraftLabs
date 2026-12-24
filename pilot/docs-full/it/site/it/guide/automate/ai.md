+++
title = "Usare l'IA con CamCraft"
description = "Configurare AI Chat o un agente MCP esterno, creare un lavoro CAM, annullare le modifiche e confermare la post-elaborazione."
weight = 3
aliases = ["guide/ai/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Usare **AI Chat** per un modello all'interno dell'app, oppure collegare un agente MCP esterno alla finestra aperta. Entrambi usano i comandi del documento e i controlli di sicurezza. Una risposta dell'IA è una proposta. Esaminare le relative schede degli strumenti, la geometria e i percorsi dell'utensile prima di accettare un programma.

## Configurare il pannello nell'app

Usare l'app desktop nativa. Aprire **View > Panels > AI Chat**. Scegliere **Provider**, selezionare un modello da **Choose model** o digitarne il nome in **Model**, e scrivere in **Prompt**. Selezionare **Send** per avviare un turno. **Cancel** interrompe il lavoro successivo; esaminare poi le schede degli strumenti completati.

### Provider cloud

Una chiave API è un segreto che consente a CamCraft di usare il proprio account presso il provider. Tenerla segreta, come una password. Non inserirla in un prompt della chat o in un file di progetto. L'uso del cloud può avere un costo, separato dall'abbonamento a una chat.

Scegliere un **Provider** cloud, quindi selezionare **Set API key...**. Incollare la chiave nel campo password e selezionare **Save key** (oppure **Cancel key entry** per chiudere senza salvare). CamCraft memorizza la chiave nel portachiavi del sistema operativo. Il campo si svuota dopo il salvataggio, l'annullamento o un cambio di provider. CamCraft non mostra mai la chiave memorizzata. Per sostituirla, usare di nuovo **Set API key...**.

Lo stato compare quando si sceglie un provider. **Ready (key from keychain)** o **Ready (key from environment; overrides the keychain)** significa che CamCraft ha trovato una chiave. Questo non dimostra che la chiave funzioni o che l'account disponga di crediti. **No key - Set API key...** significa che è necessario aggiungere una chiave. **Test** resta disattivato finché CamCraft non trova una chiave. Selezionare **Test** per verificare l'accesso con una piccola richiesta al modello selezionato. CamCraft rimuove gli spazi attorno al testo di **Model**. Se **Model** è vuoto, viene usato il modello predefinito del provider e il suo ID è mostrato come suggerimento nel campo. Il risultato indica il nome del modello testato. Se si modifica **Model** dopo un test, lo stato riporta `Model changed. Click Test to test this model.`. Aprire **API key help** nel pannello per i collegamenti del provider relativi a chiavi, fatturazione e limiti di spesa. Un test non riuscito mostra la causa (per esempio una chiave rifiutata, un modello sconosciuto, la fatturazione, un limite di frequenza o la rete), il modello e l'host, che cosa provare e il testo di errore del provider. La chiave non viene mai mostrata. Il log dell'app riceve lo stesso testo, quindi lo si può aggiungere a una segnalazione di bug. Il provider può addebitare questa richiesta. Deselezionare **Offline only** in **Settings > AI** prima di un test cloud. **Remove** elimina solo la voce del portachiavi. Non revoca la chiave presso il provider né rimuove una variabile d'ambiente.

#### Ottenere una chiave Anthropic

1. Accedere alla [console Anthropic](https://platform.claude.com/settings/keys), quindi aprire **Settings > API keys**.
2. Selezionare **Create key**. Assegnarle un nome, per esempio **CamCraft sul mio Mac**. In questo modo, in seguito, si potrà revocare solo questa chiave. Se la console chiede **Where does your code run?**, scegliere **Somewhere else - Use an API key**. Le altre scelte non forniscono una chiave.
3. Copiare subito la chiave. Inizia con `sk-ant-` e la console la mostra una sola volta.
4. Incollarla in **Set API key...** in CamCraft e salvarla.
5. Tenerla segreta. Per revocarla, eliminarla nella stessa pagina delle chiavi API.
6. Controllare la [fatturazione](https://platform.claude.com/settings/billing) e i [limiti di spesa](https://platform.claude.com/settings/spend-limits) prima dell'uso. Le richieste cloud consumano crediti.

Vedere le [istruzioni per le chiavi API](https://platform.claude.com/docs/en/get-api-key) di Anthropic.

#### Ottenere una chiave OpenAI

1. Accedere alla [pagina delle chiavi API di OpenAI](https://platform.openai.com/api-keys).
2. Creare una chiave segreta. Assegnarle un nome, per esempio **CamCraft sul mio Mac**.
3. Copiarla subito. Salvare il segreto quando la pagina lo mostra.
4. Incollarla in **Set API key...** in CamCraft e salvarla.
5. Tenerla segreta. Per revocarla, eliminarla nella stessa pagina delle chiavi API.
6. Controllare la [fatturazione API](https://platform.openai.com/settings/organization/billing/overview) e i [limiti](https://platform.openai.com/settings/organization/limits) prima dell'uso. Un abbonamento ChatGPT non fornisce crediti API.

#### Ottenere una chiave Gemini

Un abbonamento all'app Gemini non include una chiave API. Creare la chiave in Google AI Studio con il proprio account Google.

1. Accedere a [Google AI Studio](https://aistudio.google.com/api-keys).
2. Creare una chiave API per il proprio progetto Google Cloud. Assegnarle un nome che identifichi questo computer.
3. Copiare la chiave e tenerla segreta.
4. Incollarla in **Set API key...** in CamCraft e salvarla.
5. Per revocare la chiave, eliminarla nella stessa pagina delle chiavi API.
6. Leggere la [fatturazione dell'API Gemini](https://ai.google.dev/gemini-api/docs/billing). Controllare la fatturazione e le quote del progetto prima dell'uso.

#### Chiavi d'ambiente e selezione del modello

| Scelta del provider | Credenziale | Modello predefinito | Configurazione |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Selezionare questa preimpostazione per usare il valore predefinito, oppure scegliere o digitare un altro ID di modello Claude in **Model**. |
| OpenAI (modelli ChatGPT) | OPENAI_API_KEY | `gpt-6.2-sol` | Usa la Responses API. Un modello che supporta solo Chat Completions non può essere usato. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Selezionare questa preimpostazione per usare il valore predefinito, oppure scegliere o digitare un altro ID di modello Google Gemini. |

Deselezionare **Offline only** in **Settings > AI** per usare un provider cloud. Inviare una richiesta di sola lettura: “Leggi il lavoro corrente e dimmi quale piazzamento è attivo. Non modificare nulla.” Controllare che il piazzamento restituito corrisponda a quello nel Browser.

L'app legge prima la variabile d'ambiente non vuota, poi il portachiavi del sistema operativo. Una chiave d'ambiente ha la precedenza su una chiave memorizzata, anche su una sostitutiva salvata dall'utente. Per usare la chiave memorizzata, rimuovere la variabile dall'ambiente di avvio dell'app. Riavviare l'app dopo aver modificato il suo ambiente di avvio. Un'app avviata dal Dock normalmente non riceve le variabili dalla shell.

Il servizio del portachiavi è **camcraft-ai**. Gli account sono **anthropic**, **openai** e **gemini**. L'archiviazione nativa usa macOS Keychain, Windows Credential Manager o il Secret Service di freedesktop su Linux. In caso di errore di accesso al portachiavi, CamCraft lo segnala indicandone il nome. Le chiavi non sono memorizzate nel progetto CAM né nel file delle preferenze.

#### Richieste di autorizzazione del portachiavi del sistema operativo

Al primo **Send** dopo la memorizzazione di una chiave, macOS può segnalare che CamCraft vuole usare informazioni riservate memorizzate in **camcraft-ai**. Può chiedere la password del portachiavi **login**. Normalmente è la password di accesso al Mac. Inserirla nella richiesta di macOS, mai nel campo della chiave di CamCraft. Scegliere **Always Allow** per consentire le letture successive. **Allow** consente una sola lettura, quindi macOS può chiedere di nuovo al successivo **Send**. Anche un controllo di disponibilità o **Test** può provocare questa richiesta.

CamCraft non ha la firma del codice. Dopo un aggiornamento, macOS può chiedere di nuovo l'autorizzazione perché l'applicazione è cambiata. È un comportamento previsto.

Windows memorizza la chiave in **Credential Manager**. Windows può chiedere un'autorizzazione o l'autenticazione dell'account, oppure può consentire l'accesso senza alcuna richiesta. Linux usa **Secret Service**, per esempio un portachiavi del desktop. Il desktop può chiedere di sbloccare il portachiavi o di approvare l'accesso. Se non è disponibile alcun Secret Service, CamCraft segnala che l'archiviazione non è disponibile.

### Ollama e modalità solo offline

Installare Ollama dalla [pagina di download](https://ollama.com/download), quindi avviarlo. Seguire la [guida rapida](https://docs.ollama.com/quickstart) per installare un modello. Per esempio, eseguire `ollama pull ornith-1.5:35b` nel Terminale. Scegliere un modello adatto alla memoria del computer.

Ollama è in esecuzione su http://localhost:11434. Il pannello usa il suo endpoint compatibile con OpenAI all'indirizzo http://localhost:11434/v1. CamCraft non avvia Ollama. Avviare prima l'app Ollama oppure eseguire `ollama serve`. Se l'app Ollama è nella barra dei menu, il server è già in esecuzione. Se l'app non è in esecuzione, avviare il server con `ollama serve`. Verificarlo con `curl http://localhost:11434/api/version` o `ollama list`. In Linux, `systemctl status ollama` controlla il servizio installato. Lo stato indica un server non disponibile o un modello non installato prima che si invii un prompt. Finché il server non è disponibile, CamCraft lo controlla di nuovo ogni 5 secondi. **Test** mostra **Testing...** e poi un esito di superamento o di errore. Avviare Ollama se il server non è disponibile. Se manca, installare esattamente il modello indicato in **Model**, quindi selezionare di nuovo **Test**.

1. Scegliere **Offline local (Ollama)** (oppure **Local Prompt-JSON** o **Local Q&A (Read-Only)**).
2. Lasciare **Model** vuoto (`Automatic: installed tool-capable model`), oppure scegliere un modello installato da **Choose model**, oppure digitarne il nome esatto in **Model**. Selezionare **Get Ollama models** per sfogliare la libreria di Ollama, oppure aprire **Ollama setup** per i link di download e installazione.
3. Spuntare **Offline only** in **Settings > AI**. La AI Chat contiene un link a questa opzione.
4. Inviare la richiesta di sola lettura riportata sopra.

Quando **Model** è vuoto in un preset locale, **Send** chiama `GET /api/tags` e controlla ogni modello installato, nell'ordine del server, con `POST /api/show`. CamCraft seleziona il primo modello installato che supporta gli strumenti, mantenendo la modalità di conferma del preset selezionato. Un nome esplicito in **Model** resta come è stato inserito e non viene mai sostituito automaticamente. Se la verifica delle capacità di un modello non riesce, CamCraft controlla i restanti modelli installati. La ricerca si interrompe a 5 s per richiesta e a 20 s in totale. Quando la ricerca ha controllato tutti i modelli installati senza trovarne uno che supporti gli strumenti, CamCraft ne riporta il motivo e suggerisce `ollama pull ornith-1.5:35b`. Se il tempo totale a disposizione scade, chiede di inserire il nome di un modello in **Model**. Se la richiesta dell'elenco dei modelli non riesce, chiede di avviare Ollama e inviare di nuovo. Se una richiesta di chat non riesce dopo la selezione automatica, l'errore indica il `automatic model` che era stato scelto.

Impostare queste variabili d'ambiente prima di `ollama serve`:

| Variabile | Effetto |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Cambia la porta. Il client avrebbe bisogno di `http://127.0.0.1:11500/v1`. Il pannello non ha ancora un campo per l'endpoint; mantenere l'indirizzo predefinito per CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Espone il server ad altri computer. Chiunque su quella rete può usarlo. Il pannello locale di CamCraft si collega solo al loopback; non può ancora collegarsi a un server GPU remoto. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Dà più spazio di contesto all'elenco degli strumenti. Usarla se il computer ha memoria sufficiente. Un contesto piccolo può troncare gli strumenti. |
| `OLLAMA_KEEP_ALIVE=30m` | Mantiene il modello caricato tra un messaggio e l'altro. Questo evita di ricaricarlo a ogni Send. |

Con **Offline local (Ollama)**, a ogni **Send** CamCraft chiede a Ollama che cosa può fare il modello indicato. Un modello con strumenti modifica il progetto. Un modello senza strumenti propone modifiche, e l'utente conferma ciascuna di esse. Un modello che non può chattare viene rifiutato con un messaggio che ne indica il nome. **Local Prompt-JSON** chiede sempre conferma prima di ogni modifica del documento. **Local Q&A (Read-Only)** non esegue strumenti e mostra un banner. Questi due mantengono la propria modalità con qualsiasi modello Ollama.

Il set di strumenti locali comprende `rename_operation`, `edit_tool` e `set_work_material`. Un modello locale può quindi rinominare una lavorazione, modificare un utensile e impostare il materiale del pezzo. Questi strumenti mantengono i consueti controlli, la conferma e l'annullamento.

**Offline only** si trova in **Settings > AI** ed è salvata nelle preferenze dell'app. Blocca i preset cloud prima che una richiesta esca dall'app. Anche il client HTTP limita la connessione agli endpoint di loopback. Non configura un agente esterno: impostare separatamente il modello e i criteri di rete di quell'agente.

### Altri runtime locali: limite attuale

La libreria dei provider definisce questi endpoint:

| Runtime | Endpoint | Limite di configurazione nel pannello distribuito |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | L'indirizzo di base del runtime è http://127.0.0.1:8888. Nel pannello non c'è un preset selezionabile. |
| LM Studio | http://localhost:1234/v1 | Nel pannello non c'è un preset selezionabile. |
| llama-server | http://127.0.0.1:8080/v1 | Il preset della libreria per la chiamata di strumenti richiede che il runtime venga avviato con **--jinja**. Nel pannello non c'è un preset selezionabile. |

Il pannello non ha un campo per l'endpoint. Tutte e tre le scelte locali del pannello si collegano a Ollama. L'avvio di Unsloth Studio, LM Studio o llama-server non fa sì che il pannello vi si colleghi. In questa versione non è supportata alcuna configurazione del pannello per questi runtime. Usare un agente MCP esterno compatibile, se supporta il proprio runtime. Configurare quella connessione nell'agente esterno. Il flag **--jinja** appartiene a llama-server, non a CamCraft.

### Che cosa invia un turno di chat in modalità Native

In modalità Native ogni turno invia l'elenco degli strumenti e un breve prompt di sistema in tre parti: le regole MCP condivise (il testo stampato da `camcraft-cli mcp prompt`), le regole della chat e una riga sul documento aperto. Le regole della chat dicono che `params` è un unico oggetto piatto che non va mai racchiuso nel nome del tipo, che `source` è `"stock"` oppure il nome di un modello o di un profilo del documento, di usare `edit_operation` invece di eliminare e aggiungere, e di chiedere conferma all'utente prima di un'eliminazione. La riga sul documento elenca le unità, i modelli, i profili, gli utensili e le lavorazioni (le lavorazioni con il loro tipo), al massimo venti nomi per elenco e poi "and N more (see get_job)". Il prompt è limitato a 4,000 (quattromila) caratteri perché viaggia con ogni richiesta. Con questi nomi un modello deve indovinare meno nomi e meno forme dei parametri. Le modalità Prompt-JSON e Read-Only non cambiano.

Con **Offline local (Ollama)** la modalità di un turno segue il modello. Prima di costruire il payload degli strumenti, e solo se il preset non impone una modalità fissa, il worker interroga Ollama sul modello una volta per ogni turno: un modello con strumenti riceve Native, e un modello di chat senza strumenti riceve Prompt-JSON. Un errore di questa interrogazione arresta il turno, e un modello che non può chattare viene rifiutato con un messaggio che ne indica il nome. **Local Prompt-JSON** e **Local Q&A (Read-Only)** mantengono la propria modalità, e l'interrogazione non seleziona mai la sola lettura. L'elenco dei provider ha una sola riga OpenAI, **OpenAI (ChatGPT models)**.

### Server MCP esterni nelle preferenze

Il file delle preferenze può elencare server MCP esterni in `externalMcpServers`. Ogni voce ha un `id` (lo spazio dei nomi dei suoi strumenti, che assumono quindi la forma `<id>__<tool>`), un `command` che viene avviato direttamente senza shell, i relativi `args` e `enabled`, che è disattivato per impostazione predefinita; CamCraft avvia una voce solo se contiene `enabled: true`. CamCraft dispone di un client stdio per questi server, ma non esiste una pagina di impostazioni per essi e il pannello di chat non li usa ancora. Il processo figlio riceve un ambiente ripulito: passa solo un breve elenco di nomi (PATH, HOME, USER, LANG, la cartella temporanea e il display, con i loro equivalenti in Windows), più i nomi che la voce elenca in `passEnv`. `passEnv` contiene solo nomi di variabili, mai valori. Una riga di comando che sembra contenere un segreto viene rifiutata. Una voce può anche contenere `trustedHash`, `allowCloudData` e `allowReadOnlyAuto`; CamCraft li memorizza e non li applica ancora. Una voce che CamCraft rifiuta viene esclusa dall'elenco usato da CamCraft, con una nota al caricamento delle preferenze. Il file conserva il testo della voce, invariato, finché l'utente non modifica personalmente l'elenco.

## Collegare un agente esterno

Seguire [Configurazione di un client MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) per i percorsi degli eseguibili installati e per esempi completi in modalità headless o collegata per Claude Code, Claude Desktop, Codex CLI e Cursor. Quella pagina spiega anche i file di configurazione, l'uso delle virgolette, i riavvii e gli errori di connessione. Altri client, come Gemini CLI o Antigravity CLI, richiedono il supporto MCP stdio locale; usare le loro istruzioni di configurazione aggiornate con lo stesso bridge.

Scegliere la modalità **collegata** per un job che si possa osservare. La configurazione avvia `camcraft-ui --mcp-port 7777`, poi il client avvia `camcraft-cli mcp --connect 127.0.0.1:7777` con i percorsi di installazione. L'agente condivide il documento aperto e la relativa cronologia di annullamento. La modalità headless mantiene un documento separato, non quello nella finestra. Confermare la connessione con la [prima verifica](#first-check) prima di una modifica. L'app è in ascolto solo sul loopback e serve un client alla volta. Scollegare il primo client prima di collegarne un altro. Un client inattivo viene scollegato dopo cinque minuti senza una richiesta completa.

### Scripting headless

Per un documento indipendente senza finestra dell'app, registrare lo stesso server con il solo argomento **mcp**, oppure avviare:

```text
camcraft-cli mcp
```

Il server legge dallo standard input un messaggio JSON-RPC per riga. Scrive le risposte del protocollo sullo standard output. Uno script deve mantenere attivo il processo per tutto il job, inviare le richieste in ordine e controllare ogni risposta prima di inviare una richiesta che ne dipende.

Inizializzare la sessione, inviare la notifica initialized, quindi richiedere lo schema attuale del server in esecuzione:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Gli esempi seguenti sono singole richieste `tools/call`. Normalmente è un agente esterno a effettuarle per l'utente. Uno script headless può inviarle direttamente. La modalità headless non ha una richiesta di conferma nel pannello, quindi è l'operatore dello script che deve governare i percorsi dei file e la postprocessazione. Salvare il progetto prima che il processo termini se occorre conservarne il documento.

## Quattro attività CAM svolte passo per passo

Per questo esempio usare una staffa STEP con una tasca dal fondo piano. Controllarne le unità, l'allineamento e le quote prima di iniziare. Il grezzo dell'esempio è di 100 × 60 × 25 mm, centrato in XY, da Z=0 a Z=25. Deve racchiudere il pezzo effettivo. Adattare queste quote e il sistema di coordinate pezzo al proprio pezzo grezzo e al proprio dispositivo portapezzo. Usare un nuovo documento per l'esercizio.

Ogni blocco JSON riportato sotto è una richiesta separata. Sostituisci il percorso del modello, il nome nel catalogo e l'ID della feature con i valori reali della tua sessione. Le richieste mostrano gli argomenti degli strumenti MCP; non garantiscono che una particolare staffa, fresa o macchina sia sicura.

## 1. Importare un modello e creare un piazzamento e il grezzo

Prompt nel pannello: “Importa bracket.step come bracket. Crea un piazzamento di nome Top. Imposta un grezzo a parallelepipedo di 100 per 60 per 25 mm. Metti l'origine pezzo al centro della sua parte superiore. Mostrami il risultato e fermati prima di aggiungere una lavorazione.”

L'importazione richiede l'accesso al file. Controllane il percorso e seleziona **Allow**, oppure **Deny** se è errato.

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

Controlla nella finestra il piazzamento attivo, la posizione del modello, il grezzo e il sistema di coordinate pezzo (WCS). Un piazzamento dichiarato diventa attivo. I comandi del grezzo e del WCS agiscono su quel piazzamento. Una posizione diversa del modello richiede un diverso posizionamento o allineamento del grezzo; le sole quote del parallelepipedo non allineano il pezzo.

## 2. Lavorare a tasca una faccia selezionata, generare i percorsi dell'utensile e leggere gli avvisi

Seleziona nella vista il fondo piano della tasca. Spunta **Attach selection** prima di inviare: “Aggiungi una lavorazione 2D Pocket di nome Pocket floor su questa faccia. Usa una fresa a candela adatta del catalogo. Generala, verificala e segnala ogni avviso. Non eseguire il post.”

Leggi la selezione effettiva ed esamina gli utensili e i parametri disponibili:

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

Usa un nome reale del catalogo per una fresa che possa entrare nella tasca. La lavorazione visualizzata come **2D Pocket** usa il tipo **Pocket**. Conferma i suoi parametri attuali nell'elenco delle lavorazioni restituito.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Copia **model** e **id** della faccia selezionata da **geometry_picks**. In alternativa usa la riga della faccia corrispondente di `list_features`. Sostituisci l'ID qui sotto; non tirare mai a indovinare. Non copiare un **name** di visualizzazione nel campo ID. La modalità headless non ha una selezione nella vista, quindi usa l'elenco delle feature ed esamina la geometria prevista prima della generazione.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Leggi ogni voce di **findings**: **op**, **move**, **kind**, **message** e **blocks_post**. Le segnalazioni a livello di programma possono non avere una lavorazione o un movimento. Una chiamata a uno strumento MCP completata con successo non dimostra che il programma sia sicuro. Risolvi le segnalazioni bloccanti ed esamina la traiettoria generata, visualizzata in sovrapposizione al pezzo. Vedi [Leggere un rifiuto](@/guide/reference/refusals.md).

## 3. Modificare un parametro e annullare il turno

Leggi prima `get_job` e lo schema dei parametri del tipo. Annota l'avanzamento attuale. In un turno separato nel pannello chiedi: “Cambia l'avanzamento di Pocket floor a 300 mm/min. Non fare altre modifiche. Dimmi il valore precedente e quello nuovo.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Controlla il nuovo valore e lo stato non aggiornato. Seleziona **Undo Turn** su quel turno completato per annullare insieme tutte le sue modifiche. Questo pulsante è disponibile solo finché le modifiche del turno restano le voci più recenti della cronologia. Una successiva modifica manuale lo disattiva; non aspettarti che sovrascriva il lavoro successivo. Rileggi il lavoro per confermare l'avanzamento originale.

Per un agente esterno, `undo` annulla l'ultimo comando, non un turno di chat indicato per nome. In questo esempio con una sola modifica, una chiamata ripristina l'avanzamento:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Non inviare anche quella chiamata dopo aver usato **Undo Turn**. Annullerebbe un comando precedente. Dopo la modifica di un parametro o un annullamento, rigenera e verifica ogni volta che la lavorazione non è aggiornata.

## 4. Verificare un programma ed eseguire il post del G-code con conferma nel pannello

Scegli prima la macchina e il post corretti per il controllo numerico reale. Usa le pagine del piazzamento e della macchina per esaminare corsa, utensili, portautensili, dispositivi portapezzo, origine pezzo e limiti. Anche le modifiche alla macchina richiedono l'approvazione. Non usare un post di comodo solo per eliminare un rifiuto.

Prompt nel pannello: “Rigenera il lavoro e verifica l'intero programma. Spiega ogni segnalazione. Se supera la verifica, proponi di scrivere bracket.nc con il post che ho selezionato. Attendi la mia conferma.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Controlla il risultato **ok** dell'intero programma, i problemi di **gate** e **findings**. Risolvi prima tutte le segnalazioni bloccanti. L'esempio successivo usa Fanuc solo quando corrisponde alla macchina e al controllo numerico scelti; altrimenti sostituiscilo con il nome del post integrato corretto o con il percorso .cps.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Il pannello mostra **Confirmation required**, lo strumento MCP richiesto e i suoi argomenti. Esamina la destinazione e il post. **Allow** consente questa richiesta; **Deny** la rifiuta. L'esecuzione del post richiede sempre l'approvazione nell'app live. L'approvazione non aggira il filtro del post. Una lavorazione non aggiornata, un sovrataglio, una collisione o il superamento di un limite della macchina fanno comunque rifiutare l'output.

Controlla i percorsi dei file restituiti. Esamina il programma NC nel visualizzatore G-code e collaudalo sulla macchina con la normale procedura d'officina prima di tagliare. Vedi [Esecuzione del post](@/guide/check-and-post/posting.md).

## Privacy e risoluzione dei problemi

Le richieste cloud inviano al provider selezionato il prompt, le descrizioni degli strumenti software e la conversazione con i risultati degli strumenti. Un modello può leggere i dettagli del documento tramite i suoi strumenti. Usa un provider cloud solo per dati che sei autorizzato a inviargli. **Attach selection** è facoltativo e va attivato esplicitamente. **Attach screenshot** è disattivato perché l'acquisizione della vista non è disponibile. La modalità solo offline controlla il trasporto interno all'app, non altri programmi né la loro attività di rete.

| Sintomo | Che cosa controllare |
|---|---|
| Un modello non riesce a chiamare gli strumenti | Per un modello Ollama senza supporto per gli strumenti, CamCraft usa modifiche proposte e tu confermi ciascuna di esse. Scegli un modello che supporta gli strumenti per eseguirli direttamente. |
| Una finestra di contesto piccola perde i dettagli precedenti | Lavora a turni brevi con un solo compito. Richiedi di nuovo il lavoro attuale ed esamina le risposte degli strumenti. Non considerare una risposta incompleta come una modifica completata. |
| Un errore di connessione rifiutata o “could not be reached” (impossibile raggiungere) | Avvia prima il runtime locale o il listener dell'app. Controlla l'host e la porta esatti. I preset locali del pannello richiedono Ollama sulla porta 11434. Il bridge MCP usa la porta separata dell'app, 7777 in questa guida. |
| HTTP 401 o 403, oppure una chiave rifiutata | Controlla la variabile d'ambiente o l'account del portachiavi indicati, l'accesso al provider e l'ID del modello. Una chiave obsoleta nell'ambiente ha la precedenza sul portachiavi. Riavvia dopo aver modificato l'ambiente di avvio. Non incollare la chiave nella conversazione. |
| “offline-only mode blocks cloud provider” (la modalità solo offline blocca il provider cloud) | Scegli un preset locale, oppure deseleziona Offline only quando intendi usare il cloud. |
| Uno strumento viene rifiutato | Leggi il motivo indicato ed esamina il documento attuale. Una chiamata a uno strumento non riuscita non è una modifica andata a buon fine. |
| Un agente live non riesce ad aprire un progetto | Aprilo tu con File > Open. Le sessioni live rifiutano la sostituzione del documento tramite `open_project`. |

Alcuni strumenti di lettura, come `list_features`, accettano `compact` per mantenere brevi le risposte, e i modelli locali ricevono un insieme di strumenti di base più ridotto. Questa guida descrive i comandi dell'interfaccia, le opzioni e gli strumenti che sono stati rilasciati.

<a id="first-check"></a>

## Prima verifica

Per un client esterno, esamina prima lo stato del suo server CamCraft e l'elenco degli strumenti MCP. L'elencazione degli strumenti (`tools/list`) non richiede alcuna richiesta al modello né chiamate a pagamento al provider. Se usi un prompt per l'agente, il suo provider può addebitare quella conversazione:

> Usa solo il server CamCraft. Elenca i suoi strumenti MCP, poi chiama `list_operation_types` con `{}`. Riporta i tipi di lavorazione disponibili. Non importare, modificare, generare, salvare né eseguire il post di nulla.

Il successo consiste in un elenco di strumenti MCP non vuoto e in un risultato con tipi di lavorazione, parametri e valori predefiniti, non solo nel modello che dice di essersi connesso. In modalità collegata, chiama anche `get_job` e confronta il suo piazzamento con la finestra aperta. Questa operazione è di sola lettura. In modalità headless, un lavoro indipendente vuoto è normale. Nessuna delle due verifiche dimostra che un programma di lavorazione sia sicuro. In caso di errori, usa [Diagnostica della connessione](@/guide/automate/mcp.md#connection-diagnostics). Per il pannello interno all'app, usa il prompt di sola lettura sul lavoro attuale nella configurazione del relativo provider riportata sopra; la configurazione del client esterno non configura AI Chat.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
