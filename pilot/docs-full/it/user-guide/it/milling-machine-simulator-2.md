> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Prove in Milling Machine Simulator 2

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Il gioco Milling Machine Simulator 2 ha una "Five-axis CNC mill" (fresatrice CNC a cinque assi): una fresatrice orizzontale con la configurazione di una Grob G550. CamCraft ha un file macchina apposito ed elabora i suoi programmi con il post Fanuc. Questa guida spiega come elaborare un programma con il post, come eseguirlo nel gioco la prima volta e che cosa controllare. Il lavoro è la issue #7522. Segnalare lì ciò che si osserva.

CamCraft non è ancora stato provato con il gioco. Considerare ogni programma non collaudato finché non si è eseguito il kit di taglio a vuoto descritto più avanti.

## La macchina

- **File macchina:** `Horizontal 5-axis A/B (G550-style, MMS2)` nella libreria macchine (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Assi:** il mandrino è orizzontale, lungo Z. X è orizzontale, Y è rivolto verso l'alto. La tavola è montata su un braccio oscillante (A, attorno a X, da -45 a +225 deg). La tavola rotativa (B) è portata dal braccio e ruota senza fine corsa.
- **In A0 B0 la tavola è rivolta verso l'alto.** B ruota allora attorno alla verticale (Y). In A90 la faccia della tavola è rivolta verso il mandrino.
- **Corse:** X 510, Y 825, Z 1350 mm (i numeri mostrati dal gioco).
- **Controllo numerico:** codice G in stile Fanuc con controllo del punto centrale utensile a 5 assi (`G43.4`). Il programma indica la posizione della punta dell'utensile rispetto all'origine pezzo, e il controllo numerico ruota A e B e muove X, Y e Z in modo che la punta rimanga sulla traiettoria. Il gioco imposta l'origine pezzo in A0 B0.

I valori non noti sono contrassegnati come EXAMPLE nel file macchina, oppure non sono indicati (vedere "Open questions" (Domande aperte)).

## Preparare il lavoro in CamCraft

1. **Macchina:** selezionare `Horizontal 5-axis A/B (G550-style, MMS2)` per il piazzamento. Il suo post è `Fanuc`.
2. **Opzione del post:** nelle opzioni del post Fanuc (gruppo "Behavior" (Comportamento)), impostare **Tool offset words** su **Mounted tool**. Il gioco prende la lunghezza e il raggio dell'utensile presente nel mandrino, quindi il post scrive `G43`, `G43.4` e `G41`/`G42` senza alcuna parola `H` e senza alcuna parola `D`. Con questa opzione il post rifiuta la compensazione usura: il gioco applica l'intero raggio dell'utensile. Dalla riga di comando: `--option toolOffsetWords=mounted`.
3. **Origine pezzo (WCS):** X, Y e Z del programma devono essere quelli del gioco in A0 B0. Ruotare il sistema di coordinate pezzo del piazzamento in modo che:
   - X del sistema di coordinate pezzo segua la X della macchina (da sinistra a destra quando si è di fronte alla tavola);
   - Y del sistema di coordinate pezzo punti verso l'alto, uscendo dalla faccia della tavola (per un pezzo modellato con Z verso l'alto, Y del sistema di coordinate pezzo è il +Z del modello);
   - Z del sistema di coordinate pezzo punti dal pezzo verso il mandrino (orizzontale).

   Prima di eseguire il post, controllare la terna del sistema di coordinate pezzo nell'area di visualizzazione. La faccia superiore di un pezzo si raggiunge quindi in A90. Una lavorazione a 3 assi in A0 B0 esegue il taglio sulla faccia del pezzo rivolta verso il mandrino.
4. **Origine:** quando è possibile, posizionare l'origine del sistema di coordinate pezzo sull'asse B (il centro della tavola rotativa), per esempio al centro della faccia superiore del grezzo. La verifica dell'indexaggio propria di CamCraft presuppone che le linee degli assi A e B passino per l'origine. L'output `G43.4` non dipende da questo: il gioco mantiene la punta rispetto all'origine pezzo impostata dall'utente.

## Post

Eseguire il post come di consueto e salvare il programma come file `.nc`. Il programma:

- inizia con `%` e un numero `O`, e scrive `G21` (mm);
- attiva `G43.4` prima del primo movimento inclinato e scrive A e B nei blocchi `G00`/`G01`; l'avanzamento è in mm/min (`G94`);
- scrive gli angoli A e B della macchina (A positivo ruota la faccia della tavola verso il mandrino, vedere "Open questions" (Domande aperte));
- lascia che B superi 360 deg: B prende la via più breve dall'ultimo angolo, quindi una passata attraverso B 180 prosegue fino a 190, senza tornare a -170;
- tra una lavorazione e l'altra, solleva Z con `G91 G28 Z0` e riporta A e B al punto zero. Se in quel momento B si trova a 270 o 360, ruota all'indietro di altrettanto con Z sollevato.

CamCraft rifiuta di eseguire il post nei casi seguenti, indicando nel messaggio l'elemento in causa:

- un A al di fuori di -45..225 deg;
- un taglio che farebbe ruotare A o B molto più di quanto cambi il suo asse utensile. Succede vicino ad A90, dove B non ha significato: se una traiettoria passa sopra la linea centrale della tavola con l'utensile allineato ad essa, B deve ruotare di mezzo giro in quel punto. Dividere la traiettoria o inclinare l'utensile allontanandolo dalla verticale;
- un ciclo fisso inclinato (`G81`-`G89` con `G43.4` attivo).

## Caricare il programma nel gioco

Copiare il file `.nc` nella cartella da cui il gioco legge i programmi e aprirlo sulla fresatrice a cinque assi. Il gioco mostra i blocchi sul suo schermo.

## Il primo test sicuro: il kit per il taglio a vuoto

Usare prima i programmi in `docs/tester-kits/horizontal-ab-5axis-mms2/`. Mantengono la punta ad almeno 10 mm da un cubo di 100 mm e non eseguono mai un taglio. Leggere il README di quella cartella per sapere che cosa fa ogni programma.

1. Mettere sulla tavola un cubo di 100 mm, centrato sull'asse B. Usare un utensile con diametro massimo di 10 mm e lunghezza massima di 80 mm.
2. In A0 B0, impostare G54 al centro della faccia superiore del cubo. **Per la prima esecuzione, impostare la Y di G54 100 mm più in alto della faccia.** In questo modo tutto si svolge 100 mm sopra il cubo.
3. Eseguire `indexed_faces.nc` in **single block** con un **low feed and rapid override** (riduzione dell'avanzamento e del rapido), se il gioco li prevede. Osservare ogni blocco prima di avviare il successivo.
4. Quando la prima esecuzione va bene, riportare la Y di G54 sulla faccia ed eseguire di nuovo il programma. Poi eseguire `tcp_cone.nc` allo stesso modo.

## Che cosa controllare

- **Il programma si carica.** Segnalateci se il gioco rifiuta `%`, la riga `O0001`, `G43 Z200.` senza `H` o qualsiasi altro blocco. Indicate la riga.
- **Verso +A.** Al primo blocco `A90.`, la faccia della tavola deve ruotare verso il mandrino. Se ruota allontanandosi, fermarsi: il segno di A nel file macchina è sbagliato per il gioco.
- **Verso +B.** In `indexed_faces.nc`, il blocco `B90.` porta verso il mandrino la faccia del cubo che era a +X (in A0 B0). Se arriva la faccia -X, il segno di B è sbagliato.
- **Controllo del punto centrale utensile.** In `tcp_cone.nc`, la punta deve rimanere in un unico punto mentre A e B ruotano. In `indexed_faces.nc`, i quattro quadrati al di sopra della faccia superiore (B0, B90, B180, B-90) devono trovarsi nella stessa posizione rispetto al cubo.
- **B prosegue.** B sale fino a 270 sui lati e fino a 360 nel cono. Non deve tornare indietro a 180.
- **Nessuna collisione.** CamCraft ha verificato il corpo dell'utensile solo rispetto al cubo. Non conosce la forma del braccio oscillante, della tavola o del corpo esterno del mandrino. Osservarli quando A si inclina verso -45 e verso 90.

## Che cosa CamCraft non controlla qui

- `camcraft-sim` non è in grado di leggere programmi con parole A e B, quindi la simulazione del grezzo non viene eseguita su di essi. I test del kit per i tester verificano il corpo dell'utensile rispetto al cubo con un proprio modello.
- La verifica macchina di CamCraft valuta la corsa di A, il ramo di configurazione del giunto di ogni movimento e X, Y e Z così come li indica il programma (la posizione della punta rispetto all'origine pezzo). Non valuta le posizioni delle slitte con `G43.4` attivo: il gioco converte la posizione della punta in posizioni delle slitte, e CamCraft non sa dove si trovano i centri degli assi rotativi. Un programma che supera la verifica può comunque raggiungere un limite di una slitta nel gioco.

## Domande aperte

Rispondete in #7522. Ogni risposta modifica il file macchina, e alcune modificano il programma.

1. Dove si trova la linea dell'asse A rispetto al punto zero macchina, e dove si trova il centro della tavola B? A che altezza è il piano della tavola sopra il centro di B?
2. In quale verso ruota la tavola per +A e per +B?
3. Quali sono le velocità in rapido e l'avanzamento massimo di X, Y, Z (mm/min) e di A e B (deg/min)?
4. Dove avviene il cambio utensile? Dove si trova Z0 macchina: è la posizione di ritiro, lontano dalla tavola?
5. Il gioco rifiuta o ignora una parola `H` con `G43`/`G43.4` e una parola `D` con `G41`/`G42`?
6. La visualizzazione di B riparte da capo a 360 deg, oppure mantiene un valore su più giri (per esempio 720)?
7. Qual è la velocità di rotazione del mandrino massima, e quanti posti utensile ci sono?
8. Il gioco accetta `%` e la riga con il numero `O` all'inizio del programma?

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
