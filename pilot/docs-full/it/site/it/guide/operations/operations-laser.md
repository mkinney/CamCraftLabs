+++
title = "Taglio laser"
description = "La lavorazione Laser Profile: solco di taglio, direzione di taglio, avvicinamenti e allontanamenti, ponticelli, potenza, la macchina di taglio laser necessaria e i rifiuti che è più probabile incontrare."
weight = 8
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per **Profilo laser**, l'unico tipo di lavorazione del gruppo **Laser** nella barra multifunzione delle [lavorazioni](@/guide/operations/_index.md). Per le schede e per ciò che viene selezionato con un clic, vedere quella pagina; per il significato generale di un rifiuto, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

Le lunghezze sono in mm (pollici in un documento in pollici), gli avanzamenti in mm/min (in/min), i tempi in secondi, la potenza in percentuale del massimo della sorgente laser.

Il blu mostra la corsa della lavorazione; il grigio mostra il pezzo da lavorare. Lo schema non è una traiettoria NC generata e non è in scala.

## La macchina, l'utensile e il post processor

**Una macchina di taglio laser.** Laser Profile richiede un piazzamento la cui macchina sia una macchina di taglio laser (tipo di macchina `laser`, vedere [Macchine](@/guide/check-and-post/machines.md)).

**Una testa laser.** L'utensile è una **Laser head** e il suo diametro è la larghezza del solco di taglio. Il catalogo iniziale contiene `LZ-KERF-020` (solco di taglio di 0.2 mm). Un altro tipo di utensile viene rifiutato ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Il post processor Grbl 1.1 Laser.** Il modello di macchina fornito `Grbl laser cutter (template)` (la modalità macchina **Laser cutting**) indica il post processor `Grbl 1.1 Laser`, ed è l'unico post processor previsto per una macchina di taglio laser. Per ogni taglio scrive un movimento in rapido fino al punto di sfondamento, uno sfondamento a potenza costante (`M3` con un tempo di sosta `G4` pari al tempo di sfondamento, nessuno quando il tempo di sfondamento è 0), poi il taglio a potenza dinamica (`M4`) e `M5` prima del rapido successivo. La parola S è la potenza: la piena potenza è S1000, a meno che non si modifichi l'opzione del post processor `maxPower`. L'intestazione del programma indica di impostare `$32=1` (modalità laser) e `$30` a quel valore sul controllo numerico prima dell'esecuzione.

Il post processor rifiuta, con un messaggio che ne riporta il nome, una sezione senza potenza laser (una traiettoria di fresatura, plasma o a getto d'acqua), una macchina che non sia una macchina di taglio laser, un numero di giri del mandrino, il refrigerante, la compensazione **In control** (G41/G42), un taglio che cambia Z, un ciclo fisso e un taglio fuori dalla corsa dichiarata. Anche un post processor diverso su una macchina di taglio laser viene rifiutato con un messaggio che ne riporta il nome. La simulazione del grezzo non valuta l'asportazione laser.

## Profilo laser

{{ <icon name="op-laser-profile" /> }} ![Vista dall'alto del raggio che taglia prima il foro partendo da uno sfondamento al suo interno, poi il perimetro della piastra da uno sfondamento nello sfrido.](../../../operation-paths.svg#LaserProfile)

**A cosa serve:** ritagliare pezzi da lamiera piana con un raggio laser: un taglio passante per ogni contorno, con il solco di taglio spostato verso il lato dello sfrido, avvicinamenti che iniziano nello sfrido e i fori tagliati prima del perimetro che libera il pezzo. Il taglio segue le stesse regole del [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Selezioni:** i contorni chiusi e i tratti aperti da tagliare, nella scheda Geometry. Senza selezioni taglia la silhouette passante del modello. Anche un intero profilo DXF posizionato può essere usato come geometria sorgente: ogni catena dello schizzo viene letta secondo il suo posizionamento, il solco di taglio sta sul lato dello sfrido (all'esterno del perimetro, all'interno di un foro) e i fori vengono tagliati per primi. Un anello non valido viene rifiutato con un messaggio che lo nomina. Le catene selezionate di un profilo DXF vengono ancora rifiutate con un messaggio che le nomina.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Larghezza del solco di taglio | Testa laser: il diametro della testa laser |
| Geometria | Compensazione | Nel computer (traiettoria spostata); oppure nel controllo numerico (G41/G42) |
| Geometria | Direzione | Esterni CW, fori CCW; oppure Reversed: esterni CCW, fori CW |
| Geometria | Lato dei tratti aperti | Sulla linea centrale |
| Geometria | Invia gli archi come segmenti | disattivato (tolleranza dei segmenti 0.01 quando è attivato) |
| Altezze | Altezza di sicurezza (raggio spento) / Faccia superiore della lamiera / Faccia inferiore della lamiera | dal piazzamento |
| Passate | Trattieni con ponticelli | disattivato |
| Avvicinamento / Allontanamento | Forma di avvicinamento e allontanamento | Arco |
| Avvicinamento / Allontanamento | Lunghezza di avvicinamento / Lunghezza di allontanamento | 2 / 1 |
| Avanzamenti | Avanzamento di taglio | 600 |
| Avanzamenti | Potenza | 50 % |
| Avanzamenti | Tempo di sfondamento | 0.5 |

**Solco di taglio.** La traiettoria è il centro del raggio: ogni movimento di taglio resta a mezzo solco di taglio di distanza dal pezzo, sul lato dello sfrido. Viene eseguito un solo taglio passante alla quota della faccia superiore della lamiera; non ci sono passate in profondità.

**Ponticelli.** **Hold with tabs** lascia interruzioni non tagliate di **Tab width** che trattengono un pezzo nella lamiera. **Automatic tabs** dispone un numero di ponticelli, o un ponticello a ogni intervallo, in modo uniforme attorno a ogni contorno esterno, lontano dagli spigoli vivi. Con un intervallo, nessun taglio tra due ponticelli è più lungo dell'intervallo: se un ponticello deve essere spostato da uno spigolo, CamCraft ne aggiunge uno in più. Una posizione di ponticello vale per il contorno più vicino ai suoi X, Y. Un'impostazione specifica per contorno assegna al contorno più vicino al suo punto ponticelli automatici propri, oppure nessuno. **Suppress an automatic tab** (scheda Passes) esclude il ponticello automatico più vicino a un punto indicato, entro la larghezza del ponticello più il raggio del solco di taglio; gli altri ponticelli mantengono la loro posizione. Un punto che non individua alcun ponticello automatico, o due punti che individuano lo stesso, vengono rifiutati con un messaggio che li nomina. Il comando MCP `edit_operation` imposta l'elenco con `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (scheda Passes) sposta il primo ponticello automatico di ogni contorno di questa distanza lungo il suo taglio a partire dal punto medio del bordo più lungo; gli altri seguono, il numero resta invariato e lo spostamento prosegue ciclicamente attorno al contorno. 0 (il valore predefinito) dispone i ponticelli dove sono sempre stati. Il comando MCP `edit_operation` lo imposta con `{"tabs": {"start_offset": 10}}`.

**Anelli agli spigoli e sovrataglio.** Come in [Plasma Profile](@/guide/operations/operations-plasma.md), uno spigolo esterno che devia il taglio di un angolo pari o superiore a quello indicato può ricevere nello sfrido un anello triangolare o ad arco, e il **sovrataglio** prolunga il taglio di ogni contorno chiuso oltre il suo punto iniziale. Si impostano tramite MCP (`corner_loops` e `overcut`), vengono rifiutati con la compensazione **In control** e sono verificati rispetto al pezzo e ai pezzi vicini tenendo conto del solco di taglio. Un anello per cui non c'è spazio viene accorciato, oppure rifiutato con un messaggio che lo nomina.

**Potenza.** La potenza è una percentuale del massimo della sorgente: maggiore di 0 e al massimo 100. La pagina segnala una potenza fuori da questo intervallo e il comando la rifiuta.

**Avanzamenti.** Indicare la potenza e l'avanzamento per il materiale e lo spessore della lamiera in base ai dati di taglio della sorgente. I valori predefiniti sono solo un punto di partenza.

**Rifiuti comuni:** "laser profile: no contour to cut" (nessun contorno da tagliare); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (potenza fuori dall'intervallo ammesso); "laser profile: the kerf width must be a positive number (it is ...)" (la larghezza del solco di taglio deve essere un numero positivo); "laser profile: the sheet's bottom (...) stands above its top (...)" (la faccia inferiore della lamiera è più in alto di quella superiore).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
