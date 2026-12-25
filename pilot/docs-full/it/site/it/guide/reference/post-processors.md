+++
title = "API dei post processor"
description = "Il manifest, gli hook, i record, le funzioni ausiliarie e la procedura di debug dei file .cps."
weight = 8
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Un post CamCraft è un semplice file JavaScript con estensione `.cps`. Il motore lo valuta una volta, poi ne richiama gli hook per ogni record in ingresso. Non ci sono import, chiamate al file system né connessioni al controllore. Usare questo riferimento per esaminare un post caricato tramite **Load post (.cps)**.

Questa pagina descrive il formato proprio di CamCraft. Le sue fonti sono `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` e `crates/post/src/post/`. Il codice definisce il comportamento attuale.

## Manifest

Impostare i valori del manifest al livello principale, prima degli hook. I flag booleani di capacità devono essere `true`. Impostarlo solo dopo che il post implementa e verifica quel comportamento. Una dichiarazione non implementa il supporto del controllore.

| Proprietà | Valore e scopo |
|---|---|
| `description` | Nome del post leggibile dall'utente, usato anche nei rifiuti. |
| `vendor` | Testo con l'autore o il fornitore. I nuovi post del progetto usano `"Camcraft"`. |
| `legal` | Testo legale o di provenienza. |
| `certificationLevel` | Metadati descrittivi di compatibilità; non certificano la sicurezza della macchina. |
| `minimumRevision` | Metadati descrittivi di revisione; non selezionano la semantica del motore. |
| `extension` | Suffisso dei file di output, ad esempio `"nc"`, per i nomi di file generati dall'app. La CLI autonoma usa il percorso di output indicato esplicitamente. |
| `setCodePage` | Assegnazione di metadati di compatibilità usata dai post esistenti; non configura un codificatore dell'output. |
| `capabilities` | Maschera numerica: 1 per la fresatura, 2 per la tornitura. L'app la usa per stabilire quale mandrino è comandato dal post. |
| `serves` | Stringa o array con il tipo di macchina: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. I post integrati hanno anche un'identità nel registro. |
| `programUnits` | Unità di programma supportate, normalmente `"mm inch"` o `"mm"`. Una richiesta in pollici richiede `inch`. |
| `endUnits` | Parole per le unità, ad esempio `"G20 G21"` o `"G700 G710"`; `"note"` consente invece una nota. Obbligatorio per l'opzione EndUnits. |
| `coolantModes` | Legge `Coolant` e scrive il codice macchina del refrigerante selezionato. Senza di essa, le richieste diverse da flood (a getto) vengono rifiutate. |
| `afterModes` | Implementa `AfterOperation`, compresi gli arresti o i movimenti di ritorno a casa-base richiesti e gli arresti per il cambio di piazzamento. |
| `liveTooling` | Implementa la lavorazione radiale con utensili motorizzati con angoli C del mandrino. |
| `partInSpindle` | Scrive su una fresatrice una sezione con il pezzo nel mandrino: il `G43 H` del grezzo, l'origine pezzo della stazione sulla tavola e `M3` o `M4`, nessun cambio utensile e X come raggio. |
| `axisInversion` | Implementa il flusso X/Y specchiato del motore, comprese le modifiche agli archi e alla compensazione. Necessaria anche per i ribaltamenti del sistema di coordinate pezzo. |
| `probeAxisInversion` | Implementa la tastatura verificata su assi macchina specchiati. |
| `threadHands` | Legge `SpindleDirection` e scrive il senso di rotazione del mandrino richiesto dal senso della filettatura. |
| `workOffsetIndex` | Riceve `WorkOffset` come numero che parte da 1. Senza, le origini pezzo 1–6 arrivano come `G54`–`G59`. |
| `workOffsetMax` | Numero più alto di origine pezzo supportato; il valore predefinito è 6. Una dichiarazione valida è un numero intero da 1 a 1000. |
| `failOnWarning` | `true` rifiuta l'intero programma se il motore o lo script segnala un avviso. |
| `continuousThreading` | Implementa le discese di rottura truciolo come un'unica catena sincronizzata. Il manuale del controllo numerico deve prevedere la sincronizzazione tra blocchi consecutivi. |
| `taperThreading` | Legge `TaperThread` e il valore `Taper` della filettatura (variazione di diametro per unità di lunghezza lungo la filettatura) e scrive una filettatura conica con le parole di conicità del controllo numerico (passate `G32 X Z F`, oppure la parola `R` di `G76`, sul post per tornio Fanuc). Senza, una filettatura conica viene rifiutata e non viene mai emessa come cilindrica. |
| `rotariesBeforeTraverse` | `true` indica che lo script porta gli assi rotativi nella posa di ogni sezione alla Z di sicurezza, prima del primo spostamento in X/Y. Il controllo del primo spostamento valuta allora il pezzo nella posa propria della lavorazione. Senza, il controllo valuta ogni posa che il programma precedente può lasciare. Lo script di un utente che lo dichiara riceve una nota sulla traiettoria. |
| `uprightReturn` | `true` indica che lo script esegue il ritiro a un'altezza di sicurezza e porta gli assi rotativi a zero all'inizio di ogni sezione che segue una sezione inclinata, prima del suo primo spostamento in X/Y. Senza, il motore rifiuta, indicandola per nome, una sezione che inizia senza un angolo dichiarato dopo una sezione che ha lasciato un asse rotativo fuori dallo zero. |
| `uprightReturnModel` | Nome del modello di macchina per cui vale `uprightReturn`, per uno script che scrive un asse rotativo su un solo modello di macchina, per esempio `"FluidNC 4-axis"`. Su qualsiasi altra macchina il motore considera lo script come uno che non dichiara `uprightReturn`. Senza, la dichiarazione vale su tutte le macchine. |
| `traverseAtAxisTop` | `true` indica che lo script, in ogni sezione, esegue il ritiro dell'asse utensile fino all'estremità superiore della sua corsa, si ferma affinché l'operatore controlli l'altezza della punta e la traiettoria X/Y, esegue il primo spostamento in X/Y a quella quota superiore e poi scende alla partenza programmata lungo la colonna del punto iniziale. Al momento del post-processing, il controllo del primo spostamento confronta allora l'altezza di sicurezza con la sommità del grezzo e solo con i dispositivi portapezzo presenti in quella colonna. Senza, il controllo confronta l'altezza di sicurezza con ogni dispositivo portapezzo del piazzamento. Questa dichiarazione viene considerata valida solo se proviene da un post fornito con il prodotto: lo script di un utente viene letto senza di essa. Il post Heidenhain Klartext la imposta. |
| `manualToolChange` | Elenco delle modalità di cambio utensile manuale per le quali lo script scrive un arresto, in modo che l'operatore possa controllare ogni cambio utensile, per esempio `["manual-retract-top"]`. Le modalità sono quelle di `tooling.tool_change` della macchina: `manual` e `manual-retract-top`. Se la macchina dichiara una modalità manuale che lo script non elenca, il motore la rifiuta prima che venga eseguito un hook, indicando nel messaggio la modalità, il post e la macchina. Uno script che elenca una modalità può anche rifiutare ogni macchina su cui la sua sequenza di arresto non è stata verificata, perché il ritiro e l'arresto dipendono dai parametri della macchina. |
| `trunnionInverseKinematics` | `true` indica che lo script elabora una sezione simultanea a 5 assi su una macchina tavola-tavola AC senza RTCP (`controller.rtcp: false`). Il motore risolve ogni blocco nelle coordinate macchina `X Y Z A C` (B è 0) e assegna a ogni blocco in avanzamento il suo avanzamento a tempo inverso come `InverseTimeFeed` (min^-1, per G93; null su un movimento rapido e sul primo blocco di posizionamento). `FeedRate` rimane in mm/min. Il motore rifiuta, indicandolo per nome, un arco, un ciclo fisso, la compensazione raggio utensile, un record di tastatura, di filettatura, di torcia o di getto, una geometria della culla incompleta e una posa risolta fuori dalla corsa lineare dichiarata. Senza, lo script riceve il flusso invariato. |
| `trunnionDatum` | `true` indica che lo script legge il montaggio della culla del piazzamento (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, ciascuno `X Y Z` in mm) e scrive ogni blocco della sezione a partire da quel punto di riferimento del pezzo. Un PARAM assente mantiene il valore predefinito: `A.pivot` del file macchina, uno scostamento pezzo nullo, il punto di riferimento sul centro del piatto C. Senza, il motore rifiuta, indicandola per nome, una sezione che dichiara uno dei tre. Fa eccezione una sezione simultanea elaborata dal passaggio `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (valore predefinito) oppure `"crlf"`: la terminazione di ogni riga di programma. Il motore la legge dopo `onClose`, quindi `onOpen` può impostarla in base a un'opzione dichiarata. Gli altri valori vengono rifiutati, indicandoli per nome. |
| `linearizeArcs` | `true` scrive ogni record di arco come corde rettilinee tramite `onLinear`, per un controllo numerico senza G2/G3. La freccia della corda è `chordTolerance` (mm, 0.01 se non dichiarata). Il motore legge entrambi dopo `onOpen`; un valore di `chordTolerance` che non sia un numero positivo viene rifiutato, indicandolo per nome. |
| `explains` | `"paren"` oppure `"semi"`. Il post deve aggiungere `explain(...)` ai propri blocchi. |
| `commentMax` | Lunghezza massima del commento esplicativo, delimitatori compresi; il valore predefinito è 60. Deve essere un numero intero da 8 a 255 quando Explain è attivo. |
| `explainWords` | Significati facoltativi del dialetto: un testo, `""` per omettere un significato, oppure `{said: "...", takes: "S"}` per includere una parola con valore. |
| `explainTool` | `"station-offset"` per le parole utensile da tornio come T0101; altrimenti usare l'interpretazione utensile condivisa. |
| `declaredOptions` | Opzioni tipizzate mostrate dall'host e accettate tramite CLI, MCP e script. Vedere sotto. |
| `wireEdm` | Implementa le sezioni a filo, compresa la relativa condizione EDM. |
| `floatingTapping` | Implementa la maschiatura con portamaschio flottante richiesta esplicitamente. Non trasforma la maschiatura rigida in maschiatura flottante. |
| `tapChipBreak` | Scrive gli incrementi di una maschiatura con rottura truciolo (un ciclo di maschiatura con `Q` maggiore di zero) in un ciclo che mantiene sincronizzati il mandrino e l'avanzamento, oppure la rifiuta indicandola per nome. Senza, una maschiatura con rottura truciolo viene rifiutata. Solo il post Fanuc la imposta: `Q` su `G84` dopo `M29 S`, con la sua opzione **Rigid tap M29 before G84** attiva. |
| `fineBoring` | Implementa un ciclo di alesatura fine con il relativo spostamento laterale misurato. |
| `millSpindleReverse` | Implementa M04 per un utensile di fresatura con taglio sinistro. |
| `leftHandTapping` | Legge `TapHand left` e scrive un ciclo di maschiatura sinistra (G74 sotto M04 sul post Haas). Senza, un maschio sinistro viene rifiutato. |
| `wcsRotation` | Implementa la rotazione del sistema di coordinate pezzo lato controllo numerico. Anche la macchina deve dichiarare il supporto della rotazione delle coordinate. |
| `toolChangeMacros` | Stringhe NC facoltative `{before: "...", after: "..."}` attorno al primo cambio utensile e a ogni numero utensile diverso. I numeri utensile ripetuti richiamano comunque l'hook. |

Definire `workOffsetName(n)` per mostrare nell'interfaccia utente il nome che il controllo numerico dà all'origine pezzo indicizzata `n`. È una funzione di supporto per la visualizzazione, non un hook di movimento. Un piazzamento con pezzo nel mandrino elabora ogni sezione sull'origine pezzo della stazione sulla tavola del suo utensile, non sulla posizione di origine pezzo del piazzamento. Il rifiuto di un'origine pezzo ruotata indica per nome la parola di quella stazione. La simulazione NC fa lo stesso per un piazzamento attivo con pezzo nel mandrino: un programma che dichiara una parola di stazione viene rifiutato indicandone il nome (la parola, l'utensile sulla tavola e il piazzamento; un'origine fornita dal chiamante non annulla il rifiuto), e una parola che nessuna stazione in uso dichiara viene rifiutata come mancata corrispondenza che indica le parole di stazione. Il post dispone tale sezione sul meridiano XZ e specchia una stazione `+X`, che il riferimento della simulazione non può invertire. Il codice G generato non cambia. Un'origine pezzo ruotata su un piazzamento con pezzo nel mandrino viene rifiutata con la relativa motivazione: la sezione della stazione sulla tavola è la posizione del pezzo vista dall'utensile sulla tavola e non comporta alcuna rotazione del sistema di coordinate pezzo. Anche la simulazione NC rifiuta un sistema di coordinate pezzo ruotato, perché mappa solo un sistema di coordinate pezzo in squadro (un'origine e il segno di un asse, senza rotazione).

Se `serves` non è dichiarato, i lavori plasma o EDM non sono ammessi. Sulle altre macchine, l'app controlla inoltre se il post usa un dialetto di fresatura o di tornitura.

Ogni voce di `declaredOptions` ha un `type` e un `default` corrispondente. I tipi sono `boolean`, `integer`, `number`, `string` e `enum`. I campi facoltativi sono `title`, `description`, `group`, `min` e `max`. Un enum richiede `choices` non vuoto: stringhe o oggetti `{id, title}`. Per esempio: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Il post legge il valore risolto come `postOptions.pauses`. I nomi delle opzioni dell'host, tra cui `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` e `BetweenSetups`, sono riservati.

## Ordine degli hook e argomenti

L'inizializzazione carica lo script, convalida le opzioni e le trasformazioni di coordinate supportate, quindi pubblica `machine`, `program`, `programTools` e `postOptions`. Richiama `onOpen()` una volta. I record vengono poi eseguiti nell'ordine del flusso. La tabella descrive eventi, non l'obbligo di richiamare ogni riga. `onClose()` viene eseguito una volta dopo l'ultimo record.

| Evento | Hook e argomenti |
|---|---|
| Inizio programma | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Un parametro `SpindleSpeed` richiama poi `onSpindleSpeed()` senza argomenti. |
| `TOOL` | `onToolChange(number, name)`, all'interno delle eventuali macro di cambio utensile. |
| Inizio e fine sezione | `onSection()` e `onSectionEnd()`. L'etichetta non è un argomento. |
| Movimento | Prima `onCommand(name)`: `Rapid`, `Linear` o `Circular`; poi `onRapid()`, `onLinear()` o `onCircular()`. Una penetrazione usa `onPlunge()` se definito, altrimenti `onLinear()`. |
| Ciclo | `onCommand("Drilling")`, poi `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` per un tempo di sosta positivo, e `onCycleEnd()`. |
| Avviso | `onComment(text)`. Rimane un avviso conteggiato anche se l'hook non emette nulla. |
| Compensazione | `onRadiusCompensation(side)`, dove side è `left`, `right` o `off`. |
| Inizio e fine del ciclo di filettatura | `onThreadCycle()` e `onThreadCycleEnd()`. Seguono comunque le passate di movimento esplicite; un post con ciclo nativo deve filtrare da sé quelle passate. |
| Movimentazione del pezzo | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Richiesta di misura | `onProbe()`. È distinto dal movimento di tastatura. |
| Movimento e risultato di tastatura | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Intestazione plasma e torcia | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marcatura | `onMark()`: un segno nel punto in cui è terminato l'ultimo record di movimento, sotto un'intestazione `PLASMA` che indica `MARK<ms>`. `properties.MarkDwell` è il tempo in secondi. `properties.MarkHead` è `torch` o `marker`; per `marker`, `machine.markingHead` fornisce `dx`, `dy` (mm), `on` e `off`, oppure è `null` quando il file macchina non indica alcuna testa di marcatura. Il motore rifiuta un `MARK` quando lo script non ha `onMark`, quando nessuna intestazione indica il tempo di sosta, o quando la torcia è accesa. |
| Blocco THC del plasma | `onThcOff()` attiva il blocco del controllo dell'altezza prima del primo movimento a cui il blocco si applica. `onThcOn()` termina il blocco dopo l'ultimo movimento a cui si applica. Nessuno dei due hook riceve argomenti. |
| Tempo di sosta della torcia plasma | `onTorchDwell(seconds)`: la torcia accesa resta ferma per `seconds` (da 0.001 a 60) nel punto in cui è terminato l'ultimo record di movimento: il tempo di sosta della regola degli spigoli su uno spigolo vivo. Il motore rifiuta un `DWELL` quando lo script non ha `onTorchDwell` o quando nessuna torcia è accesa. |
| Segnale plasma con nome | `onSignalOn()` attiva il segnale prima del primo movimento a cui il segnale si applica. `onSignalOff()` lo termina dopo l'ultimo movimento a cui si applica. Nessuno dei due hook riceve argomenti; il nome è in `properties.Signal`. |
| Getto del taglio ad acqua | `onJetOn()` e `onJetOff()`: il getto si apre prima del record di movimento successivo e si chiude dopo quello precedente, sotto l'intestazione `WATERJET` della sezione. |
| Fine del programma | `onClose()` |

Solo il valore letterale `false` restituito da `onCommand` esclude quel movimento o ciclo. Il motore conta i record esclusi e li mostra nella traccia. Un movimento escluso non sposta la posizione del motore: il record successivo parte dall'ultimo punto scritto dal programma. Un ciclo escluso fa comunque partire la catena successiva dal foro (X, Y, R). Un programma con un record escluso è incompleto. L'app lo rifiuta e non scrive alcun file; il messaggio di rifiuto riporta il conteggio e ogni `message()` del post. Anche lo strumento `post` lo rifiuta, a meno che non si indichi `--allow-swallowed`. Gli hook del ciclo di vita, compresi gli eventi di tastatura e della torcia, non passano da `onCommand`. La maggior parte degli hook può mancare, ma il motore rifiuta la mancanza degli hook per la compensazione, la tastatura protetta o il comando della torcia quando si presentano tali record. I blocchi THC e i segnali con nome richiedono entrambi gli hook della rispettiva coppia e una torcia accesa. Ogni altro comportamento non supportato deve chiamare `message()` con una causa chiara.

## Record di input

Il flusso `.cnc` inizia con `; HSMW-CNC v1`. Senza questa intestazione il parser accetta il formato legacy `.cl`. La geometria usa micrometri interi; gli avanzamenti usano mm/min moltiplicati per 1000; le parole degli assi rotativi usano millesimi di grado. Gli hook ricevono millimetri, mm/min, gradi e secondi. Il parser riporta i marcatori di ciclo legacy nell'ordine del programma prima di assegnare gli indici dei record per la traccia.

| Record | Contenuto |
|---|---|
| `PARAM name value` | Valore con nome; le stringhe possono contenere spazi. I valori reali usano sei cifre decimali nel writer. |
| `WARN text` | Avviso di verifica, conteggiato e passato a `onComment`. |
| `TOOL number name` | Numero utensile di libreria, a partire da 1, e relativo nome. |
| `SECTION label` / `ENDSECTION` | Inizio e fine della lavorazione. |
| `Rapid X i Y i Z i` | Punto finale assoluto del movimento rapido. |
| `Feed X i Y i Z i F i` | Punto finale assoluto del movimento in avanzamento e avanzamento. |
| `Plunge X i Y i Z i F i` | Punto finale assoluto della penetrazione e avanzamento. |
| `Arc CW` o `Arc CCW`, seguito da XYZ/F e da due parole di centro | `I J` seleziona XY, `I K` seleziona XZ, `J K` seleziona YZ. I centri sono assoluti, nonostante il nome della proprietà `IJKIncrement`. |
| Suffisso di movimento `A i B i C i` | Angoli utensile comandati. Servono a posizionare la punta; non implicano la compensazione del punto di rotazione. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Ciclo fisso. R è l'altezza di ritiro, ENTRY l'altezza di ingresso, Q l'incremento di foratura (peck), P il tempo di sosta in millisecondi, AT il punto di ancoraggio della catena. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Attiva o annulla la compensazione al movimento successivo. Senza WEAR la traiettoria che segue è il contorno del pezzo; con WEAR è la traiettoria del centro fresa. |
| `THREAD …` / `THREAD END` | Descrizione del ciclo di filettatura nativo attorno alle passate esplicite. Le parole obbligatorie sono elencate di seguito. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Movimentazione del pezzo; le stazioni di trasferimento sono numerate a partire da 1. |
| `PROBE i` | Richiesta di tolleranza di misura. |
| `GUARD x y z F feed` | Posizionamento protetto della sonda, con arresto al contatto. |
| `TOUCH x y z EXPECT x y z F feed M index` | Destinazione della sonda, punto di scatto previsto, avanzamento e indice di misura. Usare `-` se non c'è misura. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Arretramento incrementale dopo uno scatto della sonda, punto finale previsto e avanzamento. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Risultato della sonda: impostare l'origine pezzo n (0–5) oppure solo confermare. Ripetere i gruppi AXIS per gli assi misurati. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Solco di taglio, altezze, ritardo, compensazione e modalità di avanzamento della sezione. Altezze e ritardo non indicati sono gestiti dall'automazione del controllore. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, facoltativamente `PARENTid SMALLfactor` | Inizia un contorno; SMALL è un fattore di avanzamento moltiplicato per 1000. |
| `TORCH OFF Cid` | Termina lo stesso contorno. Non è consentito alcun movimento rapido mentre la torcia è accesa. |
| `MARK` | Un segno (una bulinatura di centraggio) alla fine del record di movimento precedente. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Blocco dell'altezza della torcia plasma e segnali con nome. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Intestazione di una sezione di taglio ad acqua, prima della relativa `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Apre o chiude il getto per un contorno. |
| `START X i Y i Z i` / `END` | Marcatori di posizione legacy, elaborati senza alcun hook. |

I tipi di ciclo sono `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` e `FINEBORE`. Il parser accetta anche parole con chiave unite o separate, come `X1000`, `X 1000`, `X:1000` o `X=1000`. I record di filettatura richiedono `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; i flag facoltativi sono `ALT 1`, `REP 1`, `DIP 1` e `AIR 1` (l'avanzamento in profondità in rapido del ciclo avviene a vuoto, fuori dal materiale). LEAD è un valore decimale in millimetri; ANGLE è in gradi. Le altre parole geometriche sono in micrometri. HAND è `right` o `left`.

## Proprietà disponibili per gli hook

`properties` (anche `W`) contiene i parametri accumulati e i valori del record corrente. Controllare i valori facoltativi prima di usarli. Le parole degli assi rotativi mancanti sono assenti, non pari a zero. Sottrarre `OriginX/Y/Z` dalle posizioni assolute per l'output riferito all'origine pezzo. Non sottrarre l'origine dagli incrementi. Il motore applica le trasformazioni dichiarate del sistema di coordinate pezzo e degli assi macchina prima degli hook.

| Proprietà | Significato |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punto prima del record e relativo punto finale, in mm. Per un ciclo, XYZ è il centro XY e il fondo Z. |
| `A`, `B`, `C` | Angoli comandati facoltativi, in gradi. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Oggetto del centro assoluto `{I,J}`, `{I,K}` o `{J,K}`; piano `XY`, `XZ`, `YZ`; direzione `CW` o `CCW`. |
| `FeedRate` | Avanzamento in mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identità e geometria dell'utensile. Il raggio di arrotondamento sugli spigoli è incluso solo se positivo. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; richieste facoltative del mandrino `reverse`; lavorazione facoltativa con utensile motorizzato `radial`. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indice dell'origine pezzo o parola G legacy, e origine del piazzamento in mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Limiti del grezzo e raggio di ingombro in tornitura, in mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Lettere X/Y invertite; imbardata del sistema di coordinate pezzo in gradi; modalità di rotazione `bake` o `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Richiesta di refrigerante, azione di fine sezione e nome del piazzamento successivo per un cambio di piazzamento. Un refrigerante non indicato equivale a getto (flood); un'azione non indicata equivale a continuare. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Altezze della sezione in mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identità e commenti; l'orientamento 1–9 dell'utensile da tornio definisce anche il punto di riferimento della punta per le sezioni di tornitura interessate. |
| `command` | Nome dell'evento di movimento o del ciclo di vita. |
| `Advance`; `From`, `To`; `Tolerance` | Avanzamento al carico in mm, stazioni di trasferimento, tolleranza di misura in mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Lato, raggio in mm e `control` o `wear`. |
| `CycleType`, `TappingMode` | Intento del ciclo; FLOATINGTAP diventa `TAP` con `floating`, mentre TAP usa `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Altezze di ritiro/inserimento del ciclo, incremento di foratura (peck) in mm, tempo di sosta in secondi, avanzamento; l'avanzamento del ciclo legacy può essere null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Avanzamento della catena espansa e Z minima; spostamento laterale della barenatura fine. Possono essere null se non disponibili. |
| `LinearMovementIncludeOpts` | `{L:[1]}` per le penetrazioni. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Punto finale e quote del ciclo di filettatura. Gli angoli sono in gradi, le lunghezze in mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Valori booleani del ciclo di filettatura. Anche un PARAM precedente può indicare ChipBreakDips. |
| `SetWorkOffset` | Destinazione del risultato della sonda: **a base 0**, 0–5 per G54–G59; -1 non ne imposta nessuna. È diverso da WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Punto di scatto nominale in mm del contatto della sonda, avanzamento di tastatura in mm/min e indice di misura (-1 se nessuno). Anche il movimento protetto della sonda usa Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Arretramento incrementale in mm durante il ritiro della sonda. Il suo punto EXPECT aggiorna la posizione registrata dal motore del post. |
| `Axes` | Array dei risultati della sonda di `{Axis, Expected, Measures}`: lettera dell'asse, coordinata prevista in mm e indici di misura. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Solco di taglio in mm; `control`/`computer`; altezze in mm e ritardo in secondi, facoltativi; `auto`/`stated`; direzione invertita. Cancellati a ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id del contorno della torcia, `outer`/`inner`/`open`, contorno padre e fattore di avanzamento, entrambi facoltativi. |
| `EdmCondition`, `WireSide` | Id della condizione del filo e commento `die`/`punch`. I movimenti del filo descrivono la traiettoria del centro del filo. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Condizione dell'elettroerosione a tuffo, pickup in mm, tipo e raggio di orbita. L'attuale post per elettroerosione a tuffo rifiuta un'orbita. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Conicità in gradi, spostamenti della guida superiore in mm, oppure descrizione dell'abbinamento a 4 assi. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Conicità con parola angolare: `angle`, `mitre`/`cone`, Z del piano programmato, angolo con segno. Sostituiscono U/V dove applicabile. |

## Variabili globali e funzioni di supporto del preludio

`currentPosition` è la posizione `{X,Y,Z}` prima del record di movimento corrente. `program` contiene `{number, numbered, comment}`; `programNumber` è lo stesso numero. Il numero predefinito è 1; il commento predefinito è vuoto. `programTools` è un array di `{number, name, diameter, kind}` per le intestazioni. `postOptions` contiene le scelte dell'host e le opzioni dichiarate risolte. Usare `postOptions.Units` (`mm` per impostazione predefinita) per l'unità del programma. Per l'output in pollici, dividere lunghezze e avanzamenti per 25.4 e scrivere la modalità di unità prima del movimento. `machine.units` descrive le unità proprie del file macchina.

`machine` fornisce nome/modello, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` e `safeRetractZ`. Il tipo di macchina e i dati EDM sono inclusi quando applicabile. Un'altezza di ritiro sconosciuta è null. Non presumere mai che Z0 macchina sia sicuro. L'output RTCP richiede il supporto geometrico della macchina.

| Funzione di supporto | Comportamento |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Aggiunge a una riga in sospeso. writeWord ignora null, undefined e le stringhe vuote. |
| `writeln(s)` | Aggiunge e scarica la riga in sospeso non vuota. |
| `writeBlock(...parts)` | Scarica una riga in sospeso, unisce con spazi le parti non vuote ed emette un blocco. |
| `writeAddress(letter, value, dp)` | Aggiunge una lettera e il numero formattato; ignora i valori null/undefined. Non aggiunge uno spazio. |
| `writeComment(s)` | Emette le parentesi; sostituisce con spazi le parentesi interne e i caratteri di controllo. |
| `writeBlankLine()`; `linesWritten()` | Emette una riga vuota; scarica e restituisce il numero di righe di output. |
| `getProperty(k)`; `setProperty(k,v)` | Legge o modifica l'oggetto delle proprietà correnti. |
| `message(s)` | Aggiunge un avviso. Non emette testo NC e impedisce la scrittura da parte dell'app. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Decimali fissi con gli zeri finali rimossi; 3 decimali per impostazione predefinita. I numeri non validi diventano `"0"`; convalidarli prima. Queste funzioni non convertono le unità. |
| `formatFeed(v)` | Arrotonda a un intero un avanzamento finito positivo; i valori non validi o non positivi diventano `"0"`. |
| `setLanguageVersion(v)` | Accettato e ignorato. |
| `explain(...words)` | Commento di spiegazione, o testo vuoto quando Explain è disattivato. Accetta anche un array. Il post deve aggiungerlo. |
| `rotaryRate(letter)` | Limite di avanzamento dell'asse rotativo della macchina, con ripiego sul limite del rapido, in gradi/min; 0 se non indicato. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Limita l'avanzamento in base alla lunghezza lineare in mm e alle coppie `[degrees, degrees/min]`. La modalità è `composite` o `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Restituisce `{feed,capped}` o `{refuse:text}` per la geometria postprocessata. prev contiene gli angoli precedenti; step e origin descrivono l'arrotondamento dell'output. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Rilegge l'avanzamento arrotondato in mm/min; produce una parola F limitata e arrotondata in modo prudente, o testo vuoto al di sotto del minimo utilizzabile. |

Il motore possiede il buffer di output `OUT`, la riga in sospeso `LINE` e l'array degli avvisi `MESSAGES`. Usare le funzioni di supporto anziché modificare direttamente questi buffer. La funzione predefinita `onComment` riporta il testo così com'è. Gli hook predefiniti di pezzo scrivono commenti; la funzione predefinita `onProbe` scrive la tolleranza come commento. Queste funzioni predefinite non implementano un alimentatore, un trasferimento tra stazioni o un protocollo di misura.

Non dipendere dall'ora o dalla casualità. A input uguale deve corrispondere output uguale. Gli hook hanno limiti prestabiliti per cicli, ricorsione, stack e output. Il superamento di un limite è un errore, non un permesso di pubblicare un programma parziale.

## Rifiuti: causa e correzione

L'app controlla il documento prima di eseguire un post. Rifiuta inoltre qualsiasi avviso del motore. In caso di rifiuto lascia invariato un file di output esistente. Lo strumento autonomo si comporta in modo diverso con gli avvisi, come descritto più avanti. I messaggi possono includere il nome della lavorazione, del piazzamento, della macchina o del post prima del testo riportato in questa tabella. Leggere questi nomi per individuare l'impostazione interessata.

| Testo del messaggio o parole distintive | Causa e correzione |
|---|---|
| `no operations to post` / `every operation is suppressed` | Creare una lavorazione o includerne una nel programma. |
| `fix the tool before posting` | Utensile mancante o non adatto. Selezionare un utensile valido prima della generazione. |
| `no toolpath yet - generate it first` | Generare la lavorazione indicata. |
| `inputs moved since generation - regenerate before posting` | Un dato di input è cambiato. Rigenerare e verificare la lavorazione. |
| `post blocked -` seguito da problemi di verifica | Correggere il problema indicato: sovrataglio (gouge), collisione, limite, bloccaggio del pezzo, revisione o piazzamento. Vedere [Leggere un rifiuto](@/guide/reference/refusals.md). |
| Tipo di macchina e post non corrispondenti; `serves` | Selezionare un post per il tipo di macchina effettivo. Un post personalizzato deve dichiarare i tipi che implementa. |
| Unità del programma / `programUnits` | Selezionare un'unità di programma supportata o un post collaudato per quell'unità. |
| `EndUnits` / `endUnits` | Rimuovere il cambio di unità finale richiesto o usare un post che lo implementa. |
| `Explain G-code is on` | Disattivare Explain o implementare un formato di commento supportato. Correggere un commentMax o una tabella di spiegazioni non validi. |
| `does not declare coolantModes` | Usare Flood o un post che legge il refrigerante richiesto. Va corretto anche un eventuale codice refrigerante mancante nella macchina. |
| `does not declare afterModes` | Usare Continue, selezionare una modalità Between setups (tra i piazzamenti) adatta oppure usare un post che scrive l'arresto/il ritorno in home richiesto. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` o `millSpindleReverse` | Il post non può esprimere il comportamento richiesto per mandrino/filettatura. Selezionare un post collaudato che lo supporti; non limitarsi ad aggiungere un flag. |
| `floatingTapping is not declared` / spostamento o funzionalità di barenatura fine | Usare un post che implementa quel ciclo. Per la barenatura fine, verificare lo spostamento laterale generato. Il post Fanuc scrive `G76` con `Q` solo quando il file della macchina dichiara `spindle.orientation: true` e `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` o `-Y`, secondo l'impostazione del parametro n. 5101 del controllo numerico) e lo spostamento della lavorazione è lungo quella direzione. |
| `does not declare tapChipBreak` | Usare il post Fanuc con la sua opzione **Rigid tap M29 before G84** attivata, oppure scegliere il ciclo di maschiatura semplice. Non limitarsi ad aggiungere il flag: il controllo numerico deve mantenere sincronizzati il mandrino e l'avanzamento mentre il maschio esce dal foro. |
| `work offset … is not a work offset number` | Impostare un numero intero di origine pezzo da 1 a 1000, nel rispetto del limite del post. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Selezionare un'origine pezzo supportata dal controllo numerico/post o usare un post che la supporti. |
| `axisInversion` / `probeAxisInversion` / rifiuto per asse invertito | Usare un post collaudato per la configurazione effettiva degli assi. Correggere una definizione di asse macchina non supportata. |
| `WcsRotation Control` / `wcsRotation` | Usare Bake into XY oppure un controllo numerico e un post supportati. La rotazione gestita dal controllo numerico non può essere combinata con assi invertiti. |
| `on a rotated work offset is not supported` | Usare un piazzamento non ruotato per il comportamento indicato: tastatura, EDM, filettatura, utensile motorizzato, rotativo o arco non nel piano XY. |
| `does not define onRadiusCompensation` | Usare la compensazione calcolata dal computer oppure implementare gli hook di compensazione del controllo numerico e movimenti di attacco e di uscita sicuri. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` o `onProbeResult` | Usare un post con il protocollo di tastatura protetta richiesto. Un semplice movimento in avanzamento non è un sostituto sicuro. |
| `wireEdm` / `does not serve a sinker EDM` | Selezionare il post EDM corretto e fornire i dati di condizioni/codici della sua macchina. |
| Avviso su torcia/intestazione/contorno | Correggere il flusso: una sola intestazione, id ON/OFF corrispondenti, nessun rapido a torcia accesa e nessuna torcia accesa alla fine della sezione o del programma. Implementare entrambi gli hook della torcia. |
| `post blocked - … warning(s)` | Esaminare ogni avviso, compresi i WARN del flusso e le chiamate message dello script. Correggere la causa ed eseguire di nuovo il post. |
| `post engine:` / errore dello script / errore di analisi sintattica | Correggere la riga di sorgente, il record di input, l'opzione o il dato macchina indicati. |
| `post output line limit exceeded` / limite di cicli o di ricorsione | Eliminare l'espansione o la ricorsione incontrollata. Non usare un output parziale. |

I post possono anche rifiutare per limiti specifici del controller: numero di giri del mandrino, ritiro sicuro, distanza di sicurezza, avanzamento del ciclo fisso, supporto della maschiatura o condizione EDM. Usare il dato indicato per correggere la macchina o la lavorazione. Mantenere il rifiuto finché il comportamento del controller non è confermato.

## Eseguire un post da solo

Da un checkout dei sorgenti, compilare solo lo strumento autonomo:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Le versioni installate possono richiamare direttamente `post` (`post.exe` su Windows). Aggiungere `--machine path/to/machine.mch` per fornire i dati della macchina. Aggiungere `--option key=value`, ripetibile, per le opzioni dichiarate; lo strumento convalida la chiave, il tipo e l'intervallo. `--units` accetta solo `mm` o `inch`. `--program <n>` imposta il numero di programma della parola O (da 1 a 99999) e `--comment <text>` il commento del programma sulla riga della parola O. Per esempio, `--option airTest=true` produce un programma Haas di prova di taglio a vuoto. I tre percorsi posizionali sono sempre: script, flusso di input, programma di output.

Leggere `example.nc`, l'elenco degli avvisi e `trace.txt`. Un blocco di traccia indica il record di input e le righe che ha prodotto. Un record filtrato riporta `(no output)`; i blocchi di intestazione e di chiusura non hanno un indice di record. Le diagnostiche JavaScript identificano `user.cps` con posizioni nel sorgente numerate a partire da 1.

**Questo strumento non esegue la barriera di verifica del documento.** Scrive l'output e restituisce un esito positivo anche quando il motore segnala avvisi. C'è un'eccezione: quando `onCommand` ha filtrato un record, lo strumento non scrive alcun programma e restituisce un errore. `--allow-swallowed` scrive il programma incompleto; un movimento soppresso resta comunque all'ultimo punto scritto, e un ciclo soppresso inizia comunque in corrispondenza del foro. Gli avvisi vanno su stderr, oppure in `--log` se specificato, anche in caso di quell'errore, e viene scritta anche la traccia. Un log viene scritto solo se ci sono avvisi, quindi un vecchio log può essere non aggiornato; usare percorsi nuovi per ogni esecuzione. Gli errori di analisi sintattica, di script, di opzione e di file restituiscono un errore. Lo strumento scrive il programma, il log e la traccia in un file temporaneo accanto a quello di destinazione e poi lo rinomina sovrascrivendo la destinazione. Se una scrittura non riesce, l'errore indica il file, e un programma già presente in quel percorso resta com'era: nessun programma scritto a metà rimane sotto il suo nome. Non inviare questo output di debug a una macchina come se fosse un programma verificato.

## Un piccolo esempio completo

Questo post produce una traccia di testo, non codice G eseguibile. Rifiuta deliberatamente gli altri tipi di movimento, in modo che un record non supportato resti visibile. Salvarlo come `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Salvare quanto segue come `example.cnc` ed eseguire il comando sopra:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

L'output è costituito esattamente da queste quattro righe, ciascuna terminata da un carattere di nuova riga:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
