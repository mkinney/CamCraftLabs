+++
title = "Finitura della superficie e tolleranza"
description = "Incremento laterale e altezza della cresta, sovrametallo di finitura, impostazioni di tolleranza e mantenimento delle quote tra piazzamenti."
weight = 6
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## I principi

**Altezza della cresta.** Un utensile a punta sferica o arrotondata che avanza a passi laterali su una superficie curva lascia una cresta tra le passate. Per una sfera di raggio `R` e un incremento laterale `s`, l'altezza della cresta è `h = R - sqrt(R^2 - (s/2)^2)`, circa `s^2 / (8R)`. Per ottenere un'altezza voluta, l'incremento laterale è circa `sqrt(8 R h)`. Dimezzando l'incremento laterale la cresta si riduce a un quarto, con un tempo di taglio doppio. Su un fondo piano con una fresa a candela piana l'incremento laterale non lascia creste, ma le passate devono comunque sovrapporsi.

**Sovrametallo di finitura.** Lasciare uno strato sottile e uniforme per la passata di finitura e asportarlo con un taglio a carico leggero e costante. Se è troppo poco, l'utensile di finitura striscia sulle irregolarità della sgrossatura; se è troppo, l'utensile flette.

**Tolleranza del modello e del percorso dell'utensile.** Il modello ha tolleranze dimensionali (ciò che il disegno consente). Il percorso dell'utensile ha una propria tolleranza: l'errore massimo dovuto all'approssimazione delle curve con movimenti brevi. Mantenere la tolleranza del percorso dell'utensile ben al di sotto della tolleranza del pezzo, per esempio a una frazione di essa. Un valore più stretto produce programmi più grandi e un movimento più lento sulla macchina.

**Mantenere la tolleranza tra piazzamenti.** Ogni riserraggio aggiunge un errore di posizione. È meglio eseguire il taglio delle lavorazioni geometriche che devono mantenere una relazione stretta nello stesso piazzamento, oppure posizionarle da un riferimento comune, come un foro alesato o una faccia lavorata.

## Che cosa fa CamCraft

- **Cusp height** è un'impostazione delle lavorazioni di fresatura. Nei tipi di finitura 3D è il limite di finitura: linee e livelli sono distanziati in base a questo valore, perciò la cresta è pari circa all'altezza di cresta impostata (un po' di più con un'altezza di cresta grossolana). Dove l'incremento laterale è **Auto**, CamCraft lo calcola dall'altezza della cresta e dall'utensile secondo la legge della cresta; un incremento laterale dichiarato ha la precedenza.
- La tolleranza di corda **Chord tolerance** è disponibile nelle strategie di finitura 3D che offrono linee e archi adattati alla curva. Limita l'errore di corda quando questi movimenti seguono il modello. **Auto** usa un quarto dell'altezza della cresta. Questo valore regola l'approssimazione delle curve, separatamente dall'altezza della cresta tra le passate.
- **Un controllo della cresta** nella finitura 3D segnala una cresta che esce dalla tolleranza. È mostrata e indicata sulla lavorazione, ma è una nota di qualità e non blocca mai il post (non è né un'incisione indesiderata nel pezzo né una collisione).
- **Stock to leave** è il sovrametallo di finitura.
- I **Setups** trasferiscono il grezzo e l'origine pezzo da un piazzamento all'altro (**Carry stock and WCS over**), e un piazzamento successivo può vedere il materiale lasciato da uno precedente. Vedere [Piazzamenti](@/guide/set-up/setups.md).

CamCraft non legge le tolleranze dal modello e non controlla una quota programmata rispetto a un disegno. Il programma è una traiettoria verso la geometria del modello; se il pezzo soddisfa il disegno si stabilisce misurandolo. La precisione del piazzamento tra un riserraggio e l'altro dipende dal bloccaggio del pezzo e dall'azzeramento per contatto, non è qualcosa che CamCraft possa verificare.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
