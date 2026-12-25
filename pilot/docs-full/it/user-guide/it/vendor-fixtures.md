> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Usare il file STEP di un dispositivo portapezzo o di una morsa da macchina utensile di un fornitore

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

I fornitori di piastre di fissaggio, piastre di base e morse da macchina utensile modulari pubblicano modelli STEP della propria attrezzatura. Questa pagina mostra come importarne uno in CamCraft come dispositivo portapezzo, ruotarlo nell'orientamento corretto, posizionarlo sulla macchina e salvarlo nella libreria dei dispositivi portapezzo. Le etichette riportate di seguito sono quelle mostrate dall'app.

## 1. Aprire il modello: unità e scala

1. Scegliere **File > Model** (Ctrl+O) e selezionare il file `.step` (o `.stp`).
2. Un file STEP che dichiara i pollici viene letto in pollici e mostrato in millimetri. Controllare una quota nota confrontandola con il disegno del fornitore (per esempio, la lunghezza totale di una piastra). Se è errata di un fattore 25.4, l'unità del file non è quella indicata dal disegno; prima di proseguire, chiedere al fornitore un modello metrico o corretto.
3. La pagina **Post** del piazzamento offre la scelta **Program units**, **Millimeters** o **Inches**. Cambia il modo in cui i numeri vengono mostrati e digitati, e l'unità del programma postprocessato. Il modello stesso è sempre memorizzato in millimetri.
4. Un complesso STEP che sposta, ruota o ripete un pezzo tramite le sue occorrenze viene rifiutato, e il messaggio indica il nome del corpo. CamCraft non applica ancora i posizionamenti dei complessi (#6707). Prima di #6707 un pezzo di questo tipo veniva importato nel posto sbagliato, oppure in una sola copia. Chiedere al fornitore il modello come pezzo unico, oppure esportarlo da un programma CAD come pezzo unico senza la struttura del complesso.

## 2. Orientarlo perché appoggi sulla tavola

Il modello deve appoggiare sulla tavola della macchina con la faccia di montaggio rivolta verso il basso.

1. Selezionare il modello importato nell'albero del browser per aprire la sua pagina **Model**. I pulsanti **Turn X+ / X- / Y+ / Y- / Z+ / Z-** ruotano il modello di un quarto di giro intorno agli assi globali e hanno effetto immediato.
2. Per qualsiasi altro angolo, digitare **Tilt about X (roll)**, **Tilt about Y (pitch)** e **Turn about Z (yaw)** in gradi (e **X**, **Y**, **Z** per spostarlo), quindi premere **Apply**. Ogni modifica è un singolo passo di annullamento. (I comandi di rotazione e **Align WCS (3-2-1)** in **Setup > Origin** spostano il sistema di coordinate di lavoro del piazzamento, non il modello. Non usarli per mettere in piedi un dispositivo portapezzo.)
3. Prima di proseguire, guardare il modello dall'alto: il pezzo deve stare nel modo in cui starà sulla macchina.

## 3. Contrassegnarlo come dispositivo portapezzo

1. Nell'albero del browser, aprire il menu del modello e scegliere **Use as fixture** (oppure **Stop using as fixture** per annullare).
2. Per un dispositivo portapezzo vengono controllate le collisioni con i percorsi dell'utensile. Non viene lavorato: CamCraft rifiuta una lavorazione la cui sorgente è un dispositivo portapezzo.
3. Per aggiungere un dispositivo portapezzo direttamente da un file, aprire il nodo **Fixtures** del piazzamento e scegliere **Import fixture…**.

## 4. Posizionarlo sulla macchina

1. Aprire **Setup > Setups**, trovare il dispositivo portapezzo nella sezione **Fixtures** e scegliere **Locate part…** nella sua riga.
2. Selezionare da uno a tre accoppiamenti: una faccia o un vertice del pezzo, poi la faccia o il vertice del dispositivo portapezzo su cui appoggia. Accoppiamenti tipici sono un fondo, una ganascia fissa e una battuta (tre punti, 3-2-1).
3. Se necessario, impostare un offset in millimetri o una rotazione in gradi, quindi scegliere **Apply locate**. CamCraft rifiuta un posizionamento che mette il pezzo all'interno del dispositivo portapezzo e ne spiega il motivo.
4. Lo stesso posizionamento si può avviare dalla riga **Locate in fixture** del pezzo nella pagina del modello.

## 5. Salvarlo nella libreria e riutilizzarlo

1. Nel nodo **Fixtures** del piazzamento, scegliere **Save fixture to library…**. CamCraft chiede conferma prima di sostituire una voce con lo stesso nome.
2. In un altro piazzamento o documento, aprire il nodo **Fixtures** e scegliere **Insert from library…**, quindi selezionare la voce.

## 6. Limiti da conoscere

- **Apertura fissa delle ganasce.** Il modello di morsa da macchina utensile di un fornitore ha una sola apertura delle ganasce. Modellarlo con l'apertura che si userà, oppure usare le morse da macchina utensile parametriche integrate (rilasciate nella PR #802, #788).
- **Griglia di fori della piastra di fissaggio.** Le piastre di fissaggio integrate posizionano i dispositivi portapezzo su una griglia di fori in un solo passaggio (rilasciate nella PR #823, #819). Usare **Locate part…** per posizionare un dispositivo portapezzo che non si trova sulla griglia di una piastra.
- **Controllare le distanze di sicurezza.** Il modello è accurato solo quanto il file del fornitore. Controllare la distanza di sicurezza sull'attrezzatura reale prima del primo taglio.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
