+++
title = "Il vostro primo pezzo a 4 assi"
description = "Eseguire il taglio di quattro piani e di una scanalatura trasversale su una barra tonda con la Tormach 770MX e la microARC 4, una faccia indicizzata alla volta (3+1)."
weight = 6
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa guida realizza un piccolo pezzo dall'inizio alla fine su una **Tormach 770MX** con una tavola rotativa **microARC 4**: una barra tonda con un piano su ciascuna di quattro facce e una scanalatura trasversale su una di esse. La lavorazione è *indicizzata*, detta anche 3+1: l'asse A ruota la barra a un angolo e si ferma, poi viene eseguito un normale taglio a 3 assi. L'asse A non ruota mai durante un taglio.

Sono necessari il file macchina `tormach-770mx-microarc4.mch` e il post `tormach.cps`. Entrambi sono forniti con CamCraft, come macchina `Tormach 770MX + microARC 4` e post `Tormach PathPilot`.

File di accompagnamento nel repository:

- `examples/first-4axis-part.camproj`: il progetto completato.
- `examples/models/first-4axis-part.obj`: il modello del pezzo finito.
- `examples/first-4axis-part.nc`: il programma generato dal post del progetto. Ogni estratto di codice G in questa pagina è copiato da questo file.

Aprire il progetto nell'app con **Open**, oppure eseguirne il post dalla [riga di comando](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

La lavorazione a 4 assi in continuo, in cui A ruota durante il taglio, è un lavoro diverso e non è illustrata qui. `tormach.cps` ne esegue il post. Quattro prove di movimento scritte a mano nel simulatore PathPilot confermano il comportamento del controllo numerico. Il programma in continuo generato dal post richiede ancora un'esecuzione nel simulatore e una verifica sull'hardware. Vedere [Il vostro primo programma a 4 assi in continuo](@/guide/getting-started/first-continuous-4axis-part.md), [4 assi in continuo](@/guide/multi-axis/continuous-4-axis.md) e [Cosa rifiuta il post](#what-the-post-refuses) più avanti.

La procedura guidata colloca il mandrino autocentrante (a ganasce) sul lato sinistro della tavola. Per un dispositivo rotativo sul lato destro, vedere [Un dispositivo rotativo sul lato destro della tavola](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Il pezzo e come viene bloccato

Il grezzo è una barra tonda da 3/4 in di alluminio 6061, lunga almeno 2.5 in. Bloccarla nel mandrino autocentrante della microARC 4 con 1.5 in che sporgono dalle ganasce. Ogni taglio è poco profondo, perciò una prima esecuzione comporta un rischio ridotto.

| Lavorazione | Indicizzazione | Strumento | Taglio |
|---|---|---|---|
| Piano A-90 | `G0 A-90` | T1, fresa a candela a testa piana da 1/4 in | Un piano 0.020 in sotto la superficie esterna della barra |
| Piano A0 | `G0 A0` | T1 | Un piano 0.015 in sotto la superficie esterna sulla faccia superiore |
| Piano A90 | `G0 A90` | T1 | Un piano 0.018 in sotto la superficie esterna, opposto ad A-90 |
| Piano A180 | `G0 A180` | T1 | Un piano 0.021 in sotto la superficie esterna, opposto ad A0 |
| Scanalatura trasversale A0 | `G0 A0` | T2, fresa a candela a testa piana da 1/8 in | Una scanalatura larga 1/8 in attraverso il piano superiore, a 1/2 in dall'estremità libera, 0.030 in sotto la superficie esterna della barra |

La scanalatura trasversale contrassegna la faccia che era rivolta verso l'alto ad A0.

Ogni piano ha estremità arrotondate perché l'utensile da 1/4 in lo realizza in una sola passata lungo la barra. Sulla linea di mezzeria di un piano, ciascuna estremità si estende di 0.125 in oltre il tratto percorso dal centro dell'utensile. Il modello `first-4axis-part.obj` include queste estremità arrotondate.

CamCraft non crea un piazzamento per ogni angolo. Un solo piazzamento contiene tutte e cinque le lavorazioni, e ogni lavorazione ha la propria indicizzazione. Per le regole alla base di questa pagina, vedere [Lavorazione indicizzata](@/guide/multi-axis/indexed.md).

## Macchina, post e unità di misura

1. **Montare la macchina.** Nel browser, fare clic sulla riga **Machine**. Nell'elenco **Library**, scegliere `Tormach 770MX + microARC 4`. La macchina viene montata subito. Il file macchina dichiara un asse rotativo denominato A attorno a X senza limite di corsa (PathPilot tratta A come continuo, senza limite software). Dichiara inoltre `nose_to_axis` 10.6 (pollici, dal naso del mandrino alla linea di mezzeria di A con Z nella posizione più alta). La [verifica dell'ingombro in rotazione all'indicizzazione](@/guide/multi-axis/checks.md) usa questo numero.
2. **Scegliere il post.** Nel browser, fare clic sulla riga **Post** e scegliere `Tormach PathPilot` nell'elenco.
3. **Impostare l'unità di misura.** Nella stessa pagina, nella riga **Program units**, scegliere **Inches**. L'unità del documento è anche l'unità del programma generato dal post, perciò questo programma inizia con `G20`.

## Modello, grezzo e origine pezzo

1. **Importare il modello.** Scegliere **File** > **Import model…** e selezionare `examples/models/first-4axis-part.obj`. Un file OBJ non ha unità di misura e CamCraft legge i suoi numeri come millimetri. La pagina Stock mostra le dimensioni del modello: 1.5 x 0.75 x 0.75 in. L'asse della barra è l'asse X. L'estremità libera è a X 0 e l'asse passa per Y 0, Z 0.
2. **Adattare il grezzo.** Aprire il menu del gruppo **Setup** (fare clic sul suo nome sotto i pulsanti) e scegliere {{ <icon name="tree-stock" /> }} **Stock**. Scegliere **Box** e **Around the model**, e impostare **Add sides**, **Add top** e **Add bottom** a 0. Ogni valore viene applicato quando si esce dal suo campo. Il grezzo è ora il parallelepipedo che racchiude la barra tonda: **Length (X)** 1.5, **Width (Y)** 0.75 e **Height (Z)** 0.75, con (sotto **Position and rotation**) **X center** -0.75, **Y center** 0 e **Z bottom** -0.375. Un grezzo Cylinder è sempre orientato lungo Z, perciò non può essere una barra lungo X. Il parallelepipedo tocca la barra sulle quattro facce di cui il lavoro esegue il taglio.
3. **Controllare l'origine pezzo.** Fare clic su {{ <icon name="tree-wcs" /> }} **Origin**. Mantenere **X origin**, **Y origin** e **Z origin** a 0. L'origine pezzo G54 si trova così all'estremità libera della barra, sulla linea d'asse A.

L'origine pezzo deve trovarsi sulla linea d'asse A. `tormach.cps` scrive ogni taglio indicizzato nel sistema di riferimento del pezzo ruotato, e ciò è corretto solo quando G54 Y0 e Z0 sono sulla linea attorno alla quale ruota il pezzo. Sulla macchina:

- Impostare G54 X0 sulla faccia dell'estremità libera della barra.
- Impostare G54 Y0 sulla linea d'asse: rilevare con il comparatore i due lati della barra e prendere il punto medio.
- Impostare G54 Z0 sulla linea d'asse: toccare la sommità della barra e sottrarre il raggio, 0.375 in. Z0 è il centro della barra, non la sua sommità.
- Tracciare una linea sulla sommità della barra in A0. La scanalatura trasversale deve tagliare quella linea.

## Strumenti

Fare clic su {{ <icon name="tools" /> }} **Tools**, poi su **New...** e **New tool…**. L'editor parte con una fresa a candela. Creare due utensili:

| Campo | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Avanzamento (in/min) | 15 | 8 |

T1 è una fresa a candela piana da 1/4 in. La sua estremità piana esegue ogni spianatura poco profonda in una sola passata. T2 è una fresa a candela piana da 1/8 in. Il suo diametro corrisponde alla larghezza della scanalatura trasversale. Mantenere i nomi salvati `EM 1/4` e `EM 1/8` della tabella precedente.

Scegliere **Add tool** per ciascuno. Gli utensili escono dal postprocessore come T1 e T2, nell'ordine dell'elenco. Se la tabella utensili della macchina usa altri numeri, impostare **Tool number** su ogni utensile (0 assegna il successivo numero libero). Vedere [Utensili e librerie utensili](@/guide/set-up/tools.md).

## Le cinque lavorazioni

Ogni lavorazione è uno {{ <icon name="op-slot" /> }} **Slot** del gruppo **2D** della barra multifunzione: una passata rettilinea tra due punti digitati. Per ogni riga delle tabelle seguenti:

1. Aggiungere uno **Slot**. Impostare il suo **Tool** e mantenere **Source** su Stock.
2. Fare clic su **Rename**, digitare il nome e scegliere **Apply name**.
3. Nella scheda **Geometry**, digitare le due estremità nella sezione **Manual** (**A X**, **A Y**, **B X**, **B Y**) e il valore di **Slot width**.
4. Nella scheda **Heights**, impostare le tre altezze e **Stepdown**. Per ogni altezza, impostare **From** su **Top of stock** e digitare il valore di **Offset**.
5. Nella scheda **Heights**, spuntare **Tilted plane (3+2)** per una faccia indicizzata e digitare **Tool axis A** e **Tool axis B**. Mantenere **Plane origin X**, **Plane origin Y** e **Plane origin Z** a 0: l'origine del piano si trova così sulla linea d'asse A. La spianatura in A0 e la scanalatura trasversale non richiedono inclinazione.
6. Nella scheda **Feeds**, digitare **Feed** e **Plunge feed**.
7. Fare clic su {{ <icon name="act-generate" /> }} **Generate**.

L'indicizzazione di ogni lavorazione:

| Lavorazione | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Piano A-90 | EM 1/4 | attivo | -90 | 0 |
| Piano A0 | EM 1/4 | disattivato | | |
| Piano A90 | EM 1/4 | attivo | 90 | 0 |
| Piano A180 | EM 1/4 | attivo | 0 | 180 |
| Scanalatura trasversale A0 | EM 1/8 | disattivato | | |

Il taglio di ogni lavorazione (pollici):

| Lavorazione | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Piano A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Piano A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Piano A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Piano A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Scanalatura trasversale A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Mantenere le altre impostazioni ai valori predefiniti. Una nuova lavorazione ha **Coolant** su Flood, quindi il programma scrive `M8`.

Tre fatti spiegano questi numeri:

- **La sommità del grezzo è la stessa su ogni faccia.** Una lavorazione inclinata misura le proprie altezze lungo l'asse utensile a partire dall'origine del piano. L'origine del piano è sulla linea d'asse A e il parallelepipedo del grezzo è centrato su di essa, quindi la sommità del grezzo è a 0.375 in dalla linea d'asse su tutte e quattro le facce. Ogni spianatura usa un diverso offset di fondo.
- **Le estremità della scanalatura si digitano nel piano inclinato.** Per A-90, A90 e A 0 B 180 la X del piano è la X della macchina, lungo la barra. Usare l'intervallo in X di quella faccia con Y impostata a zero a entrambe le estremità.
- **La faccia opposta a quella superiore è A 0, B 180.** La pagina accetta **Tool axis A** solo da -90 a 90; un angolo fuori da `-90..90` viene rifiutato con un messaggio che lo nomina e rimanda ad A 0, B 180. Per quella faccia, digitare A 0 e B 180. La verifica della macchina e il postprocessore leggono questa posizione come A180.

Una lavorazione inclinata accetta una geometria digitata o un intero modello. Rifiuta una faccia o uno spigolo selezionati: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (un piano inclinato non può ancora indicizzare una selezione: selezionare invece un intero modello). Per questo il pezzo usa scanalature digitate.

<a id="check-it"></a>

## Controllare il lavoro

Fare clic su {{ <icon name="act-show-paths" /> }} **Paths** e osservare ogni percorso dell'utensile: una passata lungo ciascuna delle quattro facce e una passata trasversale sulla sommità.

Quando si esegue il postprocessore, CamCraft effettua questi controlli sul programma indicizzato:

- **La verifica della macchina.** Ogni angolo A deve rientrare nella corsa dichiarata dal file macchina.
- **L'ingombro in rotazione all'indicizzazione.** Prima di ogni indicizzazione il programma alza Z al limite superiore della corsa. Il controllo verifica che la punta dell'utensile resti fuori dal raggio spazzato dal grezzo e dal pezzo quando A ruota, con un margine di 5 mm. Usa il valore `nose_to_axis` del file macchina. Non conosce il mandrino autocentrante né le sue ganasce. Deve inoltre sapere dove si trova G54 rispetto alla linea d'asse A. Fare clic sulla riga **Machine** del piazzamento e spuntare **This setup states its WCS origin from the rotary pivot**. X, Y e Z partono da 0: in questo lavoro G54 Y0 Z0 è sulla linea d'asse A, quindi mantenerli. Senza questa opzione il post viene rifiutato (`rotary pivot not stated`).
- **Gambo e portautensile.** Il gambo e il portautensile dell'utensile vengono controllati rispetto al grezzo e al pezzo lungo i movimenti inclinati.

La visualizzazione del grezzo può mostrare l'asportazione di materiale da parte dell'utensile inclinato. L'esito sul grezzo non giudica un programma inclinato. Un'immagine ottenuta con {{ <icon name="act-simulate" /> }} **Simulate** non è un controllo dei sovratagli. **Deviate** e il risultato del postprocessore segnalano che il grezzo non è stato giudicato. Il risultato del postprocessore dice:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

È una dichiarazione che il grezzo non è stato giudicato. Non è un esito positivo. Il programma viene comunque generato dal postprocessore. La verifica per questo pezzo è il simulatore PathPilot e un taglio a vuoto, descritti di seguito. Vedere [Controlli](@/guide/multi-axis/checks.md).

## Postprocessare il programma

Fare clic su {{ <icon name="act-post" /> }} **Post** e salvare `first-4axis-part.nc`. La riga di stato riporta le cinque lavorazioni e ripete l'avviso "did not judge" (non giudicato). Per avere un commento su ogni blocco, spuntare prima **Explain G-code (add a comment to each block)** nella pagina Post.

Il programma inizia in pollici, passa a T1 ed esegue la prima indicizzazione:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Leggerlo in quest'ordine:

- **L'indicizzazione.** `G53 G0 Z0` alza Z al limite superiore della corsa. Poi `G0 A-90` fa ruotare la tavola, da solo sulla propria riga. Nessuna parola A compare in un movimento di taglio.
- **Le due note** prima della prima indicizzazione indicano all'operatore dove deve trovarsi G54 e che il programma non scrive alcun codice di bloccaggio. Il microARC 4 non ha un bloccaggio.
- **Il taglio.** Dopo l'indicizzazione, Z è la distanza dalla linea d'asse. In A-90 il centro dell'utensile si sposta da X-0.9 a X-0.4 a Z0.355. La superficie esterna della barra a Z0.375 è la sommità del grezzo.
- Il mandrino resta in rotazione. Le quattro spianature usano T1 a 6000 rpm. Tra l'una e l'altra il programma non scrive `M5`, né un nuovo `S6000 M3`, né `M9`. Solo l'indicizzazione alza Z al limite superiore della corsa.

Ogni indicizzazione porta la propria faccia verso l'utensile. Confrontare i punti finali in X e l'altezza Z nelle due righe `G1` di ogni spianatura. Y resta a zero perché ogni passata corre lungo la mezzeria della sua faccia. La posizione A 0, B 180 esce dal postprocessore come A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

La scanalatura trasversale passa a T2. Il cambio utensile inizia con `G30`, e un `G30` senza parole d'asse muove ogni asse alla posizione G30 memorizzata, A compreso. Perciò la lavorazione dichiara di nuovo la propria indicizzazione dopo il cambio utensile:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

La scanalatura scende a passi di 0.010 in fino a Z0.345, e il programma termina con Z al limite superiore della corsa. Alla fine non scrive alcun `G30` né alcun movimento di A. L'ultima lavorazione è in A0, quindi la tavola resta in A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Verificarlo nel simulatore PathPilot

La simulazione del grezzo di CamCraft non giudica questo programma, quindi eseguirlo in un simulatore PathPilot prima di passare alla macchina. PathPilot HUB di Tormach dispone di un simulatore 770MX.

1. Avviare un simulatore 770MX. Nelle impostazioni di PathPilot, selezionare il microARC 4 come 4º asse. La documentazione Tormach del microARC 4 riporta i passaggi.
2. Inserire T1 e T2 nella tabella utensili, con una lunghezza per ciascuno.
3. Impostare G54 in modo che il programma abbia spazio: Z0 è il centro della barra e i tagli sono a circa Z0.36.
4. Caricare `first-4axis-part.nc` ed eseguirlo.

Controllare questi punti:

- Il programma si carica senza errori e arriva fino a `M30`.
- Ci sono cinque righe di indicizzazione, in quest'ordine: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` è la riga che precede ogni indicizzazione, e Z è al limite superiore della corsa quando A ruota.
- A ruota solo sulla propria riga. La posizione di A non cambia durante un movimento `G1`.
- A ogni angolo A la spianatura rispetta l'intervallo in X e l'altezza Z di quella faccia.

## Sulla macchina

Il simulatore non mostra il mandrino autocentrante, le lunghezze utensile né il verso in cui ruota la tavola della propria macchina. Eseguire questi passaggi nell'ordine:

1. **Controllare il verso di A.** In MDI, con l'utensile ben lontano, eseguire `G0 A90` partendo da A0. Il lato della barra che era rivolto verso l'operatore (il davanti) deve portarsi in alto. Se sale il lato posteriore, fermarsi: il verso è invertito per questo postprocessore. Non eseguire il programma.
2. **Controllare la ghiera della pinza rispetto al mandrino autocentrante.** La spianatura A90 è quella che arriva più vicino al mandrino autocentrante. Il centro del suo utensile raggiunge X-1 a Z0.357. Controllare la distanza di sicurezza della ghiera in quella posizione con la barra che sporge di 1.5 in dalle ganasce.
3. **Controllare l'ingombro in rotazione con Z in alto.** Portare Z in jog fino in alto (`G53 G0 Z0`) e assicurarsi che la punta dell'utensile e la ghiera non tocchino la barra, il mandrino autocentrante e le ganasce durante un giro completo di A. La verifica dell'ingombro in indicizzazione conosce solo il grezzo e il pezzo.
4. **Conoscere la propria posizione G30.** Ogni cambio utensile va alla posizione G30 memorizzata, e lì A può ruotare. Mantenere la Z G30 memorizzata al limite superiore della corsa e assicurarsi che l'utensile non tocchi il pezzo con l'asse A nella posizione memorizzata.
5. **Prima il taglio a vuoto.** Spostare G54 Z in su di 1 in ed eseguire il programma con override bassi di avanzamento e rapido, in blocco singolo. Osservare ogni riga `G0 A`.
6. **Taglio.** Poi riportare G54 Z al valore di prima ed eseguire il taglio del pezzo. Tenere una mano sull'arresto avanzamento (feed hold). A X-0.68 in, misurare 0.712 in tra le spianature A-90 e A90. A X-0.35 in, misurare 0.714 in tra le spianature A0 e A180.

<a id="what-the-post-refuses"></a>

## Che cosa rifiuta il postprocessore

`tormach.cps` indicizza A tra le lavorazioni. Postprocessa anche una lavorazione che ruota A durante il taglio (4 assi continui, per esempio Rotary Parallel): A continua a contare oltre 360, e i movimenti che ruotano A vengono eseguiti in `G93`. Rifiuta i casi seguenti, indicandoli per nome, e non scrive alcun file:

| Caso | Il messaggio di rifiuto contiene |
|---|---|
| A cambia all'interno di una lavorazione, ma il file macchina non indica alcuna velocità di A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A continua a ruotare nello stesso verso oltre la corsa di A (il conteggio di A prosegue, PathPilot non lo fa ripartire da capo) | `A counts on through 360` |
| Un'inclinazione che un asse A attorno a X non può realizzare (un'inclinazione B o C) | `the A axis about X cannot reach it` |
| Un angolo A fuori dalla corsa indicata nel file macchina | `is beyond the A axis travel` |
| Un arco in una lavorazione indicizzata | `arc on an indexed A` ... `the indexed frame posts lines only` |

L'uscita a 4 assi continui per il microARC 4 è supportata. Quattro prove di movimento scritte a mano nel simulatore PathPilot confermano il comportamento del controllo numerico. Il programma continuo postprocessato richiede ancora una prova nel simulatore e una verifica sull'hardware. Eseguire lentamente un taglio a vuoto di un programma continuo prima di usarlo per il taglio.

Altri limiti attuali della lavorazione indicizzata:

- La lavorazione Drill non accetta un'inclinazione, quindi un foro su una faccia laterale non è un ciclo di foratura. Vedere [Lavorazione indicizzata](@/guide/multi-axis/indexed.md).
- La simulazione del grezzo non valuta un programma con inclinazione (vedere sopra).

## Immagini da aggiungere

La cattura headless dell'interfaccia è disponibile. Le seguenti immagini della guida devono ancora essere catturate e controllate:

- La barra, il parallelepipedo del grezzo e l'origine pezzo sulla linea di mezzeria di A.
- La scheda Heights con **Tilted plane (3+2)** spuntato per Flat A90.
- I cinque percorsi dell'utensile con **Paths** attivo.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
