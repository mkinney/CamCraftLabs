+++
title = "Lavorazioni di fresatura 2D"
description = "Una sezione per ogni tipo di fresatura 2D e di foratura: a che cosa serve, le impostazioni principali e i valori predefiniti, che cosa seleziona e i rifiuti che è più probabile incontrare."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per i tipi dei gruppi **Milling 2D** e **Drilling** della barra multifunzione [lavorazioni](@/guide/operations/_index.md) (per Probe (sonda) vedere [Tastatura con sonda](@/guide/operations/operations-probing.md)). Per le schede stesse e per che cosa seleziona un clic, vedere quella pagina; per il significato generale di un rifiuto, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

Le lunghezze sono in mm (pollici in un documento in pollici), gli avanzamenti in mm/min (in/min). I valori predefiniti riportati di seguito sono quelli con cui parte una lavorazione appena creata: avanzamento 1200, avanzamento di penetrazione 300, fresatura concorde attiva, altezza di sicurezza 25 sopra la parte superiore del grezzo, quota superiore alla sommità del modello, quota inferiore alla base del modello, profondità di passata 5, incremento laterale 3 e, per i tipi che lo prevedono, un piano di ritiro 10 sopra la parte superiore del grezzo. Una lavorazione di cui è stato cambiato il tipo mantiene i numeri che aveva già. Pocket (tasca), 2D Adaptive e 2D Offset, quando vengono create con un utensile, dimensionano l'elica di inserimento a 0.4 x il raggio dell'utensile.

Ogni tipo di lavorazione verifica il proprio utensile. Face (fresatura a spianare), Contour (contornatura), Pocket (tasca), Adaptive, Offset, Slot (scanalatura), Trochoidal slot (scanalatura trocoidale), Circular e Bore eseguono il taglio con una fresa a candela piatta o torica; uno Slot con un **Floor radius** (una scanalatura a fondo tondo) esegue il taglio con una fresa a candela a testa sferica; Trace ed Engrave accettano qualsiasi fresa o un utensile conico; V-Carve accetta solo una fresa per smussi (punta a V); Slot Undercut (sottosquadro di scanalatura) accetta solo una fresa per scanalature a T, per sedi di chiavetta, a coda di rondine o a lecca-lecca. Un utensile errato viene rifiutato con un messaggio che ne indica il nome ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), e un documento privo di un utensile adatto riceve l'indicazione di aggiungerne uno alla libreria utensili.

Usare Ctrl+clic per comporre una selezione di elementi da più spigoli. CamCraft accetta il primo spigolo anche quando da solo non può definire una regione; **Generate** verifica la selezione completata. Una riga Boundary (limitazione) attivata accetta facce e spigoli indipendentemente dalla modalità di selezione della barra degli strumenti. La sua limitazione aperta può contenere catene separate che mantengono l'area compresa tra loro. Le catene che si incrociano, si toccano o sono ambigue vengono rifiutate; Contour (contornatura) continua a seguire una sola catena di limitazione aperta. Le limitazioni Include ed Exclude devono restare chiuse. Una limitazione Include o Exclude può anche essere una catena chiusa o un intero layer di uno schizzo DXF posizionato. Una catena aperta in questo caso viene rifiutata con un messaggio che la indica per nome ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Una limitazione limita la traiettoria oppure viene rifiutata. In una lavorazione di svuotamento come 2D Pocket (tasca), un Include che si trova interamente all'interno dell'area già lavorata "adds no area, so it limits nothing" (non aggiunge area, quindi non limita nulla) e al momento della generazione viene rifiutato con un messaggio che lo indica per nome: per mantenere il taglio all'interno di quell'anello, impostarlo invece come **Boundary**. Una limitazione vista di costa lungo l'asse utensile della lavorazione non delimita lì alcuna area, e viene rifiutata quando la si imposta. Un percorso dell'utensile salvato prima di questa regola risulta **Stale** una volta e viene generato di nuovo.

In **Geometry > Boundary > Tool**, **Inside boundary offset** sposta lo spigolo selezionato o l'anello della faccia selezionata prima del contenimento dell'utensile: un valore positivo estende l'area verso l'esterno e un valore negativo la restringe. **Outside boundary offset** sposta solo il limite sul lato del grezzo di una limitazione aperta; lo spigolo selezionato resta fermo. Per esempio, Outside boundary offset -2 mm sposta le passate di taglio a vuoto di 2 mm verso l'interno senza muovere lo spigolo sul lato del pezzo. Un'area chiusa non ha un lato esterno, quindi in quel caso l'impostazione non ha effetto. Le limitazioni che si incrociano o sono ambigue vengono comunque rifiutate; correggere le selezioni invece di aggiungere un offset.

Il blu mostra la corsa della lavorazione; l'arancione tratteggiato mostra l'avvicinamento e il ritiro; il grigio mostra il pezzo. Questi schemi non sono traiettorie NC generate e non sono in scala.

<a id="dxf-profiles"></a>

## Profili DXF

Un profilo DXF appartiene al grezzo di un piazzamento; non è un modello solido. Vedere [Posizionare un profilo DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Una lavorazione 2D può indicare il profilo come propria sorgente. **La contornatura 2D, lo smusso 2D, Trace, Engrave, la scanalatura, la scanalatura trocoidale, la tasca 2D, 2D Adaptive e 2D Offset generano da catene o layer selezionati.** Gli altri tipi 2D, compresa la fresatura a spianare, rifiutano con un messaggio che li nomina e non lasciano alcun percorso dell'utensile. La contornatura 2D, lo smusso 2D, Trace ed Engrave generano anche da un intero profilo. Lo smusso richiede catene disegnate chiuse: un disegno aperto non indica il lato del materiale. Per eseguire uno smusso su uno spigolo aperto del pezzo, selezionare invece quello spigolo sul modello; uno spigolo aperto del modello ricava il proprio lato dalla parete sottostante. La contornatura, Trace ed Engrave supportano anche catene aperte, con restrizioni proprie. Un intero profilo viene rifiutato come sorgente di tasca 2D, Adaptive e Offset. Selezionare invece le catene chiuse desiderate o un layer. La scanalatura e la scanalatura trocoidale richiedono un solo contorno o una sola linea d'asse di scanalatura selezionati, non l'intero profilo. Una lavorazione esegue il taglio di una sola catena: creare una lavorazione per ciascuna scanalatura di un layer. Una linea d'asse può essere retta o curva (linee e archi tangenti, vedere Slot più avanti). Una catena chiusa viene sempre letta come contorno di una scanalatura, mai come linea d'asse. La contornatura a filo, esterna al gruppo di fresatura, supporta una sola catena chiusa selezionata, soggetta ai relativi controlli del filo e del grezzo. Un profilo non ha una sommità né un fondo del modello: usare riferimenti di altezza relativi al grezzo oppure fissi. Le lavorazioni 3+2 inclinate sui profili vengono rifiutate.

Per lo [smusso 2D](#2d-chamfer), una catena disegnata non autorizza a smussare un pezzo da conservare. Il controllo delle sovrapposizioni sull'intera selezione usa le regioni campionate, con il margine per le curve e per la griglia descritto più avanti. Non è un test di intersezione esatto delle curve originali. Vengono rifiutate anche le catene identiche e le catene annidate che condividono un bordo. Questi controlli si applicano prima della generazione, con qualsiasi offset della punta e lato del materiale, compreso Auto. Restano ammesse le regioni campionate separate, quelle rigorosamente annidate, quelle che si toccano lungo un bordo e quelle che si toccano in un punto, fatti salvi i controlli su lato, utensile e spazio per l'offset descritti più avanti. Curve analiticamente annidate, più vicine tra loro del rispettivo errore di campionamento, possono avere bordi campionati che si incrociano ed essere rifiutate. Anche minimi effetti di aliasing della griglia possono trasformare un contatto reale in un rifiuto per bordi coincidenti; questo non garantisce che ogni contatto reale o ogni curva annidata venga generato.

## Sovrametallo sul fondo

In **Heights** di **Face**, **Contornatura 2D** o **Tasca 2D**, impostare **Sovrametallo sul fondo** per regolare l'ultimo livello di taglio. Un valore positivo lascia materiale sopra **Bottom Z** o **Cut Z**. Un valore negativo esegue il taglio sotto tale altezza, dove i controlli su pezzo, grezzo e dispositivo portapezzo lo consentono. Il valore zero mantiene i consueti livelli di taglio. **Stock to leave** continua a impostare il sovrametallo radiale sulla parete. CamCraft rifiuta un ultimo livello pari o superiore a **Top Z** della lavorazione. Per un sovrametallo **Face** diverso da zero, attivare **Stage down to Cut Z** e impostare **Top Z** e **Stepdown**. **Top Z** fornisce a CamCraft un limite esplicito per l'ultimo taglio. Per una lavorazione **Face** su un solo piano senza **Top Z**, lasciare **Sovrametallo sul fondo** a zero.

I progetti meno recenti e le ricette di taglio senza un valore **Sovrametallo sul fondo** salvato vengono caricati con zero. Una libreria che contiene un qualsiasi sovrametallo sul fondo diverso da zero usa la versione 2 delle ricette di taglio. Un CamCraft meno recente rifiuta l'intera libreria finché una qualsiasi ricetta in essa contenuta ha un sovrametallo diverso da zero. Una libreria con soli sovrametalli pari a zero usa la versione 1.

## Fresatura a spianare

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vista dall'alto di passate di spianatura parallele sulla sommità del grezzo.](../../../operation-paths.svg#Face)

**Scopo:** asportare il grezzo sopra il pezzo, di solito come prima lavorazione. Una nuova fresatura a spianare esegue il taglio a passi, dalla sommità del grezzo fino alla sommità del pezzo. Il punto di partenza e il punto di uscita sono **Automatic**. Nel gruppo **Geometry** aperto, **Pick start** o **Pick exit** e un clic sul pezzo o sul grezzo scrivono il punto; il generatore lo aggancia a un vertice della faccia. **Type X Y** parte dal vertice automatico. Sceglierla al posto di una tasca quando l'area da svuotare è l'intera sommità del grezzo, non una regione interna al pezzo.

**Selezioni:** non ne serve nessuna. Per impostazione predefinita spiana l'intero contorno del grezzo; le selezioni la limitano a un'area più piccola.

Quando si seleziona una faccia, la legenda delle altezze nella finestra grafica mostra una riga **Picked face** sotto **Cut**: l'altezza della faccia e il grezzo sopra di essa. La riga non modifica alcuna altezza. Se la selezione non fornisce un piano, la riga ne indica il motivo e cosa selezionare invece. Per esempio, un "open body" (corpo aperto) ha un foro nella sua mesh: riparare la mesh oppure selezionare una faccia di un corpo chiuso. In una vista stretta la riga usa due righe di testo, oppure mostra solo l'altezza o la causa.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Z di taglio | sommità del modello + 0 (sommità del grezzo + 0 quando non è caricato alcun pezzo) |
| Altezze | Discesa a livelli fino alla Z di taglio (Z superiore, profondità di passata) | attiva: Z superiore vuota (dalla sommità del grezzo), profondità di passata 0.5 mm |
| Altezze | Sovrametallo sul fondo | 0 |
| Passate | Incremento laterale (spaziatura in Y) | 3 |
| Passate | Fori | Scavalca sollevando (oppure prosegui con taglio a vuoto, scavalca le isole; prosegui il taglio dritto) |
| Passate | La passata inizia da | Auto, non usato: le righe vanno da bordo a bordo, quindi non esiste un ordine dall'interno o dall'esterno |

In **Passes**, attivare **Arc turns at row ends** per arrotondare le inversioni tra le righe di spianatura. Con **Arc radius = half the row spacing**, l'inversione è un semicerchio dove lo spazio lo permette. Per impostare un **Arc radius** più piccolo, disattivare quella casella di controllo. Dove c'è spazio, CamCraft unisce due archi di un quarto di cerchio con un movimento rettilineo all'esterno dell'area di spianatura.

**Do not touch** si trova in **Geometry > Boundary > Boundaries**. Scegliere **Pick protected**, selezionare facce del modello o catene di spigoli, quindi scegliere **Done** e **Apply**. **Clearance** aggiunge spazio intorno all'intero complesso utensile (taglienti, gambo e portautensile). Le righe di spianatura si fermano prima degli elementi protetti quando ogni livello conserva spazio sicuro; il materiale in quella zona resta non spianato. Quando un elemento protetto blocca uno o più livelli di spianatura inferiori, per cui la fresatura a spianare si fermerebbe sopra **Cut Z**, CamCraft rifiuta la lavorazione con un messaggio che ne riporta il nome (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) invece di fermarsi prima con una semplice nota. Quando nessun livello ha spazio sicuro per la spianatura, CamCraft rifiuta con `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Gli elementi protetti restano evidenziati mentre la lavorazione è selezionata.

**L'incremento laterale massimo.** Una fresatura a spianare rifiuta un incremento laterale più largo di quanto il suo utensile asporti in una riga: tra due righe rimarrebbe una nervatura. Una fresa a candela asporta una larghezza pari al suo diametro. Una fresa torica asporta una larghezza pari alla sua parte piana, cioè il diametro meno due volte il raggio di arrotondamento sugli spigoli: una fresa torica da 10 mm con un raggio di arrotondamento sugli spigoli di 1 mm ammette al massimo 8 mm. Una fresa a spianare a inserti asporta una larghezza pari al suo diametro di taglio in punta (DC) meno due raggi di punta, non il diametro maggiore alla sommità del suo taglio: una fresa a 45 gradi con DC 50 e un raggio di punta di 0.8 mm ammette al massimo 48.4 mm. Una nuova fresatura a spianare parte da 3 mm per ogni utensile, quindi impostare un incremento laterale più piccolo per una fresa a candela da 2 mm. Una fresatura a spianare che richiede una sola riga non considera l'incremento laterale.

**Ciò che la parte piana non raggiunge.** Una fresa torica o una fresa con un angolo di registrazione lascia materiale sopra Cut Z dove la sua parte piana non arriva: lungo una parete, lungo i bordi di una faccia più larga della parte piana che richiede una sola riga, e accanto a un foro attraversato senza sollevare l'utensile. La lavorazione risulta allora incompleta, e la sua nota ne indica le dimensioni: la larghezza di una fascia, l'altezza e la larghezza di una cresta in un angolo, oppure l'area accanto ai fori. Una fresa a candela piana non lascia creste di questo tipo.

**Rifiuti comuni:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (l'incremento laterale lascia fasce che l'utensile non può raggiungere); "staged facing needs a positive stepdown" (la spianatura a livelli richiede una profondità di passata positiva); "Top Z (first cut level) is below Cut Z" (la Z superiore, primo livello di taglio, è sotto la Z di taglio); "clearance plane not above the first cut level" (il piano di sicurezza non è sopra il primo livello di taglio); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (impossibile eseguire la fresatura a spianare fino alla Z di taglio restando distanti dagli elementi protetti).

<a id="2d-contour"></a>

## Contornatura 2D

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vista dall'alto di un profilo in offset seguito intorno a una parete.](../../../operation-paths.svg#Contour)

**Scopo:** una parete, interna o esterna, seguita a una serie di livelli: profili, risalti e fori. Sceglierla al posto di una tasca quando occorre tagliare solo la parete.

**Selezioni:** facce o catene chiuse di spigoli per la parete; una catena aperta può essere aggiunta come contorno di limitazione aperto.

**La pagina della contornatura.** La contornatura 2D ha una pagina a una sola colonna, senza schede. Una fascia di stato in alto riporta una sola indicazione di stato: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** o **Blocked**. Sotto, sei gruppi richiudibili contengono le impostazioni: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** e **Accuracy and output**. Un gruppo richiuso mostra un riepilogo dei suoi valori su una sola riga e un gruppo con un problema mostra un simbolo di avviso. Ogni riga di altezza (**Clearance**, **Retract**, **Top**, **Bottom**) mostra sotto di sé il proprio risultato come Z nello spostamento origine del piazzamento; dove non si può indicare una Z dello spostamento origine (un sistema di coordinate pezzo ruotato, ribaltato o con il pezzo nel mandrino), mostra la Z globale e ne indica il motivo. **Generate**, **Apply** e **Close** si trovano a piè di pagina; **Rename**, **Clear toolpath**, **Discard edits** e **Delete operation** si trovano nel suo menu delle altre opzioni.

**Finish in this operation** (gruppo Passes) esegue il taglio di una sequenza di finitura dopo la passata di sgrossatura. Se è disattivata, la lavorazione non ha alcun dato di finitura. Se è attivata, parte da un **Finish allowance** (`A`) di 0.25 mm (il materiale radiale presente al di sopra di **Stock to leave** `S` che le passate di finitura asportano), **Finishing passes** (`N`) pari a 1 (da 1 a 64) e **Spring passes** pari a 0 (da 0 a 4).

- **Fasce radiali:** la fascia di sgrossatura esegue il taglio a `S + A`, ogni passata di finitura `i` (`1..=N`) taglia a `S + A * ((N - i) / N)` in modo che l'ultima passata di finitura arrivi a `S`, e ogni passata ripetuta senza incremento (spring pass) ripete quella traiettoria finale sulla parete a `S`. Il valore finale di **Stock to leave** (`S`) rimane sulla parete e sul fondo. Per esempio, `S = 0` mm, `A = 0.30` mm, `N = 2` e `1` passata ripetuta senza incremento danno per le fasce i sovrametalli `0.30, 0.15, 0, 0` mm: la fascia di sgrossatura lascia `0.30` mm, la passata di finitura 1 lascia `0.15` mm, la passata di finitura 2 taglia fino a `0` mm (`S`) e la passata ripetuta senza incremento ripete quella traiettoria sulla parete a `0` mm. Con `S = 0.10` mm e gli stessi `A`, `N` e passata ripetuta senza incremento, il valore di ogni fascia aumenta di `0.10` mm (`0.40, 0.25, 0.10, 0.10`) e rimangono `0.10` mm di sovrametallo; il sovrametallo di finitura `A` è il materiale compreso tra la fascia di sgrossatura e `S`, non il sovrametallo finale.
- **Avanzamento di finitura:** **Override finish feed** (gruppo Tool), quando è attivato, copia il valore corrente di **Feed** in **Finish feed** e poi lo mantiene indipendente dalle successive modifiche di **Feed**; disattivandolo, le passate di finitura e le passate ripetute senza incremento (spring pass) ereditano di nuovo **Feed**. L'override rimane nella lavorazione mentre la sequenza è disattivata.
- **Avvicinamenti e uscite, ritiri e rifiuti:** ogni fascia riutilizza le impostazioni di avvicinamento e uscita della lavorazione e, tra una fascia radiale e l'altra, l'utensile si ritira al piano di sicurezza. Si applicano le limitazioni esistenti della compensazione del raggio fresa (G41/G42) e, se per una fascia successiva non è possibile un taglio pulito, la lavorazione viene rifiutata con un messaggio che ne indica il nome.
- **Quando usare una lavorazione separata:** usare lavorazioni di sgrossatura e di finitura separate quando la finitura richiede un utensile o una strategia di inserimento differente, e usare una passata di finitura **Tasca 2D** separata per la svuotatura delle tasche invece di ripetere una traiettoria di svuotatura. Apply invia i valori tramite la stessa modifica annullabile di MCP, e un valore non valido viene rifiutato con un messaggio che lo nomina.

Per un profilo DXF posizionato, ogni catena di schizzo aperta ha una scelta **Centerline**, **Left** o **Right** sotto **Per-chain overrides**. Left e Right mettono il centro utensile a una distanza dalla catena pari a un raggio fresa più **Stock to leave**. La prima primitiva, nell'ordine di importazione, appartenente alla catena ne definisce la direzione. Le entità dirette precedono gli INSERT espansi; gli elementi propri di un blocco precedono gli INSERT nidificati. La specchiatura viene applicata prima di questa scelta. Primitive con direzioni miste non hanno un'unica direzione di disegno, quindi controllare gli estremi riportati e l'anteprima. Left e Right usano quella direzione dopo **Reverse**; cambiando l'impostazione di concordanza (climb) della lavorazione cambia la direzione di taglio, non il lato fisico scelto. Centerline mantiene la traiettoria esistente sulla catena. Una scelta Left/Right esplicita ha la precedenza sull'impostazione Side della lavorazione per quella catena. Le catene di schizzo chiuse mantengono le scelte Auto, Inside e Outside.

Selezionando di nuovo la geometria o cambiando la sorgente si rimuovono le scelte Left/Right ereditate per le catene non più selezionate; Undo ripristina insieme la sorgente e le relative scelte. Le vecchie righe Inside/Outside o Reverse inattive non hanno effetto. Una riga Left/Right fornita esplicitamente deve indicare una catena aperta selezionata; altrimenti viene rifiutata con un messaggio che la nomina, anche dopo l'apertura di un progetto. Se il profilo selezionato non può essere letto, CamCraft conserva le relative scelte e segnala l'errore di lettura invece di cancellarle senza avvisare.

MCP usa la stessa impostazione in `set_operation_geometry`: una selezione `sketch_chain` può contenere `"side":"left"` o `"side":"right"`, con `"reverse":true` facoltativo. Omettere `side`, o assegnare `null`, per una linea d'asse aperta. Per una catena di schizzo aperta, `list_features` restituisce `drawn_start` e `drawn_end` in coordinate mondo. Scegliere Left/Right guardando da `drawn_start` verso `drawn_end`, quindi applicare Reverse. Entrambi i campi sono null per una catena chiusa. I campi precedenti `start` e `end` mantengono il loro ordine canonico per i client esistenti e per la corsa sulla linea d'asse non impostata, che rimane invariata; non identificano la direzione di disegno. Inside/Outside su una catena aperta e Left/Right su una catena chiusa vengono rifiutati con un messaggio che indica il nome della catena. Queste scelte per catena non modificano i comandi del lato materiale in **Boundaries** e non si applicano alla lavorazione di smusso 2D Chamfer.

Una catena di schizzo con lato impostato che tocca se stessa, ripassa su se stessa o ha un offset ripiegato viene rifiutata con un messaggio che indica il nome della catena. La sua traiettoria principale, la penetrazione, gli avvicinamenti e le uscite e le relative estensioni devono, alla profondità di taglio, mantenersi distanti dalle pareti chiuse selezionate e dalle pareti aperte con lato impostato di almeno il raggio fresa più **Stock to leave**. La tolleranza di sfioramento è il minore tra 0.01 mm e la metà di tale offset; un contatto effettivo viene comunque rifiutato. Un avvicinamento o un'uscita che attraversa un altro tratto di quella parete viene rifiutato anche nei lavori con il solo grezzo. Anche le traiettorie delle catene chiuse vengono controllate rispetto alle pareti aperte con lato impostato, compresa l'altezza della loro sommità nella sorgente quando viene riportata nel taglio. Un rifiuto nomina la parete e la catena in lavorazione, oppure indica che si tratta di un gruppo quando più anelli chiusi vengono tagliati in una sola passata. Le linee d'asse aperte non impostate non sono pareti e mantengono il movimento richiesto, ma anche i loro tagli finali devono rimanere distanti da una parete con lato impostato nella stessa lavorazione. Usare una lavorazione separata sulla linea d'asse per un attraversamento intenzionale. Senza catene aperte con lato impostato, il comportamento esistente rimane invariato. Anche le linee d'asse non impostate conservano i messaggi di rifiuto esistenti. Per quella traiettoria vengono rifiutati anche i ponticelli e le selezioni dei punti di inizio/uscita sulla sorgente. I controlli esistenti della compensazione nel controllo numerico/usura per le catene aperte si applicano ancora; avvicinamenti e uscite, livelli di profondità, inserimenti e collegamenti mantengono il comportamento esistente. Controllare l'anteprima e la traiettoria generata prima di eseguire la post-elaborazione.

Questi controlli aggiuntivi delle pareti usano approssimazioni a corde, non la distanza esatta dalle curve. Gli archi CL richiedono una freccia della corda di 0.001 mm; i campioni delle catene DXF richiedono 0.0001-0.0005 mm, in funzione della tolleranza della lavorazione. Ogni campionatore limita un arco a 1024 segmenti. Quando questi errori richiesti sono rispettati, la distanza di sicurezza effettiva può essere inferiore di circa 0.0015 mm rispetto al risultato campionato, oltre alla tolleranza di sfioramento. Su un arco molto grande i limiti del campionatore possono rendere le corde meno precise. Il controllo richiede allora una distanza di sicurezza maggiore, quindi questo limite vale ancora. Un arco di inserimento verticale (XZ o YZ) può essere rifiutato appena sopra il materiale, entro il doppio del proprio errore di corda. Se le corde di una catena aperta con lato impostato sono troppo imprecise per controllarne la traiettoria, la catena viene rifiutata con un messaggio che la nomina. Dividere quella curva in archi più corti. Una catena chiusa non viene rifiutata solo per questo, ma soltanto quando un taglio con lato impostato le si avvicina.

La modifica della geometria importata, dei layer o dell'ordine di disegno in un disegno sorgente rende non aggiornata una lavorazione con una catena Left/Right. Ciò include le catene non selezionate e le modifiche che conservano tutti gli ID delle catene. Generarla di nuovo.

Con **Do not touch**, l'anteprima mostra ancora la traiettoria nominale. Legge gli elementi protetti per corrispondere alla decisione della generazione; Generate controlla la traiettoria di taglio che rimane dopo che le aree protette l'hanno ritagliata. In un piazzamento con origine pezzo inclinata, l'anteprima può mostrare una traiettoria che Generate rifiuta.

| Gruppo | Impostazione | Predefinito |
|---|---|---|
| Geometria | Lato | Auto (Inside, Outside); Auto può diventare Inside in base agli anelli selezionati, e lo segnala |
| Altezze | Ritiro (tra le passate) | sommità del grezzo + 10 |
| Altezze | Profondità di passata | 5 |
| Altezze | Sovrametallo sul fondo | 0 |
| Passate | Sovrametallo | 0 |
| Passate | Numero / larghezza / altezza dei ponticelli | 0 / 5 / 1 |
| Avvicinamento / Allontanamento | Avvicinamento/uscita | Lineare, lunghezza 8 (Nessuno, Arco, Tangenziale, Perpendicolare) |
| Avvicinamento / Allontanamento | Inserimento | Penetrazione, raggio dell'elica 1 |
| Precisione e output | Tolleranza | 0.01 |

Un ponticello non deve essere più alto del taglio. Con i ponticelli attivati, un'altezza del ponticello superiore alla profondità di taglio (Top Z meno Bottom Z) viene rifiutata con un messaggio che la nomina, per esempio "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", in modo che il salto sopra un ponticello non possa mai salire oltre il piano di sicurezza.

**Posizioni dei ponticelli.** Per impostazione predefinita i ponticelli sono distribuiti uniformemente lungo ogni anello chiuso. Per mettere ogni ponticello dove serve al lavoro, indicarne la posizione come punto X/Y del modello: su MCP, `edit_operation` con `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (il conteggio deve essere uguale al numero delle posizioni); il file di progetto le conserva in `picks.tabs`, e un file di questo tipo viene salvato come versione 104, in modo che un CamCraft precedente lo rifiuti invece di distribuire i ponticelli uniformemente. Per ora la pagina Contour mostra solo il numero di ponticelli. Ogni posizione appartiene all'anello chiuso più vicino - selezionare sulla parete o accanto a essa, entro un diametro utensile e mezzo più il sovrametallo dalla traiettoria della fresa - e lì viene centrato un ponticello. Ogni anello che riceverebbe ponticelli con il conteggio - ogni anello tagliato sotto la sommità del ponticello e, in una contornatura dell'intero modello, gli anelli di ogni fascia di profondità - richiede almeno una posizione: un anello senza posizioni potrebbe lasciare che il taglio liberi il suo pezzo, quindi la contornatura viene rifiutata e la posizione indicata dal rifiuto segna quell'anello. Solo un anello in cui nessun ponticello trova posto rimane intero sotto la sommità del ponticello, come avviene con il conteggio dei ponticelli. Un rifiuto indica un ponticello con il suo numero nell'elenco. Il ponticello segue la stessa regola di un ponticello ottenuto con il conteggio: sotto la sua sommità rimane non tagliata la sua larghezza più il diametro utensile, un tratto più ampio dove uno spigolo o un avvicinamento o un'uscita lo richiede per mantenere la larghezza, e il ponticello non viene mai spostato. Una posizione che la regola non può rispettare viene rifiutata con un messaggio che la nomina e non viene tagliato nulla: fuori da tutti gli anelli, due ponticelli che si sovrappongono o si fondono in uno, un ponticello più lungo del suo anello, un anello non tagliato sotto la sommità del ponticello, un ponticello intaccato da un altro taglio. Per ora un punto di inizio insieme a posizioni indicate, una contornatura inclinata (3+2), una sorgente schizzo DXF, tratti aperti ed elementi **Do not touch** rifiutano le posizioni indicate; la loro selezione nella vista grafica e un elenco nella pagina Contour arriveranno nella prossima fase di sviluppo.

**Side Auto su un anello selezionato** legge il pezzo al livello proprio dell'anello. Guarda appena sotto il limite superiore e appena sopra il limite inferiore dell'intervallo di altezze delle selezioni e determina quale lato contiene materiale. Il bordo di un foro cieco viene quindi tagliato dall'interno, anche se il fondo del foro, visto dall'alto, riempie il profilo del pezzo. Se i due livelli non concordano, o se c'è materiale su entrambi i lati, Auto rifiuta con un messaggio che indica il nome: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". In tal caso impostare Side manualmente. Se a nessun livello c'è materiale, né da un lato né dall'altro (un pezzo in lastra), decide il profilo del pezzo.

Anche un anello selezionato il cui lato scelto si trova dentro il pezzo a ogni livello viene rifiutato, invece di eseguire solo un taglio a vuoto sul piano superiore. Per esempio, Outside sulla parete di un foro: il messaggio indica l'anello, il limite superiore del pezzo e il rimedio: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Una contornatura sull'intero modello resta invariata. Dove una contornatura sull'intero modello lascia del grezzo in piedi tra le passate di due profili, una nota indica il punto e l'altezza ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Il percorso dell'utensile è lo stesso; rimuovere quel grezzo con una tasca, oppure verificare che la parete possa reggere.

Un tratto aperto selezionato su un pezzo taglia sul suo lato libero dal materiale, spostato del raggio utensile più il sovrametallo. Per un tratto selezionato invece sul grezzo, **Side** sceglie lo spostamento: Inside va verso il grezzo e Outside si allontana da esso. Auto si allontana dal pezzo; richiede un pezzo il cui lato sia determinabile senza ambiguità a ogni livello. Un lato ambiguo viene rifiutato. Controllare la traiettoria generata prima di eseguire il post. CamCraft rifiuta un tratto aperto il cui lato libero dal materiale cambia o il cui spostamento taglia il pezzo da conservare. Un tratto con il pezzo come sorgente, senza materiale del pezzo accanto, mantiene il percorso sulla linea centrale e le note della traiettoria lo segnalano.

In **Passes**, attivare **Arc turns at corners** per arrotondare gli angoli che girano verso il vuoto. Gli angoli che girano verso il pezzo restano vivi e le note della traiettoria li identificano. **Arc radius = tool radius** è l'impostazione automatica. Deselezionarla per inserire un valore di **Arc radius**.

Un inserimento **Ramp** interno scende lungo il raccordo di avvicinamento e l'anello con l'angolo di inserimento. Un angolo di inserimento non impostato significa 3 gradi, indipendentemente dall'angolo di collegamento. Se lo spazio per quella rampa è insufficiente, la traiettoria segnala la sostituzione e usa l'avanzamento di penetrazione. Leggere le note sull'inserimento generate.

Anche in una contornatura esterna **Ramp** scende lungo l'avvicinamento e l'anello su ogni livello. **Helix** usa la stessa rampa, non un'orbita a elica; una nota della traiettoria spiega la sostituzione una sola volta. L'impostazione predefinita **Plunge** resta invariata. Dove al livello ci sono ponticelli, oppure l'avvicinamento e l'anello sono troppo corti per l'angolo di rampa, la traiettoria usa invece una penetrazione radente all'avvicinamento e ne indica il motivo. Controllare queste note e la discesa generata. Questo non garantisce una rampa tra tutti gli anelli alla stessa profondità.

Un inserimento **Arc** in una contornatura esterna scende accanto alla parete, su un arco che termina nella direzione del primo taglio. Il rapido si arresta alla **Plunge height** sopra la superficie superiore del grezzo (2 mm per impostazione predefinita), come per gli altri inserimenti. L'utensile scende poi fino all'inizio dell'arco con l'avanzamento di penetrazione. L'intero arco viene percorso con l'avanzamento di taglio, compresa la sua prima parte ripida. Per rendere l'arco più lento, impostare **Entry feeds > Ramp / helix / arc feed**.

Una rampa su un avvicinamento curvo o ad arco resta nella zona a vuoto dell'avvicinamento quando il dislivello vi può essere contenuto, e corre sull'anello solo quando l'avvicinamento è vuoto o troppo corto. I tratti ad arco della rampa vengono scritti come archi elicoidali alla tolleranza della lavorazione, non come molte corde rettilinee corte; l'angolo di rampa è rispettato in entrambi i casi. Questo sostituisce la rampa precedente che proseguiva fino alla parete.

Con la compensazione nel controllo numerico o dell'usura (**In control (G41/G42)** o **Wear (G41/G42)** in **Accuracy and output > Cutter compensation > Compensation**), gli inserimenti Ramp ed elica Helix (**Entry > Type**) o le transizioni tra livelli (**Linking > Level to level**) vengono rifiutati con un messaggio che ne indica il nome (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Poiché la rampa scende lungo l'avvicinamento e l'anello prima che G41/G42 si attivi, il registro del raggio fresa o dell'usura del controllo numerico non si applica a quella discesa, che potrebbe tagliare la parete finita. Usare un inserimento e una transizione **Plunge** o **Arc**, oppure passare alla compensazione **In computer**; non rimuovere il controllo sulla compensazione per ottenere una traiettoria.

**Compensazione nel controllo numerico e dell'usura su un contorno aperto.** **In control** e **Wear** funzionano anche su un contorno aperto il cui lato materiale è noto: una catena di schizzo impostata su Left o Right, una limitazione aperta con contenimento Inside o Outside, e un tratto aperto di spigoli selezionato su un pezzo con materiale accanto. Una linea centrale aperta non ha una parete rispetto a cui spostarsi e continua a essere rifiutata con un messaggio che ne indica il nome: una catena di schizzo non impostata, una limitazione aperta sulla propria linea centrale (contenimento On) o un tratto senza materiale del pezzo accanto. Per questi casi scegliere **In computer**. G41/G42 si attiva in entrata e G40 la annulla in uscita, quindi i raccordi richiedono spazio: un raccordo Perpendicular o Linear lungo almeno quanto il raggio utensile, oppure, con un raccordo Arc o Tangential, un'estensione **Before lead-in** e **After lead-out** (**Lead in / Lead out > Extensions**) di almeno un raggio utensile ciascuna. Un raccordo Linear si estende nel vuoto oltre le estremità aperte, quindi una scanalatura aperta stretta consente comunque di entrare e uscire su corsie parallele. Ponticelli, raccordi d'angolo, **Overlap past the start**, collegamenti a utensile abbassato, inserimenti Ramp ed elica Helix e piazzamenti inclinati (3+2) continuano a essere rifiutati con la compensazione nel controllo numerico o dell'usura, così come un ritaglio dovuto a **Do not touch** e un angolo interno o un arco troppo stretto per la fresa in modalità controllo numerico.

<div class="guide-pair">

![percorso dell'utensile di contornatura 2D senza avvicinamento, con penetrazione direttamente sull'angolo del pezzo da lavorare](../../../images/guide/op-2d-lead-before.png) *Prima: con Lead impostato su None si ha una penetrazione direttamente sul contorno.*

![percorso dell'utensile di contornatura 2D con avvicinamento ad arco di sei millimetri che curva tangenzialmente nella parete](../../../images/guide/op-2d-lead-after.png) *Dopo: l'avvicinamento ad arco entra tangenzialmente dal grezzo libero.*

</div>

**Rifiuti comuni:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (il foro è più stretto dell'utensile: impostare Side su Outside o scegliere un utensile più piccolo); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (impossibile eseguire il taglio nel varco in (x, y): è più stretto del diametro ... dell'utensile); "a Contour's open boundary must be an open chain" (il profilo aperto di una contornatura deve essere una catena aperta); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (questa compensazione non si applica a un'entrata o a una transizione di livello a rampa o elicoidale).

La contornatura 2D accetta facce e spigoli **Do not touch** (gruppo Geometry, **Boundaries**). L'intero utensile ne resta a distanza nei tagli, nei raccordi, nei collegamenti e nelle penetrazioni. Un taglio che non può restarne a distanza viene rifiutato con un messaggio che ne indica il nome.

**Sequenza di finitura.** Con **Finish in this operation** attivo (gruppo Passes), la contornatura esegue una sequenza di finitura sugli anelli chiusi selezionati, sui tratti aperti selezionati e sulle sorgenti da intero modello e da grezzo. La fascia di sgrossatura taglia lasciando il sovrametallo più il valore di **Finish allowance**. Le passate di finitura riducono poi in parti uguali il materiale lasciato fino al sovrametallo, e ogni passata ripetuta senza incremento (spring pass) taglia al sovrametallo. Il fondo resta al sovrametallo in ogni fascia. La fascia di sgrossatura taglia con **Feed**; le fasce di finitura e quelle senza incremento tagliano con **Finish feed**, oppure con Feed quando non è impostato alcun valore sostitutivo, e gli avanzamenti dei raccordi seguono l'avanzamento della rispettiva fascia. Ogni fascia viene pianificata da capo con propri raccordi e livelli di profondità, e tra una fascia e l'altra l'utensile sale al piano di sicurezza. Una fascia radiale viene tagliata completamente, con tutti i suoi anelli, tratti e livelli di profondità, prima che inizi la successiva. Una fascia che non può essere tagliata fa rifiutare la lavorazione con un messaggio che ne indica il nome, con la fascia e la sua distanza dalla parete, per esempio `rough band 1 of 2 at 6.0000 mm from the wall`.

Un elenco di selezione può contenere anelli chiusi insieme a tratti aperti. Ogni fascia radiale taglia quindi prima i suoi anelli e poi i suoi tratti, e l'utensile sale al piano di sicurezza tra i due. Ponticelli, elementi **Do not touch**, compensazione Control o Wear, un'inclinazione 3+2 e una sorgente da schizzo DXF, se usati in combinazione con la sequenza, vengono rifiutati con un messaggio che ne indica il nome, e non vengono tagliati come passata singola.

**Punto iniziale su un tratto aperto.** Un punto iniziale selezionato su un tratto aperto del pezzo o del grezzo viene preso all'estremità del tratto in cui inizia il taglio. Il punto è un punto del tratto, non del percorso dell'utensile. Una selezione sull'altra estremità, lungo il tratto o su un inizio che potrebbe appartenere a due estremità viene rifiutata con un messaggio che ne indica il nome, e il rifiuto indica l'estremità da selezionare.

**I pezzi illeggibili vengono rifiutati.** Una contornatura non segnala più un taglio, né "the part is solid below it" (il pezzo sottostante è pieno), quando una sezione in profondità del pezzo non può essere letta. Le traiettorie sull'intero modello, sul pezzo, con elementi da evitare e su selezioni vengono rifiutate con un messaggio che dichiara che la sezione non può essere letta (per esempio un guscio aperto o non manifold). Un profilo esterno che, una volta normalizzato, si riduce a nulla non viene più considerato libero. Riparare o reimportare il modello, quindi generare di nuovo.

**Utensili senza taglio al centro.** Un utensile che non taglia al centro scende in un avvicinamento, o da un livello all'altro, solo dove l'intero suo disco è libero dal grezzo dichiarato del piazzamento. CamCraft lo verifica rispetto a un inviluppo conservativo del grezzo, maggiorato dell'errore della mesh del grezzo (una barra tonda include la vera circonferenza tra le corde della mesh). Senza un grezzo dichiarato, o dove il disco si sovrappone all'inviluppo, la discesa viene rifiutata con un messaggio che la nomina, e lo stesso vale per un grezzo la cui fedeltà della mesh è sconosciuta.

**Altezza di inizio avanzamento.** Il gruppo **Feed start** nella scheda Avvicinamento / Allontanamento, dove una penetrazione passa dal rapido all'avanzamento, è letto solo da Contornatura 2D e Tasca 2D. Qualsiasi altro tipo di lavorazione rifiuta un'altezza specificata, con un messaggio che la nomina (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** resta accettato in ogni tipo. Un progetto salvato da una versione precedente con un'altezza specificata in un altro tipo si apre con l'altezza letta come Auto e con una nota di caricamento che nomina la lavorazione.

## Tasca 2D

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vista dall'alto delle passate che svuotano l'interno di una tasca.](../../../operation-paths.svg#Pocket)

**Scopo:** svuotare l'interno di un'area chiusa fino a un fondo, lasciando in piedi le isole. **Detect pockets / slots** nella pagina Model trova le tasche e ne crea una per riga.

**Selezioni:** una faccia di fondo o una catena chiusa di spigoli; una catena aperta viene rifiutata per una limitazione di inclusione o di esclusione.

Su un profilo DXF, selezionare catene chiuse o un layer del profilo. Una catena all'interno di un'altra catena selezionata dello stesso profilo è un'isola. Le catene di profili diversi non formano mai isole l'una nell'altra. Un anello selezionato di un profilo che circonda un'isola di un altro profilo svuota anche quell'isola. Le catene aperte e le catene parzialmente sovrapposte vengono rifiutate, con un messaggio che le nomina, quando vengono selezionate. Una tasca su catene DXF non ammette inclinazione. Rimuovere l'inclinazione. Impostare le altezze a partire dal grezzo, perché un profilo DXF non ha altezze di modello. 2D Adaptive e 2D Offset accettano le stesse selezioni.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Passate | Strategia | Auto (Zigzag, Waterline, Offset rings); Auto usa Waterline per un contorno circolare, altrimenti Zigzag |
| Passate | Passo laterale | 3 |
| Passate | Sovrametallo | 0 |
| Passate | Carico ottimale (% di D) | circa 14.6 (usato da Offset rings) |
| Passate | La passata inizia da | Auto (Inside, Outside); usato da Waterline e Offset rings |
| Altezze | Profondità di passata | 5 |
| Altezze | Sovrametallo sul fondo | 0 |
| Avvicinamento / Allontanamento | Inserimento | Elica, raggio 1 (Penetrazione, Rampa, Arco) |

**Un passo troppo piccolo per il post.** La spaziatura delle passate (l'incremento laterale, o il passo dato da **Optimal load**) deve essere di almeno 0.001 mm, il passo più piccolo che una coordinata emessa dal post può rappresentare. Un passo più piccolo produrrebbe movimenti che si arrotondano alla stessa parola, perciò viene rifiutato, con un messaggio che lo nomina, prima che venga costruita qualsiasi geometria ("stepover ... mm is below the 0.001 mm posting lattice", oppure "optimal-load step ...").

**Rampa senza angolo di rampa.** Un inserimento **Ramp** senza angolo di rampa impostato scende a 3 gradi lungo il primo taglio, mai più ripido. Dove tale rampa non ci sta, la sostituisce un'elica e la nota sulla traiettoria la nomina. Dove non ci sta nemmeno un'elica, la lavorazione viene rifiutata con un messaggio che la nomina ("entry refused: no ramp at the default ramp angle and no helix fits"); provare un raggio dell'elica più piccolo o un altro inserimento. L'inserimento non esegue mai una penetrazione nel grezzo pieno al posto della rampa.

![Lavorazione di tasca 2D selezionata, con il pannello dei parametri Passes e il percorso dell'utensile per una tasca a più livelli nella finestra di visualizzazione](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Percorso dell'utensile a zigzag per tasca 2D con un incremento laterale ampio di quattro virgola cinque millimetri, che lascia una spaziatura grossolana tra le passate](../../../images/guide/op-2d-stepover-before.png) *Prima: un incremento laterale maggiore (4.5 mm) distanzia di più le passate.*

![Percorso dell'utensile a zigzag per tasca 2D con un incremento laterale fine di uno virgola otto millimetri, che riempie il fondo di passate fitte](../../../images/guide/op-2d-stepover-after.png) *Dopo: un incremento laterale minore (1.8 mm) addensa le passate sul fondo.*

</div>

<div class="guide-pair">

![Percorso dell'utensile waterline per tasca 2D con inserimento a penetrazione verticale diretta nel fondo della tasca](../../../images/guide/op-2d-entry-before.png) *Prima: l'inserimento a penetrazione scende diritto lungo Z.*

![Percorso dell'utensile waterline per tasca 2D con inserimento a spirale elicoidale che scende gradualmente in rampa a ogni profondità della tasca](../../../images/guide/op-2d-entry-after.png) *Dopo: l'inserimento a elica scende a spirale lungo il raggio programmato.*

</div>

**Pass starts at** (scheda Passes) stabilisce dove inizia ogni livello di anelli. È la stessa opzione di 2D Offset:

- **Auto** taglia gli anelli dal centro dell'area verso l'esterno. Quando l'area ha un'isola e il suo bordo esterno si trova al di fuori del grezzo su tutto il perimetro, Auto inizia dal bordo esterno, come fa **Outside**. In questo modo un taglio passante non libera la striscia di grezzo tra l'isola e il bordo del grezzo.
- **Outside** inizia dal bordo esterno dell'area e procede verso l'interno. Con un contenimento Outside, il bordo esterno è il bordo del grezzo.
- **Inside** inizia dalla parete dell'isola o del pezzo e procede verso l'esterno.

Solo le strategie ad anelli (Waterline, Offset rings) hanno un ordine degli anelli. Nelle passate ad anelli attorno a un pezzo, un collegamento tra anelli che non può restare in profondità sale al piano **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** sale fino all'altezza di sicurezza, mentre **Retract plane** o **Keep down** sale fino al piano di ritiro, e il piano è indicato nella nota raggruppata sui sollevamenti. Selezionando **Helix**, **Ramp** o **Plunge** con **Inside** o **Outside** su Waterline o Offset rings, tale inserimento viene mantenuto e viene emesso un solo avviso consultivo (`entry_not_recommended`) che consiglia **Arc**. Le file a zigzag e la lavorazione di ripresa mantengono il proprio ordine e i collegamenti precedenti. Quando si imposta Inside o Outside su di esse, le note sulla traiettoria dicono che l'opzione non è utilizzata.

**Do not touch** si applica anche a Tasca 2D, compresa la lavorazione di ripresa. In **Geometry > Boundary > Boundaries**, scegliere **Pick protected** e selezionare facce del modello o catene di spigoli. Scegliere **Done**, impostare **Clearance** e scegliere **Apply**. La zona di esclusione protegge i taglienti, il gambo e il portautensile nei tagli, negli inserimenti, nei collegamenti senza sollevamento, nei collegamenti in rapido e nel sollevamento finale all'altezza di sicurezza. La distanza di sicurezza aggiunge un distacco a **Stock to leave**. Un taglio senza spazio sicuro viene rifiutato con un messaggio che lo nomina; controllare il materiale rimanente attorno agli elementi protetti. Lo strumento MCP `set_operation_do_not_touch` imposta la stessa protezione.

Uno scarico d'angolo pianificato che nessuna passata può raggiungere non è un taglio completato. Le note della lavorazione identificano l'angolo del contorno di limitazione: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Ogni angolo mancato è nominato una sola volta, anche se riguarda più livelli. Il materiale rimane in quell'angolo. Controllare la traiettoria e modificare secondo necessità la scelta dell'utensile, del contorno di limitazione o dello scarico; rigenerare e verificare prima di eseguire il post.

**Entry positions (pre-drilled)** (scheda Avvicinamento / Allontanamento): il testo che compare passando il puntatore sull'interruttore dice che l'utensile esegue una penetrazione diritta in un foro preforato da una lavorazione di foratura precedente di questo piazzamento quando il foro lascia passare l'utensile fino a quel livello; gli altri livelli mantengono il metodo di inserimento indicato sopra.

**Avviso in fase di modifica sull'idoneità dell'utensile:** quando l'utensile di una Tasca 2D non ha alcuna posizione all'interno della regione esatta che Generate taglierà (dopo aver sottratto il raggio utensile e **Stock to leave**), CamCraft avvisa già in fase di modifica, senza attendere un rifiuto in generazione. Lo stesso avviso compare nella scheda **Geometry** della lavorazione nell'app e come campo `warning` di primo livello nelle risposte MCP di `add_operation`, `edit_operation`, `set_tool` e `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). La modifica riesce comunque e resta annullabile. Non viene emesso alcun avviso quando l'utensile ci sta (per esempio con il contenimento **Outside**, che taglia arrivando da fuori del materiale), quando è attiva la lavorazione di ripresa, o quando la regione del generatore non può essere costruita in fase di modifica (come nel caso di un sistema 3+2 inclinato, di un sistema di coordinate pezzo ruotato o di un contorno di schizzo), così una tasca valida non riceve mai un avviso basato su una stima approssimativa.

**Rifiuti comuni:** "pocket is narrower than the tool" (la tasca è più stretta dell'utensile; per una fascia attorno a un pezzo con sorgente dal grezzo, il rifiuto nomina la fascia di grezzo, il diametro utensile, il sovrametallo per parete e, su una fascia rettangolare, la larghezza laterale minima, e suggerisce un utensile più piccolo, un margine di grezzo più ampio o una Contornatura 2D); "stepover leaves bands the tool cannot reach" (l'incremento laterale lascia fasce che l'utensile non può raggiungere); una selezione che "projects to a line from above and bounds no area" (vista dall'alto, si proietta in una linea e non delimita alcuna area).

Tasca, 2D Adaptive e 2D Offset possono anche usare due spigoli aperti del pezzo come pareti di una fascia. Il contorno del grezzo ne chiude le estremità. Le due pareti devono essere in piano alla stessa altezza e correre l'una accanto all'altra senza incrociarsi. **Extend past** prolunga le estremità aperte della fascia lungo le pareti, senza allargarla. Con estensione nulla, il centro dell'utensile si ferma un raggio all'interno del bordo del grezzo; un'estensione di almeno un raggio oltrepassa quel bordo. Le selezioni miste aperte e chiuse, le fasce ambigue e il contenimento utensile On o Outside vengono rifiutati.

Una scanalatura cieca a U può usare la sua faccia di fondo o tutti e tre gli spigoli del bordo. Le due pareti laterali e l'estremità chiusa definiscono la scanalatura; il contorno del grezzo ne chiude l'imboccatura aperta. **Extend past** apre tale imboccatura oltre il bordo del grezzo. Una parete mancante, pareti di altezza diversa o un'imboccatura ambigua vengono rifiutate.

**Arc turns at corners and links** arrotonda gli angoli delle lavorazioni della famiglia delle tasche. Il valore facoltativo **Arc radius**, se non specificato, è pari al raggio dell'utensile. Un raggio specificato deve essere almeno 0.01 mm e non superiore al raggio dell'utensile. Le note sulla traiettoria segnalano il materiale lasciato negli angoli dall'arrotondamento. Il metodo trocoidale di Adaptive rifiuta questa opzione perché i suoi anelli forniscono già il moto ad arco.

**Rest machining** in **Passes** consente a un utensile più piccolo di tagliare ciò che la sgrossatura precedente ha lasciato. Attivare l'opzione, scegliere **Rest stock from > Previous operations**, poi **Apply**. CamCraft legge il grezzo lasciato dalle lavorazioni precedenti di questo piazzamento a ogni profondità di taglio; nasconde le quote inserite dell'utensile precedente. **Rest allowance** amplia l'area residua in modo che si sovrapponga al taglio precedente. Per esempio, sgrossare una tasca con una fresa da 12 mm, poi inserire dopo di essa una lavorazione Pocket da 6 mm per asportare il materiale rimasto negli angoli. Generare il programma nell'ordine. Se le lavorazioni precedenti non hanno asportato nulla a quelle profondità, viene tagliata l'intera tasca; se non rimane nulla, la generazione segnala "no rest material" (nessun materiale residuo).

La ripresa del materiale residuo supporta Waterline, Offset rings e Zigzag; Auto usa Waterline. La vecchia strategia Pocket Adaptive viene rifiutata. I percorsi dell'utensile precedenti mancanti o non aggiornati vengono rifiutati con un messaggio che li nomina: "generate the program in order" (generare il programma nell'ordine) oppure "regenerate the program in order" (rigenerare il programma nell'ordine). Anche una lavorazione precedente soppressa con un taglio registrato causa un rifiuto; annullare la soppressione oppure scegliere **Entered tool**, che si basa sulle quote digitate invece di leggere i tagli precedenti. La ripresa da lavorazioni precedenti viene rifiutata su una Pocket inclinata; annullare l'inclinazione o usare Entered tool. L'inserimento da preforo e la ripresa non possono essere combinati; disattivare una delle due opzioni.

**Un foro che attraversa il fondo non è un'isola.** Un foro che si apre attraverso il fondo selezionato di una tasca viene ricoperto dal taglio, non lasciato in piedi come isola: una lamatura sopra un foro passante viene lavorata a tasca con un utensile che entra nella lamatura, e una scanalatura con fori che ne attraversano il fondo non presenta nervature residue attraverso di essa. **Detect pockets / slots** (e lo strumento MCP `detect_pockets`) contano come isole solo gli anelli interni con materiale che sporge sopra il fondo, ed elencano gli altri come `holes`.

**Una tasca aperta viene tagliata oltre il suo bordo aperto.** Una 2D Pocket su un fondo selezionato oltrepassa ogni bordo aperto oltre il quale non c'è materiale del pezzo: il centro dell'utensile supera il bordo di metà del raggio dell'utensile, quindi la fresa lo supera di un raggio e mezzo e non lascia pellicola lungo il bordo né materiale negli angoli in cui una parete lo incontra. **Stock to leave** si applica solo alle pareti, non al bordo aperto. Una tasca chiusa rimane invariata, così come un'area disegnata manualmente con **Boundaries**. Un intaglio aperto poco più largo dell'utensile viene tagliato; un intaglio più stretto dell'utensile viene rifiutato con un messaggio che lo nomina (lo stesso vale per un fondo aperto selezionato con un angolo interno vivo inferiore a circa 84 gradi). 3D Pocket applica la stessa regola alle facce selezionate.

<a id="pre-drilled-entry"></a>

### Inserimento da preforo

Con **Entry positions (pre-drilled)** attivo, 2D Pocket, 2D Adaptive, 3D Pocket e Slot eseguono la penetrazione verticale in un foro realizzato da una lavorazione Drill che le precede nello stesso piazzamento (inserimento da preforo). Qualsiasi altro tipo di lavorazione rifiuta l'opzione con un messaggio che la nomina. Il foro viene usato solo quando è verificato:

- il foro eseguito è almeno pari al diametro dell'utensile più 0.1 mm su ogni lato;
- il grezzo lasciato dal programma che precede è libero sotto il disco dell'utensile, fino al livello in cui avviene l'ingresso;
- il cono della punta da trapano conta solo dove è più largo del disco.

Un foro non verificato non viene mai considerato spazio vuoto. Dove nessun foro è verificato (nessuna lavorazione Drill precedente, una punta da trapano troppo stretta, un foro che si ferma sopra il livello, un utensile che non taglia al centro, un orientamento 3+2), resta valido il metodo Entry (inserimento) scelto, e una nota sulla traiettoria ne spiega il motivo.

- **2D Pocket:** viene usato il foro verificato da cui il taglio può partire; ogni livello esegue la penetrazione al suo interno.
- **Slot:** il percorso lungo la scanalatura viene diviso nel suo punto più vicino al foro: la coda viene tagliata in avanti, poi la testa viene tagliata in senso inverso dopo un nuovo inserimento nel foro. Una scanalatura a fondo tondo (un **Floor radius** maggiore di 0) non legge ancora i fori e lo segnala con un messaggio che la nomina.
- **2D Adaptive:** il piano Spiral si sviluppa a partire dal foro, usando il disco dell'utensile come proprio alesaggio iniziale, e ogni livello esegue la penetrazione nel foro senza elica e senza rampa. Occorre un foro verificato come libero fino all'ultimo livello di taglio, con il centro almeno 0.05 mm all'interno dell'area percorribile dal centro fresa, un utensile che taglia al centro e **Pass starts at** su Auto. La ripresa del materiale residuo, il metodo trocoidale e gli elementi **Do not touch** non leggono ancora i fori, e ciascuno lo segnala in una nota.
- **3D Pocket:** nella normale successione di livelli, ogni livello esegue la penetrazione in un foro che è aperto fino al piano del livello, il cui centro si trova all'interno dell'area percorribile dal centro fresa del livello, e dal quale una corda interna a tale area raggiunge il piano di passate senza incrociare una passata prevista. **Pass starts at** su Inside o Outside, e i livelli serviti da un piano HSM, mantengono il proprio inserimento.

**Un punto di inserimento digitato (2D Pocket).** Un foro non realizzato da alcuna lavorazione Drill può essere dichiarato manualmente, tramite `edit_operation` di MCP con `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` e `hole_exists`). Il punto viene accettato solo con la scelta esplicita `hole_exists: true`, che dichiara che il foro esiste davvero, e solo su una 2D Pocket con l'inserimento da preforo attivo. Senza tale scelta, su un altro tipo di lavorazione o con un numero non utilizzabile, viene rifiutato con un messaggio che lo nomina. Alla generazione, il punto viene rifiutato con l'indicazione dei numeri quando il diametro è inferiore al diametro dell'utensile più 0.1 mm su ogni lato, quando il suo centro si trova fuori dalla regione tagliata dalla tasca, quando `bottom_z` è al di sopra del taglio più profondo, quando la tasca è orientata in 3+2 o quando la sua colonna di penetrazione entra in una zona di esclusione **Do not touch**. Un punto che supera i controlli si aggiunge ai fori delle lavorazioni Drill precedenti; la traiettoria ha una nota che nomina il punto e dice che esso si basa sulla scelta dell'utente, perché nessuna lavorazione lo verifica. La modifica del punto rende la traiettoria non aggiornata.

## 2D Adaptive

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vista dall'alto di passate ad anello in una tasca con un piccolo impegno radiale.](../../../operation-paths.svg#Adaptive2D)

**For:** sgrossatura di una tasca con un carico laterale costante sull'utensile, che può così lavorare più in profondità e più velocemente di quanto consenta un incremento laterale fisso. Sceglierla al posto di Pocket per materiali duri o sgrossature profonde; è il meccanismo di Pocket con la spaziatura determinata dal carico.

**Picks:** come per Pocket. Su un profilo DXF, valgono le selezioni e i rifiuti di 2D Pocket.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Passate | Carico ottimale (% di D) | circa 14.6 |
| Passate | Sovrametallo | 0 |
| Altezze | Profondità di passata | 5 |
| Avvicinamento / Allontanamento | Inserimento | Helix (elica), raggio 1 |

Adaptive e Offset rings distanziano le passate in base a **Optimal load** x il diametro dell'utensile, non in base a un incremento laterale. Una chiamata MCP o di script che specifica `stepover` per 2D Adaptive, o per una Pocket 2D o 3D su Adaptive o Offset rings, viene rifiutata con un messaggio che nomina il parametro: impostare `optimal_load` (incremento laterale / diametro dell'utensile, al massimo 0.5) e omettere `stepover`. Un incremento laterale memorizzato da una chiamata precedente non viene rifiutato.

Un inserimento a elica viene mantenuto abbastanza poco inclinato da far sì che il primo giro successivo resti entro il limite di carico del pianificatore. Un passo più ripido viene contenuto a tale limite, e il percorso dell'utensile lo segnala ("adaptive: helix pitch held at ... mm"). Quando il limite richiede più giri di quanti un'elica possa generare nel post, la tasca viene rifiutata con un messaggio che la nomina; usare un inserimento a rampa o a penetrazione, oppure un livello più profondo.

Le passate di pulizia trocoidali di 2D e 3D Adaptive vengono controllate rispetto al limite di impegno. Se una passata di pulizia supera il limite, la passata si riduce da sola e il percorso dell'utensile mostra un avviso informativo con un proprio nome.

Con **Entry positions (pre-drilled)** attivo, il piano Spiral può iniziare da un foro verificato, eseguito da una precedente lavorazione Drill del piazzamento (inserimento da preforo); vedere [Inserimento da preforo](#pre-drilled-entry).

**Method** sceglie Spiral o Trochoidal (trocoidale). Trochoidal segue le corsie mediane della tasca, compresi i rami paralleli attorno alle isole, poi ripulisce gli angoli. Con **Method = Trochoidal** compaiono questi comandi aggiuntivi:

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Passate | Impegno massimo | 90 gradi; il passo in avanti si riduce per rispettare questo limite |
| Passate | Larghezza degli anelli | Tutto lo spazio disponibile; facoltativamente, limitare la fascia percorsa dai centri degli anelli |
| Passate | Ritorno | Auto: un microsollevamento di 0.3 mm se l'altezza di sicurezza lo consente, altrimenti Retract (ritiro) |
| Passate | Altezza del microsollevamento | 0.3 mm quando è selezionato Microlift |
| Avanzamenti | Avanzamento di ritorno | Avanzamento di taglio; facoltativamente, specificare un altro avanzamento |

L'impegno massimo deve essere maggiore di 0 e non superiore a 180 gradi. Una larghezza degli anelli specificata deve essere positiva; il canale disponibile ne limita la larghezza effettiva. Un microsollevamento che sale al di sopra dell'altezza di sicurezza viene rifiutato. Scegliere Retract (ritiro) quando il ritorno deve salire più in alto. Questi comandi non si applicano a Spiral.

**Pass starts at** (scheda Passes) imposta il punto in cui inizia ogni livello. È la stessa opzione presente in 2D Offset:

- **Auto** è il piano di taglio che 2D Adaptive ha sempre eseguito.
- **Outside** inizia dal bordo esterno dell'area e procede verso l'interno. Dove l'area si estende oltre il bordo del grezzo con spazio per un inserimento nel vuoto, la strategia adattiva taglia la fascia dal vuoto verso l'interno e termina sulla parete del pezzo. Dove questo non avviene (per esempio un contenimento Outside che si ferma dove l'utensile tocca il grezzo, o una tasca chiusa), gli anelli Offset tagliano l'area dal bordo esterno verso l'interno, e le note della lavorazione lo indicano.
- **Inside** inizia al centro di una tasca senza isole e si allarga fino alla sua parete (la strategia adattiva). Un'area che contiene isole o un pezzo viene tagliata con anelli Offset a partire dalla parete dell'isola o del pezzo verso l'esterno, e le note lo indicano.

Il metodo trocoidale non ha un ordine degli anelli: rifiuta Inside e Outside.

**Do not touch** (scheda Geometry, **Boundaries**): come in 2D Offset, con entrambi i metodi. 2D Adaptive pianifica un'unica area per tutti i livelli, quindi la sua zona di esclusione copre ogni livello dal fondo fino all'altezza di sicurezza. Accanto a un elemento protetto più basso della sommità del taglio, lascia più materiale rispetto a 2D Offset, che applica l'esclusione livello per livello.

**Rifiuti comuni:** come per la lavorazione Tasca. Con **Method = Trochoidal**, un **Pass starts at** diverso da Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vista dall'alto di passate concentriche in offset all'interno di una tasca.](../../../operation-paths.svg#Offset2D)

**A cosa serve:** la sgrossatura di una tasca ad anelli concentrici, dal contorno di limitazione verso l'interno, con un incremento laterale fisso. Sceglierlo al posto di Adaptive quando si desidera uno schema a offset regolare anziché un carico costante.

**Selezioni:** come per la lavorazione Tasca. **Impostazioni:** incremento laterale 3, profondità di passata 5, sovrametallo 0, inserimento a elica con raggio 1.

Su un profilo DXF, 2D Offset accetta le stesse selezioni di 2D Pocket.

**Problema noto nella versione 0.26.0:** **Inside** e **Outside** in 2D Offset possono produrre tagli lineari in rampa e sollevamenti al posto degli anelli in piano previsti. Controllare queste traiettorie prima di eseguire il post; usare **Auto** se il problema riguarda la lavorazione in corso. Questa nota di rilascio vale finché non viene distribuita una build con le correzioni.

**Pass starts at** (scheda Passes) imposta dove inizia ogni livello:

- **Auto** taglia gli anelli di una tasca chiusa dal centro dell'area verso l'esterno. È l'ordine con cui 2D Offset ha sempre tagliato. Attorno a un pezzo, **Auto** seleziona Inside o Outside (vedere sotto).
- **Outside** inizia dal bordo esterno dell'area e procede verso l'interno. Ogni anello è più interno di un incremento laterale rispetto all'anello precedente. La parete del pezzo viene per ultima. Con un contenimento Outside, il bordo esterno è il bordo del grezzo: ogni livello inizia fuori dal grezzo e termina sulla parete del pezzo. Usarlo per evitare scanalature a tutta larghezza nel grezzo.
- **Inside** inizia dalla parete del pezzo o dell'isola e procede verso l'esterno. Ogni anello segue le pareti, e il bordo esterno viene per ultimo.
- Dove gli anelli di offset di due lobi si uniscono, gli anelli non eseguono più una passata di taglio a tutta larghezza nel punto di unione.
- Alcuni tagli impegnano ancora l'intera larghezza dell'utensile. Il percorso dell'utensile mostra allora un avviso **Pass start** che indica il caso:
  - **Outside** su una tasca chiusa: il primo anello corre lungo la parete della tasca.
  - **Inside** su un contenimento Outside: il primo anello corre lungo la parete del pezzo.
  - **Inside** attorno a un'isola: il primo anello corre lungo la parete dell'isola.
  - Un punto più stretto dell'utensile più un incremento laterale, oppure una zona di grezzo che il bordo di partenza non raggiunge.
- Il materiale all'interno di un foro (l'alesaggio di un risalto cavo, il grezzo all'interno di un pezzo a forma di anello) viene lavorato a partire dal proprio bordo. Con **Inside** non c'è un foro da cui partire, quindi viene tagliato dal centro verso l'esterno, come lo taglia **Auto**, e una nota lo indica.
- Se gli anelli che partono dal lato iniziale lasciassero del materiale non asportato, quell'area viene invece tagliata nell'ordine **Auto**, e un avviso **Pass start** indica quanta area gli anelli avrebbero lasciato.

Dove l'area gira attorno a un pezzo (un contenimento Outside), Auto, Inside e Outside tagliano gli stessi anelli. Gli anelli sono offset del pezzo, limitati all'area che il centro dell'utensile può raggiungere. Dove gli anelli provenienti da due lati del pezzo si uniscono, anelli di riempimento con un passo più piccolo tagliano la fascia compresa tra di essi. La scelta cambia solo il lato di partenza e l'ordine degli anelli:

- **Inside** taglia per prima la parete del pezzo e procede verso l'esterno.
- **Outside** taglia gli stessi anelli nell'ordine opposto. Il bordo esterno è il primo e la parete del pezzo è l'ultima. Nessun anello si ferma sulla parete del pezzo.
- **Auto** seleziona Outside quando il grezzo è noto e il bordo esterno dell'area è nel vuoto su tutto il suo contorno. In ogni altro caso seleziona Inside.

Ogni taglio a tutta larghezza dell'utensile è indicato sulla traiettoria. Leggere queste note prima di eseguire il post.

**Start** e **Exit** (gruppo Entry and exit) impostano dove ogni livello entra ed esce. Fare clic su **Type X Y** e digitare X e Y del modello, oppure fare clic su **Pick start** o **Pick exit** e poi sul viewport.

- Il primo anello di ogni livello inizia nel suo punto più vicino al punto di partenza. Lì scende una penetrazione, un'elica o una rampa. Un inserimento Arc scende nel vuoto fuori dal grezzo, e il suo arco raggiunge l'anello in quel punto. **Pass starts at** seleziona quale anello è il primo.
- L'ultimo anello di ogni livello prosegue fino al suo punto più vicino al punto di uscita, e lì l'utensile si solleva.
- Un punto può distare dal proprio anello fino a 1.5 diametri dell'utensile. Un punto più lontano, o un inserimento per cui lì non c'è spazio, viene rifiutato con un messaggio che lo nomina. Il punto non viene spostato.
- Un 2D Offset inclinato (3+2) non accetta questi punti.

**Approach distance** (scheda **Lead in / Lead out**, gruppo **Approach**) si applica quando **Pass starts at** è **Inside** o **Outside**. È la distanza all'esterno del bordo del grezzo alla quale l'utensile scende alla profondità di taglio, nel vuoto, prima di avanzare verso il primo taglio. Il valore predefinito è 2 mm, ed è ammesso il valore zero. La riga è nascosta per Auto. 2D Pocket e 2D Adaptive hanno la stessa riga. Una modifica corrisponde a un solo passo di annullamento, e il file di progetto conserva il valore. Gli agenti lo impostano come `links.approach.approach_distance` con `edit_operation` o `add_operation`. Un valore negativo viene rifiutato con un messaggio che lo nomina: "the approach distance outside the stock must be zero or a positive length in mm".

**Collegamenti degli anelli nel piano e sollevamenti indicati per nome:** per le passate Waterline e ad anelli Offset attorno a un pezzo (in 2D Offset, 2D Pocket e nel ripiego ad anelli di 2D Adaptive) con **Pass starts at** impostato su **Inside**, **Outside** o **Auto**, gli anelli restano in profondità e si collegano nel piano di taglio. Con **Inside** e **Outside**, dove il bordo del grezzo si trova vicino a una parete curva del pezzo, CamCraft legge la parete del pezzo come un'unica parete (usando una tolleranza sul contorno di 10 um che copre le differenze di linearizzazione degli archi su entrambi i lati) invece di separarne piccoli tratti; questo evita di sollevare l'utensile e attraversare il pezzo verso piccoli tratti e di eseguire lì una penetrazione nel materiale. CamCraft verifica con certezza o una corda rettilinea in avanzamento, che passa nel vuoto o attraverso materiale già tagliato, oppure un percorso lungo il bordo dell'area entro **Max stay-down distance** che non taglia a tutta larghezza dell'utensile. L'utensile si solleva solo quando non è possibile dimostrare la validità di alcun collegamento nel piano, seguendo **Lead in / Lead out > Linking > Between passes**: si solleva all'altezza di sicurezza quando **Between passes** è **Clearance plane**, oppure al piano di ritiro quando **Between passes** è **Retract plane** o **Keep down**. I sollevamenti sono raggruppati per motivo e per piano. Ogni gruppo aggiunge una nota che indica il piano (`the tool lifted to the clearance height` o `the tool lifted to the retract plane`), il numero di sollevamenti, la posizione del primo sollevamento e il motivo (uscita dall'area libera, urto contro un dispositivo portapezzo Do not touch, attraversamento di un taglio pianificato, taglio a tutta larghezza dell'utensile in grezzo non ancora lavorato, superamento della massima distanza di permanenza in profondità, oppure nessuna area certificata). Le tasche chiuse, le file Zigzag e le spirali Adaptive mantengono i collegamenti precedenti.

**Inserimento ad arco in aria:** nelle passate ad anello attorno a un pezzo con **Pass starts at** impostato su **Inside** o **Outside** (o **Auto** una volta risolto), scegliendo **Entry > Type = Arc** si ottiene un inserimento **Arc** che esegue la penetrazione in aria, fuori dal materiale, all'esterno del box del grezzo di una distanza pari al raggio dell'utensile più **Approach distance**, scende in avanzamento fino alla profondità di taglio e si porta nel piano di taglio sul primo anello con un arco G17 tangente. Il valore predefinito di **Arc radius** è il diametro dell'utensile (`Auto`) e quello di **Arc sweep** è 90 degrees (`Auto`, fino a 90 degrees); se il raggio nominale non ci sta, CamCraft prova fino a quattro dimezzamenti successivi e aggiunge una nota quando usa un raggio più piccolo. Il raggio nominale e questi quattro raggi più piccoli danno al massimo cinque tentativi. Quando nessun inserimento in aria ci sta su **Outside** con **Arc**, la generazione viene rifiutata con un messaggio esplicito (`entry refused: no air room for an Outside entry...`) invece di ripiegare su un'elica o una rampa; in un reinserimento su materiale dopo un sollevamento, prova prima un attacco in aria, poi la penetrazione sul fondo già tagliato a quella profondità, e rifiuta con un messaggio esplicito se nessuna delle due soluzioni ci sta. Lo spazio in aria è quello all'esterno dell'intera sagoma del grezzo vista lungo l'asse dell'utensile, quindi conta anche una flangia sottile di un grezzo da modello: 2D Offset, e una 2D Adaptive che ripiega sui propri anelli, non scendono mai attraverso di essa. Dove nessun attacco dall'aria raggiunge il pezzo oltre la flangia, il livello viene rifiutato con un messaggio esplicito ("no air room for an Outside entry" (nessuno spazio in aria per un inserimento Outside)). Una flangia su un solo lato più larga del corpo viene rifiutata per **Outside**, e anche una 2D Offset su **Auto** vicino a una flangia di questo tipo viene rifiutata, senza ripiegare su Inside. Su **Inside** con **Arc**, quando nessun inserimento in aria ci sta, CamCraft usa un sostituto Helix o Ramp, indicandolo per nome (avviso informativo `entry_stand_in`), oppure rifiuta con un messaggio esplicito se nessuno dei due ci sta.

**Avviso di penetrazione sostitutiva:** nella lavorazione di tasca 2D Pocket e nelle altre serie di livelli piani, quando a un livello l'inserimento selezionato (un'elica, una rampa o un arco) non ci sta, lo sostituisce una penetrazione assiale all'avanzamento di penetrazione. La lavorazione riporta allora un avviso informativo (`stand_in_dive` tramite MCP) che conta i livelli e nomina il primo movimento; le note sul percorso dell'utensile indicano dove avviene ogni penetrazione. Prima lo indicavano solo le note. Il post non viene bloccato, perché il taglio è comunque verificato. Usare un raggio dell'elica, un angolo di rampa o un raggio dell'arco più piccolo, oppure un'area più larga, in modo che l'inserimento selezionato ci stia, e un utensile in grado di tagliare in penetrazione se si mantiene il sostituto.

**Passaggio automatico ad Arc in 2D Offset:** se si cambia **Pass starts at** da **Auto** a **Inside** o **Outside** mentre **Entry > Type** è ancora il valore predefinito **Helix**, **Entry** passa automaticamente ad **Arc** quando si sceglie **Apply** o **Generate** (un solo passo di annullamento ripristina sia **Auto** sia **Helix**). Lo stesso passaggio si applica ai comandi MCP `add_operation` e `edit_operation` quando `"entry"` è omesso. CamCraft mantiene l'inserimento scelto quando `"entry"` è impostato esplicitamente nella stessa chiamata MCP, quando si applica una ricetta di taglio, quando era già stato scelto **Plunge** o **Ramp**, quando si torna su **Auto** oppure quando si seleziona di nuovo **Helix** dopo il passaggio a **Inside** o **Outside**.

**Inserimento Helix, Ramp o Plunge esplicito:** tutti e quattro i tipi di inserimento (**Plunge**, **Ramp**, **Helix** e **Arc**) restano selezionabili in **Lead in / Lead out > Entry > Type**. Quando **Pass starts at** è **Inside** o **Outside** e si mantiene **Helix**, **Ramp** o **Plunge**, CamCraft esegue l'inserimento selezionato così come è stato scelto (non c'è alcun ripiego automatico su una rampa senza uscita), mostra il consiglio di usare Arc direttamente sotto **Type** nella pagina **Lead in / Lead out** di **2D Offset** ed emette alla generazione un avviso informativo non bloccante (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Il post non viene bloccato per questo avviso informativo una volta che il taglio è verificato.

**Do not touch** (scheda Geometry, **Boundaries**): selezionare facce o catene di spigoli da proteggere da ogni taglio, penetrazione, rampa, elica, spostamento keep-down e collegamento in rapido, considerando l'intero complesso dell'utensile (taglienti, gambo e portautensile). **Clearance** (distanza di sicurezza) imposta un distacco 3D supplementare in aggiunta a **Stock to leave**. Le facce e gli spigoli protetti restano evidenziati nella finestra di visualizzazione mentre la lavorazione è selezionata.

**Modifica incompatibile del formato file:** le lavorazioni protette richiedono la versione 73 del formato di progetto. Una build meno recente che supporta solo la versione 72 o precedenti rifiuta il file più recente. Non può aprirlo ignorando la protezione. I progetti meno recenti vengono caricati senza selezioni protette. Conservare una copia precedente se è necessario tornare a una build meno recente.

**Rifiuti comuni:** come per la tasca (Pocket); la selezione di un elemento già presente nella selezione di lavorazione dell'operazione o nella limitazione di inclusione (Include boundary); oppure il caso in cui non resti spazio di taglio sicuro attorno a un elemento protetto.

## Scanalatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/slots (scanalature)](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vista dall'alto di passate rettilinee tra le estremità della scanalatura.](../../../operation-paths.svg#Slot)

**Per:** una scanalatura rettilinea di larghezza data tra due punti. La scanalatura viene digitata oppure inizializzata da una geometria di scanalatura adatta selezionata; **Detect pockets / slots** può crearne una lungo la linea d'asse di una scanalatura riconosciuta.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometria | Larghezza scanalatura | 4 |
| Geometria | Estensione oltre A / Estensione oltre B | 0 / 0 |
| Geometria | Raggio del fondo | 0 (fondo piatto) |
| Passate | Incremento laterale / Sovrametallo | 3 / 0 |
| Passate | La passata inizia da | Auto (fisso) |
| Altezze | Profondità di passata | 5 |
| Avvicinamento / Allontanamento | Inserimento | Penetrazione, raggio dell'elica 1 |

La lavorazione di scanalatura (Slot) esegue un taglio con una passata continua a ogni profondità. Segue la linea d'asse quando la larghezza di taglio è uguale al diametro dell'utensile. Un taglio più largo collega le file e termina con un giro lungo le pareti.

**Linea d'asse curva da un profilo DXF.** Selezionare una catena aperta di linee e archi tangenti. Le estremità della scanalatura vengono inizializzate dalle estremità della catena e la larghezza digitata resta invariata. La scanalatura (Slot) e la scanalatura trocoidale (Trochoidal slot) seguono la catena, e l'area lavorata è il canale che la larghezza descrive lungo di essa. Vengono rifiutati con un messaggio esplicito: uno spigolo vivo nella catena ("the picked centerline has a sharp corner" (la linea d'asse selezionata ha uno spigolo vivo)), un arco con raggio inferiore a metà della larghezza della scanalatura ("the picked centerline bends at a radius of ..." (la linea d'asse selezionata curva con un raggio di ...)) e una scanalatura più stretta dell'utensile. Su una linea d'asse curva non sono ancora disponibili le estensioni alle estremità, il fondo arrotondato, le selezioni di inizio o di uscita, l'inserimento preforato e gli archi di inversione alle estremità delle file. In una curva, la scanalatura trocoidale può rifiutare anelli che riempiono l'intero canale ("the centre line turns too tightly for loops this wide" (la linea d'asse curva troppo stretta per anelli così larghi)): impostare una larghezza degli anelli leggermente inferiore a quella del canale.

In **Passes**, attivare **Arc turns at row ends** per arrotondare gli angoli dove si collegano le file della scanalatura. **Arc radius = tool radius** è l'impostazione automatica. Deselezionarla per immettere un valore di **Arc radius**. Una scanalatura a fila singola non ha inversioni da arrotondare. Sulle scanalature più larghe, leggere le note sulla traiettoria relative al materiale lasciato dall'arrotondamento.

Nella fresatura a spianare (Face), nella contornatura 2D Contour e nella scanalatura (Slot), gli archi di inversione sono disattivati per impostazione predefinita. Un raggio esplicito deve essere almeno 0.01 mm e al massimo pari al raggio dell'utensile.

I campi A e B si trovano in una propria sezione **Manual** nella scheda Geometry; la larghezza della scanalatura e le righe delle estensioni restano al di fuori di essa. Quando la scheda Geometry della lavorazione è aperta, senza nulla di selezionato e con Properties visibile, la finestra di visualizzazione segna A e B con delle croci e disegna la linea che li unisce. I segni seguono ogni modifica prima che si scelga Apply. Servono solo alla visualizzazione; la modifica confermata è la variazione di parametro annullabile.

**Controllo di larghezza e sovrametallo in fase di modifica:** la modifica di **Slot width**, **Stock to leave** o **Floor radius** controlla se l'utensile ci sta quando si conferma la modifica (nell'app con **Apply** e tramite MCP `edit_operation`) e lascia il documento invariato se l'utensile non può starci. Lo spazio disponibile è `width - 2 * stock_to_leave`; un taglio a tutta larghezza sulla linea d'asse in cui il diametro dell'utensile è uguale a tale spazio è consentito, e qualsiasi utensile più largo viene rifiutato con un messaggio esplicito (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, oppure `no tool fits - make the stock to leave smaller` quando `width - 2 * stock_to_leave <= 0`). La modifica di campi non correlati, come avanzamenti o altezze, in una scanalatura stretta esistente riesce comunque, così le lavorazioni meno recenti restano modificabili.

**Rifiuti comuni:** "slot is narrower than the tool" (la scanalatura è più stretta dell'utensile); "slot width must be positive" (la larghezza della scanalatura deve essere positiva); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (l'utensile è largo ... e la scanalatura è larga ...: scegliere un utensile di ... o meno).

**Floor radius** crea una scanalatura a fondo tondo (una scanalatura raggiata), tagliata con una fresa a candela sferica. Zero indica un fondo piatto. Bottom Z è il punto più basso del fondo arrotondato: la punta della sfera lo raggiunge sulla linea d'asse, e il centro della sfera si trova un raggio della sfera più in alto. Un raggio del fondo uguale al raggio della sfera dà una sola passata lungo la linea d'asse a ogni profondità. Un raggio del fondo maggiore dà file distanziate tra loro non più del valore di **Stepover**. Una fila si trova sempre sulla linea d'asse, e le file sui due lati sono speculari rispetto a essa. Ogni fila viene tagliata fino alla profondità in cui la sfera tocca il fondo, e tra una fila e l'altra l'utensile si solleva all'altezza di sicurezza. Un incremento laterale più piccolo lascia creste più basse sul fondo. **Stock to leave** rimane sulle pareti e sul fondo arrotondato, misurato perpendicolarmente al fondo.

Alle due estremità, ogni fila arriva a tutta profondità fino alla parete di estremità arrotondata. La sezione trasversale arrotondata continua quindi fino alla parete di estremità: l'estremità del fondo non è una forma di rivoluzione (sferica). Usare una lavorazione 3D se il pezzo richiede un'estremità sferica.

Rifiutati con un messaggio esplicito: una fresa a candela sferica su un fondo piatto (gli angoli del fondo restano non tagliati), una fresa a candela piatta o torica su un fondo arrotondato, un raggio del fondo minore del raggio della sfera, un raggio del fondo minore di metà della larghezza della scanalatura e una scanalatura troppo poco profonda per il suo fondo arrotondato.

Con **Entry positions (pre-drilled)** attivo, una lavorazione di scanalatura esegue la penetrazione in un foro che una lavorazione Drill (foratura) precedente nello stesso piazzamento dimostra aperto; altrimenti resta il metodo di inserimento richiesto e una nota ne spiega il motivo. Vedere [Inserimento preforato](#pre-drilled-entry).

**Extend past A** e **Extend past B** fanno proseguire la passata oltre ciascuna estremità, lungo la lunghezza della scanalatura. I valori devono essere finiti e non negativi. Le estensioni sono comunque sottoposte ai controlli del pezzo. Un'estensione nel materiale da conservare blocca la postprocessazione.

## Scanalatura trocoidale

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/slots (scanalature)](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Vista dall'alto di anelli sovrapposti che avanzano lungo una scanalatura.](../../../operation-paths.svg#TrochoidalSlot)

**Per:** una scanalatura più larga dell'utensile, svuotata con piccole passate ad anello che mantengono basso l'impegno dell'utensile. Sceglierla al posto della lavorazione di scanalatura semplice nei materiali duri o quando un taglio della scanalatura a tutta larghezza sovraccaricherebbe l'utensile.

**Geometria:** digitata come per la lavorazione di scanalatura.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Larghezza scanalatura | 16 |
| Geometria | Larghezza degli anelli | Tutto lo spazio disponibile (la larghezza meno l'utensile) |
| Altezze | Profondità di passata | 5 |
| Passate | Passo in avanti | 1 |
| Passate | Impegno massimo | 90 deg |
| Passate | Ritorno | Microlift, altezza 0.3 (o ritiro) |
| Passate | Raggio di raccordo | 1 |
| Passate | La passata inizia da | Auto (fisso) |
| Avanzamenti | Avanzamento di ritorno | 2 x l'avanzamento di taglio |

A ogni profondità, l'utensile apre un foro di inserimento ed esegue il taglio di anelli sovrapposti lungo la scanalatura. Il ritorno Microlift ripercorre l'arco appena tagliato a una Z leggermente più alta. Il taglio procede in questa sequenza, così che ogni anello parta da materiale liberato dal taglio precedente.

**Il passo in avanti più lungo.** Tra due anelli resta una piccola cresta sulla parete, e l'intervallo tra il foro di inserimento e il primo anello è ancora più largo: in un canale largo supera un raggio dell'utensile. La lavorazione rifiuta un passo in avanti le cui creste superano in altezza il 6.7 % del diametro dell'utensile (0.67 mm per un utensile da 10 mm) e indica il passo più lungo ammissibile. Un passo di un raggio dell'utensile va bene per un canale stretto; un canale largo richiede un passo più corto, e in un canale molto largo nessun passo in avanti è adatto: il messaggio di rifiuto indica un utensile più grande, oppure una lavorazione Pocket (tasca) o Adaptive. Il limite di impegno predefinito di 90 gradi accorcia un passo più lungo. Una nota indica la cresta quando conviene una contornatura di finitura.

**Rifiuti comuni:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (il canale è troppo stretto perché l'utensile possa eseguirvi gli anelli: eseguire il taglio come scanalatura semplice); "a loop width of ... leaves the channel" (la larghezza dell'anello esce dal canale); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (il passo in avanti lascia fasce che l'utensile non può raggiungere: la legge delle creste vale solo fino al passo massimo indicato per questo utensile e questo canale; in un canale molto largo nessun passo in avanti è valido: lo si taglia con un utensile più grande, oppure con una lavorazione di tasca Pocket o con una Adaptive); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (il microsollevamento porterebbe il ritorno in avanzamento sopra il piano di sicurezza: usare il ritorno con ritiro per saltare più in alto).

<a id="slot-undercut"></a>

## Scanalatura con sottosquadro

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Vista in sezione della fresa che scende all'esterno della parete, avanza lateralmente sotto la volta ed esce di nuovo.](../../../operation-paths.svg#SlotUndercut)

**Per:** la parte di una scanalatura che è più larga in basso che all'imboccatura: una scanalatura a T, una sede per linguetta, una coda di rondine, una scanalatura tonda in sottosquadro. La testa della fresa è più larga del suo collo, quindi non può scendere nella scanalatura dall'alto. Scende all'esterno della parete, entra lateralmente in avanzamento nella scanalatura in profondità, esegue lì tutte le passate di taglio, esce in avanzamento per la stessa via e solo allora si solleva.

**Utensile:** una fresa per scanalature a T, per sedi di linguetta, a coda di rondine o lollipop. Nella libreria utensili il diametro è quello della testa, la lunghezza del tagliente è l'altezza della testa, e il diametro e la lunghezza del gambo sono quelli del collo. L'angolo di punta di una fresa a coda di rondine è l'angolo tra la sua faccia inferiore e il suo fianco (60 per una coda di rondine di 60 gradi). La lunghezza del tagliente di una fresa lollipop arriva fino al punto in cui il collo si stacca dalla sfera.

**Geometria:** digitata. A e B sono le estremità della linea centrale della scanalatura. Con bombatura 0 la scanalatura è diritta; qualsiasi altro valore rende la linea centrale un arco da A a B (la tangente di un quarto del suo angolo, positiva in senso antiorario).

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Bombatura | 0 (diritta) |
| Geometria | Larghezza del sottosquadro | 20 |
| Geometria | Tratto di inserimento | 15 |
| Geometria | Larghezza della scanalatura per il collo | 0 (niente sopra il collo) |
| Altezze | Bottom Z | il fondo del sottosquadro (la punta della fresa) |
| Passate | Passo laterale | 3 |

La larghezza del sottosquadro è misurata nel punto più largo della fresa: il bordo di una fresa per scanalature a T o per sedi di linguetta, lo spigolo di punta di una fresa a coda di rondine, l'equatore di una fresa lollipop. La prima passata segue la linea centrale. Ogni coppia di passate successiva allarga il sottosquadro del passo laterale.

**L'incremento laterale più ampio.** La lavorazione Slot Undercut (scanalatura con sottosquadro) rifiuta un incremento laterale che lascia una striscia tra due passate. Una fresa per scanalature a T o per sedi di linguetta asporta sul fondo una fascia larga quanto la propria parte piana: il diametro della testa meno due raggi di arrotondamento sugli spigoli, perciò una fresa da 10 mm con un raggio di arrotondamento sugli spigoli di 1 mm accetta al massimo 8 mm. Una fresa a coda di rondine asporta una fascia larga quanto l'estremità stretta della propria testa: una fresa a coda di rondine da 20 mm e 60 gradi con una testa alta 5 mm accetta al massimo 14.226 mm. Una fresa lollipop accetta al massimo il diametro della propria sfera; la sfera lascia creste sul fondo, e una nota le segnala quando sono alte. Una scanalatura troppo stretta perché resti una striscia accetta qualsiasi incremento laterale.

Il tratto di inserimento è la distanza da A, all'indietro lungo la linea della scanalatura, fino al punto in cui la fresa scende e risale. Collocare quel punto all'esterno del grezzo, oppure in una tasca tagliata da una lavorazione precedente.

Eseguire prima il taglio della scanalatura per il collo, con una lavorazione di scanalatura, e indicarne la larghezza come larghezza della scanalatura per il collo. Una coda di rondine o una sede per linguetta aperta in alto non richiede alcuna scanalatura per il collo.

**Controlli che bloccano la postprocessazione:** un movimento in Z mentre c'è materiale nella testa della fresa o sopra di essa ("moves the undercut cutter in Z with material in or over its head", cioè muove in Z la fresa per sottosquadro con materiale nella testa o sopra di essa); il collo o il portautensile nel materiale sopra la testa ("shank/ holder ... collides with the uncut stock", cioè il gambo o il portautensile collide con il grezzo non tagliato), che è ciò che succede quando la scanalatura per il collo manca o è troppo stretta; la testa o il collo dentro il pezzo.

**Rifiuti comuni:** "entry slot ... mm is too narrow for the ... mm cutter neck" (la scanalatura di inserimento è troppo stretta per il collo della fresa); "undercut width ... mm is narrower than the ... mm cutter head" (la larghezza del sottosquadro è inferiore alla testa della fresa); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (l'incremento laterale lascia fasce che l'utensile non può raggiungere: è indicato il massimo per questo utensile); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (la scanalatura con sottosquadro esegue il taglio con una fresa per scanalature a T, per sedi di linguetta, a coda di rondine o lollipop).

**Simulazione:** la vista del grezzo asporta la forma reale della testa e del collo, quindi il sottosquadro è visibile sotto la sua volta. Il controllo del programma che viene eseguito prima della postprocessazione legge il grezzo dall'alto e lascia invariato il grezzo di un sottosquadro; il sottosquadro viene invece valutato dai controlli indicati sopra.

## Trace

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Vista dall'alto di una traiettoria sulla linea centrale che segue una catena selezionata.](../../../operation-paths.svg#Trace)

**Per:** far passare il centro dell'utensile esattamente lungo i bordi selezionati a una data profondità: scanalature, linee tracciate, tagli lungo una catena. Non viene applicato alcun offset utensile, quindi si può usare qualsiasi fresa o un utensile conico.

**Selezioni:** catene di bordi, aperte o chiuse. **Impostazioni:** Top Z, Bottom Z e profondità di passata 5 in Heights, avanzamenti in Feeds. Non ha la scheda Passes. **Rifiuto comune:** "empty trace region" (regione di tracciatura vuota) quando non è selezionato nulla di utilizzabile.

Per marcare il grezzo senza un pezzo 3D, collocare uno schizzo sul grezzo e selezionare il profilo, singole catene o un layer. Trace ed Engrave seguono catene aperte e chiuse e mantengono gli archi di cerchio. L'utensile si solleva tra un tratto separato e l'altro. La verifica controlla la marcatura rispetto al grezzo e può bloccare la postprocessazione se il taglio non è sicuro.

**Do not touch** in **Geometry > Boundary > Boundaries** protegge le facce del modello o le catene di bordi. Scegliere **Pick protected**, terminare la selezione e premere **Apply**. Trace suddivide i percorsi di taglio attorno agli elementi protetti e controlla inserimenti, sollevamenti e collegamenti in rapido rispetto all'intero complesso utensile. **Clearance** aggiunge distanza di sicurezza; un taglio completamente impedito viene rifiutato con un messaggio che ne indica il nome. Il rifiuto nomina ogni elemento protetto che l'utensile incontra, non solo il primo, così è possibile correggerli tutti in una volta. Non inserire lo stesso elemento sia nella selezione di lavorazione sia in quella protetta.

Trace accetta un **Start point** e un **Exit point**, digitati in X e Y del modello (le stesse righe della contornatura 2D) o impostati tramite MCP `edit_operation`. L'anello più vicino al punto iniziale viene tracciato per primo, a partire dal punto in cui il punto lo incontra; l'anello più vicino al punto di uscita viene tracciato per ultimo e termina dove il punto di uscita lo incontra. Una selezione sposta solo i punti di partenza degli anelli chiusi e l'ordine degli anelli, quindi il taglio è lo stesso che senza selezioni. Una selezione viene rifiutata, con un messaggio che la nomina, quando è fuori portata (a più di 1.5 diametri utensile da un anello), quando è alla stessa distanza da due punti, quando un solo anello chiuso non può contenere sia l'inizio sia l'uscita, e su un Trace inclinato o su uno selezionato da uno schizzo.

## Engrave

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vista dall'alto di una traiettoria di incisione che segue la linea centrale della marcatura.](../../../operation-paths.svg#Engrave)

**Per:** lo stesso percorso sulla linea centrale di Trace, con un nome destinato all'incisione di testi e marcature con una fresa a V. Scegliere Engrave quando il lavoro è una marcatura, Trace quando è una scanalatura funzionale; la traiettoria è la stessa.

**Selezioni e impostazioni:** come in Trace.

**Do not touch** in **Geometry > Boundary > Boundaries** vale anche per Engrave. Selezionare le facce del modello o le catene di bordi protette e impostare **Clearance** (distanza di sicurezza) come in Trace. La traiettoria lascia interruzioni attorno a essi e tiene liberi taglienti, gambo e portautensile, anche negli inserimenti, nei sollevamenti e nei collegamenti in rapido. Un taglio senza spazio sicuro viene rifiutato. Scegliere **Apply** per confermare le selezioni.

Engrave accetta il **Start point** e il **Exit point** di Trace, con la stessa portata di 1.5 diametri utensile e gli stessi rifiuti: l'anello più vicino al punto iniziale viene tagliato per primo, a partire da dove il punto lo incontra, e l'anello più vicino al punto di uscita viene tagliato per ultimo. Una selezione insieme a elementi **Do not touch**, su un Engrave di tratti di schizzo o su un Engrave inclinato (3+2) viene rifiutata con un messaggio che la nomina, non ignorata. Senza selezione la traiettoria rimane invariata.

<a id="typed-text"></a>

### Testo digitato

Per incidere un codice pezzo o un'etichetta, digitarlo nella pagina Engrave. Nell'elenco **Source**, scegliere **New text…**. Sotto la riga Source si apre un modulo: il testo, l'altezza delle maiuscole, la spaziatura tra le lettere, X e Y sul grezzo e l'angolo. **Pick on stock** compila X e Y da un punto sulla superficie superiore del grezzo. **Engrave this text** colloca il testo come profilo sulla superficie superiore del grezzo e lo imposta come Source di questa lavorazione, in un unico passaggio annullabile.

Il modulo rifiuta gli stessi input della pagina Stock e nomina ciascuno di essi: un testo vuoto, un carattere senza glifo (anche le lettere minuscole), un'altezza o una spaziatura fuori dai limiti, oppure l'assenza del grezzo. Un testo rifiutato rimane nel modulo perché possa essere corretto.

Con un testo digitato come Source, **Update text** modifica quel profilo in un solo passaggio di annullamento. Una nuova posizione è uno spostamento del profilo; un nuovo testo, una nuova altezza o una nuova spaziatura ricreano il profilo con lo stesso nome. Il profilo è un normale profilo del grezzo: è elencato in **Stock → Profiles** e può essere usato anche da un'altra lavorazione. Un aggiornamento lo modifica per ogni lavorazione che lo usa, e queste devono essere rigenerate. **Close text** chiude il modulo; **Edit text** lo riapre. Il modulo conosce i valori di un testo creato in questa sessione; dopo aver riaperto un progetto, scegliere **New text…** per crearne uno nuovo.

## V-Carve

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vista dall'alto della punta della fresa a V che segue la linea centrale di un contorno selezionato.](../../../operation-paths.svg#VCarve)

**Per:** incidere lettere, loghi e altre forme chiuse con il cono di una fresa a V. La punta segue la linea centrale di ogni contorno selezionato e scende tanto più in profondità quanto più la forma è larga in quel punto, in modo che il cono tocchi insieme le due pareti. Sceglierla al posto di Engrave quando la forma ha una larghezza e non è solo un tratto.

La linea centrale è l'**asse mediale**: i centri dei cerchi che stanno all'interno del contorno e ne toccano le pareti. Il loro raggio locale e l'angolo incluso della fresa a V determinano la profondità della punta sotto Top Z. Per esempio, una fresa a V a 90 gradi in un tratto diritto largo 2 mm richiede circa 1 mm di profondità (la traiettoria mantiene un piccolo sovrametallo sulla parete); un tratto più stretto risale verso la superficie. **Bottom Z** in **Heights** limita tale profondità. Se Bottom Z è solo 0.5 mm sotto Top Z, in questo tratto rimane un fondo non lavorato, a meno che **Flat clearing** in **Passes** non sia attivato. Selezionare contorni chiusi e una fresa a V; i rifiuti riportati di seguito, relativi all'utensile e alle altezze mancanti, indicano che cosa deve essere corretto.

**Utensile:** una fresa per smussi (fresa a V). L'angolo di punta determina il cono e il tagliente deve coprire il taglio più profondo.

**Selezioni:** contorni chiusi. La fresa a V esegue il taglio al loro interno.

Con un intero modello come sorgente, la fresa a V esegue il taglio all'interno del contorno che il modello ha a Top Z. A questo scopo usare un modello delle sole lettere, con ogni foro di una lettera (come in una O) aperto fino al fondo del modello. Un pezzo in cui le lettere sono incise, o che ha una faccia piana più bassa accanto al contorno, viene rifiutato: l'incisione taglierebbe la sua faccia superiore finita. Selezionare invece gli spigoli dell'incisione.

Con il grezzo come sorgente, la fresa a V esegue il taglio all'interno del contorno del grezzo. Anche un grezzo che contiene un pezzo di questo tipo viene rifiutato, quando l'incisione arriva abbastanza in profondità da raggiungere il pezzo. Lo stesso vale per un pezzo con una faccia inclinata o arrotondata sopra Bottom. Il messaggio indica il nome del pezzo. Per incidere solo il grezzo sopra il pezzo, impostare Bottom sopra il pezzo.

Una selezione sul grezzo, per esempio la sua faccia superiore, segue la stessa regola quando l'area selezionata copre la faccia superiore di un pezzo di questo tipo, anche di un pezzo selezionato accanto al grezzo. Gli spigoli dell'incisione, e il fondo attorno alle lettere in rilievo, vengono incisi. Impostare Bottom sul fondo dell'incisione, o sul fondo attorno alle lettere: un Bottom più profondo viene rifiutato. La fresa a V deve anche poter seguire le pareti dell'incisione. Quando una parete è meno ripida del fianco di dente della fresa a V, o quando nel recesso selezionato c'è una faccia ripida, la V-Carve viene rifiutata e il messaggio riporta la profondità del taglio. Una fresa a V con un angolo più ampio può seguire una parete meno ripida. Dove due pareti si incontrano in un angolo del pezzo che punta verso l'interno dell'incisione, devono essere più ripide del fianco di dente. Impostare Top all'altezza del pezzo accanto al contorno selezionato: quando lì il pezzo è più alto di Top, il fianco di dente della fresa a V lo taglia, e la V-Carve viene rifiutata.

La mesh del modello, o di un pezzo nel grezzo, deve mostrare quale suo lato è l'esterno. Un corpo con faccette orientate in entrambi i versi, o con un guscio aperto, viene rifiutato, perché un'incisione al suo interno può sfuggire. Una lacuna nella mesh più larga di 0.005 mm crea un guscio aperto. Viene rifiutato anche un modello con uno spazio cavo chiuso sopra Bottom. Riparare la mesh o esportare di nuovo il modello, oppure selezionare gli spigoli dell'incisione. Lo stesso vale per una selezione sul grezzo che copre la faccia superiore di un pezzo di questo tipo.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Top Z | la sommità del modello (la profondità iniziale) |
| Altezze | Bottom Z | 2 sotto Top Z (la profondità massima della punta) |
| Altezze | Profondità di passata | 5 |
| Passate | Svuotamento in piano | disattivato |
| Passate | Passo laterale sul fondo | 0.25 (visualizzato solo con lo svuotamento in piano attivo) |

Dove la forma è più larga del cono alla profondità massima, la punta si ferma a Bottom Z. Lo svuotamento in piano esegue quindi il taglio di quel fondo, rendendolo piano, con il passo laterale sul fondo; se è disattivato, nelle zone larghe rimane il materiale che il cono non raggiunge.

**L'incremento laterale più ampio sul fondo.** La spianatura delle zone piane rifiuta un incremento laterale sul fondo che può lasciare una nervatura alta quanto l'intera profondità. Il limite è la metà della larghezza del taglio eseguito dal cono alla profondità massima: una fresa a V a 90 gradi a 2 mm di profondità accetta al massimo 1.990 mm. La punta acuminata lascia piccole creste a ogni incremento laterale; una nota le segnala quando sono alte.

**Rifiuti comuni:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve esegue il taglio con il cono di una fresa a V: richiede una fresa per smussi (fresa a V)); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (il cono di ... ha ... mm di gola, meno della profondità massima di ... mm di questa V-Carve); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (l'incremento laterale sul fondo lascia fasce che l'utensile non può raggiungere: è indicato il massimo per questa incisione); "V-Carve needs Top of Part Z: set the height" (V-Carve richiede la quota superiore Z del pezzo: impostare l'altezza); "this model has a flat floor ... mm under Top beside that outline" (questo modello ha un fondo piano sotto Top accanto a quel contorno); "this model closes a hole of that outline under Top" (questo modello chiude sotto Top un foro di quel contorno); "the model has a body with facets that are wound both ways" (il modello ha un corpo con faccette orientate in entrambi i versi), "with an open shell" (con un guscio aperto), "with an edge that more than two facets share" (con uno spigolo condiviso da più di due faccette), "with no volume" (senza volume) o "that is wound inside-out" (con orientamento rovesciato) (anche uno spazio cavo chiuso sopra Bottom of Part Z: impostare Bottom sopra di esso); "the picked recess has a steep finished face that the V-bit cannot follow" (il recesso selezionato ha una faccia finita ripida che la fresa a V non può seguire); "this part stands over Top of Part Z beside the picked area" (questo pezzo sporge sopra Top of Part Z accanto all'area selezionata).

<a id="2d-chamfer"></a>

## Smusso 2D

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Vista in sezione del cono dell'utensile per smusso appoggiato lungo la faccia dello smusso.](../../../operation-paths.svg#Chamfer2D)

**Per:** smussare uno spigolo superiore con una fresa per smussi in una sola passata: il cono dell'utensile è appoggiato sulla faccia dello smusso. Sceglierla al posto di Deburr per uno smusso di larghezza definita su spigoli 2D.

**Selezioni:** gli spigoli, o le facce il cui spigolo superiore riceve lo smusso. Richiede un utensile conico (per smussi) il cui cono corrisponda all'angolo.

Uno Smusso 2D verticale su anelli chiusi con un offset di punta pari a zero accetta un **Start point** e un **Exit point**, nella pagina della lavorazione e tramite MCP. Ogni anello viene comunque eseguito con un taglio a giro completo nella propria direzione, con entrata e uscita nel punto di giunzione selezionato. Quando le due selezioni cadono su anelli diversi, l'anello di partenza viene lavorato per primo e l'anello di uscita per ultimo. Due punti di giunzione separati su uno stesso anello, percorsi aperti o misti, l'input da schizzo, un utensile inclinato e un offset di punta vengono rifiutati con un messaggio che li nomina.

In un piazzamento verticale con grezzo, un profilo DXF posizionato o catene di schizzo chiuse selezionate possono guidare la lavorazione senza un modello del pezzo. **Auto** legge l'annidamento all'interno di ogni profilo: gli anelli esterni sono spigoli di risalti e i fori sono spigoli di alesature. **Inside** e **Outside** usano il lato materiale specificato. Ogni catena selezionata deve essere chiusa e conservare una regione non vuota sulla griglia di 0.000001 mm. Una catena aperta o collassata dalla griglia fa rifiutare l'intera selezione, con un messaggio che la nomina, invece di scomparire in silenzio accanto a un'altra catena.

Uno schizzo non autorizza a eseguire un taglio in un pezzo da conservare. Si applicano i controlli esistenti su cono, lunghezza utile, offset di punta, distanza di sicurezza e post. Le catene di schizzo circolari usano l'interpolazione ad archi in XY entro la tolleranza e possono generare G2/G3 nel post; i lati diritti rimangono lineari. Prima di generare qualsiasi traiettoria, ogni coppia selezionata viene controllata con tutti gli offset di punta e su tutti i lati materiale. Catene coincidenti, contorni campionati in conflitto e catene contenute che condividono uno spigolo vengono rifiutati indicando entrambi i nomi. Scegliere un altro lato non aggira il controllo.

Il controllo usa i contorni campionati e arrotondati alla griglia, non le relazioni esatte tra le curve originali. Un contorno connesso che in un punto è strettamente all'esterno di un'altra regione e in un altro punto si trova al suo interno oltre il margine ammesso per la coppia viene rifiutato, anche se la pulizia booleana perde la sua sottile area ritagliata. Si applicano anche i controlli esistenti sulla profondità di intersezione e sulla penetrazione verso l'interno. Un'aritmetica di griglia controllata non valida o in overflow causa un rifiuto con un messaggio che la nomina.

Il margine ammesso per la coppia somma gli errori di corda effettivi di entrambe le catene, i margini aritmetici di posizionamento e 0.000016 mm per gli effetti della griglia. L'errore di corda richiesto è da 0.0001 a 0.0005 mm, ma il limite di 1,024 passi (milleventiquattro) può rendere maggiore l'errore effettivo di un arco grande. Con tolleranza 0.01, cerchi R4 uguali hanno un margine di circa 0.001012884 mm; cerchi R200 uguali di circa 0.001898476 mm. Alcuni incroci inferiori al margine continuano a essere accettati; non tutte le sovrapposizioni vengono rilevate.

Il contatto e l'annidamento stretto non sono accettati in tutti i casi. In particolare:

- Cerchi R4 che si sovrappongono di 0.0001 mm possono avere campioni separati e superare il post.
- Una forma disegnata all'interno di un'altra, a contatto con essa o con uno spazio minimo, può essere rifiutata quando il campionamento in segmenti diritti di un qualsiasi tipo di curva supportato fa incrociare i contorni prima dell'arrotondamento alla griglia. Con tolleranza 0.01 mm, R4 in `(0,0)` e R2 in `(1.19994,1.59992)` hanno uno spazio disegnato di 0.0001 mm, eppure i loro contorni campionati si incrociano e vengono rifiutati. Non è promesso alcuno spazio massimo né garantito che ogni spazio maggiore funzioni; le curve grandi al limite di 1,024 passi (milleventiquattro) possono avere errori di campionamento maggiori.
- Contatti reali minimi tra spigoli diritti possono essere arrotondati a contorni coincidenti sulla griglia ed essere rifiutati.
- Una forma a lati diritti **come disegnata** può toccarne un'altra dall'interno o avere uno spazio positivo minore della griglia, e poi risultare in parte all'esterno dopo l'arrotondamento. Se quello stesso contorno connesso si spinge all'interno oltre il margine ammesso, viene rifiutato. Un piccolo spazio disegnato può andare perso; non è indicato un valore massimo esatto dello spazio perso né alcuna garanzia per ogni contatto o forma annidata. Ciò riguarda l'arrotondamento alla griglia, separatamente dal campionamento delle curve. I contatti solo dall'esterno e una forma campionata che rimane all'interno dopo l'arrotondamento non vengono rifiutati in più a causa di questo limite di arrotondamento.

I casi di controllo sulla griglia con parete diritta, con spigolo inclinato che resta all'interno, con forme separate e con forme annidate possono essere generati e superare il post. Anche i casi di controllo arco/parete inclinata superano il post con la tolleranza di unione predefinita e con quella di 0.00001 mm. Un caso di controllo con un contatto interno tra cerchi in direzione di un asse viene generato, ma la segnalazione esistente "cross in XY at shared depth" ne blocca il post. Un'inclinazione interna fuori griglia e un contatto interno tra cerchi in una direzione non campionata vengono rifiutati. Questi sono casi di controllo specifici, non una promessa per ogni disegno che corrisponda alla stessa descrizione generale. Esaminare il rifiuto con il relativo nome e il movimento generato; la sola generazione non garantisce l'autorizzazione al post.

Con un offset di punta diverso da zero, anche un percorso con offset che si sovrappone a un percorso selezionato adiacente viene rifiutato indicando il nome della catena; il margine di campionamento non rende meno severo il controllo esistente sulla distanza di sicurezza. Anche il test esistente sulla fascia di offset ha un limite dovuto alla griglia: una sovrapposizione o uno spazio tra fasce inferiore al passo della griglia può scomparire con l'arrotondamento. Per pareti a X=0 e X=2 e un raggio minimo del cono di 1.0000002 mm, una sovrapposizione ideale delle fasce di 0.0000004 mm è al di sotto di tale griglia. Il nuovo controllo della selezione non modifica questo limite esistente. Lasciare le impostazioni **Boundary** ai valori predefiniti: il cono di uno smusso è appoggiato sulla parete selezionata, quindi il suo percorso non può essere spostato con un offset né ritagliato. Questo rifiuto esistente vale sia per le sorgenti da modello sia per quelle da schizzo; selezionare invece altre catene.

Tramite MCP, indicare il nome del profilo come sorgente di `add_operation`, oppure usare `list_features` e `set_operation_geometry` per selezionare gli ID delle sue catene o dei suoi layer. Il lato e la direzione rimangono parametri della lavorazione. Generare e verificare prima di eseguire il post. Il salvataggio e la riapertura conservano le catene selezionate e la traiettoria. Il nuovo termine di stamp riservato allo Smusso da schizzo rende obsolete le traiettorie salvate da build precedenti della PR, quindi una vecchia traiettoria sovrapposta non può superare il post solo perché i suoi dati di input sono invariati. Rigenerarla con i nuovi controlli di selezione. Lo Smusso da schizzo registra inoltre una sola volta l'impronta della geometria primitiva esatta di ogni disegno usato. La sostituzione di un disegno con lo stesso nome non può più lasciare valida la vecchia traiettoria solo perché gli ID delle sue catene sono invariati. Anche la modifica di qualsiasi altra parte di quello stesso disegno può rendere obsoleta la lavorazione; rigenerarla. Gli ID delle catene usati per la selezione rimangono stabili. Gli stamp dello Smusso da modello, di Deburr e delle altre lavorazioni sono invariati.

Per smussare solo una parte di un anello di spigoli di un modello solido, selezionare una o più catene aperte. Le selezioni collegate formano un unico percorso. Le catene separate formano percorsi separati. La fresa entra ed esce da ogni percorso dal lato libero, senza materiale. Ogni percorso richiede una parete del modello alla profondità dello smusso. Quando **Top of Part Z** si trova al di sopra dello spigolo selezionato e non viene trovata alcuna parete alla profondità dello smusso sotto tale quota, il percorso rileva invece la parete subito sotto lo spigolo selezionato, e il cono lavora a partire dall'altezza propria dello spigolo. Un percorso senza parete in nessuna delle due posizioni viene rifiutato: "the selected open chamfer edge has no model wall at the programmed chamfer depth". Per le catene aperte, lasciare disattivate le impostazioni di limitazione **Boundary** che modellano l'area.

**Do not touch** nella scheda Geometry protegge facce del modello o catene di spigoli da uno smusso 2D Chamfer. Scegliere **Pick protected**, selezionare gli elementi e premere **Apply**. **Clearance** aggiunge un distacco. Le altre impostazioni di limitazione Boundary continuano a non applicarsi. La traiettoria del cono è lo spigolo selezionato, quindi non viene spostata né rifilata attorno a un elemento. Ogni taglio, penetrazione e collegamento viene controllato rispetto all'intero utensile: il cono, i taglienti sopra di esso, il gambo e il portautensile. Il cono viene considerato come un cono, non come il cilindro che lo racchiude. I collegamenti in rapido salgono sopra un elemento protetto in un piazzamento verticale. Una traiettoria che passa comunque più vicino della distanza di sicurezza viene rifiutata con un messaggio che indica il nome dell'elemento (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) e non viene generato alcun post. Selezionare catene aperte per smussare solo gli spigoli che restano a distanza. Una faccia dello spigolo smussato stesso non può essere protetta: il cono la taglia, e il messaggio di rifiuto ne indica il nome.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Larghezza dello smusso | 0.8 |
| Geometria | Angolo dello smusso | 45° |
| Geometria | Lato | Auto |
| Geometria | Tolleranza | 0.01 |

Il fondo non si imposta: deriva dalla larghezza e dall'angolo. Non ha una scheda Passes.

**Rifiuti comuni:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (lo smusso segue la sua faccia con un cono: serve una fresa per smussi); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (l'angolo del cono dell'utensile non è adatto all'angolo dello smusso); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (i taglienti del cono sono troppo corti per la profondità a cui si trova la faccia).

In una passata chiusa ricavata da una sorgente modello, lo smusso 2D Chamfer scrive archi con interpolazione circolare (G2/G3) dove l'approssimazione della curva resta entro la tolleranza.

## Circolare

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vista dall'alto di passate concentriche che svuotano una tasca circolare.](../../../operation-paths.svg#Circular)

**Per:** una tasca rotonda con centro e raggio dati, tagliata ad anelli, con un fondo piatto o a cupola (**Vault - dome floor**). Sceglierla al posto di Tasca quando il cerchio è una quota, non una faccia del modello.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Centro X / Centro Y | 0 / 0 |
| Geometria | Raggio | 25 |
| Geometria | Vault - fondo a cupola | disattivato |
| Passate | Incremento laterale / Sovrametallo | 3 / 0 |
| Altezze | Profondità di passata | 5 |
| Avvicinamento / Allontanamento | Inserimento | Penetrazione, raggio dell'elica 1 |

Una lavorazione Circolare piatta taglia tutti gli anelli di un livello in un unico percorso continuo in profondità, con un solo inserimento per ogni livello, sul primo anello dell'ordine **Pass starts at**. Il collegamento da un anello al successivo è un avanzamento radiale nel piano di taglio, dimostrato libero dalla legge degli anelli, quindi l'utensile non risale per rientrare a ogni anello. Un collegamento che non può essere dimostrato libero viene invece eseguito con un sollevamento, e una nota sulla traiettoria ne indica il motivo. I raggi degli anelli e gli archi di ogni anello non cambiano.

Una lavorazione Circular piana accetta un punto di inizio e un punto di uscita (la scheda Geometry, o un clic nella vista). Ogni punto è letto come una semiretta che parte dal centro del cerchio; contano solo la sua X e la sua Y. Il primo anello nell'ordine di **Pass starts at** inizia sulla semiretta di inizio, e ogni anello successivo inizia sulla semiretta opposta. Sull'ultimo livello, l'ultimo anello esegue un giro completo di taglio e poi prosegue, nel verso di taglio, fino alla semiretta di uscita. Un punto al centro, fuori dal cerchio, oppure su una Circular a volta o su una Circular inclinata, viene rifiutato, e il messaggio lo nomina. Se non è impostato alcun punto, la traiettoria non cambia.

Con un allontanamento **Perpendicular**, l'ultimo anello di ogni livello lascia la parete con l'avanzamento di taglio, in linea retta verso il centro del cerchio, prima che l'utensile si sollevi. Un anello troppo piccolo per il movimento di allontanamento non ha spazio per uscire lateralmente: in quel caso l'utensile si allontana in avanzamento verticalmente verso l'alto dal proprio taglio, e la traiettoria lo segnala. Se non è impostato alcun allontanamento, la traiettoria non cambia.

Un collegamento sollevato ridiscende con la Ramp o la Helix (elica) scelta. Dove ciò non è possibile, l'utensile esegue invece una penetrazione. Se tale penetrazione entra in una colonna che nessun taglio precedente ha liberato, la traiettoria emette l'avviso `EntryStandIn` (conteggiando ogni penetrazione di questo tipo), e la nota riporta "plunged into material at the plunge feed" (penetrazione nel materiale con l'avanzamento di penetrazione). L'avviso è solo informativo: il post non viene bloccato. Un utensile che non taglia al centro non esegue mai tale penetrazione; i suoi collegamenti sollevati ridiscendono con un'elica. Un centro che è fuori dalla griglia al micron di una frazione di micron collega i suoi anelli nel piano come qualsiasi altro.

Un fondo **Vault** mantiene l'ordine anello per anello: ogni anello ha la propria scala di profondità, e la lavorazione Circolare sale in verticale fino al piano di sicurezza **Clearance** impostato in **Heights**, vi si sposta ed entra nell'anello successivo. Per esempio, con Top Z 0 e Clearance Z 10 mm, il trasferimento tra gli anelli della cupola avviene a Z 10 anche quando gli anelli tagliano sotto Z 0. Un "clearance plane below the first cut level" (piano di sicurezza sotto il primo livello di taglio) viene rifiutato; alzare il piano Clearance prima di generare.

**Rifiuti comuni:** "circle radius must be positive" (il raggio del cerchio deve essere positivo); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (l'incremento laterale deve restare entro il raggio della fresa: l'ultimo anello potrebbe lasciare un nucleo non tagliato).

## Filettatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vista della corsa elicoidale dell'utensile attorno a una filettatura interna.](../../../operation-paths.svg#Thread)

**Per:** la fresatura di una filettatura interna con una fresa per filettare elicoidale. Sceglierla al posto di un ciclo di maschiatura per filettature grandi, materiali duri o una macchina senza mandrino per maschiatura rigida. Il passo è quello dell'utensile.

**Selezioni:** fori, trovati con **Detect holes**. Utensile: una fresa per filettare (un utensile di tipo maschio per filettare che riporta il passo).

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Bottom Z | fondo proprio di ciascun foro (sostituzione facoltativa) |
| Passate | Incremento radiale per passata | 0.1 |
| Avanzamenti | Fresatura concorde | attiva (una filettatura destra) |

**Una filettatura sotto una lamatura** viene tagliata dal fondo della lamatura verso il basso, nel foro più stretto sottostante. Tre casi vengono rifiutati con un messaggio che indica il nome del caso, con le coordinate X Y del foro: un foro che non prosegue senza interruzioni fino al fondo della filettatura ("thread milling cuts only a bore it can see"); una filettatura che si estende nel gradino, dove il foro stretto ha una profondità inferiore a un passo sopra il fondo della filettatura; e un gradino che si trova all'interno del diametro maggiore della filettatura, dove la dentatura della fresa per filettare lo taglierebbe.

**Un foro passante** viene filettato fino alla sua uscita. La fresa oltrepassa l'uscita della quota **Break-through** (scheda Heights). Il valore predefinito è un passo, oppure un quarto del passo elicoidale per una filettatura con più di 4 principi, perché l'arco di avvicinamento sale di un quarto del passo elicoidale prima che inizi la filettatura. Se si indica un Break-through più corto di quella salita, la lavorazione ha una nota che dice quanta parte del foro alla sua uscita resta senza filettatura. La fresa richiede altrettanto spazio libero sotto il pezzo.

**Rifiuti comuni:** "thread milling needs at least one hole" (la fresatura di filettature richiede almeno un foro); "a thread mill needs a positive pitch to time its helix against" (una fresa per filettare richiede un passo positivo su cui sincronizzare la sua elica); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (l'incremento deve essere compreso tra zero e la profondità della filettatura corrispondente a questo passo); "the thread at (...) reaches into the step ..." (la filettatura si estende nel gradino); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (il gradino sopra la filettatura si trova all'interno del diametro maggiore della filettatura).

## Foratura

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vista laterale di una corsa di foratura assiale e del ritiro.](../../../operation-paths.svg#Drill)

**Per:** foratura, centrinatura, maschiatura e alesatura con ciclo, mediante cicli fissi. **Detect holes** compila l'elenco dei fori dal modello; una nuova lavorazione Drill è inizialmente vuota e si rifiuta di generare finché non contiene fori.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Piano R (qui inizia l'avanzamento) (`top_z` in MCP) | sommità del modello + 2 mm |
| Altezze | Bottom Z | fondo proprio di ciascun foro; **Override the hole floors** per impostarne uno |
| Passate | Ciclo | Auto: decide l'utensile (un maschio per filettare maschia, una sbarra di alesaggio alesa, una punta da trapano sceglie in base al rapporto tra la profondità nel materiale e il suo diametro); oppure Centrinatura, Foratura, Foratura a tratti (peck), Maschiatura (rigida), Alesatura, Alesatura in tirata, Maschiatura (portautensile flottante), Alesatura con alesatore, Alesatura fine, Foratura profonda (ritiro completo), Maschiatura (rigida, rottura del truciolo) |
| Passate | Profondità di ogni singolo incremento (peck) | Auto (in base al ciclo) |
| Passate | Tempo di sosta sul fondo | 0 s |

Utensili: punta da trapano, maschio per filettare o sbarra di alesaggio.

In MCP (`add_operation`, `edit_operation` e `list_operation_types`), `top_z` è il piano R dei cicli di foratura: l'altezza in cui il movimento in rapido si ferma e inizia il movimento in avanzamento, non l'imbocco del foro. Una nuova lavorazione Drill imposta per default `top_z` a 2 mm sopra la sommità del modello, in modo che l'utensile si avvicini restando staccato dalla faccia e un maschio per filettare abbia il tratto di ingresso. Se si imposta il piano R sulla sommità di un foro, CamCraft genera comunque la lavorazione e ne esegue il post, e aggiunge una nota (`R plane on hole top:`) per avvertire che non c'è né spazio di avvicinamento né tratto di ingresso per la maschiatura.

Auto misura la profondità di ogni foro dal suo imbocco, non dal piano R. Lo spazio vuoto tra il piano R e il foro non conta. Una punta da trapano usa il ciclo di foratura (`G81`) fino a un diametro di materiale, la foratura a tratti (peck) con rottura del truciolo (`G73`) fino a quattro diametri, e la foratura a tratti (peck) con ritiro completo (`G83`) oltre tale valore. Scegliere **Deep peck (full retract)** per ottenere `G83` su qualsiasi foro, per esempio in un materiale gommoso che compatta i trucioli.

Scegliere **Tap (rigid, chip break)** (`chip_break_tap` in MCP) per un maschio per filettare che deve rompere il truciolo in un foro profondo o in un materiale filamentoso. Il maschio per filettare taglia una **Peck depth**, arretra uscendo dalla filettatura e riprende a tagliare. Ciò è sicuro solo su un controllo numerico che mantiene sincronizzati il mandrino e l'avanzamento mentre il maschio arretra. Per questo non è mai automatico e richiede che sia inserita la profondità di ogni singolo incremento (peck): Auto viene rifiutato con un messaggio che ne indica il nome. Solo il post Fanuc lo scrive, come `Q` su `G84` dopo `M29 S`, e solo con la sua opzione **Rigid tap M29 before G84** attivata. Ogni altro post rifiuta la lavorazione con un messaggio che ne indica il nome e non scrive alcun file. Il controllo numerico decide di quanto arretra ogni volta (una breve distanza o fino al piano R; parametro Fanuc 5200 bit 5). Il percorso dell'utensile e la simulazione mostrano ogni arretramento fino al piano R, che è il più lungo dei due.

La foratura rifiuta un valore numerico non finito (infinito o non numerico) per l'altezza di salto, il fondo, l'incremento di foratura a tratti (peck) o il fondo risolto, con un messaggio che ne indica il nome, prima di pianificare gli incrementi. Una Cross Drill controlla inoltre ogni rapido che entra nell'avanzamento rispetto al raggio del grezzo, e rifiuta un rapido che attraversa il mandrino o porta il tagliente della punta da trapano all'interno del raggio del grezzo.

I fori trasversali sono lavorazioni con utensili motorizzati: richiedono un tornio o un centro di tornitura-fresatura con torretta portautensili. Su una macchina di fresatura, al plasma, a getto d'acqua, laser, per elettroerosione a filo o a tuffo, **Generate** rifiuta un Cross Drill con un messaggio che lo nomina ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). Su una fresatrice, **Detect holes** salta un foro radiale e indica dove si trova e che cosa fare: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (il foro radiale è stato saltato perché la fresatrice non ha la torretta portautensili: foratelo con la punta da trapano in un piazzamento rivolto verso di esso).

Un foro trasversale può usare un modello a fedeltà ridotta quando l'errore della sua mesh lascia una tolleranza di verifica positiva. CamCraft aumenta il distacco richiesto, l'inserimento, la lunghezza utile e la distanza di sicurezza del portautensile per tenere conto di tale errore. Inoltre rende più severi i controlli dei movimenti in rapido, sia quello rispetto al pezzo sia quello radiale. Se l'errore consuma l'intera tolleranza, importate di nuovo il modello con un budget STEP più alto.

Il ciclo **Bore** (un alesaggio espanso: entrata in avanzamento, poi uscita in rapido) richiede un arresto del mandrino prima del ritiro. Heidenhain, TinyG e Carvera non possono farlo, quindi lo rifiutano, con o senza tempo di sosta: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". La foratura ordinaria resta disponibile con questi post processor. Scegliete un altro post processor o un altro ciclo.

Il rilevamento dei fori tiene distinti i fori coassiali in lamiere grosse separate. Due alesaggi allineati ai due lati di una cavità chiusa (una cavità la cui parete è più larga delle pareti su ciascun lato, per cui nessun utensile diritto può raggiungerla da nessuna delle due estremità) sono due fori, ciascuno cieco in corrispondenza della cavità, e non un unico foro passante a gradini attraverso il vuoto.

In Drill, Bore e Thread, ciascun gruppo del punto iniziale e del punto di uscita ha un pulsante **Pick**: un clic su un foro scrive il centro di quel foro. Un clic che non cade su un foro non scrive nulla, e la riga di stato lo segnala. Una lavorazione Drill che esegue una maschiatura (**Tap (rigid)**, **Tap (floating holder)** oppure Auto con un maschio per filettare) rifiuta un foro che nessuna lavorazione ha ancora aperto. CamCraft legge il grezzo all'interno del cerchio di nocciolo della filettatura, dall'alto fino al punto più basso del maschio, e, dove il grezzo è d'intralcio, il materiale che le lavorazioni precedenti del piazzamento lasciano. Un foro ancora chiuso viene rifiutato con un messaggio che lo nomina e che indica la sua posizione, l'altezza del materiale d'intralcio e il diametro di nocciolo da forare: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (aggiungete prima della maschiatura una lavorazione di foratura, di almeno il diametro di nocciolo indicato e più profonda del maschio). Se prima non è stato eseguito alcun taglio, o se un programma precedente non può essere letto, il foro è considerato non aperto. Un piazzamento senza grezzo non è mai considerato spazio vuoto, quindi solo il programma precedente può aprire il foro in quel caso. Se si sposta la lavorazione Drill dopo la maschiatura, la maschiatura viene contrassegnata come non aggiornata.

Le lavorazioni Drill, Bore e Thread non segnalano più un sovrataglio a ogni movimento quando un foro cieco ha un fondo sottile che sovrasta un'apertura più in basso e l'utensile entra nel foro. Il fondo sottile non fa più apparire l'apertura sottostante come una parete del foro. Una parete che si trova nel foro, come la parte piana di un foro a D, o un foro del modello più stretto di quello dichiarato, blocca ancora la post-elaborazione.

**Rifiuti comuni:** "no holes to drill" (nessun foro da eseguire con la punta da trapano); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (la punta incontra il materiale oltre l'imbocco, prima della profondità richiesta: adeguate profondità e dimensione al modello); "tap leaves no thread core" (il maschio non lascia il nocciolo della filettatura); una maschiatura in un foro non forato.

## Alesatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vista dell'interpolazione circolare all'interno di un foro.](../../../operation-paths.svg#Bore)

**A cosa serve:** sgrossatura e finitura di un foro con una fresa a candela più piccola del foro. La strategia **Rings** taglia i fori larghi ad anelli concentrici, livello per livello: a ogni livello l'utensile scende al centro, passate radiali aprono ciascuna fascia anulare e l'ultimo anello esegue la finitura della parete. La strategia **Helical** taglia una lamatura o un foro fino a due volte il diametro dell'utensile senza penetrazione (vedere sotto). Scegliete Bore invece di un ciclo di barenatura della lavorazione Drill quando non è disponibile una sbarra di alesaggio della misura giusta.

**Selezione:** fori, trovati con **Detect holes**.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Profondità di passata (passo dell'elica per Helical) | 5 |
| Altezze | Bottom Z | il fondo di ciascun foro |
| Passate | Strategia | Rings (livello per livello) |
| Passate | Spring pass (solo Helical) | disattivato |
| Passate | Pass starts at (solo Rings) | Auto |
| Passate | Sovrametallo | 0 |
| Passate | Tolleranza | 0.01 |

**Pass starts at** stabilisce l'ordine degli anelli a ogni livello. **Auto** taglia dal centro verso l'esterno e termina sulla parete. Un foro non ha una parete interna, quindi **Inside** dà lo stesso ordine. **Outside** taglia prima l'anello sulla parete e poi procede verso il centro. Ogni livello inizia comunque con la discesa al centro.

**Rifiuti comuni:** "boring needs at least one hole" (la barenatura richiede almeno un foro); "clearance plane below a hole entry" (piano di sicurezza al di sotto dell'imbocco di un foro).

Per un foro cieco, la spaziatura degli anelli tiene conto di quanto arriva la fresa sul fondo, così un utensile torico non lascia una cresta interna sul fondo. I fori piccoli mantengono un solo anello quando le sue fasce sul fondo si incontrano. Un piano che richiede più di 4,096 (quattromilanovantasei) anelli viene rifiutato prima della generazione; controllate le dimensioni del foro e dell'utensile.

La pagina Bore ha un gruppo **Entry**: penetrazione (predefinita), **Ramp** o **Helix**. Gli angoli di avvicinamento in rampa e a elica limitano ogni discesa. Un inserimento in rampa o a elica funziona in fori più larghi dell'utensile di almeno 0.025 mm. Un inserimento Arc viene rifiutato con un messaggio che lo nomina.

Un inserimento **Ramp** di Bore procede a zig-zag lungo la prima passata radiale. Un angolo di inserimento non impostato vale 3 gradi. Un angolo di collegamento separato non lo rende più ripido. Se la passata è troppo corta, la traiettoria dichiara che lo sostituisce con una penetrazione all'avanzamento di penetrazione; anche la discesa di ritorno a un anello è indicata nelle note di inserimento.

### Strategia Helical

Impostate **Strategy** su **Helical** nella scheda Passes. Per ciascun foro, l'utensile si porta sopra il foro all'altezza di sicurezza e scende fino all'altezza di penetrazione sopra il materiale. Poi taglia un'unica elica continua con il tagliente della fresa sulla parete finita, da lì fino al fondo del foro. Sul fondo esegue un cerchio piano completo per eliminare il gradino della rampa. Quindi si stacca dalla parete verso il centro ed esegue il ritiro. **Spring pass** aggiunge un secondo cerchio sul fondo senza profondità supplementare. L'elica di un foro passante continua oltre il fondo per la misura di sfondamento.

La scheda Heights chiama la profondità di passata **Helix pitch**: la discesa per ogni giro dell'elica. **Climb milling** nella scheda Feeds imposta la direzione (la fresatura concorde è in senso antiorario, G3). L'elica usa l'avanzamento in rampa della scheda di avvicinamento (Lead-in) se ne impostate uno, altrimenti l'avanzamento di taglio. Quando il limite **Engagement** della scheda di avvicinamento è attivo, l'avanzamento dell'elica e quello del primo cerchio sul fondo vengono adattati in scala al limite, e le note della traiettoria lo segnalano. La passata ripetuta senza incremento (spring pass) mantiene l'avanzamento di taglio. I collegamenti tra livelli della scheda di avvicinamento non si applicano, perché l'elica non ha livelli.

Un'unica elica pulisce il fondo solo quando il bordo interno della fresa raggiunge il centro. Con una fresa a candela piana, il foro più grande è due volte il diametro dell'utensile (più due volte il sovrametallo): una fresa a candela Ø6 taglia fori fino a Ø12. **Detect holes** salta un foro più largo e lo nomina. Per quel foro usate la strategia Rings o un utensile più grande.

Una fresa che non taglia al centro ha sul proprio asse un nucleo non tagliato (un quarto del suo diametro, la stessa regola della penetrazione). L'elica taglia l'asse del foro solo quando il cerchio sulla parete resta almeno a quella distanza da esso, quindi il foro più piccolo per una fresa di questo tipo è pari al suo diametro più metà del suo diametro (più due volte il sovrametallo): Ø9 con una fresa a candela Ø6. Un utensile che taglia al centro non ha questo limite.

**Pass starts at** non si applica alla strategia Helical, perché con un'unica elica per foro non esiste un ordine degli anelli. Lasciatelo su **Auto**.

Esempio: una lamatura per M6, Ø11 x 7 di profondità, con una fresa a candela piana Ø6 e un passo dell'elica di 1 mm. L'utensile inizia l'elica 2 mm sopra il materiale (l'altezza di penetrazione predefinita) e compie nove giri fino al fondo. Poi taglia un cerchio sul fondo.

**Rifiuti di Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (il foro è troppo largo per un'unica elica con questa fresa: l'elica lascia un nucleo sul fondo); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (l'elica scende troppo ripida: impostate la profondità di passata, cioè il passo dell'elica, sul valore indicato o inferiore) (il valore è arrotondato per difetto, quindi potete digitarlo così come è mostrato). Un'elica più ripida di 15 gradi è vicina a una penetrazione. Si verifica in un foro solo poco più largo dell'utensile. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (il foro è troppo piccolo per un'elica con una fresa che non taglia al centro); "Pass starts at ... is not available with the Helical strategy" (Pass starts at non è disponibile con la strategia Helical).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
