+++
title = "Strategia del percorso dell'utensile"
description = "Sgrossatura adattiva e convenzionale, fresatura concorde e fresatura discorde, strategie di finitura e lavorazione di ripresa."
weight = 3
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## I principi

**La sgrossatura convenzionale** svuota una tasca ad anelli paralleli sfalsati o a passate parallele (raster). Negli angoli e quando un anello si chiude, l'utensile impegna improvvisamente più materiale, per cui il carico ha un picco. Avanzamento e profondità devono essere impostati per il punto più gravoso.

**La sgrossatura adattiva (a impegno costante)** modella la traiettoria in modo che l'impegno dell'utensile resti ovunque vicino a un limite impostato, con archi al posto di svolte brusche. Poiché il carico è costante, consente un taglio assiale più profondo e un avanzamento più alto, e distribuisce l'usura su tutta la lunghezza del tagliente.

**Fresatura concorde e fresatura discorde.** Nella fresatura concorde, nel punto di contatto l'utensile ruota nello stesso verso dell'avanzamento: il truciolo inizia spesso e finisce sottile. Di solito dà una finitura migliore e meno strisciamento, e tira l'utensile nel taglio, perciò richiede una macchina senza gioco. La fresatura discorde inizia sottile e finisce spessa, e spinge via l'utensile. La sgrossatura di una superficie con crosta dura a volte favorisce quest'ultima. La fresatura concorde è la normale impostazione predefinita.

**Scelta della strategia di finitura in base alla superficie.** Alle pareti ripide si adattano le passate che seguono livelli Z costanti (waterline). Alle zone poco inclinate e piane si adattano le passate che seguono la superficie a raster, perché in una passata waterline la distanza tra le passate aumenta man mano che la superficie si appiattisce. Ai fondi si adatta una singola passata piana. La maggior parte dei pezzi 3D richiede entrambe: suddividere in base alla pendenza, in modo che ogni strategia esegua il taglio delle superfici per cui è adatta.

**Lavorazione di ripresa.** Dopo un utensile grande, resta materiale negli angoli e nelle zone strette. Una lavorazione successiva con un utensile più piccolo può essere limitata solo a quelle zone, invece di ripetere il taglio su tutto.

## Che cosa fa CamCraft

- **Adaptive** è un tipo di lavorazione (2D). Il suo **Method** consente di scegliere **Spiral** o **Trochoidal** (trocoidale), con **Optimal load** e **Stock to leave** nella scheda Passes. Il metodo Trochoidal offre anche **Max engagement**, **Loop width** e **Return** (**Auto**, **Microlift** o **Retract** (ritiro)). **Forward step** appartiene alla lavorazione separata Trochoidal Slot (scanalatura trocoidale). Anche la tasca 3D ha una strategia adattiva per livello.
- **Climb milling** è una casella di controllo nella scheda Feeds (avanzamento) dei tipi di fresatura.
- **3D Finish** offre Waterline, Parallel, Parallel - multi, Scallop, Radial (radiale), Spiral, Contour (contorno), Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph e Flow. **Steep and shallow** suddivide la superficie in base alla pendenza, con un'impostazione per ciascuna parte.
- **Rest roughing** è una casella di controllo nella tasca 3D: una serie di livelli a gradini di chiusura esegue il taglio di ciò che i livelli lasciano. Tra un piazzamento e l'altro, il grezzo può essere ripreso dal piazzamento precedente, in modo che le verifiche successive vedano ciò che il precedente ha lasciato.
- La finitura Pencil percorre gli angoli concavi che una sfera di riferimento più grande lascia non lavorati.

L'elenco completo dei tipi e delle relative impostazioni si trova nella pagina [Lavorazioni](@/guide/operations/_index.md); il loro ordinamento è trattato in [Ordine delle lavorazioni](@/guide/check-and-post/order-of-operations.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
