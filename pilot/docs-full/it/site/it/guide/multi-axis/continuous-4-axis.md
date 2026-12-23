+++
title = "4 assi in continuo: lavorazioni con rotativo"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided: lavori di finitura e sgrossatura su un rotativo."
weight = 3
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Nelle lavorazioni a 4 assi in continuo, il rotativo ruota mentre l'utensile esegue il taglio. In CamCraft comprendono cinque lavorazioni **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided. Le prime tre lavorano una forma di rivoluzione, come un albero di rotazione o il pezzo grezzo di una camma. Rotary Flow lavora la fascia tra le catene guida selezionate; Rotary Guided esegue passate per la lunghezza del pezzo, guidate dalle catene guida selezionate. Le loro impostazioni, i valori predefiniti e i rifiuti si trovano nel riferimento [Lavorazioni a più assi](@/guide/multi-axis/operations-multiaxis.md); questa pagina tratta ciò che il riferimento non tratta: il rapporto tra l'asse e la macchina, l'avanzamento, i post e un esempio svolto.

## Come viene determinato l'asse

Nella scheda Passes, **Rotation axis** dichiara la direzione dell'asse della lavorazione. Senza un asse della lavorazione, CamCraft usa la linea del rotativo della macchina montata passante per l'origine pezzo. Se nessuno dei due è dichiarato, ricava l'asse adattandolo alla mesh. Il modello deve concordare con l'asse risultante. Una discordanza viene rifiutata, con un messaggio che la indica per nome.

Posizionate l'origine pezzo sulla linea d'asse del rotativo. Su una tavola A attorno a X, l'asse corre lungo X. La lettera scritta dal post dipende dalla macchina montata: A sulla Doosan DNM, sul microARC 4 o sull'HRT210, e C su `millturn.mch`. Il controllo macchina al momento del post valuta comunque raggiungibilità e corsa.

## Avanzamento in un movimento rotativo

`tormach.cps` usa l'avanzamento a tempo inverso (`G93`) per i movimenti simultanei di A attorno a X. Il suo tempo è il maggiore tra due: il tempo che l'utensile impiega a percorrere la traiettoria generata dal post processor con l'avanzamento della lavorazione, e il tempo che A impiega a ruotare alla velocità dichiarata dal file macchina. Un movimento che ruota soltanto A rimane in `G94` con F in gradi al minuto. `G94` viene ripristinato prima di ogni movimento che non è un avanzamento `G93` e alla fine della sezione. Il file macchina deve dichiarare la velocità di A (`max_normal_speed`), altrimenti il post processor rifiuta. [Il primo programma continuo a 4 assi](@/guide/getting-started/first-continuous-4axis-part.md) legge un programma di questo tipo riga per riga.

`haas.cps` usa la stessa legge dei tempi per un asse A attorno a X, con tre differenze che derivano dai manuali Haas. Anche un movimento che ruota soltanto A è un movimento `G93`: in `G94` il controllo numerico trasforma F in una velocità di A tramite Setting 34 (il diametro del pezzo), che il post processor non può conoscere. Un rapido che ruota A è un `G93 G1` al massimo avanzamento lineare dichiarato per la macchina, non un `G0`: in rapido, gli assi Haas arrivano in tempi diversi. La parola F è al massimo 45000, il più grande valore F in `G93` consentito dal manuale Haas NGC. Con l'opzione **Use rotary brake codes**, M11 precede il primo movimento `G93` e M10 segue `G94`.

Gli altri post processor forniti scrivono una semplice parola F, senza conversione a tempo inverso o in gradi al minuto per un movimento di rotazione. Se il file macchina dichiara la velocità di un asse rotativo, il controllo macchina valuta il movimento rispetto a essa, e `fanuc-lathe.cps` rifiuta un rapido dell'asse C quando la macchina non dichiara la velocità di C. Per questi post processor, un controllo numerico che richiede l'avanzamento a tempo inverso per i movimenti simultanei non può usare il programma generato così com'è.

## Post processor per i movimenti rotativi continui

I post processor con uscita TCP scrivono un asse rotativo che cambia durante il taglio: `fanuc.cps` e `doosan-dnm.cps`. `tormach.cps` scrive un asse A attorno a X che cambia all'interno di una lavorazione senza TCP: trasforma esso stesso ogni punto nel sistema di riferimento della tavola, continua il conteggio di A oltre 360 (PathPilot non riazzera il conteggio di A) e scrive i movimenti che ruotano A a tempo inverso (`G93`), limitati dall'avanzamento e dalla velocità di A dichiarata per la macchina. Anche `haas.cps` genera movimenti continui di A attorno a X senza TCP, con le regole di avanzamento descritte sopra. I post processor che non supportano questa modalità la rifiutano. Vedere [Macchine, cinematica e TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Le lavorazioni rotative eseguono un controllo del campo radiale: la fascia della fresa rispetto alla superficie approssimata, al grezzo e al pezzo, per rilevare eventuali sovraincisioni. Se una mesh è importata più grossolana di quanto promesso, l'eccesso viene detratto dal margine ammesso dal controllo; oltre questo limite la lavorazione viene rifiutata. Il grezzo è il solido del grezzo del piazzamento.

## Facce di estremità e mandrino autocentrante

Rotary Parallel esegue la finitura dell'intero modello, comprese le sue due facce di estremità, fino all'asse. Una barra su un asse rotativo è tenuta a un'estremità. Se il modello termina dove la barra prosegue nel mandrino autocentrante, una passata su quella faccia di estremità è un taglio attraverso la barra. Per questo Rotary Parallel legge il grezzo. Dove il grezzo prosegue oltre un'estremità del modello per più di un diametro utensile, il centro della sfera non supera quell'estremità: la faccia di estremità viene lasciata e una nota sulla lavorazione indica l'estremità. Dove il grezzo termina con il modello, o prosegue per un diametro utensile o meno, la faccia di estremità viene tagliata fino all'asse. Definire il grezzo lungo quanto la barra reale, in modo che CamCraft veda il materiale effettivamente presente, e provare il programma con un taglio a vuoto. Nessuna impostazione modifica questa regola.

Rotary Offset richiede due giri dell'asse rotativo per ogni livello di taglio. Il file microARC 4 fornito non dichiara alcun limite di corsa di A e consente un conteggio continuo di A. Il precedente rifiuto per la corsa -360..360 non si applica più. Un file macchina personalizzato può dichiarare la corsa di A; il post processor rifiuta un conteggio oltre tale limite. Ciò non verifica le impostazioni del controllo numerico, i cavi o i dispositivi portapezzo di una macchina reale.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Un asse rotativo sul lato destro della tavola

Le procedure guidate ([indicizzata](@/guide/getting-started/first-4axis-part.md) e [continua](@/guide/getting-started/first-continuous-4axis-part.md)) mettono il mandrino autocentrante all'estremità -X: X0 si trova sulla faccia dell'estremità libera della barra e la barra si estende verso -X. Un microARC 4 può anche stare sul lato destro della tavola. In questo caso il mandrino autocentrante è all'estremità +X e la barra si estende verso +X a partire da X0. Che cosa cambia:

1. **File macchina.** Il segno del vettore `axis` dell'asse rotativo è il verso di rotazione di A (`assets/machines/AGENTS.md`). Sul lato destro l'unità è girata testa-coda, quindi un A positivo ruota il pezzo nel verso opposto attorno al +X della macchina. Montare **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). È il file del lato sinistro `tormach-770mx-microarc4.mch` con `"axis": [-1.0, 0.0, 0.0]` sul pezzo di macchina `arc4`. Il post processor Tormach inverte il segno delle parole A per questo file: un'inclinazione di 90 gradi viene generata come `G0 A-90` (verificato da `a_reversed_a_vector_posts_the_angle_negated` in `crates/app/tests/tormach_fourth_axis.rs`). Non decidere soltanto in base al lato della tavola: decidere in base alla verifica in MDI riportata di seguito.
2. **Orientamento del pezzo.** Mettere la faccia dell'estremità libera della barra in G54 X0 e l'estremità lato mandrino autocentrante verso +X. Y0 e Z0 restano sulla linea d'asse di A come prima. Posizionare il modello e il grezzo in modo che la barra si estenda verso +X a partire da X0, come si trova sulla macchina. Rotary Parallel lascia la faccia di estremità del modello sul lato del mandrino autocentrante, ora l'estremità +X, quando il grezzo prosegue oltre di essa per più di un diametro utensile; la nota sulla lavorazione indica l'estremità. Definire il grezzo lungo quanto la barra reale.
3. **Verificare il verso di A sulla macchina.** In MDI, con l'utensile ben distante, eseguire `G0 A90` partendo da A0. Se il lato rivolto verso la parte anteriore della macchina (-Y) va in alto, usare `tormach-770mx-microarc4.mch`. Se va in alto il lato posteriore (+Y), usare il file del lato destro. Dopo una modifica, rieseguire il post processing. Non eseguire il programma prima che questa verifica sia superata.

**Che cosa produce il post processor.** Il pezzo della [procedura guidata indicizzata](@/guide/getting-started/first-4axis-part.md), girato testa-coda sul lato destro con il file del lato destro, genera il programma del lato sinistro con il segno di ogni parola X, Y, I e J invertito. Le parole Z non cambiano. Le parole A del lato sinistro sono `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Sul lato destro sono le stesse, ma la faccia sotto la barra viene generata come `G0 A-180`. È la stessa posizione di A180, ma partendo da A90 l'asse rotativo ruota di 270 gradi nel verso opposto, non di 90 gradi. Z è in `G53 G0 Z0` prima di ogni indicizzazione. Il test `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) lo verifica.

Questa pagina non ha ancora alcuna lettura del simulatore per un programma del lato destro, né per un'impostazione di PathPilot che inverta anch'essa A. Se si imposta tale opzione sul controllo numerico, A viene invertito due volte (una nel post processor, una nel controllo numerico); quindi usare soltanto una delle due, e verificare con il controllo in MDI descritto sopra e con un taglio a vuoto.

## Procedura: finitura di un albero di rotazione su una tavola A

1. Montare la macchina Doosan DNM o microARC 4 e il relativo post processor.
2. Importare l'albero di rotazione con il suo asse lungo X e posizionare l'origine pezzo sulla linea d'asse dell'asse rotativo.
3. Aggiungere **Rotary Offset** per sgrossare: impostare **Stepdown** radiale e le stazioni superiore e inferiore.
4. Aggiungere **Rotary Parallel** con l'utensile sferico, Cusp height 0.05, inclinazione di anticipo e laterale a zero.
5. Calcolare entrambe e leggere gli eventuali rifiuti. Eseguire il post processing con il post processor Doosan.

Per sgrossare con le stesse passate che eseguono la finitura del pezzo, impostare **Stepdown (radial)** nella scheda Passes di un Rotary Parallel al posto di Rotary Offset, con **Stock to leave** per la finitura. La lavorazione esegue allora il taglio con le passate a livelli, dal raggio esterno del grezzo fino al sovrametallo da lasciare, e salta i movimenti che eseguirebbero soltanto un taglio a vuoto. Completare la finitura con un secondo Rotary Parallel senza profondità di passata. Vedere [Profondità di passata in Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Scegliere **Rotary Flow** nel gruppo **Multi-axis** dell'applicazione desktop, oppure creare una lavorazione `rotary_flow` tramite MCP. Usare un utensile a fresa sferica e selezionare le catene guida sul modello. Due catene delimitano una fascia; con tre o più si lavorano fasce successive. Una catena elicoidale può definire un giro completo. La lavorazione controlla il movimento della sfera rispetto al pezzo. I comandi per l'asse, le impostazioni e i rifiuti sono descritti nel [riferimento di Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Per sgrossare da barra un pezzo non rotondo (un ovale, un pezzo a lobi, una pala), impostare **Stepdown (radial)** nella scheda Passes. La lavorazione esegue allora il taglio dello stesso schema a livelli, ciascuno mantenuto una profondità di passata all'interno del livello superiore, dal raggio esterno del grezzo fino al sovrametallo da lasciare, e salta i movimenti che eseguirebbero soltanto un taglio a vuoto. Una fascia che non copre l'intero grezzo lascia accanto a sé una parete, contro la quale il gambo può urtare a un livello profondo: in tal caso la verifica blocca il post processing. Completare poi la finitura con un secondo Rotary Flow senza profondità di passata. Vedere [Profondità di passata in Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Scegliere **Rotary Guided** nel gruppo **Multi-axis** dell'applicazione desktop, accanto a Rotary Flow, oppure creare una lavorazione `rotary_guided` tramite MCP. Usare un utensile a testa sferica e selezionare sul modello una o più catene guida, ad esempio uno spigolo di una gola di una barra ritorta. Ogni passata percorre la lunghezza del pezzo in un solo verso, piegata come le guide: le guide orientano le passate e non delimitano l'area. Le passate coprono il pezzo su tutto il giro; una **Axial window** nella scheda Passes le limita lungo l'asse.

Un procedimento completo per una barra la cui torsione cambia verso:

1. Montare la barra sull'asse A come per Rotary Parallel, con un grezzo tondo che la racchiude.
2. Aggiungere **Rotary Guided** con un utensile a sfera (ad esempio una sfera da 6 mm).
3. Nella scheda Geometry, selezionare le catene di spigoli di una sola gola: gli spigoli che corrono lungo la barra nella direzione delle passate, non gli anelli di estremità (quelli li usa Rotary Flow). Ctrl+clic aggiunge ogni tratto dello spigolo della gola, e le etichette riportano **Guide 1**. Selezionare una seconda catena per **Guide 2** dove la prima non arriva lungo l'asse; le guide che si sovrappongono lungo l'asse devono avere la stessa torsione, altrimenti la lavorazione le rifiuta indicandole per nome.
4. Impostare **Cusp height** (oppure un valore dichiarato di **Stepover**) e, per lavorare solo un tratto della lunghezza, la **Axial window**.
5. Generare. Le note indicano dove la torsione cambia verso; lì l'asse A inverte la rotazione. Eseguire il post con il post processor Tormach PathPilot: è il post processor fissato dal programma di riferimento (golden) e dal caso di catalogo di questo tipo di lavorazione.

Per sgrossare la barra con le stesse passate prima della finitura, impostare un valore di **Stepdown (radial)** nella scheda Passes di una prima Rotary Guided, con un valore di **Stock to leave** per la finitura. La lavorazione esegue le passate a livelli, ciascuno tenuto una profondità di passata all'interno del livello superiore, a partire dal raggio esterno del grezzo verso il basso, e salta i tratti di taglio a vuoto. Richiede il grezzo del piazzamento e una fresa sferica con taglio al centro. Terminare quindi con una seconda Rotary Guided senza profondità di passata. Vedere [Profondità di passata in Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Un anello di estremità o un'altra guida che torna indietro lungo l'asse, due guide in disaccordo in una stessa stazione, un utensile piatto e un angolo di anticipo o un'inclinazione laterale dichiarati vengono rifiutati, con un messaggio che ne indica il nome. Le impostazioni e l'elenco completo si trovano nel [riferimento di Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Non implementato

- L'avvolgimento di un disegno 2D (testo da incidere o un motivo) attorno a un cilindro. Incisione e Tracciatura eseguono il taglio su piani piatti; nessuna lavorazione sviluppa un disegno su un asse rotativo.
- Avanzamento a tempo inverso per configurazioni rotative arbitrarie. Le modalità continue Tormach e Haas coprono una tavola A attorno a X.
- Un'impostazione per un limite assiale di Rotary Parallel. È solo il grezzo a decidere quale faccia di estremità rimane.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
