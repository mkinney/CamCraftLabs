+++
title = "Riga di comando"
description = "Elaborare progetti e script senza una finestra, oppure inviare chiamate MCP a una finestra in esecuzione."
weight = 1
aliases = ["guide/cli/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

`camcraft-cli` viene normalmente eseguito in modalità headless: gli stessi comandi e lo stesso filtro del post della finestra, senza interfaccia utente. Con `--ui`, invece, comanda una finestra esistente. Compilalo come indicato in [Installazione](@/guide/getting-started/install.md) (una build di debug è `target/debug/camcraft-cli`; una build di release è `target/release/camcraft-cli`). Gli esempi di output headless riportati sotto sono stati eseguiti con la build 0.18.0 di questo repository, dalla radice del repository, e l'output è troncato dove indicato. Le righe di log (timestamp) sono abbreviate al solo messaggio.

<a id="open-a-file-in-the-window"></a>

## Aprire un file nella finestra

Usa l'eseguibile desktop `camcraft-ui` per aprire un file dalla riga di comando. Questo avvia una nuova finestra; è una cosa distinta dalla connessione `--ui` a una finestra esistente descritta più avanti.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

La finestra accetta `.stl`, `.obj`, `.step`, `.stp`, i progetti di design Solidcraft nativi `.sc` e `.solidcraft`, e i progetti (`.cc`, o un file `.camproj` meno recente). Un modello passa attraverso il normale comando di importazione; un progetto passa attraverso il normale comando di apertura. Il valore di un'opzione non viene trattato come percorso di file.

Più di un file, un'estensione sconosciuta o un percorso che non è un file vengono rifiutati, e un messaggio (`open refused: ...`) ne indica il nome. La finestra si avvia comunque con un progetto vuoto. Questo non inoltra file a una finestra già in esecuzione. Su macOS, passare il percorso al binario funziona; gli eventi file di `open -a` non sono supportati da questa gestione degli argomenti di avvio.

`camcraft-ui --read-only job.cc` apre il progetto in sola lettura. Usalo per un esempio fornito, un lavoro rilasciato o una copia di riferimento in una cartella condivisa. Puoi apportare modifiche. Save non sovrascrive il file aperto: apre Save As. Scegli un percorso diverso per scrivere la tua copia e continuare a modificarla. La scelta del file aperto in Save As viene rifiutata. La barra del titolo riporta **(read-only)** finché non salvi in un file diverso. Un file di modello viene importato come di consueto, perché un'importazione crea un nuovo progetto. Un agente ottiene lo stesso risultato con lo strumento MCP `open_project` e `read_only: true`.

## Comandare una finestra in esecuzione

Per prima cosa avviare CamCraft. La modalità `--ui` invia gli stessi [strumenti MCP](@/guide/automate/mcp.md) a quella finestra. Ogni chiamata agisce sul documento e sulla cronologia di annullamento propri della finestra: le modifiche compaiono lì e **Ctrl+Z** le annulla. Non ripiega mai su un documento headless separato.

Usare queste forme di comando (non è output acquisito):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` elenca gli ID di processo, le versioni e i percorsi dei progetti aperti, ricavati dai file di rilevamento. Una finestra andata in crash può lasciare un file obsoleto. Se le finestre sono più di una, sceglierne una con `--window` e il suo ID di processo o il percorso del progetto aperto. `call` accetta il nome di uno strumento MCP e un oggetto JSON facoltativo. Stampa la risposta dello strumento. `mcp` collega la sessione MCP stdio di un agente alla finestra; non avvia un altro documento. `script` e `process` non accettano `--ui`.

- Nessuna finestra in esecuzione (o solo file di collegamento obsoleti o non verificati): codice di uscita 3, senza che venga eseguito nulla.
- Più finestre senza una selezione, o argomenti non validi: codice di uscita 2.
- Una chiamata a uno strumento rifiutata: codice di uscita 1.
- Una finestra occupata con un altro comando: codice di uscita 4. Il collegamento serve un solo client alla volta. Finché un comando attivo (come un lungo `generate`) o una sessione `--ui mcp` aperta tiene occupato il collegamento, una seconda connessione `call` o `mcp` attende fino a 5 secondi l'handshake, stampa `is busy with another call (nothing ran)` con l'ID di processo e il progetto della finestra (oppure `an unsaved document`) ed esce con il codice 4. Attendere la fine della chiamata attiva e riprovare, invece di riavviare la finestra o eliminare i file di collegamento.
- Una chiamata riuscita: codice di uscita 0.

Il rilevamento usa la cartella di collegamento locale dell'utente corrente. Non condividere i suoi file: contengono il token di connessione. `CAMCRAFT_UI_LINK_DIR` sostituisce quella cartella. Una finestra avviata con `CAMCRAFT_UI_LINK=off` non ha alcun collegamento.

## Guida e versione

Usare `camcraft-cli help` per l'elenco dei comandi, oppure aggiungere `--help` a un comando per leggerne le opzioni senza eseguirlo. `camcraft-cli --ui --help` descrive la modalità della finestra attiva. La precedente acquisizione headless riportata sotto mostra la schermata di utilizzo della versione 0.18.0, non l'elenco completo dei comandi attuali.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Generare e postprocessare un progetto

`process` carica un progetto (`.cc`, o un `.camproj` di versione precedente), ne genera i percorsi dell'utensile, esegue gli stessi controlli di Post e, con `-o`, scrive il programma NC. Con `-o`, `--post-option <key=value>` sostituisce un'opzione dello script del postprocessore; ripeterlo per altre opzioni.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Senza `-o` si limita a generare e verificare, senza scrivere nulla (anche qui codice di uscita 0).

Scegliere il postprocessore con `--cps`: un nome integrato (con distinzione tra maiuscole e minuscole, come elencato nell'errore riportato sotto) o il percorso di un file `.cps`.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Esportare un job di simulazione

Un job di simulazione è ciò che serve a una simulazione per un piazzamento: il pezzo, il grezzo, il bloccaggio del pezzo, gli utensili e il percorso dell'utensile pianificato di ogni lavorazione. È una directory `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` indica il nome del piazzamento ed è necessario quando il progetto ne ha più di uno. La directory deve essere nuova o vuota. I percorsi dell'utensile devono essere generati e aggiornati: `sim-job` non li genera. Codice di uscita: 0 scritto, 1 rifiutato, 2 errore di utilizzo.

| File | Contenuto |
|---|---|
| `setup.json` | il manifest, l'origine dello spostamento origine e, per un parallelepipedo o un cilindro, il grezzo analitico |
| `tools.json` | gli utensili delle lavorazioni: tipo, parte tagliente, gambo e portautensile, e l'angolo di punta incluso di una punta da trapano (`tip_angle_deg`) |
| `part.stl` | il pezzo, orientato come lo tiene il piazzamento |
| `stock.stl` | il grezzo, quando non è un parallelepipedo allineato agli assi né un cilindro verticale |
| `workholding/NN.stl` | i dispositivi portapezzo del piazzamento e la tavola della macchina |
| `plan/NN.cl` | la traiettoria del centro fresa di ogni lavorazione, nell'ordine del programma |

Tutte le lunghezze sono in millimetri nel sistema di riferimento del piazzamento, comprese le quote Z dei percorsi pianificati. Una coordinata di programma è una coordinata del piazzamento meno l'origine dello spostamento origine.

`sim-job` non scrive nulla e indica il motivo quando il job non può dichiarare il vero: un percorso dell'utensile obsoleto o mancante, nessun grezzo o pezzo, grezzo lasciato da un piazzamento precedente, un utensile diverso da una fresa a candela, sferica o torica o da una punta da trapano appuntita (una punta da trapano per centrinatura, una punta da trapano a fondo piatto, un maschio per filettare e gli altri utensili per fori vengono rifiutati), una lavorazione di tornitura, su lamiera, a filo, inclinata o con asse rotativo, una serie postprocessata, oppure uno spostamento origine ruotato o ribaltato. Un job dichiara geometria e traiettorie. Non è una prova che il programma sia privo di collisioni.

<a id="run-a-script"></a>

## Eseguire uno script

`script` esegue un job JavaScript (un file `.js` o `.camscript`) tramite i verbi `cam` (i cui tipi sono definiti in `assets/scripts/cam.d.ts`; un esempio eseguibile è `assets/scripts/example-batch.js`). Ogni modifica passa attraverso gli stessi comandi annullabili della finestra. `cam.log` scrive nel log, e la risposta dell'ultimo verbo dello script viene stampata come JSON su stdout.

Importare un modello e una libreria utensili (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` stampa ogni argomento su una riga separata.) `importTools` accetta la modalità `"add"`, `"update"` o `"replace"`, `holders` facoltativo, `format` facoltativo (`"auto"`, `"camtools"`, `"pathpilot"` o `"hurco"`) e `units` facoltativo (`"mm"` o `"inch"`). Anche `exportTools` accetta `format` e `units` facoltativi (oppure riconosce i file PathPilot `.csv` e Hurco `.TCM` dall'estensione del percorso del file). Un'esportazione Hurco `.TCM` rifiuta un utensile il cui portautensile non dichiara la lunghezza di calibro (esportare un utensile di questo tipo in `.camtools`). Leggere [Utensili e librerie utensili](@/guide/set-up/tools.md) prima di sostituire una libreria. Quella pagina spiega i formati supportati, i numeri utensile e i casi di rifiuto dell'importazione. Esportare una copia prima di una sostituzione quando è necessario conservare la libreria attuale.

Generare e postprocessare un progetto (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` senza percorso salva sopra il file aperto da `cam.load`. Rifiuta, indicando il nome del file, quando quel file su disco è cambiato dopo il caricamento o l'ultimo salvataggio. Per esempio, lo ha scritto una seconda finestra di CamCraft, un `git pull` o un collega in una cartella condivisa. Salvare in un percorso diverso, oppure sostituire il file con `cam.save(null, { overwrite: true })`.

## Codici di uscita

| Codice | Significato | Osservato |
|---|---|---|
| 0 | riuscito: l'esecuzione è terminata e, per `process`, la verifica è stata superata | tutte le esecuzioni riportate sopra |
| 1 | rifiutato o fallito: un postprocessamento rifiutato, un file mancante, un nome di postprocessore sconosciuto, un errore dello script | sotto |
| 2 | errore di utilizzo: nessun comando o comando sconosciuto, un argomento mancante, un file di script illeggibile, oppure `--ui` con più finestre e senza `--window` | sotto |
| 3 | solo `--ui`: nessuna finestra in esecuzione ha risposto (o i file di collegamento sono obsoleti o non verificati); non è stato eseguito nulla | modalità finestra attiva |
| 4 | solo `--ui`: la finestra è occupata con un'altra chiamata; non è stato eseguito nulla | modalità finestra attiva |

I rifiuti vengono stampati su stderr e un post rifiutato non scrive alcun file. Quando il gate del programma o un avviso rifiuta il post, su stdout viene scritta anche una riga JSON: `reason` (il testo su stderr) e `findings`. Ogni risultato ha `op`, `move`, `kind`, `message` e `blocks_post`, come li fornisce il comando `verify`; un problema del gate ha anche `gate_kind`. `kind` è `null` per un testo dello script del post. Un rifiuto composto solo da un testo, come quelli riportati sotto, non stampa alcun JSON.

Con `-o`, la risposta JSON di `process` contiene `post_findings`: gli avvisi del post che è stato scritto, che non bloccano nulla. In uno script di job, `cam.post` li restituisce come `findings`, e anche l'errore di un `cam.post` rifiutato contiene `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

La riga sull'argomento di `script` riportata sopra mostra il testo attuale.

In uno script di shell, controllare il codice, non il testo: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Installare la skill per l'agente

`camcraft-cli --skill <folder|claude|copilot> install` scrive una skill per agenti IA che insegna questa riga di comando: le modalità, i codici di uscita, gli esempi e il testo completo della guida. `folder` scrive `SKILL.md` nella cartella indicata da `--dir`; `claude` scrive `.claude/skills/camcraft-cli/SKILL.md` nella cartella corrente, o nella cartella home con `--user`; `copilot` scrive un file `.github/instructions/camcraft-cli.instructions.md`. `--force` sostituisce un file di skill già presente.

L'installazione rifiuta un collegamento simbolico quando la cartella indicata è essa stessa un collegamento o quando se ne trova uno in qualsiasi punto al di sotto di essa, compresi un collegamento interrotto e una giunzione di Windows, anche con `--force`. La diagnostica riporta il percorso del collegamento. Un collegamento simbolico al di sopra della cartella indicata è consentito, come `/tmp` su macOS. `--force` sostituisce comunque un file normale.

## Controllare un programma postprocessato con camcraft-sim

`camcraft-sim` è un programma autonomo. `camcraft-sim check` rilegge un file G-code generato dal postprocessore e lo valuta rispetto al grezzo, agli utensili, al file macchina e ai dispositivi portapezzo, senza una finestra. Il suo codice di uscita è 0 quando tutti i controlli sono stati eseguiti e superati (per questo serve `--start`), 1 per input non valido, 2 quando un controllo è fallito (ogni segnalazione indica la sua riga NC) e 3 quando un controllo non è stato valutato.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` e ogni `--fixture` accettano un parallelepipedo `x0,y0,z0,x1,y1,z1` in mm, nel sistema di riferimento del primo spostamento origine del programma. `--tools` associa a ogni numero utensile il suo diametro in mm, con parole facoltative: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` e `holder=<diameter>x<length>`, per esempio `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Il controllo del mandrino segnala come fallito ogni movimento di avanzamento, arco o ciclo che taglia il grezzo mentre il mandrino è fermo (nessun `M3` o `M4` dopo l'inizio, dopo un `M5` o dopo un cambio utensile); con `--dialect haas`, un ciclo di maschiatura `G84` con una velocità maggiore di zero avvia esso stesso il mandrino, quindi durante i suoi movimenti il mandrino ruota, e dopo il ciclo il mandrino è di nuovo fermo (un `G84` senza parola `S` o con `S0`, e un `G74`, contano comunque come tagli a mandrino fermo); `probe` contrassegna un tastatore a contatto, che non asporta grezzo, ed esenta quell'utensile. Un movimento a mandrino fermo che passa entro circa due celle del grezzo dal materiale, senza un taglio che la griglia del grezzo possa mostrare, viene indicato come non valutato. `--wcs G54=x,y,z` fornisce la posizione macchina di uno spostamento origine, una per ogni spostamento origine da G54 a G59. Un controllo che richiede la posizione macchina di uno spostamento origine non fornito da alcun `--wcs` viene indicato come non valutato. La posizione è il punto in cui si trova il naso del mandrino quando è allo zero dello spostamento origine: il controllo aggiunge l'intera lunghezza di ciascun utensile (gola, gambo e portautensile). Un utensile senza `flute=` o senza `holder=` viene indicato come non valutato sul modello della macchina e, rispetto al finecorsa Z, dove la sua punta non oltrepassa il finecorsa superiore. In un file macchina senza modello URDF, ogni riga in cui G28, G30 o G53 indica una Z viene indicata come non valutata: il file non fornisce il finecorsa della slitta Z. `--cell <mm>` imposta la cella della griglia del grezzo; in sua assenza la cella è ricavata dall'utensile più piccolo. `--passive-m 10,11` (o `M10,M11`) indica i codici M della macchina che non muovono alcun asse, come quelli di una brida o di una porta: ciascuno viene mantenuto e non muove nulla. Un codice che il lettore conosce già (da M0 a M9, M30, M88, M89) e M98 o M99 vengono rifiutati.

**Penetrazioni dritte.** Il controllo `entry` legge ogni avanzamento dritto verso il basso nel grezzo. Fallisce, indicando la riga NC, quando l'utensile non ha un tagliente al centro o quando il foro è più profondo del tratto tagliente. Dichiarare l'utensile con `center-cut` o `no-center-cut` e con `flute=` in `--tools`, per esempio `T1=10:flute=20:no-center-cut`; un utensile `ball` non richiede alcuna parola. Una penetrazione di un utensile che non le dichiara viene indicata come non valutata. Lo stesso vale per una penetrazione su un fondo sottile, un bordo o una parete che la griglia del grezzo non può distinguere dal vuoto, quando l'utensile non potrebbe eseguirla; un valore di `--cell` più piccolo permette una lettura più precisa. Non viene valutata nemmeno una penetrazione con l'asse A indexato, o dopo un taglio eseguito con l'asse A indexato.

Un avanzamento verso il basso che non è dritto viene letto in un solo caso: è più ripido di 30 gradi rispetto all'orizzontale e il suo utensile dichiara `no-center-cut` oppure nessuna delle due parole. Per un utensile di questo tipo non è una rampa, e non è una penetrazione dritta. Dove entra nel materiale, o vi passa troppo vicino perché la griglia del grezzo possa distinguerlo, viene indicato come non valutato, con la riga NC. Una rampa di pochi gradi e un'elica G2 o G3 non vengono lette, e la riga PASS del controllo lo dice.

Il controllo deve conoscere la posizione da cui parte un avanzamento lungo Z: X, Y e Z. Non conosce nessuna delle tre prima del primo movimento senza `--start`, e dopo un movimento G28, G30 o G53 in uno spostamento origine senza `--wcs`. Un asse è di nuovo noto dopo una riga G0 o G1 in G90 che lo indica, e la posizione è nota quando lo sono tutti e tre. Un avanzamento lungo Z eseguito prima di allora viene indicato come non valutato, con la riga NC; fornire `--wcs` e `--start`, oppure indicare X, Y e Z in movimenti in rapido prima della penetrazione. Anche un tastatore a contatto (`probe`) che avanza in linea retta nel materiale viene indicato come non valutato, e non richiede alcuna parola `center-cut` o `flute=`.

### Controllo rispetto a un sim job

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Con `--job` il grezzo, gli utensili, i dispositivi portapezzo e lo spostamento origine provengono dal sim job di un piazzamento, quindi `--stock`, `--tools` e `--fixture` vengono rifiutati. `--job` accetta anche direttamente il progetto `.cc` o `.camproj`, con `--setup` quando il progetto ha più piazzamenti: il `camcraft-cli` che si trova nella stessa cartella di `camcraft-sim` scrive il job in una cartella temporanea, che viene rimossa.

Il controllo rifiuta un programma che usa uno spostamento origine diverso da quello del job, oppure `G10`, `G52` o `G92`. Non valuta ciò che il job non dichiara in modo esatto, e lo segnala: un grezzo fornito come mesh, un utensile senza un portautensile completo e un job senza dispositivi portapezzo o con un elenco di dispositivi portapezzo non completo (una tavola della macchina senza modello di dispositivo portapezzo costituisce un elenco di questo tipo). Un dispositivo portapezzo la cui mesh non è chiusa viene valutato come il suo riquadro di ingombro.

Una punta da trapano taglia con il cono della sua punta, in ogni incremento di foratura del suo ciclo fisso. Un movimento in rapido che sale in verticale considera la punta da trapano con quel cono, quindi l'uscita da un foro è libera. Ogni altro movimento in rapido considera il diametro pieno della punta da trapano fino alla sua estremità, perciò può segnalare materiale che il cono della punta non toccherebbe, per esempio un rapido che ridiscende in un foro già forato. Un mandrino fermo che si limita a toccare un foro già forato non viene valutato. Un utensile per il quale `tools.json` non dichiara il tipo viene valutato come una fresa a candela, sferica o torica, e una nota lo indica.

Il controllo `entry` viene eseguito anche su un job. Una punta da trapano del job taglia al centro. Il job non lo dichiara per un utensile di altro tipo, quindi la sua penetrazione dritta nel materiale viene indicata come non valutata.

Un esito positivo del controllo **non** dice che il programma corrisponda ai percorsi dell'utensile pianificati del job, né che risparmi il pezzo: nessuna delle due cose viene confrontata.

La precedente simulazione headless del grezzo a partire da un CLFile è ora `camcraft-sim cl`. `camcraft-sim cl --help` e `camcraft-sim check --help` stampano le opzioni di ciascuno.

**Dialetti.** `--dialect` è uno tra `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` o `carvera`, oppure `--post` lo ricava da un postprocessore. Sono state aggiunte queste regole di lettura:

- Una `P` su `G84` è il tempo di sosta sul fondo del foro maschiato nel dialetto FANUC (nei millisecondi della sua unità P del ciclo), nel dialetto Tormach e nel dialetto LinuxCNC (in secondi). Il tempo di sosta resta attivo per tutta la serie di fori, come quello degli altri cicli, e il movimento di maschiatura non cambia. Tutti gli altri dialetti rifiutano ancora `P` su `G84` indicando la riga. Il nome `linuxcnc` prima corrispondeva al semplice lettore `rs274`. Quindi il dialetto LinuxCNC legge il ciclo di maschiatura scritto da `linuxcnc.cps` e il dialetto Tormach rilegge l'output di maschiatura di `tormach.cps`.
- `G97` viene letto nei dialetti LinuxCNC, Tormach e FANUC, dove `S` resta in rpm, ed è rifiutato negli altri con un messaggio che ne indica il nome. `G92.1` viene letto nei dialetti RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG e Carvera ed è rifiutato nei dialetti FANUC e Haas. Il lettore verifica `G92.1` rispetto alle altre parole del gruppo 0 e un blocco con due parole di modo mandrino. `G96`, `G92`, `G92.2` e `G92.3` sono rifiutati con un messaggio che ne indica il nome. Su Carvera, le parole di asse in un blocco di reset non provocano alcun movimento, e un blocco di reset con un codice di movimento esplicito è rifiutato. Il preambolo scritto dal post LinuxCNC viene quindi riletto per intero.

**Un asse A indicizzato.** `--indexed-a +X` (o `-X` per il verso invertito) dichiara che la macchina ha un asse A attorno a X passante per Y0 Z0 dell'origine pezzo, come fanno le lavorazioni a 4 assi di CamCraft. Una parola A da sola in un blocco (G0, G1 o nessun codice di movimento) ruota il pezzo e non sposta il punto utensile; G91 somma il valore all'indice. Un nuovo indice inizia una nuova sezione. `--stock` definisce il grezzo ad A0. I movimenti di taglio a un indice A diverso da 0 sono valutati sul grezzo e sulla legge del portautensile nel sistema di riferimento del pezzo (una segnalazione riporta, per esempio, "part frame, A90" (sistema di riferimento del pezzo)), e sulla corsa di X, Y e Z in base alle rispettive parole del programma. I dispositivi portapezzo e il modello della macchina non sono valutati su questi movimenti, e una sezione indicizzata la cui origine pezzo differisce in Y o Z da quella del grezzo è segnalata come non valutata nel controllo del grezzo. Sono rifiutati, con l'indicazione della riga: un blocco che ha una parola A insieme a X, Y o Z, a una parola di arco, a un cambio utensile oppure a una parola di piano, di unità o di compensazione del raggio utensile; un arco o un ciclo fisso a un indice diverso da 0; qualsiasi parola B o C.

**Un modello macchina URDF.** `--machine <file.mch>` legge il file macchina. Quando quel file dichiara `kinematics.default.urdf`, il modello della macchina viene costruito dal file URDF, letto dalla cartella del file `.mch`, e le sue mesh dalla cartella del file URDF. Il caricatore accetta link di tipo box, cilindro, sfera e mesh STL o OBJ, converte i metri in mm e i radianti in gradi e posiziona il modello in base alla lettera dell'asse. Un file URDF o una mesh mancante, illeggibile o non valida provoca il rifiuto con codice di uscita 1, senza mai ripiegare sul modello generato; un `.mch` senza `urdf` mantiene il modello generato. Il controllo di collisione delle parti della macchina opera sui corpi URDF e valuta ogni movimento come volume spazzato, e una segnalazione indica il primo punto di contatto. `travel` del file macchina resta il limite di programma. Un movimento oltre un arresto di un giunto URDF fallisce, con l'indicazione della riga, come limite meccanico, e nessun valore viene forzato entro il limite. Un limite URDF in disaccordo con il file macchina genera una nota.

## Server per agenti

`camcraft-cli mcp` avvia su stdio un server Model Context Protocol per un agente di IA; `--connect <host:port>` fa da ponte verso una finestra in esecuzione avviata con `--mcp-port`. Gli esempi precedenti non lo riguardano.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
