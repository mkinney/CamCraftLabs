+++
title = "EDM a filo e a tuffo"
description = "Le lavorazioni Wire Contour, Sinker Burn e Sinker Side Burn: la macchina EDM e le condizioni che richiedono, le loro impostazioni e i valori predefiniti, e i rifiuti che è più probabile incontrare."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per i tipi EDM della barra multifunzione delle [lavorazioni](@/guide/operations/_index.md): **Wire Contour**, l'unico tipo del gruppo **Wire EDM**, e **Sinker Burn** e **Erosione a tuffo laterale** (con didascalia **Side Burn**), i due tipi del gruppo **Sinker EDM**. Per le schede stesse e per ciò che si seleziona con un clic, vedere quella pagina; per il significato generale di un rifiuto, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

Le lunghezze sono in mm (in pollici in un documento in pollici); gli avanzamenti sono in mm/min. I tipi a filo vengono per primi; i tipi a tuffo seguono a partire da [Elettroerosione a tuffo](#sinker-edm).

Il blu mostra la corsa della lavorazione; l'arancione tratteggiato mostra l'avvicinamento e il ritiro; il grigio mostra il pezzo. Questi schemi non sono traiettorie NC generate e non sono in scala.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Elettroerosione a filo: la macchina, il filo e il postprocessore

**Una macchina per elettroerosione a filo.** Wire Contour richiede un piazzamento il cui file macchina dichiari il tipo `wire_edm`. La libreria include **Sodick ALC400G**; la sua corsa e il suo limite di conicità sono dichiarati. Il file fornisce inoltre un set iniziale di esempio: tre condizioni, le quote delle guide e l'infilaggio automatico (vedere **Condizioni** più avanti). Gli esempi consentono di generare una prima Wire Contour e di elaborarla con il postprocessore. Non sono dati Sodick: sostituirli prima di eseguire il taglio. Per un'altra macchina, fornire un file con i suoi dati (le chiavi sono in [Tipi di macchina](@/guide/check-and-post/machines.md)). Il gruppo **Wire EDM** della barra multifunzione compare solo quando è montata una macchina di questo tipo. Su qualsiasi altra macchina la lavorazione viene rifiutata ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), e una macchina per elettroerosione a filo a sua volta non accetta altri tipi ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Nessun utensile di libreria.** Il filo non è un utensile della libreria utensili: il suo diametro e il gap di scintillazione provengono dalla **condizione** EDM della macchina, l'unica fonte per entrambi. Una lavorazione che indica un utensile viene rifiutata ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Condizioni.** Il file macchina elenca le proprie condizioni in `edm.conditions`, ciascuna con un `id` e, per un taglio a filo, un `gap` (per lato) e un `wire_diameter`, ricavati dal manuale della macchina. CamCraft legge solo questi due numeri; la potenza e il lavaggio restano al controllo numerico, che li sceglie in base all'id della condizione.

Il file **Sodick ALC400G** fornisce tre condizioni di esempio per un filo da 0.25 mm: `C110` (sgrossatura, gap 0.04 mm), `C120` (ripresa, gap 0.02 mm) e `C130` (finitura, gap 0.01 mm). Ciascuna riporta la nota "EXAMPLE - not a Sodick figure". Il file dichiara inoltre quote delle guide di esempio (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) e `edm.awt: true`, perciò il postprocessore Sodick scrive T91 / T90. Per sostituire gli esempi:

1. Copiare `sodick-alc400g.mch` e assegnare alla copia un nome modello proprio.
2. In `edm.conditions`, scrivere una riga per ogni condizione della tabella del proprio controllo numerico: il suo numero C come `id`, il suo gap di scintillazione per lato come `gap` e il suo filo come `wire_diameter`.
3. Eliminare le righe di esempio che non sono presenti nella propria tabella.
4. Impostare `edm.lower_guide_z` e `edm.upper_guide_z` sulle quote delle proprie guide. Impostare `edm.awt` su `false` se la macchina non dispone di un dispositivo di infilaggio automatico.
5. Montare la copia sul piazzamento. Una lavorazione che indica l'id di un esempio rimosso viene rifiutata con un messaggio che ne riporta il nome.

**Postprocessazione e verifiche.** I postprocessori integrati **Generic ISO Wire EDM** e **Sodick Wire EDM (Mark 21)** servono le macchine a filo. Un postprocessore `.cps` dell'utente può dichiarare `wireEdm = true`; il suo manifesto e il supporto della macchina vengono verificati prima della postprocessazione. Vedere [Postprocessazione](@/guide/check-and-post/posting.md). I codici e le condizioni EDM della macchina devono provenire dal manuale del controllo numerico reale. Il programma verifica il solco di taglio del filo, il profilo, il punto di infilaggio, il piano di distacco e i limiti dichiarati della macchina. Simulate non asporta materiale per le lavorazioni a filo: a giudicarle sono le verifiche del filo.

Il postprocessore Sodick supporta solo tagli verticali a 2 assi. Rifiuta la conicità, i profili a 4 assi, i movimenti con parola angolare non supportati e gli offset con registro H G41/G42 lato controllo numerico, indicando il nome della lavorazione. CamCraft verifica la traiettoria del centro filo che genera, non un offset scelto separatamente sul controllo numerico. Gli offset di ripresa sulla stessa traiettoria non sono supportati. Quando la macchina a filo dichiara nell'editor macchina il proprio **Tank** (a immersione o non a immersione) e il proprio **Flushing** (alto o basso), il postprocessore Sodick scrive T94 / T89 e T84 / T85 dopo ogni infilaggio, prima della parola di condizione; se non sono dichiarati, non vengono programmati e si impostano sul controllo numerico. Le parole per riempimento della vasca, scarico, pompa di lavaggio e avanzamento del filo non vengono mai scritte. L'output Sodick non è ancora verificato su un controllo numerico reale.

<a id="wire-contour"></a>

## Contornatura a filo

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vista dall'alto del percorso del filo da un foro di partenza attorno al profilo di una matrice.](../../../operation-paths.svg#WireContour)

**Scopo:** tagliare un profilo attraverso il pezzo con un filo verticale o inclinato in conicità. Una **matrice** conserva l'apertura (il filo scorre all'interno del profilo e lo sfrido cade); un **punzone** conserva il pezzo (il filo scorre all'esterno). Il taglio inizia da un foro di partenza, va in linea retta fino alla traiettoria, percorre il profilo una volta in senso antiorario ed esce ripercorrendo la via di entrata.

**Selezioni:** l'unico profilo chiuso da tagliare, nella scheda Geometry. Senza una selezione taglia la sagoma passante del modello, che in tal caso deve essere un unico contorno. Una troncatura aperta usa un unico tratto aperto che raggiunge il bordo del grezzo a entrambe le estremità e il lato **Left** o **Right**. **Run-out clearance** indica di quanto il punto di infilaggio e l'uscita si trovano oltre il grezzo.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Lato | Matrice - il filo scorre all'interno del profilo; oppure Punzone - il filo scorre all'esterno del profilo |
| Geometria | Foro di partenza dichiarato | disattivato |
| Geometria | Foro di partenza X / Foro di partenza Y | 0 / 0 alla prima spunta |
| Geometria | Angoli interni vivi al raggio del filo | disattivato per impostazione predefinita |
| Geometria | Angolo di conicità | 0 gradi (verticale) |
| Geometria | 4 assi (profili superiore e inferiore) | disattivato |
| Altezze | Parte superiore del pezzo | parte superiore del modello |
| Altezze | Parte inferiore del pezzo | parte inferiore del modello |
| Passate | Condizione | (nessuna scelta) |

Non ci sono una scheda Lead in / Lead out né una scheda Feeds: l'avvicinamento è la linea retta dal foro di partenza, e il generatore del controllo numerico imposta l'avanzamento di taglio in base alla condizione.

**Solco di taglio.** La traiettoria è il centro del filo: si trova a una distanza dal profilo pari al raggio del filo + il gap di scintillazione, sul lato indicato dall'utente. Il lato non viene mai dedotto dalla geometria. Le note della traiettoria generata riportano il lato, l'offset e i suoi due termini, la larghezza del solco di taglio (il doppio dell'offset) e il foro di partenza.

**Compensazione.** Wire Contour ha una modalità di compensazione: computer, control o wear. Con la compensazione computer, il postprocessore scrive la traiettoria del centro filo. Con la compensazione control, un postprocessore che la supporta (il postprocessore Sodick LN2W) scrive il contorno del pezzo e lascia che il controllo numerico applichi l'offset del filo con G41 / G42. Le regole del filo giudicano comunque la traiettoria del centro filo in ogni modalità. Un postprocessore che non può scrivere l'offset del controllo numerico rifiuta la modalità indicandola per nome.

**Portata delle guide.** Un pezzo la cui origine è sul fondo del pezzo viene elaborato dal postprocessore quando la guida inferiore è a Z0. La verifica della portata delle guide non interpreta l'errore di arrotondamento in virgola mobile come un distacco, e i suoi messaggi non riportano mai "-0.000".

**Foro di partenza.** Digitarne X e Y; non si seleziona nella finestra di visualizzazione. Per una matrice è un foro nello sfrido, all'interno del profilo; per un punzone è un foro o il bordo del grezzo all'esterno del profilo. In entrambi i casi deve distare dal profilo più dell'offset del solco di taglio.

**Quote.** Una sola passata attraverso il pezzo. Il profilo viene letto sulla parte superiore e la traiettoria è programmata sul piano inferiore; la parte inferiore deve trovarsi al di sotto di quella superiore.

**Condizione.** L'elenco Condition propone le condizioni dichiarate dalla macchina montata. Una condizione che la macchina non dichiara più resta visualizzata come "... (not stated by the machine)" finché non se ne seleziona un'altra.

**Passate e distacco.** **Add skim** aggiunge una passata dopo il taglio di sgrossatura. Scegliere per ogni ripresa la condizione, l'opzione di inversione e l'ordine nell'elenco. Usare i pulsanti di spostamento e di rimozione per cambiare tale ordine. Le riprese non possono essere combinate con conicità, 4 assi, ponticelli o burnout. **Freed piece captured** dichiara che un raccoglitore, un magnete o un sistema di ritenuta della macchina trattiene il pezzo liberato. In alternativa, **Hold with tabs** richiede che siano specificati numero, larghezza, posizioni sul profilo e **Tab cut-off condition**. **Burn out the pocket (no core)** rimuove l'interno con anelli in offset; **Wall clearance** deve essere almeno pari all'offset del solco di taglio. Un piano di distacco incompleto viene rifiutato.

**Closing overlap** (profili chiusi) prosegue il taglio oltre il punto di giunzione per la lunghezza indicata prima dell'allontanamento, in modo che nel punto di partenza non resti alcun segno. Una passata di finitura usa lo stesso ricoprimento. Viene rifiutato con i ponticelli, su un tratto aperto e con una lunghezza negativa. Per un tratto aperto, il lato **Centre** esegue un intaglio lungo la linea del tratto: il solco di taglio brucia entrambi i lati e nessun lato viene conservato. Le passate di finitura funzionano anche sui tratti aperti. Ogni passata di finitura entra di nuovo da fuori del materiale all'estremità iniziale del tratto. Una passata di finitura invertita su un tratto aperto viene rifiutata con un messaggio che la nomina.

**Conicità.** Un valore positivo di **Taper angle** allarga il profilo verso il basso a partire dal piano superiore; un valore negativo lo restringe. La macchina deve dichiarare una conicità massima. L'impostazione di una conicità diversa da zero viene rifiutata quando si preme Apply se `edm.max_taper_deg` manca, se l'angolo lo supera o se una macchina U/V non ha i piani delle guide. Le macchine U/V usano la geometria delle proprie guide. I controlli numerici che usano una parola d'angolo richiedono invece in `edm.taper_angle` una direzione esplicita dell'angolo positivo e una regola per gli spigoli, oltre ai codici di conicità. CamCraft modella le regole per gli spigoli `mitre` e `cone`. Un avvicinamento a cono che incontra uno spigolo viene rifiutato; spostare il foro di partenza. Un controllo numerico con parola d'angolo non può tagliare profili superiore e inferiore diversi.

**Profili a 4 assi.** Scegliere un profilo superiore sul piano superiore e un profilo inferiore sul piano inferiore. Scegliere l'abbinamento per lunghezza d'arco o **By sync points**, quindi impostare **Twist tolerance**. Le coppie di sincronizzazione si possono digitare oppure raccogliere con **Pick sync points in the viewport**: fare clic su un vertice del profilo superiore, poi su un vertice del profilo inferiore. **Apply** salva le coppie. Un ventaglio può tenere fermo un estremo mentre l'altro percorre un tratto. Vengono rifiutati coppie in ordine incrociato, generatrici identiche e un giro completo ambiguo in un estremo. Tratti aperti separati non vengono uniti in un profilo; selezionare una faccia o una catena chiusa di spigoli.

Dove i due profili ruotano l'uno rispetto all'altro, un filo diritto non può giacere sulla superficie compresa tra di essi: se ne discosta fino al valore della tolleranza di torsione. **Stand off** indica dove. **Only where the surface twists** (impostazione predefinita) taglia a misura ogni tratto rettilineo e discosta il filo solo in corrispondenza della torsione. **The same all round** discosta ogni tratto quanto richiede quello nella condizione peggiore. Una torsione che richiede più della tolleranza viene rifiutata nel punto in cui si trova.

**Tolleranza di verifica.** La verifica prima della postelaborazione legge le faccette del modello. Le faccette di un modello loft sporgono oltre la sua superficie reale fino al valore della tolleranza di corda con cui il modello è stato suddiviso in faccette, quindi un taglio a 4 assi corretto può risultare come un'intaccatura di pochi micron. Indicare questa tolleranza in **Verify tolerance** del taglio: la verifica lascia allora entrare il solco di taglio nelle faccette di quella quantità e non oltre, e il rapporto indica la lettura più profonda che ha lasciato passare. 0 (impostazione predefinita) verifica le faccette così come sono. Un'intaccatura viene sempre rifiutata con l'indicazione della lettura più profonda a qualsiasi altezza, così si può vedere se la tolleranza del modello la spiega. Il valore deve essere inferiore all'offset del solco di taglio e non superiore a 0.25 mm.

Un taglio con **Taper angle** viene giudicato secondo la tolleranza di corda garantita dall'importatore stesso, 0.005 mm. Un modello importato con fedeltà ridotta non allarga mai quella tolleranza: un modello grossolano rende la verifica più severa, non più permissiva. Un modello di cui CamCraft non conosce la precisione (un progetto salvato prima che CamCraft registrasse la fedeltà della mesh) viene rifiutato con un messaggio che nomina il modello; importarlo di nuovo per dare alla verifica una precisione nota.

**Spigoli interni.** In **Geometry**, **Sharp inside corners at the wire radius** è disattivata per impostazione predefinita: uno spigolo, una scanalatura o una strozzatura che il solco di taglio non può raggiungere vengono rifiutati. Attivarla solo quando il raggio di arrotondamento sugli spigoli dovuto al filo stesso è accettabile. La traiettoria mantiene raggio del filo + gap di scintillazione in uno spigolo interno vivo, e le sue note indicano il peggior residuo non tagliato e la sua posizione. Per esempio, un filo da 0.25 mm con un gap di scintillazione di 0.02 mm lascia un raggio di arrotondamento sugli spigoli di 0.145 mm. Il limite consentito ammette spigoli vivi di 60 gradi o più; non ammette scanalature strette qualsiasi o spigoli acuti. Un rifiuto che dice "even with sharp inside corners stated" (anche dichiarando gli spigoli interni vivi) significa che il residuo supera quel valore di raggio del filo + gap. Aprire lo spigolo ad almeno 60 gradi, raccordarlo nel modello o scegliere una condizione con un filo più sottile.

La nota nomina anche le rientranze strette: una rientranza poco profonda o una scanalatura più stretta del doppio di raggio del filo + gap resta non tagliata, e la nota lo segnala indicando quella larghezza. Con le passate di finitura, la nota indica ciò che lascia l'ultima passata, perché nessuna passata si avvicina al profilo più dell'ultima; termina con "(after the last pass, skim N)" (dopo l'ultima passata, finitura) e sostituisce la nota della passata di sgrossatura.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Montare **AGIECUT Classic 2S (template)** e configurarla in base alla macchina installata. Nelle impostazioni **EDM** della macchina, aggiungere la condizione di sgrossatura `AGIE_QN2` per acciaio per lavorazioni a freddo (materiale 0001) e filo Berco Cut da 0.25 mm. Impostare il gap di anteprima a 0.005 mm. Usare un grezzo rettangolare entro il campo XY di 350 × 250 mm, con la prima origine pezzo, non ruotata, sulla faccia superiore del grezzo. Il gap di anteprima posiziona il filo in CamCraft. Il controllo numerico usa la propria tecnologia per applicare l'offset al contorno nominale.

Generare una **Wire Contour** verticale e selezionare **Agie Wire EDM (AgieVision)** in **Post**. Scegliere **One program** e una nuova cartella per il lavoro. Impostare **Separation cut length (mm)** a 1.0 per i tagli chiusi e a 0 per una troncatura aperta. Il lavoro si apre con zero passi di erosione. Tenere insieme i suoi file ISO, SBR e SBL. Controllare la qualità effettiva e assegnare sul controllo numerico la tecnologia TECCUT corrispondente. Prima di tagliare, controllare in FORMALCHECK e GRAFICHECK il riferimento di origine, la corsa e gli offset effettivi. Nei tagli chiusi, controllare la separazione e il sostegno di ogni pezzo liberato.

### Spessore del grezzo e offset per QN2

Per un punzone modellato, QN2 accetta gli spessori misurati del grezzo riportati sotto. La matrice, la troncatura rettilinea, il gruppo di due punzoni e il punzone ad archi da DXF richiedono ciascuno un grezzo da 20 mm. Le quote nella tabella sono in millimetri.

| Spessore del grezzo | Sgrossatura | Ripassata 1 | Ripassata 2 | Ripassata 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft usa l'offset di sgrossatura misurato per lo spessore selezionato per controllare gli spigoli. Il margine sulle facce rettilinee include il raggio del filo e, a questi spessori, viene arrotondato per eccesso a 0.4 mm. Gli spigoli esterni vivi possono richiedere più spazio. Il postprocessore rifiuta gli spessori non compresi nella tabella.

### Punzone modellato con spigoli interni

Usare un solido verticale chiuso con estremità piane sui piani del grezzo. Selezionare il punzone completo e impostare **Side** su **Punch**. Confermare **Freed piece captured**. Collocare l'intero foro di infilaggio da 2 mm nello sfrido all'interno del grezzo. L'avvicinamento perpendicolare richiede almeno 3 mm dal foro e almeno 3 mm di faccia rettilinea su ciascun lato del punto di inserimento.

Una rientranza può essere accettata se l'offset di sgrossatura raggiunge ogni spigolo nominale entro 0.002 mm. CamCraft controlla inoltre che ogni segmento abbia spazio sufficiente per i suoi raccordi negli spigoli e che il filo, lungo il suo percorso, non tocchi le facce non adiacenti. Rifiuta una rientranza troppo stretta o un punzone senza un avvicinamento libero da una faccia esterna.

### Apertura passante convessa

In **Geometry**, selezionare l'intero bordo superiore di un'apertura passante convessa in una lamiera grossa verticale da 20 mm e impostare **Side** su **Die**. Confermare **Freed piece captured** quando il piazzamento trattiene lo sfrido. CamCraft confronta il bordo selezionato con l'apertura a tutta altezza e rifiuta un fondo cieco, un bordo incompleto o il bordo esterno della lamiera grossa.

Collocare l'intero foro di infilaggio da 2 mm all'interno dell'apertura. L'avvicinamento deve raggiungere una parete rettilinea dall'interno dell'apertura senza toccare le altre pareti. CamCraft controlla la lamiera grossa che rimane e il raggiungimento degli spigoli con l'offset di sgrossatura di 0.245 mm. Uno spigolo a squadra non supera il controllo di raggiungimento. Il lavoro dichiara il lato matrice, quindi il controllo numerico applica l'offset verso l'interno dell'apertura.

### Troncatura aperta rettilinea

In **Geometry**, selezionare uno spigolo rettilineo, parallelo a X o a Y, del solido a tutta altezza che rimane, il quale raggiunga facce opposte del grezzo da 20 mm. Scegliere **Left** o **Right** per collocare il solco di taglio sul lato dello sfrido e deselezionare **Start hole stated**. Impostare **Run-out clearance** a non più di 3.6 mm.

In **Passes**, confermare **Both pieces clamped through all passes** e **Stock centered in installed XY travel**. Il postprocessore prolunga il taglio di 4 mm oltre il materiale, nel vuoto, a ciascuna estremità e colloca punti separati di inserimento e di estrazione a 3 mm verso il lato dello sfrido. Controlla gli spigoli del grezzo e la corsa con l'offset di sgrossatura e il raggio del filo. Il piazzamento registra il lato scelto e due punti finali fuori dal materiale, con separazione zero.

### Due punzoni in un solo lavoro

Usare due lavorazioni **Wire Contour** sullo stesso grezzo da 20 mm e nello stesso piazzamento. Selezionare un punzone completo diverso per ciascuna lavorazione. Usare lo stesso filo e la stessa condizione QN2. Dichiarare il foro di infilaggio e confermare la cattura del pezzo per ciascun punzone. Tra le aree di taglio deve esserci uno spazio libero netto lungo X o Y. Ogni area comprende il punzone, il suo foro e l'avvicinamento, lo spigolo di sgrossatura più lontano e il raggio del filo. CamCraft rifiuta l'intero lavoro se le aree non possono essere separate lungo nessuno dei due assi.

Usare un nome di job composto da un massimo di sette lettere maiuscole o cifre, che inizi con una lettera. Il job ha due oggetti ISO, un SBR e un SBL. Assegnare la tecnologia e verificare la sequenza di distacco di ogni lavoro sul controllo numerico.

### Punzone DXF circolare o a pista

Importare un DXF, posizionarlo sulla faccia superiore del grezzo e selezionare in **Geometry** una catena chiusa per un **Punch** verticale con cattura. Usare un grezzo da 20 mm e QN2. Un cerchio richiede un raggio da 6 a 15 mm e un attacco radiale orizzontale o verticale. Una pista richiede due semicerchi tangenti uguali e due lati rettilinei paralleli a X o Y, ciascuno lungo almeno 6 mm. Posizionare il foro ad almeno 3 mm dal profilo ed entrare nella pista attraverso un lato rettilineo con almeno 3 mm di parete rettilinea su ciascun lato del punto di inserimento.

Il post richiede che centri, raggi e punti finali siano sulla griglia ISO a cinque decimali. Verifica che il taglio di sgrossatura non interferisca con il resto del disegno e rimanga all'interno del grezzo. L'anteprima usa un poligono attorno agli archi. L'oggetto ISO di AgieVision scrive archi `G03` nominali in senso antiorario con centri `I` e `J` incrementali.

### Richiedere CCB035 per un punzone

Per un punzone a poligono chiuso su acciaio da 20 mm con filo Berco Cut da 0.25 mm, aggiungere la condizione di sgrossatura `AGIE_BERCO_RA035` con lo stesso gap di anteprima di 0.005 mm e selezionarla in **Passes**. Il job richiede **CCB035** con Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm e l'opzione di velocità abilitata. Si apre con zero passi di erosione. Con questa condizione vengono rifiutati altri spessori, aperture di matrici, tagli di separazione aperti, gruppi di punzoni e punzoni DXF ad archi.

Prima di assegnare la tecnologia, verificare che TECCUT mostri `TYPE:VS` e preselezioni `estbca25nsn060b035020`. Verificare i cinque offset nell'ordine: 0.234, 0.189, 0.154, 0.139 e 0.129 mm. CamCraft usa il primo offset per le verifiche di spazio libero in sgrossatura. Fermarsi se la tecnologia o gli offset sono diversi. Ra 0.35 µm è una finitura della superficie richiesta.

### Richiedere Cobra Cut D 0.25 mm per un punzone da 40 mm

Per un punzone a poligono chiuso su acciaio da 40 mm con filo Cobra Cut D da 0.25 mm, aggiungere la condizione di sgrossatura `AGIE_COBRA_RA030` (qualità **CCD030**, Ra 0.30 µm, 4 passate) o `AGIE_COBRA_RA070` (qualità **CCD070**, Ra 0.70 µm, 3 passate) con lo stesso gap di anteprima di 0.005 mm. Sia il pezzo sia il lavoro impostano il filo Cobra. Verificare gli offset nell'ordine: 0.250, 0.170, 0.145 e 0.135 mm per CCD030; 0.245, 0.165 e 0.140 mm per CCD070. Con queste condizioni vengono rifiutati altri spessori, aperture di matrici, tagli di separazione aperti, gruppi di punzoni e punzoni DXF ad archi.

### Ispezione nominale Classic Cut 2S

Usare **Setup → Post → Agie nominal inspection** per creare un piazzamento di ispezione da un'apertura DXF chiusa. Usare un grezzo di riferimento da 10 mm con il punto zero pezzo in Z sulla sua faccia superiore e un utensile a filo da 0.25 mm. Specificare il centro di un foro di infilaggio da 3 mm che rientri interamente nell'apertura. Selezionare la lavorazione salvata e usare **Export Agie inspection setup**.

L'esportazione AgieVision contiene la geometria nominale e zero passi di lavoro. Usarla per ispezionare la geometria sul controllo numerico. Vedere la [procedura di esportazione per l'ispezione](@/guide/automate/mcp.md#agie-nominal-inspection) per i comandi CLI e MCP e i messaggi di verifica del controllo numerico.

## Rifiuti della contornatura a filo

Con **Apply** o alla creazione, riguardo alla condizione:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (una contornatura a filo richiede una macchina EDM a filo montata sul suo piazzamento: le condizioni EDM della macchina indicano il diametro del filo e il gap di scintillio);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (la contornatura a filo non indica alcuna condizione EDM): sceglierne una nella scheda Passes; "it states none - add edm.conditions to the machine file" significa che il file macchina non ne elenca nessuna;
- "machine ... states no EDM condition \"...\" (it states ...)": l'id non è nel file macchina;
- "machine ...: EDM condition \"...\" states no gap" (o "no wire_diameter"): aggiungere il numero mancante a quella condizione.

Con **Generate**, riguardo alla geometria e al foro iniziale (ogni messaggio inizia con "wire contour:" (contornatura a filo)):

- "no profile to cut" (nessun profilo da tagliare, cioè nessun taglio possibile);
- Un profilo aperto con lato Die o Punch: usare Left o Right per un taglio aperto supportato. Più profili chiusi richiedono lavorazioni e punti di partenza separati.
- "the profile crosses itself - a wire path cannot cross its own kerf" (il profilo si autointerseca: una traiettoria del filo non può attraversare il proprio solco di taglio);
- Un profilo senza area, oppure una strozzatura, una scanalatura o un angolo interno più stretti di quanto consenta il solco di taglio: correggere il profilo o usare una condizione con filo più sottile.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (nessun foro iniziale indicato: il taglio di un profilo chiuso parte da un punto di infilaggio; il filo non può essere infilato attraverso il materiale pieno): spuntare **Start hole stated** e indicare X e Y;
- Un foro iniziale sulla traiettoria o entro l'offset del suo solco di taglio: spostare il foro più lontano dal profilo. In una matrice il filo si infila all'interno dello sfrido; in un punzone si infila all'esterno del pezzo da conservare.
- "the workpiece's bottom (...) does not stand below its top (...)" (la faccia inferiore del pezzo non si trova al di sotto di quella superiore).

Un messaggio che indica un punto può essere cliccato per inquadrarlo. Per altri messaggi, vedere [Risoluzione dei problemi](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## EDM a tuffo

Un'EDM a tuffo (die-sink) erode una cavità facendo avanzare un elettrodo sagomato verso il basso lungo Z nel pezzo; la faccia dell'elettrodo viene copiata nel pezzo, maggiorata di un gap di scintillio. CamCraft include due tipi a tuffo: **Sinker Burn**, una penetrazione fino alla profondità (con un'orbita opzionale sul fondo), e **Erosione a tuffo laterale**, la stessa penetrazione seguita da un movimento laterale che spinge una parete verso l'esterno.

**Una macchina EDM a tuffo.** Entrambi i tipi richiedono un piazzamento il cui file macchina dichiari il tipo `sinker_edm`, e tale file deve indicare un asse Z ("Z axis: required for a sinker EDM machine"). Non viene fornito nessun file di macchina a tuffo. Il gruppo **Sinker EDM** della barra multifunzione compare solo quando è montata una macchina di questo tipo. Su qualsiasi altra macchina la lavorazione viene rifiutata ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), e un'EDM a tuffo non accetta lavori di fresatura, tornitura, plasma o a filo.

**L'elettrodo è un utensile di libreria.** A differenza del filo, l'elettrodo è un utensile di tipo **Sinker electrode** nella libreria utensili. La sua faccia può essere un blocco rettangolare a spigoli vivi oppure un contorno chiuso estruso lungo Z. Il comando MCP `electrode_from_faces` ricava un elettrodo dalle facce della cavità, comprese tasche arrotondate, forme a L e rettangoli ruotati. Usare `list_features` per identificare il fondo orizzontale e ogni parete verticale piana. Fornire queste selezioni, un `undersize` o un id `condition` della macchina (non entrambi), lo `stub` del portaelettrodo e l'offset `pickup`. Un raggio `orbit` opzionale riduce anch'esso il contorno dell'elettrodo. La verifica dell'erosione applica il gap di scintillio della condizione alla faccia ricavata. Nella pagina dell'utensile:

| Campo utensile | Significato |
|---|---|
| Dimensione X dell'elettrodo | la dimensione lungo X della faccia che erode |
| Dimensione Y dell'elettrodo | la dimensione lungo Y della faccia che erode |
| Lunghezza tagliente | la lunghezza dell'elettrodo sotto il portaelettrodo: la massima profondità a cui può erodere senza far affondare nel pezzo il portaelettrodo |
| Lunghezza gambo | l'offset di presa, dalla faccia superiore dell'elettrodo verso l'alto fino al punto di presa da cui il controllo numerico lo misura |

Per un elettrodo da corpo, X e Y sono gli ingombri del contorno. Il progetto e la libreria utensili conservano tale contorno; la modifica di una dimensione senza un contorno corrispondente viene rifiutata. L'anteprima dell'utensile rimane rettangolare, quindi non mostra la sezione effettiva del corpo.

Un elettrodo non fa ruotare alcun mandrino, quindi i suoi rpm sono 0 e non ha raggio di arrotondamento sugli spigoli. L'utensile viene rifiutato quando indica diversamente:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (un elettrodo a tuffo non fa ruotare alcun mandrino: i suoi rpm devono essere zero);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (un elettrodo a tuffo indica la dimensione Y nella larghezza; il suo diametro è la dimensione X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (la faccia di un elettrodo a tuffo è a spigoli vivi: un raggio di arrotondamento sugli spigoli non viene modellato).

Una lavorazione a tuffo monta solo un elettrodo a tuffo, e nessun altro tipo di lavorazione ne monta uno: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (nessun elettrodo a tuffo tra gli utensili: la lavorazione esegue il taglio con un elettrodo; aggiungerlo alla libreria utensili), oppure "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode".

**Condizioni.** Il file macchina elenca le proprie condizioni in `edm.conditions`, come per un'EDM a filo. Una condizione a tuffo indica un `gap` (il gap di scintillio per lato, maggiore di 0 e al massimo 0.5 mm) e può indicare un `undersize` (la sottomisura dell'elettrodo per lato richiesta, al massimo 1 mm, non inferiore al gap); non indica mai un `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine" (è un campo per il filo; questa è una macchina EDM a tuffo)). L'erosione legge solo il gap: la punta dell'elettrodo si ferma a quella distanza sopra il fondo di erosione.

**Orbite.** Un Sinker Burn può eseguire un'orbita sul fondo. Il file macchina indica quali sagome offre il suo controllo numerico, in `edm.orbits` (ciascuna con un `kind` - `circular`, `vector` o `planetary` - e la `word` propria del controllo numerico per indicarla), e il raggio di orbita massimo consentito, `edm.max_orbit_radius`. Nessuno dei due viene presunto: una macchina che non elenca orbite non ne accetta nessuna, e anche una che non indica un massimo non ne accetta nessuna.

**Post-elaborazione.** Il post processor "Sinker EDM (ISO)" è destinato a una macchina EDM a tuffo, ed è l'unico: qualsiasi altro post processor si arresta con "... does not serve ..., a sinker EDM machine". Scrive da sé le parole di movimento e prende ogni codice EDM da `edm.codes` del file macchina: la parola di unità (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, facoltativamente `{f}`) e `end`. Un codice che la macchina non dichiara arresta il post processor, che ne indica il nome. Scrive un'erosione a tuffo diritta per Sinker Burn e avanzamenti laterali allineati agli assi per Sinker Side Burn. Un avanzamento laterale deve mantenere Z costante e una velocità di avanzamento positiva. La macchina deve fornire `edm.codes.side` con `{x}`, `{y}`, `{z}` e `{f}`. Un movimento laterale inferiore alla risoluzione del programma viene rifiutato. Una condizione non elencata in `edm.conditions` della macchina e un'orbita vengono rifiutate con un messaggio che le nomina. Non provato su un vero controllo numerico EDM.

**Verifica.** Il verdetto del programma esegue il taglio del grezzo con la faccia dell'elettrodo, ingrandita del gap di scintilla, a ogni movimento. Un elettrodo definito da un corpo usa il suo contorno effettivo; un elettrodo rettangolare usa il suo parallelepipedo. La vista del grezzo non disegna ancora un elettrodo a tuffo e lo segnala: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (la vista del grezzo non ha ancora un elemento per l'elettrodo a tuffo: l'erosione è giudicata dal verdetto del programma).

## Erosione a tuffo

<!-- catalog:examples:start -->
**Casi di esempio**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Vista laterale di un elettrodo che penetra in una cavità e si ritira.](../../../operation-paths.svg#SinkerBurn)

**Uso:** erodere una cavità con la forma della faccia dell'elettrodo, diritto verso il basso lungo Z. L'elettrodo va in rapido al piano di avvicinamento sopra il punto di erosione, scende in avanzamento fino alla profondità di erosione (con la punta a un gap di scintilla sopra il fondo di erosione), facoltativamente esegue lì un'orbita per allargare lateralmente la cavità e risale in rapido. Sceglietela per una cavità cieca, una nervatura o un dettaglio che un utensile di fresatura non può raggiungere; una lavorazione corrisponde a una sola penetrazione in un solo punto.

**Selezioni:** il punto di erosione si digita come X e Y; è il centro della faccia dell'elettrodo. Un'orbita ha inoltre le righe facoltative **Orbit start stated** e **Orbit exit stated** con coordinate X e Y digitate. Sinker Side Burn ha le righe **Side move start stated** e **Side move exit stated**. Questi sono punti digitati, non selezioni nella finestra grafica. Una penetrazione diritta senza orbita non accetta punti di inizio o di uscita.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Erosione in X / Erosione in Y | 0 / 0 |
| Geometria | Condizione EDM | (vuoto) - digitate l'id della condizione della macchina |
| Altezze | Piano di avvicinamento | il piano alla distanza di sicurezza della bozza |
| Altezze | Sommità del pezzo | parte superiore del modello |
| Altezze | Linea di riferimento del fondo cavità | parte inferiore del modello |
| Passate | Profondità da | Sommità del pezzo (profondità verso il basso); oppure Fondo cavità (distacco verso l'alto); oppure Punta dell'elettrodo (verso il basso dall'avvicinamento) |
| Passate | Profondità | 5 mm |
| Passate | Orbita | Nessuna (semplice penetrazione); oppure Circolare, Vettoriale, Planetaria |
| Passate | Raggio di orbita | 0.1 mm quando si sceglie per la prima volta una sagoma |
| Passate | Vettori (solo Vettoriale) | 4, da 1 a 72 |
| Passate | Giri (solo Planetaria) | 1, da 1 a 20 |
| Avanzamenti | Avanzamento servocontrollato | 50 mm/min |

Non c'è una scheda di avvicinamento / allontanamento: l'elettrodo entra diritto verso il basso.

**Profondità.** La profondità si misura dalla linea di riferimento scelta: verso il basso dalla sommità del pezzo, verso l'alto dalla linea di riferimento del fondo cavità (con un distacco lasciato sopra di essa; con 0 l'erosione arriva esattamente fino a essa) oppure verso il basso dal piano di avvicinamento. Qualunque sia la scelta, il fondo di erosione non può oltrepassare la linea di riferimento del fondo cavità né il punto più basso del modello, e deve trovarsi sotto la sommità del pezzo.

**Orbita.** Un'orbita circolare percorre una volta un cerchio con il raggio di orbita sul fondo di erosione; un'orbita vettoriale va e torna lungo il numero indicato di direzioni equidistanti; un'orbita planetaria si allarga a spirale per il numero di giri indicato e poi percorre il cerchio. Ciascuna ritorna al centro prima del ritiro. La sagoma deve essere una di quelle elencate dalla macchina e il raggio deve rientrare nel suo massimo.

Le note della traiettoria generata riportano la profondità e la linea di riferimento, il fondo di erosione e la Z della punta, il gap di scintilla e la linea di riferimento del fondo cavità, oltre alla sagoma, al raggio e al numero di movimenti dell'orbita.

**Dimensionamento per sgrossatura e finitura.** **Electrode pass** seleziona Elettrodo singolo, Sgrossatura (sottomisura) o Finitura (a misura). Sgrossatura e Finitura richiedono di indicare anche **Finished cavity X/Y**. La sottomisura della condizione determina la dimensione dell'elettrodo. Il controllo dimensionale include il doppio della somma del gap di scintilla e del raggio di orbita XY. La sgrossatura deve restare all'interno della cavità finita; la finitura deve raggiungerne la misura. La distanza della punta dal fondo è pari alla sottomisura meno il raggio di orbita. Un'orbita vettoriale di finitura richiede un numero di direzioni divisibile per quattro per raggiungere tutte e quattro le pareti. Un'orbita che erode oltre misura o lascia incompleta una finitura viene rifiutata.

**Strati e usura.** **Layer step** può suddividere la penetrazione in strati. **Measured wear** e **Measured over** indicano la lunghezza persa rispetto alla profondità erosa. I due valori sono richiesti insieme. L'usura misurata ha la priorità sul tasso di usura della condizione; in mancanza di entrambi, l'erosione non è compensata. Le note della traiettoria riportano il tasso, il passo degli strati, la punta comandata più profonda e la lunghezza residua dell'elettrodo. La compensazione resta soggetta ai controlli sul fondo e sulla lunghezza dell'elettrodo.

## Erosione a tuffo laterale

<!-- catalog:examples:start -->
**Casi di esempio**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Vista laterale di un elettrodo che penetra, si sposta verso una parete e ritorna.](../../../operation-paths.svg#SinkerSideBurn)

**Uso:** spostare di poco verso l'esterno una parete di una cavità erosa, dopo la penetrazione. L'elettrodo esegue la penetrazione come in Sinker Burn, poi procede in avanzamento lateralmente lungo un asse della quantità indicata, ritorna al centro e risale in rapido. Sceglietela per finire o portare a misura un lato di una cavità con un elettrodo realizzato sottomisura; per un allargamento uniforme su tutti i lati, eseguite invece un Sinker Burn con orbita.

Le schede Geometria, Altezze e Avanzamenti, oltre a **Depth from** e **Depth** nella scheda Passate, sono quelle di Sinker Burn, con gli stessi valori predefiniti. Al posto dell'orbita, la scheda Passate contiene:

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Passate | Parete da erodere | Parete +X; oppure parete -X, parete +Y, parete -Y |
| Passate | Spostamento della parete | 0.1 mm |
| Passate | Sottomisura dell'elettrodo | 0.2 mm (per lato) |

**Spostamento consentito.** L'elettrodo è più piccolo della cavità finita della sua sottomisura su ogni lato; il gap di scintilla ne occupa già una parte. Perciò la parete può spostarsi al massimo della sottomisura meno il gap della condizione. Uno spostamento maggiore eroderebbe il pezzo e viene rifiutato con un messaggio che lo nomina, mai accorciato automaticamente. I valori iniziali sono una bozza da modificare, non valori per la vostra macchina.

Le note della traiettoria generata riportano lo spostamento e la relativa parete, la Z di erosione e la Z della punta, la sottomisura, il gap di scintilla e lo spostamento ancora consentito.

L'erosione laterale offre anche **Layer step**, **Measured wear** e **Measured over**. Si applica solo l'usura assiale misurata; il solo tasso di usura della condizione non compensa un'erosione laterale. Il movimento laterale e il ritorno avvengono all'ultima punta compensata. L'usura laterale non allunga il movimento laterale.

## Rifiuti nell'erosione a tuffo

Con **Apply** o alla creazione, i valori di un'erosione laterale (ogni messaggio inizia con "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (la quantità laterale non sposta alcuna parete: indicate una quantità positiva e finita);
- "an electrode undersize of ... per side is not a finite, non-negative number" (la sottomisura dell'elettrodo per lato non è un numero finito e non negativo);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (il movimento laterale erode il pezzo: supera la sottomisura dell'elettrodo per lato);
- una volta indicata una condizione, anche i rifiuti relativi alla condizione e allo spostamento consentito elencati più avanti sotto Generate.

Con **Generate**, riguardo alla macchina e alla condizione (i messaggi dell'erosione laterale dicono "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn lavora su una EDM a tuffo, ma la macchina del piazzamento è di altro tipo);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn non indica alcuna condizione EDM: indicatene una della macchina, perché il suo gap di scintilla posiziona l'elettrodo): digitatene una nella scheda Geometria;
- "machine ... states no EDM section, so no condition \"...\"" (la macchina non dichiara una sezione EDM, quindi nessuna condizione): aggiungete al file macchina una sezione `edm` con `conditions`;
- "machine ... states no EDM condition \"...\"" (la macchina non dichiara quella condizione EDM): l'id non è presente nel file macchina;
- "machine ...: EDM condition \"...\" states no gap" (la condizione EDM non dichiara alcun gap): aggiungete il gap a quella condizione.

Riguardo all'orbita (solo Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (la macchina non elenca quell'orbita: eseguite l'erosione senza orbita o scegliete una sagoma offerta dalla macchina);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (la macchina non dichiara un raggio di orbita massimo, quindi l'orbita non può essere verificata);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (il raggio di orbita supera il massimo della macchina);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (l'orbita con quel raggio non produce alcun movimento: indicate un raggio positivo).

Riguardo alla profondità e all'elettrodo (ogni messaggio inizia con "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (la profondità indicata non erode nulla: indicate una profondità positiva);
- "the servo feed ... must be positive" (l'avanzamento servocontrollato deve essere positivo);
- "the cavity floor datum (...) stands above the work top (...)" (la linea di riferimento del fondo cavità si trova sopra la sommità del pezzo);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (la profondità oltrepassa la linea di riferimento del fondo cavità): erodete meno in profondità, oppure abbassate la linea di riferimento se la cavità è davvero più profonda;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (la profondità oltrepassa il fondo del modello);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (il fondo di erosione non entra nel pezzo);
- "the approach plane Z ... must stand above the work top Z ..." (il piano di avvicinamento deve trovarsi sopra la sommità del pezzo): alzate il piano di avvicinamento nella scheda Altezze;
- Un gap di scintilla grande quanto la profondità di erosione: erodete più in profondità o selezionate un gap minore, in modo che l'elettrodo entri nel pezzo.
- Un'erosione più profonda della lunghezza dell'elettrodo: usate un elettrodo più lungo o erodete meno in profondità, in modo che il portaelettrodo resti sopra il pezzo.

Riguardo allo spostamento consentito nell'erosione laterale (ogni messaggio inizia con "sinker side burn:"):

- Gap maggiore del sottodimensionamento dell'elettrodo: scegliere una condizione il cui gap sia compatibile con il sottodimensionamento.
- Spostamento maggiore del sottodimensionamento meno il gap: spostare meno la parete o usare un elettrodo più sottodimensionato.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (una Sinker Side Burn si muove lungo un solo asse e non accetta orbite; per l'orbita usare una Sinker Burn).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
