> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# Contornatura 2D su un modello intero

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Una lavorazione **2D Contour** senza facce o spigoli selezionati taglia tutt'intorno all'intero pezzo. Quando il pezzo si allarga verso l'esterno sotto Top Z (uno spallamento, un gradino, uno smusso), la contornatura segue ogni profilo inferiore e più largo fino a Bottom Z.

## Un nuovo profilo scende a passate da Top Z

La contornatura non conosce il profilo del grezzo. Assume che il materiale all'esterno del pezzo arrivi in altezza fino a Top Z, oppure fino alla sommità del grezzo quando il grezzo supera Top Z. Un profilo che si estende oltre tutte le passate tagliate prima viene tagliato da Top Z verso il basso, una profondità di passata alla volta. La prima passata del nuovo profilo non è mai sepolta nel materiale al livello in cui quel profilo compare.

## La striscia sottile di uno smusso che si allarga lentamente

Un profilo che si estende per meno di 0.05 mm oltre le passate tagliate prima non viene lavorato a passate da Top Z. Viene tagliato solo al proprio livello. Quella passata taglia in un unico taglio anche la striscia sottile all'esterno delle passate precedenti, per tutta l'altezza da Top Z fino alla passata.

Questo accade su uno smusso che si allarga lentamente o su un leggero sformo: ogni fascia di profondità si allarga allora di meno di 0.05 mm. Un caso misurato: uno smusso circolare che si allarga di 0.02 mm per ogni mm di profondità, con una profondità di passata di 2 mm, lascia strisce larghe 0.04 mm. L'ultima fascia taglia la propria striscia alta 20 mm, da Top Z fino a Bottom Z.

L'impegno radiale di un taglio di questo tipo è inferiore a 0.05 mm, come in una passata di finitura leggera, ma si estende su tutta la lunghezza dei taglienti che è in presa. Se l'utensile o il materiale non lo sopporta, usare una profondità di passata minore, oppure tagliare lo smusso con una lavorazione dedicata.

## Note fornite dalla contornatura

- "the outline changes between Z a and Z b but has no floor level there" (il profilo cambia tra le due quote Z ma lì non ha un livello di fondo): una parete tra due fasce di profondità non ha un livello in cui l'utensile possa stare senza interferire con il pezzo. Quella parete non viene tagliata. Usare una profondità di passata minore.
- "the ring at (x, y) has no floor level between Z a and Z b" (l'anello in quel punto non ha un livello di fondo tra le due quote Z): lo stesso vale per un singolo profilo di una fascia che taglia altri profili.
- "stock stays near (x, y) between the sweeps of two outlines" (resta del grezzo vicino a quel punto tra le spazzate di due profili): la contornatura non asporta il grezzo tra le passate attorno a due profili.
- "levels below skipped" (livelli inferiori saltati): un profilo termina su materiale pieno del pezzo e nessuna fascia successiva taglia i livelli sottostanti. Dove invece non è possibile sezionare il pezzo, la contornatura si arresta lì e il messaggio lo indica esplicitamente. Un foro che si restringe più in basso non genera questa nota: il foro più stretto viene tagliato nella fascia successiva.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
