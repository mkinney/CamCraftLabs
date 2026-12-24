+++
title = "Macchine, cinematica e TCP"
description = "Macchine tavola-tavola, testa-testa e a testa inclinabile, quali limiti degli assi si applicano e cosa fa ciascun post con i movimenti inclinati."
weight = 1
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## Cosa comunica a CamCraft un file macchina

L'albero `parts` del file macchina dichiara ogni asse nell'ordine in cui si muove. Un pezzo di macchina rotativo ha una direzione `axis` (la linea attorno alla quale ruota), un `travel` in gradi e i pezzi di macchina sotto di esso. Ne derivano tre conseguenze:

- **La macchina inclina l'utensile?** CamCraft risponde per via geometrica. Una macchina può inclinare se almeno un asse rotativo dichiara una direzione che non è la colonna Z. Una tavola C (asse lungo Z) non inclina nulla. Un asse rotativo senza direzione dichiarata è considerato non inclinante: la capacità deve essere dichiarata, non è mai presunta.
- **L'asse rotativo ruota il pezzo o l'utensile?** Un asse rotativo che nell'albero ha la testa sotto di sé ruota l'utensile; uno che non l'ha ruota il pezzo. La [verifica della rotazione di indicizzazione](@/guide/multi-axis/checks.md) si applica solo agli assi rotativi che ruotano il pezzo.
- **Quali limiti si applicano?** La corsa di ciascun asse rotativo viene valutata movimento per movimento, e gli assi lineari vengono valutati rispetto alle proprie corse.

## Macchine a tavola, a testa e a testa inclinabile

- **Tavola-tavola o solo tavola (una tavola basculante o una tavola per l'asse 4).** L'asse rotativo ruota il pezzo. I file forniti `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` e `haas-vf2-hrt210.mch` hanno ciascuno una tavola A attorno a X. La tavola basculante di esempio `ac-trunnion-mach4.mch` ha l'asse A attorno a X che porta un piattello C; i suoi numeri sono inventati. Il pezzo poggia sull'asse rotativo, quindi l'origine pezzo deve trovarsi sulla linea d'asse del rotativo (vedere [Lavorazione indicizzata](@/guide/multi-axis/indexed.md)).
- **Testa-testa o testa inclinabile.** Gli assi rotativi portano il mandrino, quindi il pezzo resta fermo. `tilthead.mch` è di questo tipo: A attorno a X, poi B attorno a Y, poi la testa, ciascuno limitato a -120..120 gradi.
- **Tornio-fresa (utensili motorizzati).** `millturn.mch` ha un asse C attorno a Z. È un asse rotativo del mandrino per lavori con utensili motorizzati e con asse rotativo, non un'inclinazione.

Perché è importante:

- **Raggiungibilità.** La verifica della macchina valuta gli angoli rotativi risolti rispetto alle rispettive corse e i movimenti lineari rispetto alle corse dei relativi assi.
- **Quali limiti si applicano.** Una macchina il cui unico asse rotativo è attorno a X viene valutata tramite l'asse utensile: una posa indicata come A0 B180 viene letta come il suo A180. Per una catena supportata con A attorno a X e B attorno a Y, CamCraft calcola gli angoli dei giunti nell'ordine dichiarato dal file macchina. Il post, la verifica della corsa e la riproduzione usano quella stessa soluzione.
- **Singolarità e cambi di ramo.** Il solutore A/B supportato mantiene lo stato precedente dei giunti e rifiuta un movimento di taglio che richiede un cambio di ramo. Questo non è un modello della dinamica rotativa di ogni controllo numerico. Provare il programma nella simulazione del controllo numerico e verificare i limiti effettivi della macchina.

## TCP, RTCP e senza TCP

Il TCP (detto anche RTCP o TCPM) è la modalità del controllo numerico in cui il punto programmato è la punta dell'utensile, e il controllo numerico muove gli assi lineari per mantenere la punta sulla traiettoria mentre gli assi rotativi ruotano. Senza di esso, il programma deve contenere i movimenti lineari di compensazione. `tormach.cps` e `haas.cps` li calcolano per una tavola A attorno a X. `mach4.cps` supporta la lavorazione indicizzata con tavola basculante AC; rifiuta il movimento rotativo simultaneo.

Il post legge `machine.rtcp` dal file macchina (true quando un asse rotativo dichiara una direzione diversa da Z) e fa quanto segue:

| Post | Movimenti inclinati |
|---|---|
| `fanuc.cps` | Con `machine.rtcp` true, attiva `G43.4 H<tool>` una volta per ogni utensile e scrive le parole degli assi rotativi in modo modale. Rifiuta (avviso conteggiato, post bloccato) un'inclinazione su una macchina senza assi rotativi inclinanti, una lettera per la quale la macchina non dichiara alcun asse rotativo, un'inclinazione all'interno di un gruppo di cicli fissi e un unico asse rotativo dichiarato lungo -X. |
| `doosan-dnm.cps` | La stessa modalità di elaborazione `G43.4` quando `machine.rtcp` è true. Quando è false, una modalità di elaborazione senza TCP indicizza solo una tavola A: richiede codici di bloccaggio e sbloccaggio dell'asse rotativo dichiarati dalla macchina o dalle opzioni del post, e rifiuta le parole B o C. |
| `tormach.cps` | Senza TCP. Una tavola che ruota attorno a X viene indicizzata tra le lavorazioni; un asse A che ruota all'interno di una lavorazione viene scritto in `G93` con i movimenti X Y Z calcolati dal post. Vedere [Lavorazione indicizzata](@/guide/multi-axis/indexed.md) e [4 assi continui](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Senza TCP. Una tavola A attorno a X viene indicizzata tra le lavorazioni; un asse A che ruota all'interno di una lavorazione viene scritto in `G93` con i movimenti X Y Z calcolati dal post; qualsiasi altra inclinazione viene rifiutata. Vedere [Lavorazione indicizzata](@/guide/multi-axis/indexed.md) e [4 assi continui](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Senza TCP. Indicizza una tavola basculante AC tavola-tavola con dati del centro di rotazione misurati. Rifiuta il movimento rotativo simultaneo. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Rifiutano ogni movimento inclinato: questi post non hanno output RTCP. |
| `carvera.cps` | Rifiuta ogni movimento inclinato: il post è a 3 assi. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Post per tornio; `fanuc-lathe.cps` gestisce le sezioni con asse C e utensile motorizzato e rifiuta le parole A/B. |

Un'inclinazione rifiutata è un avviso conteggiato che blocca il post, quindi non può finire in un file senza essere segnalata.

### Quando il controllo numerico non ha il TCP

Usare un post che supporti la configurazione effettiva della macchina. Senza TCP, `tormach.cps` e `haas.cps` supportano la lavorazione continua con A attorno a X, mentre `mach4.cps` supporta solo la lavorazione AC indicizzata. Non estendere queste modalità a un'altra disposizione degli assi rotativi.

Nella modalità di elaborazione senza TCP di `doosan-dnm.cps`, la prima indicizzazione è esplicita anche quando è A0, anche dopo un cambio utensile. Il post richiede che siano dichiarati i codici di bloccaggio e sbloccaggio dell'asse rotativo. Verificare i requisiti del post selezionato prima di usarne l'output.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
