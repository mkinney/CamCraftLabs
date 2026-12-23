+++
title = "Risoluzione dei problemi"
description = "Trovare il messaggio visualizzato, scoprire che cosa significa e come risolvere il problema."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Questa pagina è organizzata in base a ciò che si vede. Trovare il messaggio (o il suo inizio; le parti tra parentesi angolari vengono sostituite con la lavorazione, l'utensile o i numeri del caso), leggere che cosa significa, quindi seguire la soluzione. Per le regole alla base dei rifiuti, vedere [Come leggere un rifiuto](@/guide/reference/refusals.md).

## L'app non apre una finestra

### `no GPU adapter could render to this window`

**Significato.** CamCraft disegna con la scheda grafica, e nessuno degli adattatori provati è riuscito a presentare l'immagine nella finestra. Il messaggio prosegue elencando che cosa è stato provato e che cosa è stato saltato.

**Cause.** Un driver grafico vecchio o mancante; un desktop remoto o una macchina virtuale senza GPU; un driver che funziona con un solo backend grafico.

**Soluzione.**
1. Aggiornare il driver grafico e riavviare l'app.
2. Scegliere un backend: avviare CamCraft con `--gpu-backend dx12`, `metal`, `vulkan` o `gl`, oppure impostare la variabile d'ambiente `CAMCRAFT_GPU_BACKEND` su uno di essi. L'opzione da riga di comando ha la precedenza sulla variabile.
3. Se la scheda è quella sbagliata, indicare quella desiderata con `--gpu <part of its name>` (o `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Significato.** Il backend richiesto non è uno dei quattro. CamCraft lo rifiuta indicandone il nome, invece di sceglierne un altro senza avvisare.

**Soluzione.** Correggere l'ortografia in `--gpu-backend` o `CAMCRAFT_GPU_BACKEND`. Un'opzione senza valore (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) viene rifiutata allo stesso modo: assegnarle un valore.

## Il desktop si blocca o si riavvia all'apertura di CamCraft (Linux, due GPU)

**Significato.** È presente più di una scheda grafica e CamCraft ha disegnato la propria finestra su una scheda dedicata a cui non è collegato alcun monitor, mentre i monitor sono sull'altra scheda (spesso quella integrata nel processore). Alcuni desktop Wayland non riescono a prelevare l'immagine da una scheda che non pilota alcun monitor. Il problema è stato osservato con KDE Plasma 6.8 e una scheda Intel Arc su un computer desktop: il desktop registra nel log `Vulkan device lost` e può andare in crash, chiudendo tutte le finestre aperte. Altri programmi sulla stessa scheda provocano lo stesso effetto, per esempio `vkcube`, quindi la causa è il desktop insieme al driver grafico, non CamCraft.

Il log (`camcraft.log`) indica quale scheda è stata usata. Quando era disponibile una seconda scheda, contiene anche una riga che inizia con `gpu: drawing on the discrete`.

**Soluzione.** Scegliere la scheda a cui sono collegati i monitor:
1. Avviare CamCraft con `--gpu <part of its name>`, per esempio `--gpu "UHD Graphics 630"`, oppure impostare `CAMCRAFT_GPU` sullo stesso testo. I nomi si trovano nelle righe `gpu: seen` del log.
2. Oppure eseguirlo tramite X11 invece di Wayland, mantenendo così la scheda dedicata: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## Il calcolo su GPU ripiega sulla CPU

Il log può riportare `uncaptured GPU error` o `GPU compute device lost`. Il dispositivo di calcolo condiviso rimane quindi disabilitato per il resto del processo. CamCraft conserva il motivo del primo errore, lo registra una sola volta e usa l'elaborazione su CPU per i successivi calcoli di taglio del grezzo. Non tenta ripetutamente di ricreare il dispositivo di calcolo che ha dato errore.

Per avviare con il calcolo disabilitato, impostare `CAMCRAFT_GPU_COMPUTE=off` prima di avviare CamCraft. Questo non seleziona l'adattatore che disegna la finestra. Il ripiego del calcolo sulla CPU non risolve tutti i guasti del driver grafico: se la finestra non riesce a essere visualizzata, seguire i passaggi per la risoluzione dei problemi della finestra riportati sopra. Il ripiego sulla CPU non aggira la verifica e non garantisce la sicurezza della macchina.

## Post-elaborazione

Tutti questi messaggi compaiono nella finestra **Post refused**; nel file non è stato scritto nulla.

### `no operations to post`

**Significato.** Il documento non contiene alcuna lavorazione da scrivere.

**Soluzione.** Aggiungere una lavorazione, quindi generarla ed eseguire di nuovo il post.

### `no operations to post: every operation is suppressed`

**Significato.** Le lavorazioni ci sono, ma sono tutte disattivate, quindi il programma risulterebbe vuoto.

**Soluzione.** Annullare la soppressione delle lavorazioni che devono far parte del programma.

### `<operation>: no toolpath yet - generate it first`

**Significato.** La lavorazione non è mai stata generata, quindi non c'è nulla su cui eseguire il post.

**Soluzione.** Selezionare la lavorazione e fare clic su **Generate**, quindi eseguire di nuovo il post.

### `<operation>: inputs moved since generation - regenerate before posting`

**Significato.** Il percorso dell'utensile della lavorazione non è aggiornato. Il modello, il grezzo, l'utensile, l'origine pezzo o le impostazioni proprie della lavorazione sono cambiati dopo la generazione. La pagina della lavorazione mostra lo stesso stato come `Stale`, con il relativo motivo.

**Soluzione.** Selezionare la lavorazione e fare clic su **Generate**. Per trovare tutte le lavorazioni non aggiornate, cercare `Stale` nelle pagine delle lavorazioni. Anche un utensile con lo stesso nome caricato da un file di libreria utensili rende non aggiornate le lavorazioni che lo usano: rigenerarle.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Significato.** L'utensile con cui è stata creata la lavorazione è stato eliminato, non è più un utensile oppure non può eseguire il taglio per questo tipo di lavorazione (il messaggio indica che cosa richiede la lavorazione). Rigenerare non servirebbe, quindi il post viene bloccato con un messaggio che indica per nome l'elemento in questione.

**Soluzione.** Aprire la lavorazione, scegliere un utensile adatto nella sua scheda Geometry (oppure aggiungere di nuovo l'utensile) e fare di nuovo clic su **Generate**.

### `<operation>: tool <n> is not in the library`

**Significato.** Il numero utensile della lavorazione non è presente nella libreria utensili del documento.

**Soluzione.** Aggiungere l'utensile, oppure sceglierne un altro per la lavorazione, quindi rigenerare.

### `post blocked - <operation>: <n> warning(s): ...`

**Significato.** I controlli propri della lavorazione hanno rilevato qualcosa di non sicuro nel suo percorso dell'utensile. I movimenti segnalati sono evidenziati nella vista. Le voci seguenti spiegano gli avvisi più comuni.

**Soluzione.** Leggere gli avvisi, correggere l'impostazione o la geometria indicata da ciascuno e rigenerare.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Significato.** La simulazione dell'intero programma ha rilevato materiale asportato dal pezzo, in un certo numero di celle della griglia, con la profondità peggiore e la sua posizione.

**Cause.** Un sovrametallo troppo piccolo o negativo; un utensile troppo grande per un angolo; grezzo o modello posizionati in modo errato l'uno rispetto all'altro; il percorso dell'utensile di una lavorazione precedente che esegue un taglio nella superficie finita.

**Soluzione.**
1. Eseguire **Simulate** e **Deviate** per vedere dove.
2. Correggere la lavorazione che esegue il taglio in quel punto (controllare il suo sovrametallo, l'utensile e le profondità) e rigenerarla.
3. Eseguire di nuovo il post.

### `stock sim did not judge this program: ...`

**Significato.** La simulazione del grezzo non ha potuto controllare il programma, quindi CamCraft non può affermare che sia sicuro. Quando nemmeno un altro controllo copre le lavorazioni, il post viene rifiutato anziché essere lasciato passare senza valutazione.

**Soluzione.** Leggere il motivo dopo i due punti. Le cause tipiche sono un grezzo mancante (vedere la voce `no stock yet` più avanti) o una lavorazione senza un risultato aggiornato: impostare il grezzo, rigenerare le lavorazioni indicate ed eseguire di nuovo il post.

### `<operation> carries no generator-time verify verdict`

**Significato.** Il percorso dell'utensile della lavorazione è stato generato senza il controllo di sicurezza che viene eseguito alla generazione, quindi nulla lo ha valutato.

**Soluzione.** Rigenerare la lavorazione.

## Le lavorazioni risultano non aggiornate dopo un aggiornamento del programma

Una nuova build può correggere un difetto in un generatore di percorsi. Quando tale correzione modifica il percorso dell'utensile, ogni percorso dell'utensile memorizzato che un progetto aveva salvato prima della correzione risulta una volta non aggiornato. Generare di nuovo quelle lavorazioni prima di eseguire il post. In questo modo un vecchio movimento errato non può mai finire nel post senza segnalazioni.

## Avvisi di verifica (collisioni)

Compaiono nella pagina della lavorazione e nella vista, e bloccano il post.

### `shank/holder at move <n> collides with the uncut stock` (oppure `... the part or an island`)

**Significato.** In quel movimento il gambo o il portautensile dell'utensile penetra nel materiale: l'utensile è troppo corto per la profondità, oppure il portautensile è troppo largo per lo spazio disponibile.

**Soluzione.** Usare un utensile più lungo o una maggiore sporgenza (**Tools**, portautensile e lunghezza dell'utensile), un portautensile più sottile o un passo di profondità minore, e rigenerare.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Significato.** Il portautensile si avvicina al pezzo o al grezzo non ancora tagliato a meno della distanza di sicurezza prevista per il portautensile.

**Soluzione.** Come sopra: maggiore sporgenza o un portautensile più piccolo.

Anche la simulazione NC di un programma esterno (un programma non generato da CamCraft) legge l'utensile così come è montato: la sua sporgenza, il collo disegnato e il corpo del portautensile, valutati rispetto al pezzo, non un semplice cilindro. Quindi un collare del portautensile che urta il pezzo in un programma di questo tipo viene segnalato come rilevamento relativo al corpo nella simulazione, e non passa sotto silenzio.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Significato.** Un movimento rapido attraverserebbe il grezzo invece di passarvi sopra. Il movimento è sotto il piano della distanza di sicurezza, oppure è su tale piano e il piano stesso si trova all'interno del grezzo. Nel secondo caso la lavorazione riporta anche la nota `Clearance in stock: ...` con le altezze.

**Soluzione.** Nella scheda Heights della lavorazione, alzare l'altezza della distanza di sicurezza fino alla faccia superiore del grezzo o più in alto, e rigenerare. La spianatura del grezzo in una lavorazione precedente non risolve il caso di un piano della distanza di sicurezza interno al grezzo: il primo movimento della lavorazione deve comunque superare il grezzo com'era all'inizio (vedere più avanti la voce sul primo movimento rapido).

La simulazione NC di un programma generato dal post o esterno esegue il taglio del grezzo nell'ordine del programma e valuta ogni movimento rapido rispetto al grezzo lasciato dai movimenti precedenti, quindi vi viene rilevato anche un rapido nel grezzo non ancora tagliato. Un rapido che il controllo non è riuscito a raggiungere entro il proprio budget riporta "rapid move <n> was not judged (station budget spent)" (movimento rapido non valutato: budget di stazioni esaurito). Questo non significa che il controllo sia superato.

### `tool meets the part on rapid move <n>`

**Significato.** L'utensile, il suo gambo o il suo portautensile tocca il pezzo finito durante un movimento veloce. Il movimento può essere una salita o una discesa, non solo uno spostamento trasversale. Non si tratta del messaggio sul grezzo riportato sopra: il piano della distanza di sicurezza può essere corretto. La diagnostica mostra i rapidi sul pezzo in un gruppo a sé, separati dai rapidi nel grezzo, ciascuno con il proprio numero di movimento. Il comando MCP `verify` riporta il tipo `rapid_in_part`. Questo rilevamento blocca il post.

**Soluzione.** Selezionare nella vista il movimento indicato. Allontanare dal pezzo l'inserimento o il collegamento, aumentare l'altezza di ritiro o della distanza di sicurezza, oppure usare un complesso utensile più corto o più sottile. Quindi rigenerare.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Significato.** Dopo un cambio utensile la macchina non sa dove si trovi l'utensile rispetto alla tavola. Prima sale o scende fino all'altezza della distanza di sicurezza, poi a tale altezza si sposta lateralmente fino al punto iniziale della lavorazione. Questo movimento può passare sopra qualsiasi parte del grezzo o qualsiasi dispositivo portapezzo. (Il post Haas sale invece all'altezza sicura della macchina, quando il file macchina la dichiara, e scende al punto iniziale della lavorazione. Il controllo è lo stesso.) Qui l'altezza della distanza di sicurezza `Z<h>` è inferiore alla sommità del grezzo o di un dispositivo portapezzo (`Z<t>`), quindi il movimento potrebbe urtarlo. Il controllo considera l'intero grezzo com'era all'inizio e tutti i dispositivi portapezzo del piazzamento, ovunque si trovino, perché il punto da cui arriva l'utensile non è noto. In una lavorazione inclinata (3+2) le altezze sono misurate lungo l'utensile inclinato, a partire dall'origine del piano inclinato.

**Soluzione.** Nella scheda Heights della lavorazione, alzare l'altezza della distanza di sicurezza sopra `Z<t>` e rigenerare. Questo vale anche per una lavorazione in una tasca in cui una lavorazione precedente ha già eseguito il taglio: la sua altezza della distanza di sicurezza deve comunque superare la sommità del grezzo com'era all'inizio e la sommità di ogni dispositivo portapezzo.

La postprocessazione e **Verify** ripetono questo controllo rispetto ai dispositivi portapezzo e al grezzo nello stato attuale, senza rigenerare. Un dispositivo portapezzo aggiunto o alzato dopo Generate viene rilevato alla postprocessazione, e un dispositivo portapezzo allontanato dal primo movimento non blocca più il post. Se questa nuova lettura non può terminare, o non può giudicare la tavola della macchina, restano validi gli esiti dell'ultimo Generate e la riga del post lo indica. La pagina della lavorazione mostra l'esito dell'ultimo Generate finché la lavorazione non viene generata di nuovo.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Significato.** Lo stesso controllo della voce precedente, su una lavorazione inclinata (3+2). Le quote sono misurate lungo l'utensile inclinato. `<h>` è la quota della distanza di sicurezza impostata dalla lavorazione e `<t>` è il vertice più alto del grezzo o di un dispositivo portapezzo, misurato allo stesso modo. Il vertice più alto si trova sul lato sollevato dall'inclinazione, quindi può essere più alto della parte superiore del grezzo quando il grezzo è diritto.

**Soluzione.** Alzare di almeno `<d>` mm la quota della distanza di sicurezza nella scheda Heights della lavorazione, quindi rigenerare.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Significato.** L'utensile, il portautensile o un movimento rapido urta una morsa da macchina utensile, una brida o un altro dispositivo portapezzo del piazzamento. Il controllo considera l'utensile come è montato: la sporgenza, il collo disegnato e il corpo del portautensile. La simulazione NC di un programma postprocessato giudica la stessa forma montata rispetto ai dispositivi portapezzo.

**Soluzione.** Spostare o ridimensionare il dispositivo portapezzo nella pagina Fixtures del piazzamento, oppure modificare la lavorazione in modo che ne resti lontana (un utensile più lungo, un avvicinamento diverso), quindi rigenerare.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Significato.** Il piazzamento ha un bloccaggio del pezzo e il controllo dei dispositivi portapezzo è stato eseguito senza la carcassa del mandrino, perché il file macchina non ne indica le dimensioni (oppure non è montata alcuna macchina: la riga riporta allora "no machine is mounted" (nessuna macchina montata)). Sono stati controllati l'utensile, il gambo e il portautensile. CamCraft non presume mai le dimensioni della carcassa. Sia il rapporto di verifica sia la simulazione NC riportano questa riga. È una riga "not judged" (non giudicato), non un esito positivo.

**Soluzione.** Indicare il diametro e la lunghezza del corpo del mandrino sulla testa della macchina (`body_diameter` e `body_length` nel file `.mch`), oppure montare una macchina che li indichi, quindi verificare di nuovo. Fino ad allora, controllare sulla macchina la distanza di sicurezza tra la carcassa del mandrino e il bloccaggio del pezzo.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Significato.** Il piazzamento ha un bloccaggio del pezzo e il file macchina indica solo il naso del mandrino (`body_nose_only: true`). Il controllo dei dispositivi portapezzo ha giudicato l'utensile, il gambo, il portautensile e il naso, ma non la testa del mandrino, più larga, sopra il naso. I file Tormach PCNC 770 e PCNC 1100 riportano questa riga: Tormach pubblica le dimensioni del naso, ma non la forma completa della testa. È una riga "not judged" (non giudicato), non un esito positivo.

**Soluzione.** Controllare sulla macchina la distanza di sicurezza tra la testa del mandrino e i bloccaggi del pezzo alti. Se si conosce la forma della testa, indicare nella propria copia del file macchina un corpo che la contenga e rimuovere `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Significato.** Il verificatore Envelope ha controllato, rispetto al solido del modello, la presenza di sovratagli nei movimenti di taglio rettilinei con fresa a candela piana o toroidale in posizione verticale (i movimenti ad arco o inclinati vengono per prudenza considerati sovratagli), ma non ha misurato il materiale residuo per queste frese. Lo misura per un 3D Finish Waterline alla profondità di passata dichiarata; in quel caso questo avviso compare ancora quando il modello ha più facce di quante il controllo ne campiona, oppure una faccia rivolta verso il basso all'interno dei livelli. MCP `verify` lo segnala come tipo `rest_unjudged`.

**Soluzione.** Poiché il materiale residuo non misurato non viene mai considerato pari a zero, questo avviso blocca il post. Usare una fresa sferica per le lavorazioni di finitura Envelope, oppure controllare la modalità della lavorazione e il tipo di utensile prima della postprocessazione.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Significato.** Un 3D Finish Waterline con una fresa a candela piana o toroidale lascia materiale che la fresa non può raggiungere: se posizionata in modo da toccare il modello in quel punto, taglierebbe una faccia adiacente. La causa abituale è un angolo interno con un raggio minore di quello dell'utensile. Il numero indica il massimo materiale rimasto, misurato dai tagli di questa lavorazione. MCP `verify` lo segnala come tipo `rest_unformed`.

**Soluzione.** L'avviso blocca il post, anche quando una lavorazione successiva asporterebbe l'angolo. Usare un utensile con un raggio non superiore a quello dell'angolo.

## Limiti della macchina

### `machine <name>: <n> limit problem(s): ...`

**Significato.** Il programma richiede più di quanto la macchina montata dichiara di poter fare. Ogni problema è indicato per nome. Due si incontrano spesso:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (o `below`): la velocità di rotazione del mandrino è fuori dal campo della macchina.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: un movimento va oltre la fine di un asse.

**Cause.** Il programma è davvero fuori dal campo della macchina, oppure il valore nel file macchina è errato.

**Soluzione.**
1. Per gli rpm, modificare la velocità di rotazione del mandrino della lavorazione (o dell'utensile).
2. Per una corsa, spostare l'origine pezzo o il pezzo in modo che il movimento resti entro la corsa, oppure scegliere un'altra macchina.
3. Se il valore nel file macchina è errato, correggerlo nell'editor della macchina confrontandolo con il manuale della macchina.

## Grezzo, piazzamenti e dispositivi portapezzo

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Significato.** La lavorazione richiede un grezzo su cui eseguire il calcolo e il piazzamento non ne ha.

**Soluzione.** Andare in Setup > Stock e definire il grezzo (vedere [Piazzamenti](@/guide/set-up/setups.md)), quindi generare di nuovo. La finestra di dialogo della morsa da macchina utensile dice la stessa cosa con altre parole: una morsa da macchina utensile serra il grezzo, non il modello importato.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Significato.** La morsa da macchina utensile e il grezzo si sovrappongono, quindi la morsa da macchina utensile non può essere posizionata.

**Soluzione.** Allontanare la morsa da macchina utensile dal grezzo (oppure correggere le dimensioni o la posizione del grezzo nella pagina Stock) e posizionarla di nuovo.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Significato.** Una tasca 2D Pocket, un 2D Adaptive o un 2D Offset con origine dal grezzo, attorno al materiale del pezzo da conservare, non riesce a posizionare la fresa in nessun punto della fascia di grezzo dopo l'applicazione dei comandi dell'area e del sovrametallo. In una fascia rettangolare tra grezzo e pezzo, il messaggio include `(minimum side width <w>)`; per le fasce curve, concave o con più isole questa larghezza è omessa. Tutte le lunghezze sono in unità del documento.

**Soluzione.** Usare un utensile più piccolo, aumentare il margine del grezzo in Setup > Stock, ridurre il sovrametallo, oppure eseguire invece il taglio dell'esterno del pezzo con una contornatura **2D Contour**.

## Strumenti

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Significato.** Un utensile da tornio non ha l'orientamento dell'inserto, quindi CamCraft non può sapere quale spigolo viene azzerato.

**Soluzione.** Aprire l'utensile nell'editor utensili e impostarne l'orientamento da tornio sul numero da 1 a 9 che corrisponde all'inserto.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Significato.** Il portautensile disegnato, importato o scelto dalla libreria non è stato accettato. Segue il motivo. Per un portautensile della libreria può essere `a Ø<d> mm shank does not fit - the holder takes <sizes>` oppure `there is no holder '<name>' in the holder library`; per un corpo utensile, `the tool body reaches into the flutes`.

**Soluzione.** Scegliere un portautensile che accetti il gambo dell'utensile, oppure correggere il profilo in modo che inizi all'estremità del gambo, e applicarlo di nuovo. L'utensile mantiene il suo cilindro portautensile finché non viene accettato un profilo.

## Il programma non viene scritto

### `cannot write <path>: <reason>`

**Significato.** Non è stato possibile salvare il programma NC nella posizione scelta. Non è stato postprocessato nulla.

**Cause.** La cartella non esiste o è di sola lettura, il file è aperto in un altro programma oppure il disco è pieno.

**Soluzione.** Chiudere il file nell'altro programma, scegliere una cartella in cui è possibile scrivere e postprocessare di nuovo.

### `<operation>: no post resolved for its setup`

**Significato.** Il piazzamento della lavorazione non ha un post processor.

**Soluzione.** Aprire la pagina Post del piazzamento e scegliere un post integrato, oppure caricare uno script di post `.cps` con **Load post (.cps)**.

## Importazione di un modello

### `file is empty`

**Significato.** Il file scelto non ha alcun contenuto.

**Soluzione.** Esportare di nuovo il modello dal programma CAD e importare il nuovo file.

### `corrupt STL: <reason>` (anche `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Significato.** Non è stato possibile leggere il file nel formato dichiarato dalla sua estensione. Il motivo dopo i due punti indica dove si è verificato l'errore. Non è stato importato nulla.

**Cause.** Un file troncato da una copia o da un download non riuscito; un file rinominato con un'altra estensione; un'esportazione che ha scritto qualcosa di diverso da un modello.

**Soluzione.** Esportare di nuovo dal programma CAD e controllare che il file si apra lì.

### `STEP model not meshed: <reason>`

**Significato.** Il file STEP è stato letto, ma CamCraft non è riuscito a creare una mesh di un corpo che resti entro la tolleranza di importazione. Il motivo indica il nome del corpo e che cosa ha fermato la mesh. Non è stato importato nulla: una mesh fuori tolleranza non viene mai usata per un percorso dell'utensile.

**Cause.** Nella maggior parte dei casi si tratta di un limite del generatore di mesh, non di un difetto del file. Per esempio, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` indica che il generatore di mesh ha smesso di raffinare la faccia 0 quando i suoi triangoli distavano ancora 0.27 mm dalla superficie, mentre l'importazione richiede 0.005 mm. Altri motivi indicano il nome di un corpo troppo grande per la tolleranza, oppure una mesh che non si chiude.

**Soluzione.** Per una faccia o uno spigolo segnalato come `capped`, esportare di nuovo quella superficie o curva in una forma più semplice (per esempio come B-spline di grado 3), oppure importare un STL del pezzo. Per gli altri motivi, esportare di nuovo il modello, oppure importare un STL.

### Suddivisione di una curva STEP rifiutata

**Significato.** Uno spigolo o una curva di sweep è discontinua, produce punti non finiti oppure supera il limite di calcolo previsto per la valutazione. Il messaggio indica il nome dello spigolo e del guscio, oppure della faccia di sweep. CamCraft interrompe quell'importazione invece di impiegare un tempo illimitato per suddividerla.

**Soluzione.** Riparare o esportare di nuovo la geometria di origine. Un nodo di giunzione di una B-spline può essere valido; un salto effettivo non può essere reso sicuro da una tolleranza grossolana.

Una shell che elenca la stessa faccia più di una volta viene rifiutata alla lettura della shell, prima che qualsiasi faccia sia convertita in mesh. Il messaggio nomina la faccia, per esempio "face #53 is used twice" (la faccia è usata due volte). Correggere il modello di origine; non allargare una tolleranza per aggirare il problema.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Significato.** Una nota, non un rifiuto. Un modello di superfici (un foglio aperto, non un solido chiuso) ha due facce i cui bordi aperti corrono fianco a fianco ma non sono uniti: una fessura all'interno del foglio. La nota nomina ogni coppia di facce una sola volta (le prime otto, poi "and N more" (e altre N)) e il distacco più largo. Il foglio viene importato come prima. Per un foglio molto grande compare invece "the free edges of the sheet were not checked for gaps between its faces" (i bordi liberi del foglio non sono stati controllati per rilevare distacchi tra le sue facce).

**Soluzione.** Se la fessura è rilevante per il percorso dell'utensile, unire o cucire quelle facce nel programma CAD e importare di nuovo il file.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Significato.** Non è stato possibile ottenere una mesh chiusa di un solido e CamCraft non ha potuto nominare le facce che restano aperte. CamCraft rifiuta l'importazione anziché fornire un modello con un buco nella mesh che nessun messaggio segnala.

**Soluzione.** Riparare o riesportare il solido nel programma CAD.

### Importazione STEP rifiutata per un vertice fuori dai suoi spigoli

**Significato.** Dopo la riparazione, il solido ha ancora un distacco tra estremità maggiore del limite di importazione. Il limite è 0.001 mm quando il file non dichiara alcuna tolleranza; un file che ne dichiara una riceve quella tolleranza, entro l'intervallo da 0.001 a 0.01 mm. Il messaggio di rifiuto indica il limite utilizzato e fornisce il distacco e le coordinate in millimetri del vertice con il distacco peggiore, per esempio `vertex (40.000000, 40.000000, 60.500000) mm`, in modo da poterlo trovare nel programma CAD.

**Soluzione.** Riparare o riesportare il modello in corrispondenza di quel vertice.

Alcuni file vengono letti con meno problemi di prima. Un solido non viene più rifiutato quando il kernel termina una curva costruita su una faccia appena prima del suo spigolo, per uno scarto di arrotondamento numerico (uno spigolo ellittico di Fusion su un raggio di arrotondamento sugli spigoli). Un file i cui spigoli curvi non giacciono sulle rispettive superfici e che dichiara una tolleranza può essere convertito in mesh un'altra volta con una tolleranza più grossolana di quella richiesta, nella misura consentita dai distacchi dei suoi spigoli. Quel modello ha fedeltà ridotta e i controlli lo trattano di conseguenza; un file che nemmeno così può essere convertito in mesh viene rifiutato e il messaggio nomina la tolleranza richiesta. L'annullamento di una lettura STEP ora interrompe anche la costruzione delle curve di una faccia con molti spigoli.

### il modello '<model>' è stato `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Significato.** Il modello è stato caricato per l'ispezione, ma a una shell STEP chiusa mancano delle pareti dopo la conversione in mesh. La pagina del modello e lo stato dell'importazione indicano il buco nella mesh. Ogni lavorazione sul modello viene rifiutata al momento del post, perché nessun controllo delle sovraincisioni rispetto a esso è affidabile.

**Soluzione.** Riesportare il modello o importare un STL integro. Un budget di faccette più alto risolve il problema delle superfici grossolane, non quello di queste pareti mancanti. Le importazioni del corpo utensile e del dispositivo portapezzo continuano a rifiutare tali shell anziché caricarle incomplete.

### `unsupported file type: <ext>`

**Significato.** CamCraft legge i file STEP, STL e OBJ; questa estensione non corrisponde a nessuno di essi.

**Soluzione.** Esportare il modello come STEP (la scelta migliore, mantiene le superfici esatte), STL o OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Significato.** I file IGES (`.iges`, `.igs`) e i file CAD nativi (per esempio `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) vengono rifiutati esplicitamente, con un messaggio che li nomina: CamCraft non ha un lettore per questi file. L'app desktop ha una riga **cadmpeg program** in **Settings > Tools and import** per un convertitore da file nativi a STEP, ma nessun formato nativo viene ancora convertito tramite esso. Nella versione per browser, gli stessi file vengono rifiutati prima dell'avvio dell'importazione.

**Soluzione.** Riesportare il modello dal programma CAD come STEP.

### `model exceeds the import limit`

**Significato.** Il modello ha più faccette di quante un'importazione possa contenere.

**Soluzione.** Esportare una mesh più grossolana, oppure un file STEP (all'importazione viene tassellato entro un budget).

### `imported mesh contains non-finite coordinates`

**Significato.** Il file contiene una coordinata che non è un numero, quindi il modello non è affidabile.

**Soluzione.** Riparare o riesportare il modello nel programma CAD.

### `the STEP file states no length unit`

**Significato.** Il file STEP non ha alcuna unità di lunghezza nei suoi contesti di unità. CamCraft non legge il modello con un'unità ipotizzata, perché un'ipotesi errata rende il pezzo 25.4 volte troppo grande o troppo piccolo.

**Soluzione.** Nell'app desktop, scegliere l'unità nella domanda **Length unit** visualizzata dall'importazione. Uno script o un client MCP importa di nuovo il file con `units` impostato su `"mm"` o `"in"`. Per un portautensile o un dispositivo portapezzo, esportare di nuovo il file con l'unità dichiarata. CamCraft non memorizza la risposta: l'importazione successiva del file, compresa quella che segue una modifica a un file collegato, la richiede di nuovo.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Significato.** Un file STEP dichiara più di un'unità di lunghezza e le unità sono discordanti. CamCraft rifiuta il file anziché tirare a indovinare la scala del pezzo.

**Soluzione.** Riesportare il file STEP con un'unica unità di lunghezza. Un file in pollici che risulta 25.4 volte troppo piccolo o troppo grande è stato esportato senza un'unità dichiarata: controllare le dimensioni nella pagina del modello e riesportare in millimetri.

### Una mesh di lavorazione viene rifiutata o ricalcolata

Una mesh di lavorazione è la superficie letta dai controlli delle sovraincisioni. Se il suo scostamento misurato dal modello supera la tolleranza richiesta, CamCraft la ricalcola una sola volta con metà della corda, mantenendo ogni controllo di accettazione, e registra la corda più fine nel rapporto della mesh. Lo scostamento sulle facce spline e di rivoluzione è misurato mediante proiezione ortogonale, e il limite calcolato copre la superficie tra i punti di campionamento, non solo i punti di campionamento. Una mesh il cui limite calcolato supera ancora la tolleranza viene rifiutata con un messaggio che la nomina. Riesportare un modello con facce più semplici, oppure accettare una tolleranza più ampia solo se il pezzo lo consente.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Significato.** Il modello STEP è stato tassellato in modo più grossolano rispetto al limite abituale per restare entro il budget di faccette, e la pagina del modello lo segnala.

**Soluzione.** Se servono controlli più stretti, aumentare **STEP facet budget** nella pagina del modello e importare di nuovo. Se una faccia ha raggiunto il limite massimo di valutazioni del raffinamento, o non è stato possibile misurare una faccia curva, un budget maggiore non serve: esportare di nuovo il modello, oppure importare un STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Significato.** I controlli di sicurezza della lavorazione richiedono un modello più fine di quello importato, quindi il post viene bloccato anziché superato senza valutazione. Una forma correlata termina con `imported too coarsely to verify; re-import with a larger STEP facet budget`. Altre due forme ne indicano la causa: `imported too coarsely to verify because a face hit the refinement evaluation cap` e `imported too coarsely to verify because a curved face could not be measured`. La causa viene conservata con il modello attraverso le modifiche, l'annullamento e il file di progetto.

**Soluzione.** Fare ciò che indica il messaggio. Per la forma generale, importare di nuovo il modello con un valore di **STEP facet budget** più alto, quindi rigenerare. Per il limite massimo di valutazioni o per una faccia curva non misurata, un budget maggiore non serve: esportare di nuovo il modello dal programma CAD, oppure importare un STL, quindi rigenerare.

## Tornitura

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Significato.** A una lavorazione di tornitura è stato assegnato un utensile che non è un inserto per tornitura. La stessa formulazione inizia i messaggi per Profile Rough, Profile Finish, Chamfering, Taper Turning e Multi-Pass Turning.

**Soluzione.** Scegliere un inserto per tornitura nella scheda Geometry della lavorazione.

### `the part's axis of revolution is not the lathe spindle: ...`

**Significato.** Il pezzo è inclinato, o è fuori dalla linea centrale del mandrino, quindi, tornito così come postprocessato, ne risulterebbe un cono o un eccentrico. Il messaggio indica l'inclinazione e lo scostamento.

**Soluzione.** Allineare l'asse del pezzo con l'asse Z globale e spostare l'origine pezzo sul mandrino, come indica il messaggio, quindi rigenerare.

### `a Plasma Profile operation cannot be posted through a lathe post` (anche Probe)

**Significato.** Un post per tornio fa ruotare il pezzo alla velocità dell'utensile; una lavorazione che non è di tornitura verrebbe scritta in modo errato. Un messaggio che inizia con `a <kind> operation would be posted on the work spindle` è lo stesso rifiuto per una lavorazione di fresatura.

**Soluzione.** Postprocessarla con il post della macchina a cui è destinata, eseguirla con utensili motorizzati sull'asse C dove la macchina ne dispone, oppure sopprimere la lavorazione.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Significato.** L'utensile della lavorazione non è una torcia.

**Soluzione.** Scegliere un utensile di tipo torcia; il suo diametro è la larghezza del solco di taglio.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Significato.** Una lavorazione al plasma non ha un percorso dell'utensile, quindi i controlli dell'ordine di taglio e del solco di taglio non avevano nulla da valutare.

**Soluzione.** Selezionare la lavorazione, fare clic su **Generate**, quindi eseguire di nuovo il post.

### `the 3D stock sim does not run for plasma`

**Significato.** Non è un errore: il rapporto indica che una torcia viene valutata in base alle regole del plasma (ordine di taglio, attraversamento del solco di taglio e simili) e non dalla simulazione 3D del grezzo.

**Soluzione.** Nessuna; se le regole del plasma rifiutano il programma, il post indica il problema.

## Segnalare un problema o richiedere una funzionalità

Aprire **Report an issue** sulla barra di stato, accanto a **Debug info**. Inserire un titolo breve, quindi scegliere **Report a bug** o **Request a feature**. CamCraft apre nel browser una issue GitHub precompilata. Il titolo, le informazioni diagnostiche e l'etichetta bug o enhancement sono già compilati. Aggiungere che cosa è successo e i passaggi per riprodurlo, quindi inviare la issue in GitHub. L'apertura del browser non la invia automaticamente.

Lo stesso pulsante richiede una schermata dell'intera finestra dell'applicazione e la copia negli appunti. Incollare l'immagine nella descrizione della issue GitHub. La riga di stato conferma la copia o segnala che non è arrivata alcuna schermata. Controllare prima le issue aperte per evitare un duplicato. Se CamCraft non riesce a rileggere l'immagine della finestra, la riga di stato lo segnala e non resta ferma sulla copia in corso. Il rapporto testuale completo viene conservato.

## Impostazioni di connessione di AI Chat

Aprire **AI Chat** da **View > Panels**. Scegliere un **Provider** e un **Model**. Le build desktop supportano Anthropic, OpenAI (modelli ChatGPT), Gemini e Ollama. Tutti i preset locali del pannello usano Ollama. Il pannello non ha un campo per l'endpoint. Per altri runtime e agenti esterni, vedere la [guida all'IA](../../automate/ai/). Le chiavi cloud vengono lette prima da `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` o `GEMINI_API_KEY`, poi dal portachiavi del sistema operativo. Usare **Set API key...** nel pannello per salvare una chiave nel portachiavi del sistema operativo; le chiavi non vengono salvate nel progetto né nelle preferenze.

**Offline only** (in **Settings > AI**) viene ricordata tra un avvio e l'altro e consente solo endpoint di loopback su questo computer. Disattivarla per usare un provider cloud. Un endpoint HTTP non cifrato e non locale viene rifiutato. Questo è solo un breve rimando per la connessione; per i passaggi completi di configurazione vedere la [guida all'IA](../../automate/ai/).

## Argomenti non ancora trattati

I rifiuti relativi all'EDM a filo e a tuffo non sono ancora presenti in questa pagina. Se si incontra un messaggio che qui non c'è, [segnalarlo](https://github.com/NeoTech/Camcraft/issues) allegando il testo e, se possibile, il file di progetto.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
