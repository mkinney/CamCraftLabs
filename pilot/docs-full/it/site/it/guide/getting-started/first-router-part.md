+++
title = "Il primo pezzo su router"
description = "Programmare un pezzo ricavato da pannello sulla Sienci AltMill 4x4 (grblHAL) e preparare l'output per i router da officina RichAuto DSP A11."
weight = 5
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa guida illustra un lavoro su router CNC per materiali in pannelli, dalla definizione del grezzo fino a un file `.nc` verificato, usando il profilo macchina **Sienci AltMill 4x4** di CamCraft e il post integrato **grblHAL** (`assets/posts/grblhal.cps`), oltre a note di officina per i router a controller palmare **RichAuto DSP A11**.

Progetto di accompagnamento nel repository: `examples/first-router-part.camproj` (piastra a staffa da `140 × 100 × 12 mm` centrata su un grezzo in pannello da `200 × 160 × 12 mm`). È possibile aprirlo nell'app con **Open** oppure eseguirlo senza interfaccia grafica tramite la [guida alla CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Procedura guidata: da un disegno 2D a un programma per router

I paragrafi seguenti illustrano in dettaglio il pezzo del progetto di accompagnamento. Gli stessi passaggi valgono per qualsiasi pezzo da pannello ricavato con il taglio a partire da un disegno 2D:

1. **Preparare il pannello e la macchina.** Caricare la propria macchina router (per esempio **Tormach 24R** o **Sienci AltMill 4x4**), impostare un grezzo **Box** corrispondente allo spessore e alle dimensioni del pannello nella pagina **Stock** e importare il profilo DXF 2D sulla faccia superiore del grezzo.
2. **Eseguire il taglio del contorno esterno con ponticelli di tenuta.** Aggiungere una lavorazione **2D Contour** sulla catena del profilo esterno, scegliere una fresa a candela piatta (per esempio `EM-0400-2FL`) e nella scheda **Passes** impostare **Tab count**, **Tab width** e **Tab height** in modo che il pezzo resti unito al pannello nella passata di fondo. I ponticelli sono attivi quando `Tab count` è maggiore di `0`; non esiste un interruttore separato. Fare clic su **Generate** e controllare il percorso dell'utensile nella vista grafica.
3. **Generare con il post ed eseguire un taglio a vuoto.** Fare clic su **Post** per scrivere il file G-code per il controller del router. Eseguire sempre un taglio a vuoto di prova sopra il piano di sacrificio prima di eseguire il taglio del materiale.

## Macchina, grezzo in pannello e G54 sullo spigolo

1. **Selezionare il profilo del router e il post.** Aprire il selettore macchina e scegliere **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, mandrino `1200–24000 RPM`). Impostare il post processor su **grblHAL** (`grblhal.cps`). Vedere [Macchine](@/guide/check-and-post/machines.md) per il modo in cui CamCraft modella i router nel tipo di macchina `mill`.
2. **Definire il grezzo in pannello (`Setup > Stock`).** Usare un grezzo `Box` da `200 × 160 × 12 mm` attorno al modello da `140 × 100 × 12 mm`. In questo modo resta un bordo di fissaggio di `30 mm` su tutti e quattro i lati per brida perimetrali, viti in ottone o nastro biadesivo sopra il piano di sacrificio in MDF.
3. **Modellare le brida se si trovano vicino a un taglio.** CamCraft non dispone ancora di un generatore dedicato di piani di sacrificio, tavole a vuoto o brida per router: modellare le brida fisiche come dispositivo portapezzo (vedere [Bloccaggio del pezzo](@/guide/set-up/workholding.md)) oppure mantenere la quota di ritiro a distanza sicura sopra le teste degli elementi di fissaggio.
4. **Impostare uno spostamento origine sullo spigolo (`G54`).** In **Setup > Origin**, collocare `G54` sullo **spigolo superiore anteriore sinistro** del grezzo in pannello (`X = -100`, `Y = -80`, `Z = 12` nelle coordinate del documento). Nel G-code generato dal post (`G54`), ogni coordinata X/Y resta positiva entro `0..200 mm × 0..160 mm`. Le profondità di taglio sono negative rispetto alla faccia superiore del pannello: la contornatura raggiunge `-12 mm` e la punta da trapano raggiunge `-14.803 mm` per l'uscita dal fondo (`1 mm` oltre il diametro pieno più `1.803 mm` per la cuspide a `118°` della punta da trapano sotto il grezzo da `12 mm`). Ciò corrisponde a una piastrina di azzeramento Z sullo spigolo o a un disco di azzeramento appoggiato sul pannello. Vedere [Unità e coordinate](@/guide/reference/units-and-coordinates.md) per maggiori informazioni sull'orientamento del sistema di coordinate pezzo.

## Scelta dell'utensile (fresa a candela piatta e punta da trapano)

Aprire **Setup > Tools** e aggiungere due utensili da taglio da catalogo:

- **Fresa a candela piatta (`EM-0600-4FL`):** diametro `6 mm`, raggio di arrotondamento sugli spigoli `0 mm`, lunghezza dei taglienti `15 mm`, diametro del gambo `8 mm`, `9500 RPM`, avanzamento `1800 mm/min`. L'estremità piatta esegue il taglio del fondo della tasca e del profilo esterno con lo stesso utensile. Prima di lavorare il profilo, confrontare sempre la lunghezza utilizzabile dei taglienti con lo spessore del pannello: qui i taglienti da `15 mm` superano con margine il pannello da `12 mm`, mentre un pannello da `18 mm` spingerebbe il gambo più largo da `8 mm` contro la parete del grezzo non tagliata e provocherebbe un rifiuto per lunghezza utile.
- **Punta da trapano (`DR-0600`):** punta da trapano elicoidale da `6 mm` (lunghezza dei taglienti `18 mm`, `7500 RPM`, avanzamento `620 mm/min`) per i quattro fori di montaggio d'angolo da `Ø6.2 mm`. La punta da trapano elicoidale esegue i fori passanti prima che i tagli di fresatura liberino il pezzo.

Su legno secco, MDF o compensato, impostare **Coolant = Off** in ogni lavorazione, in modo che il post non attivi il refrigerante a getto (`M8`). Vedere [Utensili](@/guide/set-up/tools.md) e [Piazzamenti](@/guide/set-up/setups.md).

## Ordine di taglio e lavorazioni

Ordinare le lavorazioni dall'interno verso l'esterno, in modo che il pannello circostante continui a tenere rigido il pezzo fino all'ultimo taglio (vedere [Ordine delle lavorazioni](@/guide/check-and-post/order-of-operations.md) e [Lavorazioni 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (scheda Drill > Drill).** Fare clic su **Detect holes** su `router-part` per inserire i quattro fori passanti mentre il pannello è completamente integro. Lasciare **Cycle** su `Auto` (`grblhal.cps` genera la foratura profonda universale `G73` con rottura del truciolo quando è impostato un incremento di `4 mm`), **Clearance** a `Top of stock + 15 mm`, **Retract** a `Top of stock + 5 mm` e **Coolant = Off**. I fori passanti rilevati comprendono un'uscita di `1 mm` oltre il diametro pieno (più la cuspide di `1.803 mm` a `118°` della punta da trapano) sotto il grezzo da `12 mm`: il fondo di foratura generato dal post per la punta da trapano è `-14.803 mm` in `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` per il primo foro). Controllare questa profondità prima di far lavorare la punta da trapano.
2. **`2D Pocket1` (scheda 2D > Pocket).** Selezionare la faccia del fondo dell'incavo centrale `50 × 30 × 4 mm` usando `EM-0600-4FL`. Usare la strategia `Waterline`, **Entry = Helix** (raggio dell'elica `1.2 mm`), incremento laterale di `3 mm`, profondità di passata di `2 mm`, avanzamento di penetrazione di `400 mm/min` e **Coolant = Off**.
3. **`2D Contour1` (scheda 2D > Contour — per ultima, con ponticelli di tenuta).** Selezionare le catene di spigoli inferiori esterni di `router-part` usando la stessa fresa a candela piatta `EM-0600-4FL`, in modo che `Drill` -> `Pocket` -> `Contour` richieda un solo cambio utensile manuale (`T1 M6` -> `T2 M6`):
   - Mantenere **Side = Outside** e la compensazione della fresa **In computer** (`G40`).
   - Impostare **Top** su `Top of stock (0 mm)`, **Bottom** su `Bottom of stock (0 mm)` e **Stepdown** su `4 mm` (tre passate in profondità: `-4`, `-8`, `-12 mm`).
   - Nella scheda **Passes**, impostare i ponticelli di tenuta: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Nella passata finale a tutta profondità, la fresa scavalca quattro ponticelli di `8 mm` sul perimetro, così la staffa finita resta fissata al pannello invece di staccarsi e finire contro l'utensile.

## Simulare, controllare le distanze di sicurezza e generare il file `.nc` con il post

Fare clic su **Simulate**, scorrere `Drill1` -> `2D Pocket1` -> `2D Contour1` e controllare **Deviate**:

- Verificare che i sovratagli siano `0` e confermare che i quattro ponticelli di tenuta perimetrali restino uniti allo sfrido esterno del pannello.
- Piccoli raccordi interni di `3 mm` restano non tagliati negli angoli vivi a `90°` della tasca (materiale in eccesso lasciato da una fresa a candela rotonda da `6 mm`, non un sovrataglio).
- Controllare la distanza di sicurezza sia per la contornatura (`-12 mm` Z in `G54`) sia per lo sfondamento della punta da trapano (`-14.803 mm` Z: `1 mm` oltre il diametro pieno più il cono di punta di `1.803 mm` al di sotto del grezzo da `12 mm`). Confermare che il piano martire consenta questa penetrazione e che tutte le viti e gli altri elementi di fissaggio restino fuori dalle traiettorie della punta da trapano e della contornatura per tutta la loro profondità di taglio.

Fare clic su **Post** (con **grblHAL** selezionato) per scrivere `first-router-part.nc`. Un programma valido inizia con l'intestazione metrica di `grblhal.cps`, solleva con `G53 G0 Z0` prima di ogni `T<n> M6`, esegue `G54`, la foratura a rottura truciolo `G73` per `Drill1`, l'inserimento a elica per `2D Pocket1`, le passate perimetrali con ponticelli per `2D Contour1` e termina correttamente con `G53 G0 Z0` / `M30` (e non emette righe `G43`, `G49` o `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Casi di rifiuto comuni per i router

Diverse barriere di sicurezza proteggono i lavori su router prima che venga scritto un file `.nc` (vedere [Post e verifica](@/guide/check-and-post/posting.md) e [Riferimento sui casi di rifiuto](@/guide/reference/refusals.md)):

- **Compensazione della fresa `G41` / `G42`:** `grblhal.cps` rifiuta la compensazione Control o Wear e la nomina nel messaggio (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Mantenere selezionato **In computer**.
- **Maschiatura rigida (`G84`):** `grblhal.cps` rifiuta i cicli di maschiatura `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Altezze di distanza di sicurezza o di ritiro mancanti / `AfterOperation::Home`:** `grblhal.cps` rifiuta una lavorazione senza un piano di distanza di sicurezza o di ritiro dichiarato, e rifiuta un'azione `Home` dopo una lavorazione.
- **Limiti della velocità di rotazione del mandrino:** i valori di RPM superiori a `24000` (o i valori negativi/non finiti) vengono rifiutati in base all'intervallo di giri del mandrino di `Sienci AltMill 4x4`.
- **Tastatura su grblHAL:** le lavorazioni di tastatura vengono rifiutate da `grblhal.cps`.
- **Portata del gambo e collisioni con la tavola della macchina / il dispositivo portapezzo:** i tagli profondi che superano la `flute_len` utile con un gambo più grande, o i percorsi dell'utensile con una collisione contro i dispositivi portapezzo o i limiti Z, non superano la verifica e impediscono il post.

## Router da officina con RichAuto DSP A11

CamCraft include il post-processor dedicato `richauto.cps` per **RichAuto DSP A11**. Scrive file `.mmg` metrici. I profili macchina Laguna e Grizzly non sono ancora inclusi; configurare e controllare un file macchina per il proprio router. Il programma grblHAL riportato sopra non è un programma RichAuto.

Il post RichAuto prevede per impostazione predefinita un solo utensile per programma. Un cambio manuale all'interno di un programma richiede l'opzione del post `ReadT`, una pulsantiera impostata su Read T e un file macchina che dichiari i cambi utensile manuali. Seguire queste procedure di preparazione del controllo numerico, tratte dai manuali operatore OEM pubblici di RichAuto DSP A11:

- **Formattazione della chiavetta USB (`FAT16` / `FAT32`) e nomi file `8.3`:** formattare l'unità flash USB in **`FAT32`** (o `FAT16`; le unità da `2–8 GB` sono in genere le più affidabili — evitare exFAT o NTFS) e assegnare a ogni file un nome rigorosamente **`8.3`** in ASCII maiuscolo senza spazi (per esempio `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Copiare i programmi più grandi di alcune centinaia di kilobyte da `U-Disk` nella memoria interna del DSP (`512 MB`) prima di premere avvio, così le disconnessioni USB non possono arrestare il movimento a metà taglio.
- **Verificare `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Impostare **`AbsCntr = Off`** in modo che vengano usati i centri d'arco incrementali (`I`/`J`, coerenti con `G91.1`) invece di interpretare `I`/`J` come coordinate assolute del centro, cosa che trasforma i piccoli archi in ampi cerchi.
  - Controllare `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` e `Ign G40` rispetto al cablaggio del router prima di tagliare il grezzo.
- **Calibrare il disco di azzeramento Z (`C.A.D Thickness`):** misurare con un calibro l'altezza in millimetri del disco di azzeramento in alluminio o ottone e salvare esattamente quel valore in **`MENU -> Machine Setup -> C.A.D Thickness`**. Muovere in jog X e Y fino all'angolo anteriore sinistro del pannello (`G54` `(0, 0)`) e premere **`XY→0`** per impostare l'origine di lavoro X/Y. **`ORIGIN/OK`** ritorna all'origine di lavoro esistente; non imposta l'origine. Vedere il [manuale OEM RichAuto A11, sezioni 2.3 e 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Appoggiare il disco in piano sulla superficie del pannello sotto l'utensile (collegare la pinza di massa se richiesta) e premere **`ON/OFF + MENU`** per azzerare automaticamente Z (oppure toccare usando un foglio di carta come spessimetro e azzerare Z manualmente).
- **Usare un file `.mmg` per ogni utensile con le impostazioni predefinite del post.** Sopprimere in CamCraft le lavorazioni dell'altro utensile, selezionare il post RichAuto DSP A11 e generare un file **single-tool** per ogni fresa: `DRILL1.MMG` per `DR-0600`, poi `MILL1.MMG` per `EM-0600-4FL`. Controllare il programma e le impostazioni della pulsantiera per verificare l'origine di lavoro e la distanza di sicurezza previste prima di un **taglio a vuoto** sopra il pezzo da lavorare. Le condizioni per un cambio manuale all'interno di un unico programma sono indicate sopra.

## Elenco delle schermate

È disponibile l'acquisizione headless dell'interfaccia utente. Le seguenti immagini della guida devono ancora essere acquisite e controllate:

- Riquadro del grezzo (`200 × 160 × 12 mm`), modello della staffa e origine `G54` anteriore sinistra
- Rampa elicoidale di `2D Pocket1` e passate waterline concentriche all'interno dell'incavo centrale
- Traiettoria perimetrale di `2D Contour1` che mostra i quattro ponticelli di tenuta di `8 mm` nell'ultima passata
- Vista `Simulate` + `Deviate` dell'asportazione di materiale della staffa finita con ponticelli

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
