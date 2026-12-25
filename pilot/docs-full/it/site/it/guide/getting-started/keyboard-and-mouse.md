+++
title = "Tastiera e mouse"
description = "Tutte le scorciatoie da tastiera e i gesti del puntatore, per Windows, Linux e macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina elenca i tasti e i gesti del puntatore che CamCraft associa oggi. Ogni riga è stata verificata sul codice. I tasti usano il tasto comando della piattaforma: Ctrl su Windows e Linux, Cmd su macOS. Dove una riga indica **Control**, il tasto è il tasto Control fisico su ogni piattaforma, non Cmd. Tutto ciò che non è in una tabella si trova in [Non ancora associato](#not-bound-yet).

## File e Modifica

| Azione | Windows/Linux | macOS |
|---|---|---|
| Nuovo documento | Ctrl+N | Cmd+N |
| Aprire un modello | Ctrl+I | Cmd+I |
| Aprire un progetto | Ctrl+O | Cmd+O |
| Salvare | Ctrl+S | Cmd+S |
| Salvare con nome | Ctrl+Shift+S | Cmd+Shift+S |
| Postprocessare il programma | Ctrl+P | Cmd+P |
| Uscire | Ctrl+Q | Cmd+Q (la voce Quit del menu dell'app fa lo stesso) |
| Annullamento | Ctrl+Z | Cmd+Z |
| Ripetere | Ctrl+Y o Ctrl+Shift+Y | Cmd+Y o Cmd+Shift+Y |
| Copiare la lavorazione selezionata | Ctrl+C | Cmd+C |
| Incollare la lavorazione copiata | Ctrl+V | Cmd+V |
| Eliminare l'elemento selezionato | Delete | Fn+Delete (il tasto di cancellazione in avanti; non verificato su hardware) |
| Confermare un valore digitato (campi dei parametri e del budget STEP) | Enter | Enter (Return) |

Nuovo, apri, salva, post, esci, copia, incolla ed elimina non fanno nulla mentre un campo di testo ha la tastiera, quindi una lettera digitata non apre mai una finestra di dialogo. Annulla e ripeti funzionano ovunque.

Anche i tasti che modificano il documento dietro una finestra (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P e I) non hanno effetto mentre è aperta una finestra di libreria, editor, impostazioni o richiesta, come la Tool library, e la riga di stato indica quale finestra trattiene il tasto; i tasti di File (New, Open, Save, Post, Quit) continuano a funzionare.

## Finestre e richieste di conferma

Escape chiude la finestra in cima a una pila: **Tips**, **Keyboard shortcuts**, **Panel setups**, l'immissione **Set API key** e finestre simili. Una pressione chiude una sola finestra, mai quella sottostante, ed Escape attende finché è aperta una richiesta di conferma. La chiusura dell'immissione **Set API key** non memorizza nulla.

Enter non risponde mai a una richiesta che chiede una decisione. In **Unsaved changes**, fare clic su **Save**, **Don't Save** o **Cancel**; nella richiesta di sovrascrittura, fare clic su **Save As**, **Overwrite** o **Cancel**. Escape e il pulsante di chiusura equivalgono a **Cancel**.

## Lavorazioni

| Azione | Windows/Linux | macOS |
|---|---|---|
| Generare la lavorazione selezionata | Ctrl+G | Cmd+G |
| Simulare | Ctrl+M | Cmd+M |
| Cercare comandi (fuori da un campo di testo) | S | S |

## Vista

| Azione | Windows/Linux | macOS |
|---|---|---|
| Inquadrare l'intera scena | F | F |
| Passare tra prospettiva e proiezione ortografica | P | P |
| Ruotare la vista di 15 gradi | Tasti freccia: Left, Right, Up o Down | Uguale |
| Ruotare la vista di 90 gradi | Shift con un tasto freccia | Uguale |
| Ingrandire o ridurre di un fattore 1.25, rispetto al centro della vista | PageUp o PageDown | Uguale |
| Misurare gli elementi geometrici: attivare o chiudere (fuori da un campo di testo) | I | I |
| Aumentare la scala dell'interfaccia | Ctrl+Plus o Ctrl+Equals | Cmd+Plus o Cmd+Equals |
| Ridurre la scala dell'interfaccia | Ctrl+Minus | Cmd+Minus |
| Ripristinare la scala dell'interfaccia | Ctrl+0 | Cmd+0 |

## Mouse nella finestra grafica

| Azione | Windows/Linux | macOS |
|---|---|---|
| Orbita | Trascinare con il tasto sinistro (oltre uno spostamento di 4 px), oppure trascinare con il tasto centrale | Uguale. Il trascinamento centrale richiede un tasto centrale |
| Pan | Trascinare con il tasto destro | Uguale |
| Zoom | Rotella del mouse a righe o a pagine, verso il cursore (vedere le impostazioni della rotella più avanti) | Uguale |
| Selezionare (un modello, oppure una faccia, uno spigolo o un vertice nelle rispettive modalità) | Clic sinistro senza trascinare | Clic sinistro senza trascinare |
| Passare a una vista standard dalla bussola di vista | Clic sinistro sull'estremità di un asse (un altro clic per il lato opposto) | Uguale |
| Inquadrare tutto dalla bussola di vista | Clic sinistro su **Home** | Uguale |
| Orbitare dalla bussola di vista | Trascinare sulla bussola | Uguale |

Le impostazioni della rotella si trovano in **Settings > Navigation**, sotto la mappatura del mouse:

- **Reverse zoom direction**: disattivata per impostazione predefinita. Inverte lo zoom con rotella, pizzico e trascinamento. **SolidWorks** la attiva quando si sceglie quella mappatura.
- **Zoom to the cursor**: attiva per impostazione predefinita. Se disattivata, lo zoom avviene rispetto al centro della vista.
- **Mouse wheel zoom speed**: 1.00x per impostazione predefinita, da 0.25x a 4.00x. Scala ogni scatto della rotella.
- **Smooth wheel zoom**: attiva per impostazione predefinita. Se disattivata, ogni scatto viene applicato in un solo fotogramma.

I tasti freccia e i tasti PageUp e PageDown agiscono solo quando il puntatore è sopra la vista, nessun campo o comando ha il focus della tastiera e non è aperto alcun menu o popup. Una simulazione in riproduzione si riserva i tasti freccia. Una simulazione aperta si riserva PageUp e PageDown.

Le righe Orbita e Pan corrispondono alla mappatura del mouse propria di CamCraft, quella predefinita. Per cambiare la funzione dei tasti centrale e destro, aprire **Settings > Navigation** e scegliere una **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD o HFSS. L'elenco è lo stesso di SolidCraft, quindi entrambi i programmi possono usare la stessa mappatura. La riga sotto l'elenco indica cosa fa il mouse, e la riga di suggerimento nella vista segue la mappatura. In ogni mappatura il trascinamento con il tasto sinistro esegue l'orbita, a meno che la mappatura non assegni a quel trascinamento un'altra azione con Shift o Alt premuto. La scelta viene conservata per l'utente, non nel progetto.

I pulsanti Orbit, Pan e Zoom mantengono attivo uno strumento per un **mouse fisico**. Lo strumento prende il controllo del trascinamento con qualsiasi tasto del mouse. I gesti del tocco diretto e del touchpad di precisione non usano questo strumento del mouse mantenuto attivo.

Un semplice clic su uno spazio vuoto in modalità modello annulla la selezione. Un clic destro nella finestra grafica non apre un menu; avvia il trascinamento destro della mappatura del mouse (un pan per impostazione predefinita), quindi un clic destro senza movimento non fa nulla.

## Touchscreen e touchpad

Su un touchscreen, un tocco seleziona e un trascinamento con un dito esegue l'orbita, come il tasto sinistro. Due dita eseguono il pan della vista, e un pizzico esegue lo zoom rispetto al centro del gesto. Un gesto tattile mantiene il controllo della vista finché non si solleva l'ultimo dito, quindi sollevare un dito non avvia mai per errore un'orbita o una selezione.

Su un touchpad di precisione Windows, un movimento con due dita esegue il pan della vista, e un pizzico esegue lo zoom verso il puntatore. La rotella del mouse esegue ancora lo zoom, come prima.

Mentre un gesto è in corso, la riga di suggerimento nella vista mostra i comandi tattili o del touchpad al posto di quelli del mouse ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Questi movimenti cambiano solo la vista: non sono passaggi annullabili.

Uno strumento del mouse mantenuto attivo non cambia queste azioni tattili e del touchpad. Una rotella del mouse che arriva come scorrimento a righe o a pagine mantiene l'azione Zoom del mouse. Il tocco diretto ha l'esclusiva dell'input mentre le dita sono sullo schermo, quindi uno scorrimento sintetizzato non può aggiungere un secondo pan o zoom.

## Spostare e ruotare nella barra della finestra grafica

Con le maniglie Move o Rotate attive, tenere premuto **Shift** mentre si trascina una maniglia per agganciarsi al passo **Snap** della barra. Il passo di spostamento iniziale è 1 mm; il passo di rotazione iniziale è 90 gradi. Modificare Snap in base al lavoro. Le distanze di spostamento seguono le unità visualizzate del documento; gli angoli sono in gradi.

Per un valore digitato, scegliere X, Y o Z nella barra della finestra grafica, immettere una distanza o un angolo con segno, quindi premere **Enter** o scegliere **Set**. Con entrambe le serie di maniglie visibili, scegliere prima **Move value** o **Rotate value**. Il valore è uno spostamento o una rotazione relativi, non una coordinata assoluta. Un valore immesso valido usa lo stesso comando annullabile del trascinamento di una maniglia. Un input non valido o non numericamente finito viene rifiutato senza spostare il pezzo.

## Tasti modificatori per la selezione

Nelle modalità Face, Edge e Vertex, le selezioni nella finestra grafica si aggiungono alla geometria della lavorazione aperta. Un semplice clic sostituisce le selezioni.

| Azione | Windows/Linux | macOS |
|---|---|---|
| Sostituire le selezioni con questa | Clic | Clic |
| Aggiungere una faccia, un vertice o uno spigolo alle selezioni | Ctrl+clic o Shift+clic | Cmd+clic o Shift+clic |
| Aggiungere uno spigolo, o rimuoverlo se è già selezionato (modalità Edge) | Ctrl+clic o Shift+clic | Cmd+clic o Shift+clic |
| Selezionare l'intero anello di faccia su cui giace lo spigolo (modalità Edge) | Doppio clic sullo spigolo | Doppio clic sullo spigolo |
| Selezionare un solo segmento di mesh invece dell'intera catena (modalità Edge, contorni di limitazione) | Alt+clic | Option+clic |
| Rimuovere uno spigolo dalle selezioni | Ctrl+clic o Shift+clic sullo spigolo selezionato | Cmd+clic o Shift+clic sullo spigolo selezionato |

Questi sono i gesti di selezione di SolidCraft.

In un contorno di limitazione, Ctrl o Shift (Cmd o Shift su macOS) attiva o disattiva una selezione, un doppio clic su uno spigolo chiude le selezioni lungo il loro anello di faccia e Alt prende un solo segmento, con gli stessi tasti indicati sopra. Un doppio clic su una faccia prende le facce tangenti. Ctrl+clic, Cmd+clic o Shift+clic su una faccia o un vertice già selezionato lo rimuove di nuovo dalla selezione, come per uno spigolo.

Su macOS il modificatore di selezione è Cmd (il tasto comando della piattaforma), quindi Control resta libero per la sua funzione di clic secondario.

## Selezionare facce o spigoli con un riquadro

Aprire una lavorazione e scegliere la modalità di selezione Face o Edge. Tenere premuto Ctrl o Shift (Cmd o Shift su macOS) e trascinare con il tasto sinistro per aggiungere elementi alla sua geometria. In una mappatura del mouse condivisa con SolidCraft (tutte tranne quella propria di CamCraft e OpenSCAD), anche un semplice trascinamento sinistro su uno spazio vuoto disegna il riquadro, e il tasto sinistro non muove la telecamera, come in SolidCraft. Nella mappatura propria di CamCraft un semplice trascinamento sinistro esegue l'orbita. Questo gesto non è disponibile mentre è attivo un altro selettore di geometria: mentre la selezione di un punto Start/Exit o qualsiasi altro selettore è in attesa di selezioni, un trascinamento non disegna un riquadro e non sostituisce mai la geometria da lavorare della lavorazione.

Trascinare verso destra per selezionare gli elementi interamente all'interno del riquadro. Trascinare verso sinistra per selezionare gli elementi all'interno o a contatto con esso. Gli elementi nascosti sono esclusi, a meno che **Pick through** non sia attiva. La selezione aggiunge un solo passaggio di annullamento.

## Menu del clic destro

| Azione | Windows/Linux | macOS |
|---|---|---|
| Lavorazione nel browser: il suo menu (comandi e l'elenco per cambiare tipo) | Clic destro sulla riga | Control+clic o clic con due dita |
| Modello nel browser: usarlo o smettere di usarlo come dispositivo portapezzo | Clic destro sulla riga | Uguale |
| La riga Operations (lavorazioni) di un piazzamento: Paste | Clic destro sulla riga | Uguale |
| Un pulsante di lavorazione della barra multifunzione: fissarlo o annullarne il fissaggio | Clic destro sul pulsante | Uguale |
| Una riga di messaggio di errore in una pagina o finestra di dialogo: Copy message | Fare clic con il pulsante destro sulla riga | Uguale |

## Lettori di schermo e ordine dei campi

Ogni campo di immissione nelle pagine delle lavorazioni ha un nome accessibile ai lettori di schermo: l'etichetta della sua riga. I campi di una pagina di lavorazione seguono l'ordine dei campi dei tasti Tab e Enter. Sono compresi il numero di ponticelli e l'angolo di conicità del filo, i vettori e i giri dell'orbita dell'elettroerosione a tuffo, la condizione EDM, il numero di passate di sbavatura e il carico ottimale.

In un riquadro Properties stretto, per esempio a 1280 x 720, il pulsante **Set** del limite di faccette STEP e il pulsante **Edit** dell'elenco utensili del piazzamento restano raggiungibili.

<a id="not-bound-yet"></a>

## Non ancora assegnati

Per queste funzioni oggi nell'app non esiste alcuna assegnazione a tastiera o mouse:

- Ctrl con i tasti freccia per la panoramica.
- Una scorciatoia per Paths (traiettorie) e Deviate della barra multifunzione, o per i gruppi Setup (piazzamento): Setups, Stock, Origin (origine), Tools (utensili).
- Seleziona tutto (Cmd+A o Ctrl+A) al di fuori di un campo di testo.
- Nella mappatura predefinita del mouse: la panoramica trascinando con Ctrl, Shift o Alt, oppure con il solo pulsante centrale. Altre mappature offrono queste funzioni.
- Escape o Enter nell'editor della macchina e nell'editor della forma dell'utensile. Entrambi contengono una bozza che si digita, quindi nessun tasto la applica o la scarta: usare **Apply**, **Revert to mounted** o il pulsante di chiusura.
- Un clic con il pulsante centrale senza trascinamento (non fa nulla).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
