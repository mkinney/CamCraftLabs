+++
title = "Evacuazione del truciolo e refrigerante"
description = "Far uscire i trucioli dai tagli profondi, e le impostazioni del refrigerante scritte da CamCraft."
weight = 5
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## I principi

**I trucioli devono uscire dal taglio.** Un truciolo che rimane in una tasca o in una scanalatura profonda viene tagliato di nuovo. Questo scalda il tagliente, segna la superficie e può far incastrare l'utensile. Il rischio aumenta con la profondità, con le scanalature strette (dove i trucioli non hanno dove andare) e con i materiali che tendono ad aderire.

**Tasche e scanalature profonde.** Eseguire il taglio a gradini di profondità limitata anziché sull'intera lunghezza delle gole. In una scanalatura i trucioli possono uscire solo attraverso la gola dell'utensile, quindi usare un taglio più leggero, una profondità di passata minore o un utensile con meno taglienti.

**Foratura profonda universale.** In un foro profondo, la punta da trapano esegue un ritiro parziale o completo tra un affondamento e l'altro, in modo che i trucioli vengano rimossi e il refrigerante possa raggiungere la punta. Un foro profondo più di qualche diametro di solito lo richiede.

**Aria, nebbia o getto abbondante.** Il refrigerante a getto abbondante raffredda e lava via i trucioli, ed è adatto all'acciaio e ai tagli profondi. La nebbia è più leggera. Un getto d'aria rimuove i trucioli ed evita lo shock termico che un refrigerante intermittente provoca sul metallo duro, una scelta comune per alluminio e materie plastiche. Il refrigerante attraverso l'utensile porta il fluido alla punta in un foro profondo.

## Che cosa fa CamCraft

- **Foratura profonda universale.** **Cycle** della lavorazione con punta da trapano offre **Peck** per la rottura del truciolo e **Deep peck (full retract)** per il ritiro completo tra un affondamento e l'altro, oltre ai cicli di foratura, maschiatura e barenatura. **Peck depth** imposta l'incremento. **Dwell at bottom** si applica ai cicli che lo supportano.
- **Stepdown** limita la profondità di ogni livello in tasche e scanalature.
- **Coolant** è una scelta per ogni lavorazione: **Off**, **Flood**, **Mist**, **Air** o **Through tool**. Il post attiva il codice proprio della macchina per la lavorazione. **Air** è un getto d'aria che rimuove i trucioli senza un fluido. Una scelta per cui la macchina non dichiara alcun codice, come l'aria su una macchina senza una voce per l'aria, o il refrigerante attraverso l'utensile su una macchina che non lo ha, blocca il post con un messaggio che nomina quella scelta, invece di essere scritta per supposizione. Le modalità di refrigerante sono dichiarate dal file macchina; vedere [Tipi di macchina](@/guide/check-and-post/machines.md). Una macchina il cui unico refrigerante è l'aria avvia le nuove lavorazioni con **Air**.
- **Il valore predefinito viene dalla macchina.** Una nuova lavorazione parte con il refrigerante che il suo file macchina dichiara come predefinito. I router Grbl, grblHAL, TinyG e Sienci AltMill avviano le nuove lavorazioni con **Off**: la maggior parte dei router hobbistici non ha refrigerante a getto abbondante e il loro pin M8 spesso non è cablato o comanda qualcos'altro. Flood e Mist restano disponibili per un router che li ha. Un file macchina che non dichiara alcun valore predefinito avvia le nuove lavorazioni con **Flood**, oppure con il suo primo refrigerante quando non dichiara Flood. Una lavorazione conserva il refrigerante che ha memorizzato, quindi un documento esistente viene elaborato dal post come prima.
- **Un documento conserva la propria copia della macchina.** Un documento salvato prima che esistesse questo valore predefinito avvia ancora le nuove lavorazioni con **Flood**. Scegliere di nuovo la macchina nel selettore delle macchine per ottenere il suo valore predefinito.

CamCraft non modella i trucioli, quindi non può avvisare che una scanalatura si intaserà. Osservare il primo taglio.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
