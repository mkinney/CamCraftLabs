+++
title = "Lavorazioni di fresatura 3D"
description = "Una sezione per ogni tipo di fresatura 3D: a cosa serve, le impostazioni principali e i valori predefiniti, che cosa si seleziona e i rifiuti che è più probabile incontrare."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per i tipi del gruppo **Milling 3D** della barra multifunzione delle [lavorazioni](@/guide/operations/_index.md): 3D Pocket, 3D Finish e Deburr. Per le schede stesse e per ciò che viene selezionato con un clic, vedere quella pagina; per il significato di un rifiuto in generale, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

Le lunghezze sono in mm (pollici in un documento in pollici), gli avanzamenti in mm/min (in/min). I valori predefiniti riportati di seguito sono quelli con cui parte una lavorazione appena creata: avanzamento 1200, avanzamento di penetrazione 300, fresatura concorde attiva, altezza di sicurezza 25 sopra la sommità del grezzo, limite superiore posto sulla sommità del modello, limite inferiore posto sul fondo del modello, profondità di passata 5 e passo laterale 3. Una lavorazione a cui è stato cambiato il tipo mantiene i numeri che aveva già. Una nuova 3D Pocket creata con un utensile imposta il raggio della sua elica di inserimento a 0.4 x il raggio dell'utensile, arrotondato a 0.01 mm e limitato al raggio dell'utensile. Senza utensile, il raggio iniziale dell'elica è 1.

I tre tipi lavorano a partire dal modello stesso: l'area in cui lavorano è l'ombra del modello vista dall'alto, e i livelli, le superfici e i bordi derivano dalle faccette del modello. Deburr può restringere il proprio insieme di bordi con catene selezionate, come descritto di seguito. 3D Pocket e 3D Finish usano le impostazioni di limitazione (Boundary) della scheda Geometry (contenimento, offset, limitazioni aggiuntive) per lavorare un'area più piccola; **3D Pocket** supporta anche facce e bordi protetti con **Do not touch** (mantenendo liberi taglienti, gambo e portautensile in ogni taglio, inserimento, sollevamento dei gusci, passata di ripresa e collegamento in rapido, alla distanza di sicurezza **Clearance** configurata più **Stock to leave**; tali facce e bordi sono evidenziati nella finestra grafica mentre sono selezionati). Deburr non ha un'area da limitare.

**Modifica incompatibile del file:** la protezione Do not touch usa la versione 73 del formato di progetto. Le build che leggono solo la versione 72 o precedenti rifiutano il file più recente invece di eliminare la protezione. I progetti più vecchi vengono caricati con la protezione vuota. Conservare una copia precedente se serve una build precedente.

In un piazzamento di fresatura allineato al pezzo, **3D Pocket**, **3D Adaptive** e **3D Finish** leggono il modello, le altezze e i comandi dell'area nel sistema di riferimento di quel piazzamento. Le facce di origine selezionate e i comandi di limitazione (Boundary) sono supportati in questo caso. Ciò non abilita l'inclinazione del piano di lavorazione né altri tipi non verificati; questi continuano a ricevere rifiuti che li indicano per nome. Vedere [Piazzamenti](@/guide/set-up/setups.md).

Ogni tipo controlla il proprio utensile: 3D Pocket esegue il taglio con una fresa a candela piana, una fresa sferica o una fresa torica, 3D Finish con una fresa sferica (oppure, solo nel suo schema Waterline, con una fresa a candela piana o una fresa torica), Deburr con una fresa per smussi. Un utensile sbagliato viene rifiutato con un messaggio che ne riporta il nome ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), e a un documento senza un utensile adatto viene chiesto di aggiungerne uno alla libreria utensili.

Il blu mostra la corsa della lavorazione; l'arancione tratteggiato mostra l'avvicinamento e il ritiro; il grigio mostra il pezzo. Questi schemi non sono traiettorie NC generate e non sono in scala.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Casi di esempio**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vista delle passate di sgrossatura a livelli successivi attorno a un modello 3D.](../../../operation-paths.svg#Pocket3D)

**A cosa serve:** la sgrossatura di un pezzo 3D livello per livello, da Top Z fino a Bottom Z. A ogni livello l'utensile libera la zona attorno al materiale che si erge al di sopra di esso, perciò i livelli seguono la forma del modello anziché un unico fondo piano. Sceglierla al posto di 2D Pocket quando il pezzo ha una forma 3D, e lasciare sovrametallo che una 3D Finish asporterà.

**Selezioni:** non ne serve nessuna; sgrossa attorno all'intero modello. Le lavorazioni che la precedono nel programma contano: esegue il taglio solo dove il loro materiale è ancora presente.

Una traiettoria di sgrossatura sull'intero modello libera fino al contorno del grezzo, compreso il grezzo molto al di fuori della sagoma del modello. In un intaglio aperto su un lato prosegue oltre il bordo aperto, così non lascia una cresta pari al raggio dell'utensile. Gli altri pezzi restano protetti; una traiettoria che ne taglia uno produce un avviso e non può essere sottoposta a post-processing. Le aree selezionate e quelle controllate da una limitazione (Boundary) mantengono i limiti dichiarati. **3D Adaptive** usa questa stessa traiettoria di sgrossatura con la propria strategia adattiva.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Profondità di passata | 5 |
| Altezze | Salto sotto l'altezza di sicurezza (Z di ritiro) | disattivato: ogni collegamento sale a Clearance Z |
| Passate | Passo laterale | 3 |
| Passate | Sovrametallo | 0 |
| Passate | Strategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passate | La passata inizia da | Auto (Inside, Outside: letto da Waterline, Offset rings e dai livelli di ripiego di Adaptive) |
| Passate | Carico ottimale (% di D) | circa 14.6 (usato da Adaptive e Offset rings) |
| Passate | Metodo (solo Adaptive) | Spirale (trocoidale) |
| Passate | Gusci in offset | disattivato |
| Passate | Sgrossatura di ripresa | disattivato |
| Passate | Ottimizzazione dell'avanzamento | disattivato |
| Avvicinamento / Allontanamento | Inserimento | Elica, raggio in base all'utensile (1 senza utensile); sono disponibili anche Penetrazione, Rampa e Arco |
| Avvicinamento / Allontanamento | Tra le passate / Tra i livelli | Rimanere in basso / Piano di sicurezza |

Adaptive pianifica ogni livello a carico costante; un livello che il suo pianificatore rifiuta viene tagliato con Offset rings, e la traiettoria lo segnala. Un livello di questo tipo inizia i suoi anelli dove indica **Pass starts at** (Inside o Outside); con Auto mantiene l'ordine di Offset rings, e una nota della traiettoria indica il lato. In Adaptive, **Method** sceglie Spiral o Trochoidal. Trochoidal libera ogni livello con cicli trocoidali che restano all'interno dell'area di quel livello. I cicli trocoidali entrano con una propria elica di alesatura e si collegano sopra il piano di ritiro, perciò le impostazioni di inserimento (Entry) e di collegamento non vengono lette in un livello trocoidale. Un livello che i cicli trocoidali non possono tagliare viene tagliato con il piano Spiral, e la traiettoria ne indica la Z. Offset shells e Rest roughing mantengono Offset rings. **Offset shells** fa seguire agli anelli la superficie del modello tra i livelli, così una parete ripida viene tagliata come in una waterline anziché a gradini. **Rest roughing** aggiunge una serie di livelli di chiusura a metà passo per ciò che i livelli lasciano in piedi. **Feed optimization** rallenta le asportazioni più pesanti al di sotto dell'avanzamento programmato (mai al di sopra).

**L'incremento laterale massimo.** Un incremento laterale più largo di quanto asporti la punta dell'utensile lascia creste tra le righe di Zigzag e Auto, oppure una colonna di materiale al centro degli anelli di Waterline. Il limite dipende quindi dalla punta, e gli anelli ammettono la metà dell'incremento laterale delle righe:

| Strumento | Zigzag e Auto | Waterline |
|---|---|---|
| Fresa a candela a testa piatta | il diametro | metà del diametro |
| Fresa torica | la parte piana (il diametro meno due volte il raggio di arrotondamento sugli spigoli) o 0.6 del diametro, il maggiore dei due | la metà di tale valore |
| Fresa sferica | 0.6 del diametro | 0.3 del diametro |
| Fresa a inserti con angolo di registrazione inferiore a 90 gradi | la parte piana in punta: 48.4 mm per la fresa per fresatura a spianare a 45 gradi, benché il suo diametro dichiarato sia 60 mm | metà della parte piana in punta: 24.2 mm |

Una fresa sferica, o una fresa torica con un raggio di arrotondamento sugli spigoli grande, al suo limite lascia creste alte al massimo un decimo del suo diametro.

Un incremento laterale più ampio viene rifiutato, e il messaggio lo nomina ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)"). Le lavorazioni Rotary Offset (rotativa) e Multi-Axis Rough (sgrossatura a più assi) hanno gli stessi limiti.

Quando **3D Adaptive** ripiega su Offset rings, genera un avviso **Adaptive fell back to Offset rings** che ne conta uno per ogni livello (e area) di ripiego. Lo stato nella pagina della lavorazione elenca ogni nota di ripiego sotto l'avviso: le note indicano ciascuna area e perché il pianificatore adattivo non ha potuto tagliarla. Per esempio, un guscio in offset mantiene Offset rings perché i ritorni sollevati del piano adattivo sono verificati su un piano. L'avviso di ripiego è informativo: **il post non viene bloccato**, perché gli anelli vengono comunque sottoposti a verifica. Un avviso di collisione o di sovrataglio blocca comunque il post-processing. Per modificare il piano, esaminare l'area indicata e regolarne la strategia o i parametri, quindi rigenerare.

**Collegamenti accanto al sovrametallo residuo.** Dove una lavorazione precedente ha lasciato materiale su una parete (per esempio un sovrametallo, o un utensile troppo largo per un angolo), un collegamento che scende accanto a quella parete non attraversa quel materiale in rapido. Scende in rapido fino a poco sopra il materiale residuo e prosegue con l'avanzamento di penetrazione, sulla stessa linea. Con una fresa sferica o torica, conta anche lo spigolo dell'utensile: un movimento in rapido il cui spigolo arrotondato passerebbe attraverso il materiale residuo accanto alla parete viene eseguito in avanzamento allo stesso modo. Le note della traiettoria lo segnalano, e Verify rifiuta, indicandolo per nome, un movimento in rapido attraverso tale materiale che sia ancora presente in un programma.

**Rifiuti comuni:** "nothing to cut: the model fills the pocket at every level" (nessun taglio da eseguire: il modello riempie la tasca a ogni livello); "nothing left to cut - the operations ahead in the program already machined this area" (non resta nulla da tagliare: le lavorazioni precedenti nel programma hanno già lavorato quest'area); "helix radius must be positive and at most the tool radius" (il raggio dell'elica deve essere positivo e al massimo pari al raggio dell'utensile); "optimal load must be in (0, 50] % of the tool diameter" (il carico ottimale deve rientrare nell'intervallo indicato, in percentuale del diametro dell'utensile); "retract plane sits inside the material" (il piano di ritiro si trova all'interno del materiale).

Quando resta dello spazio ma la fresa non riesce a entrarvi, il rifiuto indica il diametro dell'utensile e il sovrametallo. Usare un utensile più piccolo oppure ridurre il sovrametallo solo se il lavoro lo consente. Questo caso è diverso da quello di un modello che riempie ogni livello, dove non c'è nulla da liberare.

Prima di generare una 3D Pocket verticale, CamCraft controlla se un gambo o un portautensile più largo raggiungerebbe il materiale a **Bottom of Part Z**. Anche il semplice contatto viene rifiutato. Il messaggio indica l'utensile e la fascia del gambo o del portautensile: alzare Bottom of Part Z oppure usare un utensile con una maggiore lunghezza utile. Questo controllo prudenziale della profondità non tiene conto dello spazio laterale né del materiale asportato in precedenza, perciò una lavorazione profonda può essere rifiutata anche dove sembra esserci spazio libero ai lati.

3D Pocket accetta un punto di partenza e un punto di uscita. Ogni livello scende sul suo primo anello nel punto più vicino al punto di partenza. Le righe a zigzag iniziano dall'estremità più vicina. La lavorazione termina sul suo ultimo anello nel punto più vicino al punto di uscita. Una selezione impossibile viene rifiutata con un messaggio che la indica per nome. Adaptive e Rest roughing rifiutano le selezioni indicandole per nome.

Un livello circolare in Adaptive usa la spirale corta. Il rumore di arrotondamento dell'offset nel contorno non produce più un piano tre volte troppo lungo.

Una lavorazione di ripresa (3D Pocket, Multi-Axis Rough, 2D Pocket di ripresa o 2D Adaptive di ripresa) simula le lavorazioni precedenti nel proprio processo in background. La GUI e le chiamate MCP restano reattive mentre la lavorazione viene preparata.

Quando una passata riparte all'interno di un livello dopo un salto sopra Retract Z o Clearance Z (per esempio, sul lato opposto di un'isola), CamCraft controlla se un precedente movimento di taglio rettilineo, a quella profondità o più in basso, è già passato sopra il punto di ripartenza, così da dimostrare che l'intero disco dell'utensile è libero (gli archi non dimostrano che l'intero disco sia libero). Se non è dimostrato che l'intero disco è libero e **Entry** non è **Plunge**, CamCraft prova queste discese nell'ordine, senza attraversare un movimento precedente né penetrare nel pieno: l'inserimento **Entry** proprio della lavorazione (**Helix**, **Ramp** o **Arc**) dal piano di taglio superiore; una rampa a zigzag lungo la passata (nota `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); oppure una penetrazione diretta (nota `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Quando **Entry** è **Plunge** con un utensile con taglio al centro, oppure quando è dimostrato che l'intero disco è libero, la ripartenza esegue la penetrazione senza alcuna nota.

Se per l'utensile l'opzione **Centre cutting** è disattivata, a una ripresa della passata all'interno di un livello viene verificato anche se i movimenti di taglio precedenti, a quella profondità o più in basso, hanno liberato il nucleo dell'utensile (entro metà del raggio utensile, ovvero un quarto del diametro utensile, dall'asse di ripresa). Quando il nucleo è ancora nel pieno, CamCraft tenta un'elica (**Helix**) o una rampa a zig-zag lungo il primo taglio e, se nessuna delle due ci sta, rifiuta la lavorazione indicandola per nome (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Quando i tagli precedenti hanno liberato il nucleo, CamCraft tenta comunque prima una **Helix** o una **Ramp** pulita; se nessuna delle due ci sta, non rifiuta la lavorazione ed esegue la penetrazione sopra il nucleo già liberato, con la nota `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Le facce selezionate limitano lo svuotamento.** Un 3D Pocket con una selezione di facce svuota solo l'impronta delle facce selezionate, individuata come la individua 3D Finish e ritagliata sulla regione di lavorazione. Una selezione che non può limitare lo svuotamento viene rifiutata indicandola per nome, non interpretata come l'intero modello: nessuna faccia, una parete vista di taglio lungo l'asse utensile, selezioni su più modelli oppure un'impronta esterna all'area di lavorazione. Un 3D Pocket senza selezioni, o con selezionata l'intera entità, svuota l'intero modello. Una tasca aperta sul bordo del pezzo viene lavorata con un taglio che va oltre il suo bordo aperto, come in 2D Pocket; un intaglio più stretto dell'utensile viene rifiutato indicandolo per nome.

**Un utensile che non taglia al centro (una fresa per spianare).** CamCraft entra in ogni livello secondo quest'ordine: da una zona libera, fuori dal pezzo, e poi con un avanzamento laterale; altrimenti con una rampa; mai con una penetrazione nel metallo. Un 3D Pocket sull'intero modello entra in ogni livello con una penetrazione nello spazio libero fuori dal grezzo per tutti gli utensili di questo tipo, con i piani Adaptive e con gli anelli Offset e Waterline avviati con **Outside**. **Stock to leave** allarga questa fascia libera, così che l'inserimento in un livello avvenga ancora da fuori dal materiale quando si lascia sovrametallo. All'interno di un livello, una ripresa della passata dopo un sollevamento scende prima all'estremità più vicina, entro un diametro utensile, di un precedente taglio rettilineo, dove il disco dell'utensile è già libero, e da lì entra in avanzamento; dove non è dimostrata l'esistenza di tale estremità, resta valida la regola di inserimento esposta sopra. Un collegamento di unione o di ripresa non attraversa mai un tratto in avanzamento già eseguito alla profondità del livello. L'utensile può eseguire una penetrazione anche dove il programma che precede (oppure la fase di ripresa del materiale residuo della lavorazione stessa, nella sua passata di sgrossatura) ha asportato tutto ciò che si trova sotto il suo disco; in questo modo una fresa per spianare che esegue la finitura dopo una sgrossatura scende diritta dove la sgrossatura ha asportato il grezzo, invece di scendere in rampa dall'alto.

Sugli anelli Offset e sui livelli Waterline avviati con **Outside**, in un anello raggiunto dallo spazio libero accanto al grezzo si entra di lato: l'utensile scende nello spazio libero accanto al grezzo ed entra in linea retta dal bordo del grezzo più vicino, invece di usare una rampa o un'elica. Questo attacco viene usato solo dove è dimostrato libero rispetto all'intero contorno del grezzo e non attraversa il taglio del livello stesso; altrimenti l'anello mantiene l'inserimento descritto sopra. Gli anelli di questi livelli vengono scritti dal postprocessore come archi approssimanti, non come tante linee brevi.

Con **Entry positions (pre-drilled)** attivo, ogni livello della normale successione di livelli esegue la penetrazione diritta in un foro verificato di una precedente lavorazione Drill (foratura) nello stesso piazzamento; vedere [Inserimento preforato](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Sgrossatura di tasca 3D CamCraft con livelli waterline che asportano il grezzo sopra una superficie curva a cupola](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Casi di esempio**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vista di passate di finitura parallele che seguono una superficie curva.](../../../operation-paths.svg#Finish3D)

**Per:** la finitura di superfici 3D con una fresa sferica, con una tolleranza specificata. Un unico tipo di lavorazione comprende tutti gli schemi di finitura; scegliere lo schema in base alla conformazione della superficie. Usarlo dopo che un 3D Pocket ha sgrossato il pezzo.

**Selezioni:** non ne serve nessuna; la traiettoria copre l'intero modello. Con le impostazioni di limitazione, la traiettoria sull'intero modello viene ritagliata sull'area, ed esce e rientra passando per il piano di sicurezza.

**Do not touch** in **Geometry > Boundary > Boundaries** protegge anche facce del modello o catene di spigoli in 3D Finish. Scegliere **Pick protected**, selezionare gli elementi, scegliere **Done**, impostare **Clearance**, quindi premere **Apply**. CamCraft restringe l'area di finitura in modo che, dalle profondità di taglio fino al piano di sicurezza, l'intero complesso utensile (taglienti, gambo e portautensile) resti a distanza dagli elementi protetti. La distanza di sicurezza si somma a un valore positivo di **Stock to leave**. Il controllo finale comprende tagli, inserimenti, sollevamenti e collegamenti in rapido; una traiettoria non sicura viene rifiutata e non può essere elaborata dal postprocessore. Gli elementi protetti restano evidenziati finché la lavorazione è selezionata.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Top Z / Bottom Z | sommità del modello / fondo del modello: il piano del primo anello e quello dell'ultimo livello |
| Altezze | Salto sotto l'altezza di sicurezza (Z di ritiro) | disattivato |
| Passate | Schema | Parallel |
| Passate | Altezza della cresta | 0.05 |
| Passate | Tolleranza di corda | Auto: un quarto dell'altezza della cresta |
| Passate | Passo laterale | Auto: dall'altezza della cresta e dall'utensile secondo la legge della cresta |
| Passate | Passo minimo | Auto |
| Passate | Rampa tra le linee / Inserimenti in rampa sugli anelli | disattivato / disattivato |
| Passate | Angolo di rampa (con rampa) | 45° |
| Passate | Passo laterale sulle zone ripide (solo Steep and shallow) | Auto |
| Passate | Sfera di riferimento (solo Pencil) | Nessuna: tutti gli angoli concavi |
| Avanzamenti | Prima la passata lungo la limitazione (solo Parallel) | disattivato |
| Avanzamenti | Avanzamento lungo la limitazione (con la passata lungo la limitazione) | Auto: l'avanzamento della lavorazione |

**Boundary pass first** esegue una passata lungo il bordo del raster Parallel prima delle sue linee, con l'avanzamento **Boundary feed**. Ogni linea inizia quindi in materiale in cui la passata ha già eseguito il taglio, perciò asporta solo il proprio passo laterale. La passata segue il rettangolo attorno alle linee del raster. Ha i seguenti limiti:

- Funziona solo con lo schema Parallel. Tutti gli altri schemi vengono rifiutati finché la casella è attiva.
- Richiede un utensile sferico. Una fresa a candela piana o una fresa torica viene rifiutata finché la casella è attiva.
- Il rettangolo deve essere il bordo dell'area in cui le linee eseguono il taglio. Un'area rotonda o a forma di L, oppure una direzione ruotata rispetto ai lati dell'area, viene rifiutata: la passata lascerebbe non lavorata una parte del bordo. Il messaggio indica il punto che la passata non raggiunge.
- I punti di inizio e di uscita vengono rifiutati finché la casella è attiva.
- Le impostazioni di limitazione, le facce selezionate e gli elementi **Do not touch** ritagliano la passata come ogni altro movimento. La passata non segue il bordo che essi creano. Se escludono una parte del raster, la lavorazione viene rifiutata finché la casella è attiva: allentare questi vincoli oppure disattivare la casella.

Disattivare la casella per generare la lavorazione senza la passata.

**Chord tolerance** limita l'errore quando le linee e gli archi approssimanti seguono il modello. È distinta da **Cusp height**, che determina la spaziatura delle passate. La riga è nascosta per Pencil, Corner e Geodesic, che non usano questa impostazione.

Per gli schemi che aggiungono anelli sulle pareti dopo le passate sulle zone poco inclinate, **Passes > Steep flanks** è impostato per difetto su **Waterlines**. Selezionare **Leave uncut** (`waterlines: false`) per saltare gli anelli sui fianchi con pendenza superiore a 45°. La lavorazione avvisa che i fianchi ripidi restano non lavorati. Controllare il sovrametallo rimasto prima della lavorazione successiva. La generazione rifiuta la lavorazione se non c'è alcun taglio nelle zone poco inclinate. Waterline, Blend e Morph richiedono gli anelli.

**Fill openings** è **Off** per difetto: la traiettoria segue il modello, fori compresi. Assegnando una larghezza, i fori chiusi e le tasche in cui un disco di quella larghezza non può entrare vengono coperti con un coperchio al loro bordo, così le passate li scavalcano e le loro pareti restano non lavorate. Il coperchio segue la superficie circostante attraverso l'apertura, così le passate restano regolari su di esso. Dove il bordo è troppo alto, troppo largo o ha troppo pochi punti per adattare il coperchio in questo modo, l'apertura mantiene un coperchio piano, e la nota della traiettoria indica per quante aperture è successo. Il controllo dei sovratagli usa comunque il modello reale. Geodesic, Pencil e Corner non possono coprire le aperture e vengono rifiutati indicandoli per nome; disattivare **Fill openings** oppure scegliere un altro schema.

Con **Ramp ring entries** attivo, una rampa su un anello che non può essere realizzata fa rifiutare la lavorazione; non viene sostituita da una penetrazione diritta, perché nulla dimostra che la penetrazione non interferisca con il grezzo rimasto. Il messaggio di rifiuto indica la quota della rampa rifiutata ("ramp entry at z ... refused"). Usare un avvicinamento dimostrato libero oppure un'altra strategia di finitura.

**Gap link** (`gap_link`) stabilisce in che modo 3D Finish attraversa un vuoto tra due tratti sulla superficie. **Jump**, il valore per difetto, mantiene il salto con ritiro. **Straight** tenta un collegamento in avanzamento alle quote della punta dell'utensile nei tratti e verifica rispetto al modello il volume percorso dalla sfera. Dove quella linea produrrebbe un taglio nel modello, CamCraft mantiene il collegamento Jump. Straight quindi non garantisce un avanzamento continuo attraverso ogni vuoto. Questa scelta vale per i tratti del raster; gli anelli geodesic mantengono i loro salti. I progetti meno recenti mantengono Jump.

Con **Hop below clearance (Retract Z)** attivo, un collegamento tra due anelli allo stesso livello si muove alla quota di ritiro. CamCraft verifica quel collegamento rispetto al modello con il volume percorso dalla sfera. Se il collegamento toccasse il modello, si muove invece all'altezza di sicurezza. Cambia solo la quota di quel collegamento. Un collegamento che non tocca il modello mantiene la quota di ritiro. La discesa all'anello successivo viene verificata a partire dalla quota usata dal collegamento.

Con una fresa sferica non c'è una profondità di passata: i livelli scendono di 2 x sqrt(raggio utensile x Cusp height), quindi la cresta sotto la sfera è circa pari a Cusp height (un po' di più con un valore di Cusp height grossolano).

**Fresa a candela piatta o torica (solo Waterline).** Scegliere il pattern Waterline e indicare un valore di **Stepdown**. Ogni livello da Top a Bottom viene tagliato come anelli completi attorno al pezzo con movimenti rettilinei, pianificati sulla forma effettiva della fresa, perciò le zone poco inclinate tra i livelli conservano i segni dei gradini. L'utensile si muove in rapido non più in basso di 1 mm sopra la sommità del modello e del grezzo, e da lì scende e risale in avanzamento. I livelli sono pianificati sulla mesh importata e verificati rispetto a essa, come quelli della fresa sferica: una mesh STEP predefinita può trovarsi fino a 0.005 mm all'interno della superficie reale, quindi una traiettoria che non tocca la mesh può entrare nel CAD fino a tale distanza. Verify controlla che questi tagli non intacchino il pezzo, usando la fresa effettiva, e misura il materiale che lasciano. I segni dei gradini tra i livelli compaiono come nota sulle creste (scallop) e non bloccano la postprocessazione, quindi un Waterline pulito viene postprocessato. Il materiale rimasto in un angolo più stretto della fresa viene segnalato ("... mm left near move <n> where the flat or bull-nose cannot form the model" (materiale rimasto vicino a quel movimento, dove la fresa piatta o torica non può formare il modello)) e blocca la postprocessazione: usare un utensile il cui raggio sia adatto all'angolo. Ogni altro pattern rifiuta questi utensili e il messaggio ne indica il nome. Per questi utensili vengono rifiutati, con un messaggio che ne indica il nome, anche Fill openings, gli inserimenti in rampa, i collegamenti rettilinei attraverso i vuoti, una tolleranza di corda indicata, i comandi dell'area, le facce selezionate, gli elementi 'Do not touch' e le selezioni del punto di inizio o di uscita.

![Passate di finitura parallele 3D di CamCraft che scorrono uniformi su una cupola sferica con una fresa sferica](../../../images/guide/op-3d-finish-parallel.png)

I pattern, nell'ordine dell'elenco Pattern:

- **Waterline:** anelli a quota costante solo sulle pareti.
- **Parallel**, **Parallel - multi**, **Scallop:** prima linee sulle zone piane (lungo un asse, entrambi gli assi o le diagonali), poi gli anelli si occupano delle pareti. **Ramp** è Parallel con gli inserimenti inclinati sempre attivi.
- **Radial**, **Spiral**, **Morphed spiral:** corde passanti per il centro, un'unica curva che si avvolge verso l'interno, oppure la stessa curva spaziata in base alla pendenza sottostante.
- **Contour**, **Project:** anelli concentrici del contorno del modello, oppure il contorno riportato sulla superficie.
- **Steep and shallow:** gli anelli restano fuori dalle zone poco inclinate e le pareti hanno un proprio passo laterale (Steep stepover).
- **Blend:** le linee si occupano delle zone piane e gli anelli di ogni tratto su zone inclinate oltre 30 gradi, quindi la fascia fino a 45 gradi riceve il taglio di entrambi e la scalettatura del confine viene asportata.
- **Flat:** solo i fondi.
- **Pencil**, **Corner:** lungo ogni angolo concavo, per pulire ciò che vi lascia una sfera di riferimento più grande (Pencil) o la sfera della lavorazione stessa (Corner).
- **Geodesic:** anelli che avanzano dal bordo aperto del modello lungo la superficie. Un solido chiuso non ha bordi aperti e viene rifiutato.
- **Morph:** gli anelli waterline più una guida a metà tra ogni coppia di livelli.
- **Flow:** linee lungo la venatura propria della superficie; nelle zone senza venatura diventano il raster rettilineo.

**Rifiuti comuni:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (la finitura richiede un utensile a fresa sferica, ma quello indicato è di un altro tipo); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (l'utensile è una fresa a candela piatta: il pattern Parallel della finitura esegue il taglio con una fresa sferica; scegliere il pattern Waterline e indicarne la profondità di passata, oppure usare una fresa sferica); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (con la fresa a candela piatta, Waterline scende di una quantità indicata: impostare la profondità di passata); "3D finish tolerance ... mm reaches the scallop ceiling" (la tolleranza di finitura raggiunge il limite massimo della cresta); "no surface reaches within one ball radius of the requested depths" (nessuna superficie arriva entro un raggio della sfera dalle profondità richieste); "... needs ... levels (cap ...): refine the spacing or the tolerance" (servono più livelli del limite: modificare la spaziatura o la tolleranza); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (il raster richiede più linee del limite con quel passo laterale: aumentare il passo laterale o la tolleranza); "geodesic needs an open boundary to march from - this model is a closed shell" (geodesic richiede un contorno aperto da cui avanzare: questo modello è un guscio chiuso); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (la finitura delle zone piane non ha trovato, entro le profondità programmate, alcun fondo piano entro una tolleranza); "pencil reference diameter ... does not exceed the op's ball" (il diametro di riferimento di pencil non supera quello della sfera della lavorazione).

3D Finish accetta un punto di inizio e un punto di uscita. Questi scelgono l'angolo del raster Parallel in cui inizia il taglio e quello in cui termina l'ultima passata. Una selezione che il raster non può rispettare viene rifiutata e il messaggio la nomina. Una passata di finitura che termina su una parete può eseguire il ritiro: la verifica non interpreta più quel ritiro come un rapido nel pezzo.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vista di un percorso dell'utensile che segue i bordi esposti di un modello 3D.](../../../operation-paths.svg#Deburr)

**Per:** rompere i bordi esposti del modello con una fresa per smussi: il bordo libero di un modello aperto, oppure uno spigolo convesso dove si incontrano due facce. Il cono poggia sulla rottura dello spigolo. Sceglierlo al posto di 2D Chamfer per una leggera rottura dei bordi propri del modello a qualsiasi altezza; scegliere 2D Chamfer per uno smusso di larghezza e angolo indicati sui bordi selezionati.

**Selezioni:** le catene di bordi selezionano solo i bordi esposti di tali catene. Con un modello intero, o con selezioni che non contengono catene di bordi, Deburr trova i bordi automaticamente. Le selezioni di facce indicano il modello; non limitano la corsa a quella faccia. Le impostazioni di limitazione vengono rifiutate: non c'è un'area da delimitare. Il dimensionamento e il numero di passate si trovano in Geometry; non esiste una scheda Passes o Lead in / Lead out separata.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Modalità di rottura dello spigolo | Constant width (o Constant depth) |
| Geometria | Larghezza della rottura dello spigolo | 0.5; visualizzato in modalità Constant width |
| Geometria | Profondità della rottura dello spigolo | 0.25; visualizzato in modalità Constant depth |
| Geometria | Profilo della rottura dello spigolo | Chamfer (Round viene rifiutato con l'attuale fresa per smussi) |
| Geometria | Numero di passate | 1 (da 1 a 100) |
| Geometria | Angolo minimo dello spigolo | 40 gradi per una nuova lavorazione |
| Geometria | Saltare i fori tondi | disattivato; diametro minimo e massimo del foro facoltativi |
| Geometria | Spigoli non raggiungibili | Salta con nota (o Rifiuta) |
| Altezze | Window Top Z / Window Bottom Z | sommità del modello / base del modello |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

In **Geometry**, **Constant width** mantiene costante la **larghezza di corda** dello smusso attraverso il bordo. **Constant depth** mantiene costante la profondità perpendicolare dal bordo originale alla faccia dello smusso. Nessuno dei due è uno spostamento diretto in Z della punta dell'utensile: CamCraft trova i contatti del cono con entrambe le facce adiacenti. Il bordo libero di un modello aperto usa una seconda faccia virtuale ortogonale. Una faccia senza un contatto valido del cono viene rifiutata, anziché ricevere un taglio approssimato.

Per esempio, una corda di 0.5 mm su un bordo a 90 gradi ha una profondità perpendicolare della rottura dello spigolo di 0.25 mm. Impostare **Number of passes** su 2 per raggiungere quella rottura dello spigolo in due incrementi di uguale entità, da quello poco profondo alla misura piena. Ogni passata esegue il ritiro all'altezza di sicurezza prima di entrare di nuovo. **Constant width** salta i cunei più acuti di 30 gradi; **Constant depth** salta i cunei più piatti di 150 gradi. Le note della traiettoria segnalano questi bordi saltati.

I piani **Window Top Z / Window Bottom Z** limitano la punta dell'utensile, non il bordo stesso. Un bordo che esce dalla finestra viene troncato lungo la propria linea. Ogni passata deve rientrare nella finestra: "a pass leaves the tip window" (una passata esce dalla finestra della punta) significa che occorre allargare la finestra o usare meno passate. **Round** resta non disponibile con una fresa per smussi a cono appuntito: "a Round break profile needs a ball-tipped cutter" (un profilo della rottura dello spigolo Round richiede una fresa con punta sferica); scegliere **Chamfer**.

**Modifica del file non retrocompatibile:** il formato di progetto versione 76 memorizza il nuovo dimensionamento della rottura dello spigolo. Il caricamento di un Deburr di versione 75 o precedente moltiplica la sua vecchia larghezza per sqrt(2), convertendo il vecchio arretramento in larghezza di corda su un bordo a 90 gradi, e seleziona una sola passata Chamfer in modalità Constant width. Per esempio, una vecchia larghezza di 0.5 mm diventa circa 0.7071 mm. Le build precedenti non possono leggere il formato di progetto più recente; conservare una copia precedente se necessario e rigenerare il Deburr per verificarne i contatti effettivi con le facce prima di postprocessare.

In Geometry, **Exclude the picked edges** aggiunge le catene di bordi selezionate all'elenco delle esclusioni. I bordi esclusi restano vivi, anche quando sono selezionati anche per il taglio. Una catena esclusa mancante viene rifiutata e il messaggio la nomina.

L'angolo minimo del bordo toglie dall'insieme automatico dei bordi gli spigoli convessi poco pronunciati. Il filtro dei fori non tocca i contorni dei fori tondi riconosciuti che rientrano nell'intervallo di diametri indicato. Questi due filtri non rimuovono un bordo selezionato esplicitamente. Ogni gruppo saltato genera una nota sul percorso dell'utensile. I file più vecchi senza un angolo minimo mantengono zero gradi, quindi il loro insieme automatico di bordi resta invariato. Una selezione di catene di bordi memorizzata ora esegue il taglio solo di quei bordi e deve essere rigenerata una volta.

**Unreachable edges** gestisce i bordi più ripidi di quanto il cono possa raggiungere. **Skip with note** li lascia e segnala quanti ne sono stati saltati. **Refuse** interrompe la generazione, indica quanti sono e non lascia alcun percorso dell'utensile. I bordi fuori dalla finestra di altezza non vengono contati. Leggere le note prima di postprocessare.

**Rifiuti comuni:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Deburr fa scorrere il cono sul bordo: serve una fresa per smussi); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (la rottura dello spigolo risale lungo il fianco del cono più di quanto si estenda il tagliente dell'utensile); "deburr found no exposed edge inside the programmed window" (deburr non ha trovato bordi esposti nella finestra programmata); "deburr clearance plane below the window top - the plunge would start inside the cut" (il piano di sicurezza di deburr è sotto la sommità della finestra: la penetrazione inizierebbe all'interno del taglio).

Deburr accetta un punto di inizio e un punto di uscita. Il primo taglio è quello della catena più vicina al punto di inizio, a partire dalla sua estremità più vicina. L'ultimo taglio è quello della catena più vicina al punto di uscita. Una selezione impossibile viene rifiutata e il messaggio la nomina. Rientra in questo caso un punto di inizio e un punto di uscita sulla stessa catena mentre restano altre catene.

## Su un modello a fedeltà ridotta

Un modello STEP importato in modo più grossolano di quanto garantito dall'importatore è contrassegnato come a fedeltà ridotta. 3D Pocket e 3D Finish vengono comunque verificate rispetto a esso, con tolleranze ristrette in misura pari a quanto il modello è più grossolano: la verifica diventa più severa, mai più permissiva. Quando l'eccesso consuma un'intera tolleranza (per 3D Finish, la propria Cusp height), il postprocessore rifiuta la lavorazione: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Le verifiche di Deburr non leggono ancora l'eccesso, perciò Deburr viene rifiutata su qualsiasi modello a fedeltà ridotta: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
