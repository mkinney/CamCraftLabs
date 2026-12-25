+++
title = "Lavorazioni a più assi"
description = "Una sezione per ogni tipo a più assi: a cosa serve, le impostazioni principali e i valori predefiniti, cosa seleziona, le verifiche di raggiungibilità e di collisione e i rifiuti che è più probabile incontrare."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per i tipi del gruppo **Multi-axis** della barra multifunzione delle [lavorazioni](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough e Multi-Axis Deburr. Per le schede stesse e per cosa seleziona un clic, vedere quella pagina; per il significato di un rifiuto in generale, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

Le lunghezze sono in mm (pollici in un documento in pollici), gli avanzamenti in mm/min (in/min), gli angoli in gradi. I valori predefiniti seguenti sono quelli con cui parte una lavorazione appena creata: avanzamento 1200, avanzamento di penetrazione 300, fresatura concorde attivata, altezza di sicurezza 25 sopra la parte superiore del grezzo, quota superiore alla sommità del modello, quota inferiore al fondo del modello, profondità di passata 5, incremento laterale 3 e tolleranza 0.05. Una lavorazione di cui si cambia il tipo mantiene i numeri che aveva già; il cambio di tipo di una lavorazione indicizzata (3+2) ne elimina l'inclinazione.

Il blu mostra la corsa della lavorazione; l'arancione tratteggiato mostra l'avvicinamento e il ritiro; il grigio mostra il pezzo. Questi schemi non sono traiettorie NC generate e non sono in scala.

## Cosa hanno in comune tutti i tipi a più assi

**L'utensile.** I tipi di finitura e sgrossatura seguenti usano una fresa sferica. Rotary Parallel, Rotary Flow e Rotary Guided accettano anche una fresa a candela piana o una fresa torica, ma per un programma con una di queste non è ancora possibile la postelaborazione (vedere [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) e [Rotary Guided](#rotary-guided)). Multi-Axis Deburr usa invece una fresa per smussi. Un utensile errato viene rifiutato con un messaggio che lo nomina.

**L'orientamento: anticipo, inclinazione laterale e inclinazione massima.** Ogni tipo di lavorazione a più assi ha gli stessi tre angoli nella propria scheda Passate. I valori predefiniti sono 0 / 0 / 90, tranne per Multi-Axis Deburr, la cui inclinazione massima parte da 30 gradi:

| Impostazione | Che cosa fa |
|---|---|
| Angolo di anticipo dell'utensile | con segno, lungo l'avanzamento: un anticipo positivo inclina l'utensile in avanti nel verso dell'avanzamento, rispetto alla normale alla superficie (rispetto alla direzione radiale per i tipi rotativi). Un anticipo negativo lo inclina all'indietro, in scia al taglio: è ciò che i meccanici chiamano ritardo |
| Angolo di inclinazione laterale | trasversalmente all'avanzamento: un valore positivo inclina l'estremità del mandrino a destra della direzione di avanzamento, guardando dal mandrino; un valore negativo la inclina a sinistra |
| Inclinazione massima | il cono entro cui il mandrino può aprirsi rispetto alla normale; dove la superficie richiede di più, l'inclinazione si ferma sul bordo del cono |

Il file di progetto e MCP mantengono il nome memorizzato `lag_deg` per l'inclinazione laterale, così i progetti e gli script meno recenti conservano i loro valori. Multi-Axis Deburr è diverso: il suo anticipo e **Tool lag angle** inclinano entrambi lungo la direzione di spostamento, e durante la corsa sul bordo l'utensile si inclina dell'anticipo meno il ritardo ([Multi-Axis Deburr](#multi-axis-deburr)).

Il centro della sfera non si sposta quando l'utensile si inclina: l'orientamento decide in quale direzione punta il mandrino, non dove arriva il taglio. I tipi con utensile a sfera verificano i loro tagli sul modello considerando il volume percorso dalla sfera, entro la tolleranza del tipo. Multi-Axis Deburr controlla invece il cono, il gambo e il portautensile.

**Note del piano di base.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf e Multi-Axis Rough prima pianificano i punti di taglio, poi vi orientano l'utensile. La traiettoria orientata conserva le note di quel piano, per prime e nell'ordine, così una nota come un campione rifiutato o un fianco ripido non tagliato compare nella riga di stato e sulla lavorazione, e non va persa quando l'utensile viene orientato.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour e Multi-Axis Rough; disattivata per impostazione predefinita). Dove il gambo dell'utensile orientato toccherebbe il pezzo, il mandrino si inclina fino all'angolo libero più vicino entro il cono di inclinazione massima; le posizioni non si spostano mai. Dove nessun angolo del cono è libero, la generazione si interrompe: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (il gambo dell'utensile tocca il pezzo in un movimento della traiettoria orientata e nessun orientamento nel cono lo libera: allargare il cono, accorciare l'utensile o disattivare la funzione che evita le collisioni del gambo). Con l'opzione disattivata, un gambo che tocca viene comunque rilevato dalla verifica al momento della postelaborazione.

**Le rotazioni di orientamento avvengono lontano dal materiale.** Un cambio di orientamento di oltre 30 gradi tra movimenti sotto il piano di sicurezza viene rifiutato ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut": una rotazione oltre il limite avviene lontano dal materiale, mai durante un taglio); i collegamenti eseguono invece il ritiro, la rotazione e la penetrazione.

**La macchina deve poter raggiungere l'orientamento.** Un movimento inclinato richiede una macchina con assi rotativi inclinabili. La verifica della macchina rifiuta, nominandolo, ogni movimento che la macchina montata non può eseguire: "move ... tilts the tool; <machine> states no tilting rotary" (il movimento inclina l'utensile, ma la macchina non dichiara alcun asse rotativo inclinabile), "move ... commands B ... deg; <machine> states no B axis" (il movimento comanda B, ma la macchina non dichiara un asse B), "move ... commands A ... deg, the travel is ..." (il movimento comanda A, ma la corsa è un'altra). Una macchina il cui unico asse rotativo ruota attorno a X (una tavola come asse 4) viene valutata in base a quel solo asse: "<machine>'s only rotary, A about X, cannot reach that pose" (l'unico asse rotativo della macchina, A attorno a X, non può raggiungere quell'orientamento). La macchina integrata **Tilt-head 5-axis** può eseguire gli orientamenti; la semplice VMC non può, quindi eseguire il post delle lavorazioni a più assi con una macchina che dichiara i propri assi rotativi.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Casi di esempio**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vista di passate a quota costante con asse utensile inclinato.](../../../operation-paths.svg#Contour5D)

**Uso:** finitura di pareti ripide con anelli a quota costante, con l'utensile inclinato in direzione opposta alla parete. Sceglierla al posto della modalità waterline di 3D Finish quando, con l'utensile in posizione verticale, il portautensile o il gambo striscerebbero contro una parete profonda.

**Selezioni:** nessuna; percorre ad anelli l'intero modello.

Percorre solo l'esterno del modello. Dove la sua fascia in Z incontra una parete interna aperta dall'alto (una finestra passante, un foro o una tasca), lascerebbe quella parete non tagliata; perciò rifiuta il livello con un messaggio che indica la Z e le coordinate X Y dell'apertura: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Spostare la fascia (Z superiore e Z inferiore) fuori dall'apertura, oppure lavorare la parete interna con un 2D Contour o una 2D Pocket. Un'apertura in cui l'utensile non può entrare dall'alto (una tasca aperta solo dal basso) non viene rifiutata.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Altezza di sicurezza Z / Z superiore / Z inferiore | Il limite superiore è il piano del primo anello, quello inferiore il piano dell'ultimo livello |
| Altezze | Salto sotto l'altezza di sicurezza (Z di ritiro) | disattivato |
| Passate | Anticipo / inclinazione laterale / inclinazione massima | 0 / 0 / 90 |
| Passate | Evita collisioni del gambo | disattivato |
| Passate | Altezza della cresta | 0.05: i livelli scendono di 2 x sqrt(raggio utensile x altezza della cresta) |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione / Fresatura concorde | 1200 / 300 / attiva |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vista di passate parallele su una superficie con asse utensile inclinato.](../../../operation-paths.svg#Parallel5D)

**Uso:** finitura a passate parallele di zone aperte, con pendenza da lieve a moderata, con utensile inclinato. Sceglierla al posto della modalità parallel di 3D Finish quando un angolo di anticipo evita che la sfera lavori con il proprio centro morto su zone quasi piane.

**Selezioni:** nessuna; copre l'intero modello.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Passate | Passo laterale | Auto: dall'altezza della cresta e dall'utensile secondo la legge delle creste, moltiplicato per il coseno della pendenza |
| Passate | Anticipo / inclinazione laterale / inclinazione massima | 0 / 0 / 90 |
| Passate | Evita collisioni del gambo | disattivato |
| Passate | Altezza della cresta | 0.05 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione / Fresatura concorde | 1200 / 300 / attiva |

Un passo laterale impostato è la spaziatura su zone piane; su una pendenza segue il coseno della pendenza.

5-Axis Parallel accetta un punto iniziale e un punto di uscita. Il taglio inizia dall'angolo del reticolo di passate più vicino al punto iniziale. L'ultima passata termina nell'angolo più vicino al punto di uscita. Una selezione che non è vicina ad alcun angolo viene rifiutata con un messaggio che la nomina.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Casi di esempio**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vista di passate su una superficie curva che seguono la direzione della superficie.](../../../operation-paths.svg#Flow5D)

**Uso:** le linee di 5-Axis Parallel, che però seguono la direzione di minima curvatura della superficie stessa invece di un reticolo rettilineo. Sceglierla su zone raccordate e ad ampie curve dove le linee rette attraversano l'andamento della superficie; le zone piane vengono tagliate con passate rettilinee. Le impostazioni e i valori predefiniti sono quelli di 5-Axis Parallel; la direzione viene letta dal modello, non impostata.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vista di un utensile inclinato che segue una catena spaziale selezionata.](../../../operation-paths.svg#MultiAxisContour)

**Uso:** far scorrere la sfera lungo bordi selezionati del modello, ovunque si trovino, con utensile inclinato: uno smusso o una traccia lungo un bordo 3D. Sceglierla al posto di 2D Trace quando il bordo non giace in un solo piano.

**Selezioni:** una o più catene di bordi nella scheda Geometry. Una lavorazione nuova non esegue alcun taglio finché non si selezionano le catene: "multi-axis contour needs at least one picked edge chain of two distinct points" (la contornatura a più assi richiede almeno una catena di bordi selezionata con due punti distinti).

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Altezza di sicurezza Z / Z superiore / Z inferiore | la finestra di lavorazione; una catena esterna a essa viene rifiutata, mai ritagliata |
| Passate | Anticipo / inclinazione laterale / inclinazione massima | 0 / 0 / 90 |
| Passate | Evita collisioni del gambo | disattivato |
| Passate | Tolleranza | 0.05 (solo il margine ammesso dalla verifica; non genera nulla) |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione / Fresatura concorde | 1200 / 300 / attiva |

**Rifiuti comuni:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (la contornatura a più assi richiede un utensile a fresa sferica); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (la catena selezionata è fuori dalla finestra: ampliare i limiti superiore o inferiore in Z del pezzo oppure ripetere la selezione); "multi-axis contour found no model to ride" (la contornatura a più assi non ha trovato alcun modello da seguire).

## Swarf

<!-- catalog:examples:start -->
**Casi di esempio**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vista di passate lungo un fianco rigato con un utensile inclinato.](../../../operation-paths.svg#Swarf)

**Uso:** finitura di fianchi rigati (superfici rettilinee in una direzione, come una parete con sformo) con passate lungo la generatrice. Sceglierla sulle pareti rigate; le zone a doppia curvatura sono un lavoro per 5-Axis Parallel.

**Selezioni:** nessuna; la generatrice viene letta dal modello.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Altezza di sicurezza Z / Z superiore / Z inferiore | Il limite superiore è il piano della prima linea, quello inferiore il piano dell'ultima |
| Passate | Passo laterale | Auto: secondo la legge delle creste, trasversalmente alla generatrice |
| Passate | Anticipo / inclinazione laterale / inclinazione massima | 0 / 0 / 90 |
| Passate | Altezza della cresta | 0.05 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione / Fresatura concorde | 1200 / 300 / attiva |

![Esempio non sicuro di swarf a cinque assi di CamCraft con traiettorie di collisione rosse lungo una pala cilindrica](../../../images/guide/op-multiaxis-swarf.png)

**Esempio non sicuro — non postelaborare né lavorare.** In `examples/guide-multiaxis.camproj`, `Swarf1` presenta **1197 avvisi di urto del gambo** (il gambo o il portautensile interseca il materiale), **19 avvisi di urto durante la rotazione** (il complesso utensile interseca il materiale durante un cambio di orientamento), **9 avvisi di rapido nel grezzo** (movimenti in rapido entrano nel materiale residuo) e **6 avvisi di rapido nel pezzo** (l'utensile urta il pezzo durante un movimento in rapido). Le traiettorie rosse mostrano questo stato non sicuro; questa non è una procedura swarf verificata. La postelaborazione rifiuta il progetto e nomina queste collisioni. Questo rifiuto è corretto. Prima di usare questo piazzamento, asportare in sgrossatura il grezzo che interferisce e scegliere un complesso utensile con una lunghezza utile sufficiente a non urtare il pezzo. Correggere l'anticipo o l'inclinazione laterale, oppure dividere e riorientare le passate dove il complesso utensile non può evitare il fianco. Impostare le altezze di sicurezza e di ritiro in modo che i movimenti in rapido e i cambi di orientamento avvengano senza toccare il grezzo residuo, il pezzo e i dispositivi portapezzo. Rigenerare il percorso dell'utensile e verificare che la lavorazione corretta non presenti avvisi di urto del gambo, rapido nel grezzo, urto durante la rotazione o sovrataglio prima di postelaborare o lavorare. Un programma con orientamento dell'utensile segnalato come "not judged" (non valutato) dalla simulazione del grezzo non ha superato un controllo di sicurezza; vedere [Controlli](@/guide/multi-axis/checks.md).

**Rifiuti comuni:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (nessuna generatrice da seguire: la superficie curva circa allo stesso modo in ogni direzione; le zone a doppia curvatura sono un lavoro per Parallel a cinque assi o Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (la generatrice corre lungo Z, con pareti verticali: i fianchi spettano agli anelli a quota costante, un lavoro per la contornatura a cinque assi); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (la generatrice ruota lungo la regione e nessuna direzione rettilinea di passata può seguirla: dividere le facce rigate o eseguire la finitura con Parallel a cinque assi); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (la mesh è troppo grossolana per individuare la generatrice: affinarla o eseguire la finitura con Parallel a cinque assi).

Ogni risalita di uscita sotto un utensile coricato è verificata con una distanza esatta calcolata sul volume spazzato dall'utensile. Un ritiro in rapido che non può salire in verticale si allontana prima lungo la normale di contatto.

## Advanced Swarf

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vista di passate successive, grossolane e fini, lungo un fianco rigato.](../../../operation-paths.svg#AdvancedSwarf)

**Per:** Swarf eseguito dal grossolano al fine. Ogni passata di sgrossatura allenta di quattro volte la Cusp height e raddoppia la spaziatura; l'ultima passata taglia alla Cusp height indicata. Sceglierlo al posto di Swarf quando una sola passata asporterebbe troppo materiale in una volta.

Impostazioni come per Swarf, più **Pass count** nella scheda Passes: 2 in una nuova lavorazione, da 1 a 4 (il pannello limita il valore a questo intervallo). Rifiuti come per Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Casi di esempio**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vista di passate ad anello attorno all'asse di rotazione adattato.](../../../operation-paths.svg#RotaryContour)

**Per:** la finitura di un pezzo tornito ad anelli attorno al suo asse, con l'utensile orientato a partire dalla direzione radiale. L'asse segue il campo **Rotation axis** della lavorazione, altrimenti la macchina montata, altrimenti un adattamento al modello. Sceglierla per un pezzo che sta in piedi sul suo asse; una barra coricata è un lavoro per Rotary Parallel. Le icone di Rotary Contour e Rotary Parallel nella barra degli strumenti mostrano questa differenza: un asse del pezzo Z verticale e un asse del pezzo X orizzontale.

**Selezioni:** nessuna.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Altezza di sicurezza Z / Z superiore / Z inferiore | riportate su stazioni lungo l'asse adattato: Top dove la lavorazione inizia, Bottom dove termina |
| Altezze | Raggio di sicurezza | disattivato; quando è attivo, il raggio determina i rapidi e i collegamenti, e l'altezza di sicurezza Clearance Z riporta una nota. Mantenere Clearance Z al di sopra del pezzo: un valore inferiore può modificare il programma. Top Z e Bottom Z restano: sono stazioni lungo l'asse |
| Passate | Anticipo / inclinazione laterale / inclinazione massima | 0 / 0 / 90, a partire dalla direzione radiale |
| Passate | Altezza della cresta | 0.05: le stazioni scendono secondo la legge della cresta |
| Avvicinamento / Allontanamento | Avvicinamento/allontanamento / Raggio dell'arco di avvicinamento/allontanamento | Nessuno: una penetrazione radiale in entrata e un sollevamento radiale in uscita (Tangential imposta come valore iniziale un raggio di 2 mm) |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione / Fresatura concorde | 1200 / 300 / attiva |

**Lead in / Lead out.** Con **Lead in/out** impostato su **Tangential**, ogni passata (ogni anello su Rotary Contour) in cui si entra con una penetrazione radiale raggiunge il pezzo lungo un semicerchio del **Lead arc radius**, tangente alla passata nel suo punto iniziale. Ogni passata che si lascia con un sollevamento radiale esce lungo il semicerchio speculare. Il cerchio giace nel piano definito dalla passata e dalla direzione radiale, quindi la penetrazione si ferma a due raggi dal pezzo. L'utensile mantiene un unico orientamento durante l'avvicinamento o l'allontanamento, quindi l'asse rotativo non ruota. Ogni avvicinamento e allontanamento viene controllato rispetto al pezzo con lo stesso controllo della distanza di sicurezza della sfera usato per le passate, e deve restare sotto il raggio di ritiro. Con un valore di **Stock to leave** su Rotary Parallel, il controllo considera la sfera, il gambo e il portautensile maggiorati di tale valore, quindi anche l'avvicinamento o l'allontanamento rispetta il sovrametallo. Con elementi **Do not touch** su Rotary Parallel, ogni avvicinamento e allontanamento deve rispettare anche la loro distanza di sicurezza. Con un utensile senza taglio al centro, un avvicinamento o allontanamento che comporterebbe una penetrazione nel grezzo non viene scritto. Un avvicinamento o allontanamento che non supera un controllo viene omesso: quella passata mantiene la sua penetrazione o il suo sollevamento, e una nota indica la passata e il motivo. Le note riportano anche il numero di avvicinamenti e allontanamenti scritti. Un collegamento non radiale non riceve né avvicinamento né allontanamento, per esempio i collegamenti assiali di un pezzo in posizione verticale senza altezze radiali. Un raggio che non sia un numero maggiore di 0 viene rifiutato con un messaggio che lo nomina. Su Rotary Parallel, un avvicinamento o allontanamento Tangential viene inoltre rifiutato, con un messaggio che lo nomina, con una fresa a candela piana o una fresa toroidale ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), e insieme a una **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): disattivare l'avvicinamento e l'allontanamento per i livelli di sgrossatura oppure lasciare vuota la profondità di passata. **None** è il programma senza avvicinamenti e allontanamenti, invariato.

**Resolved rotation axis.** Nella scheda **Passes**, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided mostrano **Resolved rotation axis** con la sua origine (**Stated by operation**, **Stated by machine** o **Fitted from model**), il campo **Axis point (setup frame)** e il campo **Axis direction**. Le righe leggono la bozza corrente e usano lo stesso risolutore della generazione. Riportano **Unavailable** quando il risolutore non può fornire una retta.

**Rifiuti comuni:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (le normali del modello non hanno un asse di rotazione in comune: un pezzo tornito è un lavoro rotativo; finire una forma libera con le lavorazioni a cinque assi); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (ogni asse si adatta ugualmente a questo modello, che curva allo stesso modo tutto intorno; le zone a cupola sono un lavoro per contornatura o parallela a cinque assi); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (l'asse del pezzo è coricato sulla tavola: una barra coricata si finisce con passate lungo di essa, con Rotary Parallel).

**Un pezzo che non è un solido di rivoluzione.** Su una retta rotativa dichiarata (l'asse proprio della lavorazione o quello della macchina), Rotary Contour finisce con anelli un pezzo ovale, lobato o con spianature. A ogni stazione assiale la sfera fa un giro attorno al pezzo, calata su di esso lungo la direzione radiale, e il controllo del volume spazzato dalla sfera verifica ogni movimento. Un anello si interrompe dove la sfera in direzione radiale non può finire: una faccia all'equatore della sfera, una zona più sottile della sfera, oppure il gambo o il portautensile dichiarati a meno di 0.5 mm dal pezzo. Una nota indica ogni tipo di interruzione con le sue stazioni assiali e il materiale lasciato in quel punto. La verifica non segnala una passata mancante, quindi finire quel materiale con un'altra lavorazione. Su un pezzo di questo tipo, l'angolo di anticipo, l'inclinazione laterale, una fascia radiale, le facce selezionate e gli elementi Do not touch vengono rifiutati con un messaggio che li nomina. Ogni anello chiuso fa compiere ad A un giro intero nello stesso verso, perciò A continua ad avvolgersi, anello dopo anello, e la lavorazione successiva lo svolge. Questo costa tempo ciclo: con una velocità di A di 360 gradi al minuto, ogni anello richiede almeno un minuto. La nota del programma riporta i giri.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Cilindri delle altezze nelle lavorazioni rotative

Un'altezza che è un raggio attorno all'asse di rotazione compare nella vista 3D come un cilindro trasparente attorno a quell'asse. Ha il colore della sua altezza (sicurezza, ritiro, superiore, inferiore), un cerchio a ogni estremità, linee lungo la sua lunghezza, un riempimento leggero e un'etichetta con il nome. Inizia poco prima del grezzo e termina poco dopo. Senza grezzo, si estende per tutto il modello.

- In Rotary Contour, Rotary Parallel e Rotary Offset il cilindro si trova dove va la **punta dell'utensile**. Un'altezza senza raggio è una quota Z e viene mostrata come un piano. Quando **Clearance radius** è attivo, i movimenti rapidi usano quel raggio e non l'altezza di sicurezza Clearance Z che si trova sopra di esso nella pagina.
- In Rotary Parallel con **Stock to leave**, i movimenti rapidi e i collegamenti stanno più all'esterno del cilindro di una quantità pari al sovrametallo. Per esempio, con 0.5 mm da lasciare, un cilindro di sicurezza a 16.2 mm ha i suoi movimenti rapidi a 16.7 mm.
- In Rotary Flow e Rotary Guided il cilindro si trova dove va il **centro della sfera**. L'etichetta con il nome e la legenda delle altezze riportano "(ball center)" (centro della sfera).
- In Rotary Contour e Rotary Parallel i collegamenti saltano al minore dei due raggi. Se lì si imposta il ritiro al di sopra dell'altezza di sicurezza, il suo cilindro viene mostrato al raggio di sicurezza.
- Il cilindro segue un valore mentre lo si modifica. La legenda delle altezze riporta il valore con una "R".
- Un clic attraversa il cilindro e arriva al pezzo. Il cilindro non modifica alcun percorso dell'utensile.
- Se la vista non mostra alcun cilindro, non è possibile leggere l'asse o il raggio. Per esempio, "Stock OD" richiede un grezzo.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Casi di esempio**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vista di passate lungo una barra in posizioni rotative successive.](../../../operation-paths.svg#RotaryParallel)

**Per:** la finitura di una barra tornita con passate lungo il suo asse adattato, distribuite attorno al giro. Sceglierla per una barra coricata sulla tavola.

Impostazioni come per Rotary Contour (compresa la nota su **Clearance radius**, il raggio di sicurezza, nella scheda Heights), più **Stepover** (Auto: secondo la legge della cresta, attorno al giro; un valore indicato è la spaziatura attorno al giro). Le sue altezze sono lette come raggi attorno all'asse della barra. La vista 3D mostra un raggio impostato come un cilindro trasparente (vedere [Cilindri delle altezze](#height-cylinders-of-the-rotary-kinds)).

**L'utensile.** Una fresa sferica, una fresa a candela piana o una fresa torica. Le ultime due seguono le passate della sfera, con ogni punto spostato verso l'esterno finché la fresa reale non appoggia sul pezzo.

> Un programma con una fresa a candela piana o un utensile torico **non può ancora essere postprocessato**. Il controllo rileva un sovrataglio della fresa reale nel pezzo, ma non misura il materiale che la fresa lascia, perciò il post viene rifiutato. Usare una fresa sferica per un pezzo che si vuole tagliare.

Con questi due utensili, la lavorazione rifiuta i casi seguenti, indicando nel messaggio il caso rifiutato:

- un pezzo che non è tondo;
- un sovrametallo;
- elementi **Do not touch**;
- un angolo di anticipo o di ritardo;
- facce selezionate;
- un'altezza superiore o inferiore radiale;
- un grezzo che prosegue oltre un'estremità del modello;
- un utensile che non taglia al centro, nei casi in cui richiederebbe un inserimento in rampa.

**Stock to leave** nella scheda Passes (mm, 0 per impostazione predefinita) lascia un sovrametallo radiale sul pezzo, come in Rotary Flow (vedere lì [Sovrametallo](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Profondità di passata in Rotary Parallel

**Stepdown (radial)** nella scheda Passes (mm, vuoto per impostazione predefinita) sgrossa la barra a livelli con le stesse passate che la finiscono, come in Rotary Flow (vedere [Profondità di passata in Rotary Flow](#stepdown-on-rotary-flow) per i livelli, il taglio a vuoto saltato, i cilindri dei collegamenti e **Max passes**). Le differenze sono:

- Le passate vengono pianificate una sola volta, con il valore di **Stock to leave** della lavorazione. Ogni livello mantiene quelle passate all'esterno del proprio cilindro attorno all'asse di rotazione, quindi ogni livello è il raster di finitura, sollevato dove il pezzo si trova all'interno del cilindro.
- Per saltare il taglio a vuoto, il grezzo viene considerato come il cilindro attorno al grezzo del piazzamento, non posizione per posizione. Perciò su una barra a gradini viene percorso in avanzamento più taglio a vuoto che in Rotary Flow, mai meno. Con un angolo di anticipo o di ritardo, i movimenti che il livello superiore ha già tagliato vengono ripercorsi in avanzamento.
- Ogni livello entra lungo il raggio in ciascun tratto che taglia. Perciò una profondità di passata richiede una fresa sferica con taglio al centro: un utensile che deve entrare in rampa viene rifiutato con un messaggio che lo nomina.
- La scala dei livelli legge la sommità dal grezzo del piazzamento e il fondo dal pezzo. Un valore radiale di **Top** o **Bottom** indicato nella scheda Heights viene rifiutato con un messaggio che lo nomina; la fascia Z (Top e Bottom di Part Z) continua a delimitare le passate lungo la barra. Con facce selezionate, il taglio di ogni livello resta entro la zona delle selezioni.
- Gli elementi **Do not touch** vengono evitati solo dalla passata singola. Una profondità di passata con un qualsiasi elemento viene rifiutata con un messaggio che la nomina: cancellare gli elementi o lasciare vuota la profondità di passata. Anche un pezzo che non è un solido di rivoluzione (le passate avvolte) non accetta una profondità di passata.
- Ogni livello viene controllato rispetto al pezzo con la sfera pianificata. Accanto a una parete rivolta trasversalmente al raggio (il lato di una sede per chiavetta), un livello che dovrebbe ritirarsi andando dentro la parete viene rifiutato con un messaggio che lo nomina, e non viene mai tagliato.
- Se il campo è vuoto si ottiene lo stesso programma di prima, e il file di progetto non scrive le chiavi. Tramite MCP, impostare `stepdown` e `max_passes` nei `params` di `add_operation` o `edit_operation`. Una profondità di passata non maggiore di 0, un valore di Max passes inferiore a 1 o un valore di Max passes senza profondità di passata vengono rifiutati quando li si applica o si apre il file.

**Rifiuti comuni:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (il pezzo sta in piedi sul proprio asse: le passate lungo una barra verticale sono i suoi anelli, usare Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (l'altezza è letta come raggio attorno all'asse della barra e non supera il raggio del pezzo: aumentarla); "Rotary Parallel: a stepdown needs the setup's stock ..." (la profondità di passata richiede il grezzo del piazzamento); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (la profondità di passata ricava il limite superiore dal raggio del grezzo e quello inferiore dal pezzo); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (con la profondità di passata ogni tratto viene iniziato lungo il raggio: serve una fresa sferica con taglio al centro); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (servono più livelli del massimo di passate: aumentare il massimo o la profondità di passata); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (la profondità di passata non tiene conto degli elementi "Do not touch": rimuoverli da questa lavorazione o lasciare vuota la profondità di passata); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (la profondità di passata esegue il taglio a livelli radiali di un pezzo che ruota attorno al proprio asse, e questo pezzo non è un solido di rivoluzione); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita i livelli della profondità di passata: impostare la profondità di passata o cancellare max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (con una fresa a candela piana: l'avvicinamento o allontanamento di passata, i cui movimenti vengono aggiunti dopo l'appoggio dell'utensile sul pezzo e verificati per una sfera, non è ancora verificato per una fresa piana o toroidale: impostarlo su none) (lo stesso con "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (l'arco di un avvicinamento o allontanamento tangenziale è verificato rispetto al pezzo, non rispetto al grezzo lasciato dai livelli della profondità di passata: disattivarlo oppure lasciare vuota la profondità di passata).

**Do not touch** in **Geometry > Boundary** protegge facce del modello o catene di bordi, come in 3D Finish (vedere [Rotary Guided](#rotary-guided) per il modo in cui le passate si fermano prima di toccarli).

## Rotary Offset

<!-- catalog:examples:start -->
**Casi di esempio**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vista di passate di sgrossatura che si avvolgono attorno a un pezzo tornito.](../../../operation-paths.svg#RotaryOffset)

**Uso:** sgrossatura di una barra tornita per avvolgimento: ogni livello asporta dalla superficie esterna un incremento radiale, con le passate distribuite attorno alla barra. Sceglierla per sgrossare prima di Rotary Contour o Rotary Parallel.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Altezza di sicurezza Z / Z superiore / Z inferiore | posizioni lungo l'asse ricavato per adattamento; la scala dei livelli sgrossa solo tra di esse |
| Altezze | Raggio di sicurezza | disattivato; quando è attivo, la riga Clearance Z è nascosta: Rotary Offset non legge Clearance Z, e il suo valore ritorna quando il raggio di sicurezza è disattivato. Top Z resta: è una posizione lungo l'asse |
| Altezze | Profondità di passata (radiale) | 5 |
| Passate | Passo laterale | 3, come lunghezza d'arco sviluppata attorno alla barra |
| Passate | Sovrametallo | 0 |
| Passate | Strategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passate | Anticipo / inclinazione laterale / inclinazione massima | 0 / 0 / 90 |
| Passate | Tolleranza | 0.05 (il margine ammesso per la verifica) |
| Avvicinamento / Allontanamento | Inserimento | Penetrazione, in direzione radiale (anche Ramp, Helix, Arc) |
| Avvicinamento / Allontanamento | Fine livello | Sollevamento diritto (anche Arc) |

**Inserimento e fine livello.** Con **Entry** impostato su **Plunge**, ogni livello inizia con una discesa radiale nel grezzo. **Ramp** e **Helix** scendono in ogni livello lungo il taglio o attorno a un foro. L'angolo di rampa e l'angolo dell'elica sono angoli reali sulla punta dell'utensile, al raggio di ciascun livello, non sullo sviluppo in piano, quindi nessuna parte di un inserimento è più ripida dell'angolo impostato (il centro della sfera, più esterno, ha una pendenza minore). Un'elica definita dal suo passo mantiene quella discesa per ogni giro. Un Ramp senza un angolo proprio procede a zig-zag con l'angolo di rampa da livello a livello. Con **Entry** impostato su **Plunge**, nulla viene mappato: un collegamento di livello Keep down che scende in rampa lungo un anello mantiene il proprio angolo di rampa da livello a livello così come misurato sullo sviluppo in piano. Con **Level end** impostato su **Arc**, ogni livello termina con un quarto di arco che sale lungo il suo ultimo taglio, invece che con un sollevamento diritto. Il suo raggio è il raggio dell'arco, oppure il diametro dell'utensile se non è impostato alcun raggio dell'arco.

Ogni inserimento e ogni allontanamento deve stare nell'area che il livello ha liberato, sotto il raggio di sicurezza, e senza interferire con il pezzo nel programma con le pose dell'utensile. Dove uno di essi non ci sta, quel livello mantiene la penetrazione o il sollevamento diritto. La riga di stato indica il livello tramite il suo raggio e ne dà il motivo, per esempio "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Se un inserimento o un allontanamento passa troppo vicino al pezzo nel programma con le pose dell'utensile (la sfera, o l'utensile sopra di essa lungo la sua posa, inclinato con l'eventuale angolo di anticipo o inclinazione laterale: i taglienti, il gambo e il portautensile ai rispettivi diametri, oppure il collo disegnato dell'utensile e il corpo modellato del portautensile dove presenti), tutti i livelli usano la penetrazione e il sollevamento diritto, e la riga di stato ne spiega il motivo. Quel programma viene controllato allo stesso modo; se anch'esso non supera il controllo, la lavorazione viene rifiutata con entrambi i motivi. **Level end: Arc** è disponibile solo su Rotary Offset. Tramite MCP è il parametro della lavorazione `links.approach.level_exit_arc` (`true` per l'arco). Il file di progetto scrive questa chiave solo quando l'arco è attivo.

Con **Strategy** impostato su **Zigzag**, ogni livello rifinisce le proprie pareti con un anello di chiusura. Questo elimina le creste tra le estremità delle file sulle superfici piane e sulle altre pareti perpendicolari alle file. Un anello che compie il giro completo salta i bordi duplicati della giunzione, quindi non esegue due volte il taglio della stessa linea di giunzione. Un contorno di limitazione che non attraversa la giunzione si chiude normalmente. Controllare la traiettoria generata; questo non modifica i rifiuti di Adaptive sulla giunzione descritti di seguito.

L'avvolgimento apre il pezzo lungo una giunzione. Dove nessun angolo di giunzione passa libero dalle feature del pezzo, per esempio su un tamburo a gradini da un file STEP con una tasca avvolta nella sua superficie esterna, l'avvolgimento fa passare il taglio di giunzione dritto attraverso una fascia liscia della superficie esterna o di un fondello, al centro della più larga di tali fasce, lontano da tutte le feature. Il pezzo viene rifiutato solo quando una feature compie l'intero giro, così che ogni angolo la incontra.

**Rifiuti comuni:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (l'avvolgimento rotativo richiede un solido chiuso, ma la mesh è aperta: alcuni bordi delimitano una sola faccetta, cioè c'è un foro nella superficie); "at every angle the seam could take (a feature all the way round), ..." (a ogni angolo possibile per la giunzione, con una feature che compie l'intero giro); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (una feature non tornita, come un piano, una sede per chiavetta o un foro trasversale, attraversa la giunzione dell'avvolgimento); "the wrapped work has no radial extent to rough" (il pezzo avvolto non ha estensione radiale da sgrossare); "the height window leaves no station of the work to rough" (l'intervallo di altezze non lascia alcuna posizione del pezzo da sgrossare).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vista di passate di flusso che si raccordano tra due bordi elicoidali selezionati su un rotore tornito.](../../../operation-paths.svg#RotaryFlow)

**Uso:** finitura di una fascia elicoidale su un pezzo tornito, come il fianco di dente di un rotore a vite o una scanalatura a spirale, su un asse rotativo continuo a 4 assi. Le passate si raccordano da un bordo guida selezionato al successivo, così ogni passata segue l'elica. Sceglierla quando gli anelli (Rotary Contour) o le passate diritte (Rotary Parallel) attraversano la fascia con un angolo sfavorevole.

**Selezioni:** una o più catene di bordi nella scheda Geometry: i bordi della fascia. Non ci sono Top Z né Bottom Z: le catene selezionate delimitano la fascia. Le catene selezionate vengono lette come un unico insieme ordinato:

- Con due catene si lavora una fascia compresa tra di esse.
- Con tre o più catene si lavora una fascia per ogni coppia adiacente. Una catena di limitazione condivisa riceve il taglio una sola volta, non due.
- Una singola catena elicoidale lavora il giro completo: il suo secondo bordo è la spira successiva della stessa catena.
- Una catena orientata in senso contrario rispetto a quella abbinata viene percorsa al contrario, e le note lo segnalano. Non è necessario invertire una selezione.

Rotary Flow rifiuta un insieme di guide in cui due catene guida qualsiasi si toccano o si incrociano, non solo quelle adiacenti. Il messaggio di rifiuto indica le due guide e il punto di incrocio.

**Rotation axis.** L'asse è dichiarato, non solo ricavato per adattamento: è l'asse proprio della lavorazione, altrimenti l'asse rotativo della macchina passante per l'origine pezzo. In mancanza di entrambi, l'asse viene adattato al modello come per Rotary Contour.

Un asse dichiarato non richiede una forma di rivoluzione. Un cilindro con taglio obliquo (un'estremità in squadra, l'altra tagliata ad angolo), un rotore a vite, un pezzo ovale o a lobi e un D-flat accettano la linea dichiarata, sia che si tratti dell'asse proprio della lavorazione sia della linea dell'asse rotativo della macchina. La valutazione legge la linea dichiarata stessa e mai un nuovo adattamento. Quando un adattamento affidabile del pezzo giace sulla stessa linea, la linea dichiarata viene accettata. Quando un adattamento affidabile giace su una linea diversa, la lavorazione viene rifiutata con un messaggio che nomina l'asse ricavato dal pezzo stesso e chiede di allineare il pezzo, e la linea dichiarata non viene mai sostituita senza avviso. Un pezzo senza una rivoluzione affidabile (una forma libera) accetta la prima linea dichiarata. Su un pezzo che è di rivoluzione con poche feature alle estremità, come il piano terminale inclinato, il controllo tollera la minoranza di facce discordanti. La sfera raggiunge le valli di un pezzo a lobi, e il controllo sul volume spazzato dalla sfera verifica comunque ogni movimento emesso rispetto a ogni faccetta. Gli altri tipi di lavorazione rotativa continuano a rifiutare un pezzo che non ha una forma di rivoluzione.

**Keep the cut off the tool's tip.** In punta, una fresa sferica ruota con una velocità di taglio quasi nulla, quindi sfrega invece di tagliare. Questa riga della scheda Passes sposta il taglio lontano dalla linea centrale dell'utensile, con uno di due metodi che svolgono la stessa funzione. Sceglierne uno nel menu a discesa; sotto di esso compaiono solo le righe di quel metodo, con una riga che spiega che cosa fa sulla macchina:

- **Off** (il valore predefinito): l'utensile sta sopra l'asse ed esegue il taglio sulla propria linea centrale.
- **Tilt the tool**: le righe **Tool lead angle**, **Side tilt angle** e **Max tilt**. L'utensile si inclina rispetto alla direzione radiale secondo gli angoli; **Max tilt** è il cono entro cui l'inclinazione può aprirsi e non limita nient'altro. Su una macchina con due assi rotativi, entrambi si muovono per mantenere l'inclinazione. Su una macchina con un solo asse rotativo (una tavola a 4 assi), l'angolo di anticipo ruota l'utensile attorno a quell'asse rotativo, inclinandolo verso il lato in cui ogni passata ruota attorno all'asse; una passata che corre lungo l'asse, o che ruota in entrambi i versi (una guida con curva a S), viene rifiutata in fase di generazione con un messaggio che la nomina, e così pure un'inclinazione laterale, che inclina l'utensile verso l'asse rotativo. Su una macchina di tornitura-fresatura il cui unico asse rotativo è il C del mandrino, il valore C assegnato ai movimenti mantiene l'utensile motorizzato nella sua posizione radiale, quindi qualsiasi inclinazione viene rifiutata in fase di generazione con un messaggio che la nomina. L'utensile assume l'orientamento inclinato della passata in aria, sopra il pezzo, ed esegue la penetrazione mantenendo tale orientamento.
- **Shift the tool**: la riga **Lateral shift**. L'utensile resta verticale, in direzione radiale, e la sfera sta di quella distanza di fianco all'asse, in modo che il taglio sia eseguito dal suo fianco e non dalla punta: un valore positivo indica il lato anteriore (-Y macchina, su un asse A attorno a +X), un valore negativo il lato posteriore. Le altezze restano la componente radiale. Uno spostamento richiede un asse dichiarato (quello proprio della lavorazione o l'asse rotativo della macchina); con un asse ricavato per adattamento viene rifiutato, perché un tale asse non ha un lato anteriore né posteriore. Uno spostamento troppo grande perché la sfera raggiunga il pezzo viene rifiutato con un messaggio che lo nomina.

Cambiare il metodo nel menu a discesa non modifica alcun valore: il vecchio metodo resta nel programma finché non si imposta un valore di quello nuovo, e a quel punto viene accantonato. **Off** imposta entrambi i metodi a 0; finché la pagina resta sulla lavorazione, scegliendo di nuovo un metodo se ne recuperano i valori. Un progetto che dichiara sia un'inclinazione sia uno spostamento (salvato prima che i due si escludessero a vicenda, o impostato tramite MCP) mostra la scelta come da correggere, con le righe di entrambi i metodi aperte, e la generazione lo rifiuta: "Rotary Flow: lead/side tilt and shift both set; pick one" (anticipo o inclinazione laterale e spostamento sono entrambi impostati: sceglierne uno). Impostare uno dei due a 0, oppure scegliere il metodo da mantenere.

**L'utensile.** Una fresa sferica, una fresa a candela piana o una fresa toroidale. Le ultime due seguono le passate di flusso della sfera: ogni punto viene spostato verso l'esterno lungo l'asse utensile finché la fresa reale non appoggia sul pezzo. Su una faccia piana l'utensile sta perpendicolare al piano, come nell'orientamento della sfera, e la attraversa con un solo movimento.

> Un programma con una fresa a candela piana o un utensile torico **non può ancora essere postprocessato**. Il controllo rileva un sovrataglio della fresa reale nel pezzo, ma non misura il materiale che la fresa lascia, perciò il post viene rifiutato. Usare una fresa sferica per un pezzo che si vuole tagliare.

Con questi due utensili, la lavorazione rifiuta i casi seguenti, indicando nel messaggio il caso rifiutato:

- un sovrametallo;
- una profondità di passata;
- un avvicinamento o allontanamento di passata: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (l'avvicinamento o allontanamento di passata, i cui movimenti sono pianificati e verificati per una sfera, non è ancora verificato per un utensile piano o toroidale: impostarlo su none);
- un angolo di anticipo o di ritardo;
- uno spostamento laterale;
- gli stili di collegamento **Spiral** e **Spiral lap** (usare **Lift**).

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Raggio di sicurezza | 25 sopra la sommità del grezzo, inteso come raggio del centro sfera attorno all'asse; è visualizzato come un [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Altezze | Raggio di ritiro | disattivato: collegamenti al raggio di sicurezza |
| Passate | Asse di rotazione | segue la macchina |
| Passate | Tenere il taglio lontano dalla punta dell'utensile | Off: la sfera sta sopra l'asse |
| Passate | Sovrametallo | 0: la sfera scorre a contatto con il pezzo |
| Passate | Profondità di passata (radiale) | Una passata: tutta la profondità in un solo livello (vedere [Profondità di passata in Rotary Flow](#stepdown-on-rotary-flow)) |
| Passate | Numero massimo di passate | Nessun limite; visibile quando è impostata una profondità di passata |
| Passate | Passo laterale | Auto: secondo la legge della cresta; un valore dichiarato è la spaziatura al raggio più esterno della fascia |
| Passate | Stile di collegamento | Lift |
| Passate | Anticipo / inclinazione laterale / inclinazione massima (Tilt) | 0 / 0 / 90 |
| Passate | Spostamento laterale (Shift) | 0 |
| Passate | Altezza della cresta | 0.05: l'altezza di cresta massima ammessa tra le passate |
| Avvicinamento / Allontanamento | Attacco e uscita tangenziali | disattivato: la penetrazione radiale all'inizio di ogni passata e il sollevamento radiale alla sua fine; attivato, un raggio in mm (2 all'attivazione) |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione / Fresatura concorde | 1200 / 300 / attiva |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Sovrametallo nei tipi rotativi a sfera

**Stock to leave** nella scheda Passes (mm, 0 per impostazione predefinita) lascia materiale sul pezzo per una passata successiva. È lo stesso in Rotary Flow, Rotary Guided e Rotary Parallel. Il centro della sfera resta di altrettanto più lontano dal pezzo, lungo la normale alla superficie: la lavorazione calcola sul pezzo una sfera di raggio `r + stock to leave`. Gli arresti alle estremità ripide, gli arresti alle estremità sottili e le protezioni della sfera in movimento sono calcolati per questa sfera più grande, così ogni movimento rispetta il sovrametallo. Il programma NC riporta comunque la punta della sfera reale.

- Usarlo per sgrossare o semifinire con una sfera grande, poi finire con lo stesso tipo e una sfera più piccola a 0.
- Verify valuta il programma rispetto al pezzo ingrossato del sovrametallo. Il sovrametallo non viene segnalato come materiale residuo. Una sfera che entra nel sovrametallo è considerata un sovrataglio (gouge). La cuspide tra le passate è misurata per la sfera reale sulla superficie ingrossata, quindi la cresta è quella lasciata dalla sfera reale.
- Il limite dell'incremento laterale è quello della sfera reale. Un incremento laterale troppo grande per la sfera reale a 0 viene rifiutato anche con un sovrametallo.
- 0 produce lo stesso programma di prima, e il file di progetto non scrive la chiave.
- Un valore negativo viene rifiutato quando lo si applica o si apre il file. Un valore così grande che la sfera ingrossata non ha una dimensione finita viene rifiutato alla generazione.
- Le Notes riportano il sovrametallo.
- I raggi di sicurezza e di ritiro sono raggi del centro sfera, quindi non cambiano. In Rotary Parallel sono raggi di punta: i movimenti in rapido e i collegamenti stanno allora più all'esterno di una quantità pari al sovrametallo.
- In Rotary Parallel, una fascia radiale dichiarata contiene il taglio: le passate restano tra Top R e Bottom R dichiarati, con il sovrametallo. Se una passata non può restare nella fascia, la lavorazione viene rifiutata e il movimento viene nominato. In Rotary Guided la fascia è espressa in raggi del centro sfera, quindi il sovrametallo non la modifica.
- La lavorazione successiva viene valutata rispetto al grezzo dichiarato, non al grezzo lasciato dalla passata con sovrametallo. Questo è sicuro, ma la lavorazione successiva può segnalare un collegamento o un portautensile all'interno di grezzo già asportato.

<a id="stepdown-on-rotary-flow"></a>

### Profondità di passata in Rotary Flow

**Stepdown (radial)** nella scheda Passes (mm, vuoto per impostazione predefinita) sgrossa la fascia a livelli con lo stesso schema di flusso che la finisce. Ogni livello è lo schema di finitura, mantenuto all'esterno di un cilindro attorno all'asse di rotazione:

- Il cilindro del primo livello sta una profondità di passata all'interno del raggio esterno del grezzo del piazzamento. Ogni livello successivo si tiene una profondità di passata più all'interno. L'ultimo livello è lo schema di finitura stesso, con il valore **Stock to leave** proprio della lavorazione (o sul pezzo quando è 0).
- Dove il pezzo si trova all'interno del cilindro di un livello, quel livello segue il cilindro. Dove il pezzo sporge all'esterno, il livello segue il pezzo. Quindi in ogni posizione nessun livello esegue un taglio di più di una profondità di passata sotto il livello superiore, misurata radialmente. Questo vale in una scanalatura troppo stretta per i livelli superiori come sul diametro aperto.
- Ogni livello viene controllato rispetto al pezzo ingrossato del sovrametallo, con la stessa regola di Stock to leave. Verify asporta il grezzo movimento per movimento, quindi il gambo e il portautensile di ogni livello sono controllati rispetto al grezzo lasciato dai livelli precedenti.
- **I tagli a vuoto vengono saltati.** Un movimento in cui l'intero utensile resta all'esterno del grezzo non viene eseguito in avanzamento. Nemmeno un movimento il cui taglio è già stato eseguito da un livello superiore viene ripetuto in avanzamento. Con lo stile di collegamento **Lift** la passata viene eseguita in tratti che effettuano realmente un taglio. Tra due tratti l'utensile esegue il ritiro al cilindro di collegamento, si posiziona con l'asse rotativo ed esegue la penetrazione, come tra due passate. Un livello che non esegue alcun taglio viene scartato.
  - Il grezzo viene letto attorno all'asse, posizione per posizione: una barra a gradini, o una barra in cui una sgrossatura precedente ha lasciato una scanalatura o una faccia piana, viene letta così com'è, non come il cilindro che la racchiude. Ogni faccetta della mesh del grezzo conta con il suo vertice più esterno, perché la mesh di una barra tonda è un poligono di corde e la barra reale arriva fino ai vertici. Quindi le facce piane di un pezzo grezzo rettangolare o esagonale contano, su tutta la loro larghezza, alla distanza dei loro spigoli.
  - La verifica legge l'intero utensile lungo il movimento: la sfera, i taglienti, il gambo e il portautensile (come li riporta la libreria utensili; nulla sopra il portautensile). Con un anticipo o un'inclinazione laterale, l'utensile è inclinato rispetto alla direzione radiale, e un movimento sopra un gradino basso può comunque portare i taglienti o il gambo dentro un gradino alto accanto. Un movimento del genere viene eseguito in taglio.
  - Senza anticipo né inclinazione laterale, un movimento appartiene già al livello superiore quando entrambi i suoi centri sfera stanno all'esterno del cilindro di quel livello. Con un anticipo o un'inclinazione laterale, la posa dipende dalla direzione del movimento, quindi un movimento conta come già eseguito dal livello superiore solo quando un livello superiore ha compiuto esattamente lo stesso movimento: le stesse posizioni della punta dell'utensile e le stesse pose dell'utensile.
  - La mesh del grezzo deve essere chiusa. Se non lo è, la profondità di passata legge il cilindro che la racchiude, e le Notes lo indicano.
  - Anche ciò che hanno asportato le precedenti lavorazioni di fresatura dello stesso piazzamento è zona di taglio a vuoto: una sgrossatura indicizzata (3+2), una sgrossatura con asse rotativo o una a 3 assi, con una fresa a candela integrale, una fresa toroidale o una fresa sferica. Le Notes indicano quante lavorazioni sono state lette. Conta solo ciò che il taglio di quegli utensili ha sicuramente asportato, qualche centesimo di millimetro all'interno delle loro traiettorie. In caso di dubbio, il movimento viene eseguito in taglio.
  - Un utensile viene letto dai suoi valori numerici (diametro, raggio di arrotondamento sugli spigoli, lunghezza dei taglienti), non da una forma di fresa disegnata.
  - Non vengono letti i cicli di foratura, la tornitura, le frese a inserti, le lavorazioni soppresse, i membri di una cartella di serie e le traiettorie con compensazione nel controllo numerico. Non viene letta nemmeno una lavorazione non ancora generata. Una profondità di passata in una cartella di serie non legge alcuna lavorazione precedente.
  - Non viene letto nulla quando il programma consente al controllo numerico di levigare o raccordare la traiettoria: **Smoothing** attivo nelle opzioni del postprocessore del piazzamento attivo o del piazzamento proprio della profondità di passata (qualunque sia il tipo della lavorazione precedente); Fanuc con controllo di contornatura AI (AI contour control); LinuxCNC con il controllo di traiettoria G64 P (la sua impostazione predefinita); Tormach PathPilot, Mach3, Mach4 e TinyG, le cui intestazioni scrivono sempre G64; un file di script del postprocessore, o un postprocessore non nominato qui, o una copia modificata di un postprocessore fornito. Usare LinuxCNC con il controllo di traiettoria G61, o un postprocessore che non scrive alcuna parola di raccordo, affinché la profondità di passata legga i tagli precedenti.
  - Un post o opzioni del post scelti solo al momento del postprocessamento (`cam.post` di uno script, oppure `--cps` e `--post-option` sulla riga di comando) vengono controllati in quel momento. Se raccordano la traiettoria e la profondità di passata ha letto tagli precedenti, il post viene rifiutato con un messaggio che nomina la profondità di passata. Selezionate quel post e quelle opzioni per il piazzamento e generate di nuovo la profondità di passata: allora esegue quel taglio a vuoto.
  - Nessun taglio eseguito prima di una sonda che imposta uno spostamento origine viene letto: la sonda sposta il sistema di riferimento. Una sonda soppressa non viene scritta dal post e non muove nulla.
  - Le correzioni lunghezza utensile e di usura, e la levigatura della traiettoria che il controllo numerico applica in base alle proprie impostazioni, si considerano impostate dall'operatore, come per ogni altra lavorazione. Su un controllo numerico che leviga la traiettoria per impostazione predefinita (per esempio una Haas con G187 attivo per impostazione predefinita, o un Fanuc il cui controllo di contornatura AI (AI contour control) è impostato da un parametro), disattivate questa funzione, oppure non usate una profondità di passata dopo lavorazioni precedenti.
  - Lo spazio vuoto più profondo di quanto i taglienti della fresa a sfera possano raggiungere non viene saltato.
  - Quando una lavorazione precedente cambia, viene spostata nel programma o viene soppressa, oppure quando cambiano il post, le sue opzioni o **Smoothing**, la profondità di passata diventa obsoleta: generatela di nuovo.
  - Se le lavorazioni precedenti non hanno lasciato nulla da tagliare, la profondità di passata viene pianificata come se non avessero eseguito alcun taglio, e le Note lo segnalano.
- I cilindri di collegamento e di sicurezza vengono alzati, dove necessario, affinché la sfera passi libera dal grezzo. Le Note segnalano quando ciò avviene.
- **Max passes** limita il numero di livelli. Un grezzo che richiede più livelli di quanti ne consenta questo limite viene rifiutato: il taglio non viene mai eseguito con un numero inferiore di livelli. Si può impostare solo con una profondità di passata: se si riporta la profondità di passata a una sola passata, il valore viene cancellato.
- Le Note riportano la profondità di passata, i livelli e i relativi cilindri, i movimenti saltati su ogni livello e l'eventuale livello eliminato.
- Se lasciato vuoto, si ottiene lo stesso programma di prima e il file di progetto non scrive le chiavi. Tramite MCP, impostate `stepdown` e `max_passes` nei `params` di `add_operation` o `edit_operation`.
- **Con uno stile di collegamento a spirale** ogni livello è l'intera spirale, mantenuta all'esterno del cilindro del livello, e l'utensile non si solleva all'interno di un livello. L'ultimo livello è la spirale di finitura stessa. Tra due livelli l'utensile si porta sul cilindro di sicurezza, indicizza ed esegue la penetrazione all'avanzamento di penetrazione.
  - Il taglio a vuoto viene saltato solo prima del primo taglio di un livello e dopo il suo ultimo taglio. Tra i due l'utensile resta abbassato all'avanzamento di taglio, anche dove il livello superiore ha già finito quella zona. Le Note riportano quanti movimenti di ogni livello, e quanti millimetri, vengono percorsi in avanzamento senza più grezzo.
  - **Lift** salta quel taglio a vuoto, ma esegue un ritiro e una penetrazione a ogni interruzione. Su una barra tonda in un pezzo grezzo tondo c'è poco o nulla da saltare, e la spirale dà il programma più corto. Su un ovale o su una faccia piana in un pezzo grezzo tondo i livelli profondi eseguono il taglio solo su una parte di ogni giro, e la spirale percorre in avanzamento il resto.
  - Ogni livello fa ruotare l'asse rotativo nello stesso verso, quindi l'angolo dell'asse continua a crescere da un livello all'altro.
  - Dove la spirale scende radialmente lungo una parete, come in una scanalatura anulare, ogni livello scende più in profondità di quello superiore nello stesso punto, e una sfera più in profondità copre un angolo più ampio. Lì il lato della sfera può incontrare più di una profondità di passata di grezzo, in una sottile striscia lungo la parete, e il suo centro un po' di più. Su una scanalatura di 3 mm tagliata con una fresa a sfera di 2.5 mm con una profondità di passata di 1 mm abbiamo misurato fino a 1.06 mm al centro e 2.56 mm sul lato con **Spiral**, e 1.13 mm e 2.68 mm con **Spiral lap**. Ogni livello che scende genera un avviso: la lavorazione mostra **Review**, la sua pagina e l'elenco Issues nominano il livello, e il post non viene bloccato. L'avviso legge solo il percorso dell'utensile, non il grezzo accanto alla discesa, quindi è prudente: può nominare un livello il cui lato resta entro una profondità di passata. Usate **Lift** dove quel carico è importante: le sue passate non scendono in questo modo.
- Una profondità di passata richiede il grezzo del piazzamento. Una profondità di passata non maggiore di 0, un valore di Max passes inferiore a 1, o un Max passes senza profondità di passata vengono rifiutati quando si applica l'impostazione o si apre il file.

**Limiti della profondità di passata.**

- I livelli eseguono il taglio solo sulla fascia. Il grezzo accanto a una fascia che non avvolge tutto il pezzo resta a tutta altezza. Il gambo o il portautensile di un livello profondo può urtare quella parete. Verify segnala allora una collisione del gambo o del portautensile e blocca il post. Usate una fascia che copra il grezzo, un tagliente più lungo, oppure sgrossate prima il resto.
- La profondità di passata limita la profondità radiale di ogni livello. Su una parete inclinata trasversalmente alla passata, la sfera esegue anche un taglio laterale, come in qualsiasi passata di finitura. Il carico di taglio non viene controllato.
- Un angolo di anticipo o un'inclinazione laterale che la passata di finitura non può verificare viene rifiutato su ogni livello, con un messaggio che lo nomina.

**Link style.** **Lift**, l'impostazione predefinita, esegue il ritiro di ogni passata sul cilindro di collegamento e si sposta lateralmente. **Spiral** mantiene l'utensile nel taglio. Su una fascia completa, dove entrambi i bordi sono anelli chiusi che si incontrano entro il passo laterale, la fascia è un'unica spirale continua: entra sul primo bordo, gira in un solo verso, avanza di un passo laterale a ogni giro ed esce sul secondo bordo. Non ci sono giunzioni, né movimenti di collegamento, né giri per la via più lunga, quindi in corrispondenza di una giunzione non resta alcuna striscia non tagliata. Su una coppia aperta, **Spiral** attraversa in rampa la superficie della fascia di un passo laterale a ogni giro; dove la superficie non consente di verificare che l'attraversamento sia sicuro, al suo posto si usa il salto **Lift**. **Spiral lap** mantiene questo schema a giro e rampa, anche su una fascia completa. Quando la fascia ruota su un asse C con corsa limitata, entrambi gli stili a spirale vengono rifiutati con un messaggio che li nomina: non hanno un collegamento con ritiro in cui riavvolgere l'asse C. In questo caso usate **Lift**, oppure una macchina il cui asse C ruota senza limiti.

**Tangential lead.** La scheda Lead in / Lead out ha lo stesso raccordo tangenziale di Rotary Guided. Con il raccordo attivo, l'utensile non esegue più la penetrazione diritta verso il basso sull'inizio di ogni passata, né si solleva diritto dalla sua fine, dove quei segni resterebbero sulla fascia finita. Entra lungo un semicerchio del raggio indicato che incontra la passata muovendosi lungo di essa, ed esce lungo il semicerchio speculare. Il cerchio giace nel piano della passata e della direzione radiale dall'asse, e l'utensile mantiene il proprio orientamento lungo di esso: l'asse rotativo non gira durante un raccordo. Con un angolo di anticipo o di ritardo, o uno spostamento laterale, anche il raccordo mantiene quell'orientamento. Il raccordo si usa ovunque l'utensile si sollevi: sulla prima passata, tra le passate con il collegamento **Lift**, tra le fasce e all'uscita dall'ultima passata. Un collegamento **Spiral** che resta nel taglio non ha raccordi: la spirale riceve un solo avvicinamento per entrarvi e un solo allontanamento per uscirne. Dove un collegamento **Spiral** ripiega sul salto **Lift**, quel salto ha il raccordo. Ogni raccordo viene controllato prima di essere scritto, come quelli di Rotary Guided: deve restare sotto il raggio di ritiro (o il raggio di sicurezza), e nessuna parte dell'utensile - la sfera, il tagliente, il gambo e il portautensile, ciascuno al proprio diametro e con la propria estremità piana - può toccare il pezzo in alcun punto lungo la penetrazione o il sollevamento, il semicerchio, o la rotazione di un utensile inclinato fuori dal materiale. I raccordi vengono controllati rispetto al modello, non al grezzo. Un raccordo che non supera il controllo viene omesso: quella passata mantiene la sua penetrazione o il suo sollevamento, e le note indicano la passata (passata 3 della fascia 1) e il motivo. L'ultima nota conta i raccordi scritti. Un raggio non maggiore di 0 viene rifiutato con un messaggio che lo nomina. Il raccordo non si può ancora combinare con un **Stepdown** o con un **Stock to leave** maggiore di 0: ciascuno viene rifiutato con un messaggio che lo nomina ("the tangential lead is not proved on a stepdown level" (il raccordo tangenziale non è verificato su un livello di profondità di passata), "... with a stock to leave" (... con un sovrametallo)), perché il raccordo di un livello non viene ancora controllato rispetto al grezzo lasciato dal livello superiore, e un raccordo con sovrametallo non è ancora verificato da un capo all'altro della lavorazione. Disattivate il raccordo per quelle passate.

**Rifiuti frequenti:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (Rotary Flow richiede almeno una catena guida selezionata e non ne ha ricevuta nessuna: selezionare un bordo elicoidale per un giro completo, oppure i due bordi che delimitano la fascia); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (le fasce tra le catene avanzano in direzioni opposte: selezionare le catene guida nell'ordine delle fasce lungo la superficie); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (Rotary Flow interpreta l'altezza della distanza di sicurezza come raggio del centro sfera attorno all'asse dichiarato: aumentarla); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Flow richiede una fresa sferica, una fresa a candela piana o una fresa toroidale); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (con una fresa a candela piana: la funzione indicata non è ancora verificata per una fresa piana o toroidale); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (il movimento N ruota l'utensile su una traiettoria che le lettere del controllo non seguono: ruotare il pezzo attorno a X oppure usare una fresa sferica) (il caso di una fresa piana o toroidale su un pezzo ruotato attorno a Y, dove una rotazione dell'utensile farebbe passare `B` attraverso il punto di riavvolgimento a 180 gradi); "Rotary Flow: a stepdown needs the setup's stock ..." (una profondità di passata richiede il grezzo del piazzamento); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (servono N livelli, ma il numero massimo di passate è M: aumentare il numero massimo di passate o la profondità di passata); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita i livelli della profondità di passata: impostare stepdown, oppure cancellare max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (qui un livello della profondità di passata non può mantenere la spirale all'esterno del proprio fondo, perché la curva attraversa l'asse di rotazione: usare lo stile di collegamento Lift, oppure lasciare vuota la profondità di passata).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Casi di esempio**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vista di passate che percorrono la lunghezza di una barra tornita, ciascuna curvata come il bordo guida selezionato che la dirige.](../../../operation-paths.svg#RotaryGuided)

**Per:** la finitura di un pezzo ritorto o scanalato su un asse rotativo continuo a 4 assi, come un pezzo grezzo di punta da trapano elicoidale, una barra ritorta o una vite con passo elicoidale variabile, con passate che percorrono la lunghezza del pezzo. Ogni passata segue la torsione delle guide selezionate, quindi l'utensile taglia lungo le scanalature, non di traverso. Sceglierla quando le passate rettilinee di Rotary Parallel attraversano la torsione con un angolo sfavorevole, oppure quando il senso della torsione si inverte lungo il pezzo.

**Selezioni:** una o più catene di bordi nella scheda Geometry: le guide. Una guida è un bordo che corre lungo il pezzo, in un solo verso lungo l'asse, nella direzione in cui vanno le passate: il bordo di una scanalatura, uno spigolo o una linea di giunzione lungo la barra. Non selezionare un anello di estremità o un orlo che gira attorno al pezzo. Rotary Flow li accetta come lati della sua fascia, ma una guida non può essere uno di questi: un anello o un orlo di questo tipo torna indietro lungo l'asse, e Rotary Guided lo rifiuta nominandolo nel messaggio. Lo dice la prima riga del gruppo Selection della scheda Geometry, e il suo suggerimento al passaggio del mouse riporta la regola completa.

Le catene che hanno un'estremità in comune si uniscono in un'unica guida, e la scheda Geometry le denomina **Guide 1**, **Guide 2** e così via: Ctrl+clic (Cmd+clic su macOS) aggiunge il tratto successivo di una linea di giunzione. Una faccia o un punto vengono rifiutati. Una giunzione tangente di un modello STEP (dove un raccordo incontra una parete) si può selezionare solo quando il modello ha la sua tabella delle facce B-rep. Se la giunzione non si illumina, importare di nuovo il modello.

**Le guide dirigono; non delimitano.** A differenza di Rotary Flow, le guide non segnano i bordi dell'area. Le passate coprono l'intero pezzo, tutto attorno e da un'estremità all'altra lungo l'asse. Tra due guide la torsione di ogni passata sfuma da una guida alla successiva. Per lavorare solo un tratto della lunghezza, indicare una **Axial window**.

- Ogni passata procede in un solo verso lungo l'asse e taglia in concordanza (o in fresatura discorde) allo stesso modo. Tra le passate l'utensile si solleva fino al raggio di ritiro (o al raggio di sicurezza) e torna sul lato di partenza.
- Dove il senso della torsione si inverte, le passate lo seguono e lì l'asse A inverte il moto; le note indicano in quale stazione.
- Una guida che torna indietro lungo l'asse (un anello di estremità, per esempio) viene rifiutata con un messaggio che la nomina: una passata non può seguirla da un'estremità all'altra. Viene rifiutata anche una guida più corta di un diametro della sfera lungo l'asse (un orlo di estremità in squadro non copre alcuna lunghezza lungo di esso). Entrambi i messaggi di rifiuto dicono che cosa selezionare in alternativa.

**Rotation axis.** Come per Rotary Flow: l'asse dichiarato dalla lavorazione stessa, altrimenti l'asse rotativo della macchina passante per l'origine pezzo, altrimenti l'asse adattato al modello. Un **Lateral shift** richiede un asse dichiarato.

**Keep the cut off the tool's tip.** La stessa riga presente in [Rotary Flow](#rotary-flow), con **Tilt the tool** disabilitato: questo tipo di lavorazione non ha ancora l'inclinazione dell'utensile, e un anticipo o un'inclinazione laterale dichiarati da un progetto vengono rifiutati in fase di generazione (la scelta risulta allora Tilt, con le relative righe aperte affinché si possano impostare a 0). **Shift the tool** apre **Lateral shift**.

**Do not touch.** Nella scheda Geometry, sotto **Boundary**, scegliere **Pick protected**, selezionare le facce o le catene di bordi da cui l'utensile deve stare lontano (una faccia finita, una faccia di riferimento, l'estremità serrata), scegliere **Done**, impostare **Clearance** e premere **Apply**. Una passata che porterebbe la sfera, i taglienti o il gambo più vicino a un elemento protetto di quanto consenta la distanza di sicurezza si ferma prima di esso, si solleva fino al raggio di ritiro e riparte dopo di esso. Le note nominano ogni elemento protetto e quanti tratti si sono fermati su di esso. Viene controllato anche il collegamento sopra l'elemento: se il raggio di ritiro è così basso che il sollevamento, lo spostamento trasversale o la penetrazione si avvicinano più della distanza di sicurezza, la lavorazione viene rifiutata con "raise the retract" (aumentare il ritiro); aumentare **Retract** (e **Clearance**) oppure ridurre la distanza di sicurezza. Ogni movimento viene poi controllato rispetto agli elementi protetti con l'utensile completo, portautensile compreso; un movimento ancora troppo vicino viene rifiutato con un messaggio che lo nomina e non può essere postprocessato. L'asse di rotazione e le guide continuano a leggere l'intero modello. Con un **Stock to leave**, l'utensile resta lontano da un elemento protetto della distanza di sicurezza più il sovrametallo, come negli altri tipi. Rotary Parallel funziona allo stesso modo.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Raggio di sicurezza | 25 sopra la sommità del grezzo, inteso come raggio del centro sfera attorno all'asse; è visualizzato come un [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Altezze | Raggio di ritiro | disattivato: collegamenti al raggio di sicurezza |
| Passate | Asse di rotazione | segue la macchina |
| Passate | Tenere il taglio lontano dalla punta dell'utensile | Off; Shift the tool apre **Lateral shift** (0). Tilt the tool non può essere scelto: in questo tipo di lavorazione non c'è ancora l'inclinazione dell'utensile |
| Passate | Sovrametallo | 0: la sfera scorre sul pezzo (come in [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Passate | Profondità di passata (radiale) | Una passata: l'intera profondità in un solo livello (vedere [Profondità di passata in Rotary Guided](#stepdown-on-rotary-guided)) |
| Passate | Numero massimo di passate | Nessun limite; visibile quando è impostata una profondità di passata |
| Passate | Passo laterale | Auto: secondo la legge della cresta; un valore indicato è la distanza massima tra i centri sfera di passate adiacenti, in ogni stazione (le passate sono spaziate in modo non uniforme) |
| Passate | Altezza della cresta | 0.05: l'altezza di cresta massima ammessa tra le passate |
| Passate | Finestra assiale | disattivata: l'intero pezzo lungo l'asse; da e a in mm lungo l'asse a partire dall'origine pezzo |
| Avvicinamento / Allontanamento | Attacco e uscita tangenziali | disattivato: la penetrazione radiale all'inizio di ogni passata e il sollevamento radiale alla sua fine; attivato, un raggio in mm (2 all'attivazione) |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione / Fresatura concorde | 1200 / 300 / attiva |

**L'utensile.** Una fresa sferica, una fresa a candela a testa piatta o un utensile torico. La fresa a candela a testa piatta e la fresa torica seguono le passate della sfera, con ogni punto spostato verso l'esterno lungo il proprio radiale finché la fresa reale (la sua faccia piana, il suo bordo o il suo spigolo arrotondato) non appoggia sul pezzo. Ogni movimento tra due di questi punti viene controllato con la fresa reale e, dove necessario, diviso in tratti di taglio più corti. Dove una passata attraversa una zona piana con l'asse rotativo fermo, i tratti allineati su una stessa retta vengono riuniti, così la passata resta un unico movimento lungo. Un utensile torico la cui lunghezza del tagliente è inferiore al suo raggio di arrotondamento sugli spigoli viene rifiutato, e il messaggio lo nomina: il controllo non è in grado di leggere lo spigolo di un utensile di questo tipo in una passata che ruota.

> Un programma con una fresa a candela piana o un utensile torico **non può ancora essere postprocessato**. Il controllo rileva un sovrataglio della fresa reale nel pezzo, ma non misura il materiale che la fresa lascia, perciò il post viene rifiutato. Usare una fresa sferica per un pezzo che si vuole tagliare.

Con una fresa a candela a testa piatta o un utensile torico, la lavorazione rifiuta, nominandoli nel messaggio:

- uno spostamento laterale;
- un sovrametallo;
- una profondità di passata o un numero massimo di passate;
- l'attacco tangenziale;
- elementi **Do not touch**;
- un grezzo che prosegue oltre un'estremità del modello, a meno che la finestra assiale non si fermi prima di tale estremità di almeno il diametro dell'utensile più la tolleranza;
- un angolo di anticipo o di inclinazione laterale (rifiutato per ogni utensile in questo tipo).

L'utensile è disposto lungo il radiale dall'asse. L'angolo di anticipo e l'inclinazione laterale non sono ancora disponibili in questo tipo; un progetto che li indica viene rifiutato con un messaggio che li nomina, e la scheda Passes mostra allora i due angoli, in modo da poterli impostare a 0.

**Tangential lead.** Con l'attacco attivo, l'utensile non penetra più dritto verso il basso sull'inizio di ogni passata, né si solleva dritto dalla sua fine, dove quei segni resterebbero sulla superficie finita. Entra lungo un semicerchio del raggio indicato, che incontra la passata muovendosi lungo di essa, ed esce lungo il semicerchio speculare. Il cerchio giace nel piano della passata e del radiale dall'asse, quindi si alza dal pezzo come fa la penetrazione, e l'utensile mantiene il proprio assetto per tutto il cerchio: l'asse rotativo non ruota durante un attacco. Un attacco viene usato ovunque l'utensile si sollevi: sulla prima passata, tra le passate, dove un vuoto divide una passata e in uscita dall'ultima passata. Ogni attacco viene controllato prima di essere scritto: deve restare sotto il raggio di ritiro (o il raggio di sicurezza), e nessuna parte dell'utensile (la sfera, il tagliente, il gambo e il portautensile, ciascuno con il proprio diametro e con la propria estremità piatta, ingranditi su ogni lato dell'eventuale sovrametallo, anche sull'estremità piatta) può toccare il pezzo in alcun punto lungo la penetrazione o il sollevamento, il semicerchio o la rotazione in aria di un utensile inclinato. Gli attacchi vengono controllati rispetto al modello, non al grezzo: un attacco in un vano che è ancora grezzo lo attraversa in avanzamento, come farebbe la penetrazione. Un attacco che non supera il controllo viene omesso: quella passata mantiene la sua penetrazione o il suo sollevamento, e le note indicano la passata e il motivo. L'ultima nota conta gli attacchi scritti. Un raggio non maggiore di 0 viene rifiutato con un messaggio che lo nomina.

<a id="stepdown-on-rotary-guided"></a>

### Profondità di passata in Rotary Guided

**Stepdown (radial)** nella scheda Passes (mm, vuoto per impostazione predefinita) sgrossa il pezzo a livelli con le stesse passate guidate che lo finiscono. I livelli seguono la legge di [Profondità di passata in Rotary Flow](#stepdown-on-rotary-flow):

- Il primo livello tiene le passate all'esterno di un cilindro che si trova una profondità di passata più all'interno del raggio esterno del grezzo del piazzamento; ogni livello successivo le tiene una profondità di passata ancora più all'interno. L'ultimo livello è la passata di finitura stessa, al valore di **Stock to leave** proprio della lavorazione (o sul pezzo quando tale valore è 0). Perciò il taglio di nessun livello scende più di una profondità di passata sotto il livello superiore, misurata in direzione radiale.
- **I tagli a vuoto vengono saltati.** Un tratto di passata che è fuori dal grezzo, o che il livello superiore ha già tagliato, non viene percorso in avanzamento. Ogni passata viene eseguita nei tratti che danno un taglio nel grezzo. Tra due tratti l'utensile esegue il ritiro lungo la radiale fino al cilindro di collegamento, si indicizza ed esegue la penetrazione lungo la radiale successiva, come tra due passate. Un livello che non taglia nulla viene eliminato, e le note lo segnalano. Questa versione considera come grezzo il cilindro attorno al grezzo del piazzamento, non il grezzo che lavorazioni precedenti hanno asportato.
- Ogni livello viene controllato rispetto al pezzo maggiorato del sovrametallo, e l'intero programma viene controllato di nuovo con la sfera reale rispetto al pezzo. La verifica asporta il grezzo movimento per movimento, quindi il gambo e il portautensile di ogni livello vengono controllati rispetto al grezzo lasciato dai livelli precedenti.
- **Do not touch** agisce su ogni livello come sulla passata di finitura: ogni livello si ferma prima di un elemento protetto e prosegue dopo di esso, e ogni collegamento e ogni raccordo tra livelli viene controllato rispetto agli elementi. Un livello al quale gli elementi protetti non lasciano alcun taglio da eseguire viene eliminato, e le note lo segnalano.
- I cilindri di collegamento e di sicurezza vengono alzati, dove necessario, affinché la sfera passi libera dal grezzo. Le Note segnalano quando ciò avviene.
- **Max passes** limita il numero di livelli. Un grezzo che richiede più livelli di quanti ne consenta questo limite viene rifiutato: il taglio non viene mai eseguito con un numero inferiore di livelli. Si può impostare solo con una profondità di passata: se si riporta la profondità di passata a una sola passata, il valore viene cancellato.
- Le Notes riportano la profondità di passata, i livelli e i relativi cilindri, e gli eventuali livelli eliminati.
- Se lasciato vuoto, si ottiene lo stesso programma di prima e il file di progetto non scrive le chiavi. Tramite MCP, impostate `stepdown` e `max_passes` nei `params` di `add_operation` o `edit_operation`.
- Una profondità di passata richiede il grezzo del piazzamento e una fresa sferica che taglia al centro: in ogni tratto si entra con una penetrazione lungo il raggio, nel grezzo lasciato dal livello superiore. Un **Lateral shift** funziona con una profondità di passata; gli angoli di anticipo e di inclinazione laterale restano rifiutati in questo tipo, con o senza di essa.
- Una profondità di passata con **Tangential lead** attivo viene rifiutata con un messaggio che la nomina. Un attacco viene controllato rispetto al pezzo, non rispetto al grezzo lasciato dai livelli superiori, e il suo arco va oltre l'inizio del tratto: oltre l'estremità del pezzo, lì c'è del grezzo su cui nessun livello ha eseguito un taglio. Disattivare l'attacco per i livelli di sgrossatura; la passata di finitura senza profondità di passata può mantenerlo. Una profondità di passata non superiore a 0, un Max passes inferiore a 1, o un Max passes senza profondità di passata vengono rifiutati quando li si applica o si apre il file.

**Rifiuti comuni:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Su una macchina con corsa limitata dell'asse rotativo, una passata che ruota oltre la corsa viene rifiutata, e il post viene bloccato con un messaggio che ne nomina la causa.

## Sgrossatura a più assi

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vista di livelli di sgrossatura con assi utensile che si inclinano vicino alle pareti.](../../../operation-paths.svg#MultiAxisRough)

**Uso:** la sgrossatura livello per livello della Tasca 3D, movimento per movimento, con il mandrino orientato dove una parete o un angolo lo richiede e verticale dove un fondo non lo richiede. Sceglierla al posto della Tasca 3D quando, con orientamento verticale, il gambo o il portautensile arriverebbero a una parete profonda.

**Selezioni:** nessuna; sgrossa attorno all'intero modello. Come una [Tasca 3D](@/guide/operations/operations-3d.md#3d-pocket) sull'intero modello, svuota fino al contorno del grezzo, compreso il grezzo lontano dalla sagoma, e si estende attraverso le imboccature degli intagli aperti senza lasciare una cresta pari al raggio utensile. Gli altri pezzi restano protetti dagli stessi controlli.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Profondità di passata | 5 |
| Passate | Incremento laterale / Sovrametallo | 3 / 0 |
| Passate | Strategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passate | Anticipo / inclinazione laterale / inclinazione massima | 0 / 0 / 90 |
| Passate | Evita collisioni del gambo | disattivato |
| Passate | Tolleranza | 0.05 (il margine ammesso per la verifica) |
| Avvicinamento / Allontanamento | Inserimento | Penetrazione |

I suoi rifiuti sono quelli della Tasca 3D, più i controlli di orientamento descritti sopra.

<a id="multi-axis-deburr"></a>

## Sbavatura a più assi

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Sezione di un utensile per smussi inclinato su una rottura dello spigolo, con un fianco sul piano dello smusso.](../../../operation-paths.svg#MultiAxisDeburr)

**Uso:** la rottura degli spigoli della [Sbavatura](@/guide/operations/operations-3d.md#deburr) con l'asse utensile inclinato su ogni rottura. Un fianco del cono giace sul piano dello smusso, così gli spigoli che un cono verticale non può raggiungere ricevono la stessa rottura.

**Selezioni:** nessuna; come la Sbavatura, trova gli spigoli esposti del modello, con gli stessi filtri degli spigoli e la stessa dimensione della rottura dello spigolo. Il grezzo deve essere il modello sorgente stesso. Il piazzamento può contenere altri pezzi. Ogni movimento viene controllato rispetto a essi alla propria inclinazione, e anche mentre l'inclinazione cambia. L'utensile non devia per aggirare un altro pezzo: una traiettoria che vi entra viene comunque generata, ma la verifica la segnala e il post la rifiuta. Lo stesso controllo viene ripetuto al momento del post, quindi viene trovato anche un pezzo aggiunto o spostato in seguito.

Un anello chiuso di spigoli rivolto verso l'utensile, come l'imboccatura di una finestra o il bordo di una tasca, viene lavorato tutto intorno con un unico taglio continuo. A ogni angolo l'utensile gira nel punto in cui si incontrano le linee di punta dei due spigoli (la giunzione a quartabuono), non nel vertice, così l'angolo ed entrambe le estremità di ogni spigolo rettilineo ricevono la rottura dello spigolo.

**Utensile:** una fresa per smussi. Un altro tipo di utensile viene rifiutato ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...").

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Larghezza della rottura dello spigolo | 0.5 |
| Geometria | Angolo minimo dello spigolo | 40 |
| Geometria | Spigoli non raggiungibili | Salta con nota (o Rifiuta) |
| Passate | Modalità asse | Inclinazione a 5 assi (o rotativo a 4 assi, A attorno a X) |
| Passate | Anticipo / ritardo / inclinazione massima | 0 / 0 / 30 |
| Passate | Protezione di gambo e portautensile | Sempre attiva |

Il limite di inclinazione, l'anticipo e il ritardo sono limitati ciascuno da 0 a 85 gradi, e 0 è ammesso. Un valore fuori dall'intervallo viene rifiutato con nome del campo, intervallo e valore, per esempio "max_tilt_deg must be from 0 to 85 degrees (got 86)". Un'inclinazione, cioè la differenza tra anticipo e ritardo, superiore al limite di inclinazione viene rifiutata indicando i tre valori. `list_operation_types` di MCP riporta l'intervallo dei tre campi.

**Raggiungibilità.** Qui l'inclinazione massima è misurata dall'orientamento naturale dello spigolo, e l'anticipo meno il ritardo deve restare entro di essa. Uno spigolo senza un orientamento libero entro l'inclinazione massima è fuori portata: **Skip with note** lo tralascia e lavora gli altri, **Refuse** arresta la lavorazione. Il cono, il gambo e il portautensile vengono controllati rispetto al pezzo in ogni orientamento. Quando ci sono spigoli esposti ma nessun orientamento ne raggiunge alcuno, la lavorazione viene rifiutata con "no pose reaches the picked edges" (oppure gli spigoli esposti all'interno della finestra programmata). Il messaggio riporta l'inclinazione massima, il numero di segmenti che ne sono al di fuori e il numero di quelli bloccati da gambo, portautensile o cono, ciascuno con la sua prima posizione. Aumentare **Max tilt**, usare Axis5, usare un utensile che sporga di più dal suo portautensile, oppure eseguire la rottura di quegli spigoli in un altro piazzamento.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
