+++
title = "Lavorazioni"
description = "I tipi di lavorazione, le relative schede delle impostazioni e la generazione del percorso dell'utensile."
sort_by = "weight"
weight = 3
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Una lavorazione è un singolo passo di lavoro: un utensile, un'area da sottoporre a taglio e il modo di eseguire il taglio. La barra multifunzione mostra i gruppi di lavorazioni che la macchina montata può eseguire, quindi un documento di fresatura non ha lavorazioni di tornitura e un documento di tornio non ha la fresatura 3D. Un tornio-fresa (un tornio con utensili motorizzati) mostra entrambe.

## Tipi di lavorazione

| Gruppo | Lavorazioni |
|---|---|
| Fresatura 2D | Fresatura a spianare, Contornatura, Tasca, Scanalatura, Scanalatura trocoidale, Scanalatura in sottosquadro, Tracciatura, Adattativa, Offset, Incisione, Incisione a V, Smusso, Circolare, Filettatura |
| Fresatura 3D | Tasca 3D, Finitura 3D, Sbavatura |
| Foratura | Foratura, Alesatura, Tastatore |
| Lavorazioni a più assi | 5-Axis Contour, 5-Axis Parallel, Swarf, Adv. Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough, 5-Axis Flow, Multi-Axis Contour, Multi-Axis Deburr |
| Tornitura | Sfacciatura, Sgrossatura profilo, Finitura profilo, Sgrossatura scanalatura, Finitura scanalatura, Troncatura, Filettatura, Smusso, Conicità, Multipassata, Forma, Alesatura |
| Plasma | Profilo al plasma, Bulinatura dei centri |
| EDM a filo | Contornatura a filo |
| EDM a tuffo | Elettroerosione a tuffo, Elettroerosione laterale |
| Taglio a getto d'acqua | Profilo a getto d'acqua |
| Laser | Profilo laser |

Ogni tipo di fresatura 3D ha la propria sezione, con le impostazioni, i valori predefiniti e i rifiuti più comuni, in [Lavorazioni di fresatura 3D](@/guide/operations/operations-3d.md).

Alcuni tipi offrono diverse strategie. I tipi 3D comprendono sgrossatura adattativa per livelli, waterline, parallela, scallop, radiale, a spirale, morph, flow, pencil e finitura di zone ripide/poco inclinate. La lavorazione di foratura comprende i cicli di centratura, foratura, foratura a tratti (peck), foratura profonda, maschiatura e alesatura, e **Detect holes** trova automaticamente i fori nel modello. Le lavorazioni di fresatura possono anche essere indexate (3+2) su un piano inclinato su una macchina in grado di inclinarsi.

Ogni tipo di fresatura 2D e di lavorazione dei fori ha la propria sezione, con le impostazioni, i valori predefiniti e i rifiuti più comuni, in [Lavorazioni di fresatura 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Le schede delle impostazioni

La pagina di una lavorazione raggruppa le impostazioni in schede. Ogni tipo mostra solo le schede per cui ha impostazioni. La Contornatura 2D fa eccezione: la sua pagina è un'unica colonna di gruppi comprimibili con una fascia di stato in alto (vedere [Contornatura 2D](@/guide/operations/operations-2d.md#2d-contour)).

Le schede sono:

- **Geometry:** l'utensile e l'oggetto del taglio. Selezionare facce, bordi o loop nel viewport, quindi impostare contenimento, offset, estensione e contorni di limitazione aggiuntivi o aperti nei tipi che hanno un'area. Con **Source** impostato su Selection, il pulsante **Align WCS (3-2-1)** compare solo per i tipi che accettano la selezione di elementi di riferimento (una faccia piana, una catena rettilinea di bordi e un vertice o un foro). Rotary Flow, Rotary Guided, Multi-Axis Contour, Wire Contour, Sinker Burn e Sinker Side Burn non accettano tali selezioni, quindi non mostrano alcun pulsante.
- **Heights:** le altezze di sicurezza, di ritiro, superiore e inferiore, e il riferimento da cui ciascuna è misurata.
- **Passes:** passo laterale, profondità di passata, sovrametallo e le impostazioni di strategia proprie del tipo.
- **Lead in / Lead out:** come l'utensile esegue l'avvicinamento, si sposta tra i livelli ed esegue l'allontanamento dal taglio, e i collegamenti tra i tagli.
- **Feeds:** numero di giri del mandrino e velocità di avanzamento.
- **Machine:** solo nei pochi tipi che comandano una funzione macchina propria.

Le modifiche in una pagina restano in sospeso finché non si fa clic su **Apply** o su {{ <icon name="act-generate" /> }} **Generate**. Anche **Close** e il passaggio a un'altra pagina le applicano; **Discard edits** nel menu delle altre opzioni della pagina le scarta. Le modifiche applicate si possono annullare con Ctrl+Z (Cmd+Z su macOS).

Ogni tipo di tornitura ha la propria sezione, con le impostazioni, i valori predefiniti e i rifiuti più comuni, in [Lavorazioni di tornitura](@/guide/operations/operations-turning.md).

## Che cosa seleziona un clic

I pulsanti **Pick** hanno una leggera tinta di selezione quando sono inattivi. Un pulsante attivato usa il colore di selezione pieno e un contorno. Questo indica la destinazione di selezione attiva. Passare il puntatore su una faccia, un bordo o un angolo selezionato nel viewport per evidenziarne la riga nella scheda Geometry.

Tutte le pagine che accettano una selezione dal viewport (geometria della lavorazione, contorni di limitazione, allineamento del piazzamento, accoppiamenti del dispositivo portapezzo, origine pezzo) seguono la stessa regola:

- **Una faccia è la faccia intera.** Un clic in un punto qualsiasi di una faccia piana, o di una parete curva liscia, la seleziona tutta, mai uno dei triangoli con cui il modello è disegnato.
- **Un clic prende una faccia; un doppio clic prende le facce tangenti.** Un clic semplice seleziona la sola faccia sotto il cursore. Un doppio clic aggiunge le facce che la proseguono senza spigoli vivi (un raccordo e le pareti che unisce), nello stesso passo di annullamento del primo clic. Il suggerimento della modalità Face lo dice: "Click: one face · Double-click: tangent faces" (clic: una faccia · doppio clic: facce tangenti). Una selezione a riquadro prende un elemento per ogni faccia piana o curva. **Do not touch** segue la stessa regola: un clic protegge una faccia e un doppio clic protegge la fascia tangente.
- **Un bordo è un bordo reale del modello:** dove due facce si incontrano in uno spigolo vivo, oppure il contorno aperto di un corpo di superficie. Le linee tra i triangoli all'interno di una faccia, o attorno a una parete liscia, non sono mai selezionabili.
- **Un punto è un angolo** in cui si incontrano i bordi del modello, oppure l'estremità di un bordo aperto. Un vertice all'interno di una faccia o lungo un bordo tondo non è un punto.
- **Solo ciò che si vede.** Un clic prende la superficie in primo piano, e un bordo o un angolo solo quando lì è visibile. Attraverso il pezzo non viene selezionato nulla di ciò che sta dietro; ruotare la vista per raggiungerlo.
- **Solo ciò che la pagina richiede.** Vicino a un elemento, un angolo prevale su un bordo e un bordo su una faccia, ma solo tra i tipi che la pagina accetta: un piano si seleziona tramite una faccia, quindi la selezione non si aggancia mai a un bordo.

La modalità Edge seleziona la faccia compresa tra i bordi quando sotto il cursore non c'è alcun bordo; Alt+clic (Option+clic su macOS) seleziona un singolo segmento di bordo invece dell'intera catena. La stessa regola vale per le selezioni che un agente AI esegue tramite MCP con l'ID dell'elemento: un ID che un clic non avrebbe potuto selezionare viene rifiutato con un messaggio che lo nomina.

## Ordine

Le lavorazioni vengono postprocessate nell'ordine in cui il browser le elenca. Quale ordine scegliere, e perché, è spiegato in [Ordine delle lavorazioni](@/guide/check-and-post/order-of-operations.md).

## Ricette di taglio

Una ricetta di taglio conserva le impostazioni di una lavorazione che ha dato un buon taglio, in modo da poterle riutilizzare su un'altra geometria. Contiene il tipo di lavorazione, il suo utensile, tutti i parametri (profondità, profondità di passata, avanzamenti, ponticelli, avvicinamenti e allontanamenti, rampe) e il materiale del pezzo da lavorare in uso. Le ricette sono conservate nella propria libreria di ricette, non nel documento.

- **Save:** fare clic con il pulsante destro su una lavorazione nel browser e scegliere **Save as Cut Recipe** per salvarne la ricetta di taglio. Digitare un **Recipe name** e fare clic su **Save**. Se il nome è già presente nella libreria, viene chiesta conferma prima di sostituire quella ricetta.
- **Apply:** fare clic con il pulsante destro sulla riga **Operations** e scegliere **Apply Cut Recipe…** per applicare una ricetta di taglio. Scegliere una ricetta, quindi fare clic su **Apply to Current Pick** per aggiungere la lavorazione sul modello o sulla geometria selezionati prima di aprire l'elenco, oppure su **Apply to Stock**. La nuova lavorazione è un unico passo di annullamento e non viene generata finché non la si genera.

Una ricetta viene rifiutata, con un messaggio che ne riporta il nome, quando il suo utensile non è più nel documento o quando il suo materiale non è il materiale in uso; si applicano inoltre tutti i controlli previsti per una nuova lavorazione. Tramite MCP, `save_cut_recipe`, `list_cut_recipes` e `apply_cut_recipe` fanno lo stesso. Nella finestra aperta, `save_cut_recipe`, `rename_cut_recipe` o `delete_cut_recipe` eseguito da un agente attende che l'utente consenta la scrittura del file.

Questa ricetta non è la stessa cosa dei dati di taglio di un utensile a getto d'acqua o laser (per materiale e spessore) nella pagina [Macchine](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generazione

{{ <icon name="act-generate" /> }} **Generate** calcola il percorso dell'utensile e lo controlla. Una lavorazione può trovarsi in uno di tre stati (indicato dalla sua icona nel browser):

- {{ <icon name="badge-never" /> }} **Never generated:** non è mai stato generato.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** qualcosa da cui dipende (il modello, il grezzo, l'utensile, lo spostamento origine o le sue stesse impostazioni) è cambiato da quando è stato generato. Generarlo di nuovo.
- {{ <icon name="badge-ok" /> }} **Up to date:** il percorso dell'utensile memorizzato nella cache corrisponde ai suoi dati di ingresso.

Nell'app desktop il percorso dell'utensile viene generato in background. Durante la generazione, una scheda in alto al centro dell'area di visualizzazione mostra **Generazione** con il nome della lavorazione, "(2 of 5)" quando altre lavorazioni attendono il loro turno, i secondi trascorsi dall'avvio, una barra di avanzamento e un pulsante **Cancel generation**. La scheda scompare quando il percorso dell'utensile è pronto, quando la generazione viene rifiutata (il motivo resta nella scheda **Issues**) o quando si annulla. L'annullamento mantiene il vecchio percorso dell'utensile e scarta le lavorazioni in attesa.

Nel frattempo la finestra resta utilizzabile: si può ruotare la vista, selezionare e modificare. Se si modifica, annulla (undo) o elimina la lavorazione mentre viene generata, il risultato viene scartato e un messaggio chiede di generarla di nuovo, così un risultato vecchio non sovrascrive mai impostazioni più recenti. **Regenerate all stale** usa lo stesso processo in background e la stessa scheda di avanzamento. L'intero gruppo viene applicato come un unico passo annullabile. **Cancel generation** arresta il gruppo senza sostituire i vecchi percorsi dell'utensile. Un singolo Generate avviato nel frattempo attende la fine del gruppo.

Quando CamCraft non riesce a calcolare una traiettoria sicura per una parte di una lavorazione {{ <icon name="badge-warning" /> }}, non ne fornisce una parziale o ipotizzata: la generazione si arresta con un messaggio che indica l'impostazione o la geometria che causa il problema. I movimenti che le verifiche segnalano come non sicuri sono evidenziati nell'area di visualizzazione, e si può fare clic su un messaggio che indica un punto per inquadrarlo.

### Stato Failed, avanzamento e Cancel

Una generazione rifiutata dà un quarto stato, **Failed**: la lavorazione memorizza il motivo e il punto, mostra il motivo dove mostra lo stato della lavorazione e non viene mai inclusa nel post. Vedere [Leggere un rifiuto](@/guide/reference/refusals.md) per sapere che cosa rimuove questo stato.

Mentre un processo è in esecuzione, la pagina della lavorazione e la scheda di avanzamento mostrano a che punto è. Una lavorazione 3D mostra una percentuale, oppure "step 7" quando vengono contati solo i passi. Una lavorazione 2D non mostra alcuna percentuale: la scheda in alto nella vista mostra la lavorazione, i secondi trascorsi dall'avvio e una barra vuota, e la riga di stato della pagina della lavorazione riporta solo "Generating". La barra si riempie, e compare una percentuale, solo quando il generatore conosce il totale. La percentuale non torna mai indietro e indica 100 % solo quando il percorso dell'utensile è pronto.

**Cancel generation** nel riquadro sovrapposto arresta il processo alla sua verifica successiva. Un processo annullato non scrive alcun percorso dell'utensile né alcuna voce nella cronologia, quindi una lavorazione mai generata resta tale, e un vecchio percorso dell'utensile mantiene la propria indicazione, attuale o obsoleto. L'annullamento elimina anche i processi in attesa nella coda e un ciclo Regenerate All. Un generatore 2D viene arrestato solo nei suoi due punti di verifica: un annullamento dopo il secondo scarta il risultato, ma il calcolo può terminare in background. I problemi aperti di una lavorazione, compresa una non riuscita, compaiono anche in [La scheda Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Verifica

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} quando sono nascosti) mostra contemporaneamente tutti i percorsi dell'utensile memorizzati nella cache.
- {{ <icon name="act-simulate" /> }} **Simulate** esegue il programma sul grezzo. La scheda di riproduzione in basso nella vista contiene indietro, riproduci o pausa e avanti, una linea temporale con un segmento denominato per ogni lavorazione, il tempo, la velocità e **Stop**, che esce dalla simulazione. Fare clic o trascinare sulla linea temporale per spostare la testina di riproduzione; fare clic sul nome di una lavorazione per andare al suo inizio. Tenere il mouse sopra la parte della linea temporale relativa a una lavorazione per leggerne il nome, il tempo, l'inizio e la fine. La somma dei tempi di tutte le lavorazioni dà il tempo totale. La linea temporale non conteggia i cambi utensile, le pause o i cambi di piazzamento. Questi sono tempi di simulazione: usano le velocità della macchina, e il rapido verso una lavorazione è conteggiato in quella lavorazione. Differiscono dalle stime nell'elenco utensili, nella pagina della lavorazione, nella scheda di piazzamento e in MCP, che conteggiano la traiettoria propria di ogni lavorazione con un rapido di 100 mm/s e aggiungono 20 s per ogni cambio utensile. In una finestra troppo bassa per la scheda, Pause e Stop restano in una piccola striscia in basso a destra nella vista. **Next op** (Page Down) e **Previous op** (Page Up) mettono in pausa la riproduzione all'inizio di una lavorazione, con il grezzo lasciato dalle lavorazioni precedenti. L'indicazione riporta il nome della lavorazione e l'utensile che esegue il taglio, con il suo numero T. Un sottile segno sulla linea temporale indica ogni cambio utensile, e il suggerimento di ogni segmento riporta il numero T della sua lavorazione. Quando la finestra è troppo bassa per i comandi di riproduzione, una piccola striscia in basso a destra nella vista mantiene **Pause** (o **Play**) e **Stop**, così è sempre possibile arrestare la riproduzione.
- {{ <icon name="tree-stock" /> }} **Deviate** confronta il grezzo lavorato con il modello ed evidenzia con colori dove rimane materiale o dove il programma ha eseguito un taglio all'interno del pezzo. **Frame rest** e **Frame gouge** portano la vista sul punto peggiore di ciascun caso.

I tipi a più assi, Probe (sonda), Plasma Profile (profilo al plasma), Waterjet Profile (profilo a getto d'acqua), Laser Profile (profilo laser) e i tipi EDM (Wire Contour (contornatura a filo), Sinker Burn, Sinker Side Burn) hanno ciascuno un proprio riferimento, con impostazioni, valori predefiniti e rifiuti comuni: [Lavorazioni a più assi](@/guide/multi-axis/operations-multiaxis.md), [Tastatura con sonda](@/guide/operations/operations-probing.md), [Taglio al plasma](@/guide/operations/operations-plasma.md), [Taglio a getto d'acqua](@/guide/operations/operations-waterjet.md), [Taglio laser](@/guide/operations/operations-laser.md) ed [EDM a filo e a tuffo](@/guide/operations/operations-edm.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
