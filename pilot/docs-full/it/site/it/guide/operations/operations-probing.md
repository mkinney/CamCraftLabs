+++
title = "Tastatura"
description = "La lavorazione Probe (sonda): che cosa trova, le sue impostazioni e i valori predefiniti, che cosa scrive nel programma e le protezioni relative allo stilo."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina è il riferimento per **Probe**, nel gruppo **Drilling** della barra multifunzione delle [lavorazioni](@/guide/operations/_index.md). Per le schede stesse e per ciò che un clic seleziona, vedere quella pagina; per il significato generale di un rifiuto, vedere [Leggere un rifiuto](@/guide/reference/refusals.md).

Le lunghezze sono in mm (pollici in un documento in pollici), gli avanzamenti in mm/min (in/min).

Il blu mostra la corsa della lavorazione; l'arancione tratteggiato mostra l'avvicinamento e il ritiro; il grigio mostra il pezzo. Questi schemi non sono traiettorie NC generate e non sono in scala.

## Sonda

<!-- catalog:examples:start -->
**Casi di esempio**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vista di un tastatore che si avvicina a una superficie, misura e arretra.](../../../operation-paths.svg#Probe)

**Scopo:** misurare il pezzo sulla macchina con un tastatore a contatto montato nel mandrino e impostare uno spostamento origine in base a ciò che trova, oppure controllare il pezzo rispetto al modello. Non esegue alcun taglio e non asporta materiale.

**L'utensile.** Un tastatore a contatto; qualsiasi altra cosa viene rifiutata: "a probe operation mounts a touch probe, not a ..." (una lavorazione di tastatura monta un tastatore a contatto, non un altro utensile). Il diametro della sfera dello stilo è il diametro dell'utensile.

**Selezioni.** Un elemento nella scheda Geometry inizializza la lavorazione; la selezione scrive la modalità, le direzioni e il contatto previsto, e un solo annullamento la revoca:

- una faccia piana: una tastata **Face** contro la sua normale verso l'esterno;
- uno spigolo rettilineo: una tastata **Edge** sulla faccia laterale sottostante;
- un angolo: un **Outside corner**, una tastata in X e una tastata in Y;
- una parete o un bordo verticale circolare: un **Bore centre** o **Boss centre**.

Ciò che la sonda non può toccare in modo affidabile viene rifiutato: "the picked face is not planar - a face touch needs a flat face" (la faccia selezionata non è piana: una tastata di faccia richiede una faccia piana); "the picked face looks down - the stylus only descends in Z; probe it from a side" (la faccia selezionata è rivolta verso il basso: lo stilo scende soltanto in Z; la tasti da un lato); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (la faccia selezionata è inclinata rispetto a X, Y e Z: un tastatore tocca lungo un asse); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (la parete selezionata non è verticale, perché è un cono, un raccordo o una parete inclinata: il centro di un foro o di un risalto si trova su una parete circolare verticale).

| Scheda | Impostazione | Predefinito |
|---|---|---|
| Geometria | Trova | Faccia (Spigolo, Angolo esterno, Centro foro, Centro risalto, Risalto rettangolare / nervatura, Tasca rettangolare / scanalatura) |
| Geometria | Tasta verso | -Z (un angolo: direzioni di tastata X e Y, +Y per Y) |
| Geometria | Raggio (foro / risalto) | 10 |
| Geometria | Lunghezza in X / Larghezza in Y (rettangolo) | 0 / 0 (0 salta quell'asse) |
| Geometria | Contatto previsto X / Y / Z | 0, 0, 0 (lo imposta la selezione) |
| Altezze | Distanza di sicurezza (piano di sicurezza) | 25 sopra la faccia superiore del grezzo |
| Passate | Distanza di sicurezza in avvicinamento | 5 |
| Passate | Distanza di tastatura | 1 |
| Passate | Arretramento | 1 |
| Passate | Profondità sotto lo spigolo / Rientro dall'angolo | 3 / 5 |
| Avanzamenti | Avanzamento di ricerca / Avanzamento di misura | 300 / 30 |
| Macchina | Risultato | Imposta G54 (Segnala e ferma, Imposta da G54 a G59) |
| Macchina | Tolleranza | 0.5 |

Ogni tastata è composta da una ricerca rapida, un arretramento e una seconda tastata lenta di misura; un centro è la media delle tastate su pareti opposte. Un **risalto rettangolare** (o una nervatura) viene tastato dall'esterno verso l'interno, con due tastate lungo X e due lungo Y; in una **tasca rettangolare** (o in una scanalatura) si entra al centro e si tasta verso l'esterno. Una dimensione di 0 salta il relativo asse, quindi una nervatura o una scanalatura viene tastata in un solo asse. Un rettangolo fornisce anche l'errore di dimensione su ogni asse tastato: la distanza tra i due scatti meno la distanza nominale (la sfera dello stilo si annulla). Un valore positivo indica un elemento più grande. L'errore di dimensione viene soltanto segnalato; **Tolerance** si applica al centro. La **Probe distance** è un limite di ricerca oltre il contatto previsto, non una destinazione: il tastatore si ferma dove tocca, e va in allarme se entro tale limite non scatta nulla.

**Che cosa scrive.** Il post scrive ogni tastata come un movimento di tastatura (skip), l'arretramento come un movimento incrementale dal punto in cui lo stilo è scattato, e i movimenti tra le tastate come movimenti protetti che si arrestano in caso di contatto imprevisto. Poi il risultato: con **Set G54..G59** la posizione trovata viene scritta nel corrispondente spostamento origine; con **Report and stop** non viene impostato nulla. In entrambi i casi, una posizione trovata che dista dal modello più di **Tolerance** arresta il programma con un messaggio, e una tastata che non trova nulla genera un allarme.

**I valori riportati da un programma Tormach (PathPilot).** Tutti i valori sono nell'unità del programma (pollici in un programma G20, mm in un programma G21). Ogni valore ha una riga `DEBUG` nel display di stato che indica l'unità; il programma non si ferma per questo.

| Parametro | Trova | Valore |
|---|---|---|
| `#190`, `#191` | tutte le modalità | lo scostamento di ogni asse trovato, nell'ordine X, Y, Z: la posizione trovata meno la posizione prevista. Un foro o un risalto fornisce l'errore del centro in X (`#190`) e in Y (`#191`) |
| `#192` | Centro foro, Centro risalto, un rettangolo tastato in X e Y | l'errore di diametro (o di dimensione) in X: il diametro misurato sulle tastate in X meno due volte il **Radius**, oppure per un rettangolo la lunghezza misurata meno **Length in X** |
| `#193` | Centro foro, Centro risalto, un rettangolo tastato in X e Y | l'errore di diametro (o di dimensione) in Y, lo stesso sulle tastate in Y |

Un errore di diametro positivo indica un foro o un risalto più grande della sua dimensione nominale. Il diametro è la distanza tra i due scatti opposti più il diametro della sfera dello stilo (foro) o meno tale diametro (risalto). Il diametro della sfera è il diametro dell'utensile tastatore. L'errore di diametro viene soltanto segnalato: non gli si applica alcuna tolleranza e non modifica mai uno spostamento origine. L'errore di dimensione di un rettangolo è lo stesso valore calcolato sulle sue due tastate opposte, e anche la sua riga `DEBUG` riporta `DIA ERROR`. Un rettangolo tastato in un solo asse (una nervatura o una scanalatura) ha un solo asse trovato: il suo scostamento è `#190` e il suo errore di dimensione è `#191`.

I post Fanuc, Haas, Sinumerik, Mazak, Doosan DNM e Tormach scrivono la tastatura. I post Heidenhain e Carvera rifiutano la tastatura. Uno script di post che non può scrivere un movimento di tastatura viene rifiutato con un messaggio che ne indica il nome ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (tastatura: questo script di post non definisce onProbeMove, non può scrivere un movimento di tastatura (skip), quindi la lavorazione con sonda viene rifiutata)). Il post Tormach riporta gli errori di dimensione di un foro, di un risalto e di un rettangolo. Gli altri post impostano o controllano soltanto il centro.

**Le protezioni.**

- Ogni movimento dello stilo viene valutato rispetto al modello: una sfera che si avvicina al pezzo a meno del proprio raggio, in qualsiasi punto prima o dopo il contatto previsto, è uno stilo spinto attraverso il materiale, viene segnalata come intaccatura del pezzo e il post viene bloccato. Se il corpo del tastatore è modellato, viene valutato anch'esso, sopra lo stilo.
- Una distanza di tastatura superiore a 2 mm viene segnalata ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (la ricerca può proseguire di quella distanza oltre il contatto previsto, al di là dell'extracorsa che si ritiene uno stilo possa sopportare; il post non viene bloccato)).

**Rifiuti comuni:** "the back-off must not exceed the approach clearance" (l'arretramento non deve superare la distanza di sicurezza di avvicinamento); "probe feeds must be positive and the measuring feed no faster than the seek" (gli avanzamenti della sonda devono essere positivi e l'avanzamento di misura non più veloce di quello di ricerca); "an edge is probed along X or Y, not Z" (un bordo si tasta lungo X o Y, non Z); "a corner takes one X touch and one Y touch" (un angolo richiede un tocco in X e un tocco in Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (nel foro non c'è spazio per la sfera dello stilo e il suo arretramento); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (un risalto o una tasca rettangolare richiede una dimensione in X o in Y; con zero si salta un asse); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (nella tasca, per la sua larghezza in X, non c'è spazio per la sfera dello stilo e il suo arretramento); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (il piano di sicurezza Z non sta al di sopra dell'elemento tastato con un margine pari alla sfera dello stilo più l'avvicinamento); "the probe tolerance must be positive" (la tolleranza di tastatura deve essere positiva); "the work offset to set must be one of G54..G59" (lo spostamento origine da impostare deve essere uno di quelli indicati).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
