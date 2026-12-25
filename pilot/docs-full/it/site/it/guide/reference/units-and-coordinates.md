+++
title = "Unità e coordinate"
description = "In quale unità è espresso ciascun numero e rispetto a quale riferimento è misurata ciascuna coordinata."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

La maggior parte degli errori di unità e coordinate nasce dal presumere che due numeri abbiano la stessa unità o lo stesso punto zero quando non è così. Questa pagina elenca, per ogni tipo di numero in CamCraft, in quale unità è misurato e da dove.

## Unità del documento e unità del programma

All'interno di CamCraft ogni lunghezza è in millimetri, sempre. L'**unità del documento** (millimetri o pollici, scelta con l'impostazione **Program units** (unità del programma) nella pagina Post) è solo una lente: cambia il modo in cui lunghezze e valori di avanzamento vengono mostrati e digitati, e come i messaggi li riportano. Un valore digitato in pollici viene convertito in millimetri al momento dell'inserimento, e la geometria e i parametri memorizzati non cambiano quando si riporta la lente all'unità precedente.

L'**unità del programma** è quella che scrive il post, ed è l'unità del documento: a ogni post viene comunicata questa scelta, mai quella del file macchina.

- La maggior parte dei post scrive programmi in millimetri o in pollici. Impostare il documento in pollici e generare il programma in pollici.
- I post Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM e Sodick LN2W scrivono solo in millimetri e rifiutano un documento in pollici con un messaggio che lo nomina.
- La scelta delle unità finali nella pagina **Post** ("Program's unit", "Inch (G20)", "mm (G21)") imposta soltanto quale parola di unità un post che la supporta scrive prima della fine del programma, in modo che il controllo numerico non resti nell'altra unità. L'impostazione predefinita lascia in vigore l'unità del programma.

Prima di eseguire il primo programma, controllarne la parola di unità e alcune coordinate.

<a id="imported-models"></a>

## Modelli importati

- **STEP** dichiara nel file la propria unità di lunghezza. CamCraft la legge prima di costruire qualsiasi geometria: millimetri, metri e altri prefissi SI, nonché le unità basate su conversione come il pollice, vengono convertiti in millimetri durante l'importazione. Il riepilogo dell'importazione sulla riga di stato indica l'unità, per esempio `length unit: in (stated by the file)`. Un file i cui contesti sono in disaccordo, o la cui unità CamCraft non sa convertire, viene rifiutato con un messaggio che lo nomina, invece di tirare a indovinare.
- **Un file STEP che non dichiara alcuna unità di lunghezza** non viene mai letto in un'unità presunta. L'app desktop chiede in quale unità è stato disegnato il modello: **Millimeters (mm)** o **Inches (in)**. Quindi importa il file in quell'unità e il riepilogo riporta `stated at import`. **Cancel** non importa nulla. La domanda viene riproposta alla successiva importazione di quel file. Uno script o un client MCP dichiara l'unità con `units` (`"mm"` o `"in"`); senza di essa l'importazione viene rifiutata. Un portautensile o un dispositivo portapezzo proveniente da un file di questo tipo viene rifiutato: esportare di nuovo il file con la sua unità.
- **STL** e **OBJ** non contengono alcuna unità. I lettori non applicano alcuna scala, quindi i numeri vengono presi così come sono, cioè come millimetri. Un modello esportato in pollici arriva perciò 25.4 volte troppo piccolo.
- **I profili DXF e SVG** sono disegni 2D che giacciono sulla faccia superiore del grezzo di un piazzamento (`import_dxf` e `import_svg` tramite MCP, `cam.importDxf` e `cam.importSvg` negli script). Un DXF dichiara la propria unità in `$INSUNITS`. Un SVG dichiara le proprie dimensioni in `width` e `height` dell'elemento `<svg>`: mm, cm, in, pt, pc o px (96 px per pollice), con `viewBox` per le unità di disegno. Un disegno che non dichiara né l'una né le altre viene rifiutato con un messaggio che lo nomina finché non si indica l'unità di una unità di disegno (mm o in); non viene mai presunta. L'asse Y di SVG è rivolto verso il basso, quindi CamCraft lo ribalta: il disegno appare come in Inkscape o Illustrator. Gli archi di cerchio restano archi; le curve di Bézier e le altre ellissi diventano segmenti corti entro 0.005 mm. L'importazione applica le trasformazioni dei gruppi e usa le etichette o gli ID dei gruppi di primo livello come livelli dello schizzo. Il suffisso di unità di una dimensione come `10MM` viene letto senza distinguere maiuscole e minuscole. Per un SVG senza una dimensione fisica, passare `units: "mm"` o `units: "in"` nelle opzioni di importazione. Per un SVG con dimensioni, omettere `units`. L'importazione salta testi, immagini, tracciati di ritaglio, maschere e marcatori e li conta nella risposta. Convertire il testo in tracciati nell'editor prima di esportare. Riempimento e contorno non vengono letti: una forma con contorno viene importata come la sua linea centrale, non come i bordi del contorno. Per eseguire il taglio lungo i bordi del contorno, convertire il contorno in tracciato nell'editor. Un foglio di stile può contenere solo regole di colorazione e di testo. Un file con una regola che nasconde, sposta o ridimensiona una forma, con un elemento di animazione o con un riferimento a un'entità DOCTYPE viene rifiutato con un messaggio che lo nomina: l'importazione non porta mai al taglio di una forma che l'editor mostra con una dimensione diversa o non mostra affatto.
- **Controllare le dimensioni dopo ogni importazione.** La pagina Stock riporta le dimensioni e gli ingombri dei modelli. Confrontare una quota nota, per esempio una lamiera grossa da 2 in che dovrebbe risultare 50.8 mm (o 2.0000 in con il documento in pollici). Un risultato sbagliato di un fattore 25.4 significa che l'unità del file non era quella presunta.
- **Il budget di faccette STEP** è il numero massimo di triangoli che un'importazione STEP può produrre durante la tassellazione (campo nella pagina del modello; l'argomento `facetBudget` di `cam.import` negli script). È un limite di qualità, non un'unità, ma un budget troppo basso produce un modello grossolano. Un valore fuori dall'intervallo consentito viene rifiutato con un messaggio che lo nomina, e il budget viene registrato con il modello solo quando differisce da quello predefinito.

## Utensili, librerie utensili, macchine e portautensili

- Un file di **libreria utensili** (`format: camcraft-tools`) ha una voce `units` facoltativa al livello principale. I lettori accettano solo `mm` (oppure nessuna voce `units`) e rifiutano qualsiasi altro valore ("lengths are mm"). Ogni numero nel file è in millimetri, qualunque sia l'unità del documento.
- Un **file macchina** (`.mch`) dichiara la propria unità di lunghezza in `kinematics.default.units.length`: `mm`, oppure `inch` / `inches`. Quando indica inch, il lettore moltiplica per 25.4 al caricamento ogni distanza e ogni distanza al minuto, quindi le corse, il ritiro di sicurezza e numeri simili sono dichiarati nell'unità del file e usati in millimetri. La scheda delle proprietà della macchina mostra i numeri come li dichiara il file. `units.angle` è in gradi. Un'unità di lunghezza diversa da mm o inch fa rifiutare il file.
- **I portautensili e i dispositivi portapezzo** sono mesh, quindi seguono la regola dei modelli: i numeri nella mesh sono in millimetri, a meno che un file STEP non dichiari diversamente. Un file STEP che non dichiara alcuna unità in questo caso viene rifiutato. Le lunghezze passate ai comandi degli strumenti software (tool) e MCP sono in millimetri, non nell'unità del documento.

## Sistemi di riferimento e coordinate

1. **Riferimento del modello.** Le coordinate della geometria importata (in millimetri, dopo l'applicazione dell'unità STEP).
2. **Riferimento del piazzamento.** Ogni piazzamento può tenere il pezzo in modo diverso: il suo allineamento del pezzo è la trasformazione rigida dal riferimento del modello al piazzamento, cioè quale faccia sta sulla tavola della macchina o quale spigolo corre lungo X. Il grezzo, il sistema di coordinate pezzo e i dispositivi portapezzo del piazzamento sono posizionati in quel riferimento.
3. **WCS (sistema di coordinate pezzo).** Ogni piazzamento ne possiede esattamente uno: un'origine e degli assi. Le selezioni che lo impostano (i ruoli origine, X, Y, Z presi da elementi della vista, oppure la griglia di ancoraggio) accodano tutte lo stesso comando annullabile. Le altezze "from the work offset" (dall'origine pezzo) leggono questo stesso sistema di coordinate pezzo.
4. **Parola di origine pezzo.** Da `G54` a `G59` è solo l'etichetta che il post scrive per il sistema di coordinate pezzo del piazzamento. Cambiarla non sposta nulla; non seleziona alcuna origine memorizzata. Un piazzamento senza etichetta scrive `G54`. Un programma in un unico file in cui due piazzamenti emettono la stessa parola con posizionamenti diversi viene rifiutato, perché il controllo numerico ha un solo registro per ogni parola.
5. **Riferimento macchina.** Le coordinate proprie del controllo numerico. Il programma è espresso nel sistema di coordinate pezzo: il post sottrae l'origine di tale sistema dalle coordinate globali, e il controllo numerico aggiunge di nuovo il proprio valore `G54` memorizzato durante l'esecuzione. Il punto zero macchina è quello impostato nel controllo numerico mediante azzeramento a contatto.

Il post riporta la traslazione e, sui post e sulle lavorazioni che lo supportano, un'origine pezzo ruotata attorno a Z (incorporata in XY, oppure tramite la rotazione propria del controllo numerico). Un'origine pezzo inclinata viene rifiutata con un messaggio che la nomina. Anche una rotazione attorno a Z viene rifiutata dove non è verificata, per esempio nella tastatura, nell'EDM, nella tornitura, nei lavori con asse rotativo, a più assi e inclinati 3+2; in questi casi usare l'allineamento del pezzo del piazzamento.

**Perché il punto zero Z è importante.** Ogni Z in uscita dal post è relativa all'origine del sistema di coordinate pezzo. Se l'origine è sulla faccia superiore del grezzo, una profondità di 5 mm esce dal post come `Z-5`; se è sulla tavola della macchina, lo stesso taglio esce come una Z positiva. Eseguire l'azzeramento sul controllo numerico nel punto in cui si è posta l'origine del sistema di coordinate pezzo, altrimenti il programma risulta spostato della differenza.

## Grezzo

Il grezzo è un parallelepipedo, un cilindro o un solido ricavato dal modello, posizionato nel riferimento del piazzamento, come il sistema di coordinate pezzo. L'origine del sistema di coordinate pezzo è il punto zero a partire dal quale è scritto il programma, mentre il grezzo è solo il materiale; l'uno non definisce l'altro. Per un parallelepipedo o un cilindro disposto in squadra rispetto al piazzamento, ruotando il pezzo il sovrametallo del grezzo resta invariato su ogni lato, quindi la parte superiore resta superiore. Un secondo piazzamento può invece prendere il materiale lasciato dal piazzamento precedente.

## Assi rotativi e torni

- Gli angoli sono espressi in gradi ovunque: file macchina, corse degli assi rotativi e parole del programma.
- Il vettore `axis` di un asse rotativo ne indica la direzione, e il segno del vettore ne indica il verso: `[1, 0, 0]` significa che una A positiva ruota l'utensile rispetto al pezzo attorno a +X secondo la regola della mano destra. Una macchina che ruota in senso opposto dichiara `[-1, 0, 0]`, e il post Tormach cambia il segno delle proprie parole A per tale macchina.
- I post per tornio (Fanuc Lathe, Tormach lathe) usano la X in **diametro**: la parola X è il doppio del raggio misurato dall'asse del mandrino, nel piano G18 (ZX).

## Errori comuni

- Uno schema o uno script che avesse indicato a un agente l'unità sbagliata per un offset del portautensile avrebbe posizionato il portautensile con un errore di un fattore 25.4: i numeri degli strumenti software e di MCP sono in millimetri, qualunque unità mostri il documento.
- Un file STL o OBJ in pollici importato senza controllare le dimensioni (25.4 volte troppo piccolo).
- Misurare il punto zero Z dal punto sbagliato, o assegnare l'etichetta `G55` a un piazzamento mentre il `G55` del controllo numerico non è mai stato azzerato sul pezzo.
- Leggere come millimetri i numeri di un file macchina quando il file indica `inch`.
- Leggere come raggio la parola X di un tornio.
- Leggere un numero di un messaggio di rifiuto nell'unità sbagliata: controllare l'unità indicata dal messaggio.

Vedere anche [Piazzamenti](@/guide/set-up/setups.md) e [Post-elaborazione](@/guide/check-and-post/posting.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
