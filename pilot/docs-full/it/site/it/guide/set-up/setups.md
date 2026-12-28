+++
title = "Piazzamenti"
description = "Grezzo, origini pezzo, macchine, post e dispositivi portapezzo, per ogni piazzamento."
weight = 1
aliases = ["guide/setups/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Un piazzamento contiene il grezzo, l'origine pezzo, la macchina, il post, i dispositivi portapezzo e gli utensili per un singolo serraggio. **Create first setup** (Setup > Setups) trasforma il grezzo e l'origine pezzo del documento in un piazzamento esplicito. **New setup** ne aggiunge un altro. Un piazzamento vuoto senza una macchina ereditata usa la macchina impostata con **Set as default** nella Machines Library. Le lavorazioni non riuscite e quelle soppresse contano. **Issues** spiega le impostazioni predefinite saltate o rifiutate finché il piazzamento si trova nel progetto aperto e non ha una macchina.

## Il piazzamento nel browser

Ogni piazzamento compare nel browser. Fare clic sulla riga del piazzamento stesso {{ <icon name="tree-setup" /> }} per aprire la sua pagina **Settings**: se è il piazzamento attivo, da dove proviene il suo grezzo, come è allineato il pezzo e l'etichetta del sistema di coordinate pezzo scritta dal post. Sotto si trovano le righe del piazzamento:

- {{ <icon name="tree-wcs" /> }} **WCS:** l'origine pezzo del piazzamento.
- {{ <icon name="tree-stock" /> }} **Stock:** il grezzo del piazzamento.
- {{ <icon name="tree-op-group" /> }} **Operations:** le lavorazioni del piazzamento.
- {{ <icon name="tree-machine" /> }} **Machine:** la macchina del piazzamento. Può seguire la macchina del documento o averne una propria. **Load machine (.mch)** carica un file macchina. Nel browser, un file macchina o post caricato dura per la sessione ed è contrassegnato con **(this session)** negli elenchi. Il caricamento di un file il cui nome macchina è già in uso, ma con testo diverso, viene rifiutato e l'originale resta disponibile. Un singolo file macchina o post di oltre 32 MiB viene rifiutato prima che il browser lo legga. Su una macchina che fa ruotare il pezzo su un asse rotativo, questa pagina indica anche l'origine del sistema di coordinate pezzo del piazzamento rispetto al centro di rotazione dell'asse rotativo, che serve al post: vedere [Rotazione di indexaggio](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** il postprocessore con cui scrive il piazzamento: un post integrato, oppure **Load post (.cps)** per un proprio script.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** morse da macchina utensile, bride e altri sistemi di bloccaggio del pezzo, importati o inseriti dalla libreria dei dispositivi portapezzo. Vedere [Bloccaggio del pezzo e dispositivi portapezzo](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** gli utensili usati dalle lavorazioni di questo piazzamento, in ordine di cambio.

![Panoramica di un piazzamento in CamCraft che mostra l'albero del browser, il pezzo, il contorno del grezzo, l'origine pezzo e i percorsi dell'utensile 2D generati](../../../images/guide/setup-overview.png)

## Gruppi nel browser

I modelli possono essere organizzati nel browser in **gruppi di modelli** persistenti. Un gruppo ha una chiave stabile (`ModelGroup1`, `ModelGroup2`, ...) che non cambia mai e un'etichetta visualizzata che si può rinominare. Un modello appartiene al massimo a un gruppo e un gruppo non contiene geometria: non è mai la sorgente di una lavorazione e non modifica il grezzo, la simulazione o l'output del postprocessore.

Fare clic con il tasto destro su un modello e, sotto **Group**, scegliere **Add to group…** (offre **New model group…** e i gruppi esistenti), **Move to group…** o **Remove from group**. Fare clic con il tasto destro sulla riga di un gruppo per **Rename**, **Add models…**, **Hide group** o **Show group**, e **Delete group (keep models)**. La riga di un gruppo apre la pagina Model Group; seleziona il gruppo e non i suoi membri. Un comando di espansione sulla riga mostra o nasconde i membri. **Hide group** nasconde i membri nella vista in aggiunta all'occhio di ciascun modello, quindi un modello che era stato nascosto rimane nascosto quando il gruppo viene mostrato di nuovo. L'eliminazione di un gruppo ne conserva i modelli e l'annullamento dell'eliminazione di un modello lo rimette al suo posto nel gruppo.

I gruppi vengono salvati nel file di progetto e un file senza gruppi rimane invariato. Gli strumenti MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` e `remove_model_from_group` fanno le stesse cose del browser, ciascuno come un singolo passo di annullamento. Trasformazioni di gruppo, copie, serie e gruppi nidificati non fanno parte di questa versione.

<a id="place-a-dxf-profile"></a>

## Inserire un profilo DXF

Un disegno DXF è un profilo sul grezzo di un piazzamento, non un modello solido. Creare prima il grezzo. Nella pagina **Stock**, aprire **DXF profiles** e scegliere **Add DXF profile…**. Nell'app desktop si può anche trascinare un solo file `.dxf` sulla finestra per importarlo sul grezzo del piazzamento attivo. Il trascinamento senza un grezzo viene rifiutato: "make a stock first (Setup > Stock)" (creare prima un grezzo). Il trascinamento nel browser viene rifiutato; per questa procedura usare l'app desktop.

I comandi di automazione `import_dxf` (MCP) e `cam.importDxf(path, { setup, units, join_tol, name })` (script) lo inseriscono sulla sommità del grezzo, nell'origine del grezzo. Per un grezzo parallelepipedo o cilindrico, tale origine è il centro in XY. Un grezzo spostato o ridimensionato porta con sé il proprio profilo.

Ogni riga di profilo ha **Profile X**, **Profile Y** e **Profile angle (deg)**. Scegliere **Place profile** per applicare il posizionamento, **Hide profile** o **Show profile** per cambiare la visibilità, oppure **Delete profile** per rimuoverlo. Per esempio, X 10 mm, Y 5 mm e angolo 90 posizionano il disegno a 10 mm in senso trasversale e 5 mm in senso longitudinale sulla faccia del grezzo, ruotato di un quarto di giro. L'equivalente in automazione è `move_dxf_profile`. Il profilo rimane su quella faccia; non ha un movimento indipendente in Z. Importazione, posizionamento ed eliminazione si possono annullare; il fatto di nasconderlo è uno stato della vista.

Un disegno senza unità di misura rimane in attesa in **DXF units**, mostrando la larghezza e l'altezza secondo entrambe le interpretazioni. Scegliere **Millimeters** o **Inches** in base alle unità previste per il disegno. **Cancel** non inserisce nulla; CamCraft non cerca mai di indovinare le unità. L'automazione rifiuta l'importazione finché le unità non sono indicate. Leggere il riepilogo dell'importazione per conoscere gli elementi DXF saltati.

Due difetti del disegno non fanno più perdere l'intero contorno. Un vertice di polilinea ripetuto (un segmento di lunghezza zero) viene saltato e conteggiato nel riepilogo dell'importazione come "zero-length polyline segment" (segmento di polilinea di lunghezza zero), mentre prima causava il rifiuto del disegno. Una linea o un arco i cui estremi rientrano nella tolleranza di unione viene rifiutato singolarmente, con un messaggio che lo nomina, e gli elementi adiacenti si uniscono solo dove i loro stessi estremi rientrano nella tolleranza; quindi il resto di un contorno chiuso conserva il suo anello e uno spazio più ampio rimane aperto.

**Modificare le catene di un profilo.** Ogni riga di profilo DXF o SVG nella pagina Stock ha due azioni, gli stessi comandi annullabili degli strumenti MCP. Spuntare le catene, digitare un layer di destinazione e scegliere **Move chains to layer**: un nome di layer nuovo crea il layer. **Split into parts** trasforma il profilo in un profilo per ogni pezzo. Un rifiuto ("DXF profile chains not moved: ..." o "DXF profile not split: ...") compare nella pagina e non modifica nulla: per esempio un nome di layer vuoto, nessuna catena spuntata o un profilo di un solo pezzo.

L'importazione DXF espande i blocchi. Ogni INSERT inserisce le linee, gli archi, i cerchi, le spline e le ellissi del proprio blocco. Il posizionamento può spostare, ruotare, scalare e specchiare il blocco, e può ripeterlo in righe e colonne. I blocchi nidificati vengono letti fino a 8 livelli. Le scale non uniformi, nonché le spline e le ellissi a ogni dimensione di inserimento, diventano archi tangenti entro 1 µm. Un blocco che contiene sé stesso, un blocco mancante e un numero eccessivo di copie vengono rifiutati con un messaggio che li nomina. Un file danneggiato che nasconde un record MPOLYGON o di superficie 3D in una sezione senza geometria viene rifiutato, non letto senza quel record.

**Lavorazioni supportate:** Contornatura 2D, Smusso 2D, Tracciatura e Incisione possono generare da un intero profilo o da catene o layer selezionati. Lo smusso richiede catene chiuse. Tasca 2D, Adattiva 2D e Offset 2D richiedono la selezione di catene chiuse o di layer e rifiutano un intero profilo come sorgente. Scanalatura e Scanalatura trocoidale richiedono una catena selezionata; Contornatura a filo richiede una catena chiusa selezionata. Ogni tipo mantiene i propri controlli su utensile, grezzo e geometria. Gli altri tipi rifiutano la generazione da profilo con un messaggio che li nomina. Vedere [Profili DXF](@/guide/operations/operations-2d.md#dxf-profiles) per le restanti limitazioni di fresatura. Una lavorazione 3D richiede un modello solido. Le altezze riferite alla sommità e al fondo del modello non hanno un valore per un profilo; usare riferimenti al grezzo o fissi.

**Modifica del formato file non retrocompatibile:** i profili richiedono il formato di progetto versione 71 o successiva. Una build che legge solo la versione 70 o precedenti rifiuta un file più recente invece di aprire il piazzamento senza i suoi profili. Conservare una copia precedente quando è necessario poter tornare a una build precedente.

## Testo digitato come forme di contorno

Il testo a contorno crea forme di lettere chiuse con un font **TrueType**. È diverso dai tratti a linea singola usati per incidere il testo. L'anello interno di una lettera, come il foro nella O, rimane un foro. Le forme vengono salvate nel progetto come profilo sulla sommità del grezzo del piazzamento; il font non è necessario per riaprire quel profilo.

Non esiste ancora una finestra di dialogo desktop per i font a contorno né un selettore di font. Creare prima il grezzo, quindi usare un [agente MCP](@/guide/automate/mcp.md) collegato all'app per chiamare `insert_outline_text`. Per esempio, gli argomenti dello strumento riportati sotto posizionano l'estremità sinistra della linea di base a 10 mm in senso trasversale e 5 mm in senso longitudinale sulla sommità del grezzo, a partire dalla sua origine. Sostituire il percorso del font con un file presente sul computer su cui è in esecuzione CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` è l'altezza delle maiuscole del font in mm, da 0.5 a 1000. `angle` ruota la linea di base in senso antiorario, in gradi, vista dall'alto. `letter_spacing` aggiunge uno spazio in mm tra le lettere. Usare un file `.ttf` o un file `.otf` con contorni TrueType. I contorni CFF, le raccolte di font, i caratteri mancanti, i contorni che si incrociano o si toccano e il testo vuoto vengono rifiutati con un messaggio che li nomina. Il piazzamento deve avere un grezzo.

Il risultato compare con gli altri **DXF profiles** nella pagina Stock. Usare **Profile X**, **Profile Y**, **Profile angle (deg)** e **Place profile** per spostarlo come descritto sopra. L'inserimento è un singolo passo di annullamento. Il salvataggio del progetto conserva le forme chiuse. Le lavorazioni su profilo supportate e le relative limitazioni indicate sopra valgono anche per il testo a contorno, compresa la regola di sovrapposizione delle regioni campionate per Smusso 2D. Per esempio, Contornatura 2D può seguire il contorno di una lettera, oppure Smusso 2D può smussarne il bordo chiuso; nessuna delle due lavorazioni tratta il contorno come un pezzo solido né autorizza il taglio di un pezzo da conservare. Una Tasca 2D, Adattiva o Offset svuota le catene chiuse selezionate delle lettere. L'anello interno di una lettera (per esempio nella "O") è un'isola solo quando è selezionato anch'esso.

## Testo digitato per l'incisione

Digitare il testo nella pagina della lavorazione Incisione: vedere [Incisione: testo digitato](../../operations/operations-2d/#typed-text). Nella pagina **Stock**, nel gruppo dei profili, **Add text…** apre lo stesso modulo. **Insert text** crea un profilo annullabile; sceglierlo come **Source** di una lavorazione Incisione. Il comando è disattivato finché il piazzamento non ha un grezzo e un testo rifiutato rimane nel modulo per poterlo correggere. L'apertura o l'avvio di un altro progetto cancella la bozza del testo.

## Modelli collegati

L'importazione di un modello da file nell'app desktop registra un collegamento a quel file di origine. Quando il file cambia, CamCraft lo importa di nuovo tramite il normale comando di importazione. In questo modo l'identità del modello viene mantenuta e i percorsi dell'utensile dipendenti risultano obsoleti. Dopo una modifica del file di origine, rigenerare e verificare il lavoro. Per impostazione predefinita, nulla viene generato o postprocessato automaticamente. L'importazione è un singolo passo di annullamento. L'annullamento mantiene il vecchio modello finché il file non cambia di nuovo. Se il file è mancante o illeggibile, il modello viene conservato e il problema viene segnalato nella riga di stato.

Per fare in modo che i percorsi dell'utensile si aggiornino senza un clic, attivare **Regenerate toolpaths when a linked model changes** nella pagina **Tools and import** di **Settings**. È disattivata per impostazione predefinita. Quando è attiva, CamCraft attende che il file non sia cambiato per circa un secondo, lo importa di nuovo e poi rigenera le lavorazioni che la modifica ha reso Stale, come fa **Regenerate all stale**. Una lavorazione che era Stale prima della modifica viene lasciata all'utente. Una lavorazione che non può essere rigenerata mantiene il suo vecchio percorso dell'utensile, resta Stale ed è indicata per nome nella riga di stato. Nulla viene postprocessato né salvato. La rigenerazione è un passo di annullamento a sé, successivo all'importazione. Se il file cambia mentre è in corso una rigenerazione, CamCraft la lascia terminare, poi importa il file e rigenera di nuovo.

Un modello proveniente da un file SolidCraft `.sc` mantiene, dove possibile, le sue selezioni attraverso tale reimportazione. La selezione di una faccia o di una patch segue la faccia con lo stesso nome SolidCraft, e la selezione di una catena di spigoli segue la catena che corre tra le facce con gli stessi nomi su ciascun lato. Una selezione segue solo quando i nomi non lasciano alcun dubbio. Una selezione che non può seguire resta com'era, il rapporto di reimportazione la nomina (uno spigolo, per esempio, come `edge 'F2:bottom | F2:side:a'`), la lavorazione risulta da rivedere e la generazione continua a rifiutare la selezione persa, indicandola per nome.

**Save As** in un'altra cartella mantiene ogni collegamento relativo sullo stesso file. Prima del salvataggio, CamCraft riscrive ogni collegamento relativo rispetto alla nuova cartella (`parts/x.stl` salvato da `old/` in `new/` diventa `../old/parts/x.stl`), come un unico passo di annullamento che entra nella cronologia solo quando il salvataggio riesce. Un salvataggio non riuscito ripristina i collegamenti. I collegamenti assoluti e un salvataggio nella stessa cartella non cambiano, e nemmeno il primo salvataggio di un progetto mai salvato. Un collegamento che non può essere scritto in forma relativa (un file su un'altra unità o una cartella che non può essere letta) diventa il percorso assoluto. La finestra, lo script `cam.save` e il comando MCP `save_project` fanno tutti questo, e la riga di stato indica quanti collegamenti sono stati riscritti.

Per interrompere gli aggiornamenti, fare clic con il pulsante destro sul modello nel browser e scegliere **Unlink from** seguito dal nome del file. L'annullamento ripristina il collegamento. Il comando MCP `set_model_link` può creare un collegamento a un altro percorso o rimuovere il collegamento. Un file sorgente spostato richiede un nuovo collegamento; nella finestra non esiste ancora un comando Link to file. Vedere [apertura di un file dalla riga di comando](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Spostamento origine

Ogni piazzamento possiede un solo sistema di coordinate di lavoro {{ <icon name="tree-wcs" /> }}. Da G54 a G59 è solo l'etichetta che il post scrive per esso. Le altezze misurate a partire dallo spostamento origine leggono lo spostamento origine del piazzamento.

Nella pagina del sistema di coordinate pezzo (WCS), **Pick markers in viewport** accetta i marcatori del box, gli angoli del pezzo e i centri dei bordi circolari. Un marcatore del box ha la priorità quando i punti si sovrappongono. Un clic su un angolo del pezzo vi colloca l'origine; un bordo circolare fornisce il proprio centro.

In un piazzamento di fresatura, la pagina del sistema di coordinate pezzo (WCS) disabilita **Tilt about X (roll)**, **Tilt about Y (pitch)** e i pulsanti **Turn X+**, **Turn X-**, **Turn Y+** e **Turn Y-**, perché la fresatura esegue il taglio lungo l'asse Z della macchina e la generazione rifiuta uno spostamento origine inclinato rispetto a Z. Un suggerimento rimanda a **Part alignment** nella pagina Setup, che ruota invece il pezzo. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** e **Level** restano attivi. Un valore digitato viene applicato quando si esce dal suo campo, come un unico passo di annullamento. Su un tornio i campi di inclinazione e tutti e sei i pulsanti di rotazione restano attivi. Se uno spostamento origine di fresatura esistente è già inclinato, la pagina avverte che la generazione lo rifiuterà: fare clic su **Level**, quindi ruotare il pezzo con Part alignment.

I comandi di allineamento del piazzamento possono allineare un pezzo a partire da facce, assi, tre punti o la parete di un cilindro. Per un cilindro, scegliere **Pick wall**, selezionarne la parete curva, scegliere l'asse di destinazione e, facoltativamente, l'angolo o il ribaltamento, quindi scegliere **Apply cylinder**. **Place origin** può usare il box del grezzo, il box del modello o un vertice selezionato, mantenendo la rotazione del sistema di coordinate pezzo (WCS). Queste modifiche sono annullabili. MCP mette a disposizione gli stessi comandi per il cilindro e l'origine.

Quando un asse dello spostamento origine è ribaltato, la pagina del sistema di coordinate pezzo (WCS) mostra il rifiuto del post per quel ribaltamento, se il post lo rifiuta. La pagina indica che il programma è specchiato solo quando il post consente il ribaltamento. Senza assi ribaltati, la pagina non mostra alcuna nota sul ribaltamento.

La fresatura a spianare, la contornatura, la tasca e 2D Adaptive possono generare le caratteristiche selezionate in un piazzamento di fresatura allineato. Anche **3D Pocket**, **3D Adaptive** e **3D Finish** funzionano in questo caso, compresi i comandi di area e i contorni di limitazione selezionati nel riferimento del piazzamento. I comandi di area aggiuntivi sui tipi 2D, l'inclinazione combinata con le selezioni e i tipi di lavorazione non verificati vengono tuttora rifiutati con messaggi che li indicano per nome. Mantenere ogni selezione con il piazzamento a cui è destinata; la modifica dell'allineamento rende Stale le traiettorie interessate.

<a id="carrying-stock-to-the-next-setup"></a>

## Riporto del grezzo al piazzamento successivo

**New setup** con **Carry stock and WCS over** selezionato avvia il nuovo piazzamento da una copia del grezzo e della posizione dello spostamento origine del piazzamento attivo; riposizionare la copia per descrivere come il pezzo viene bloccato di nuovo.

La copia viene eseguita una sola volta. Se in seguito il grezzo del primo piazzamento viene ingrandito e il nuovo piazzamento usa ancora la propria copia non modificata, il post viene bloccato: il messaggio nomina entrambi i piazzamenti e indica di quanto il grezzo più grande sporge oltre la copia. Impostare di nuovo il grezzo del nuovo piazzamento, oppure lasciare che prenda ciò che il piazzamento precedente lascia. La copia di una copia viene confrontata con il primo grezzo da cui deriva. Un grezzo impostato dall'utente non viene confrontato.

Nella pagina Settings di qualsiasi piazzamento successivo al primo, la sorgente del grezzo può invece essere ciò che il piazzamento precedente lascia. La verifica, la lavorazione di ripresa e i controlli dei dispositivi portapezzo di quel piazzamento vedono allora il materiale lasciato dal piazzamento precedente, non il grezzo iniziale. CamCraft rifiuta tale scelta, indicandola per nome, quando non può verificare il riporto, per esempio tra piazzamenti su macchine diverse.

Un piazzamento laterale può trasportare il grezzo precedente attraverso qualsiasi rotazione attorno a X, Y o Z, non solo un quarto di giro (90 gradi): si trasportano anche un'inclinazione del trunnion di 30 gradi e una rotazione sghemba. Ciò che resta rifiutato, con un messaggio che lo nomina, è un trasporto tra piazzamenti su macchine diverse, una rotazione che specchia il pezzo, un trasporto su una macchina che non è una fresatrice e una rotazione inclinata su un grezzo gestito dal motore a campo. Per un trasporto laterale la simulazione a colonne mantiene un inviluppo conservativo: può conservare materiale in più, ma non rimuove mai materiale solo perché il piazzamento è stato ruotato. Leggere la nota sul trasporto nel rapporto di verifica.

Quando la cronologia dei tagli è troppo grande per essere letta in modo esatto (il numero delle colonne moltiplicato per il numero dei tagli supera dieci milioni), come dopo una sgrossatura dell'intero modello, un piazzamento di fianco viene riportato come inviluppo a colonne e non rifiutato. L'inviluppo non è mai più piccolo del corpo ed è al massimo di una cella più grande su una faccia ruotata, e i tagli successivi alla rotazione vengono registrati nelle colonne. Il piazzamento successivo non viene più valutato rispetto al blocco grezzo, quindi i suoi controlli del portautensile e del gambo non segnalano come pezzo il grezzo non tagliato. Qualsiasi altro rifiuto della lettura esatta, come una geometria non finita (valori non finiti), comporta ancora un rifiuto che indica il nome.

Un grezzo a box che mantiene la cronologia dei tagli conserva, attraverso una rotazione di fianco, di un quarto di giro o no, anche le pareti lavorate e le cavità, non solo le altezze delle colonne. Il riporto mantiene la geometria del volume spazzato dall'utensile e legge intervalli di materiale separati lungo le nuove colonne, e i tagli successivi, le operazioni di ritaglio del grezzo e le ulteriori rotazioni li mantengono. I controlli dei dispositivi portapezzo usano tali intervalli, quindi un dispositivo portapezzo può toccare una parete finita o stare in una cavità senza una falsa collisione. Un taglio successivo attraverso il pezzo viene comunque rilevato.

Il verdetto conserva un sovrataglio eseguito prima della rotazione, anche se quell'inviluppo lo nasconde nella nuova vista. Prima di conservare i sovratagli, tiene conto degli smussi, delle sbavature e delle marcature dichiarati dal piazzamento che si lascia, anche quando il piazzamento successivo parte da un nuovo blocco. Un taglio più profondo della finitura dichiarata resta un sovrataglio; un piazzamento successivo non può cancellarlo.

## Solo grezzo iniziale

Un grezzo creato da un modello può essere una fusione o un pezzo grezzo che, così come arriva, si trova già al di sotto del pezzo. Selezionare **The source model is raw stock only (not judged as the part)** nella pagina Stock quando il modello sorgente è quel pezzo grezzo e il pezzo finito è un modello a sé. Il controllo dei sovratagli del post non valuta allora il modello sorgente come pezzo. Una lavorazione che lavora il modello sorgente lo valuta di nuovo. CamCraft segnala, indicando il nome, quando un contrassegno non corrisponde più al suo modello.

Con il contrassegno attivo, un grezzo che alle sue altezze in ingresso è già al di sotto del pezzo blocca comunque il post, come un sovrataglio. Per accettare quel grezzo per la sessione, confermare di accettare le mancanze di materiale ereditate: il post confronta allora il grezzo che riceve con il grezzo che il programma lascia, sulla stessa griglia di simulazione, e riporta in una nota il numero delle celle che restano alle altezze in ingresso, la profondità peggiore e la sua posizione. Una mancanza nuova o più profonda blocca comunque il post. La conferma è disponibile tramite MCP: `set_raw_stock_only` con `report_inherited_deficits`. Vale solo per la sessione; l'apertura del progetto la annulla e mantiene il contrassegno.

La conferma ha un ambito ristretto. Riporta i deficit invariati solo per un unico piazzamento diritto sul motore del grezzo a colonne. Non li fa accettare dal controllo nei seguenti casi:

- la scansione del grezzo si estende su più di un piazzamento;
- una lavorazione pianificata usa una fresa per sottosquadri;
- il programma ha una torcia: la torcia asporta materiale che il grezzo a colonne non vede mai;
- un tastatore viene eseguito in un altro piazzamento.

Un programma a filo non legge mai la nota. La simulazione del grezzo rifiuta in ogni caso un taglio a filo e cita le leggi del filo, perché sono le leggi del filo a verificarlo.

Un programma composto di soli tastatori o di sole torce non esegue alcun taglio, quindi le sue lavorazioni non valutano alcun grezzo. La scansione del grezzo valuta quel programma e, quando non può trasferirne il grezzo da un piazzamento all'altro, il post lo rifiuta indicandolo per nome.

Al di fuori di questo ambito resta in vigore il controllo completo dei sovratagli.

## Piazzamento guidato: nuovo piazzamento

Nella pagina **Setups** (**Setup > Setups**), fare clic su **Guided setup…** per aprire la finestra **Piazzamento guidato: nuovo piazzamento**. La finestra guida attraverso quattro passaggi (o due quando **Set stock and WCS now** è disattivata), quindi crea e attiva il nuovo piazzamento in un unico passo di annullamento:

1. **Machine**: scegliere **Machine** e **Post processor** per questo piazzamento senza cambiare la macchina del documento né alcun altro piazzamento. L'elenco **Post processor** contiene i post adatti alla macchina scelta e inizia con il post del file macchina (quando questo è un post integrato adatto alla macchina e diverso dal post del documento). Deselezionare **Set stock and WCS now** (attiva per impostazione predefinita) per saltare le pagine Stock e Work origin: il piazzamento usa allora i valori predefiniti, e un blocco o un'origine digitati in precedenza non vengono applicati.
2. **Stock**: spuntare **Replace stock with a block** (primo piazzamento) o **Define a block** (piazzamento successivo) per posizionare un blocco allineato agli assi tramite **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** e **Bottom Z**.
3. **Work origin**: spuntare **Place the origin at XYZ** per impostare **Origin X**, **Origin Y** e **Origin Z** mantenendo l'orientamento esistente (usare l'editor normale per le selezioni nella vista o per le modifiche dell'orientamento).
4. **Review**: controlla il riepilogo del piazzamento prima di **Finish**. Quando si crea il primo piazzamento in presenza di lavorazioni non assegnate, spuntare **I understand these changes affect unassigned operations** per continuare.

La finestra della guida mantiene fisse l'altezza del corpo e l'area di stato, in modo che **Back**, **Next**, **Finish** e **Cancel** restino su una sola riga. Ogni motivo per cui non è possibile continuare compare come un semplice suggerimento, non come un errore, e **Next** e **Finish** sono i pulsanti principali. La guida dello strumento MCP lascia il post non impostato.

<a id="machines"></a>

## Macchine

Il pulsante dell'area di lavoro nel gruppo Setup monta una macchina integrata per Fresatura, Tornitura, Tornio-fresatura, Taglio al plasma, Elettroerosione a filo, Elettroerosione a tuffo o Taglio laser, e la barra multifunzione mostra solo le lavorazioni che quella macchina può eseguire. La tornio-fresatura è un tornio con utensili motorizzati, non una tornitura su una fresatrice: vedere [Tornio-fresatura](@/guide/check-and-post/machines.md#mill-turn). CamCraft include anche file macchina per diverse fresatrici Tormach. La finestra **Machines**, che si apre dal nodo Machine di un piazzamento nel Browser, consente di scegliere e modificare la macchina. La sua pagina **Library** permette di sfogliare, convalidare e modificare i file macchina `.mch`. Vedere [Tipi di macchina](@/guide/check-and-post/machines.md) per ciò che ciascun tipo consente.

La finestra **Machines** ha due pagine: **This setup** e **Library**. Si apre su **This setup**. La pagina Library ha una casella di ricerca e i pulsanti di origine **All**, **Shipped**, **My machines**, **In project** e **Favourites**. La tabella sotto di essi ha un gruppo per ciascun tipo di macchina: Mill, Lathe, Mill-turn, Plasma, Waterjet, Laser, Wire EDM e Sinker EDM. **My machines** elenca i file macchina aggiunti dall'utente. Un file macchina aggiunto (nuovo, copia, importazione) riceve una stella, che si può togliere. **Favourites** elenca le macchine con la stella; la pagina si apre su questo pulsante quando una macchina ha la stella, altrimenti su **All**. La macchina usata dal piazzamento resta nell'elenco con ogni pulsante. Una ricerca o un pulsante di origine apre ogni gruppo che contiene un risultato. La scheda dei dettagli mostra le proprietà della macchina selezionata. **New...** nel piè di pagina elenca i tipi e crea un nuovo file macchina del tipo scelto. Il piè di pagina resta visibile mentre si scorre la tabella o la scheda.

Un clic singolo seleziona una macchina da esaminare e non modifica il piazzamento. L'elenco **Use for** nella parte superiore della pagina indica il piazzamento attivo, e il pulsante nel piè di pagina riporta **Use for <setup>** con quel nome. Fare clic sul pulsante, o fare doppio clic su una riga valida e non montata della tabella, per assegnare la macchina selezionata al piazzamento attivo in un unico passo di annullamento (Ctrl+Z o Cmd+Z ripristina la macchina precedente). La finestra può mostrare un piazzamento che non è quello attivo. In tal caso la pagina Library riporta `<setup> is not the active setup`, e il pulsante e il doppio clic scrivono comunque la macchina del piazzamento attivo. Se la macchina selezionata è già montata, il pulsante è disattivato e `Cannot assign:` lo segnala. Una macchina che non supera la convalida mostra `Cannot assign - fails validation`; i motivi del rifiuto sono righe di Issues.

L'elenco delle macchine, l'elenco dei portautensili della finestra della libreria utensili, gli elenchi dei materiali delle righe di taglio e gli elenchi degli utensili e dei portautensili di origine della guida utensile hanno un campo di testo in cima all'elenco aperto. La digitazione filtra le voci (senza distinzione tra maiuscole e minuscole, qualsiasi parte del nome); i tasti freccia spostano la selezione, Enter sceglie ed Escape chiude l'elenco e mantiene il valore precedente.

Un file macchina dichiara dati quali la corsa degli assi, l'intervallo del numero di giri del mandrino e il supporto della maschiatura rigida. Prima di eseguire il post, CamCraft controlla un programma rispetto ai dati dichiarati dalla macchina montata. Un file macchina non garantisce che una macchina reale sia sicura da far funzionare: controllarne i numeri sul manuale della propria macchina.

## Piazzamenti su macchine diverse

I piazzamenti possono trovarsi su macchine o post diversi. Ciascun gruppo di questo tipo genera sulla propria macchina, e Post scrive un file NC per ogni macchina e post, ciascuno controllato rispetto alla propria macchina.

<a id="setup-sheets"></a>

## Schede di piazzamento

La pagina Setups elenca gli utensili di ogni piazzamento in ordine di cambio, con le lunghezze di taglio e in rapido e il tempo stimato. **Export setup sheets…** scrive una pagina di testo per ogni piazzamento. L'esecuzione del post non le scrive.

Anche ogni lavorazione generata mostra il proprio tempo stimato: sulla sua riga nel Browser ("est 2:06"), sulla fascia di stato della sua pagina Properties e sulla sua riga sotto il relativo utensile nella Tool list, con il tempo di taglio e quello in rapido separati (il tempo di taglio include i tempi di sosta dei cicli). Una lavorazione non aggiornata, fallita, bloccata o mai generata non mostra alcun tempo ("stale" o "-"), mai 0. Ogni riga utensile della Tool list è la somma delle sue lavorazioni più 20 s per ogni caricamento dell'utensile, mostrati in una riga separata "tool change" (cambio utensile). Finché una lavorazione non è aggiornata, la sua vecchia traiettoria conta ancora nella riga dell'utensile, quindi la somma delle righe delle lavorazioni non corrisponde a quella riga finché non la si rigenera. Tramite MCP, `get_job` fornisce per ogni lavorazione aggiornata `est_s`, `est_cut_s` e `est_rapid_s` in secondi.

Sotto la riga di una lavorazione con **Entry positions (pre-drilled)** attivo, la scheda indica all'operatore di eseguire prima i fori di inserimento. Con un percorso dell'utensile aggiornato che scende in fori già eseguiti, elenca ogni inserimento: la sua posizione, la Z più bassa della penetrazione in quel punto, il diametro della punta da trapano e il nome e l'utensile della lavorazione Drill. Se la traiettoria non scende in alcun foro eseguito (per esempio perché la punta da trapano è troppo sottile), la scheda lo segnala e indica che l'inserimento della lavorazione resta valido. Se il percorso dell'utensile non è aggiornato, la scheda segnala che le posizioni di inserimento non sono note: generare la lavorazione. Le posizioni sono i punti in cui una discesa rettilinea in avanzamento della lavorazione incontra, entro 0.001 mm, una discesa analoga di una precedente lavorazione Drill nello stesso piazzamento. Una lavorazione senza questa opzione non stampa nulla.

Per sapere quale unità e quale punto zero usa ciascun numero, vedere [Unità e coordinate](@/guide/reference/units-and-coordinates.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
