+++
title = "Scelta dell'utensile e lunghezza utile"
description = "Scegliere l'utensile più corto che arriva alla profondità richiesta, e come CamCraft controlla la lunghezza utile e i portautensili."
weight = 2
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## I principi

**L'utensile più corto che arriva.** La rigidezza di un utensile diminuisce con il cubo della sua lunghezza non supportata. Usare l'utensile più corto e la minima sporgenza (la lunghezza dalla faccia del portautensile alla punta) che raggiungono la lavorazione geometrica più profonda, con la distanza di sicurezza per il portautensile. Vedere [Rigidezza](@/guide/fundamentals/rigidity.md).

**Diametro rispetto al pezzo.** Un utensile non può eseguire il taglio di un angolo interno più stretto del proprio raggio, quindi il più piccolo raggio di arrotondamento sugli spigoli interni limita l'utensile più grande utilizzabile per la finitura di quell'angolo. La sgrossatura può usare un utensile più grande; uno più piccolo asporta poi ciò che rimane (lavorazione del materiale residuo, vedere [Strategia del percorso dell'utensile](@/guide/fundamentals/toolpath-strategy.md)). In una tasca stretta l'utensile deve anche entrare nella larghezza minima con spazio per muoversi.

**Taglienti e materiale.** Meno taglienti lasciano più spazio ai trucioli, il che è adatto a materiali teneri e impastanti e a scanalature profonde. Più taglienti consentono un avanzamento maggiore a parità di avanzamento per dente e danno una finitura più fine nei materiali più duri. Il metallo duro lavora più velocemente ed è più rigido dell'HSS, ma si scheggia più facilmente sotto urto.

**Distanza di sicurezza del portautensile.** Il portautensile è più largo dell'utensile da taglio. Scendendo lungo una parete o dentro una tasca, il portautensile o il gambo possono urtare il pezzo o una brida prima che lo faccia la punta.

## Che cosa fa CamCraft

Un utensile memorizza il diametro, la lunghezza dei taglienti, il diametro e la lunghezza del gambo, il diametro e la lunghezza del portautensile, il numero di taglienti, il materiale del tagliente e se è a taglio al centro. Un portautensile può anche essere un corpo modellato, una mesh o un profilo disegnato, e i controlli leggono allora quel corpo invece di un semplice cilindro.

- **La lunghezza utile è controllata al momento della generazione per la foratura.** Una punta da trapano non può entrare nel materiale oltre la lunghezza utile dei suoi taglienti, e il suo portautensile deve restare libero dal grezzo lungo ogni movimento. In entrambi i casi il rifiuto avviene con un messaggio che nomina l'elemento, prima che la traiettoria possa raggiungere il post.
- **Le note sulla lunghezza utile in fresatura** identificano una tasca, una lavorazione Adaptive, Offset o una contornatura 2D il cui taglio va più in profondità della lunghezza dei taglienti dell'utensile. La nota di per sé non blocca il post; lo decidono i controlli di collisione del gambo e del portautensile.
- **Le collisioni vengono verificate sul programma simulato.** La simulazione segnala i movimenti in cui il gambo o il portautensile attraversa il materiale, in cui un movimento porta l'utensile ad attraversare un dispositivo portapezzo e in cui un rapido attraversa il grezzo. I movimenti segnalati sono evidenziati nella vista, e per un programma con segnalazioni il post non viene eseguito. Un movimento viene valutato alla quota di ciascuno dei suoi punti, archi ed eliche compresi: un ritiro elicoidale o una fresa per filettare che risale dal fondo di un foro viene indicato quando il suo gambo o il suo portautensile oltrepassa una parete al di sotto della sommità della parete, mentre un arco che scende oltre una parete solo dopo averla superata non viene indicato.
- **I limiti utensile della macchina** (lunghezza e diametro dell'utensile accettati dal magazzino) vengono verificati rispetto alla macchina montata, quando questa li dichiara.

Ciò che CamCraft non ha è un rapporto separato su "the smallest inside radius in this part against your tool" (il raggio interno minimo di questo pezzo rispetto al vostro utensile). Un utensile troppo grande per un angolo lascia semplicemente del materiale in quel punto; **Deviate** mostra il materiale rimasto, e la lavorazione di ripresa con un utensile più piccolo può asportarlo.

Per i termini relativi al portautensile e alla sporgenza, vedere [Lavorazioni](@/guide/operations/_index.md) e il [glossario](@/guide/reference/glossary.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
