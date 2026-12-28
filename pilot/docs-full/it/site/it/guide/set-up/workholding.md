+++
title = "Bloccaggio del pezzo e dispositivi portapezzo"
description = "Morse da macchina utensile, piastre, accessori, mandrini autocentranti e dispositivi portapezzo importati, e come li trattano i controlli."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Un dispositivo portapezzo è acciaio che la macchina non deve urtare. CamCraft lo include nei controlli di collisione: il controllo che precede il post legge in tempo reale i dispositivi portapezzo, quindi un utensile o un portautensile che urterebbe una ganascia della morsa da macchina utensile o una brida viene rifiutato, indicandone il nome, prima che venga emesso qualsiasi programma. Modellare il bloccaggio del pezzo è ciò che rende una verifica degna di fiducia. Un dispositivo portapezzo non viene mai lavorato; una lavorazione la cui sorgente è un dispositivo portapezzo viene rifiutata.

Tutto ciò che segue si aggiunge nel nodo {{ <icon name="tree-fixture" /> }} **Fixtures** del piazzamento nel browser (ogni piazzamento contiene i propri) e ogni posizionamento o modifica è un unico passaggio di annullamento. Ogni azione ha anche uno strumento MCP, indicato sotto ciascun tipo.

## Morse da macchina utensile integrate

**Add built-in vise…** apre una finestra di dialogo con un elenco delle misure (larghezza delle ganasce) e un elenco **5-axis self-centering**. Una morsa da macchina utensile standard ha una ganascia fissa e una ganascia mobile; una morsa da macchina utensile autocentrante chiude entrambe le ganasce sul proprio centro, quindi il grezzo risulta centrato. **Place** la mette sulla macchina, adattata al grezzo del piazzamento: la finestra di dialogo mostra, prima del posizionamento, dove andrà la morsa da macchina utensile e di quanto si aprono le ganasce, oppure segnala che il piazzamento non ha ancora un grezzo (offre **Open the Stock page**). Con **Fit to the stock** selezionato, **Turn about Z (yaw)** accetta rotazioni di quarti di giro (`0`, `90`, `180` o `270` gradi), in modo che le ganasce serrino lungo Y o X; se il grezzo è troppo largo con la rotazione attuale e una rotazione di 90 gradi permetterebbe di farlo entrare, il messaggio di rifiuto indica quella rotazione.

Nella riga della morsa da macchina utensile, **Jaw opening** con **Set opening** modifica l'apertura e **Open to stock** chiude la ganascia mobile contro il grezzo. MCP: `add_builtin_vise` (con `turn_deg` facoltativo quando `fit_to_stock` è true), `set_vise`.

## Accessori

**Add accessory…** aggiunge parallele, un blocco 1-2-3, un blocco a gradini, una brida a staffa o una ganascia tenera, ciascuno generato da poche quote che si possono modificare in seguito. MCP: `add_accessory`, `set_accessory`.

Una ganascia tenera può partire da una di nove preimpostazioni standard: ganasce da 4 in di 4 x 2 x 1 e 4 x 1.5 x 1, una ganascia da 5 in di 5.2 x 2 x 1, ganasce da 6 in di 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 e 6 x 2.5 x 1, e ganasce da 8 in di 8 x 3 x 1 e 8 x 3 x 1.5 (lunghezza x altezza x spessore, in pollici). L'elenco è una comodità, non un catalogo di un fornitore. Una ganascia registra anche gli interassi dei suoi bulloni, la sua vite (testo semplice di non più di 40 caratteri) e il suo materiale, `aluminum` o `steel`. Gli interassi dei bulloni devono essere positivi e minori della larghezza della ganascia. Nulla legge ancora il materiale. Lo strumento MCP `add_accessory` accetta `preset`; `add_accessory` e `set_accessory` accettano `bolt_centres`, `screw` e `material`. I progetti meno recenti si caricano senza modifiche.

![Morsa da macchina utensile integrata da sei pollici che trattiene il grezzo su parallele, con percorsi dell'utensile di fresatura a spianare e contornatura che passano senza toccare le ganasce](../../../images/guide/workholding-vise-toolpath.png)

La stessa finestra di dialogo aggiunge un mandrino da tornio: un mandrino a 3 ganasce, un mandrino a 4 ganasce o un mandrino a pinza. Con **Fit to the stock** selezionata, il mandrino si chiude sul grezzo tondo del piazzamento, con la sua faccia sul lato inferiore del grezzo; la casella risulta già selezionata all'apertura quando il grezzo è tondo. Un mandrino a ganasce ha due scelte in più:

- **Grip**: **Outside** (le ganasce si chiudono sul pezzo) o **Inside (in a bore)** (le ganasce si aprono nell'alesaggio del pezzo; il diametro di presa è quello dell'alesaggio e le ganasce si estendono verso l'interno a partire da esso). Una presa interna viene collocata indicando la posizione, perché il grezzo non dichiara il proprio alesaggio.
- **Step height** e **Step depth**: ganasce a gradino. Il pezzo poggia sul gradino, quindi la faccia di un mandrino autocentrante adattato si trova sotto il grezzo di una distanza pari all'altezza del gradino. Lasciare entrambi a 0 per ganasce senza gradino.

## Piastre di fissaggio e morse da macchina utensile modulari

**Add fixture plate…** aggiunge una piastra a griglia (per attrezzaggio): dimensioni, passo dei fori, distanza del primo foro e filettatura. Le posizioni sulla griglia sono denominate come le celle di un foglio di calcolo. La riga di una piastra offre **Add mod vise pair…**: un blocco ganascia fisso e uno regolabile imbullonati ai fori scelti della griglia, con **Place pair**. **Edit jaw block…** ha **Set figures** e **Re-fit to stock**. Per una piastra importata è possibile rilevare la griglia. Le piastre integrate sono disegnate piene (fori riempiti), il che è il lato sicuro per i controlli. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Dispositivi portapezzo importati e libreria

**Import fixture…** legge un file mesh o STEP come dispositivo portapezzo. I passaggi per un modello di un fornitore (verifica delle unità, orientamento, posizionamento) si trovano nella [pagina sui dispositivi portapezzo dei fornitori](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** conserva un dispositivo portapezzo (chiede conferma prima di sostituire una voce con lo stesso nome) e **Insert from library…** ne colloca uno salvato in un altro piazzamento o documento. MCP: `add_fixture`.

Le finestre della libreria mostrano il file della libreria in alto e mantengono i pulsanti in una barra fissa in basso. **Save fixture to library** ha una casella di controllo per ciascun dispositivo portapezzo del piazzamento, una scelta **Placed by** (**Model origin** o **Bottom centre**) e un campo **Note** facoltativo. **Insert from library** elenca i dispositivi portapezzo salvati con il loro numero di sfaccettature e la nota, e richiede il riferimento (X, Y, Z e tre rotazioni) in cui va collocato il dispositivo portapezzo nel piazzamento. Le domande **Replace in the library** e **Delete from the library** si aprono sopra la finestra: un'eliminazione modifica il file della libreria e non può essere annullata. Il tasto Enter non risponde a nessuna delle due domande; fare clic su **Replace** o **Delete**, mentre Cancel o Escape mantiene aperta la finestra e chiude solo la domanda.

Collocare un dispositivo portapezzo dalla sua riga con **Place…** (X, Y, Z e imbardata) o con **Locate part…**, che accoppia una faccia o un vertice del pezzo a una faccia o un vertice del dispositivo portapezzo (da uno a tre accoppiamenti, per esempio un fondo, una ganascia e una battuta). Un posizionamento che porta il pezzo, o il grezzo, all'interno del dispositivo portapezzo genera un avviso che nomina entrambi e un punto vicino alla sovrapposizione. È un avviso, non un rifiuto, perché spesso una morsa da macchina utensile è disegnata chiusa su un pezzo nominale.

## Bloccaggio del pezzo in tornitura

Un mandrino autocentrante è un accessorio integrato (vedere sopra) oppure un dispositivo portapezzo importato o della libreria. Per un mandrino autocentrante, che ruota con il pezzo, lasciare deselezionata **Fixed (does not turn with the part)**. Selezionarla per una contropunta o una tavola, che resta ferma mentre un asse rotativo ruota il pezzo e viene controllata nel sistema di riferimento della macchina.

Un piazzamento per tornio o di fresatornitura (utensili motorizzati) ha anche **Workholding max rpm** nella pagina Setups (**Apply rpm** / **Clear rpm**), ossia il numero di giri massimo nominale del mandrino autocentrante o della pinza. Viene fatto rispettare in questo modo:

- La velocità di taglio costante (G96) è limitata al più basso tra i massimi della macchina, dell'utensile e del bloccaggio del pezzo.
- Una lavorazione a giri costanti (G97) che supera tale massimo viene rifiutata dal post, mai limitata senza avviso: il taglio è stato pianificato a quel numero di giri, quindi la correzione spetta all'utente.
- La rotazione del pezzo sull'asse C (utensili motorizzati) viene valutata confrontando la velocità C della macchina con il limite.

MCP: `set_workholding_max_rpm`.

Anche il corpo di un portautensile da tornio viene valutato rispetto al bloccaggio del pezzo del piazzamento: le ganasce del mandrino autocentrante, che ruotano con il pezzo, e le parti in acciaio che restano ferme, come una contropunta o una lunetta fissa. Quando un asse 4 che ruota il pezzo attorno a X esegue un'indicizzazione, il post controlla che il pezzo in rotazione non urti la faccia a cui è imbullonato il rotativo né i dispositivi portapezzo fissi lungo di essa. In caso di urto il post viene rifiutato indicando per nome l'elemento urtato, e le parti in acciaio ferme che il controllo di rotazione non riesce a leggere vengono indicate per nome come non valutate.

## Router e plasma

CamCraft non ha un modello di tavola a vuoto o a doghe. Per una lastra piana su un router, [Sheet job](@/guide/check-and-post/machines.md) indica la lastra, dove si trova il punto zero in Z (la sommità della lastra o il piano martire), di quanto il taglio passante può penetrare nel piano martire e la distanza di sicurezza dalle bride. I dispositivi portapezzo sono parti in acciaio da evitare, quindi una vite o una brida può essere modellata come dispositivo portapezzo importato o accessorio, e nulla tiene la lastra al posto dell'utente.

## Quando il grezzo cambia

Un dispositivo portapezzo viene adattato al grezzo una sola volta. Non si sposta quando in seguito si cambiano le dimensioni o la posizione del grezzo. Se una morsa da macchina utensile, le parallele, una piastra, un blocco o un mandrino autocentrante risultano allora staccati dal grezzo o vi penetrano, la scheda Issues indica quale e di quanto, e l'uscita del post-processore viene bloccata. Premere **Seat on the stock**, oppure **Part hangs here** se nulla sostiene il pezzo e le ganasce lo tengono. Quando il grezzo è uscito del tutto dall'unica morsa da macchina utensile o dall'unico blocco, la riga riporta la distanza: adattare di nuovo il dispositivo portapezzo al grezzo, oppure spostarlo lì. Anche un mandrino autocentrante che non può chiudersi sul nuovo grezzo, come su un blocco rettangolare, blocca il post: usare un mandrino autocentrante o un grezzo adatto, oppure rappresentare le ganasce reali con un dispositivo portapezzo importato. L'appoggio di un dispositivo portapezzo importato o disegnato non viene controllato qui: controllarlo personalmente.

## Dispositivi portapezzo appoggiati l'uno sull'altro

Sulla macchina un blocco o una morsa da macchina utensile poggia su ciò che ha sotto. Quando il modello mostra uno spazio vuoto tra un dispositivo portapezzo sotto il pezzo e il dispositivo portapezzo sottostante, quello inferiore sulla macchina si trova più in alto che nel modello, e un taglio potrebbe raggiungerlo. L'uscita del post-processore viene allora bloccata: "is modelled 2.000 mm over fixture ... and stands on nothing" (è modellato sopra il dispositivo portapezzo e non poggia su nulla). **Issues** mostra la stessa riga. Correggere le altezze con **Place…**. Se lo spazio vuoto esiste anche sulla macchina, premere **Gap is right**. Quella risposta vale solo per questa distanza: uno spazio diverso richiede una nuova conferma. Quando una mesh ha troppe facce per essere letta, il messaggio indica per nome ogni dispositivo portapezzo che non è stato valutato: prima di confermare, confrontare quelle altezze con la macchina. Il dispositivo portapezzo più basso poggia sulla tavola e non richiede risposta. Un perno, un bullone o un dado che è soltanto appeso nella piastra non sostiene nulla: il messaggio dice allora che il dispositivo portapezzo "rests only on" (poggia solo su) di esso, "which is not shown to stand" (il quale non risulta poggiare). Conta solo un contatto piano e orizzontale. Una barra tonda, un blocco a V o un cuneo "touches ... on a line or a slope only" (tocca solo lungo una linea o su un piano inclinato) oppure mostra una distanza, anche quando la sua altezza è corretta: confrontarlo con la macchina e premere **Gap is right**. Una brida con aria sotto non viene valutata. MCP: `confirm_fixture_gap`.

## Secondi piazzamenti

**New setup** con **Carry stock and WCS over** selezionata copia il grezzo e l'origine pezzo; riposizionare la copia per descrivere il nuovo bloccaggio. Un piazzamento la cui sorgente del grezzo è ciò che ha lasciato il piazzamento precedente legge i propri dispositivi portapezzo rispetto a quel corpo riportato. Una ganascia della morsa da macchina utensile o una brida che si trova dentro il materiale lasciato in piedi dal piazzamento precedente viene rifiutata: il dispositivo portapezzo del piazzamento "stands inside the stock carried from" (si trova dentro il grezzo riportato dal) piazzamento precedente, quindi spostare il dispositivo portapezzo o ricontrollare la presa.

Anche **Fit to the stock**, **Open to stock** e gli adattamenti dei paralleli, del mandrino autocentrante e della morsa da macchina utensile modulare usano quel corpo riportato. Quando il primo piazzamento ha spianato la faccia superiore e il secondo capovolge il pezzo, la morsa da macchina utensile si trova sotto il lato spianato e le ganasce si chiudono su ciò che sta tra di esse. Se una lavorazione del piazzamento precedente non è aggiornata, l'adattamento viene rifiutato con un messaggio che riporta il nome della lavorazione: generare prima la lavorazione, oppure collocare la morsa da macchina utensile in base alla posizione.

Una morsa da macchina utensile integrata in un piazzamento di questo tipo deve trovarsi in corrispondenza di quel grezzo. Il pezzo deve poggiare sul fondo della morsa da macchina utensile, o su paralleli che poggiano sul fondo, ed entrambe le ganasce devono toccarlo. In caso contrario, la scheda Issues indica che cosa non va e di quanto, il controllo del dispositivo portapezzo non viene superato e il post viene bloccato. Le risposte possibili sono due:

- **Seat on the stock** sposta la morsa da macchina utensile con i suoi paralleli e chiude le ganasce, in un unico passo di annullamento. Nulla si muove prima che lo si prema.
- **Part hangs here** dichiara che nulla sostiene il pezzo e che le ganasce lo tengono a questa altezza, per esempio perché sono stati tolti i paralleli. Vale solo per l'altezza. Quando il grezzo, le ganasce, i paralleli o la morsa da macchina utensile cambiano, CamCraft lo chiede di nuovo.

Un pezzo che poggia su una piastra, un blocco o paralleli senza una morsa da macchina utensile deve toccare uno di essi. Una brida o un arresto sulla piastra non cambia questa regola. Conta anche il fondo della sede di una ganascia tenera. CamCraft non controlla ancora su che cosa poggiano i dispositivi portapezzo: quando una morsa da macchina utensile o un blocco sta sopra una piastra con uno spazio vuoto in mezzo, il post avvisa di controllare tali altezze.

Quando il piazzamento precedente ha separato con il taglio il pezzo dalla sua cornice, viene tenuta solo la porzione che contiene il pezzo. La cornice è ancora nel grezzo del piazzamento: assegnare al piazzamento un proprio grezzo per serrare dove si trovava la cornice. L'appoggio di una morsa da macchina utensile importata non viene controllato, e il post lo segnala. Confrontare il modello con la macchina e premere **I checked the seat**: la riga scompare finché il grezzo, un pezzo o un dispositivo portapezzo non cambia. Una barra tonda coricata e tagliata in un piazzamento precedente ha la stessa risposta, perché i suoi fianchi tondi sono noti solo con un'approssimazione di circa mezzo millimetro. Ciò che si discosta di più viene bloccato, con l'indicazione della distanza. MCP: `seat_fixture`.

Le ganasce tenere per op 2 sono un accessorio nel secondo piazzamento. Vedere [Setups](@/guide/set-up/setups.md).

## Rifiuti comuni

| Azione eseguita | Cosa compare | Rimedio |
|---|---|---|
| Un utensile o un portautensile raggiunge un dispositivo portapezzo | la riga di errore della verifica, `<operation>: <hit>`, che indica il movimento e la parte in acciaio urtata | spostare il dispositivo portapezzo, oppure cambiare il percorso dell'utensile o l'utensile |
| Un dispositivo portapezzo non può essere valutato (una mesh aperta) | il dispositivo portapezzo viene valutato in base al suo parallelepipedo di ingombro, che in caso di errore tende a segnalare un urto | riparare la mesh, oppure accettare il parallelepipedo di ingombro |
| È stato collocato un dispositivo portapezzo all'interno del pezzo o del grezzo | avviso: il pezzo "would sit inside the fixture" (si troverebbe dentro il dispositivo portapezzo), oppure il grezzo "would sink into the fixture" (affonderebbe nel dispositivo portapezzo) | ricollocarlo o rifare l'accoppiamento |
| Post eseguito con un dispositivo portapezzo disegnato dentro il pezzo o nel grezzo non ancora tagliato | il dispositivo portapezzo "is drawn inside" (è disegnato dentro) il pezzo o il grezzo, con un punto | collocare il dispositivo portapezzo dove si trova sulla macchina, oppure correggerne le dimensioni, il modello o il grezzo |
| Dispositivo portapezzo di un piazzamento successivo disegnato in un grezzo che un piazzamento precedente può avere tagliato | "not checked for steel inside the work" (non controllato per parti in acciaio dentro il pezzo), con il dispositivo portapezzo e il grezzo | assicurarsi che il dispositivo portapezzo si trovi dove il grezzo è stato asportato con il taglio |
| Ganascia del mandrino autocentrante dentro il grezzo di un piazzamento riportato | il dispositivo portapezzo "stands inside the stock carried from" (si trova dentro il grezzo riportato dal) piazzamento precedente | spostare il dispositivo portapezzo |
| Un dispositivo portapezzo è modellato sopra uno spazio vuoto | il dispositivo portapezzo "is modelled N mm over fixture ... and stands on nothing" (è modellato N mm sopra un altro dispositivo portapezzo e non poggia su nulla) | correggere le altezze, oppure premere **Gap is right** in Issues |
| Morsa da macchina utensile adattata al grezzo prima che il piazzamento precedente ne spianasse il lato di appoggio | "the stock that 'NAME' leaves starts N mm over its floor" (il grezzo lasciato da 'NAME' inizia N mm sopra il fondo della morsa da macchina utensile) | **Seat on the stock** sulla sua riga in Issues |
| Il grezzo è stato modificato dopo l'adattamento della morsa da macchina utensile | "the stock starts N mm over the parallels" (il grezzo inizia N mm sopra le parallele), oppure "a jaw stands N mm off the stock" (una ganascia è a N mm dal grezzo) | **Seat on the stock** sulla sua riga in Issues |
| Adattamento al grezzo in un piazzamento le cui lavorazioni precedenti non sono aggiornate | il grezzo lasciato dal piazzamento precedente "is not known" (non è noto) | generare quella lavorazione, poi eseguire di nuovo l'adattamento al grezzo |
| G97 oltre il valore nominale del mandrino autocentrante | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (fa ruotare il pezzo a N giri, oltre il massimo di M del bloccaggio del pezzo del piazzamento 'NAME') | ridurre il numero di giri dell'utensile, oppure indicare il valore nominale reale del mandrino autocentrante |
| Rotazione sull'asse C oltre il valore nominale, o nessuna velocità C indicata | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (fa ruotare il pezzo sull'asse C oltre il massimo del bloccaggio del pezzo del piazzamento 'NAME'), oppure "the machine states no C rate" (la macchina non indica alcuna velocità C) | indicare il valore nominale reale del mandrino autocentrante o la velocità C della macchina |
| È stata modificata l'apertura di un dispositivo portapezzo importato | "is not a built-in vise (an imported fixture has a fixed shape)" (non è una morsa da macchina utensile integrata: un dispositivo portapezzo importato ha una forma fissa) | modellare l'apertura che si userà, oppure usare una morsa da macchina utensile integrata |
| Un limite inferiore a 1 rpm o superiore al tetto massimo | "a workholding maximum must be at least 1 rpm" (il massimo del bloccaggio del pezzo deve essere di almeno un giro al minuto) | digitare un valore nominale reale |

## Omesso

La lavorazione delle ganasce tenere e le punte della contropunta non hanno un proprio modello in CamCraft. Una sporgenza inferiore alla profondità di una morsa da macchina utensile si manifesta solo come urto del portautensile o dell'utensile contro la ganascia, non con un messaggio specifico.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
