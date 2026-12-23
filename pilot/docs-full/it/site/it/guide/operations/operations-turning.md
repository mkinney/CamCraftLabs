+++
title = "Lavorazioni di tornitura"
description = "Una sezione per ogni tipo di tornitura: a cosa serve, le impostazioni principali e i valori predefiniti, l'utensile che richiede e i rifiuti che è più probabile incontrare."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per i tipi del gruppo **Turning** della barra multifunzione delle [lavorazioni](@/guide/operations/_index.md): Sfacciatura, Sgrossatura del profilo, Finitura del profilo, Sgrossatura della scanalatura, Finitura della scanalatura, Troncatura, Filettatura, Smusso, Conicità, Multi-passata, Forma e Alesatura. La barra multifunzione li mostra in un documento per tornio o mill-turn (utensili motorizzati). Per le schede stesse, vedere quella pagina; per il significato generale di un rifiuto, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

> **Due significati di "mill-turn".**
>
> - **Mill-turn (utensili motorizzati)**: un tornio, o un centro di tornitura multitasking, che esegue anche fresature con utensili motorizzati nella torretta portautensili, di solito con un asse C e talvolta un asse Y. Questo è il tipo di macchina che CamCraft chiama **Mill-turn**: il file integrato `millturn.mch` (Multitasking a 5 assi) e la scheda **Mill-turning** sulla barra multifunzione.
> - **Tornitura su fresatrice**: una fresatrice usata come tornio. Il pezzo ruota nel mandrino della fresatrice, gli utensili da tornio sono fissati sulla tavola della macchina e ogni utensile ha il proprio spostamento origine. La modalità di piazzamento è disponibile tramite MCP, in seguito alla ricerca in #2580. Consente la tornitura e una lavorazione Drill in centro con punta da trapano, ma rifiuta la fresatura e la foratura trasversale. Il flusso di lavoro completo per l'interfaccia utente e la post-elaborazione non è ancora disponibile.
>
> In questa guida, "mill-turn" indica sempre il tipo con utensili motorizzati.

Le lunghezze sono in mm (pollici in un documento in pollici), gli avanzamenti in mm/min (in/min). I valori predefiniti qui sotto sono quelli con cui parte una lavorazione appena creata: avanzamento 1200, avanzamento di penetrazione 300, distanza di sicurezza 25 sopra la sommità del grezzo, Z della sommità del pezzo alla sommità del modello, l'altezza inferiore (Z del fondo del pezzo o Z del piano di troncatura) al fondo del modello e tolleranza 0.05. La Sfacciatura è l'eccezione: parte dalla sommità del grezzo e sfaccia fino alla sommità del modello. Una lavorazione di cui è stato cambiato il tipo mantiene i numeri che aveva già.

Il blu mostra la corsa della lavorazione; l'arancione tratteggiato mostra l'avvicinamento e il ritiro; il grigio mostra il pezzo. Questi schemi non sono traiettorie NC generate e non sono in scala.

## Ciò che hanno in comune tutti i tipi di tornitura

**Punti iniziali e di estrazione.** Un tipo di tornitura lavora a partire dal modello ruotato attorno al proprio asse: il suo limite è la sagoma del profilo tornito, letta tra le due altezze, e le impostazioni del contorno di delimitazione (Boundary) non si applicano. Ogni tipo tranne la Filettatura accetta un **Start point** e un **Exit point** nella scheda Geometry, ciascuno un punto nel piano (Z, X) del tornio (MCP: `picks`, dove ogni selezione indica la propria `z`, e il raggio è letto rispetto all'asse di tornitura). La prima passata parte dal punto iniziale e l'ultima passata esce al punto di estrazione. Se non è indicato alcun punto, la traiettoria è la stessa di prima. La Filettatura mantiene la propria regola di partenza. Un punto che non può essere usato viene rifiutato indicando il nome, con la lavorazione e il punto:

- Sfacciatura, Sgrossatura del profilo, Finitura del profilo, Smusso, Conicità e Multi-passata (i tipi con inserto a naso): il punto deve trovarsi nel vuoto, il movimento in rapido verso il punto e dal punto non deve attraversare la barra, e l'avanzamento tra il punto e il taglio deve tenere il naso fuori dal pezzo. Un punto impossibile viene rifiutato indicando il nome.
- Sgrossatura della scanalatura e Finitura della scanalatura: la regola della lama verifica la larghezza della lama, non un solo cerchio. Vengono tutti rifiutati: un punto all'interno del raggio della barra o prima dell'estremità libera della barra di metà della larghezza della lama, un movimento in rapido che attraversa la barra, un avanzamento la cui fascia tocca il pezzo più il sovrametallo (così che un lato della lama attraverserebbe una parete della scanalatura), un avanzamento che non arriva lungo la lunghezza della lama e un punto su una traiettoria della lama che contiene un arco.
- La Troncatura conserva il centro del solco di taglio, entrambi i fianchi della lama e il pezzo selezionato; la verifica finale del solco di taglio viene eseguita sull'intera traiettoria. La Tornitura di forma conserva il profilo della bombatura e il taglio radiale in ogni gola, e una variazione in Z si sposta nel vuoto al raggio selezionato. L'Alesatura accetta un raggio sull'avvicinamento o sul ritiro radiale tra il naso centrato e la parete e, al raggio del naso centrato, una Z lungo il percorso assiale. L'Alesatura verifica il naso, la testa e il gambo rispetto al pezzo, al grezzo e ai tagli completati, e rifiuta un percorso diagonale che non può dimostrare valido. La verifica dell'inserto completo include i dispositivi portapezzo fissi e le ganasce in rotazione, e la post-elaborazione la ripete rispetto alla posizione attuale del dispositivo portapezzo. Una selezione può essere rifiutata accanto a un gradino locale perché l'inviluppo della distanza di sicurezza dei tipi esterni è conservativo.

**L'utensile.** Ogni tipo verifica il proprio tipo di utensile: Sfacciatura, Sgrossatura del profilo, Finitura del profilo, Smusso, Conicità e Multi-passata richiedono un inserto di tornitura; Sgrossatura della scanalatura, Finitura della scanalatura e Troncatura una lama per scanalatura; la Filettatura un inserto per filettatura; la Forma un utensile di forma (form gauge); l'Alesatura una sbarra di alesaggio. Un utensile errato viene rifiutato indicando il nome ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Il raggio di punta dell'inserto, la larghezza della lama, la larghezza e l'angolo del profilo dell'inserto per filettatura, e la larghezza della fascia e il raggio di bombatura dell'utensile di forma si impostano sull'utensile, non sulla lavorazione.

**L'asse del mandrino.** Il tornio programma ogni diametro attorno alla Z mondo tramite lo spostamento origine. Un pezzo il cui asse è inclinato rispetto alla Z mondo, o è decentrato rispetto all'origine, più di quanto il post processor possa scrivere viene rifiutato, prima della generazione e di nuovo nel post processor: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (l'asse di rivoluzione del pezzo non è il mandrino del tornio; allineare l'asse del pezzo con la Z mondo e spostare su di esso lo spostamento origine).

**Velocità di taglio e avanzamento al giro.** Un inserto di tornitura, una lama per scanalatura, un utensile di forma o una sbarra di alesaggio possono indicare i dati di tornitura nella pagina dell'utensile: **Surface speed** (m/min, ft/min in un documento in pollici), **Feed per rev** (mm/rev) e un proprio **Max rpm**. Se il dato è indicato, ogni tipo di tornitura tranne la Filettatura genera la velocità di taglio costante (G96); in sua assenza, vengono generati i giri dell'utensile (G97). La Filettatura gira sempre a giri costanti: una passata sincronizzata lo richiede. Il suggerimento della scheda Feeds legge il diametro di rotazione del grezzo; una volta applicato, imposta gli avanzamenti in mm/min che vengono generati come avanzamento al giro della tabella.

**Il limite dei giri.** Un piazzamento può indicare i giri massimi nominali del proprio mandrino autocentrante o della propria pinza (la riga del bloccaggio del pezzo nella pagina Setups). La velocità di taglio costante è limitata al valore più basso tra quello della macchina, quello dell'utensile e tale limite. Un tratto a giri costanti che lo supera viene rifiutato nel post processor, mai ridotto in silenzio: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (il pezzo ruoterebbe oltre il massimo del bloccaggio del piazzamento: ridurre i giri dell'utensile o indicare il valore nominale reale del mandrino autocentrante).

**Il portautensile.** Il corpo di un utensile montato sul tornio viene verificato a ogni movimento rispetto al grezzo com'è in quell'istante; solo l'impronta di taglio può toccare il materiale.

**Non sul mandrino portapezzo.** Un post processor per tornio fa ruotare il pezzo per i tipi di tornitura e per una lavorazione Drill con punta da trapano sull'asse del mandrino. Un tipo di lavorazione di fresatura inviato a un post processor per tornio viene rifiutato ("a <kind> operation would be posted on the work spindle
- ..."), a meno che la sua traiettoria non indichi un angolo C: si tratta di lavoro con utensile motorizzato, con l'utensile in rotazione e il pezzo tenuto su C.

## Sfacciatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Vista laterale di passate radiali che sfacciano l'estremità di una barra in rotazione.](../../../operation-paths.svg#Facing)

**A cosa serve:** la sfacciatura dell'estremità della barra in squadra con l'asse, avanzando a passi dalla sommità del pezzo fino al piano di sfacciatura. Sceglierla per pulire l'estremità prima di profilare; un tipo di profilo tornisce lungo la barra, non attraverso la sua estremità.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Z della distanza di sicurezza / Z della sommità del pezzo / Z del piano di sfacciatura | 25 sopra la sommità del grezzo / sommità del grezzo / sommità del modello |
| Altezze | Profondità di passata (incremento assiale per gradino) | 0.5 |
| Passate | Tolleranza | 0.05 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

La profondità di passata deve restare inferiore al doppio del raggio di punta dell'inserto, altrimenti resterebbe la cresta tra un gradino e l'altro.

**Rifiuti comuni:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (la profondità di passata supera la portata del naso: ridurla); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (la sfacciatura è un arco, non una linea: un raggio di punta di questo valore è un punto matematico, e un punto non può sfacciare); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (niente da sfacciare: il piano di sfacciatura è alla sommità sia del pezzo sia del suo grezzo o al di sopra); "the facing ladder would run ... stations - the stepdown is far too fine ..." (la scala di sfacciatura avrebbe troppe stazioni: la profondità di passata è di gran lunga troppo piccola).

## Sgrossatura del profilo

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Vista laterale di passate di sgrossatura successive all'esterno di un profilo tornito.](../../../operation-paths.svg#ProfileRough)

**A cosa serve:** la sgrossatura del profilo esterno lungo una scala di gradini radiali, lasciando un sottile strato per una passata di finitura. Sceglierla prima della Finitura del profilo; scegliere Multi-passata per eseguire sgrossatura e finitura in un'unica lavorazione.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Altezze | Profondità di passata (strato radiale per gradino) | 0.5 |
| Altezze | Sovrametallo | 0.25 |
| Passate | Tolleranza | 0.05 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

L'utensile entra in penetrazione a un'estremità della finestra ed esce scorrendo dall'altra.

La Sgrossatura profilo accetta un pezzo di rivoluzione con un cono e spallamenti a squadra. Una generazione che rifiutava un modello di questo tipo perché le sue normali non avevano un asse di rotazione comune ora ricalcola il punto comune delle normali delle faccette entro la consueta tolleranza sulla distanza e usa il nuovo calcolo solo quando ogni contatto originale resta entro tale tolleranza. Le verifiche di appoggio e di rifiuto mantengono i loro limiti, e un pezzo con una grossa protuberanza fuori asse viene ancora rifiutato con un messaggio che la indica per nome.

**Rifiuti comuni:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (la profondità di passata supera la portata della punta: ridurre la profondità di passata); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (il sovrametallo indicato è materiale da asportare: il profilo vero e proprio spetta alla passata di finitura); "nothing to turn - the height window holds no length of the bar" (niente da tornire: la finestra di altezza non contiene alcun tratto della barra); "the roughing ladder holds no rung" (la scala di sgrossatura non contiene alcun gradino); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (la scala di sgrossatura avrebbe troppi gradini radiali: la profondità di passata è di gran lunga troppo ...).

## Finitura profilo

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Vista laterale di una passata di finitura lungo un profilo tornito.](../../../operation-paths.svg#ProfileFinish)

**A cosa serve:** una sola passata della punta dell'inserto lungo il profilo finito. Sceglierla dopo la Sgrossatura profilo (o dopo un grezzo già vicino alla quota).

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Passate | Tolleranza | 0.05 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

Non c'è profondità di passata: lo schema è una sola passata.

**Rifiuti comuni:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (la profilatura richiede un arco, non una linea: un raggio di punta di quel valore è un punto matematico, e un punto non può percorrere un profilo); "nothing to turn - the height window holds no length of the bar" (niente da tornire: la finestra di altezza non contiene alcun tratto della barra); "the turned profile has nothing to ride" (il profilo tornito non ha nulla da percorrere).

## Sgrossatura scanalatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Vista laterale di penetrazioni successive della lama attraverso una scanalatura.](../../../operation-paths.svg#GrooveRough)

**A cosa serve:** eseguire una scanalatura con una lama per scanalature, una penetrazione dopo l'altra, lasciando un sottile strato sulle pareti e sul fondo. Sceglierla al posto della Sgrossatura profilo dove il profilo è in sottosquadro (una scanalatura che un inserto a punta non può raggiungere); completare con la Finitura scanalatura.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Altezze | Profondità di passata | 0.5 |
| Altezze | Sovrametallo | 0.25 |
| Passate | Tolleranza | 0.05 |
| Avanzamenti | Avanzamento di penetrazione | 300 |

La larghezza della lama è il solco di taglio: la scanalatura viene eseguita con tagli centrati in posizioni distribuite nella finestra.

**Rifiuti comuni:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (la finestra è più stretta della lama: una scanalatura non può starci dove è stata richiesta); "a blade of width ... cuts no band ..." (una lama di quella larghezza non taglia alcuna fascia); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (il sovrametallo indicato è materiale da asportare: il fondo è il fondo; un sovrametallo negativo non esiste); "grooving needs a positive stepdown" (la scanalatura richiede una profondità di passata positiva); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (la scansione dei centri richiederebbe troppe passate: la lama è di gran lunga troppo stretta per la finestra).

## Finitura scanalatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Vista laterale delle penetrazioni della lama fino al fondo finito della scanalatura.](../../../operation-paths.svg#GrooveFinish)

**A cosa serve:** una penetrazione per ogni centro fino al fondo della scanalatura, senza sovrametallo. Sceglierla dopo la Sgrossatura scanalatura.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Passate | Tolleranza | 0.05 |
| Avanzamenti | Avanzamento di penetrazione | 300 |

**Rifiuti comuni:** i rifiuti relativi a finestra e lama della Sgrossatura scanalatura, e "nothing to groove - the height window holds no length of the bar" (nessuna scanalatura da eseguire: la finestra di altezza non contiene alcun tratto della barra).

## Troncatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Vista laterale di una traiettoria radiale di troncatura verso l'asse del mandrino.](../../../operation-paths.svg#Part)

**A cosa serve:** staccare il pezzo finito dalla barra con una lama per scanalatura, sul piano di troncatura. La scala scende per l'intera altezza della barra e l'ultimo gradino porta la punta sull'asse. Sceglierla per ultima.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z del piano di troncatura | 25 sopra la sommità del grezzo / base del modello |
| Altezze | Profondità di passata (avanzamento in profondità radiale per gradino) | 0.5 |
| Passate | Tolleranza | 0.05 |
| Passate | Il pezzo è | Pezzo di troncatura |
| Passate | Materiale sul retro | 0 |
| Avanzamenti | Avanzamento di penetrazione | 300 |
| Alimentatore di barre | Caricare la barra prima del taglio / Avanzamento barra | disattivato / Arresto dell'alimentatore |
| Alimentatore di barre | Scaricare il pezzo dopo il taglio / Trasferire al contromandrino | disattivato / disattivato |
| Alimentatore di barre | Budget del tastatore | Disattivato |

**The part is** seleziona quale parte è il pezzo finito. **Cut-off piece** conserva il pezzo di troncatura staccato dall'estremità libera. **Chuck piece** conserva il pezzo nel mandrino e taglia uno spezzone dall'estremità libera. L'intero solco di taglio resta sul lato dello scarto rispetto al piano di troncatura.

**Back stock** allontana l'intero solco di taglio dal piano di troncatura. Il pezzo conserva questa quantità di materiale sulla faccia di estremità per una successiva passata di sfacciatura. Con il valore zero la faccia laterale della lama si trova sul piano.

La scheda Alimentatore di barre non modifica alcun percorso dell'utensile: stabilisce che cosa segnala il programma post-processato in corrispondenza del taglio. **Transfer to sub-spindle** viene rifiutato al controllo di ammissione del programma su una macchina che non dichiara un secondo mandrino. Un **Probe budget** inserisce nel programma una misura del pezzo finito e blocca il post quando del materiale sporge dal modello oltre tale valore.

**Rifiuti comuni:** "nothing to part - the parting plane stands off the end of the bar" (niente da troncare: il piano di troncatura è fuori dall'estremità della barra); "nothing to part - the parting plane stands in the air past the bar's top" (niente da troncare: il piano di troncatura si trova nel vuoto, oltre la sommità della barra); "parting needs a positive stepdown" (la troncatura richiede una profondità di passata positiva).

## Filettatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vista delle passate di filettatura elicoidali sincronizzate su una barra in rotazione.](../../../operation-paths.svg#Threading)

**A cosa serve:** filettatura a punta singola di una filettatura modellata (una sezione a V di rivoluzione) con un inserto per filettare, in passate di profondità crescente. Ogni passata procede verso il mandrino.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Passate | Tolleranza | 0.05 |
| Passate | Passo | 2 |
| Passate | Profondità | 1.08 |
| Passate | Avanzamento in profondità | 0.4 |
| Passate | Senso | Destro |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

L'angolo della V deriva dall'utensile (il suo angolo di forma), non dalla lavorazione. La filettatura destra viene post-processata con M03; quella sinistra con M04, con l'inserto montato per la rotazione inversa. La filettatura viene post-processata con un numero di giri costante (G97).

**Repeat each depth**, disattivata per impostazione predefinita in Passes, ripete ogni passata di sgrossatura alla stessa profondità, sullo stesso fianco del filetto e con la stessa fase dell'elica. Non ripete le passate di finitura né le passate a vuoto sul fondo del filetto. L'uscita G32/G33 contiene le passate ripetute; i cicli G76 di Fanuc e Tormach PathPilot rifiutano l'opzione perché i loro cicli tagliano ogni profondità di sgrossatura una sola volta.

Con l'opzione del post Fanuc **G76**, il sovrametallo di finitura e il numero di passate a vuoto descrivono le passate verificate. La filettatura metrica predefinita ora scrive `R0.4`, invece di `R0`, per evitare una passata supplementare a piena profondità. G32 resta l'uscita predefinita. G76 rifiuta l'avanzamento in profondità alternato, una filettatura in una sola passata o un valore doppio dell'angolo del fianco del filetto diverso da 0, 29, 30, 55, 60 o 80 gradi. Rifiuta inoltre una sequenza di passate con parole arrotondate che non può corrispondere al numero di passate verificato. Si tratta di verifiche software; il comportamento del G76 Fanuc sul fianco del filetto richiede ancora una prova sul controllo numerico. Leggere il programma e confermare il ciclo del controllo numerico prima della lavorazione.

Il kernel di filettatura rifiuta, indicandone il nome, un passo, una profondità o un avanzamento in profondità che non sia finito e positivo, e un avanzamento o un avanzamento di penetrazione che non sia finito. Non scrive movimenti per questi valori.

**Rifiuti comuni:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (niente da filettare: nella finestra non c'è alcuna gola sotto la superficie della barra; la filettatura taglia un filetto MODELLATO); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (l'inserto è troppo largo per il passo: la V è più larga della scanalatura richiesta); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (una filettatura così profonda, su una barra con quel raggio di cresta, oltrepassa l'asse); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (la profondità della filettatura rientra nella sua tolleranza e la gola non si distingue dalla cresta: aumentare la profondità della filettatura o restringere la tolleranza); "the bar's axis stands ... degrees off the spindle ..." (l'asse della barra è inclinato rispetto al mandrino); "the thread would run more than ... turns ..." (la filettatura avrebbe troppi giri); "threading needs a positive pitch" (la filettatura richiede un passo positivo), oppure una profondità o un avanzamento in profondità positivi.

## Smusso

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Vista laterale di una passata di tornitura attraverso uno smusso modellato.](../../../operation-paths.svg#Chamfering)

**A cosa serve:** percorrere uno smusso già presente nel modello, a un angolo dichiarato, con un inserto per tornitura. Sceglierlo al posto della Finitura profilo per tagliare da solo un singolo cono modellato, entro una finestra stretta.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Passate | Tolleranza | 0.05 |
| Passate | Angolo rispetto al cilindro | 45° |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

**Rifiuti comuni:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (in questa finestra il modello non è uno smusso con l'angolo indicato: la sua superficie si scosta dal cono definito; modellare la faccia o restringere la finestra su di essa); "a chamfer of ... degrees is a face - facing is its own kind" (uno smusso con quell'angolo è una faccia piana: la sfacciatura è un tipo a sé); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (uno smusso con quell'angolo è un cilindro: questo tipo tratta solo coni).

## Conicità

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Vista laterale di una passata di tornitura lungo una conicità modellata.](../../../operation-paths.svg#TaperTurning)

**A cosa serve:** percorrere una conicità modellata tra due diametri dichiarati con un inserto per tornitura.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Passate | Tolleranza | 0.05 |
| Passate | Diametro inferiore / Diametro superiore | 20 / 16 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

I diametri sono un impegno che il modello deve rispettare entro la tolleranza.

**Rifiuti comuni:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (il modello non è il cono definito: la sua superficie si scosta dalla linea della conicità; sgrossare la barra in prossimità del cono o inserire il profilo del cono nel modello); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (quel diametro non è una misura valida: le estremità del cono stanno sull'asse o ...); "a taper that stands on the axis at both ends is a line, not a part ..." (un cono con entrambe le estremità sull'asse è una linea, non un pezzo).

## Multipassata

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Vista laterale delle passate di sgrossatura e di finitura lungo un profilo tornito.](../../../operation-paths.svg#MultiPassTurning)

**A cosa serve:** sgrossatura e finitura del profilo esterno in un'unica lavorazione: la scala della Sgrossatura profilo, poi le passate di finitura che si ripartiscono il sovrametallo. Sceglierla al posto della coppia Sgrossatura profilo più Finitura profilo quando un solo utensile esegue entrambe.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Passate | Tolleranza | 0.05 |
| Passate | Profondità di passata | 0.5 |
| Passate | Sovrametallo | 0.25 |
| Passate | Passate di finitura | 3 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

**Rifiuti comuni:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (una tornitura multipassata senza passata di finitura lascia il sovrametallo sul pezzo: il profilo spetta alla finitura); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (così tante passate di finitura sono una sequenza di lucidatura, non un programma di tornitura: il tipo pone un limite massimo alle scale); i rifiuti della Sgrossatura profilo relativi alla profondità di passata e al sovrametallo.

## Forma

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Vista laterale di un utensile di forma in penetrazione in una scanalatura curva.](../../../operation-paths.svg#FormTurning)

**Per:** realizzare a tuffo una forma modellata (una scanalatura di rivoluzione con fondo curvo) con un utensile di forma la cui bombatura rettificata le corrisponde. Sceglierla al posto di Groove Rough quando il fondo è un arco che l'utensile di forma porta su di sé.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Passate | Tolleranza | 0.05 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

Non c'è nessuna profondità da impostare: la definisce il modello, e la bombatura viene dall'utensile.

**Rifiuti comuni:** "nothing to form - no surface stands ... down from the bar in this window ..." (niente da sagomare: nessuna superficie si trova ... sotto la barra in questa finestra ...); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (una bombatura di raggio ... non è affatto un arco: un fondo piatto richiede una lama larga ...); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (una fascia larga ... è rettificata oltre la portata della propria bombatura ...: rettificare più stretto o con una bombatura meno profonda); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (la finestra contiene ... superfici sagomate: più di quante questo kernel ne programmi in una sola lavorazione; dividere la finestra); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (la bombatura in accoppiamento con l'avvallamento alla stazione ... si trova sull'asse o lo attraversa: è un foro, e i fori sono lavoro di barenatura).

## Alesatura

<!-- catalog:examples:start -->
**Casi di esempio**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Vista laterale di una sbarra di alesaggio che segue la parete di un foro esistente.](../../../operation-paths.svg#BoringTurning)

**Per:** la tornitura della parete interna di un foro che il pezzo ha già, con una sbarra di alesaggio che percorre la parete con la punta. Sceglierla per un diametro interno presente nel modello; dove il modello è pieno sull'asse, rifiuta, perché la barenatura non esegue forature.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Altezze | Distanza di sicurezza Z / Z superiore del pezzo / Z inferiore del pezzo | 25 sopra la sommità del grezzo / sommità del modello / base del modello |
| Passate | Tolleranza | 0.05 |
| Avanzamenti | Avanzamento / Avanzamento di penetrazione | 1200 / 300 |

La misura che il foro mantiene dipende dal raggio di punta della barra, impostato sull'utensile.

**Rifiuti comuni:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (niente da alesare: nella finestra non c'è il vuoto aperto di nessun foro: alla stazione ... l'asse è metallo pieno, e la foratura non è compito di questa lavorazione); "the window's bottom stands within the nose's reach of the hole's floor ..." (il limite inferiore della finestra si trova entro la portata della punta dal fondo del foro ...); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (il limite superiore della finestra si trova entro la portata della punta da un soffitto ...; abbassare la Z superiore al massimo a ...); "nothing to bore - the window holds no wall off the axis" (niente da alesare: la finestra non contiene nessuna parete distante dall'asse).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
