+++
title = "Procedure comuni"
description = "Procedure per attività, dalla spianatura di un blocco alla nuova post-elaborazione per un'altra macchina."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Brevi procedure pratiche, una per attività. Non sono un riferimento: ciascuna rimanda alla pagina che spiega la schermata in dettaglio. Ogni procedura termina allo stesso modo: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, quindi {{ <icon name="act-post" /> }} **Post**, che, se qualcosa non è sicuro, rifiuta indicandone il nome (vedere [Interpretare un rifiuto](@/guide/reference/refusals.md)). Una post-elaborazione riuscita non è una garanzia; leggere il programma ed eseguirlo a vuoto ([Post-elaborazione](@/guide/check-and-post/posting.md)).

Le procedure usano un unico pezzo di esempio: `testdata/models/Milling-test.step` nel repository, un piccolo modello STEP. Qualsiasi pezzo STEP proprio funziona allo stesso modo.

Tutte le procedure iniziano allo stesso modo: {{ <icon name="folder-open" /> }} **Model** per importare il pezzo, {{ <icon name="tree-stock" /> }} **Stock** per descrivere il blocco, {{ <icon name="tree-wcs" /> }} **Origin** per posizionare l'origine pezzo, {{ <icon name="tools" /> }} **Tools** > **New tool…** per creare gli utensili ([Primo utilizzo](@/guide/getting-started/first-run.md)).

## Fresatura a spianare della parte superiore del grezzo

1. Nella pagina **Stock** scegliere Box e usare **Fit to Models** affinché il blocco copra il pezzo. Fit to Models applica prima l'asse, la forma, la posizione e la rotazione del grezzo impostati in bozza nella pagina, quindi non è necessario fare clic su Apply prima di usarlo. Ogni faccia del box ha il proprio sovrametallo: assegnare alla faccia superiore il materiale in più che si vuole spianare.
2. Creare una fresa piana o una fresa per fresatura a spianare in **Tools** > **New tool…**, più grande della larghezza di passata desiderata.
3. Aggiungere **Face** nella scheda **2D**. Esegue il taglio dalla parte superiore del grezzo fino alla parte superiore del pezzo, con passi di 0.5 mm. Per modificarlo, usare **Cut Z** e, sotto **Levels**, **Stepdown** in **Heights**. In **Passes** impostare **Stepover (Y spacing)**.
4. Fare clic su **Generate**, quindi su **Simulate**: l'utensile deve ripulire tutta la parte superiore del grezzo. **Deviate** mostra l'eventuale materiale rimasto.

Per saperne di più: [Lavorazioni](@/guide/operations/_index.md).

## Squadrare un blocco in due piazzamenti

1. Preparare il primo lato come sopra: **Face**, quindi **Contour** lungo l'esterno, lasciando il materiale che si vuole conservare per la passata finale.
2. Setup > **Setups** > **New setup**, con **Carry stock and WCS over** selezionato. Il nuovo piazzamento parte da una copia del grezzo e dell'origine pezzo del primo.
3. Riposizionare il grezzo e l'origine pezzo per descrivere il blocco ribaltato (la pagina Settings del piazzamento contiene l'allineamento, compresi i ribaltamenti come **Flip over X**).
4. Nella pagina Settings del nuovo piazzamento, impostare come sorgente del grezzo ciò che il primo piazzamento lascia, affinché la verifica veda il blocco spianato e profilato.
5. Aggiungere **Face** fino allo spessore finale. **Generate**, **Simulate**.
6. **Post** scrive il programma per ogni piazzamento. CamCraft rifiuta un grezzo riportato che non può verificare, per esempio tra piazzamenti su macchine diverse.

Per saperne di più: [Piazzamenti](@/guide/set-up/setups.md).

## Tasca e contornatura di un pezzo 2D

1. Importare il modello STEP e impostare il grezzo come sopra.
2. Aggiungere **Pocket** nella scheda **2D**. In **Geometry**, selezionare nella finestra di visualizzazione la faccia del fondo della tasca o il suo anello di spigoli (un clic seleziona l'intera faccia).
3. In **Heights** impostare **Bottom Z** sul fondo della tasca e impostare **Stepdown** sotto **Levels**. In **Passes** impostare **Stepover** e **Stock to leave** in modo che la sgrossatura lasci materiale per una passata di finitura.
4. Fare clic su **Generate**. Aggiungere un secondo **Pocket** o un **Contour** sulla stessa geometria con **Stock to leave** a zero per la passata di finitura, e **Contour** lungo l'esterno allo stesso modo. Per la finitura di una parete con un solo utensile, si può anche attivare **Finish in this operation** in **2D Contour** (contornatura) (**Passes** -> **Finish allowance**, **Finishing passes** e **Spring passes**) invece di aggiungere una seconda lavorazione; mantenere lavorazioni di sgrossatura e finitura separate ogni volta che serve un utensile diverso, una strategia di inserimento diversa o una passata di finitura **Pocket** separata.
5. **Simulate** e **Deviate**; i pulsanti **Frame gouge** e **Frame rest** portano la vista sui punti peggiori.

## Forare e maschiare una serie di fori

1. Aggiungere **Drill** nella scheda **Drill**. Fare clic su **Detect holes** per trovare i fori nel modello, oppure selezionare i fori manualmente: fare clic su **Pick holes** nella scheda Geometry, quindi fare clic nella vista sulla parete o sul bordo circolare di un foro per aggiungerlo, e fare clic su un foro in elenco per toglierlo. Ogni selezione è un passo di annullamento. I clic funzionano nella modalità di selezione predefinita Models, e il secondo clic di un doppio clic non toglie il foro appena aggiunto. Al termine fare clic su **Stop picking holes**. Le lavorazioni Bore e Thread (filettatura) hanno lo stesso pulsante; tramite MCP, `add_picked_hole` e `remove_picked_hole` fanno lo stesso.
2. Scegliere il ciclo (**Cycle**): centratura, foratura con punta da trapano, foratura a tratti (peck), foratura profonda o maschiatura. Per la foratura a tratti (peck), impostare **Peck depth**.
3. Aggiungere una lavorazione per ogni utensile: prima una punta per centrare, poi la punta da trapano, poi un maschio per filettare (oppure una lavorazione **Thread** nella scheda **2D** per la fresatura del filetto).
4. **Generate** per ciascuna, **Simulate** e **Post**. La maschiatura rigida richiede una macchina che dichiari di supportarla; una macchina senza tale supporto viene rifiutata, con un messaggio che ne indica il nome.

## Smusso e sbavatura dei bordi

1. Aggiungere **Chamfer** nella scheda **2D** per i bordi selezionati, oppure **Deburr** nella scheda **3D** per rompere tutti gli spigoli.
2. Usare un utensile per smusso o una piccola fresa a testa sferica; impostarne le dimensioni in **Tools**.
3. **Generate**, quindi **Deviate** per controllare la rottura degli spigoli rispetto al modello.

## Sgrossare e finire una superficie in 3D

1. Aggiungere **Adaptive** nella scheda **2D** o una strategia di sgrossatura 3D sotto **3D Pocket**, con **Stock to leave** in **Passes** per la finitura.
2. Aggiungere **3D Finish** e scegliere una strategia (parallela, a cresta costante, waterline, pencil e altre). Usare una fresa a testa sferica.
3. Per la lavorazione del materiale residuo, usare l'impostazione **Rest roughing** nella sgrossatura, in modo che lavori su ciò che ha lasciato la lavorazione precedente.
4. **Generate** per ciascuna, **Simulate**, **Deviate**: cercare prima i punti in cui l'utensile ha asportato materiale oltre la superficie del modello, poi il materiale residuo.

## Tornire un pezzo semplice al tornio

1. Fare clic sul pulsante della modalità macchina accanto alle schede della barra multifunzione e scegliere **Turning**. La barra multifunzione ora include la scheda **Turn**.
2. Impostare il grezzo come cilindro e l'origine pezzo sul mandrino autocentrante o sulla faccia frontale.
3. Aggiungere **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** e **Part**, in quest'ordine, ciascuna con il proprio utensile.
4. **Generate** per ciascuna in ordine, **Simulate**, quindi **Post** con il post-processor Fanuc Lathe.

## Taglio di un pezzo da lastra

Su un router: seguire la procedura completa in [Il primo pezzo su router](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, angolo `G54`, `Drill`, `2D Pocket` e `2D Contour` con ponticelli di tenuta — **Tab count**, **Tab width** e **Tab height** sotto **Passes** — oltre alle note sul router da officina RichAuto DSP A11).

Su un tavolo plasma: fare clic sul pulsante della modalità macchina e scegliere **Plasma cutting**, aggiungere un **Plasma Profile** e impostare **Compensation** e **Direction** nella sua pagina. Creare l'utensile torcia con **Kerf width**; **Pierce height** si trova nella pagina della lavorazione.

**Simulate** e **Post** come di consueto.

## Rieseguire la post-elaborazione di un lavoro per un'altra macchina

1. Aprire la pagina **Machine** del piazzamento e **Load machine (.mch)**, oppure scegliere un'altra macchina, quindi sceglierne il post-processor nella pagina **Post**.
2. Rigenerare le lavorazioni non aggiornate (**Regenerate all stale**, oppure **Generate** su ciascuna).
3. **Post**. Leggere che cosa viene rifiutato: un rifiuto per limite della macchina indica l'asse o l'impostazione e il limite. Correggere il piazzamento, non il limite.

## Usare la libreria utensili

**Tools** può esportare una libreria (**Export library…**) e **Import library…** ne rilegge una, così gli utensili vengono riutilizzati in più lavori.

## Salvare una disposizione dei pannelli

Dopo aver disposto i pannelli, aprire **View > Panels > Panel setups...**. Inserire un nome e scegliere **Save current setup**. Scegliere **Load** accanto a una disposizione salvata per ripristinarla, oppure **Delete** per rimuoverla. **Reset layout** ripristina la disposizione predefinita.

La disposizione salvata conserva i pannelli aperti, le dimensioni delle suddivisioni, l'ordine delle schede, le schede attive, i pannelli compressi e le posizioni delle finestre mobili.

Non serve una configurazione salvata per mantenere i pannelli dove sono stati messi. Quando CamCraft si chiude, conserva la disposizione di quel momento e l'avvio successivo si apre con essa: un riquadro Properties spostato a sinistra, sotto il Browser, è ancora lì. **Open with the panels as they were at the last close** è attiva per impostazione predefinita. Disattivarla per avviare con il layout predefinito. Un ripristino (**Reset layout**, oppure **Reset to default** in questa finestra) prima della chiusura dà il layout predefinito al successivo avvio. Se la disposizione dell'ultima chiusura non può essere letta, viene usata l'ultima configurazione salvata o caricata, altrimenti il layout predefinito, e la riga di stato ne indica il motivo.

Le configurazioni dei pannelli sono impostazioni dell'applicazione contenute in `panel-setups.json`, separate dal progetto. Il caricamento di una disposizione modifica lo stato della vista e non entra nella cronologia di annullamento.

## Non ancora disponibile

L'importazione di una libreria utensili da un altro sistema e una modalità macchina per router (i ponticelli oggi funzionano in una contornatura su fresatrice) non sono descritte qui perché non sono ancora in `main`.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
