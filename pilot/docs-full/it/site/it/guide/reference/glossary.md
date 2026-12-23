+++
title = "Glossario"
description = "Che cosa significano i termini di CamCraft, con le parole usate dall'app, e la pagina della guida che tratta ciascuno di essi."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Ogni voce spiega come CamCraft usa il termine e rimanda alla pagina della guida che lo approfondisce. I termini sono elencati in ordine alfabetico.

**Adaptive.** Un tipo di lavorazione di fresatura 2D che sgrossa un'area con passate adattive, ed è anche una delle strategie di 3D Pocket. Vedere [Lavorazioni](@/guide/operations/_index.md).

**Capacità.** La maschera che un post `.cps` dichiara nel suo manifest: 1 per la fresatura e 2 per la tornitura. Un post che non dichiara alcuna maschera viene considerato non adatto alla tornitura, così CamCraft non tira mai a indovinare che cosa parli un dialetto. Vedere [Post-processamento](@/guide/check-and-post/posting.md#post-processors).

**Grezzo riportato.** Il materiale che un piazzamento lascia dopo di sé. Un piazzamento successivo può prenderlo come sorgente del grezzo al posto del grezzo iniziale, così la verifica e la lavorazione di ripresa vedono il materiale già asportato. I nuovi piazzamenti possono anche riportare il grezzo e lo spostamento origine dal piazzamento attivo. Vedere [Piazzamenti](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Collisione.** Un movimento che urta un dispositivo portapezzo. Il post controlla l'intero programma alla ricerca di collisioni e rifiuta di scriverlo quando un movimento urta uno di questi dispositivi. Vedere [Post-processamento](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Dati CL.** Dati di posizione dell'utensile (cutter location): l'elenco neutro delle posizioni dell'utensile che il CAM produce prima che un qualsiasi post lo trasformi in codice G. Vedere [Dal modello alla macchina](@/guide/model-to-machine.md#the-five-steps).

**Dialetto.** La variante di codice G propria del controllo numerico, scritta da uno script post. La pagina Post propone i dialetti per nome. Vedere [Post-processamento](@/guide/check-and-post/posting.md#post-processors).

**Prova a vuoto.** Esecuzione di un programma senza tagliare (un taglio a vuoto), per trovare in sicurezza allarmi e movimenti errati. Vedere [Dal modello alla macchina](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Un convertitore separato da file CAD nativi a progetti SolidCraft (`.sc`). Non fa parte di CamCraft. Vedere [Dal modello alla macchina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Calcola il percorso dell'utensile di una lavorazione e lo controlla. Un calcolo che non riesce a creare una traiettoria sicura si ferma con un messaggio che indica l'impostazione o la geometria in causa, e non lascia mai una traiettoria parziale. Vedere [Lavorazioni](@/guide/operations/_index.md#generating).

**Sovrataglio.** Materiale asportato dal pezzo dove il programma esegue un taglio dentro il modello. Il post rifiuta un programma con un sovrataglio, e Deviate mostra dove si trova. Vedere [Leggere un rifiuto](@/guide/reference/refusals.md#common-post-refusals).

**Portautensile.** Il portautensile che serra l'utensile. Un profilo del portautensile si disegna nell'editor degli utensili o si prende dalla libreria dei portautensili, e un portautensile che urta il pezzo viene segnalato con un avviso sulla lavorazione. La guida fornisce i dettagli in [Utensili e librerie utensili](@/guide/set-up/tools.md#holders-and-profiles).

**Corpo del portautensile.** Il corpo del portautensile, la sezione sopra il suo naso disegnata dalla scheda Body dell'editor degli utensili. Viene controllato rispetto al pezzo come il resto del portautensile. Vedere [Utensili e librerie utensili](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Utensili motorizzati.** Un utensile azionato nella torretta portautensili di un tornio o di una macchina fresa-tornio. Quando una traiettoria indica angoli C del mandrino, si tratta di lavoro con utensile motorizzato: la parola S comanda l'utensile motorizzato, e il pezzo ruota solo sull'asse C. Vedere [Piazzamenti](@/guide/set-up/setups.md#machines).

**MCP.** Il Model Context Protocol. `camcraft-cli mcp` rende disponibile CamCraft come server MCP, così un agente IA può pilotarlo senza interfaccia grafica tramite gli stessi comandi annullabili usati dalla finestra. Vedere [Post-processamento](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** In CamCraft, un tornio (un centro di tornitura multitasking) che esegue anche la fresatura con utensili motorizzati, di solito su un asse C, quindi fresa e tornisce in un solo piazzamento. Mill-turning nel gruppo Setup mostra sia i gruppi di lavorazioni di fresatura sia quelli di tornitura. La macchina integrata è `millturn.mch` (Multitasking 5-axis). La stessa parola è talvolta usata per la tornitura su fresatrice, che è un piazzamento diverso: vedere quella voce. Vedere [Piazzamenti](@/guide/set-up/setups.md#machines).

**Modello.** Una mesh 3D, un file STEP o un progetto SolidCraft importato (STL, OBJ, STEP, `.sc` o `.solidcraft`) che descrive il pezzo. Importarlo con **Model** nel gruppo File. Vedere [Primo avvio](@/guide/getting-started/first-run.md#a-first-toolpath).

**File nativo.** Il file proprio di un programma CAD (`.f3d`, `.sldprt`), con la sua cronologia delle feature modificabile. CamCraft non lo apre: esportare in STEP oppure convertirlo con Dutchman. Vedere [Dal modello alla macchina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Lavorazione.** Una singola fase di lavoro: un utensile, un'area in cui eseguire il taglio e il modo di tagliarla, impostati nelle schede Geometry, Heights, Passes, Lead in / Lead out, Feeds e (per alcuni tipi) Machine. Vedere [Lavorazioni](@/guide/operations/_index.md).

**Pezzo.** L'oggetto fisico in lavorazione. I modelli lo descrivono, il grezzo viene tagliato per ricavarlo e Deviate confronta il grezzo lavorato con esso. Vedere [Primo avvio](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Un post-processore: uno script `.cps` che trasforma le lavorazioni nel programma NC di un determinato controllo numerico. Un piazzamento sceglie il proprio post nella pagina Post, oppure ne carica uno proprio con **Load post (.cps)**. Vedere [Post-elaborazione](@/guide/check-and-post/posting.md#post-processors).

**Fedeltà ridotta.** Un modello STEP importato con una mesh più grossolana di quella che l'importatore promette. La pagina del modello lo segnala, e il filtro di controllo del programma rifiuta di eseguire il post sulla base di esiti che non può garantire, finché il modello non viene importato di nuovo con un budget STEP più alto. Vedere [Primo avvio](@/guide/getting-started/first-run.md#a-first-toolpath).

**Rifiuto.** CamCraft che non esegue un'azione che non può rendere sicura. Un post, una modifica o una generazione rifiutati non scrivono nulla e indicano il motivo; non si tratta di un crash. Vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

**Materiale residuo.** Il materiale ancora non tagliato dopo le lavorazioni precedenti, da cui partono le lavorazioni successive e la ripresa del materiale residuo. **Frame rest** porta la vista sul punto peggiore rimasto da tagliare. Vedere [Lavorazioni](@/guide/operations/_index.md#checking).

**Piazzamento.** Un modo in cui il pezzo è fissato su una macchina: il suo grezzo, lo spostamento origine, la macchina, il post, i dispositivi portapezzo, gli utensili e le lavorazioni. Vedere [Piazzamenti](@/guide/set-up/setups.md).

**Foglio di piazzamento.** Una pagina di testo per un piazzamento che elenca i suoi utensili nell'ordine di cambio, con le lunghezze di taglio e in rapido e il tempo stimato. **Export setup sheets…** li scrive; il post no. Vedere [Piazzamenti](@/guide/set-up/setups.md#setup-sheets).

**Blocco singolo.** Una modalità del controllo numerico che esegue una riga e poi attende. È il modo sicuro di avanzare passo passo in un programma nuovo. Vedere [Collaudo del programma](@/guide/fundamentals/proving-out.md).

**Obsoleta.** Una lavorazione il cui percorso dell'utensile non corrisponde più ai dati di partenza: il modello, il grezzo, l'utensile, lo spostamento origine o le impostazioni della lavorazione stessa sono cambiati dopo la generazione. Una lavorazione obsoleta impedisce il post finché non viene generata di nuovo. Vedere [Lavorazioni](@/guide/operations/_index.md#generating).

**Profondità di passata.** La profondità di taglio per passata lungo l'asse utensile, un'impostazione della scheda Passes. Vedere [Lavorazioni](@/guide/operations/_index.md#the-settings-tabs).

**Incremento laterale.** La distanza laterale tra passate adiacenti, un'impostazione della scheda Passes. Auto applica la legge della cresta dove il tipo di lavorazione la prevede. Vedere [Lavorazioni](@/guide/operations/_index.md#the-settings-tabs).

**Sporgenza.** La lunghezza dalla punta dell'utensile alla faccia del naso del portautensile: il tratto dei taglienti più il gambo, mostrata sul profilo del portautensile dell'utensile. Vedere [Utensili e librerie utensili](@/guide/set-up/tools.md#holders-and-profiles).

**Grezzo.** Il blocco di partenza da cui si ricava il pezzo: un parallelepipedo, un cilindro o una copia di un modello, impostato con **Stock** nel gruppo Setup. Verify e la simulazione eseguono i tagli al suo interno. Vedere [Piazzamenti](@/guide/set-up/setups.md).

**Sovrametallo.** Materiale lasciato sul pezzo perché lo rimuova una lavorazione successiva, impostato come **Stock to leave** nella scheda Passes. Vedere [Lavorazioni](@/guide/operations/_index.md#the-settings-tabs).

**Numero utensile.** Il numero `T` che un programma richiama (detto anche numero di posto o pocket). Deve corrispondere all'utensile caricato in quel posto sulla macchina e alla riga dell'utensile nella tabella utensili del controllo numerico. Vedere [Utensili e librerie utensili](@/guide/set-up/tools.md).

**Correzione utensile.** La lunghezza (`H`) e il raggio (`D`) misurati di un utensile, memorizzati nel controllo numerico sotto il suo numero utensile. Vedere [Dal modello alla macchina](@/guide/model-to-machine.md#at-the-machine).

**Mandrino portautensile.** Il mandrino che fa ruotare la fresa, a differenza del mandrino portapezzo che regge il mandrino autocentrante. La S di un post di fresatura lo comanda. Vedere [Piazzamenti](@/guide/set-up/setups.md#machines).

**Percorso dell'utensile.** I movimenti della fresa che una lavorazione genera e conserva in cache nella lavorazione stessa. **Paths** mostra contemporaneamente tutti i percorsi dell'utensile in cache. Vedere [Lavorazioni](@/guide/operations/_index.md#generating).

**Tornitura su fresatrice.** Una fresatrice usata come tornio: il pezzo ruota nel mandrino della fresatrice, gli utensili da tornio sono fissati sulla tavola e ogni utensile ha il proprio spostamento origine. Alcune officine chiamano anche questo "mill-turn", ma non è il tipo Mill-turn di CamCraft (utensili motorizzati su un tornio). Per questo tipo di tornitura CamCraft ha una modalità con il pezzo nel mandrino in un piazzamento di fresatura, impostabile solo tramite MCP. Il naso della pinza e gli utensili vicini sulla tavola non vengono ancora controllati per le collisioni: controllare di persona quelle distanze di sicurezza.

**Verify.** Il controllo dell'intero programma prima che venga scritto: il grezzo simulato non presenta sovratagli, nessun movimento urta un dispositivo portapezzo e nessun movimento supera un limite dichiarato dalla macchina montata. Vedere [Post-elaborazione](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Il sistema di coordinate pezzo in cui è scritto il programma. Ogni piazzamento ne possiede uno, e il post lo identifica con un codice da G54 a G59. Vedere [Piazzamenti](@/guide/set-up/setups.md#work-offset).

**Spostamento origine.** La collocazione del sistema di coordinate pezzo (WCS) sul grezzo, impostata con **Origin** nel gruppo Setup. Le altezze misurate dallo spostamento origine leggono lo spostamento del piazzamento. Vedere [Piazzamenti](@/guide/set-up/setups.md#work-offset).

**Mandrino portapezzo.** Il mandrino che regge il mandrino autocentrante su un tornio o su una macchina mill-turn. Su di esso si apre una sezione di tornitura, e una velocità a giri costanti (G97) superiore a quella ammessa per il mandrino autocentrante del piazzamento viene rifiutata, non limitata al valore massimo. Vedere [Piazzamenti](@/guide/set-up/setups.md#machines).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
