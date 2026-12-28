+++
title = "Il primo programma a 4 assi continui"
description = "Preparare, postprocessare ed eseguire il taglio a vuoto di un programma Rotary Parallel sulla Tormach 770MX con il microARC 4, con l'asse A che ruota durante i movimenti in avanzamento."
weight = 7
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa guida segue un piccolo lavoro dall'inizio alla fine su una **Tormach 770MX** con una tavola rotativa **microARC 4**: una passata Rotary Parallel lungo una barra tonda. Il lavoro è a 4 assi *continui*: l'asse A ruota durante la lavorazione, e in alcuni movimenti in avanzamento ruota insieme a X, Y e Z. Per il lavoro *indicizzato*, in cui A si ferma prima di ogni taglio, vedere [Il primo pezzo a 4 assi](@/guide/getting-started/first-4axis-part.md).

**Eseguire un taglio a vuoto di questo programma prima di usarlo per il taglio di una barra.** La guida prevede una prova nel simulatore PathPilot e un taglio a vuoto senza barra nel mandrino autocentrante, e solo dopo un taglio. Queste due prove dimostrano ciò che un programma continuo deve dimostrare per prima cosa: che il controllo numerico legge le parole A, gli avanzamenti `G93` e il ritorno a `G94` così come li ha scritti il postprocessore.

La barra prosegue oltre il modello fin dentro le ganasce del mandrino autocentrante. Rotary Parallel lascia quindi non lavorata la faccia di estremità del modello sul lato mandrino autocentrante: una passata che scende lungo quella faccia sarebbe un taglio che attraversa la barra. Vedere [La faccia di estremità sul lato mandrino autocentrante](#the-chuck-side-end-face).

L'uscita continua di `tormach.cps` è stata scritta a partire da quattro movimenti di prova nel simulatore PathPilot. Nessun programma completo è stato ancora eseguito nel simulatore o su una macchina.

Sono necessari il file macchina `tormach-770mx-microarc4.mch` e il post `tormach.cps`. Entrambi sono forniti con CamCraft, come macchina `Tormach 770MX + microARC 4` e post `Tormach PathPilot`.

File di accompagnamento nel repository:

- `examples/first-continuous-4axis-part.camproj`: il progetto finito.
- `examples/models/first-continuous-4axis-part.obj`: il modello.
- `examples/first-continuous-4axis-part.nc`: il programma che il progetto postprocessa. Ogni estratto di codice G in questa pagina è copiato da questo file.

Aprire il progetto nell'app con **Open**, oppure eseguirne il post dalla [riga di comando](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

La procedura guidata colloca il mandrino autocentrante (a ganasce) sul lato sinistro della tavola. Per un dispositivo rotativo sul lato destro, vedere [Un dispositivo rotativo sul lato destro della tavola](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Il lavoro e il bloccaggio della barra

Il grezzo è una barra tonda da 3/4 in serrata nel mandrino autocentrante del microARC 4, con 2 in fuori dalle ganasce. Il modello è un semplice cilindro, di 0.680 in di diametro e 1.25 in di lunghezza, all'estremità libera della barra. Una sola lavorazione, una passata Rotary Parallel con una fresa a candela (fresa sferica) da 1/8 in, esegue la finitura del modello.

![Viste laterale e di estremità della barra nel mandrino autocentrante: G54 X0 sulla faccia di estremità libera, Y0 e Z0 sulla linea di mezzeria di A, e il modello come contorno tratteggiato.](../../../guide-pictures/first-continuous-4axis-setup.svg)

L'asse della barra è l'asse X, perché il microARC 4 ruota attorno a X. L'origine pezzo G54 si trova all'estremità libera della barra, sulla linea di mezzeria di A.

## Macchina, post e unità di misura

1. **Montare la macchina.** Nel browser, fare clic sulla riga **Machine**. Nell'elenco **Library**, scegliere `Tormach 770MX + microARC 4`.
2. **Scegliere il post.** Nel browser, fare clic sulla riga **Post** e scegliere `Tormach PathPilot` nell'elenco.
3. **Impostare l'unità di misura.** Nella stessa pagina, nella riga **Program units**, scegliere **Inches**. Questo programma inizia con `G20`.

Il file macchina indica quattro dati sull'asse A. Confrontare ciascuno con la propria macchina prima di fidarsi di un programma:

| Nel file macchina | Valore | Chi lo usa |
|---|---|---|
| Asse rotativo A attorno a X | `axis` 1, 0, 0 | L'asse ricavato dalla lavorazione deve trovarsi su questa linea. La lettera postprocessata è A. |
| Corsa di A | Non indicata | Il file fornito consente conteggi continui di A. Non fornisce alcun limite di posizione di A per la verifica macchina o per il postprocessore. |
| `nose_to_axis` | 10.6 (pollici) | La [verifica dell'ingombro in indicizzazione](@/guide/multi-axis/checks.md). È la distanza di catalogo tra il naso del mandrino e la linea di mezzeria di A con Z in alto. |
| A `max_normal_speed` | 360 (gradi al minuto) | Il postprocessore limita ogni rotazione di A a questa velocità. Un file macchina senza velocità di A viene rifiutato. |

La velocità di A di 360 gradi al minuto è quella che il simulatore PathPilot ha eseguito nei movimenti di prova. Non è un dato fornito da Tormach. La corsa di A non è indicata né nel file fornito né in questo progetto di esempio. Questo non verifica le impostazioni di PathPilot né i cavi e i dispositivi portapezzo della macchina. Se la propria macchina ha altri valori, modificare una copia del file macchina: vedere [Tipi di macchina](@/guide/check-and-post/machines.md).

## Modello, grezzo e origine pezzo

1. **Importare il modello.** Scegliere **File** > **Import model…** e selezionare `examples/models/first-continuous-4axis-part.obj`. Un file OBJ non ha unità di misura e CamCraft ne legge i numeri come millimetri. L'asse del modello è l'asse X. La sua estremità libera è a X 0 e l'asse passa per Y 0, Z 0.
2. **Impostare il grezzo.** Aprire il menu del gruppo **Setup** (fare clic sul suo nome sotto i pulsanti) e scegliere {{ <icon name="tree-stock" /> }} **Stock**. Scegliere **Box** e **Fixed size**. Digitare **Length (X)** 2, **Width (Y)** 0.75 e **Height (Z)** 0.75, poi, sotto **Position and rotation**, **X center** -1, **Y center** 0 e **Z bottom** -0.375. Ogni valore viene applicato quando si esce dal suo campo. Il parallelepipedo rappresenta i 2 in di barra che sporgono dalle ganasce. Un grezzo Cylinder è sempre orientato lungo Z, quindi non può essere una barra lungo X.
3. **Controllare l'origine pezzo.** Fare clic su {{ <icon name="tree-wcs" /> }} **Origin**. Lasciare **X origin**, **Y origin** e **Z origin** a 0.

Non si indica a CamCraft dove si trova il dispositivo rotativo. Una lavorazione rotativa ricava dal modello l'asse di rivoluzione, e quell'asse deve trovarsi sulla linea dell'asse A della macchina. Il postprocessore ruota poi ogni punto attorno all'origine pezzo. Quindi G54 Y0 e Z0 devono trovarsi sulla linea attorno a cui ruota la tavola. Sulla macchina:

- Impostare G54 X0 sulla faccia dell'estremità libera della barra.
- Trovare la linea di mezzeria di A in Y: tastare con il comparatore i due lati di una barra tonda nel mandrino autocentrante e prendere il punto medio. Impostare lì G54 Y0.
- Trovare la linea di mezzeria di A in Z: toccare la sommità della barra e sottrarre il suo raggio, 0.375 in. Impostare lì G54 Z0. Z0 è il centro della barra, non la sua sommità.
- Verificare: ruotare A di 180 gradi e misurare di nuovo la barra con il comparatore. Se le due letture sono diverse, la barra non gira centrata nel mandrino autocentrante, e metà della differenza è l'errore della linea di mezzeria.
- Impostare A a 0 dove si desidera. Questo lavoro non ha alcun elemento che richieda un angolo preciso, ma il primo movimento di A del programma è assoluto.

## L'utensile

Usare una fresa a candela (fresa sferica) da 1/8 in. La sua punta arrotondata segue i punti di contatto radiali della passata. Rotary Parallel calcola il percorso anche con una fresa a candela piana o con un utensile torico, ma un programma di questo tipo non può ancora essere postprocessato: il materiale che lascia non viene misurato. Per un pezzo di cui si vuole eseguire il taglio, usare l'utensile a fresa sferica.

Fare clic su {{ <icon name="tools" /> }} **Tools**, poi su **New...** e **New tool…**. Impostare **Type** su **Ball nose** e digitare i seguenti valori:

| Campo | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Avanzamento (in/min) | 8 |

Scegliere **Add tool**. La velocità e gli avanzamenti di questo progetto sono i valori dell'esempio. Non sono una raccomandazione per la propria macchina, il proprio utensile o il proprio materiale.

Il tagliente è più lungo del raggio della barra, 0.375 in, perché l'utensile scende lungo la faccia di estremità libera fino alla linea di mezzeria di A. Vedere [Verifica](#check-it).

## La lavorazione

Aggiungere una lavorazione {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** dal gruppo **Multi-axis** della barra multifunzione. Impostare il suo **Tool** su `BN 1/8`, la fresa a candela (fresa sferica), e il suo **Source** sul modello, `first-continuous-4axis-part`. Fare clic su **Rename**, digitare `Journal` e scegliere **Apply name**. Poi impostare i seguenti valori:

| Scheda | Impostazione | Valore |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (disattivare **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | attivo |

Fare clic su {{ <icon name="act-generate" /> }} **Generate**.

I seguenti punti spiegano i numeri:

- **L'altezza di sicurezza è un raggio.** Rotary Parallel legge **Clearance Z** come una distanza dall'asse della barra. 0.875 in è 1/2 in all'esterno della superficie della barra. L'utensile esce fino a questo raggio prima che A ruoti tra due passate.
- **I limiti superiore e inferiore comprendono l'intera barra.** **Bottom Z** è il punto più basso in cui l'utensile tocca la barra così come è posizionata. A -0.375 le passate girano tutto attorno alla barra. Un valore di Bottom Z sopra l'asse limita il taglio all'arco superiore della barra.
- **La tolleranza e il passo laterale sono grossolani.** Mantengono il programma corto (2871 righe) per una prima esecuzione. Non danno una buona superficie.

I punti seguenti distinguono le altre lavorazioni continue:

- **Rotary Contour** taglia anelli attorno a una barra che sta in piedi sul proprio asse. Rifiuta una barra disposta lungo X e rimanda a Rotary Parallel.
- **Rotary Offset** sgrossa ad anelli attorno alla barra. Ogni livello di taglio richiede due giri di A. Il file macchina fornito ora consente conteggi continui di A, quindi il precedente rifiuto per la corsa -360..360 non si applica più. Questa guida usa Rotary Parallel per la sua passata di finitura. Qui non è documentata alcuna esecuzione in macchina di Rotary Offset.
- Nessuna lavorazione avvolge un disegno (un testo o una serie di scanalature) attorno a un cilindro. Vedere [Continuo a 4 assi](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Controllare il lavoro

Fare clic su {{ <icon name="act-show-paths" /> }} **Paths** e osservare il percorso dell'utensile. L'immagine seguente mostra ogni movimento del programma generato dal post processor, con X lungo la barra e l'angolo A verso l'alto della pagina.

![Ogni movimento del programma, sviluppato in piano: passate in avanzamento che corrono lungo la barra a un angolo A, ruotano A attraverso la faccia dell'estremità libera e tornano indietro a un altro angolo, con movimenti in rapido all'estremità lato mandrino autocentrante.](../../../guide-pictures/first-continuous-4axis-paths.svg)

I movimenti in avanzamento eseguono passate lungo la barra. Una passata corre lungo la barra a un angolo A. All'estremità libera va oltre la fine del modello, ruota A attraverso la faccia di estremità e torna indietro a un altro angolo. All'estremità lato mandrino autocentrante l'utensile si ferma a X-1.25, esce fino al raggio di sicurezza, lì ruota A con movimenti in rapido a piccoli passi e rientra.

**La faccia dell'estremità libera.** All'estremità libera le passate vanno 1/16 in (il raggio dell'utensile) oltre il modello, e lì l'utensile scende lungo la faccia di estremità fino alla linea d'asse di A: il programma ha movimenti in avanzamento a X0.0625 con Z sotto 0. Qui c'è solo aria, perché il grezzo termina a X0.

<a id="the-chuck-side-end-face"></a>

### La faccia di estremità lato mandrino autocentrante

All'estremità lato mandrino autocentrante il grezzo prosegue per 3/4 in oltre il modello, dentro le ganasce. Una passata che scendesse lungo quella faccia di estremità produrrebbe una scanalatura larga 1/8 in dalla superficie esterna della barra fino al suo centro, e il pezzo si staccherebbe dalla barra. Rotary Parallel legge il grezzo e lascia non lavorata quella faccia di estremità. Il programma non ha movimenti in avanzamento oltre X-1.25, e a X-1.25 l'utensile resta al raggio del modello. La lavorazione lo indica in una nota, in millimetri:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

La regola è questa. Dove il grezzo prosegue oltre un'estremità del modello per più di un diametro dell'utensile, il centro della sfera non va oltre quell'estremità del modello. Metà della sfera la supera, e lì non taglia più in profondità della superficie del modello. Dove il grezzo termina insieme al modello, o prosegue per un diametro dell'utensile o meno, la faccia di estremità viene tagliata fino alla linea d'asse come all'estremità libera.

La lavorazione ha una seconda nota. Dice che le passate girano tutto attorno alla barra, quindi la macchina deve far ruotare il pezzo per un giro completo di A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft conosce solo il grezzo impostato. Fare il grezzo lungo quanto la parte di barra che sporge dalle ganasce. Se il grezzo termina dove termina il modello, CamCraft considera che lì ci sia aria, cioè nessun materiale, e il programma taglia attraverso la barra.

Quando si esegue il post, CamCraft effettua anche questi controlli:

- **La verifica della macchina.** Se un file macchina indica la corsa di A, ogni angolo A deve rientrare in quella corsa. Il file fornito e questo esempio non indicano alcuna corsa di A, quindi questo controllo non fornisce alcun limite di posizione di A.
- **Il controllo radiale.** La fresa viene controllata rispetto al modello per rilevare sovratagli quando la lavorazione viene generata.

La visualizzazione del grezzo può mostrare l'asportazione del materiale mentre il pezzo ruota. Il verdetto sul grezzo non valuta un programma rotativo. Un'immagine da {{ <icon name="act-simulate" /> }} **Simulate** non è un controllo dei sovratagli. **Deviate** e il risultato del post riferiscono che il grezzo non è stato valutato. Il risultato del post inizia così:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Questa è la dichiarazione che il grezzo non è stato valutato. Non è un esito positivo. Il programma viene comunque generato dal post. Vedere [Controlli](@/guide/multi-axis/checks.md).

## Postprocessare il programma

Fare clic su {{ <icon name="act-post" /> }} **Post** e salvare `first-continuous-4axis-part.nc`. Il programma inizia come un programma indicizzato: Z va al limite superiore della corsa, e A va al suo primo angolo su una riga a sé.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Dopo il primo movimento di A, Z è la distanza dalla linea d'asse di A. La prima passata è a Z0.3399, il raggio del modello. Un movimento che non ruota A è un normale movimento `G94`: la sua parola F è in pollici al minuto.

### Un movimento che ruota A insieme a X, Y e Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Il post scrive `G93` sul primo movimento in avanzamento che ruota A insieme a X, Y o Z. `G93` è l'avanzamento a tempo inverso: la parola F non è una velocità. È 1 diviso per il tempo del movimento in minuti, e ogni riga `G93` ha la propria parola F.

- `F7.347` è 1/7.347 di minuto, circa 8.2 secondi, per un movimento di 1.089 in. È l'avanzamento di 8 in/min della lavorazione.
- Un movimento breve ha una parola F grande. `F812.641` è un movimento di 0.07 secondi. Una parola F grande in `G93` non è una velocità elevata.

Il post usa `G93` a causa di ciò che il simulatore PathPilot ha fatto con l'altro modo. In `G94`, `G1 X4 A180 F20` ha richiesto 12 secondi: il controllo numerico ha applicato F solo alla distanza X, Y, Z, e A si è mosso nello stesso tempo (lettura Hub 2). Un movimento con una piccola distanza X, Y, Z e una grande rotazione di A farebbe quindi ruotare A tanto velocemente quanto la breve distanza consente. Con `G93` il post indica il tempo di ogni movimento. Il simulatore ha accettato `G93` ed eseguito `G93 G1 X4 A180 F5` in 12 secondi, cioè 1/5 di minuto (lettura Hub 3).

### Il limite di velocità di A e un movimento che ruota solo A

Il post assegna a ogni movimento il più lungo tra due tempi: il tempo perché l'utensile percorra la sua traiettoria all'avanzamento della lavorazione, e il tempo perché A ruoti alla velocità di A del file macchina. La stima per eccesso della lunghezza della traiettoria include la traiettoria curva rispetto al pezzo tra le parole XYZ e A arrotondate. L'arrotondamento rende un movimento più lento, non più veloce.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Questi movimenti sono sulla faccia dell'estremità libera, dove la traiettoria è breve e la rotazione di A è grande. Il tempo è determinato dalla velocità di A: da A186.086 a A183.75 ci sono 2.336 gradi, e 2.336 x 154.109 fa 360 gradi al minuto.
- `G94` si trova su una riga a sé prima di un movimento che non è un avanzamento `G93`.
- `G1 A182.334 F360` ruota solo A. Resta in `G94`, e la sua parola F è in gradi al minuto: nel simulatore `G1 A180 F360` ha richiesto 30 secondi (lettura Hub 4).
- `G93` si trova sul movimento successivo che ruota A insieme a X, Y o Z.

### Il conteggio di A prosegue

Lo stesso estratto passa per 180 gradi: A182.334, A180, A178.582. Il post non scrive A-177.666 per l'angolo prima di 180. Nel simulatore, da A350 il movimento `G1 A10 F360` ha fatto tornare indietro A di 340 gradi e si è fermato a 10 (lettura Hub 1): PathPilot legge A come un semplice numero di gradi. Non riparte da zero a 360 e non prende la via più breve. Quindi ogni parola A è l'angolo più vicino al precedente, e il conteggio prosegue oltre 180 e oltre 360.

![La parola A di ogni riga del programma: resta tra -85.741 e 265.687 gradi; la scala del grafico non è un limite della macchina, e le righe in G93 sono contrassegnate sotto.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

In questo programma A resta tra -85.741 e 265.687 gradi. Un programma che ruota oltre un limite in un file macchina personalizzato viene rifiutato. Il file fornito non ha tale limite per A. Il post non scrive uno srotolamento all'interno di una lavorazione.

### La fine della lavorazione

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` ritorna prima dell'ultimo movimento in rapido, quindi nessuna lavorazione termina in `G93`. Il programma termina con Z al limite superiore della corsa e A al suo ultimo angolo, 265.686. La lavorazione successiva di un programma più lungo solleva Z e indica il proprio primo A tra -180 e 180.

<a id="what-the-post-refuses"></a>

## Che cosa rifiuta il postprocessore

`tormach.cps` rifiuta questi casi, indicandoli per nome, e non scrive alcun file:

| Caso | Il messaggio di rifiuto contiene |
|---|---|
| A cambia all'interno di una lavorazione, ma il file macchina non indica alcuna velocità di A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A ruota oltre la corsa di A indicata in un file macchina personalizzato | `A counts on through 360 (PathPilot does not roll A over)` |
| Un arco, un ciclo fisso o un movimento di tastatore che ruoterebbe A | `the post writes a turning A on straight G0 / G1 moves only` |
| Un movimento che ruota A da un punto di partenza che il post non conosce | `its path and time cannot be judged` |
| Un movimento che ruota A e non può essere suddiviso abbastanza finemente da restare sulla sua traiettoria | `still bows` |
| Un'inclinazione che un asse A attorno a X non può realizzare (un'inclinazione B o C) | `the A axis about X cannot reach it` |

La penultima riga riguarda la traiettoria tra due punti. La macchina muove X, Y e Z in linea retta mentre A ruota, quindi l'utensile non attraversa il pezzo in linea retta. Il post suddivide ciascuno di questi movimenti in movimenti più brevi finché l'errore non è inferiore a 0.0002 in. Per questo il programma ha molte righe `G93` brevi.

Un rifiuto non è un errore nel progetto. Indica che il post non può scrivere un programma sicuro per quel caso. Vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

## Verificarlo nel simulatore PathPilot

Eseguire il programma in un simulatore PathPilot prima che sulla macchina. PathPilot HUB di Tormach ha un simulatore 770MX.

1. Avviare un simulatore 770MX. Nelle impostazioni di PathPilot, attivare l'asse 4. I quattro movimenti di prova sono stati eseguiti con PathPilot v2.14.4 e il tipo di asse 4 `4" 4th Axis`. I documenti di Tormach sul microARC 4 indicano i passaggi per la macchina.
2. Inserire T1 nella tabella utensili, con una lunghezza.
3. Impostare G54 in modo che il programma abbia spazio: Z0 è la linea d'asse di A e l'utensile va da Z0.875 fino a poco sotto Z0.
4. Caricare `first-continuous-4axis-part.nc` ed eseguirlo.

Controllare i punti seguenti. Per segnalare un risultato, aprire una nuova issue con le versioni di CamCraft e PathPilot, il programma usato e quanto osservato:

- Il programma si carica senza errori su una riga `G93` o `G94` e viene eseguito fino a `M30`.
- Alla riga 2686 la posizione di A è 180. Nelle righe precedenti, A è 183.75 e 182.334. Nelle righe successive scende a 178.582 e 176.25. Non passa per 0.
- La posizione di A resta tra -85.741 e 265.687.
- La riga 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, richiede circa 8 secondi.
- Dopo il programma, il controllo numerico è in `G94`.

## Sulla macchina: blocco singolo, poi un taglio a vuoto

Il simulatore non mostra il mandrino autocentrante, la lunghezza utensile né il verso in cui ruota la tavola della propria macchina. Impostare lo spostamento origine con la barra nel mandrino autocentrante, come sopra. Poi togliere la barra ed eseguire questi passaggi nell'ordine indicato.

1. **Controllare il verso di A.** Mettere una barra o un indicatore a punta nel mandrino autocentrante solo per questo passaggio. In MDI, con l'utensile ben lontano, eseguire `G0 A90` partendo da A0. Il lato rivolto verso l'operatore (quello anteriore) deve portarsi in alto. Se si porta in alto il lato posteriore, fermarsi: il verso è invertito per questo post. Non eseguire il programma.
2. **Svuotare il mandrino autocentrante.** Il programma va a X-1.25 e le ganasce sono a X-2. Assicurarsi che a quella X, con l'utensile al raggio della barra, la ghiera della pinza non tocchi il corpo del mandrino autocentrante né le ganasce.
3. **Conoscere la propria posizione G30.** Il cambio utensile va alla posizione G30 memorizzata e lì A può ruotare. Mantenere la Z G30 memorizzata in cima alla corsa.
4. **Eseguire l'inizio in blocco singolo.** Impostare bassi gli override di avanzamento e di rapido. Procedere riga per riga fino alla prima riga `G93` (riga 255). Verificare che `G53 G0 Z0` sollevi Z prima di `G0 A44.604` e che ogni movimento in rapido tra due passate sia a Z0.875.
5. **Eseguire un taglio a vuoto dell'intero programma.** Tenere il mandrino autocentrante vuoto e gli override bassi, con una mano sull'arresto avanzamento (feed hold). Osservare la posizione di A passare per 180 vicino alla riga 2686 senza salti.
6. **Eseguire il taglio solo dopo un taglio a vuoto riuscito.** Se uno dei passaggi precedenti non è andato come descritto, fermarsi: non mettere una barra nel mandrino autocentrante per questo programma.

Se ogni passaggio va come descritto, la macchina legge A continuo, `G93` e `G94` così come li scrive il post. Si prega di riportare la versione di PathPilot e il risultato in una nuova issue, con la versione di CamCraft e il programma usato.

## Prima di eseguire il taglio della barra

Il programma lascia la faccia di estremità lato mandrino autocentrante, quindi il taglio non attraversa completamente la barra. Finora nessun programma continuo completo è stato usato per un taglio reale su una macchina. Questi punti restano a carico dell'utilizzatore:

- Il grezzo nel progetto deve essere la barra che si trova nel mandrino autocentrante: larga 3/4 in, sporgente di 2 in dalle ganasce, con l'estremità libera a G54 X0. Con una barra più lunga o più grossa, modificare il grezzo e generare di nuovo.
- La passata asporta 0.035 in dal raggio della barra in un solo taglio. Una passata che inizia a X-1.25 inizia con una penetrazione nella superficie esterna della barra.
- La velocità e gli avanzamenti sono i valori dell'esempio. Non sono una raccomandazione.
- Eseguire il primo taglio con override bassi e una mano sull'arresto avanzamento (feed hold).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
