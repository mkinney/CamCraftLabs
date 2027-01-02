> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Postprocessare un job per Agie Classic Cut 2S

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

CamCraft scrive direttamente il contorno nominale, il manifesto delle risorse e lo script del pezzo. Il job si apre con zero passi di erosione. Richiede acciaio per stampi a freddo (materiale 0001), filo Berco Cut 0.25 mm e una finitura obiettivo di Ra 0.30 µm. Prima di assegnare qualsiasi passo di taglio, verificare sul controllo numerico installato la tecnologia effettivamente applicata al lavoro. Il controllo numerico calcola gli offset e le ripassate. L'anteprima del centro filo di CamCraft usa una distanza di finitura rappresentativa di 0.005 mm.

## Postprocessare dall'area di lavoro Wire EDM

1. Montare **AGIECUT Classic 2S (template)** come macchina del piazzamento. Nell'editor macchina, aprire **EDM** e aggiungere una condizione con ID **AGIE_QN2**, ruolo **rough**, diametro del filo **0.25 mm** e distanza di anteprima **0.005 mm**. Applicare questa modifica alla macchina montata. Scegliere **Agie Wire EDM (AgieVision)** nel selettore del post processor.
2. Definire un grezzo rettangolare allineato agli assi di al massimo 350 × 250 mm in pianta. Scegliere uno spessore del grezzo di 15, 20, 40 o 80 mm. Il grezzo e l'origine pezzo devono rientrare insieme in tale ingombro. Verificare sul controllo numerico Agie Control il riferimento pezzo (datum) installato e la corsa disponibile degli assi. CamCraft rifiuta i profili con un limite di corsa X o Y dichiarato, perché la sua anteprima non può verificare l'intera traiettoria residente rispetto a tale limite. Posizionare la prima origine pezzo, non ruotata, sulla faccia superiore del grezzo. La sua posizione XY determina le coordinate del job.
3. Usare un solo pezzo modellato e creare una sola **Wire Contour**. Per un numero di punzoni da due a nove sullo stesso grezzo, seguire **Raggruppare punzoni trattenuti** più avanti. Per un'apertura di matrice, seguire **Selezionare un'apertura di matrice** più avanti. Per due aperture in una sola lamiera grossa, seguire **Raggruppare due aperture di matrice in una sola lamiera grossa** più avanti. Per un punzone, selezionare il modello completo del punzone. Usare un punzone con lati retti, pareti verticali ed estremità piane sui piani del grezzo. Le facce inclinate rispetto agli assi sono supportate. Lasciare almeno 0.4 mm di grezzo intorno al poligono nominale. Gli spigoli acuti possono richiedere più grezzo: il post processor verifica anche l'intersezione delle due linee di offset delle facce e l'ingombro del filo in movimento in quello spigolo. CamCraft verifica ogni spigolo con l'offset di sgrossatura misurato per lo spessore del grezzo selezionato. Il margine di grezzo include il raggio del filo di 0.125 mm. Alcuni contorni rientranti sono supportati. Uno spigolo interno stretto non supera la verifica se l'offset di sgrossatura per lo spessore del grezzo selezionato lascia più di 0.002 mm nel vertice nominale. I segmenti corti e le facce molto ravvicinate non superano la verifica se le traiettorie di sgrossatura adiacenti potrebbero incontrarsi. Il punzone deve avere una faccia esterna retta che consenta all'attacco di restare interamente dal lato dello sfrido. I corpi aggiuntivi, i sottoprofili selezionati, i fori e i gradini vengono rifiutati. Selezionare un filo da 0.25 mm e la condizione **AGIE_QN2**. Impostare i piani di lavoro sulle facce superiore e inferiore del grezzo e specificare come viene trattenuto il punzone. L'impostazione di trattenuta conferma il sostegno del punzone quando viene staccato. Mantenere il filo verticale. La conicità, il taglio a quattro assi, lo svuotamento completo (burnout), le ripassate esplicite, i ponticelli e i modelli di dispositivo portapezzo non sono supportati.
4. Posizionare nello sfrido il centro di un foro di infilaggio del filo preforato da 2 mm. L'intero foro deve trovarsi all'interno del grezzo. Prevedere un avvicinamento perpendicolare a una faccia retta, in un punto lontano dalle sue estremità, con almeno 3 mm di attacco e almeno 3 mm di faccia retta su ciascun lato del punto di inserimento. Generare la lavorazione.
5. Aprire **Post**, scegliere **One program** e lasciare le impostazioni generali del post processor ai valori predefiniti. In **Wire EDM technology**, impostare **Separation cut length (mm)** su **1.0**. Per un contorno chiuso, il valore zero lascia la separazione non specificata e blocca il post processor. Per una troncatura aperta, vedere **Postprocessare una troncatura aperta diritta**. Questa lunghezza si applica al segmento di separazione generato dal controllo numerico Agie Control. Verificarne la posizione, le ripassate e la sequenza di distacco nell'anteprima del job del controllo numerico. Inserire la cartella principale e un **Job folder name** nuovo, ad esempio `PUNCH40`. Usare al massimo otto lettere maiuscole o cifre, iniziando con una lettera. Il post processor pubblica l'intera directory dopo la convalida. Per conservare un job precedente, assegnare a quello nuovo un nome diverso.

### Selezionare un'apertura di matrice

Usare una lamiera grossa di 20 mm di spessore, che resta in macchina, con una sola apertura passante, facce di estremità piane e pareti verticali. Gli altri spessori di lamiera grossa vengono rifiutati: il controllo numerico ha verificato il ciclo per matrici solo a 20 mm. Nella scheda **Geometry** di Wire Contour, scegliere **Edges** e fare doppio clic su uno spigolo del bordo superiore dell'apertura per prendere l'intero bordo, oppure fare Ctrl+clic o Shift+clic sui suoi spigoli collegati, uno per uno. Impostare il lato del filo su **Die** e impostare **Freed piece captured** quando il piazzamento trattiene lo sfrido staccato. CamCraft confronta il bordo selezionato con l'apertura a tutta altezza della lamiera grossa. Una tasca cieca, uno spigolo esterno o un bordo incompleto vengono rifiutati.

Gli spigoli arrotondati di un solido (un modello STEP) sono scritti come archi. CamCraft rilegge ogni arco dalla mesh del modello, come fa la Wire Contour, e l'oggetto ISO ha gli stessi blocchi `G03` che per un disegno dell'apertura. Allora si applicano le condizioni di **Apertura di matrice da una catena DXF di linee e archi**. Se gli archi non possono essere scritti, CamCraft usa le sfaccettature come pareti rette, e un rifiuto dice anche perché gli archi non sono stati scritti.

Un'apertura di pareti rette deve essere convessa. Il controllo numerico applica l'offset di una matrice verso l'interno dell'apertura, quindi ogni spigolo dell'apertura è uno spigolo interno della lamiera grossa. Uno spigolo non supera la verifica se l'offset di sgrossatura della riga da 20 mm (0.245 mm) lascia più di 0.002 mm nel vertice nominale. Uno spigolo a squadra non supera la verifica. Le sfaccettature di una mesh, come quelle sulle estremità sfaccettate dell'esempio, la superano quando sono abbastanza lunghe da mantenere separati i loro spigoli di sgrossatura. Lasciare almeno 0.4 mm di lamiera grossa e di grezzo tra ogni parete e il bordo del grezzo.

Posizionare l'intero foro di infilaggio del filo da 2 mm all'interno dell'apertura. CamCraft entra nella parete retta più vicina che abbia almeno 3 mm di attacco dal foro e almeno 3 mm di parete retta su ciascun lato del punto di inserimento perpendicolare. Il punto di inserimento resta ad almeno 0.4 mm da ogni altra parete. L'oggetto ISO elenca l'apertura nominale in senso antiorario a partire dal punto di inserimento, e lo script di piazzamento indica il lato matrice (`c_die`).

### Raggruppare due aperture di matrice in una sola lamiera grossa

Usare una sola lamiera grossa, che resta in macchina, con esattamente due aperture passanti, un solo piazzamento, un grezzo da 20 mm e la stessa condizione filo **AGIE_QN2** per entrambe le lavorazioni. La lamiera grossa deve essere l'unico modello, senza alcun disegno posizionato. Creare una **Wire Contour** per ciascuna apertura. Selezionare il bordo superiore di ciascuna apertura, inserire il relativo foro di infilaggio del filo all'interno di quell'apertura e confermare la trattenuta del suo sfrido. Ogni apertura deve rispettare le regole di **Selezionare un'apertura di matrice** riportate sopra. Lasciare una fascia libera di lamiera grossa lungo X o Y tra le due zone di taglio. La zona di taglio di ciascun lavoro comprende l'apertura, il relativo foro di infilaggio, l'attacco di 3 mm, lo spigolo di sgrossatura più lontano e il raggio del filo di 0.125 mm. Generare entrambe le lavorazioni e postprocessare in una nuova cartella del job con un nome di al massimo sette caratteri. CamCraft rifiuta un punzone e una matrice nello stesso gruppo, la stessa apertura selezionata due volte, una lamiera grossa con un altro numero di aperture e AGIE_BERCO_RA035.

Eseguire l'esempio originale a due aperture dalla radice del progetto.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

La cartella `DUODI20` contiene due file ISO, un SBR e un SBL. Il lavoro di sinistra `CUT1` infila il filo in X−35.5 Y0. Il lavoro di destra `CUT2` infila il filo in X24.5 Y0. Entrambi i lavori indicano il lato matrice (`c_die`) e fanno riferimento a una sola qualità CCB030. Assegnare la riga TECCUT a ciascun lavoro.

Nella verifica offline sul controllo numerico, ogni lavoro mostrava **Matrijs** e `CCB030[4]` dopo TECCUT, con offset di 0.245, 0.155, 0.140 e 0.134 mm all'interno della relativa apertura. La verifica formale non ha segnalato errori. Il plot ha eseguito prima il taglio della passata principale di entrambe le aperture, poi le due separazioni di 1 mm, quindi le tre ripassate di `CUT1` e le tre ripassate di `CUT2`. Nessun movimento di taglio ha attraversato la lamiera grossa tra le aperture. Sostenere entrambi gli sfridi prima che il controllo numerico dia il consenso a ciascun tratto di separazione. Prima di eseguire il job, verificare nell'anteprima del controllo numerico ogni offset verso l'interno e il distacco di entrambi gli sfridi.

<a id="qn2-offsets-by-stock-thickness"></a>

### Offset QN2 in base allo spessore del grezzo

Il controllo numerico Agie Control ha calcolato questi offset del centro filo sulle facce esterne rette di un punzone rettangolare sintetico. Tutte le quote sono in millimetri. Il job AgieVision invia la geometria nominale. La tecnologia residente applica ciascun offset. Il riepilogo del post processor riporta gli offset dello spessore selezionato. Verificarli nel controllo numerico prima di GRAFICHECK e FORMALCHECK.

| Spessore del grezzo | Sgrossatura | Ripassata 1 | Ripassata 2 | Ripassata 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

La verifica della distanza di sicurezza arrotonda la somma dell'offset di sgrossatura e del raggio del filo al decimo di millimetro superiore. Per questi quattro spessori si ottengono 0.4 mm su una faccia retta. In uno spigolo a punta il post processor verifica separatamente l'unione a spigolo vivo (miter) per quello spessore. Gli altri spessori vengono rifiutati. Richiedono proprie misurazioni sul controllo numerico.

### Richiedere Ra 0.35 µm per un punzone da 20 mm

Per un solo punzone a poligono chiuso in acciaio per stampi a freddo da 20 mm, è possibile richiedere la qualità **CCB035** invece di CCB030. Aggiungere una condizione di macchina montata con ID **AGIE_BERCO_RA035**, ruolo **rough**, diametro del filo **0.25 mm** e distanza di anteprima **0.005 mm**. Selezionare **AGIE_BERCO_RA035** nel campo della condizione di Wire Contour. Il file di progetto conserva la selezione. Il job richiede **Ra 0.35**, **Te 1.50** e **Tkm 1.00**, con l'opzione di velocità (**Snelheid** sul controllo numerico) attivata e le altre due opzioni disattivate. Il job non attiva alcuna tecnologia: dopo l'importazione il lavoro mostra **CCB035[0]**. Tutti gli altri file del job sono uguali a quelli per CCB030.

Sul controllo numerico offline, l'intestazione TECCUT di questa richiesta mostra **TYPE:VS** e TECCUT preseleziona la tecnologia Ra 0.35 **`estbca25nsn060b035020`**. Identificare la tecnologia tramite questo nome. Il numero nella prima colonna di TECCUT è una distanza di corrispondenza che cambia con la richiesta; non è un numero di riga. Con questa tecnologia assegnata, il lavoro ha **5 passate** (il taglio principale e quattro riprese) con questi offset: **0.234, 0.189, 0.154, 0.139 e 0.129 mm**. L'ultima ripresa procede nella direzione del taglio principale e termina sulla faccia del contorno. Se l'intestazione, la tecnologia preselezionata, il numero di passate o gli offset sono diversi, fermarsi e non eseguire il taglio. Ra è il valore richiesto; solo un taglio reale permette di misurare la superficie.

CamCraft rifiuta AGIE_BERCO_RA035 per altri spessori del grezzo, per un'apertura di matrice, una troncatura aperta, un gruppo di punzoni e un cerchio o uno stadio DXF. Non viene scritto alcun file. Per questi lavori usare AGIE_QN2.

Eseguire `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` in una nuova directory `FINE20`.

### Richiedere Cobra Cut D 0.25 mm per un punzone da 40 mm

Per un punzone a poligono chiuso in acciaio per stampi a freddo da 40 mm, è possibile usare il filo Cobra Cut D 0.25 mm. Aggiungere una condizione macchina montata con ruolo **rough**, diametro del filo **0.25 mm** e gap di anteprima **0.005 mm**, e selezionarla nel campo della condizione di contornatura a filo. Ogni condizione richiede il proprio nome di qualità:

| Condizione | Qualità | Richiesta | Passate | Offset in mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tre opzioni disattivate | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tre opzioni disattivate | 3 | 0.245, 0.165, 0.140 |

Il pezzo e il lavoro impostano entrambi il filo **Cobra Cut D 0.25**. Il job mantiene il taglio di separazione di 1 mm. CamCraft usa il primo offset della qualità per le verifiche della distanza di sicurezza in sgrossatura. Gli offset provengono da due job sintetici offline. Sono valori di movimento; solo un pezzo reale permette di misurare la superficie. Prima di assegnare TECCUT, controllare che il controllo numerico mostri Cobra Cut D 0.25, la qualità richiesta e il numero di passate. Se uno di questi è diverso, fermarsi e non eseguire il taglio.

CamCraft rifiuta AGIE_COBRA_RA030 e AGIE_COBRA_RA070 per altri spessori del grezzo, per un'apertura di matrice, una troncatura aperta, un gruppo di punzoni e un cerchio o uno stadio DXF. Non viene scritto alcun file.

## Provare il punzone sintetico

Dalla radice del progetto, eseguire lo script fornito con una build locale della CLI desktop di CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Lo script importa un punzone rettangolare originale di 40 × 20 × 20 mm, lo posiziona in un grezzo di 80 × 60 × 20 mm e imposta il punto di infilaggio in X−30 Y0. La sua chiamata di post seleziona il taglio di distacco con `options: {separationLengthMm: 1.0}`. Nel lavoro la faccia superiore del grezzo è Z0. La directory `PUNCH40` contiene il contorno nominale in `PUNCH40.ISO`, il relativo riferimento di importazione in `PUNCH40.SBR` e il pezzo, il punto di partenza e la qualità richiesta in `PUNCH40.SBL`. Le destinazioni già esistenti vengono rifiutate. Per creare un altro lavoro, modificare il nome di output nello script.

Per un inserimento obliquo, eseguire `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` con una nuova destinazione `POLY20`. Questo punzone pentagonale ha una faccia di inserimento inclinata 3:4. Il suo foro di infilaggio in X−20.5 Y6 si avvicina a X−12.5 Y0 perpendicolarmente al centro di quella faccia.

Eseguire `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` per una faccia di inserimento 7:10. Il lavoro `SLOPE20` mantiene il foro eseguito al trapano in X−20.5 Y6. Il suo inserimento perpendicolare cade tra coordinate ISO a cinque decimali. CamCraft può spostare l'inserimento fino a 0.00001 mm verso lo sfrido, conservando l'attacco, lo spazio per il distacco e la distanza di sicurezza della passata di sgrossatura. Entrambi i lavori si aprono con zero passi di erosione, come il lavoro rettangolare.

Eseguire `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` per un intaglio rientrante largo 20 mm e profondo 1 mm. Il lavoro `NOTCH20` entra in X−20 Y0 dal foro in X−30 Y0. La punta nominale dell'intaglio è in X0 Y9. Il lavoro si apre con zero passi di erosione, come gli altri lavori.

Eseguire `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` per un'apertura di matrice. Lo script seleziona il bordo superiore completo di una lamiera grossa di 60 × 60 × 20 mm in un grezzo di 70 × 70 × 20 mm. L'apertura a 38 lati ha pareti diritte in X±12.5 ed estremità semicircolari sfaccettate. Il lavoro `DIE20` entra nella parete in X−12.5 Y0 dal foro in X−5.5 Y0. Si apre con zero passi di erosione. Il suo script di piazzamento è il piazzamento del punzone con il lato matrice.

## Raggruppare punzoni trattenuti

Usare un solo piazzamento con un grezzo di 20 mm e da due a nove punzoni modellati completi. Creare una **Wire Contour** per ogni punzone. Selezionare il modello del punzone, il lato filo **Punch** e, per tutti, lo stesso utensile a filo e la stessa condizione **AGIE_QN2**. Assegnare a ogni lavorazione il proprio foro di infilaggio e confermare la trattenuta separatamente per ogni punzone. Ogni modello deve essere il punzone di una sola lavorazione. Un altro modello, un disegno posizionato, un'apertura di matrice, una troncatura aperta o una decima lavorazione vengono rifiutati.

Mantenere una fascia libera lungo X o Y tra le aree di taglio complete di ogni coppia di punzoni, anche di due punzoni non adiacenti nel programma. L'area di ogni punzone comprende il solido, il foro di infilaggio, l'attacco di 3 mm, lo spigolo di sgrossatura più lontano della riga 20 mm e il raggio del filo di 0.125 mm. CamCraft rifiuta il job quando due aree non sono separate, e il messaggio indica i nomi dei due lavori. Questa verifica può rifiutare alcune disposizioni annidate o diagonali sicure.

Scegliere un nuovo nome del job di massimo sette lettere e cifre. Il post aggiunge una cifra al nome per ogni oggetto ISO, per esempio `PAIR201.ISO` e `PAIR202.ISO`. L'unico SBR elenca tutti gli oggetti ISO e l'unico SBL ha un gruppo con i lavori `CUT1`, `CUT2` e così via, nell'ordine del programma. Tutti i lavori usano l'origine del grezzo e l'unica qualità richiesta. Ogni lavoro si apre con zero passi di erosione. Assegnare TECCUT a ogni lavoro. Nell'anteprima del controllo numerico, controllare la sequenza del profilo e del distacco e il foro di infilaggio di ogni lavoro. Il controllo numerico può completare le passate di profilo di tutti i punzoni prima di avviare i rispettivi tagli di distacco.

Eseguire l'esempio originale dalla radice del repository:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Il punzone rettangolare di sinistra inizia in X-30 Y0. Il punzone a cinque lati di destra inizia in X1 Y0. Copiare insieme tutti e quattro i file della directory `PAIR20`.

L'esempio con tre punzoni scrive un lavoro `TRIO20` di cinque file. L'esempio a griglia posiziona nove punzoni rettangolari con un passo di 32 mm su un grezzo di 120 × 100 × 20 mm e scrive undici file nella directory `NINE20`. Ogni punzone inizia 13 mm a sinistra del proprio centro.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprocessare una troncatura aperta diritta

Usare acciaio per stampi a freddo da 20 mm, Berco Cut 0.25 mm e AGIE_QN2. Modellare il solido da conservare come un unico prisma a tutta altezza. Selezionare lo spigolo diritto della parete, parallelo a X o a Y, che raggiunge facce opposte del grezzo rettangolare. In **Geometry**, scegliere **Left** o **Right** in modo che il solco di taglio si trovi sul lato dello sfrido nel verso di percorrenza della catena selezionata. Deselezionare **Start hole stated**. Il post AgieVision prolunga ogni estremità del taglio nominale di 4 mm nel vuoto, fuori dal materiale. Usa un avvicinamento perpendicolare separato a ogni estremità.

Bloccare con brida in modo indipendente entrambi i pezzi risultanti. Tenere ogni brida lontana dall'intera traiettoria del filo, dalle code di 4 mm e da entrambi gli avvicinamenti di 3 mm. La passata di sgrossatura stacca completamente lo sfrido prima di tre ulteriori riprese. Con il solo raccoglitore lo sfrido può muoversi. Centrare il grezzo sui punti medi delle corse X e Y installate. In **Passes**, confermare **Both pieces clamped through all passes** e **Stock centered in installed XY travel**. Il post verifica le code fuori dal materiale, i punti di avvicinamento, l'origine pezzo e l'inviluppo del filo rispetto alla corsa centrata di 350 × 250 mm. Usa l'offset di sgrossatura della riga 20 mm (0.245 mm) più il raggio del filo di 0.125 mm. Usare una distanza di sicurezza di uscita di 3.6 mm o inferiore.

Scegliere **Agie Wire EDM (AgieVision)**, impostare **Separation cut length (mm)** a zero e scegliere una nuova directory di output. Il controllore alterna il verso della corsa attraverso il pezzo nelle passate successive. Dopo TECCUT, le quattro passate della riga 20 mm hanno offset di 0.245, 0.155, 0.140 e 0.134 mm verso lo sfrido. Prima della lavorazione, esaminare il controllo formale e le quattro passate di taglio tracciate nel grafico.

Eseguire uno dei due esempi originali dalla radice del repository:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Gli esempi selezionano lati opposti di un grezzo sintetico di 80 × 60 × 20 mm. Ciascuno scrive un lavoro AgieVision, chiamato `LOWER20` o `UPPER20`. Ogni lavoro si apre con zero passi di erosione e senza taglio di distacco. Il lavoro di sinistra ha il lato `c_left` e quello di destra ha `c_right`. Il punto di ingresso `stp1` e il punto di uscita `stp2` si trovano 4 mm oltre facce opposte del grezzo e a 3 mm dalla linea, dal lato dello sfrido. Assegnare la riga TECCUT corrispondente sul controllo numerico prima del controllo formale.

## Punzone da un cerchio o uno stadio DXF

Creare un grezzo a parallelepipedo di 20 mm di spessore, importare un profilo DXF e posizionarlo sulla faccia superiore del grezzo. Creare con **Wire Contour** un punzone verticale trattenuto. In **Geometry**, selezionare la catena chiusa del contorno del punzone. La catena deve essere un `CIRCLE` DXF, oppure uno stadio formato da due linee rette e due entità `ARC` semicircolari tangenti con lo stesso raggio. I lati diritti devono essere lunghi almeno 6 mm. L'altra geometria del disegno deve restare fuori dalla zona del taglio.

Il generatore e le leggi del filo usano un poligono che racchiude ogni arco vero entro 0.000025 mm. L'oggetto ISO AgieVision contiene gli archi nominali: blocchi `G03` con i centri esatti degli archi come valori incrementali `I` e `J`. Il controllo numerico applica il proprio offset del filo. Lo script di piazzamento è quello del punzone modellato.

Il job AgieVision ha questi limiti:

- Il profilo ad asola ha lati rettilinei paralleli a X o a Y. Posizionare il foro di infilaggio ad almeno 3 mm all'esterno di un lato rettilineo, con almeno 3 mm di quel lato da ciascuna parte dell'inserimento perpendicolare.
- Il cerchio ha un raggio da 6 a 15 mm. Posizionare il foro di infilaggio su un raggio orizzontale o verticale, ad almeno 3 mm oltre il cerchio. L'oggetto ISO inizia in quel punto del cerchio e ha due semicerchi. Il controllo numerico applica la separazione di 1 mm lungo il cerchio.
- I centri, il raggio e le estremità degli archi devono trovarsi sulla griglia ISO a cinque decimali.
- Il grezzo deve avere almeno 0.4 mm oltre il punto più sporgente di ogni arco, e il foro completo deve trovarsi all'interno del grezzo. Il resto del disegno deve rimanere fuori dalla stessa area.

Le aperture di matrice con archi, le altre altezze del grezzo e i gruppi vengono rifiutati. Eseguire gli esempi originali dalla radice del repository, ciascuno con una destinazione nuova:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Il job `RACE20` ha un profilo ad asola R10, spostato e ruotato di 90 gradi, con i centri delle estremità semicircolari in X−6 Y1 e X10 Y1. Il job `CIRCLE20` ha un cerchio R10 con il foro in X−17 Y0. Il job `NORTH15` ha un cerchio R15 con il foro in X0 Y22.

## Punzone da un anello DXF convesso di linee e archi tangenti

Anche una catena DXF chiusa di entità `LINE` e `ARC` che non sia un cerchio o un profilo ad asola può essere un punzone. Selezionare la catena come per un profilo ad asola. Valgono queste condizioni:

- Ogni giunzione deve essere tangente e l'anello deve essere convesso: ogni arco ruota in senso antiorario attorno al punzone, di non oltre 180 gradi. Gli archi possono avere raggi differenti tra loro, compresi tra 0.5 e 20 mm.
- L'anello ha almeno un lato rettilineo e al massimo 128 segmenti.
- Almeno un lato rettilineo è parallelo a X o a Y. Posizionare il foro di infilaggio ad almeno 3 mm all'esterno di quel lato, con almeno 3 mm di quel lato da ciascuna parte dell'inserimento perpendicolare. Gli altri lati possono essere obliqui.
- Tutte le giunzioni e i centri degli archi devono trovarsi sulla griglia ISO a cinque decimali. Il postprocessore controlla, in unità di griglia, il quadrato esatto del raggio a entrambe le estremità di ogni arco e la direzione tangente in ogni giunzione.
- Il grezzo deve avere almeno 0.4 mm oltre ogni estremo dell'anello, e il foro completo deve trovarsi all'interno del grezzo. Il resto del disegno deve rimanere fuori dalla stessa area.

Il generatore e le leggi del filo usano un poligono con un massimo di 2,048 (duemilaquarantotto) vertici che racchiude ogni arco vero entro 0.000025 mm. L'oggetto ISO AgieVision mantiene ogni punto finale nominale e ogni centro d'arco. Il controllo numerico applica il proprio offset del filo a ogni arco e a ogni tratto rettilineo.

Eseguire gli esempi originali dalla radice del repository, ciascuno con una destinazione nuova:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Il job `ROUND20` ha quattro archi negli angoli con raggi alternati di 6 e 4 mm, e il foro in X0 Y−21. Il job `THREEARC` ha tre archi R5 con ampiezze di circa 143.13, 126.87 e 90 gradi, un lato rettilineo obliquo e il foro in X12 Y−12.

## Apertura di matrice da una catena DXF di linee e archi

Una catena DXF chiusa di entità `LINE` e `ARC` può essere un'apertura di matrice in una lamiera grossa da 20 mm. L'apertura può essere rientrante: parti della lamiera grossa possono sporgere al suo interno. Impostare il lato del filo su **Die**, selezionare la catena come per un punzone, posizionare il foro di infilaggio all'interno dell'apertura e impostare **Freed piece captured**. Valgono queste condizioni:

- Ogni arco si raccorda tangenzialmente con gli elementi adiacenti. Solo due pareti rettilinee possono incontrarsi in uno spigolo vivo.
- Uno spigolo vivo in cui la lamiera grossa sporge nell'apertura è accettato: il controllo numerico fa girare il filo attorno a esso. Uno spigolo vivo interno della lamiera grossa non è ammesso se l'offset di sgrossatura (0.245 mm) lascia più di 0.002 mm nel vertice. In quel punto usare un raccordo.
- Un arco che ruota in senso antiorario nell'apertura percorsa in senso antiorario (un raccordo interno della lamiera grossa) deve avere un raggio maggiore dell'offset di sgrossatura, 0.245 mm. Il controllo numerico non rifiuta un arco più piccolo: omette quell'arco da ogni passata il cui offset è maggiore ed esegue un taglio a spigolo vivo. CamCraft lo rifiuta. Tutti gli archi hanno raggi da 0.5 a 20 mm.
- Le pareti non adiacenti restano distanti tra loro più di due offset di sgrossatura più lo spigolo di sgrossatura più lungo, circa da 1 a 1.2 mm.
- Almeno una parete rettilinea è parallela a X o a Y. Posizionare il foro all'interno dell'apertura, ad almeno 3 mm da quella parete, con almeno 3 mm di parete da ciascuna parte dell'inserimento perpendicolare. L'intero foro da 2 mm dista più di 1 mm da ogni parete, e l'attacco rettilineo resta a più di 0.4 mm da ogni altra parete. CamCraft entra sulla più vicina di queste pareti.
- Tutte le giunzioni e i centri degli archi devono trovarsi sulla griglia ISO a cinque decimali, con quadrati dei raggi uguali a entrambe le estremità di ogni arco. Il controllo numerico sposta il centro di un arco i cui raggi differiscono leggermente e non traccia alcuna traiettoria quando differiscono di più.
- Lasciare almeno 0.4 mm di lamiera grossa tra ogni parete e il punto più sporgente di ogni arco dell'apertura, da un lato, e il bordo del grezzo, dall'altro. L'altra geometria del disegno non deve toccare l'apertura né entrarvi.

L'oggetto ISO elenca l'apertura nominale in senso antiorario a partire dal punto di inserimento con blocchi `G01`, `G02` e `G03` e centri incrementali `I`/`J`. Lo script di piazzamento è il piazzamento della matrice (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Il job `REENT20` ha angoli R2, un dente con due punte vive sulla parete destra, una linguetta con punta arrotondata R4 sulla parete superiore e il foro in X0 Y−7. Su una copia offline del software del controllo numerico il job è stato importato con zero fasi, ha preso la riga TECCUT per 20 mm e ha superato FORMALCHECK. Il grafico mostrava la passata di sgrossatura all'interno dell'apertura, un arco concentrico per ogni raccordo, una svolta arrotondata a ogni punta del dente e la separazione di 1 mm prima dell'inserimento.

## Aprire il job in Agie Control

Tenere insieme tutti i file della directory del job. Un gruppo di punzoni ha un oggetto ISO per ogni lavoro: importarli tutti. Nel gestore file del controllo numerico, aprire **Imp/exp** e importare l'oggetto ISO in **ISO Sys**. Quindi importare il file SBL in **SBL Sys**, tenendo il file SBR corrispondente accanto al file SBL. Nell'elenco dei pezzi scegliere **New workpiece → Script Files**, selezionare il file SBL importato e confermare con **OK**.

Selezionare il pezzo appena creato. Dopo un'importazione ripetuta, un pezzo precedente può conservare le proprie fasi di lavorazione. Verificare che la geometria ISO e il foro di infilaggio del nuovo lavoro corrispondano al piazzamento. Controllare che il nuovo lavoro mostri **[0]**. A questo punto **FORMALCHECK** dovrebbe segnalare tecnologia non definita.

1. Aprire **Work Details** sul nuovo lavoro. Verificare l'acciaio **0001**, il filo **Berco Cut 0.25**, l'altezza del grezzo selezionata (**15**, **20**, **40** o **80 mm** per un punzone, **20 mm** per una matrice) e la qualità di lavoro effettiva. I valori **CCB030** richiesti sono **Ra 0.30**, **Te 1.50** e **Tkm 1.00**, con tre opzioni disattivate. Per **CCB035** il valore Ra richiesto è **0.35** e l'opzione di velocità è attivata. Controllare le due opzioni visualizzate dal controllo numerico. Una qualità residente con lo stesso nome può contenere valori diversi.
2. Se un valore visibile è diverso, usare **Quality → Define** su questo lavoro per selezionare i valori richiesti. Confermare le impostazioni effettive prima di procedere.
3. Aprire **Technology**, selezionare **TECCUT** e scegliere **Assign** sulla riga corrispondente. Ispezionare le fasi generate. Gli offset di sgrossatura e di ripresa devono concordare, in quell'ordine, con la riga dello spessore del grezzo selezionato in [Offset QN2 per spessore del grezzo](#qn2-offsets-by-stock-thickness). La revisione del postprocessore indica gli stessi quattro offset. Per **CCB035**, controllare invece il nome della tecnologia e i cinque offset in **Richiedere Ra 0.35 µm per un punzone da 20 mm**. Una lamiera grossa per matrice e una troncatura aperta sono sempre spesse 20 mm, quindi usano la riga da 20 mm. Per un grezzo da 20 mm gli offset sono **0.245, 0.155, 0.140 e 0.134 mm**.
4. Eseguire **FORMALCHECK**. Ispezionare errori e avvisi. Salvare il pezzo ed eseguire **GRAFICHECK**. Controllare il riferimento XY (origine) installato e la corsa XY, l'avvicinamento dal foro e la compensazione: all'esterno di un punzone, all'interno di un'apertura di matrice. Verificare la sezione di separazione di 1 mm, la sequenza delle riprese e il sostegno per il distacco del punzone o dello sfrido. CamCraft non comanda una pausa manuale prima del taglio della sezione di separazione.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=it&commit=485ba2026fa8702e87091060be95f53cab10e857) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=it&commit=485ba2026fa8702e87091060be95f53cab10e857).
