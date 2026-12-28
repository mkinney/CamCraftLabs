+++
title = "Utensili e librerie utensili"
description = "Creare utensili, impostare portautensili e numeri utensile e scambiare librerie utensili di CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

<a id="create-and-edit-a-tool"></a>

## Creare e modificare un utensile

Aprire {{ <icon name="tools" /> }} **Tools** a sinistra della barra multifunzione. Scegliere **New...**, poi **New tool…**, assegnare all'utensile un nome univoco e selezionarne il tipo. Inserire i valori relativi a parte tagliente, gole, gambo, portautensile, velocità e avanzamento. Scegliere **Add tool** per salvarlo.

**Tools** apre la finestra separata **Tool library**, non un riquadro ancorato. È possibile tenerla aperta accanto alla vista mentre Properties mostra un altro oggetto. La vecchia scheda ancorata Tool library non esiste più. Anche **View > Tool library…** apre la finestra. In **Cutting tools**, scegliere **Document** per gli utensili del lavoro o **Catalog** per gli utensili integrati. I filtri per tipo e nome dell'utensile si applicano a entrambe le origini. **My library** mostra i propri componenti utensile (vedere [Componenti e assiemi utensile](#tool-components-and-stacks)).

La finestra ha un'intestazione e un piè di pagina in ogni pagina. L'intestazione contiene il comando per tornare indietro, il nome della pagina e le schede **Cutting tools** e **Holders**. Il piè di pagina mostra un suggerimento e i pulsanti della pagina: **Close** in un elenco, oppure **Duplicate**, **More**, **Revert** e **Apply** con un utensile aperto. Un nuovo utensile ha lì **Cancel** e **Add tool**.

**Duplicate** è disabilitato finché l'editor contiene una bozza non ancora applicata: i campi dell'utensile, la scelta di un portautensile o il contorno di un portautensile Custom, un corpo importato o riposizionato, oppure una pila di componenti diversa da quella memorizzata. Il testo al passaggio del mouse indica ogni bozza con modifiche non applicate. **Apply** le applica tutte. Un clic sul pulsante disabilitato non fa nulla e conserva la bozza. Dopo che è stata applicata la bozza, Duplicate funziona di nuovo. **Export…** e **Save to My tools** sotto **More** attendono per lo stesso motivo: scrivono l'utensile memorizzato, non i valori digitati.

L'elenco degli utensili ha una riga di intestazione con una casella di ricerca, **Search tools**. La ricerca legge il nome, il tipo, il diametro, il portautensile, il numero utensile, il codice articolo e il fornitore. L'intestazione mostra "N of M tools". La barra a sinistra mostra ogni categoria di utensili. L'elenco ha una colonna **Recipes** e una colonna **in document**.

Fare clic sull'intestazione di una colonna per ordinare l'elenco: il primo clic ordina da A a Z, il successivo da Z ad A e il terzo torna all'ordine di elencazione. Le intestazioni da **T** a **Recipes** ordinano; le colonne del disegno e dei contrassegni no. L'ordinamento cambia solo la vista: non modifica alcun utensile e non aggiunge nulla a Undo.

Nell'elenco Document, la colonna **Holder** indica quale portautensile ha un utensile:

| Portautensile | L'utensile ha | Lunghezza di riferimento |
|---|---|---|
| Un nome, per esempio "BT40 ER32 x 115" | un portautensile di libreria | la lunghezza di riferimento del portautensile più la sporgenza |
| **Drawn** | un profilo di portautensile disegnato | **Unknown** |
| **Body** e un nome di file | un corpo importato | **Unknown**, o un trattino per un corpo da tornio |
| **Assembly** | una pila di componenti | un trattino: aprire l'utensile per vederne la pila |
| **No holder** | nessun portautensile | un trattino |

Un profilo disegnato e un corpo importato non dichiarano alcuna lunghezza di riferimento, e CamCraft non ne ricava una per supposizione dal contorno. Puntare sulla cella Holder per vedere che cosa usano i controlli di collisione. Per un utensile di fresatura con **No holder** usano il cilindro del portautensile ricavato dalle quote dell'utensile, e il testo ne indica le dimensioni.

Per modificare un utensile del documento in questa finestra, selezionarlo nell'elenco Document e scegliere **Edit...**. L'utensile occupa l'intera finestra, con il suo disegno accanto ai campi; **‹ List** torna all'elenco. I campi si trovano nelle sezioni **Tool**, **Geometry**, **Holder**, **Cutting data** e **Details** (il gruppo di materiale e i dati di catalogo). Modificare i campi e scegliere **Apply**: i numeri, il portautensile e il nome costituiscono un unico passo di annullamento. Se uno di essi viene rifiutato, non viene memorizzato nulla e ogni valore digitato rimane. Quando si lascia l'utensile con **‹ List**, un'altra pagina o **Close**, vengono applicate anche le modifiche. **Revert** le scarta. La finestra mantiene una propria bozza; ciò che vi si digita non sovrascrive una bozza separata di Properties. Selezionare un utensile nella finestra non cambia l'oggetto mostrato in Properties.

Un utensile aperto mostra il nome, il numero utensile, i taglienti, l'angolo dell'elica, il materiale dell'utensile e il taglio al centro. Mostra anche la sporgenza e la lunghezza di riferimento che ne deriva. Un controllo del campo di serraggio avvisa quando il gambo è fuori dal campo di serraggio del portautensile. La sporgenza segue la lunghezza dell'utensile fuori dal portautensile (parte tagliente e gambo insieme) finché non si digita una misura propria. Non può mai essere maggiore di quella lunghezza: la pagina lo segnala quando un utensile più corto la riduce. La vista predefinita è un disegno laterale in scala dell'utensile.

Quando si aggiunge un utensile su una macchina con posti riservati, la finestra mostra lo stesso numero utensile successivo che viene assegnato da **Add tool**. Una macchina i cui posti per la sonda sono tutti occupati riceve un rifiuto che dice che cosa fare. Se la velocità dell'utensile è fuori dal campo di giri del mandrino della macchina montata, la finestra e lo strumento MCP `add_tool` avvisano subito. La verifica della macchina indica il rimedio: modificare la velocità dell'utensile o applicare i dati di taglio.

È ancora possibile selezionare un utensile del documento nel browser per modificarne le impostazioni in Properties. **Edit tool shape** apre la finestra esistente della forma; se Properties mostra un altro utensile, passa prima a questo utensile per modificarne la forma. Le modifiche e le importazioni entrano nella cronologia di annullamento. Una modifica della geometria può rendere obsolete le lavorazioni che usano l'utensile. Generare di nuovo quelle lavorazioni prima del post-processing.

L'origine **Catalog** nella finestra della libreria utensili offre utensili integrati. Scegliere **Add** accanto a una voce disponibile per copiarla nel documento. La copia può poi essere modificata. La sezione **Details** dell'editor memorizza il gruppo di materiale, il codice articolo, il fornitore, il rivestimento e le note; l'angolo dell'elica si trova nella sezione **Geometry**. Accompagnano l'utensile in un progetto e in una libreria. L'importazione abbina gli utensili per nome, non per codice articolo.

Un maschio per filettare memorizza il proprio senso. L'editor del maschio ha una casella di controllo **Left-hand tap**. Il suggerimento della riga dice che un post che non dichiara `leftHandTapping` rifiuta questo maschio durante il post-processing. Gli utensili più vecchi sono destrorsi. Il post Haas scrive una maschiatura rigida sinistrorsa come G74 sotto M04. Ogni altro post integrato non scrive alcun ciclo di maschiatura sinistrorsa, quindi CamCraft rifiuta su di esso un maschio sinistrorso durante il post-processing, prima che venga scritto qualsiasi file NC. Il messaggio indica il nome della lavorazione: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. L'output destrorso è invariato. Il senso accompagna l'utensile nei progetti, nelle librerie di utensili e nell'annullamento.

Una fresa memorizza inoltre il proprio senso di taglio (destro o sinistro). Ogni tipo di utensile che fa ruotare un mandrino ha una riga **Left-hand cutter (M4)**. Una fresa sinistrorsa genera `M4` nel post. Un post che non può invertire il mandrino rifiuta una fresa sinistrorsa, indicandone il nome, sia alla creazione sia durante il post-processing. Un cambio del senso di taglio rende obsolete le lavorazioni che usano l'utensile. Un progetto con una fresa sinistrorsa richiede la versione 83 o successiva del file di progetto.

Scegliere **Edit tool shape** per aprire `Tool shape: <name>`. La libreria dei portautensili viene per prima, seguita dalle schede **Body** e **Profile**. Le importazioni di corpi e i profili disegnati si modificano lì; Properties conserva le impostazioni dell'utensile. **Close** chiude la finestra della forma e conserva l'utensile.

L'anteprima laterale disegna le fasce del portautensile usate dal controllo di collisione. Per un portautensile predefinito della macchina che non è stato modificato, include il limite minimo prudenziale del cilindro da parametri, usato dai controlli. La vista 3D del corpo compare mentre un pulsante Pick è attivo per la selezione di una punta o di un asse.

L'anteprima 3D della finestra della libreria utensili disegna le scanalature elicoidali su ogni utensile con una parte tagliente: le frese cilindriche, a sfera e toriche, la fresa a cono (per smusso), le frese per sedi di chiavetta, per scanalature a T, a coda di rondine e lollipop, la fresa di forma, le frese per filettare, la punta da trapano elicoidale e il maschio per filettare. Il numero di taglienti e l'angolo dell'elica provengono dall'utensile. Gli utensili da tornio, la sonda, l'elettrodo e gli utensili a fascio e a filo conservano un semplice modello di rivoluzione. Le scanalature sono solo una rappresentazione grafica: i controlli di collisione, di sovrataglio e di verifica, la simulazione e i percorsi dell'utensile conservano l'intero inviluppo di rivoluzione dell'utensile. Un tema colora il portautensile, il gambo e le scanalature con le chiavi `tool_model_holder`, `tool_model_shank` e `tool_model_flute`.

Un **Waterjet nozzle** è un tipo di utensile per macchine a getto d'acqua (vedere [Tipi di macchina](@/guide/check-and-post/machines.md)).

Le **frese per scanalature a T, per sedi di chiavetta e a coda di rondine** eseguono il taglio di un sottosquadro, con una lavorazione [Sottosquadro di scanalatura](@/guide/operations/operations-2d.md#slot-undercut). Il diametro è quello della testa, la lunghezza dei taglienti è l'altezza della testa, e il diametro e la lunghezza del gambo sono quelli del collo. Una fresa a coda di rondine ha anche un **Flank angle**, l'angolo tra la sua faccia inferiore e il suo fianco, e un **Corner radius**, il raggio di arrotondamento sugli spigoli della punta. La testa ha la larghezza massima all'equatore di quello spigolo, un raggio di arrotondamento sugli spigoli sopra la punta; un raggio di arrotondamento sugli spigoli pari a 0 è uno spigolo vivo. La geometria del sottosquadro, i controlli di sovrataglio e la simulazione del grezzo leggono il raggio di arrotondamento sugli spigoli, e l'editor dell'utensile lo mostra.

Una **Lollipop cutter** ha una testa sferica su un collo più stretto. Il diametro è quello della sfera. La lunghezza dei taglienti indica dove il collo lascia la sfera, non l'altezza della sfera: la sfera continua fino a un diametro sopra la punta. Una sfera da 10 mm con un collo da 4 mm accetta una lunghezza dei taglienti da 5 mm a circa 9.583 mm; una lunghezza dei taglienti di 10 mm viene rifiutata. Il diametro e la lunghezza del gambo sono quelli del collo, e la fresa dichiarata deve contenere l'intera sfera. I controlli di sovrataglio e la simulazione del grezzo valutano l'intera sfera.

**Centre cutting** indica se la fresa può eseguire una penetrazione nel materiale. Impostarlo in base alle specifiche dell'utensile reale. Gli utensili di tornitura hanno anche impostazioni di orientamento o dello spigolo azzerato. Queste descrivono il punto azzerato a contatto sulla macchina; vedere [Tornitura](@/guide/operations/operations-turning.md).

### Utensili da tornio del catalogo

I cinque utensili da tornio del catalogo integrato (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` e `TD-1732-60`) dichiarano il metallo duro come materiale dell'utensile, quindi per essi sono disponibili i suggerimenti dei dati di taglio. `TN-1600-0R8` parte da 2500 rpm, valore che rientra nel limite del mandrino del Tormach 15L Slant-PRO, quindi una prima lavorazione di sfacciatura su quella macchina supera il post-processing.

## Dati di taglio per legno e materie plastiche

Nella scheda **Feeds** di una lavorazione, aprire **Cutting data** e selezionare **Workpiece material**. Le scelte comprendono **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** e **HDPE**. L'elenco contiene anche il metallo **Copper (C11000)**, con le proprie righe di dati di taglio. Indicare anche **Tool material** e **Flutes** dell'utensile. Il suggerimento mostra la velocità di taglio, l'avanzamento per dente, i giri del mandrino (rpm) e l'avanzamento. **Apply suggestion** scrive il mandrino e l'avanzamento come un'unica modifica annullabile; prima applicare o annullare le eventuali altre modifiche nella pagina della lavorazione.

Per esempio, per una tasca in compensato con una fresa a candela in metallo duro, selezionare Plywood, Carbide e il numero effettivo di taglienti della fresa. Prima di applicare, leggere il numero di giri e l'avanzamento suggeriti ed eventuali note sui limiti della macchina. Le tabelle dei materiali per router usano il diametro della fresa per scegliere l'avanzamento per dente. Un limite del mandrino modifica il numero di giri suggerito e ricalcola l'avanzamento a quel numero di giri per mantenere l'avanzamento per dente; l'indicazione a schermo segnala quando questo avviene. Questi sono valori suggeriti di partenza: verificarli con le specifiche della fresa e della macchina.

Se manca il materiale, il materiale dell'utensile o il numero di taglienti, viene mostrato **No suggestion** con il motivo. Fornire il dato indicato; CamCraft non lo indovina. Il gruppo **Cutting data** dell'editor utensile dispone anche di **Add material row** per memorizzare il proprio numero di giri e avanzamento per ogni materiale. **Apply** salva queste righe. Un materiale ripetuto, oppure un numero di giri o un avanzamento non positivo, viene rifiutato con un messaggio che indica il nome dell'utensile. Le righe e la scelta del materiale vengono trasferite insieme al progetto.

## Ricette

Nella finestra Tool library, la sezione **Cutting data** di un utensile aperto contiene una ricetta per ogni materiale da lavorare. Una ricetta è costituita dalla velocità di rotazione del mandrino e dall'avanzamento dell'utensile per quel materiale. La sezione lo spiega in alto. La riga del materiale del grezzo è contrassegnata da una stella. Ogni riga mostra anche la velocità di taglio e l'avanzamento per dente che derivano dalla sua velocità di rotazione e dal suo avanzamento.

- **Add material…** aggiunge una riga per un materiale per il quale l'utensile non ha ancora una riga.
- **Suggest feeds and speeds** compila una riga (avanzamento e velocità) in base alle tabelle dei dati di taglio.
- **Copy recipes from tool…** copia le righe di un altro utensile.

Scegliere **Apply** per conservare le righe. Verificare ogni valore suggerito con le specifiche della fresa e della macchina.

<a id="holders-and-profiles"></a>

## Portautensili e profili

Un utensile di fresatura senza un corpo personalizzato usa il cilindro del portautensile definito dal suo diametro e dalla sua lunghezza. La scheda **Profile** dell'editor offre **Draw holder** e **Draw cutter**. Un profilo personalizzato del portautensile è una tabella di posizioni assiali, raggi e raggi d'arco facoltativi. Scegliere **Apply profile** per memorizzarlo. **Draw cutter** modifica il contorno della fresa, del collo e del gambo; scegliere **Apply cutter** per memorizzare tale contorno.

La **Holder library**, sotto il profilo del portautensile, offre portautensili integrati BT30, BT40, CAT40, Tormach TTS e a gambo cilindrico. Selezionare **Library holder**, impostare la lunghezza di riferimento e la sporgenza, quindi scegliere **Apply holder**. La lunghezza di riferimento va dalla linea di riferimento del mandrino al naso del portautensile. La sporgenza va dalla punta dell'utensile al naso del portautensile. Il selettore controlla che il gambo dell'utensile abbia un accoppiamento corretto con il serraggio selezionato. L'utensile memorizza il portautensile applicato con il suo nome di libreria, e le Properties mostrano il diametro e la lunghezza del portautensile di quella voce. La tabella del profilo ne mostra il contorno. Se si modifica un punto e si sceglie **Apply profile**, il portautensile diventa un profilo personalizzato.

Il portautensile di libreria è un riferimento: il nome della sua voce, la lunghezza di riferimento e la sporgenza accompagnano l'utensile. Quando una voce di libreria viene corretta, la correzione raggiunge quindi gli utensili che la richiamano per nome. Una voce sconosciuta o un accoppiamento non valido viene rifiutato con un messaggio che ne indica il nome; CamCraft non lo sostituisce con un altro portautensile. L'applicazione di un contorno invariato mantiene il riferimento. La modifica di un punto lo rende personalizzato.

**Modifica ai file non retrocompatibile:** i riferimenti ai portautensili richiedono il formato di progetto versione 70 o successiva e `.camtools` versione 4 o successiva. Le build precedenti che supportano solo il progetto versione 69 o la libreria utensili versione 3 rifiutano questi file più recenti. Una copia disegnata di vecchio tipo viene caricata come profilo personalizzato con lo stesso contorno. Un cilindro portautensile di vecchio tipo mantiene le proprie quote; nessuno dei due viene convertito automaticamente e senza avviso in un riferimento di libreria.

La libreria dei portautensili ora ha più coni e portautensili:

- Portautensili HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 e ISO30 per router, ognuno con mandrini a pinza ER e portautensili Weldon a bloccaggio laterale. Ogni cono HSK è anche un attacco mandrino che un file macchina può indicare.
- Portautensili BT50 e CAT50 con nasi ER e Weldon.
- Portautensili SK50 (da ER16 a ER50, Weldon) e mandrini a pinza ER50 sui coni BT40, CAT40, SK40, BT50, CAT50 e SK50.
- Mandrini a calettamento DIN 69882-8 su ogni cono eccetto TTS, HSK-A125 e HSK-E25. Il selettore li raggruppa in un'unica voce "<taper> Shrink", per esempio "HSK-A100 Shrink".
- Mandrini a espansione idraulica su HSK-A63, per fori da 6 a 32 mm. Il selettore mostra una sola riga, "HSK-A63 Hydraulic". Il corpo è disegnato come un unico cilindro diritto più largo del mandrino reale, quindi il controllo sbaglia per eccesso di prudenza.
- Pinze ER integrate da ER11 a ER40. Un mandrino ER integrato, una pinza e un utensile integrale integrato formano una pila utensile.

La scheda **Holders** della finestra Tool library apre la pagina **Holders**. La sua casella di ricerca, **Search taper, clamp, size or name**, cerca per cono, serraggio, misura e nome. I portautensili di libreria si trovano in una sezione comprimibile per ciascun cono; i propri portautensili sono in un elenco separato. Fare clic su un portautensile, oppure premere Enter o Space sulla riga attiva, per vederne le informazioni e gli utensili che lo usano. Un portautensile integrato non può essere modificato. Scegliere **Copy as user holder** per creare un portautensile modificabile. Un portautensile utente si apre in un modulo: cono, serraggio, campo di serraggio, lunghezza di riferimento e diametri. Un disegno mostra il naso del mandrino e il campo dei gambi. **Apply** aggiorna ogni utensile che usa il portautensile in un unico passo di annullamento. CamCraft rifiuta una modifica che rompe l'accoppiamento di un utensile e indica il nome dell'utensile.

Nel modulo, **Body diameter** è il diametro massimo dell'acciaio del corpo sotto la flangia. Solo un portautensile a calettamento consente di modificarlo: un corpo ER o Weldon è largo quanto il suo naso, quindi in quel caso modificare **Nose diameter**. **Largest diameter** è di sola lettura e mostra il valore del disegno: la flangia o il corpo, a seconda di quale sia più largo. Un portautensile a calettamento il cui corpo è coperto dalla flangia non può essere riletto con un corpo più piccolo del suo acciaio: il modulo e lo strumento MCP `edit_user_holder` lo rifiutano indicandone il nome, oppure il portautensile si apre nell'editor dei componenti.

**Export…** scrive i portautensili utente del documento in un file di portautensili (`.camcomponents`). **Import…** legge un file di questo tipo e aggiunge i suoi portautensili come portautensili utente del documento, in un unico passo di annullamento. Gli strumenti MCP `export_holders` e `import_holders` fanno lo stesso.

Il modulo di un portautensile utente consente anche di modificare il contorno punto per punto. **Edit outline…** apre la griglia **Outline points**: una riga per ogni punto, con il relativo **Height** e **Radius** in mm, e un cestino per rimuoverlo. **Add point** aggiunge una riga e **Cancel outline** annulla la modifica. Ogni cella accetta una lunghezza da 0 a 1000 mm; un valore che non è una lunghezza, o che è fuori da tale intervallo, viene rifiutato con un messaggio che indica il nome della cella (per esempio "Point 3 radius must be from 0 to 1000 mm") e non modifica nulla. I due punti sull'asse, e qualsiasi punto la cui rimozione ne lascerebbe meno di tre, non hanno il cestino. **Apply outline** acquisisce anche un valore che si sta ancora digitando; è un unico passo di annullamento e aggiorna ogni utensile che usa il portautensile. **Import model (STEP)…** ricava il contorno da un file `.step` o `.stp`. Per un portautensile che serra (una pinza ER, un foro Weldon o un foro a calettamento), il contorno deve coprire il portautensile dalla faccia del naso fino alla linea di riferimento, e su tale tratto il suo raggio deve essere maggiore del raggio del gambo più grande che il portautensile serra. Un contorno o un corpo STEP che si trova all'interno del foro di serraggio viene rifiutato con un messaggio che ne indica il nome, l'altezza e il raggio, e non viene applicato nulla. Entrambi i pulsanti sono disabilitati mentre i campi contengono modifiche non applicate.

Verificare le quote sul complesso reale. Una voce di libreria non misura il portautensile installato sulla propria macchina.

<a id="imported-and-modular-tool-bodies"></a>

## Corpi utensile importati e modulari

Aggiungere l'utensile prima di importare un corpo. In **Body**, scegliere **Import body…** e selezionare un modello STEP, STL o OBJ di portautensile o di complesso. Per un utensile da mandrino, impostare **Tool axis (model direction, tip to spindle)** e **Tip offset (model origin above the tip)**. **Pick tip** e **Pick axis** consentono di definirli dall'anteprima. Scegliere **Apply body** per salvare il posizionamento. L'orbita, lo zoom e le selezioni modificano l'anteprima fino all'applicazione.

Un portautensile di tornitura usa le direzioni radiale e del mandrino e un punto di punta nel sistema di riferimento di tornitura. Per una sbarra di alesaggio si può scegliere il sistema di riferimento del corpo. Controllare l'anteprima e le eventuali impostazioni della zona dell'inserto prima di applicare il corpo.

Un corpo importato può contenere più pezzi modulari. La sezione **Assembly** elenca ogni pezzo e i suoi sistemi di coordinate con nome. Scegliere **Attach piece…** per aggiungere un adattatore o un'unità di serraggio STEP, STL o OBJ. I campi **Target CSYS** e **Piece CSYS** lasciati vuoti richiedono un accoppiamento automatico tra un'unica coppia `MCS` e `CSW` secondo ISO 13399. Per risolvere un accoppiamento ambiguo, scegliere **Target piece** e inserire i nomi dei due sistemi di coordinate. L'elenco dei pezzi usa indici che partono da zero. **Remove** rimuove un pezzo come modifica annullabile; non può rimuovere l'ultimo pezzo.

STL e OBJ non contengono i sistemi di coordinate con nome di STEP. Se l'assemblaggio automatico non dispone di sistemi di riferimento adatti, usare modelli STEP adatti che contengano sistemi di coordinate con nome oppure le opzioni di posizionamento esplicito disponibili tramite [MCP](@/guide/automate/mcp.md). CamCraft rifiuta gli accoppiamenti mancanti o ambigui invece di tirare a indovinare. Il corpo combinato viene salvato con il progetto e con la libreria utensili.

**Clear body** rimuove un corpo applicato. Un utensile di fresatura torna quindi al cilindro del suo portautensile. Un utensile di tornitura senza corpo non ha un portautensile che venga verificato. Leggere gli avvisi della lavorazione e i [rifiuti](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Componenti e pile dell'utensile

Un utensile può essere costruito da componenti: per esempio un portautensile, una pinza e un corpo fresa, oppure un portautensile da tornio e un inserto. L'elenco dei componenti che costituiscono un utensile è la sua pila di componenti. Il documento contiene una tabella dei componenti condivisi. La modifica di un componente aggiorna in un unico passo di annullamento ogni utensile che lo usa, e le lavorazioni di quegli utensili diventano Stale. CamCraft rifiuta, indicandone il nome, l'eliminazione di un componente usato da un utensile e una pila i cui pezzi non hanno un accoppiamento corretto.

CamCraft legge i codici inserto ISO 1832 e i codici portautensile ISO 5608. Verifica l'accoppiamento tra un inserto e la sede di un portautensile e quello tra un gambo e un attacco. Ogni mancata corrispondenza ha un motivo indicato per nome.

Nella finestra Tool library:

- La scheda **Tool** mostra la **Component stack** dell'utensile. **Apply stack** la applica in un unico passo di annullamento. **Detach to standalone tool** mantiene l'utensile senza i suoi collegamenti ai componenti.
- La pila mostra la lunghezza di riferimento (gauge length), il diametro di taglio e il raggio di arrotondamento sugli spigoli dell'intera pila. **Swap** mette al posto di un pezzo un altro pezzo con un accoppiamento compatibile, in un unico passo di annullamento.
- La sorgente **My library** mostra la propria libreria di componenti e la tabella dei componenti del documento. **Show compatible parts** mostra solo i pezzi che hanno un accoppiamento compatibile con il pezzo selezionato.
- L'editor del componente modifica il nome, il codice inserto e la lunghezza di riferimento (gauge length) del portautensile. Il suo **Apply** aggiorna in un unico passo di annullamento ogni utensile costruito a partire dal pezzo.

Le frese per fresatura a spianare e le frese a candela a inserti con più sedi prendono l'intera scheda utensile dai componenti del documento: taglienti, lunghezza dei taglienti, taglio al centro, materiale dell'utensile e righe di taglio. Una sola modifica dell'inserto condiviso aggiorna ogni utensile di questo tipo.

Anche una sbarra di alesaggio in una bussola VDI con foro cilindrico o Weldon costituisce un utensile di tornitura. La pila si trova sulla stazione assiale, l'orientamento è ricavato dal verso (destro o sinistro) della sede e dell'inserto, e la barra appoggia sulla battuta del foro dichiarata dalla bussola, oppure si trova alla sporgenza dichiarata per la barra stessa. La sporgenza è il valore **Stick-out** della riga della barra: la distanza dalla faccia anteriore del foro al punto di taglio. Funziona anche in un foro passante senza battuta; in tal caso una battuta dichiarata limita solo la profondità a cui può arrivare la barra. Una sporgenza dichiarata prevale sulla battuta del foro, e anche un adattatore in un foro può dichiararne una. I valori della pila mostrano la sporgenza e il suo rapporto con il diametro della barra. Le fasce della distanza di sicurezza sono lette sui corpi dell'intera pila, bussola e barra insieme, con la barra alla sua sporgenza dichiarata. Una sporgenza pari o inferiore a 0, che non lascia alcun tratto di gambo nel foro o che spinge il gambo oltre la battuta del foro viene rifiutata con un messaggio che la nomina. Un foro che non corre lungo l'asse della bussola, un blocco VDI e una pila in cui un componente ha un corpo da tornio e un altro non ne ha vengono rifiutati con un messaggio che li nomina; vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

CamCraft avvisa anche, senza bloccare nulla, quando una barra o un adattatore in un foro cilindrico o Weldon sporge più di 4 x il diametro del suo gambo (D), o quando nel foro sono serrati meno di 3 x D del suo gambo. Questi sono i limiti consigliati che CamCraft indica per una sbarra di alesaggio in acciaio. La pila mostra l'avviso (per esempio "overhang 4.6 x D exceeds 4 x D"), e la risposta MCP `get_tool_assembly` fornisce un elenco `warnings` per quella sede. Un gambo senza diametro noto non riceve alcun avviso. Verificare i limiti reali del produttore per la propria barra.

Un utensile di tornitura può essere costruito da un portautensile da tornio o da una sbarra di alesaggio e da un inserto. La **Component stack** propone i portautensili da tornio e gli inserti che hanno con essi un accoppiamento compatibile. Mostra il raggio di punta, l'orientamento e il cerchio inscritto. La pila fornisce la punta riferita al centro del raggio di punta, l'orientamento (da 1 a 8), il raggio di punta e un unico corpo per la distanza di sicurezza per l'intera pila. Una modifica dell'inserto aggiorna ogni utensile che lo usa.

Il progetto salva la sua tabella dei componenti e la pila di componenti di ogni utensile (versione del file di progetto 84). I propri componenti si trovano nella libreria di componenti dell'utente, `components.camcomponents`, accanto ai portautensili integrati e agli utensili iniziali. **Save to My library** vi aggiunge un componente. Una modifica nella libreria entra in un progetto solo quando si sceglie **Sync from library**, che è un unico passo di annullamento. L'apertura di un progetto non applica mai da sola una modifica della libreria.

La libreria di componenti conserva anche, come voci facoltative, le caratteristiche dell'utensile di fresatura di un componente e i dati di impiego di un inserto. **Sync from library** copia nel documento i valori dichiarati dalla voce della libreria, tramite la stessa modifica del componente e in un unico passo di annullamento con gli utensili che ne dipendono. Una voce di libreria meno recente che omette un campo mantiene il valore del documento. La libreria continua a rifiutare un corpo da tornio e un record mesh.

**My library** mostra "My library is empty" e indica il percorso in cui il primo salvataggio creerà il file, finché quel file non esiste. **Change location…** su quella riga apre una finestra di selezione cartella e sposta **My library** in una cartella a scelta; **Default location** torna indietro. La scelta viene mantenuta dopo un riavvio. CamCraft controlla prima la nuova cartella: un percorso relativo, una cartella mancante o un file di libreria in essa che non si riesce a leggere viene rifiutato con "My library location not changed: ..." e la vecchia posizione resta. Una nuova cartella senza un file di libreria riceve una copia delle voci dell'utente; il vecchio file non viene toccato.

**Body from file…** nell'editor del componente imposta il corpo di un componente da un file STEP, STL o OBJ, in un unico passo di annullamento in cui ogni utensile costruito a partire dal componente viene derivato di nuovo. Scegliere il tipo di verifica del corpo, Spindle o Lathe. Un file STEP porta con sé i propri sistemi di riferimento ISO 13399; per un file STL o OBJ il gruppo **Mesh body** richiede un nome, un'origine, un asse Z e un asse X per ogni sistema di riferimento (**Add frame**, **Remove frame**). Il gruppo mostra il nome del file memorizzato e i sistemi di riferimento come testo di sola lettura. Un rifiuto compare sulla riga di errore dell'editor con il prefisso "mesh body not set:". Una modifica manuale del corpo elimina la registrazione del file. Nella versione per browser il pulsante è disabilitato, come lo è **Attach piece…**.

Gli agenti usano gli stessi comandi tramite `list_tool_components` e gli altri strumenti di [MCP](@/guide/automate/mcp.md).

## Ricette per torcia al plasma

Una torcia al plasma può contenere ricette di dati di taglio per un materiale e per uno spessore esatto della lamiera grossa. Una ricetta memorizza l'avanzamento di taglio, il solco di taglio e i dati facoltativi di sfondamento e di altezza. I progetti, le librerie utensili e le definizioni utensile di MCP conservano queste righe. La pagina dell'utensile le conserva, ma non le mostra come semplici righe di materiale né offre ancora un editor di ricette.

La ricetta memorizzata non modifica ancora la lavorazione né il programma postprocessato. Vedere [Ricette torcia memorizzate](@/guide/operations/operations-plasma.md#stored-torch-recipes) per i campi, la convalida e i limiti attuali.

## Importazione ed esportazione

**Export library…** scrive tutti gli utensili del documento in un file `.camtools`, in una tabella utensili `.csv` Tormach PathPilot o in una libreria `.TCM` Hurco WinMax (in base al filtro di salvataggio o all'estensione scelta). Se il nome file scelto non ha estensione, CamCraft aggiunge `.camtools`. Il formato nativo è JSON con `format: "camcraft-tools"`, un campo `version`, `units: "mm"` e un array `tools` di record `{name, definition}`. Il programma di scrittura seleziona la versione richiesta dai dati utensile memorizzati; una libreria con riferimenti a portautensili richiede almeno la versione 4. Una libreria con una fresa sinistra richiede la versione 7. La versione 8 contiene i componenti e le pile degli utensili. L'importazione aggiunge i componenti degli utensili nello stesso passo di annullamento e riutilizza un componente con lo stesso contenuto. Rifiuta un componente diverso con lo stesso id. Le lunghezze in `.camtools` restano in millimetri anche quando la visualizzazione usa i pollici. I numeri utensile del controllo appartengono al documento e non vengono memorizzati nelle definizioni `.camtools`.

**Import library…** accetta file `.camtools` o `.json` in questo formato nativo, tabelle utensili per fresatrice `.csv` di Tormach PathPilot e librerie utensili `.TCM` di Hurco WinMax. Accetta anche un semplice array JSON di record `{name, definition}`, come gli utensili elencati da MCP `get_job`. La sola estensione `.json` non rende compatibile la libreria di un produttore. I formati di libreria di Fusion e HSMWorks non sono supportati.

Scegliere la modalità di importazione prima di aprire il file:

| Modalità | Effetto |
| --- | --- |
| **Add (rename duplicates)** | Mantiene gli utensili esistenti. Salta un utensile identico. Rinomina un utensile diverso con un nome già usato in `Name (2)`, poi con il successivo suffisso libero. |
| **Update same-named** | Aggiorna sul posto gli utensili con nomi corrispondenti. Mantiene i loro numeri del controllo e i riferimenti delle lavorazioni. Aggiunge i nomi nuovi. |
| **Replace library** | Aggiorna i nomi corrispondenti e aggiunge i nomi nuovi. Rimuove gli utensili del documento assenti dal file, a meno che una lavorazione ne usi uno. |

**Import tool holders** (in **Settings > Tools and import**; il menu **Import…** contiene un collegamento) stabilisce se i corpi importati accompagnano gli utensili. È selezionata per impostazione predefinita e viene memorizzata come preferenza dell'utente. In modalità Add, deselezionandola si aggiungono record di utensili senza corpo. In modalità Update o Replace, deselezionandola si mantiene il portautensile esistente del documento; anche un file senza corpo mantiene quel portautensile. Il portautensile mantenuto deve consentire l'accoppiamento con l'utensile in arrivo. Un cambiamento del corpo dovuto all'importazione può rendere le lavorazioni non aggiornate.

La stessa sezione dell'app desktop ha una riga **cadmpeg program**: il percorso completo del programma di conversione cadmpeg per i file CAD nativi. Lasciarlo vuoto per cercare in PATH. Un percorso deve essere assoluto; un percorso rifiutato viene indicato nella riga di stato e non modifica nulla. Nessun formato nativo viene ancora convertito tramite questo programma.

L'intero file e l'importazione prevista vengono controllati prima di qualsiasi modifica. Un'importazione è un unico passaggio di annullamento. Il risultato indica quali utensili sono stati aggiunti, rinominati, saltati, aggiornati, sostituiti o rimossi e quali portautensili sono arrivati. Vedere [CLI](@/guide/automate/cli.md) e [MCP](@/guide/automate/mcp.md) per lo scambio senza interfaccia grafica.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tabelle utensili della macchina (Tormach PathPilot e Hurco WinMax)

CamCraft importa ed esporta le tabelle utensili del controllo numerico, in modo che i numeri utensile e i diametri del lavoro corrispondano a quelli della macchina o del simulatore senza dover ridigitare ogni riga.

### Tormach PathPilot (.csv)

**Portare gli utensili da PathPilot in CamCraft:**

1. Sul controller PathPilot (o su PathPilot Hub), aprire la scheda **Offsets** e scegliere **Export**.
2. Digitare un nome file e salvare il file `.csv`. Su una macchina, copiare il file su un'unità USB dalla scheda **File**.
3. In CamCraft, fare corrispondere le unità del documento (**mm** o **Inches**) alle unità della macchina PathPilot (oppure passare `"units"` nelle chiamate MCP/script).
4. Aprire **Tool library**, scegliere una modalità di importazione (usare **Replace library** se si sostituisce un set di utensili esistente che ha in comune dei numeri `T`) e scegliere **Import library…** per selezionare il file `.csv`.

CamCraft legge da ogni riga compilata il numero utensile (1–1000), il diametro, la descrizione e i token facoltativi (`R:` raggio di arrotondamento sugli spigoli, `loc:` lunghezza del tagliente, `<n>FL` numero di taglienti, materiale e numero Tormach `[part]`). Mantiene il campo PathPilot `Description` come nome dell'utensile e salta le sedi utensile vuote. I valori `Z offset` di PathPilot sono segnaposto della macchina e non vengono considerati come sporgenza dell'utensile; i valori `Max RPM` negativi (come `-2.0` su una sonda) sono indicatori, non valori di velocità di rotazione del mandrino. Completare in CamCraft i campi mancanti, come i taglienti, la lunghezza del tagliente, le velocità/gli avanzamenti e la geometria del portautensile, prima di generare il percorso dell'utensile.

**Inviare gli utensili CamCraft a PathPilot Hub o alla macchina:**

1. Assegnare a ogni utensile il numero del controllo numerico che si vuole emettere nel programma (`1`–`1000`). Durante il post-processing, CamCraft scrive questi numeri utensile del controllo numerico come `T<n>` (e le correzioni lunghezza utensile come `H<n>`).
2. In **Tool library**, scegliere **Export library…** e salvare con estensione `.csv` (usando le unità del documento corrispondenti alla macchina PathPilot o al profilo Hub). CamCraft scrive la riga di intestazione richiesta `Mill Tool Table` e le colonne `Tool number,Description,Z offset,Diameter,...` con le correzioni lunghezza utensile azzerate.
3. In PathPilot o PathPilot Hub, aprire la scheda **Offsets**, scegliere **Import** e selezionare il file `.csv` esportato, in modo che il simulatore o la macchina contenga gli stessi numeri utensile e diametri del programma `.nc` generato dal post. Prima di tagliare, rilevare per contatto le correzioni lunghezza utensile in Z oppure inserirle sul controllo numerico.

### Hurco WinMax (.TCM)

**Import library…** legge anche le librerie utensili XML `.TCM` di Hurco WinMax, conservando i numeri utensile, i nomi, i diametri, il numero di taglienti, le lunghezze del tagliente e dell'utensile, gli angoli, i raggi di punta, il passo delle filettature, i nomi dei produttori e `AbsoluteGaugeLength` (come lunghezza di riferimento del portautensile). I codici `ToolType` di Hurco vengono associati rigorosamente ai tipi di utensile di CamCraft; qualsiasi tipo di utensile WinMax per cui CamCraft non ha un tipo corrispondente (come frese per sedi di chiavetta, frese a coda di rondine, frese a raggio concavo per arrotondare gli spigoli o lamatori posteriori) viene rifiutato, indicandone il nome, anziché essere indovinato.

**Export library…** con estensione `.TCM` scrive un file XML UTF-8 con BOM e terminazioni di riga CRLF, contenente solo i campi della geometria utensile gestiti da CamCraft. Lo stato del controllo numerico (`UsedTime`, `Flags`, `GeometryFlags` e gli indici degli offset della sonda) viene omesso, in modo che l'importazione in WinMax non azzeri la vita utensile o i dati della sonda. L'accettazione di file `.TCM` parziali esportati su un controllo numerico WinMax 9.01 deve ancora essere verificata sulla macchina.

Ciò che il file riporta come `AbsoluteGaugeLength` dipende dal portautensile dell'utensile:

| Portautensile | `AbsoluteGaugeLength` |
| --- | --- |
| Nessun corpo del portautensile | La lunghezza del portautensile dell'utensile, come inserita nell'utensile |
| Portautensile di libreria (scelto, o quello predefinito della macchina) | La lunghezza di riferimento della libreria |
| Corpo portautensile da tornio (una sbarra di alesaggio) | La lunghezza del portautensile dell'utensile, come inserita nell'utensile |
| Profilo del portautensile disegnato, corpo del portautensile importato, pila di componenti | Nessun file: l'esportazione rifiuta l'utensile |

Un portautensile disegnato o importato, o una pila di componenti, non indica una lunghezza di riferimento, e non si sa che cosa faccia un controllo numerico WinMax con un utensile privo di tale elemento. L'esportazione rifiuta un utensile di questo tipo, indicandone il nome, e non scrive alcun file. Esportarlo in `.camtools`, che conserva il portautensile intero.

L'esportazione rifiuta anche un utensile il cui diametro del portautensile non può essere riportato nel file: l'importazione assegna a un utensile con una lunghezza di riferimento un portautensile di diametro doppio rispetto a quello del gambo, di almeno 20 mm. Un portautensile più largo, come un portautensile di libreria, viene rifiutato indicandone il nome; usare `.camtools` per conservarlo.

## Numerazione degli utensili

**Tool number** imposta il numero che identifica l'utensile per il controllo numerico della macchina. Zero indica la posizione dell'utensile nell'elenco utensili del documento, a partire da uno. Un numero esplicito deve essere compreso tra 1 e 99999. Una macchina può dichiarare un limite del controllo numerico più basso (`tooling.max_tool_number`, vedere [Macchine](@/guide/check-and-post/machines.md)); ogni post rifiuta un numero utensile superiore a tale limite. Il numero utensile fornisce la parola `T` emessa dal post e il numero della correzione lunghezza utensile, dove il post ne usa uno. Gli utensili importati da una tabella PathPilot `.csv` o Hurco `.TCM` mantengono i numeri del controllo numerico del file (`T<n>`) e l'importazione è un unico passaggio annullabile.

Due utensili diversi non possono usare lo stesso numero esplicito. Un controllo successivo del post rileva anche un conflitto tra un numero esplicito e un numero automatico basato sulla posizione nell'elenco. Il controllo si applica agli utensili usati su ciascuna macchina, compresi gli utensili usati da piazzamenti diversi su quella macchina. Prima del post-processing, assegnare numeri distinti che corrispondano alla tabella utensili della macchina reale.

## Rifiuti comuni

| Messaggio o condizione | Azione |
| --- | --- |
| `the document has no tools to export` | Aggiungere un utensile prima di esportare. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versione non supportata o unità non supportate | Usare un file `.camtools`, PathPilot `.csv` o Hurco `.TCM` valido. Mantenere intatta la riga 1 di PathPilot. |
| Un utensile compare due volte, non ha un nome o ha dimensioni non valide | Correggere il record indicato. Le dimensioni devono essere finite e valide per il tipo di utensile. |
| Il tipo di utensile Hurco non ha un tipo di utensile CamCraft | Rimuovere o convertire il tipo di utensile Hurco non supportato indicato (per esempio fresa per sedi di chiavetta, a coda di rondine o lamatore posteriore). |
| `tool number T<n> is already '<other>'s` | Usare la modalità **Replace library** o rinumerare prima l'utensile del documento in conflitto. |
| `nothing to import` | Ogni utensile importato corrisponde già al documento. Non è necessaria alcuna modifica. |
| `replace would remove tool` | Mantenere quell'utensile nella libreria o assegnare un altro utensile alla lavorazione indicata. |
| Un corpo mantenuto o importato non consente l'accoppiamento | Correggere le quote o il posizionamento dell'utensile e del corpo. L'importazione non applica nulla. |
| Un vincolo di assieme è assente o ambiguo | Fornire le terne di riferimento richieste e selezionare i sistemi di coordinate indicati, quello di destinazione e quello del componente da accoppiare. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Usare il post Haas, che scrive un maschio sinistro come G74. Con ogni altro post, usare un maschio destro o eseguire la filettatura in un altro modo. |
| `would both post as T` | Assegnare ai due utensili indicati numeri del controllo numerico distinti. |

Questi controlli non sostituiscono la misurazione, una tabella utensili macchina corretta o la [prova del programma](@/guide/fundamentals/proving-out.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
