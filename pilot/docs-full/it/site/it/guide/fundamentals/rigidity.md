+++
title = "Rigidità, vibrazioni e flessione"
description = "Perché utensili lunghi, pareti sottili e piazzamenti poco rigidi danno un cattivo taglio, e che cosa cambiare."
weight = 4
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## I principi

**Rapporto tra lunghezza e diametro dell'utensile.** Un utensile si flette come una trave a sbalzo: la flessione cresce con il cubo della sua sporgenza e diminuisce con la quarta potenza del suo diametro. Con una sporgenza oltre circa quattro volte il diametro, un utensile richiede tagli più leggeri, e oltre circa sei ne richiede di molto più leggeri. Un utensile flesso taglia una parete conica, lasciando il pezzo più largo in basso che in alto.

**Pareti e fondi sottili.** Una parete sottile si flette allontanandosi dall'utensile, ritorna elasticamente e poi subisce un nuovo taglio, il che provoca vibrazioni, quote imprecise e una finitura ruvida. Un fondo sottile fa lo stesso sotto carico assiale.

**Lasciare materiale per la rigidità e finirlo per ultimo.** Eseguire la sgrossatura mentre il pezzo è ancora un blocco spesso e rigido. Lasciare un sovrametallo di finitura e portare a misura gli elementi sottili con un taglio leggero nella passata finale, idealmente in più passate poco profonde, in modo che la parete sia sostenuta da materiale non tagliato al di sotto dell'utensile.

**Movimento del pezzo.** Il taglio libera le tensioni nel materiale e il bloccaggio può deformare un pezzo sottile. Eseguire la sgrossatura di entrambi i lati prima della finitura dell'uno o dell'altro, e allentare e ribloccare leggermente il pezzo prima di una passata di finitura, sono modi comuni per lasciarlo assestare.

**Quando vibra.** Il chatter è una vibrazione autoeccitata: un tono regolare e una superficie ondulata. Cambiare una cosa alla volta: ridurre l'impegno radiale, accorciare la sporgenza, controllare il bloccaggio del pezzo e poi aumentare o diminuire di poco la velocità di rotazione del mandrino (la velocità che evita una risonanza si trova per tentativi). Ridurre l'avanzamento mantenendo la stessa velocità di solito peggiora le cose, perché il truciolo diventa troppo sottile.

## Che cosa fa CamCraft

- **Stock to leave** nella scheda Passes è il sovrametallo di finitura: la sgrossatura si ferma a quella distanza dal modello e una lavorazione successiva esegue la finitura. Ordinare la finitura per ultima; vedere [Ordine delle lavorazioni](@/guide/check-and-post/order-of-operations.md).
- **Ponticelli di contornatura** (numero, larghezza e altezza dei ponticelli): tengono un pezzo profilato attaccato al grezzo mentre si esegue il taglio del suo contorno.
- **Passo laterale, profondità di passata e impegno** si impostano per ogni lavorazione, quindi una passata di finitura leggera su una parete sottile è una lavorazione separata con impostazioni proprie.
- **Portautensili e sporgenza** sono memorizzati nell'utensile, e le collisioni con essi vengono controllate ([Scelta dell'utensile](@/guide/fundamentals/tool-selection.md)).
- **Workholding** e dispositivi portapezzo appartengono al piazzamento, e le collisioni con il dispositivo portapezzo vengono controllate; vedere [Bloccaggio del pezzo](@/guide/set-up/workholding.md).

CamCraft non modella la flessione dell'utensile, la flessione del pezzo o le vibrazioni. Non può avvisare che una parete è troppo sottile o che un utensile è troppo lungo per un taglio. Questa valutazione, e il controllo del primo taglio, spettano all'utente.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
