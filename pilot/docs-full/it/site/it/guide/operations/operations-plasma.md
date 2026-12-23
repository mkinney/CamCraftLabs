+++
title = "Taglio plasma"
description = "La lavorazione Plasma Profile: solco di taglio, direzione di taglio, avvicinamenti e allontanamenti, fori piccoli, il tavolo plasma e il post processor necessari e i rifiuti che è più probabile incontrare."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per **Plasma Profile** e **Center Punch** nel gruppo **Plasma** della barra multifunzione delle [lavorazioni](@/guide/operations/_index.md). Per le schede e per ciò che viene selezionato con un clic, vedere quella pagina; per il significato generale di un rifiuto, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

Le lunghezze sono in mm (pollici in un documento in pollici), gli avanzamenti in mm/min (in/min).

Il blu mostra la corsa della lavorazione; l'arancione tratteggiato mostra l'avvicinamento e il ritiro; il grigio mostra il pezzo. Questi schemi non sono traiettorie NC generate e non sono in scala.

## La macchina, l'utensile e il post processor

**Un tavolo plasma.** Plasma Profile richiede un piazzamento la cui macchina sia un tavolo plasma, come il **Tormach 1300PL** integrato; una fresatrice, un tornio o una macchina di tornitura-fresatura (utensili motorizzati) vengono rifiutati ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Un tavolo plasma, a sua volta, non accetta altri tipi di lavorazione ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Una torcia.** L'utensile è una torcia plasma e il suo diametro è la larghezza del solco di taglio. Qualsiasi altro utensile viene rifiutato ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); una torcia non indica un numero di giri ("a plasma torch turns no spindle - its rpm must be 0 ...").

**Un post processor plasma.** Il post processor **Tormach PathPilot Plasma** serve i tavoli plasma, e solo quelli. La verifica della macchina controlla la corsa X/Y e l'avanzamento rispetto al tavolo e rifiuta una parola del mandrino, un movimento inclinato o ruotato, o un numero di utensili superiore a quello che il tavolo porta. Z è il sollevatore della torcia: il controllo numerico imposta le altezze di sfondamento e di taglio, quindi la profondità di taglio e la corsa Z non vengono verificate, e la simulazione 3D del grezzo non viene eseguita per una torcia. Il taglio passante viene invece verificato dalle regole del plasma al momento dell'accesso al post processor (vedere sotto).

## Plasma Profile

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vista dall'alto della corsa della torcia da un punto di sfondamento lungo l'avvicinamento e il profilo esterno della lamiera grossa.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile accetta un punto iniziale e un punto di uscita. Lo sfondamento si trova all'inizio dell'avvicinamento che termina sul punto iniziale. L'allontanamento e lo spegnimento della torcia avvengono nel punto di uscita. Una selezione per la quale non è possibile rispettare una regola del plasma viene rifiutata con un messaggio che la nomina.

<a id="stored-torch-recipes"></a>

### Ricette memorizzate per la torcia

Una torcia plasma può memorizzare ricette di dati di taglio per materiale e spessore esatto della lamiera grossa. Ogni ricetta indica il proprio avanzamento di taglio e il proprio solco di taglio. Può inoltre contenere le altezze di taglio, di sfondamento e di trasferimento, il ritardo di sfondamento, la percentuale e il tempo di sosta del puddle jump (salto del bagno di fusione), l'amperaggio, la tensione d'arco, la capacità di sfondamento e un indicatore di partenza dal bordo. I valori facoltativi lasciati vuoti indicano che vale la tabella propria del controllo numerico; nessun valore di tabella di taglio viene fornito o dedotto.

Le ricette si inseriscono tramite un progetto, una libreria utensili o una definizione di utensile via MCP. L'editor degli utensili le conserva, ma non ha ancora un editor delle ricette. **Le ricette memorizzate non impostano ancora i parametri della lavorazione, i percorsi dell'utensile né l'output del post-processor.** Continuate a impostare esplicitamente la lavorazione o la tabella del controller.

Una ricetta errata viene rifiutata con un messaggio che indica il nome dell'utensile. Spessore, solco di taglio e avanzamento devono essere positivi. Le voci duplicate con lo stesso materiale e lo stesso spessore vengono rifiutate. Una lamiera grossa più spessa della capacità di sfondamento dichiarata richiede una partenza dal bordo. Il solo materiale non seleziona mai una ricetta per spessore, e non viene usato lo spessore più vicino.

### Impostazioni della lavorazione

**Scopo:** ritagliare pezzi da lamiera grossa piana: un taglio passante per ogni contorno, con il solco di taglio spostato sul lato di sfrido, avvicinamenti e allontanamenti ad arco, i fori prima del profilo esterno che libera il pezzo e un taglio più lento, con sfondamento al centro, per i fori piccoli.

**Selezioni:** i contorni chiusi e i tratti aperti da tagliare, nella scheda Geometry. Senza selezioni la lavorazione taglia la silhouette passante del modello. Un contorno chiuso viene tagliato con il solco di taglio sul lato dello sfrido; il taglio di un tratto aperto avviene sulla sua linea centrale, senza un lato per il solco di taglio e senza avvicinamenti né allontanamenti.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Larghezza del solco di taglio | Torcia: il diametro della torcia |
| Geometria | Compensazione | Nel computer (traiettoria spostata); oppure nel controllo numerico (G41/G42) |
| Geometria | Direzione | Esterni CW, fori CCW; oppure Reversed: esterni CCW, fori CW |
| Altezze | Distanza di sicurezza (torcia spenta) | 25 sopra la faccia superiore del grezzo |
| Altezze | Faccia superiore della lamiera grossa / Faccia inferiore della lamiera grossa | sommità del modello / base del modello |
| Altezze | Altezza di sfondamento / Altezza di taglio | Controller (vuoto) |
| Passate | Foro piccolo al di sotto di | 32 |
| Passate | Avanzamento per fori piccoli | 65 % |
| Passate | Overburn | 0 |
| Passate | Trattieni con ponticelli | disattivato |
| Avvicinamento / Allontanamento | Lunghezza di avvicinamento / Lunghezza di allontanamento | 5 / 3 |
| Avanzamenti | Avanzamento di taglio / Ritardo di sfondamento | AutoFS (vuoto: la tabella dei materiali del controller) |

**Solco di taglio.** La traiettoria è quella del centro della torcia: ogni movimento a torcia accesa resta a una distanza dal pezzo pari a metà del solco di taglio, sul lato di sfrido. **In control** fa uscire dal post-processor il profilo del pezzo con G41/G42 e lascia che sia il controllo numerico a compensarlo; richiede avvicinamenti e allontanamenti rettilinei lunghi almeno quanto il raggio del solco di taglio.

**Direzione.** Per impostazione predefinita i contorni esterni vengono percorsi in senso orario e i fori in senso antiorario, in modo che il bordo a squadra prodotto dall'arco cada sul pezzo e il bordo inclinato sullo sfrido. **Reversed** inverte entrambi i sensi, e la traiettoria lo segnala.

**Avvicinamenti e allontanamenti.** Archi sul lato dello sfrido. Un avvicinamento o allontanamento che non ha spazio accanto al pezzo viene accorciato, e la traiettoria lo segnala ("lead-in shortened to ... mm - the stated ... mm found no room beside the part" (avvicinamento accorciato: la lunghezza dichiarata non ha trovato spazio accanto al pezzo)). Lo spazio viene verificato lungo tutto l'avvicinamento o allontanamento, corda per corda, così un pezzo vicino sottile che si trovi tra due suoi punti non viene mai attraversato: l'avvicinamento o allontanamento viene accorciato oppure, se nessuna lunghezza ci sta, rifiutato con un messaggio che lo nomina. La stessa verifica vale per gli avvicinamenti e allontanamenti di waterjet e laser, per l'avvicinamento dei fori piccoli e per la linea di sfondamento.

**Fori piccoli.** Un foro di larghezza inferiore a **Small hole below**, o inferiore a 1.5x lo spessore della lamiera grossa, ha l'avvicinamento che parte vicino al suo centro, non ha allontanamento (è invece l'**Overburn** a proseguire oltre il punto iniziale) e il suo taglio avviene a **Small hole feed** dell'avanzamento di taglio.

**Ponticelli.** **Hold with tabs** lascia interruzioni non tagliate di larghezza **Tab width** che trattengono un pezzo nella lamiera grossa, così che non possa inclinarsi e urtare la torcia. **Automatic tabs** dispone un dato numero di ponticelli, o un ponticello a ogni intervallo di spaziatura, in modo uniforme lungo ogni contorno esterno, lontano dagli spigoli vivi. Con una spaziatura, nessun taglio tra due ponticelli è più lungo della spaziatura: se un ponticello deve essere spostato da uno spigolo, CamCraft ne aggiunge un altro. Una posizione di ponticello si applica al contorno più vicino ai suoi X, Y. Un'impostazione specifica per contorno assegna al contorno più vicino al suo punto ponticelli automatici propri, oppure nessuno. Un contorno con ponticelli viene tagliato a tratti: la torcia si spegne a ogni ponticello e viene riaccesa dopo di esso, con avvicinamenti e allontanamenti rettilinei. Un ponticello su un foro piccolo, o su un contorno con un punto iniziale o un punto di estrazione, viene rifiutato con un messaggio che lo nomina. Ogni tratto assume le lunghezze di avvicinamento e allontanamento del proprio contorno, inclusa l'eventuale impostazione specifica; uno stile di avvicinamento o allontanamento che passerebbe sopra il ponticello viene disposto perpendicolarmente al taglio. Con la partenza dal bordo, ogni tratto parte autonomamente dall'esterno del bordo della lamiera grossa, e un tratto che nessuna traiettoria rettilinea dal bordo della lamiera grossa raggiunge viene rifiutato con un messaggio che lo nomina.

**Soppressione di un singolo ponticello automatico.** Le righe dei ponticelli nella scheda Passes mostrano **Suppress an automatic tab** finché un contorno ha ponticelli automatici. Assegnategli un punto: il ponticello automatico il cui centro dell'interruzione è più vicino a quel punto, entro la larghezza del ponticello più il raggio del solco di taglio, viene omesso, e gli altri ponticelli restano al loro posto. **Remove suppressed tab** elimina di nuovo il punto. Un punto che non individua alcun ponticello automatico, due punti che individuano lo stesso ponticello, un punto con valori non finiti e una soppressione in una lavorazione senza ponticelli automatici vengono rifiutati con un messaggio che li nomina. In MCP, `edit_operation` imposta l'elenco con `{"tabs": {"suppress": [[x, y]]}}` e lo svuota con un elenco vuoto.

**Spostamento dei ponticelli automatici.** **Automatic tabs start offset** (scheda Passes, visibile finché un contorno ha ponticelli automatici) sposta di questa distanza il primo ponticello automatico di ogni contorno lungo il suo taglio, in senso antiorario, a partire dal centro del lato più lungo del contorno. Gli altri ponticelli seguono con lo stesso passo, e il loro numero non cambia. Lo spostamento prosegue ciclicamente lungo il contorno, e ogni ponticello continua a essere spostato da uno spigolo vivo o da un ponticello manuale come prima. 0 (il valore predefinito) dispone i ponticelli dove sono sempre stati. Un valore che non è un numero, un valore negativo, un valore superiore a 100000 mm e uno spostamento senza ponticelli automatici vengono rifiutati con un messaggio che li nomina. In MCP, `edit_operation` lo imposta con `{"tabs": {"start_offset": 10}}`.

**Occhielli sugli spigoli e sovrataglio.** Ogni spigolo esterno in cui il taglio svolta di un angolo pari o superiore a quello dichiarato può ricevere un occhiello nello sfrido, a triangolo o ad arco: il taglio prosegue diritto oltre lo spigolo, gira nello sfrido e torna sul lato successivo, così che la torcia non rallenti e non resti in attesa sul pezzo in corrispondenza dello spigolo. Il **sovrataglio** prosegue il taglio di ogni contorno chiuso oltre il suo punto iniziale; l'allontanamento parte dalla fine del sovrataglio. Entrambi si impostano tramite MCP (`corner_loops` con `min_angle`, `size` e `shape`, e `overcut` in mm); la scheda Passes non li mostra. Ogni occhiello viene verificato rispetto al pezzo e a quelli vicini, ingranditi del raggio del solco di taglio. Un occhiello che non ha spazio viene ridotto (quattro tentativi in tutto, il primo con la dimensione dichiarata), e le note della traiettoria lo segnalano; se nessun tentativo trova spazio, la lavorazione viene rifiutata con un messaggio che la nomina. La nota della traiettoria indica la massima estensione degli occhielli disposti: confrontatela con il bordo della lamiera grossa e con le bride. Entrambi vengono rifiutati con la compensazione **In control**. Un contorno con ponticelli non riceve né occhielli né sovrataglio, e un foro piccolo non riceve occhielli (un foro piccolo mantiene l'**Overburn**). Un punto di estrazione plasma deve trovarsi alla fine del sovrataglio o oltre.

**Regole della traiettoria e punti di azione.** Le righe nelle schede Passes e Lead in / Lead out mostrano e permettono di modificare le regole che variano l'avanzamento lungo il taglio. Ogni regola è una riga con interruttore; le sue righe compaiono solo quando è attiva, e un fattore di avanzamento è mostrato come percentuale dell'avanzamento di taglio.

- **Lock THC on small holes** blocca il controllo dell'altezza della torcia sui fori piccoli.
- **Corner rule:** uno spigolo con angolo inferiore a **Corner under angle** viene tagliato con avanzamento di taglio **Corner feed**, da **Corner before** prima dello spigolo fino a **Corner after** dopo di esso, con un blocco opzionale **Corner THC lock**. **Corner dwell** (disattivato per impostazione predefinita) ferma la torcia accesa in ciascuno di questi spigoli per il tempo di sosta **Corner dwell time**, da 0.001 a 60 s. Il post-processor plasma Tormach PathPilot scrive lì `G4 P<seconds>`; un post-processor che non può scrivere un tempo di sosta lo rifiuta con un messaggio che lo nomina. Il tempo di sosta sullo spigolo non si combina con gli occhielli sugli spigoli.
- **Cut end rule:** l'ultimo tratto di un taglio, lungo **Cut end distance**, viene eseguito con avanzamento **Cut end feed**, con un blocco opzionale.
- **Lead-in rule** (scheda Lead in / Lead out): l'avvicinamento viene eseguito a **Lead-in feed**, con un blocco opzionale.
- **Action points:** **Add action point** assegna un punto (X, Y), una lunghezza, un fattore di avanzamento, un blocco THC e un nome di segnale opzionale (A-Z, 0-9, `_`). Il punto agisce sul tratto del taglio più vicino alla sua posizione, per la sua lunghezza. Si conservano al massimo 256 punti; **Remove action point** ne elimina uno.

Le regole richiedono la compensazione del solco di taglio calcolata dal computer, non G41/G42. Apply le conferma come un'unica modifica annullabile.

**Altezze e avanzamenti.** Un solo taglio passante dalla faccia superiore della lamiera grossa; non ci sono passi in profondità. Le altezze, l'avanzamento e il ritardo di sfondamento lasciati vuoti sono demandati al controller (AutoFS); un valore dichiarato deve essere positivo ("a stated feed must be positive - leave it blank for the controller's" (un avanzamento dichiarato deve essere positivo: lasciatelo vuoto per usare quello del controller)).

**Le leggi del plasma.** La generazione rifiuta qualsiasi movimento a torcia accesa il cui solco di taglio raggiungerebbe il pezzo, e qualsiasi bordo che il solco di taglio non può mai raggiungere. Al controllo finale prima della post-elaborazione, l'ordine di taglio e l'incrocio dei tagli causano il rifiuto; un incrocio di solchi di taglio e un ribaltamento del pezzo generano un avviso, indicato sulla riga:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (contorno C...: il movimento porterebbe il solco di taglio dentro il pezzo vicino a X... Y... - rifiutato);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (contorno C...: la torcia non arriva mai a meno di un solco di taglio dal bordo del pezzo vicino a X... Y... - una scanalatura, una tacca o una sede per chiavetta più stretta del solco di taglio viene scavalcata dalla compensazione, senza taglio; allargatela oltre il solco di taglio o usate un solco di taglio più stretto);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (ordine di taglio: il contorno C... viene tagliato dopo il contorno C..., che lo racchiude - un foro dopo il suo profilo esterno (o un'isola dopo il suo foro) taglia un pezzo già liberato);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (incrocio di tagli: il taglio di un contorno incrocia quello di un altro contorno; il solco di taglio attraversa un pezzo già tagliato);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (incrocio di solchi: un contorno arriva entro la larghezza di un solco di taglio dal taglio di un altro contorno; il controllo dell'altezza della torcia può farla scendere nel solco di taglio aperto).

I due avvisi non bloccano il post. Verify elenca ciascuno di essi come una segnalazione di tipo `plasma_kerf_crossing` o `plasma_tip_up`, con `blocks_post: false`. Lo stesso testo si trova negli avvisi della lavorazione. Li legga prima di eseguire il post: un risultato di verifica senza errori non significa che non ci siano avvisi plasma.

**Rifiuti comuni:** "plasma profile: no contour to cut" (profilo plasma: nessun contorno da tagliare); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (il contorno selezionato si autointerseca: una traiettoria di taglio non può attraversare il proprio solco di taglio); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (il contorno selezionato non ha area, perché è un anello di lunghezza nulla o collineare: non c'è nulla attorno a cui tagliare); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (la compensazione nel controllo numerico richiede un avvicinamento rettilineo lungo almeno quanto il raggio del solco di taglio: il controllo numerico costruisce l'offset su di esso); "the clearance plane (...) must stand above the cut plane (...)" (il piano alla distanza di sicurezza deve stare sopra il piano di taglio); "plasma profile: the plate's bottom (...) stands above its top (...)" (profilo plasma: la faccia inferiore della lamiera grossa sta sopra quella superiore).

## Center Punch

<!-- catalog:examples:start -->
**Casi di esempio**

Ancora nessun caso nel catalogo.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vista dall'alto della testa al centro di ogni cerchio piccolo, con un segno in ogni centro e nessun segno nel cerchio grande.](../../../operation-paths.svg#CenterPunch)

Center Punch marca il centro di ogni foro troppo piccolo per uno sfondamento pulito. Una punta da trapano segue poi il segno. La lavorazione non esegue alcun taglio.

- **Geometry.** Selezioni i cerchi, oppure usi il modello: ogni cerchio chiuso del contorno del modello è un candidato. **Minimum diameter** e **Maximum diameter** definiscono una fascia. Un cerchio con un diametro compreso nella fascia riceve un segno al centro. Gli altri cerchi e gli altri contorni non ricevono alcun segno. Se nessun cerchio rientra nella fascia, la lavorazione viene rifiutata con un messaggio che ne indica il nome.
- **Dwell.** Il tempo di sosta di ogni segno, da 0.001 s a 60 s.
- **Mark with.** **Torch** accende la torcia per il tempo di sosta: il post scrive `M200`, `M209 P<dwell>`, `G15`, `G16` e `M205`, senza alcun movimento di taglio. **Marking head** usa la seconda testa della macchina. Il file macchina dichiara tale testa (vedere [Macchine](../../check-and-post/machines/)). Il post invia la torcia alla posizione del segno meno l'offset della testa, e scrive il codice di accensione della testa, `G4 P<dwell>` e il suo codice di spegnimento. La torcia non si accende.

Metta Center Punch prima dei tagli del suo piazzamento. Il programma viene generato dal post nell'ordine dell'albero. Un Center Punch che si trova dopo un Plasma Profile viene rifiutato, con un messaggio che ne indica il nome, al controllo del post: il taglio ha liberato il pezzo, quindi una marcatura successiva non è sicura.

Il controllo macchina valuta dove va la torcia per ogni segno, con l'offset della testa applicato. Un segno che porta la torcia fuori dalla corsa X o Y viene rifiutato con un messaggio che lo nomina. Anche una testa di marcatura che il file macchina non dichiara viene rifiutata con un messaggio che la nomina.

I piazzamenti waterjet e laser non hanno ancora questa lavorazione.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
