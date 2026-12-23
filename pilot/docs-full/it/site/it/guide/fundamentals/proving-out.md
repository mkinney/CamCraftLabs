+++
title = "Collaudo di un programma"
description = "Simulazione, verifica e significato dei suoi rifiuti, prova a vuoto, blocco singolo e controllo del primo pezzo."
weight = 7
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## I principi

Un programma è l'affermazione che una traiettoria è sicura e asporta il materiale giusto. Dimostrarlo per fasi, ciascuna meno costosa di un urto:

1. Con **Simulate** simulare il taglio del grezzo e confrontare il risultato con il modello.
2. **Dry run** in macchina con il mandrino fermo e l'utensile ben al di sopra del pezzo (per esempio con l'offset Z alzato), osservando l'intera traiettoria per individuare qualsiasi imprevisto.
3. Eseguire in **Single block** i primi tagli: un blocco alla volta, con gli override di avanzamento e rapido ridotti, una mano sull'arresto, controllando la distanza ancora da percorrere.
4. **Primo pezzo.** Eseguire il taglio di un solo pezzo, misurarlo e solo dopo avviare il lotto.

Il software controlla i dati di modello, grezzo, utensile e macchina che gli sono stati forniti. Non può vedere una brida che si è dimenticato di inserire o una lunghezza utensile errata.

## Che cosa fa CamCraft

- **Simulate** esegue il programma sul grezzo. **Deviate** colora i punti in cui rimane materiale o in cui il programma ha eseguito un taglio dentro il pezzo, e **Frame rest** e **Frame gouge** vanno al punto peggiore di ciascuno dei due casi. **Paths** mostra insieme i percorsi dell'utensile memorizzati nella cache.
- **Verify** viene eseguito al momento di **Post**. Scrive il programma solo quando ogni lavorazione è generata e aggiornata, nessuna ha un avviso bloccante e l'intero programma supera il controllo: nessun sovrataglio nel pezzo, nessun movimento urta un dispositivo portapezzo, nessun movimento rapido attraversa il grezzo e nessun movimento supera un limite dichiarato dalla macchina montata. Vedere [Post-elaborazione](@/guide/check-and-post/posting.md).
- **Che cosa significa un rifiuto.** Il messaggio indica la lavorazione e il problema. Un rifiuto per sovrataglio significa che la fresa simulata ha asportato materiale del modello; un rifiuto per avviso indica i movimenti segnalati, che sono evidenziati nella finestra grafica. La tabella dei messaggi più comuni si trova in [Leggere un rifiuto](@/guide/reference/refusals.md) e [Risoluzione dei problemi](@/guide/reference/troubleshooting.md).
- **Perché rifiutare anziché avvisare.** Un avviso in una finestra di dialogo viene ignorato con un clic e il programma viene generato dal post comunque. Quando l'output potrebbe portare l'utensile dentro il pezzo o un dispositivo portapezzo, CamCraft non scrive nulla e lascia intatto l'eventuale file esistente. Le note informative compaiono sulla lavorazione senza bloccare il post. Ne sono esempi la qualità delle creste, la distanza di ricerca della sonda, la lunghezza utile dei taglienti, la scelta dell'inserimento e l'impegno. Leggere queste note prima di eseguire il taglio; una nota non sostituisce i controlli di collisione.
- **"Non valutato" non significa "a posto".** Una scansione del materiale nascosto che esaurisce il proprio budget viene riportata come non valutata e blocca il post. Non conta mai come materiale residuo pari a zero. Se la simulazione del grezzo del programma non può essere completata, ne riporta il motivo. Il post può proseguire solo quando i controlli aggiornati delle lavorazioni coprono il programma e gli altri controlli richiesti sono superati; altrimenti viene rifiutato. In modalità Envelope, un taglio rettilineo a utensile verticale con fresa a candela piana o fresa torica viene controllato contro il solido del modello per rilevare sovratagli; con questi utensili, qualsiasi taglio ad arco o a utensile inclinato viene per sicurezza respinto come sovrataglio. Per un 3D Finish Waterline con queste frese, Envelope misura poi il grezzo residuo: i segni dei gradini tra i livelli compaiono come nota sulle creste, e il grezzo in un angolo più stretto della fresa viene indicato (tipo MCP `rest_unformed`) e blocca il post. Per qualsiasi altro taglio con fresa piana o torica, Envelope non misura il grezzo residuo. Al termine del controllo geometrico per utensile verticale, riporta `flat or bull-nose rest unmeasured from move <n>` (tipo MCP `rest_unjudged`) e blocca il post invece di considerare pari a zero il grezzo residuo. Un taglio ad arco o a utensile inclinato che non può essere valutato riporta invece un sovrataglio, senza questo avviso sul residuo. (3D Finish accetta una fresa a candela piana o una fresa torica solo nel modello di percorso Waterline; le altre lavorazioni di fresatura Envelope richiedono ancora una fresa sferica.)
- **Grezzo che una fresa sferica non può raggiungere.** In una passata con fresa sferica a utensile verticale, il grezzo nascosto sotto il materiale del pezzo stesso (un foro trasversale chiuso, un sottosquadro), che nessuna posizione della fresa sferica dall'alto può toccare senza tagliare il pezzo sovrastante, viene indicato con la sua profondità e posizione (tipo MCP `beyond_reach`) e non blocca il post: deve essere asportato con un altro piazzamento o con una fresa per sottosquadri. In una passata a utensile inclinato, quel grezzo resta grezzo residuo della passata e blocca il post; con una fresa sferica con collo ribassato, la lunghezza utile termina al collo, perciò blocca il post anche il grezzo sotto una copertura sotto la quale il collo potrebbe passare.
- **Le schede di piazzamento** elencano per l'operatore gli utensili di ogni piazzamento nell'ordine di cambio, con il tempo stimato.

Un controllo superato con esito verde non è una garanzia. Per ogni nuovo programma, eseguire i passaggi descritti sopra: prova a vuoto, blocco singolo e controllo del primo pezzo.

## Simulazione del grezzo in CamCraft

I punti seguenti descrivono che cosa fa la simulazione del grezzo in questa versione:

- Quando la riga Stock del piazzamento attivo è nascosta nel Browser, la riga sotto i comandi di riproduzione della simulazione riporta: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Il grezzo è nascosto, quindi l'asportazione di materiale non è visualizzata. Mostrare la riga Stock nel Browser per vederla.)
- Quando il programma ha più di un piazzamento, la simulazione mostra il grezzo non lavorato. Questo serve solo per la visualizzazione. La scheda di riproduzione riporta "Uncut stock shown (display only)" (grezzo non lavorato visualizzato, solo per visualizzazione), e la riga sopra la vista indica il grezzo usato dalle lavorazioni, per esempio "the operations of Setup2 use what Setup1 leaves behind" (le lavorazioni del secondo piazzamento usano ciò che lascia il primo). Lo indica anche la pagina delle impostazioni di un piazzamento di questo tipo.
- Il motore a campo esegue in più tratti il taglio delle passate lunghe e delle penetrazioni profonde di un utensile largo. Anche un movimento breve di un utensile largo esegue il taglio. In precedenza, il motore a campo rifiutava movimenti che il motore a colonne tagliava.
- Un lato del grezzo più lungo, di pochi incrementi in virgola mobile, di un numero intero di celle non riceve una colonna, una fetta o una cella di verdetto in più.
- Un fondo di taglio che giace sul reticolo di campionamento viene convertito in mesh, con l'algoritmo marching tetrahedra, come solido chiuso valido, anche quando i suoi campioni riportano valori piccolissimi di entrambi i segni.
- Il controllo di chiusura della mesh rifiuta uno spigolo condiviso da quattro o più faccette, non solo da un numero dispari. Per una mesh di questo tipo si ripiega sull'algoritmo marching tetrahedra.
- L'esportazione del grezzo scrive la mesh del grezzo lavorato come solido chiuso, anche dove i suoi vertici sono più vicini tra loro della precisione in virgola mobile del file STL. Prima di scrivere, esegue la saldatura dei vertici che nel file vengono a coincidere e li controlla.
- Un rapido di fresatura verticale che attraversa il pezzo finito viene bloccato. Le cache di finitura meno recenti devono essere generate di nuovo.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
