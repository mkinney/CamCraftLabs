+++
title = "Primo avvio"
description = "La finestra, la barra multifunzione e un primo percorso dell'utensile."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## Prima prova nel browser

Quando la versione pubblicata di questo sito include una versione per browser, [CamCraft nel browser](@/app.md) la apre senza nulla da installare (serve un browser con WebGL2: una versione attuale di Chrome, Firefox, Edge o Safari), così è possibile esplorare la finestra descritta di seguito; se non la include, quella pagina lo dice, e la pagina iniziale indica quale dei due casi è. La versione per browser apre un modello o un progetto con il selettore di file del browser. Save e Save As scaricano il progetto. Post scarica il programma quando Output è impostato su un unico programma combinato; un file per ogni lavorazione viene rifiutato. Anche il foglio di piazzamento, la lista utensili, l'STL del grezzo lavorato e l'esportazione della libreria utensili vengono scaricati come file. I comandi sui file che richiedono una cartella o un selettore che il browser non ha ancora (file recenti, file dei temi, file dei dispositivi portapezzo e la libreria dei dispositivi portapezzo, e alcune esportazioni come il file di ispezione Agie, il DXF del profilo e i file dei portautensile) sono in grigio, oppure vengono rifiutati con il motivo nella riga di stato. Per il lavoro vero e proprio, installare una [versione desktop](@/guide/getting-started/install.md).

## La finestra

Le scorciatoie in questa pagina sono indicate con Ctrl. Su macOS, premere Cmd al suo posto (Cmd+N, Cmd+O e così via): lì CamCraft le associa al tasto Command.

- **La barra dell'applicazione** è la striscia scura in cima. A sinistra ha il nome CamCraft e i menu **File**, **Edit**, **View**, **Operations**, **Window** e **Help**; poi le azioni rapide **Save**, **Undo** e **Redo**, il pulsante **Home** (la pagina iniziale, vedere sotto) e una scheda per il documento aperto con un pulsante di chiusura. A destra si trovano **Donate**, **Feedback**, **Help** e **Settings**. Ogni menu è costruito dalla stessa tabella dei comandi della barra multifunzione, quindi un comando si trova in un solo menu, e una riga che apre una finestra di dialogo termina con "…". **Operations** elenca Setups, Stock e Origin, un sottomenu per ogni sezione di lavorazioni, Generate, e Simulate, Paths e Deviate. **View** ha il sottomenu **Panels** (mostrare o nascondere i riquadri browser, properties, machines e AI Chat, configurazioni dei pannelli, ripristino del layout) e il sottomenu **Theme** (i temi, **Browse…** e le modalità per la visione dei colori). Quando la finestra è troppo stretta, i menu che non ci stanno si spostano dietro un menu **More**.
- **La barra multifunzione** è un riquadro sotto la barra dell'applicazione. Le sue schede seguono l'ordine del lavoro: **Setup**, una scheda per ogni sezione di lavorazioni che la macchina può eseguire, **Simulate** e **Post**. Una macchina per fresatura ha Setup, 2D, 3D, Drill, Multi-axis, Simulate e Post; un tornio ha Setup, Drill, Turn, Simulate e Post. L'apertura di una lavorazione seleziona la scheda della sua sezione. Ogni gruppo ha il nome sotto i suoi pulsanti (nella scheda Setup: File, Setup, Edit e View; in una scheda di sezione: Create, Toolpath, Inspect e Output; in Simulate: Playback, Stock e View; in Post: Output e File). Fare clic sul nome di un gruppo per aprire un menu con tutti i comandi del gruppo. In una finestra alta almeno 800 punti i pulsanti hanno le etichette; in una finestra più bassa la riga mostra solo le icone, e il suggerimento di ogni pulsante ne indica il comando. In una finestra stretta i pulsanti diventano più stretti, poi un gruppo si comprime in un solo pulsante e infine nel menu **»** alla fine della riga; nessun comando viene eliminato. I tasti Left e Right passano da una scheda all'altra.
  - **Setup:** il gruppo File contiene {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importare un modello, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (un progetto, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) e **Save As** (Ctrl+Shift+S). Il gruppo Setup (piazzamento) contiene {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (l'origine pezzo) e {{ <icon name="tools" /> }} **Tools**. Il gruppo Edit contiene **Undo** (Ctrl+Z) e **Redo** (Ctrl+Y). Il gruppo View (vista) contiene **Panels** e **Theme**. **Panels** mostra o nasconde Browser, Properties, Machines e AI Chat. **Panel setups...** salva le disposizioni dei pannelli; **Reset layout** ripristina il layout predefinito.
  - **La modalità macchina** (Milling, cioè fresatura; Turning, cioè tornitura; Mill-turning, cioè fresatura e tornitura) è un unico pulsante a sinistra della riga delle schede. Fare clic sul pulsante, poi su una riga, per cambiare l'area di lavoro.
  - **Le schede delle lavorazioni** dipendono dalla modalità macchina. La modalità Milling (fresatura) ha **2D**, **3D**, **Drill** e **Multi-axis**; un tornio ha **Turn**. Il gruppo Create elenca le lavorazioni. Fare clic con il pulsante destro su una lavorazione per fissarla (fino a quattro elementi fissati). Il gruppo Toolpath (percorso dell'utensile) contiene {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) e **Delete**. Inspect contiene {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) e {{ <icon name="act-frame-all" /> }} **Frame** (F). Output contiene **Post** (Ctrl+P).
  - La scheda di una sezione mostra le sue lavorazioni in una riga. Se la scheda è troppo stretta, le ultime si raccolgono dietro una voce **More** che le elenca tutte. Una lavorazione disattivata (in grigio) ne indica il motivo nel suo suggerimento.
  - **Simulate:** riprodurre il percorso dell'utensile con **Simulate**, confrontare il grezzo lavorato con **Deviate**, mostrare **Paths** oppure usare **Frame** per inquadrare la scena.
  - **Post:** {{ <icon name="act-post" /> }} **Post** scrive il programma; **Save** e **Save As** salvano il progetto.
  - **Search commands** è il campo all'estremità destra della riga delle schede. Premere **S** (quando la tastiera non è attiva in nessun campo di testo) o fare clic sul campo, digitare una parte di un nome, di una scheda, di un gruppo o di un percorso di menu, quindi premere Invio o fare clic su una riga per eseguire il comando, in qualunque scheda si trovi. Un comando che al momento non può essere eseguito è elencato in grigio.
  - **Fold** comprime la barra multifunzione alla sola riga delle schede, così la vista guadagna lo spazio della riga dei comandi; **Open** la ripristina. CamCraft mantiene questa scelta per l'avvio successivo.
- **Il browser** elenca il contenuto del documento: modelli {{ <icon name="tree-part" /> }}, piazzamenti {{ <icon name="tree-setup" /> }} con il relativo grezzo {{ <icon name="tree-stock" /> }}, macchina {{ <icon name="tree-machine" /> }}, post processor {{ <icon name="act-post" /> }}, dispositivi portapezzo {{ <icon name="tree-fixture" /> }} e utensili {{ <icon name="tools" /> }}, e le lavorazioni {{ <icon name="tree-op-group" /> }}.
  - Ogni riga di lavorazione ha una parola di stato: **current**, **never** (non ancora generata), **stale**, **review**, **refused** (il post processor la rifiuta) o **blocked**. Una riga senza segnalazioni o con un avviso mostra la sua parola alla fine della riga; una riga stale o review, o una con avvisi, porta anche un simbolo di avviso. Una riga refused o blocked, o una la cui generazione non è riuscita, porta un simbolo di errore e, al posto della parola, un pulsante "Show ... in Issues" (con il nome della lavorazione). Il pulsante apre la scheda Issues in corrispondenza della sua riga, dove è indicato il motivo. Il testo visualizzato al passaggio del puntatore inizia con la parola di stato e il tipo di lavorazione e contiene gli avvisi della riga.
  - Le righe si comprimono con le rispettive frecce, e l'occhio su una riga la nasconde o la mostra. Il pulsante di opzione sulla riga di un piazzamento lo rende il piazzamento attivo. Trascinare una lavorazione per cambiare l'ordine nel programma: il rilascio sul 30 percento superiore di una riga la colloca prima di quella riga, il rilascio sul resto la colloca dopo.
  - La tastiera funziona nell'albero: i tasti freccia scorrono le righe, le frecce sinistra e destra comprimono ed espandono, Invio apre una riga come un clic e F2 rinomina un gruppo di modelli.
  - Gli utensili del documento sono quelli della finestra **Tool library**, che si raggiunge dalla cella Tools della barra multifunzione o dal menu View (vista) di questo Browser: la finestra elenca tutti gli utensili e permette di aprirli, modificarli ed eliminarli. Sotto un piazzamento, **Tools in this setup** elenca gli utensili usati dalle lavorazioni del piazzamento, con i relativi numeri utensile.
  - La riga Machine riporta **not set** con un simbolo di avviso quando il piazzamento non ha una macchina; un clic apre la pagina della macchina.
  - Finché il programma non ha lavorazioni, un suggerimento in fondo al browser riporta "Setup first: machine, stock and work zero, then the operations in program order." (Prima il piazzamento: macchina, grezzo e punto zero pezzo, poi le lavorazioni nell'ordine del programma.)
  - Lo stesso stato, il numero di avvisi e il numero di rifiuti del post processor compaiono nella fascia Properties, nelle pillole, nella riga del browser e nella riga di stato. Una lavorazione rifiutata dal post processor non riporta mai "OK" o "up to date".
- **Il pannello delle proprietà** mostra la pagina dell'elemento selezionato. Per un utensile, mostra le impostazioni di quell'utensile; la libreria utensili si sfoglia nella finestra separata **Tool library** (vedere [Utensili](@/guide/set-up/tools.md)).
- **La finestra grafica** mostra il modello, il grezzo, i percorsi dell'utensile e la simulazione. Occupa lo spazio lasciato libero dalle schede del browser e delle proprietà, ed è disegnata sotto di esse. Non ha una barra delle schede.
- **I messaggi** compaiono come piccole notifiche in basso a destra nella finestra grafica. Un messaggio ordinario scompare dopo alcuni secondi; un rifiuto o un avviso resta finché non viene chiuso. Un post rifiutato e un'importazione non riuscita restano anche nella scheda **Issues**.
- **La striscia di stato** in basso mostra tre riquadri a destra: le **unità**, l'**origine pezzo** usata dal post processor del piazzamento (per esempio G54, oppure `preset 1` con un post processor Heidenhain) e il **post processor**. Passare il puntatore su un riquadro per leggere che cos'è. La striscia non mostra il numero delle lavorazioni. **Regenerate all stale** viene eseguito in background con una scheda di avanzamento e **Cancel**, e la finestra resta utilizzabile.

### Schede, compressione e pillole

Il browser, il pannello delle proprietà e gli altri pannelli sono schede con angoli arrotondati, un piccolo spazio tra loro e un'ombra leggera. L'area di lavoro si basa sul sistema di gestione dei pannelli di SolidCraft: è possibile aprire, chiudere, comprimere, ridimensionare, impilare e rendere mobile una scheda, e salvare il layout come disposizione dei pannelli (**View > Panels**). Le disposizioni dei pannelli salvate da una build precedente vengono convertite al caricamento. Una disposizione che non può essere convertita viene rifiutata, indicandone il nome, e rimane il layout predefinito; il caricamento non riscrive mai il file salvato, quindi una build precedente può ancora leggerlo.

Una scheda laterale compressa resta al suo posto sotto forma di striscia di intestazione: la maniglia di trascinamento, il titolo con il suo stato in forma di testo e una freccia di espansione, in cima alla sua colonna e con la larghezza della scheda aperta. Il resto della colonna passa alla vista. Un clic sulla freccia riapre la scheda nella stessa posizione e con le stesse dimensioni. Un clic o un trascinamento su una striscia compressa non seleziona e non fa orbitare la vista. La compressione è uno stato della vista: non è un comando e non aggiunge nulla a Undo.

### Nella finestra grafica

- **La pillola Display** in basso al centro è la barra degli strumenti della finestra grafica. Contiene **Display** e, per impostazione predefinita, i comandi di vista: le viste frontale, dall'alto, destra e isometrica, orbita, panoramica, zoom e adatta tutto. I percorsi dell'utensile e il selettore del wireframe non sono sulla barra predefinita. Mostrare i percorsi dell'utensile con **Paths** nel gruppo Inspect della barra multifunzione e scegliere l'aspetto wireframe nel menu Display, sotto **Display mode**. È possibile rimettere entrambi i pulsanti sulla barra. Fare clic con il pulsante destro sulla barra degli strumenti, o aprire **Settings > Viewport toolbar**, per aggiungere un pulsante (altre viste, proiezione, percorsi dell'utensile, wireframe, Generate, Simulate, Post), rimuoverne uno, spostarne uno a sinistra o a destra, o ripristinare i pulsanti predefiniti. La barra contiene fino a 12 pulsanti. La scelta viene conservata per l'utente, non nel progetto. Gli altri strumenti (Move, Rotate, selezione attraverso, Orbit, Pan, Zoom, assi globali, proiezione) sono nel menu Display, nel gruppo **Tools** in cima al menu. In una vista stretta la pillola si riduce al solo pulsante Display, e il suo menu elenca come righe i pulsanti della barra degli strumenti. Resta visibile fino a una vista larga 128 punti e alta 260 punti; al di sotto, la vista non mostra né la pillola né la bussola della vista.
- **Measure features** (una riga del gruppo **Look at** nel menu Display, il tasto **I** o **Measure** in Search commands) apre il pannello **Measure**. La riga è spuntata mentre lo strumento è attivo; sceglierla o premere di nuovo **I** per chiudere lo strumento. Fare clic su una faccia, uno spigolo o un punto di un pezzo, di un dispositivo portapezzo o del grezzo: una selezione ne legge l'elemento geometrico (altezza, area e normale di una faccia, diametro e profondità di un foro, lunghezza di uno spigolo, X Y Z di un punto), e una seconda selezione aggiunge dX, dY, dZ, la distanza in linea retta e, per due facce piane parallele, la distanza tra di esse. Le letture sono nel sistema di coordinate pezzo (WCS) del piazzamento attivo (predefinito) o in World, e indicano quanto è precisa la mesh del modello. La misurazione non modifica nulla e non aggiunge alcun passo di annullamento. Tramite MCP, `measure` fornisce le stesse letture.
- **La riga dei suggerimenti** sotto la pillola indica il dispositivo di input attivo. A riposo elenca le azioni del mouse. Con un gesto su touchscreen mostra il tocco, l'orbita con un dito, la panoramica con due dita e lo zoom con pizzico. Con un gesto su touchpad di precisione mostra la panoramica e lo zoom con pizzico. La riga indica anche la modalità della telecamera durante un trascinamento.
- **La legenda delle altezze** in alto a sinistra elenca le altezze della lavorazione aperta, ciascuna con il proprio colore e valore. Un'altezza Z appare nella vista come un piano. In una lavorazione con asse rotativo, un'altezza che è un raggio appare come un cilindro trasparente attorno all'asse di rotazione, e il suo valore inizia con "R".
- **La legenda Move types** in alto a sinistra elenca i tipi di movimento dei percorsi dell'utensile mostrati nella vista (Feed: avanzamento, Plunge: penetrazione, Rapid: rapido), ciascuno con il colore della sua traiettoria. Compare quando le traiettorie sono visibili e nella scheda Simulate. Lascia il posto alla legenda delle altezze mentre è aperto il gruppo Heights di una lavorazione, così i due riquadri non compaiono mai insieme.
- **Le frecce di direzione** su una traiettoria sono piccole frecce piene in un secondo colore (verde acqua sulla finestra grafica scura). La loro dimensione resta all'incirca la stessa a ogni livello di zoom, e una traiettoria lunga ha una sola freccia per un lungo tratto in avanzamento.
- **La bussola di vista** in alto a destra nella vista ha sei punte di assi. Fare clic su una punta per guardare lungo quell'asse; fare di nuovo clic per guardare dal lato opposto. **Home** inquadra l'intera scena, e trascinando sulla bussola si ruota la vista attorno al modello. La vista isometrica è il pulsante **Iso** della barra degli strumenti. Una didascalia sotto la bussola indica lo spostamento origine attivo e la vista.
- **La vista predefinita** guarda dal lato operatore, da davanti e dall'alto (+X, -Y, +Z).
- La **WCS page** indica, nel testo al passaggio del mouse di un pulsante di quarto di giro disattivato, perché è disattivato. Le righe Flip X, Flip Y e Flip Z hanno l'aspetto di pulsanti.

### Aspetto e contrasto

L'interfaccia usa la tavolozza di SolidCraft, i caratteri IBM Plex e la sua regola di contrasto: nei temi integrati il testo principale ha un rapporto di almeno 4.5:1 e le etichette secondarie di almeno 3:1. La scheda della lavorazione aperta e i pulsanti primari abilitati usano un riempimento di accento più scuro affinché le loro etichette rispettino questa regola. La pillola **Donate** è un semplice controllo della barra dell'applicazione, nella tonalità della barra stessa, così che **Generate** resti l'unica azione primaria. Avvisi, errori e operazioni riuscite mantengono i propri colori. Finestre, finestre di dialogo e menu hanno un bordo sottilissimo, angoli più arrotondati e un'ombra, e i controlli dei moduli (caselle di controllo, pulsanti, elenchi a discesa, campi numerici) sono quelli del kit; un campo numerico che si lascia senza digitare mantiene il suo valore esatto.

Passare il mouse su un pulsante della barra multifunzione per leggere che cosa fa. Una lavorazione disattivata ne indica il motivo nel suggerimento, per esempio "No tool yet - add one (Setup > Tools)" (ancora nessun utensile: aggiungerne uno) o "No stock yet - set up stock first (Setup > Stock)" (ancora nessun grezzo: definire prima il grezzo).

Tutte le scorciatoie da tastiera e i gesti del mouse, per Windows, Linux e macOS, si trovano nella pagina [Tastiera e mouse](@/guide/getting-started/keyboard-and-mouse.md).

### La pagina iniziale

Quando si avvia CamCraft senza indicare un file, viene riaperto il progetto che era aperto all'ultima chiusura regolare, se **Reopen the last project at start** è attivo (Settings > Appearance). Altrimenti viene mostrata la pagina iniziale al posto dei riquadri. La pagina elenca i progetti recenti, a partire dal più nuovo. Fare clic su un progetto per aprirlo. Un file di progetto che non si trova più al suo posto è disattivato e contrassegnato con **(missing)**; passarvi sopra il mouse per vedere dove si trovava. La pagina ha anche **Open project…**, **New project** e **Back to the project**.

Il pulsante **Home** sulla barra dell'applicazione mostra di nuovo la pagina in qualsiasi momento. Premerlo di nuovo, o scegliere **Back to the project**, per tornare al documento. La pagina si chiude da sola quando il documento cambia, per esempio quando si apre un progetto. Aprendo un progetto dalla pagina, viene prima chiesta conferma se ci sono modifiche non salvate, come per qualsiasi apertura di un progetto. La barra multifunzione mostra il numero di versione quando c'è spazio.

### Aprire un progetto di esempio

Un pacchetto di rilascio include progetti di esempio in una cartella `examples` accanto al programma. Scegliere {{ <icon name="file-import" /> }} **Open** nel gruppo File della scheda **Setup**, poi **Open example**, e selezionare un progetto. L'elenco mostra i file di progetto (`.cc` e `.camproj`) presenti in quella cartella, in ordine di nome. Se la cartella non ne contiene nessuno, la voce riporta **No example projects**. La voce non è presente quando la cartella manca e nella versione per browser. L'apertura di un esempio chiede prima conferma se ci sono modifiche non salvate, come per qualsiasi apertura di un progetto.

### Aprire un file dalla riga di comando

L'eseguibile desktop accetta un solo file sulla riga di comando:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Un file di modello viene importato; un file di progetto viene aperto. Il percorso del file può essere accompagnato da opzioni. Un file illeggibile, un'estensione sconosciuta o più percorsi di file producono un messaggio di stato `open refused` e lasciano un progetto vuoto. Vedere [Riga di comando](@/guide/automate/cli.md#open-a-file-in-the-window) per le estensioni supportate e per la differenza rispetto allo strumento headless. L'apertura headless di un progetto il cui file di modello collegato è cambiato dall'ultimo salvataggio apre comunque il progetto: il file modificato viene importato di nuovo e l'apertura non è considerata fallita.

### Che cosa si vede dopo aver aperto un documento

All'apertura di un documento la telecamera inquadra il pezzo e il grezzo aperti, così la rotazione della vista avviene attorno al pezzo e non attorno al punto di mira della vista precedente. Premere F per inquadrare di nuovo in qualsiasi momento. Su un tornio, la finestra grafica dispone l'asse del mandrino da sinistra a destra con la slitta trasversale verso l'alto (un tornio-fresa, cioè un tornio con utensili motorizzati, mantiene la vista di fresatura). Questo cambia solo la vista, non lo spostamento origine né il programma generato dal post-processore.

### Avvisi di aggiornamento

L'app desktop controlla GitHub Releases all'avvio, al massimo una volta ogni 24 ore. Quando trova una versione più recente, nella barra multifunzione compare **Update available: vX.Y.Z**. Selezionarlo per aprire le note di rilascio nel browser. Per disattivare i controlli all'avvio, deselezionare **Check for updates** in **Settings**.

### Informazioni

**Settings** ha una sezione **Informazioni**: che cos'è CamCraft, i collegamenti al manutentore e al repository, **Version**, **Build time** e **Source commit** della build, i collegamenti alle note di terze parti e alla licenza di CamCraft, e un elenco **Contributors** di login pubblici di GitHub. L'elenco è memorizzato nella build ed è visibile offline; una build che ne è priva lo segnala. I bot, il manutentore e i login presenti nell'elenco di esclusione non sono elencati. CamCraft è indipendente da Autodesk, proprietaria del marchio HSMWorks.

### Temi e lettori di schermo

La barra multifunzione, le didascalie dei suoi gruppi, le schede delle lavorazioni e l'albero del browser prendono dimensioni e colori dal tema, così testo e simboli si leggono chiaramente sia in Horizon Day sia in Teal Night. Le righe del browser, i relativi interruttori a forma di occhio e le righe dei menu contestuali hanno etichette di accessibilità, così un lettore di schermo o un test automatico può identificarli per nome.

L'elenco dei temi nella pagina **Appearance** di **Settings** riporta per primi **Dark** e **Light**, poi i temi integrati nello stile di SolidCraft, come Nord, Gruvbox, Tokyo Night e SolidCraft 95. Gli elenchi brevi dei temi (**View > Theme** e il pulsante del tema nella barra multifunzione) terminano con **More themes…**, che apre quella pagina. Un tema cambia finestre, menu e pannelli; la vista 3D mantiene lo sfondo di Dark o Light, così percorsi dell'utensile, movimenti e avvisi si leggono allo stesso modo in ogni tema. **Browse…** carica un file di tema nel formato proprio di CamCraft o nel formato dei temi di SolidCraft. Un tema che la modalità di visione dei colori attiva non può leggere viene rifiutato al momento della scelta, con un messaggio che ne indica il nome ("theme not selected: ..."), e non cambia nulla.

### Spessore delle linee e anti-aliasing

Aprire **Settings** sulla barra dell'applicazione, poi selezionare **Graphics** per impostare il modo in cui disegna la finestra grafica:

- **Line width** (1, 1.5, 2 o 3 pt; 1.5 è il valore predefinito) imposta lo spessore di percorsi dell'utensile, piani di altezza, contorni e assi. Queste linee hanno sempre bordi uniformi, senza scalettature.
- **Anti-aliasing** (Off, 2x o 4x; 4x è il valore predefinito) rende uniformi, senza scalettature, i bordi dei modelli e del grezzo sullo schermo. 4x usa la maggior quantità di memoria grafica; ridurlo su un chip grafico integrato lento. Un valore che il dispositivo grafico non offre viene mostrato, ma non può essere scelto.

Entrambe le scelte vengono conservate per l'avvio successivo.

La finestra **Settings** ha a sinistra un elenco di pagine e un campo di ricerca che trova un'impostazione in tutte le pagine. Una scelta è visibile subito, ma viene scritta solo quando si fa clic su **Apply** o **OK**. **Cancel**, o Esc, annulla tutte le modifiche. **Restore page defaults** riporta la pagina aperta ai valori predefiniti. Le impostazioni non fanno parte della cronologia di annullamento.

## Il riquadro Issues

La **Issues card** è la finestra di informazioni ed errori sotto la vista. È un riquadro dell'host dei pannelli come gli altri, quindi si può agganciare, ripiegare e rendere mobile. Un nuovo layout si avvia con il riquadro chiuso, e un riquadro chiuso appare come una pillola. La sua riga di schede ha tre schede: **Issues**, con il numero di problemi aperti; **Jobs**, con il numero di generazioni in esecuzione e in attesa; e **Checks**. Il riquadro si apre su Issues.

### Issues

La scheda Issues ha una riga per ogni problema aperto. Ogni riga è un riquadro di segnalazione: il titolo è la causa in una frase, il sottotitolo è la parola che ne indica il livello (failed, stale, review o note) e c'è un solo pulsante di correzione. Espandere una riga per vederne i dettagli; **Copy details** copia l'intera causa, e la causa è riportata anche nel testo al passaggio del mouse sulla riga. Il pulsante **Report** del riquadro apre la finestra per segnalare un problema. Il suo pulsante **Delete** non elimina nulla: un problema scompare quando ne viene corretta la causa, e la riga di stato lo dice. Le righe fallite vengono per prime, e il numero sulla scheda conta tutte le righe.

| La causa | Il pulsante | Che cosa fa |
|---|---|---|
| L'utensile non è adatto alla lavorazione | **Choose tool** | Apre la pagina della lavorazione alla riga Tool (utensile) |
| Il post-processore rifiuta la lavorazione | **Show warnings** | Apre la pagina della lavorazione |
| L'ultima generazione della lavorazione non è riuscita (uno stato Failed memorizzato, vedere [Leggere un rifiuto](@/guide/reference/refusals.md)) | **Regenerate** | Genera di nuovo la lavorazione, come fa il suo pulsante Generate |
| È aperta una finestra **Post refused** | **Show refusal** | Porta quella finestra in primo piano |
| Il percorso dell'utensile non è aggiornato | **Regenerate** | Genera di nuovo la lavorazione, come fa il suo pulsante Generate |
| La lavorazione ha avvisi da leggere | **Show warnings** | Apre la pagina della lavorazione |
| La lavorazione ha solo note sull'inserimento dell'utensile nel materiale | **Show warnings** | Apre la pagina della lavorazione |
| Un piazzamento non ha una macchina | **Choose machine** | Apre la pagina Machine di quel piazzamento |

Una lavorazione che non è mai stata generata non ha una riga; il browser la mostra come **never**. Le righe leggono lo stesso stato della lavorazione del browser, della fascia Properties e della riga di stato, quindi i quattro non sono mai in disaccordo. Il riquadro è l'unico punto che indica il motivo di un errore: una generazione non riuscita apre il riquadro sulla sua riga, e la fascia e la riga del browser rimandano a essa. Una riga di rifiuto rimane dopo la modifica del documento, e aggiunge "The document has changed since." (il documento è stato modificato da allora). La riga scompare quando un post va a buon fine, quando si chiude la finestra **Post refused**, oppure quando si apre o si avvia un altro documento.

### Jobs

La scheda Jobs ha una riga per la generazione in corso: la lavorazione, il tempo di esecuzione, il punto a cui è arrivata (una percentuale, oppure una fase quando il generatore non fornisce un totale), una barra e **Cancel**. Anche ogni job in attesa ha una riga con **Cancel**. Il pulsante Cancel di una riga ferma solo quel job, e la coda prosegue; **Cancel generation** nella sovrimpressione della vista ferma comunque il job in esecuzione ed elimina la coda. Sotto di essi la scheda elenca le lavorazioni non riuscite e rifiutate (ognuna riporta "see Issues", cioè vedere Issues), un errore che nessuno stato di lavorazione registra, con la sua causa completa, e le ultime conclusioni di generazioni completate e annullate. L'etichetta della scheda conta separatamente le non riuscite e le rifiutate, per esempio "Jobs 0 · 1 failed". Un post in esecuzione occupa la prima riga.

### Checks

La scheda Checks ha tre righe: **Collision**, **Machine travel** e **Fixture**. Ognuna riporta passed (superato), failed (non superato) o did not run (non eseguito). Un controllo è superato solo quando ogni lavorazione ha un percorso dell'utensile aggiornato e non è stato trovato nulla; altrimenti non è stato eseguito, e indica quante. Senza una macchina, i controlli della corsa e del dispositivo portapezzo non sono stati eseguiti. La riga Fixture conta i suoi corpi. Se non trova alcuna collisione e salta un corpo, mostra **partly checked** e "Not checked: ghost (no geometry to read)." (non controllato: nessuna geometria da leggere). Un controllo non superato compare nell'etichetta della scheda ("Checks · 1 failed"). Il blocco al post si applica comunque.

### La pillola Issues

Ripiegando o chiudendo il riquadro, questo diventa la **Issues pill** in basso a sinistra nella vista. La pillola riporta "Issues" e poi un glifo e i conteggi in forma di testo, per esempio "1 failed · 1 note". Una finestra **Post refused** aperta viene conteggiata a parte come "refused", quindi il conteggio "failed" è uguale alle lavorazioni non riuscite e rifiutate nella pillola del browser. Un clic sulla pillola riapre il riquadro. Il pulsante di chiusura della pillola non la cancella ("Issues cannot be cleared", cioè i problemi non si possono cancellare): i problemi scompaiono quando le loro cause vengono risolte.

<a id="a-first-toolpath"></a>

## Il primo percorso dell'utensile

1. **Importare un modello.** Fare clic su {{ <icon name="folder-open" /> }} **Model** e scegliere un file STL, OBJ o STEP. Se una mesh importata presenta lacune nella superficie, la pagina del modello offre **Repair mesh**, che esegue la saldatura dei vertici, chiude le lacune e riporta che cosa ha modificato. I gusci STL e OBJ chiusi con orientamento delle facce verso l'interno vengono rivolti verso l'esterno all'importazione, in modo che i relativi controlli sul solido usino l'esterno del pezzo. Un guscio chiuso STEP la cui mesh risulta con pareti mancanti può essere caricato come **Incomplete** per la visualizzazione e il piazzamento. La sua pagina indica la lacuna; ogni lavorazione su di esso viene rifiutata al post. Riesportare un modello integro o importare un STL; aumentare il limite di faccette non ripara le pareti mancanti.
2. **Definire il grezzo.** Fare clic su {{ <icon name="tree-stock" /> }} **Stock**. Il grezzo è un parallelepipedo, un cilindro o una copia di un modello.
3. **Posizionare l'origine pezzo.** Fare clic su {{ <icon name="tree-wcs" /> }} **Origin** per impostare il sistema di coordinate pezzo (WCS) in cui è scritto il programma.
4. **Aggiungere un utensile.** Fare clic su {{ <icon name="tools" /> }} **Tools**, poi su **New tool…**. Compilare il tipo e le dimensioni dell'utensile, quindi scegliere **Add tool**. Vedere [Utensili e librerie utensili](@/guide/set-up/tools.md) per i portautensili, i numeri utensile e l'importazione e l'esportazione delle librerie `.camtools`.
5. **Aggiungere una lavorazione.** Sceglierne una da un gruppo di lavorazioni, per esempio {{ <icon name="op-face" /> }} **Face** nella scheda **2D**. La sua pagina si apre con le schede: Geometry (geometria), Heights (altezze), Passes (passate), Lead in / Lead out (avvicinamento / allontanamento), Feeds (avanzamenti) (e Machine (macchina) per alcuni tipi). Ogni tipo mostra solo le schede per le quali ha impostazioni.
6. **Generare.** Fare clic su {{ <icon name="act-generate" /> }} **Generate** in fondo alla pagina. **Apply** conferma le impostazioni modificate senza generare; **Clear toolpath** rimuove la traiettoria ma mantiene la lavorazione.
7. **Controllare il risultato.** Usare {{ <icon name="act-simulate" /> }} **Simulate** per eseguire il programma sul grezzo, e {{ <icon name="tree-stock" /> }} **Deviate** per confrontare il grezzo lavorato con il modello.
8. {{ <icon name="device-floppy" /> }} **Save** per salvare il progetto (`.cc`) e {{ <icon name="act-post" /> }} per [eseguirne il post](@/guide/check-and-post/posting.md).

Altre attività: [Flussi di lavoro comuni](@/guide/getting-started/workflows.md).

Primi pezzi completi, ciascuno su una macchina: [Il primo pezzo su router](@/guide/getting-started/first-router-part.md) (un lavoro su router con materiali in pannelli) e [Il primo pezzo a 4 assi](@/guide/getting-started/first-4axis-part.md) (lavorazione indicizzata 3+1 su un Tormach 770MX con un microARC 4). Sulla stessa macchina, [Il primo programma continuo a 4 assi](@/guide/getting-started/first-continuous-4axis-part.md) genera con il post ed esegue con un taglio a vuoto un programma che ruota A durante i movimenti in avanzamento.

## Annullamento

Ogni modifica al documento è un comando, quindi Ctrl+Z e Ctrl+Y (Cmd+Z e Cmd+Y su macOS) scorrono tra importazioni, grezzo, utensili, impostazioni delle lavorazioni e piazzamenti. I cambi di tema, lo spostamento della vista, il passaggio del puntatore e la posizione di riproduzione della simulazione non fanno parte della cronologia.

Prima di importare un modello, leggere [Unità e coordinate](@/guide/reference/units-and-coordinates.md): un file STL o OBJ non ha un'unità di misura, ed è facile non accorgersi di un errore di 25.4 volte.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
