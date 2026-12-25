+++
title = "Ordine delle lavorazioni"
description = "Come mettere in sequenza le lavorazioni di un job e come CamCraft aiuta a controllare l'ordine."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

L'ordine di un programma è una decisione di lavorazione ed è una delle principali competenze nel CAM. Le stesse lavorazioni in un ordine diverso possono tagliare più velocemente, garantire una tenuta migliore, lasciare una finitura più bella o rompere un utensile. CamCraft esegue il post delle lavorazioni nell'ordine in cui il browser le mostra, quindi l'ordine scelto è l'ordine in cui la macchina le esegue.

## Principi e motivazioni

- **Prima la fresatura a spianare.** La spianatura crea un unico riferimento piano e una Z nota. Ogni profondità successiva viene misurata da una superficie ottenuta con il proprio taglio, non da un taglio grezzo di sega.
- **Sgrossare prima di finire.** La sgrossatura asporta la maggior parte del materiale e lascia un sovrametallo uniforme. La passata di finitura esegue poi un taglio con un carico leggero e costante, che mantiene stabili la flessione e l'usura dell'utensile e uniforme la superficie.
- **Tagli pesanti finché il pezzo è rigido.** Asportare il grosso del materiale finché il grezzo è ancora un blocco pieno. Le pareti sottili, le nervature alte e i piccoli risalti si lavorano per ultimi, perché una volta isolati flettono, vibrano e possono spostarsi sotto il taglio.
- **Prima gli utensili grandi, poi quelli piccoli per ciò che hanno lasciato.** Una fresa grande sgombera rapidamente, ma non può entrare negli angoli interni stretti. Una più piccola ripulisce poi solo ciò che resta, quindi passa poco tempo a tagliare e si usura meno.
- **Fori a fasi.** Eseguire prima la centratura o la puntinatura, così la punta da trapano parte correttamente, poi forare, poi alesare, barenare, maschiare o fresare la filettatura. Se forare prima o dopo una tasca nello stesso punto dipende dall'evacuazione del truciolo e dallo sfondamento: forando prima, la fresa per la tasca ha un foro di partenza; forando dopo, la punta da trapano incontra un fondo piano anziché uno interrotto.
- **Smussi e sbavature per ultimi.** Rompere uno spigolo solo dopo aver finito le facce che lo formano, altrimenti la passata successiva lascia una nuova bava o asporta lo smusso.
- **Cambi utensile o raggruppamento per elemento.** Eseguire insieme tutte le lavorazioni di un utensile riduce i cambi utensile. Eseguire insieme tutte le lavorazioni di un elemento può evitare riposizionamenti e mantiene la sgrossatura e la finitura dell'elemento vicine nel tempo. Nessuno dei due criteri vince sempre: preferire meno cambi, a meno che il pezzo non si muova o non si raffreddi tra le passate che devono corrispondere.
- **Raggruppare per piazzamento.** Eseguire nel primo piazzamento tutto ciò che serve al secondo per bloccare e posizionare il pezzo: una faccia di riferimento pulita, un bordo squadrato, un foro alesato di posizionamento. Vedere [Piazzamenti](@/guide/set-up/setups.md).
- **Tornitura.** Sfacciare l'estremità, sgrossare l'esterno, finire l'esterno, eseguire la scanalatura, la filettatura e infine la troncatura. Eseguire le lavorazioni interne (foratura e barenatura) prima che il pezzo venga indebolito da scanalature profonde o da uno sbalzo lungo.
- **Lavorazioni a più assi.** Raggruppare le passate che condividono un angolo di inclinazione o di indexaggio e ordinare gli indexaggi in modo che l'asse rotativo compia la minore corsa possibile.

Queste sono consuetudini, non leggi. Un pezzo sottile e lungo può riuscire meglio se finito a metà del programma, per mantenerlo rigido, e un materiale tenero può non richiedere affatto una finitura separata. Scegliere in base al pezzo che si ha davanti.

## Come CamCraft aiuta a gestire l'ordine

### Riordinare

Trascinare una lavorazione nel browser per spostarla, oppure chiamare lo strumento MCP `reorder_operation` per spostarne una prima o dopo un'altra lavorazione dello stesso piazzamento. Entrambi i metodi eseguono lo stesso comando annullabile, quindi un solo annullamento ripristina la posizione. Lo spostamento di una lavorazione in un altro piazzamento viene rifiutato: la lavorazione appartiene a un solo piazzamento, quindi occorre invece crearla direttamente nell'altro piazzamento.

L'ordine viene salvato con il progetto ed è l'unico ordine del programma. Lo legge il post, e così pure la simulazione e il materiale residuo, quindi ciò che si vede nel browser è ciò che viene elaborato dal post e simulato. Vedere [Post](@/guide/check-and-post/posting.md).

### Le lavorazioni successive vedono quelle precedenti

Per i tipi di lavorazione veri e propri, vedere [Lavorazioni](@/guide/operations/_index.md).

CamCraft esegue il taglio del grezzo procedendo nell'ordine del programma, quindi una lavorazione vede il materiale lasciato da quelle precedenti:

- **3D Pocket** ha un'opzione **Rest roughing**: una serie di passate di chiusura a scalare che, con un passo dimezzato, esegue il taglio di ciò che le passate di livello hanno lasciato in piedi.
- I controlli della lunghezza utile e del portautensile di **Drill** leggono la superficie lasciata dalle lavorazioni precedenti del piazzamento. Una foratura dopo una tasca viene valutata rispetto al fondo della tasca, non alla sommità originale del grezzo.
- Un nuovo piazzamento può prendere il proprio grezzo da ciò che lascia il piazzamento precedente, così la verifica, la lavorazione del materiale residuo e i controlli del dispositivo portapezzo di quel piazzamento vedono il pezzo lavorato. Vedere [Trasferire il grezzo al piazzamento successivo](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Per questo motivo, lo spostamento di una lavorazione può cambiare ciò che fa un'altra lavorazione. Dopo un riordino, rigenerare le lavorazioni che seguono quella spostata e controllare il risultato.

### Rifiuti che dipendono dall'ordine

CamCraft preferisce rifiutare piuttosto che eseguire il taglio con un programma errato (vedere [Leggere un rifiuto](@/guide/reference/refusals.md)). Alcuni rifiuti derivano dall'ordine, perché valutano l'utensile rispetto al materiale presente in quel momento:

- Una punta da trapano il cui tagliente elicoidale non raggiunge il fondo del foro viene rifiutata con un messaggio come "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (l'utensile: oltre la portata dell'elica il gambo entra in avanzamento nel grezzo non tagliato, cioè una collisione). Poiché il controllo legge il grezzo delle lavorazioni precedenti, spostare la foratura dopo una tasca che ha abbassato la superficie può eliminare il rifiuto, e spostarla prima della tasca può farlo ricomparire.
- Un gambo o un portautensile che si trova nel vuoto, perché una lavorazione precedente del piazzamento ha asportato il materiale in quel punto, non viene contestato. CamCraft riesamina ogni contestazione di gambo o portautensile rispetto a ciò che le lavorazioni precedenti hanno lasciato in piedi, come fa per i rapidi e le penetrazioni. La contestazione resta valida per un rapido, per un movimento inclinato e per il primo movimento di un ciclo, e ovunque non sia possibile leggere il materiale precedente. Un portautensile sopra materiale ancora presente viene comunque rifiutato.
- Un maschio per filettare viene valutato in corrispondenza del nocciolo della sua filettatura. Un maschio per filettare il cui passo è troppo grosso per lasciare un nocciolo viene rifiutato con un messaggio che lo nomina ("tap leaves no thread core").

Anche l'ordine viene valutato. Un maschio per filettare o una fresa per filettare vengono valutati rispetto al grezzo lasciato dal programma che li precede: un foro che nessuna lavorazione precedente del piazzamento ha aperto a una profondità sufficiente viene rifiutato con un messaggio che lo nomina ("the hole at (x, y) is not drilled yet"). Mettere in sequenza la puntinatura, la foratura e poi la filettatura o la maschiatura, e usare la simulazione per confermare.

Un foro passante può sbucare nello spazio libero sotto il pezzo. Quando la punta da trapano ha attraversato un'aletta ed è uscita in un vuoto, come il vuoto tra le due alette di una forcella o lo spazio libero sotto uno sbalzo, il maschio per filettare o la fresa per filettare possono scendere in quel vuoto. Il controllo legge il materiale che le lavorazioni precedenti hanno effettivamente lasciato sopra il foro, non solo la superficie superiore. Il grezzo che nessuna punta da trapano ha aperto viene comunque rifiutato.

### La simulazione come controllo

Scorrere passo passo **Simulate** nell'ordine del programma prima del post, e usare **Deviate** per vedere dove resta materiale o dove il programma ha intaccato il pezzo, asportando materiale che doveva restare. Un ordine sbagliato spesso si manifesta prima lì: un utensile che esegue un taglio a vuoto, una passata di finitura che incontra uno spallamento spesso, una punta da trapano che entra nel grezzo non tagliato.

## Un esempio pratico

Una piccola piastra, 80 x 50 x 20 mm, con una tasca, quattro fori passanti e un bordo esterno smussato. Una prima bozza, nell'ordine in cui le lavorazioni sono state create:

| # | Lavorazione | Strumento |
|---|---|---|
| 1 | Smusso del bordo esterno | Fresa per smussi a 90 gradi |
| 2 | Tasca (finitura, profondità totale) | Fresa a candela da 6 mm |
| 3 | Foratura di quattro fori | Punta da trapano da 8 mm |
| 4 | Fresatura a spianare della faccia superiore | Fresa per fresatura a spianare da 50 mm |
| 5 | Tasca (sgrossatura) | Fresa a candela da 12 mm |

Dopo il riordino con il browser (o con `reorder_operation`):

| # | Lavorazione | Strumento |
|---|---|---|
| 1 | Fresatura a spianare della faccia superiore | Fresa per fresatura a spianare da 50 mm |
| 2 | Tasca (sgrossatura) | Fresa a candela da 12 mm |
| 3 | Tasca (finitura) | Fresa a candela da 6 mm |
| 4 | Foratura di quattro fori | Punta da trapano da 8 mm |
| 5 | Smusso del bordo esterno | Fresa per smussi a 90 gradi |

Perché il secondo ordine è migliore:

- La spianatura passa all'inizio, così ogni profondità successiva si misura dalla parte superiore ottenuta con il taglio.
- La tasca è divisa in sgrossatura e poi finitura. La fresa grande asporta la maggior parte del materiale e quella piccola si limita a ripulire e rifinire, invece di lasciare che la fresa piccola faccia tutto.
- I fori vengono dopo la tasca, così la punta da trapano non è interrotta da una parete di tasca ancora grezza e la sua lunghezza utile viene verificata rispetto alla superficie presente in quel momento.
- Lo smusso si esegue per ultimo, dopo la finitura della faccia superiore e dei bordi della tasca che esso smussa, così nessuna passata successiva vi lascia una bava.
- Gli utensili grandi lavorano per primi e la finitura delicata si esegue per ultima.

Per passare dal primo elenco al secondo, spostare in cima "Face top" (fresatura a spianare della parte superiore) e la sgrossatura della tasca, poi la finitura della tasca e la lavorazione Drill, e spostare in fondo "Chamfer outer edge" (smusso del bordo esterno). Poi simulare e controllare il risultato prima di eseguire il post.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
