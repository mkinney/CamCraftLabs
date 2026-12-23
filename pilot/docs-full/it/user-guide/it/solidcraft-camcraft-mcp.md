> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Pilotare SolidCraft e CamCraft con un unico agente esterno

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Un unico client MCP esterno, come Claude Code, può collegarsi a entrambe le applicazioni desktop in un'unica conversazione. SolidCraft crea il pezzo. CamCraft importa la geometria salvata e ne programma i tagli. Non si tratta dell'AI Chat integrata in CamCraft che agisce come client di SolidCraft.

Questa guida usa file locali e due finestre desktop visibili. Si ferma alla verifica software. Non fa funzionare una macchina e non ne stabilisce la sicurezza. Gli esempi di comandi sono stati controllati rispetto al codice sorgente e alla guida dei comandi, ma non sono stati provati come sessione completa con le due applicazioni. Usare gli schemi degli strumenti delle versioni installate.

## Collegare entrambe le finestre

Installare prima entrambe le applicazioni desktop e le rispettive CLI. Inserire le CLI nel `PATH`, oppure usare qui sotto i percorsi completi dei loro eseguibili. Creare una cartella locale dedicata per questo esempio. La cartella deve esistere prima dell'avvio di SolidCraft. Sostituire `/home/USER/cad-cam-demo` con il suo percorso assoluto in tutti i punti qui sotto. Non dare a un agente l'accesso all'intera cartella home.

Avviare le applicazioni in terminali separati:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Queste sono due porte di loopback diverse, non URL HTTP. Mantenerle locali; non inoltrarle a un altro computer e non esporle pubblicamente. SolidCraft legge il token di controllo dal file che la sua applicazione scrive per quella porta. Non copiare il token in una chat o nella configurazione di un client. Per i pacchetti in sandbox e per l'individuazione del file del token, vedere la [documentazione MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) pubblica.

Per Claude Code, unire queste voci nel file `.mcp.json` del progetto. Conservare le voci esistenti. Se necessario, sostituire i nomi degli eseguibili con i percorsi completi. In Windows, nei percorsi JSON scrivere le barre rovesciate con la sequenza di escape `\\`.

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

Riavviare il client e approvare le due voci dei server. Ogni server rivolto al client comunica in MCP tramite stdio. Ogni CLI fa da ponte verso la finestra della propria applicazione. Per un altro client MCP, usare il suo formato di configurazione dei server stdio con gli stessi comandi e gli stessi array di argomenti; `.mcp.json` è specifico di Claude Code. Non registrare queste porte come endpoint Streamable HTTP.

Usare l'elenco degli strumenti del client per confermare entrambe le connessioni. Chiedere a SolidCraft `version {}` e `inspect_design {}`. Chiedere a CamCraft `get_job {}`. Prima di apportare modifiche, confermare che le risposte descrivano le finestre previste. Il client può anteporre ai nomi degli strumenti il nome di un server. In questa guida, **SolidCraft** e **CamCraft** identificano il server; i nomi in formato codice sono gli strumenti pubblicati da ciascun server, senza i prefissi specifici del client.

Senza `--connect`, CamCraft crea un documento headless separato. La sua finestra non mostrerà quelle modifiche. Il suo server headless registra i collegamenti ai modelli, ma non esegue il monitoraggio dei file proprio della finestra.

## Esempio: una lamiera grossa con un foro passante

Usare documenti di esempio vuoti, non un lavoro esistente. Prima di iniziare, salvare l'eventuale lavoro esistente. Dire all'agente:

> Usa SolidCraft per creare una lamiera grossa in millimetri, 40 per 30 per 10, con un foro passante da 6 mm in X20 Y15. Salvala in locale. Importala in CamCraft e prepara una lavorazione con punta da trapano su un pezzo grezzo già dimensionato. Genera e verifica, ma non eseguire il post. Chiedi prima di modificare la macchina o il post. Fermati a ogni errore o quota inattesa. Non inviare schermate o dati CAD a un fornitore cloud senza il mio consenso esplicito.

### 1. Creare e salvare il pezzo in SolidCraft

Controllare che le unità del documento di SolidCraft siano i millimetri. Usare il suo strumento `describe_command` con `{"id":"solid.box"}` e `{"id":"solid.hole"}` per controllare i contratti dei comandi installati. Il [riferimento di modellazione](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) pubblico documenta la forma di questi comandi. Inviare ogni riga a **SolidCraft**, nell'ordine:

| Strumento | Argomenti |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Il parallelepipedo parte dal suo angolo inferiore, non dal suo centro. Un foro senza `depth` attraversa tutto il solido. Verificare che ci sia un solo corpo finale, che i limiti vadano da [0,0,0] a [40,30,10] e che il foro attraversi la faccia superiore. Prima di salvare, ispezionare gli errori delle feature. Quando si salva il file `.sc`, mantenere attivata la cache del modello nativo. Non considerare il messaggio di riuscita di uno strumento come prova della forma.

CamCraft legge i contenitori `.sc` e `.solidcraft`, ma solo la loro geometria finale memorizzata nella cache. Non rielabora i parametri, gli schizzi o la cronologia delle feature di SolidCraft. Il lettore attuale richiede:

- un solo corpo B-rep finale, e non una pluralità di corpi, né un corpo mesh, né un'istanza di complesso;
- un corpo della radice del progetto, non un corpo in un componente. CamCraft rifiuta, indicandolo per nome, un corpo di un progetto collegato, di una copia posizionata o di un componente spostato. Non applica ancora il posizionamento del componente (#6707).
- unità del documento `mm`, `cm`, `m`, `in` o `ft` (in ciascuna il modello ha le sue dimensioni reali);
- una cache valida in cui i digest SHA-256 del documento e del payload corrispondono;
- un layout di contenitore/cache supportato e la codifica dei corpi `SCBREP05`.

I layout di cache attuali sono `solidcraft-model-cache/8` e `solidcraft-model-cache/10`, con produttore `solidcraft-truck-adapter/4`. Un salvataggio di una versione più recente di SolidCraft può essere incompatibile anche se la sua estensione è `.sc`. Leggere il messaggio di rifiuto; non aggirare il rifiuto e non rinominare l'estensione.

Se l'importazione nativa viene rifiutata, usare in **SolidCraft** `export` con `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Poi usare quel percorso STEP per l'importazione e il collegamento in CamCraft descritti più avanti. Quando il progetto ha altri corpi, esportare solo il pezzo previsto; usare il filtro di esportazione `bodies` di SolidCraft con i nomi effettivi dei corpi. STEP è un passaggio di geometria, non un trasferimento parametrico o della cronologia tra applicazioni. Una copia STEP di un progetto con componenti (un progetto collegato, una copia posizionata o un componente spostato) è un file STEP di complesso. CamCraft lo rifiuta, indicandolo per nome, quando il complesso sposta, ruota o ripete un pezzo, perché non applica ancora i posizionamenti del complesso (#6707).

### 2. Importare e ispezionare il collegamento in CamCraft

Inviare queste chiamate a **CamCraft**. Quando richiesto, consentire nella finestra la lettura esattamente di quel file:

| Strumento | Argomenti |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

L'importazione da un file collega già il modello. In `get_job`, ispezionare `models[].source`: registra `path` e `sha256`. Confermare le quote e l'orientamento nella finestra. Un nome già usato da un modello aggiorna quel modello, quindi non riutilizzare `Plate` per un pezzo non correlato.

Per collegare esplicitamente un modello esistente, usare in **CamCraft** `set_model_link` con `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. In questo modo viene registrato il digest attuale del file; il file **non** viene importato. Per sincronizzare una geometria diversa prima di impostare un collegamento, usare `import_model`. Per interrompere il monitoraggio, usare `{"model":"Plate","path":null}` con lo stesso strumento. `set_model_link` si trova nel registro assemblato da `tools.rs::all()`. `LinkWatch` è un servizio interno della finestra, non uno strumento MCP da chiamare.

### 3. Creare la lavorazione con punta da trapano in CamCraft

Questo esempio parte da un pezzo grezzo già dimensionato secondo il parallelepipedo esterno della lamiera grossa. Non esegue la fresatura a spianare del grezzo e non ne fresa l'esterno. Ispezionare e approvare prima manualmente la selezione della macchina di esempio. È un modello software, non una definizione confermata della macchina fisica.

| Strumento | Argomenti |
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

Confermare che `DR-0600` sia una punta da trapano da 6 mm nel catalogo installato. Prima della generazione, controllare la sua lunghezza utile, il portautensile, gli avanzamenti, il numero di giri del mandrino, le coordinate dei fori, le profondità, lo sfondamento, il grezzo e il sistema di coordinate pezzo. Qui il sistema di coordinate pezzo è nell'angolo superiore della lamiera grossa. `detect_holes` compila una lavorazione Drill, Bore o Thread esistente; il suo argomento è il `name` della lavorazione, non il modello. Controllare che abbia trovato esattamente il foro previsto. Non continuare se l'elenco dei fori è vuoto o inatteso.

Per un pezzo con tasche, invece, in **CamCraft** `detect_pockets` con `{"model":"Plate"}` elenca le tasche e le scanalature riconosciute senza creare una lavorazione. Dopo l'ispezione, chiamarlo passando l'`index` della feature restituito come `create`, un `tool` compatibile del documento e un `name` per la lavorazione. Per esempio, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` è valido solo dopo che quell'utensile è stato aggiunto e la feature 0 è stata confermata. La lamiera grossa con foro passante non richiede una lavorazione di tasca. Il riconoscimento usa la geometria; non garantisce che ogni feature CAD corrisponda a una lavorazione CAM.

### 4. Generare, verificare e salvare in CamCraft

| Strumento | Argomenti |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Leggere tutte le note di generazione e tutti i risultati della verifica. `verify` riporta `ok`, `held_by`, i risultati per lavorazione e un `gate` a livello di programma. Uno scambio MCP riuscito non equivale a una verifica superata. Fermarsi in caso di rifiuto, percorso utensile non aggiornato, avviso bloccante o gate non superato. Correggere la causa e verificare di nuovo; non rimuovere un controllo di sicurezza per ottenere il superamento. Quando richiesto, approvare la scrittura del progetto. Tenere il progetto `.cc` salvato separato dal file CAD.

## Modificare il file CAD senza cambiare il programma in modo silenzioso

Salvare in SolidCraft una modifica intenzionale della geometria nello stesso percorso `.sc`. Per l'alternativa STEP, esportare di nuovo lo STEP nello stesso percorso STEP collegato; il solo salvataggio del file `.sc` non modifica quel file STEP.

Mentre il progetto di CamCraft è aperto nella finestra desktop, `LinkWatch` controlla i file collegati circa una volta al secondo. Controlla il digest dopo una variazione della dimensione o dell'ora di modifica. Un nuovo SHA-256 mette in coda una nuova importazione con lo stesso nome di modello tramite `UpdateModel`. Le lavorazioni interessate diventano **Stale**; si aggiorna anche il grezzo ricavato da quel modello. Nulla viene rigenerato o passato al post automaticamente. Se la sorgente manca o è illeggibile, il vecchio modello resta al suo posto e il problema viene segnalato. Prima di procedere, attendere il termine dell'importazione e ispezionare lo stato del modello e delle lavorazioni con `get_job`.

Dopo la modifica di un foro, ricontrollare le selezioni delle feature ed eseguire di nuovo `detect_holes`. Per la modifica di una tasca, ispezionare di nuovo `detect_pockets` e riesaminare la geometria e le profondità della relativa lavorazione. Poi generare e verificare di nuovo in modo esplicito. CamCraft headless non ha il monitoraggio automatico: ripetere manualmente `import_model` con lo stesso nome di modello. I percorsi assoluti evitano ambiguità; i collegamenti relativi nella finestra vengono risolti rispetto alla cartella del progetto salvato.

## Le selezioni delle facce seguono i nomi di SolidCraft

Un progetto SolidCraft `.sc` (formato 10 della cache del modello) conserva il nome SolidCraft di ogni faccia insieme alle faccette del modello. Un file in formato 10 i cui nomi non corrispondono alle faccette viene importato come in precedenza, con una nota.

Quando il modello viene reimportato, la selezione di una faccia o di una patch in una lavorazione segue la propria faccia in base al nome SolidCraft. Una selezione segue la faccia solo quando i nomi non lasciano dubbi: esattamente una nuova faccia dello stesso tipo ha gli stessi nomi. Questo inseguimento fa parte del passo di annullamento dell'aggiornamento.

Una lavorazione con una selezione che ha seguito la faccia riceve una riga di revisione. La riga di revisione blocca il post finché non si contrassegna la lavorazione come revisionata. Ogni selezione che non può seguire la faccia è indicata per nome nel messaggio di reimportazione e nella chiave `picks` del risultato di `import_model`. Selezionare di nuovo quelle facce. Il file di progetto salva il record delle facce di origine del modello nella chiave facoltativa `source_faces`.

## Annullamento, approvazione e confini della riservatezza

- **Due cronologie di annullamento:** `undo {}` di CamCraft modifica solo la cronologia di CamCraft. `undo {}` di SolidCraft modifica solo la cronologia di SolidCraft. Una conversazione non è una transazione distribuita. **Undo Turn** della AI Chat di CamCraft non annulla le modifiche apportate in SolidCraft da un client esterno. Esaminare entrambe le applicazioni prima di annullare; una persona può aver apportato modifiche tra una chiamata dell'agente e l'altra.
- **I file sono separati:** l'annullamento di un'importazione non annulla un salvataggio di SolidCraft. Dopo un annullamento, il monitoraggio della finestra non riapplica subito lo stesso digest del file; un'altra modifica del file può avviare un'altra importazione. Salvare esplicitamente la geometria CAD ripristinata, se questo è lo stato condiviso desiderato.
- **Conferma manuale:** mantenere attivi i meccanismi di approvazione del client esterno. Richiedere una conferma esplicita per `post`, `load_machine` e `edit_machine`, con gli argomenti esatti visibili. Il filtro di approvazione della finestra aperta di CamCraft non approva mai automaticamente queste chiamate. Anche le modifiche ai file e ai limiti possono richiedere conferma. Quando una chiamata soggetta ad approvazione viene eseguita sulla finestra aperta, CamCraft apre una finestra di dialogo `"Approve <tool>?"` nella finestra di CamCraft e rifiuta la chiamata finché non la si approva lì; dopodiché il client deve inviare di nuovo la stessa chiamata con gli stessi argomenti (se è aperta un'altra finestra di dialogo di CamCraft, chiuderla prima e riprovare). Un server headless non fornisce questa interfaccia di approvazione a finestra; non presumere che la fornisca. Questa procedura guidata non effettua alcuna chiamata `post`. Prima di qualsiasi post successivo, una persona deve confermare la macchina, il controllo numerico, il post, il bloccaggio del pezzo, gli utensili, gli offset e il percorso di uscita. La verifica software non può certificare una macchina.
- **Riservatezza nel cloud:** una connessione MCP locale non rende locale l'agente esterno. Gli argomenti e le risposte degli strumenti possono inviare parametri CAD, nomi, quote, percorsi dei file e schermate al fornitore del suo modello. Ottenere un'autorizzazione esplicita per questi dati prima di usare un modello cloud. In caso contrario, usare un agente e un modello realmente locali/offline. Controllare le impostazioni di rete, di registrazione dei log e di conservazione dei dati di quel client. Tenere i file di scambio CAD sul disco locale; non incollarne i byte grezzi nella conversazione.
- **Nessun filtro di riservatezza ereditato:** l'impostazione `ai_offline_only` interna di CamCraft, gli interruttori per selezione/schermate e i limiti sulle risposte del fornitore non controllano un client esterno. Non presumere che il client rimuova i blocchi immagine o che applichi una politica cloud proposta per ogni singolo server. Disattivare nel client esterno gli strumenti che restituiscono immagini, a meno che non siano approvati. Esaminare anche le chiamate in sola lettura: la lettura di un progetto può divulgarlo anche quando nessun file viene modificato.

## Fonti e approfondimenti

Contratti di CamCraft verificati al commit `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registro e schemi degli strumenti](../../crates/app/src/mcp/tools.rs), il relativo [strumento di collegamento al modello](../../crates/app/src/mcp/model_link_tools.rs) e il [riferimento generato degli strumenti](../agents/mcp-tools.md).
- [Bridge CLI](../../crates/app/src/mcp/bridge.rs), [opzioni di avvio](start-options.md) e [filtro di approvazione in tempo reale](../../crates/app/src/mcp/live.rs).
- [Lettore nativo SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [restrizioni della cache](../../crates/kernel/src/solidcraft/cache.rs) e [monitoraggio dei collegamenti della finestra](../../crates/ui/src/model_link_watch.rs).

La documentazione MCP pubblica e il riferimento di modellazione di SolidCraft sono collegati più sopra al commit `69ac4646de58dc64befd804157e95120a1622803`. Leggerli per conoscere le modifiche della versione installata. Si tratta di riferimenti sulle interfacce, non di una prova che questa procedura guidata sia stata eseguita su entrambe le applicazioni.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
