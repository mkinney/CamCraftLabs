+++
title = "Taglio a getto d'acqua"
description = "La lavorazione Waterjet Profile: solco di taglio, direzione di taglio, tratti di entrata e di uscita, ponticelli, la macchina waterjet e il post che richiede, e i rifiuti che è più probabile incontrare."
weight = 7
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per **Profilo a getto d'acqua**, l'unico tipo del gruppo **Waterjet** nella barra multifunzione delle [lavorazioni](@/guide/operations/_index.md). Per le schede in sé e per ciò che un clic seleziona, vedere quella pagina; per il significato generale di un rifiuto, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

Le lunghezze sono in mm (pollici in un documento in pollici), gli avanzamenti in mm/min (in/min), i tempi in secondi.

Il blu mostra la corsa della lavorazione; l'arancione tratteggiato mostra l'avvicinamento e il ritiro; il grigio mostra il pezzo. Questi schemi non sono traiettorie NC generate e non sono in scala.

## La macchina, l'utensile e il post processor

**Una macchina waterjet.** Waterjet Profile richiede un piazzamento la cui macchina sia una waterjet (vedere [Macchine](@/guide/check-and-post/machines.md)).

**Un ugello.** L'utensile è un **Waterjet nozzle**, e il suo diametro è la larghezza del solco di taglio. Un altro tipo di utensile viene rifiutato ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (un profilo waterjet monta un ugello waterjet, non un ...: il suo diametro è la larghezza del solco di taglio)).

**Un post waterjet.** Il post generico ISO per il waterjet abrasivo (`waterjet-iso.cps`) serve solo le macchine waterjet. Apre e chiude il getto per ogni contorno, e può inviare gli archi come segmenti rettilinei per un controllo numerico senza G2/G3. Quando un post privo degli hook del getto incontra una sezione waterjet, gli avvisi del post ne riportano il nome ("... does not define onJetOn / onJetOff - use a waterjet post" (... non definisce onJetOn / onJetOff: usare un post waterjet)).

## Profilo a getto d'acqua

{{ <icon name="op-waterjet-profile" /> }} ![Vista dall'alto della corsa del getto da un punto di sfondamento nello sfrido, lungo un tratto di entrata ad arco e attorno al profilo esterno della lamiera.](../../../operation-paths.svg#WaterjetProfile)

**Per:** ritagliare pezzi da lamiera piana: un taglio passante per ogni contorno, con il solco di taglio spostato verso il lato dello sfrido, tratti di entrata che partono nello sfrido e fori tagliati prima del contorno esterno che libera il pezzo.

**Selezioni:** i contorni chiusi e i tratti aperti da tagliare, nella scheda Geometry. Senza selezioni, esegue il taglio della silhouette passante del modello.

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Larghezza del solco di taglio | Nozzle: il diametro dell'ugello |
| Geometria | Compensazione | Nel computer (traiettoria spostata); oppure nel controllo numerico (G41/G42) |
| Geometria | Direzione | Esterni CW, fori CCW; oppure Reversed: esterni CCW, fori CW |
| Geometria | Lato dei tratti aperti | Sulla linea centrale |
| Geometria | Invia gli archi come segmenti | disattivato (tolleranza dei segmenti 0.01 quando è attivato) |
| Altezze | Altezza di sicurezza (getto spento) / Sommità della lamiera / Fondo della lamiera | dal piazzamento |
| Passate | Trattieni con ponticelli | disattivato |
| Avvicinamento / Allontanamento | Forma di avvicinamento e allontanamento | Arco |
| Avvicinamento / Allontanamento | Lunghezza di avvicinamento / Lunghezza di allontanamento | 3 / 2 |
| Avanzamenti | Avanzamento di taglio | 100 |
| Avanzamenti | Tempo di sfondamento / Ritardo dell'abrasivo | 1 / 0 |

**Solco di taglio.** La traiettoria è quella del centro del getto: ogni movimento di taglio si mantiene a metà del solco di taglio dal pezzo, sul lato dello sfrido. Viene eseguito un solo taglio passante alla sommità della lamiera; non ci sono incrementi di profondità.

**Ponticelli.** **Hold with tabs** lascia interruzioni non tagliate di **Tab width** che trattengono un pezzo nella lamiera. **Automatic tabs** dispone un numero di ponticelli, o un ponticello a ogni intervallo, in modo uniforme attorno a ogni contorno esterno, lontano dagli spigoli vivi. Con un intervallo, nessun taglio tra due ponticelli è più lungo dell'intervallo: se un ponticello deve essere spostato da uno spigolo, CamCraft ne aggiunge uno in più. Una posizione di ponticello vale per il contorno più vicino ai suoi X, Y. Un'impostazione specifica per contorno assegna al contorno più vicino al suo punto ponticelli automatici propri, oppure nessuno. **Suppress an automatic tab** (scheda Passes) esclude il ponticello automatico più vicino a un punto indicato, entro la larghezza del ponticello più il raggio del solco di taglio; gli altri ponticelli mantengono la loro posizione. Un punto che non individua alcun ponticello automatico, o due punti che individuano lo stesso, vengono rifiutati con un messaggio che li nomina. Il comando MCP `edit_operation` imposta l'elenco con `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (scheda Passes) sposta il primo ponticello automatico di ogni contorno di questa distanza lungo il suo taglio a partire dal punto medio del bordo più lungo; gli altri seguono, il numero resta invariato e lo spostamento prosegue ciclicamente attorno al contorno. 0 (il valore predefinito) dispone i ponticelli dove sono sempre stati. Il comando MCP `edit_operation` lo imposta con `{"tabs": {"start_offset": 10}}`.

**Anelli agli spigoli e sovrataglio.** Come in [Plasma Profile](@/guide/operations/operations-plasma.md), uno spigolo esterno che devia il taglio di un angolo pari o superiore a quello indicato può ricevere nello sfrido un anello triangolare o ad arco, e il **sovrataglio** prolunga il taglio di ogni contorno chiuso oltre il suo punto iniziale. Si impostano tramite MCP (`corner_loops` e `overcut`), vengono rifiutati con la compensazione **In control** e sono verificati rispetto al pezzo e ai pezzi vicini tenendo conto del solco di taglio. Un anello per cui non c'è spazio viene accorciato, oppure rifiutato con un messaggio che lo nomina.

**Tratti di entrata e di uscita.** Lo sfondamento viene eseguito nello sfrido. Un tratto di entrata o di uscita senza spazio accanto al pezzo viene accorciato, e un foro stretto viene sfondato al centro.

**Avanzamenti.** Indicare i dati di taglio per il materiale e lo spessore della lamiera secondo la ricetta dell'ugello. L'avanzamento e il tempo di sfondamento predefiniti sono solo un punto di partenza sicuro.

**Rifiuti comuni:** "waterjet profile: no contour to cut" (profilo waterjet: nessun contorno da tagliare); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (profilo waterjet: il fondo della lamiera (...) si trova sopra la sua sommità (...)); "the kerf width must be a positive number (it is ...)" (la larghezza del solco di taglio deve essere un numero positivo (è ...)); "the cut feed must be a positive number (it is ...)" (l'avanzamento di taglio deve essere un numero positivo (è ...)).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
