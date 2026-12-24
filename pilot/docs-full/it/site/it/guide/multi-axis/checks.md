+++
title = "Controlli sulle lavorazioni a più assi"
description = "Raggiungibilità e corsa, la tolleranza di inclinazione, la collisione di utensile e portautensile, l'ingombro di rotazione in indicizzazione e che cosa viene rifiutato o solo segnalato con un avviso."
weight = 5
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Tutto ciò che un controllo segnala come non sicuro blocca il post. I controlli seguenti vengono eseguiti per le lavorazioni a più assi. Ognuno dice che cosa copre e che cosa no.

## Verifica della macchina: raggiungibilità e corsa per ciascun asse

Prima che il post generi un programma, la verifica della macchina valuta i movimenti in cache di ogni lavorazione rispetto al file della macchina montata, con una frase per ogni problema. Per i movimenti inclinati e rotativi dice:

- il movimento inclina l'utensile, ma la macchina non dichiara alcun rotativo di inclinazione;
- il movimento comanda una lettera di rotativo per la quale la macchina non dichiara alcun asse;
- l'angolo comandato è fuori dalla corsa di quel rotativo (ne stampa l'intervallo);
- un solo rotativo attorno a X non può raggiungere la posa, valutata tramite l'asse utensile;
- una rotazione C del mandrino su una macchina senza asse C, o fuori dalla sua corsa.

Se una macchina non dichiara alcuna corsa per un asse, per quell'asse la corsa non viene controllata ("the unstated-limit law", la regola del limite non dichiarato). Verificate i numeri del vostro file macchina sul manuale della macchina. Se il numero di problemi supera il limite del rapporto, i restanti vengono conteggiati.

Un rifiuto per corsa su una macchina AC indica il movimento originale del programma, così potete trovarlo nel percorso dell'utensile.

## Tolleranza di inclinazione

Le regole di raggiungibilità considerano verticale un utensile quando la sua inclinazione rispetto a +Z è entro 1e-9 radianti (`UPRIGHT_TILT_RAD`); perciò un movimento inclinato solo per il rumore in virgola mobile (circa 1e-10 gradi, come può produrre un piazzamento ruotato) viene valutato come verticale e non genera una falsa collisione del portautensile. Un'inclinazione reale maggiore di questa viene trattata come caso di utensile inclinato.

## Collisione di gambo, portautensile e dispositivo portapezzo

Lungo i movimenti inclinati, il verificatore controlla il gambo e il portautensile dell'utensile rispetto al grezzo non ancora tagliato e al pezzo, e le fasce dei dispositivi portapezzo rispetto all'utensile, nella posa di ogni movimento. Un urto viene segnalato come urto del gambo (una volta per movimento). Nelle lavorazioni a 5 assi, l'opzione Shank avoid sposta la posa per evitare tale urto entro il cono di Max tilt prima che venga segnalato.

Una lavorazione Rotary Flow su un asse A rotante non riceve più un falso rifiuto "spindle housing strikes a fixture" (il corpo del mandrino urta un dispositivo portapezzo) quando la posa radiale attraversa l'equatore della linea A.

## Riproduzione su un rotativo che fa ruotare il pezzo

Su una macchina con un rotativo che fa ruotare il pezzo (per esempio una tavola A), la riproduzione della simulazione disegna la cinematica reale. Il pezzo, il grezzo e il bloccaggio del pezzo ruotano attorno alla linea d'asse rotativa dichiarata. L'utensile resta verticale. Le versioni precedenti disegnavano l'utensile che oscillava attorno alla propria punta. Questa è solo una modifica di visualizzazione: nessun controllo la legge. Anche il grezzo tracciato, che la riproduzione mostra al posto del semplice parallelepipedo del grezzo, ruota con il pezzo in lavorazione: così il parallelepipedo, il pezzo e il grezzo tracciato dopo il taglio stanno in un unico riferimento, invece di avere il grezzo fermo dov'era mentre il pezzo ruota.

## Riproduzione su una macchina a testa inclinabile

Su una macchina a testa inclinabile in cui un rotativo porta l'altro, il post scrive, e il controllo della corsa valuta, gli angoli dei giunti risolti dalla catena di inclinazione. La riproduzione della simulazione legge la stessa soluzione: la fascia del rotativo e i tempi dei tratti usano gli angoli dei giunti, e l'indicazione nei comandi di riproduzione riporta quegli angoli, non le lettere A e B del flusso. Per una macchina senza catena di inclinazione non cambia nulla. Si tratta solo di visualizzazione e stima del tempo; le parole generate dal post non cambiano.

<a id="index-swing"></a>

## Ingombro di rotazione in indicizzazione

Prima che un rotativo che fa ruotare il pezzo (una tavola A o B) esegua l'indicizzazione, il post esegue il ritiro dell'utensile alla Z sicura della macchina. La verifica del post controlla poi che la punta dell'utensile a quella quota superi, con un margine di 5 mm, il raggio descritto attorno alla linea del rotativo dal grezzo, dai pezzi e dal bloccaggio del pezzo che ruotano con il rotativo. Una distanza di sicurezza insufficiente fa rifiutare il post, con un messaggio che lo indica per nome.

- Richiede il valore `nose_to_axis` del rotativo (la distanza dal naso del mandrino alla linea d'asse alla Z sicura) nel file macchina. Un valore non dichiarato o non valido causa un rifiuto, perché la verifica non può dimostrare che la rotazione avvenga senza urti.
- Misura l'ingombro a partire dal perno del piazzamento: un punto della linea del rotativo (per due rotativi che fanno ruotare il pezzo, il punto in cui le loro linee si incontrano). Un piazzamento dichiara dove si trova l'origine del suo sistema di coordinate pezzo (WCS) rispetto a quel perno: l'origine WCS meno il perno, in mm lungo gli assi del documento. `[0, 0, 0]` dichiara che l'origine è sul perno.
  - **Nella pagina del piazzamento.** Fate clic sulla riga **Machine** del piazzamento. Sotto le righe della linea d'asse del rotativo, **WCS origin from the rotary pivot** mostra `not stated` finché il piazzamento non dichiara il valore. Spuntate **This setup states its WCS origin from the rotary pivot**: il valore parte da X 0, Y 0, Z 0 (l'origine sul perno) e la pagina lo indica. Digitate un'altra X, Y o Z nei campi, nell'unità del documento. Ogni modifica è un passo di annullamento, e deselezionando la casella si cancella il valore. Un campo rifiuta un testo che non è un numero finito e un valore oltre 100000 mm, e ne spiega il motivo; il valore resta com'era.
  - **Over MCP.** `set_setup_wcs_from_pivot` accetta `[x, y, z]`, e `null` cancella il valore. Una coordinata non finita o oltre 100000 mm, e una chiamata che non modifica nulla, vengono rifiutate. `get_rotary_stack` rilegge il valore come `stated_wcs_from_pivot`.

  Il controllo del volume spazzato dal pezzo in lavorazione rispetto alla superficie di montaggio e ai dispositivi portapezzo fissi (più sotto) usa lo stesso perno. Il post rifiuta un piazzamento che non dichiara nulla (`rotary pivot not stated`): una lettura riferita all'origine del sistema di coordinate pezzo (WCS) può risultare troppo alta o troppo bassa quando il punto zero del pezzo è sulla faccia superiore del grezzo o su una piastra.
- Valuta una linea del rotativo orizzontale (A attorno a X, B attorno a Y). Una verticale (C) mantiene tutte le altezze. Una linea inclinata viene rifiutata, con un messaggio che la indica per nome.
- Non si applica a un rotativo che porta la testa (testa inclinabile).

La verifica controlla anche il volume spazzato dal pezzo in lavorazione rispetto alla superficie di montaggio del rotativo e ai dispositivi portapezzo fissi. Il valore `axis_to_table` della macchina dichiara la distanza dalla linea d'asse del rotativo alla sua superficie di montaggio. Una collisione fa rifiutare il post. Un'altezza della superficie di montaggio non dichiarata, o parti fisse in acciaio che il controllo del raggio non può valutare, danno un risultato "not judged" (non valutato) che ne indica il nome. Verificate voi stessi quelle distanze di sicurezza; "not judged" non equivale a un controllo di sicurezza superato.

## Rifiutato o solo segnalato con un avviso

| Condizione | Risultato |
|---|---|
| Inclinazione su una macchina senza rotativo di inclinazione | Rifiutato dalla verifica della macchina e dal post |
| Angolo del rotativo fuori dalla corsa della macchina | Rifiutato |
| Inclinazione al di fuori delle modalità indicizzate o simultanee supportate dal post selezionato | Rifiutato dal post; un avviso conteggiato blocca il post |
| Distanza di sicurezza insufficiente per la rotazione in indicizzazione, o `nose_to_axis` non dichiarato | Rifiutato, con indicazione del nome |
| Gambo o portautensile dentro il pezzo o il grezzo | Avviso che blocca il post |
| Simulazione del grezzo di un programma con pose | "Not judged" (non valutato), con indicazione del nome: il motore a colonne non può valutare un utensile inclinato, quindi non si dichiara alcun esito positivo |
| Volume spazzato dal pezzo in lavorazione rispetto a una superficie di montaggio dichiarata o a un dispositivo portapezzo fisso che la verifica può valutare | Una collisione fa rifiutare il post; una geometria sconosciuta dà "not judged" (non valutato) |
| Corpo del mandrino dichiarato rispetto alla geometria del dispositivo portapezzo | Una collisione rilevata blocca il post |
| Mandrino o corpo completo della macchina rispetto al pezzo e al grezzo | Non verificato dal controllo tra mandrino e dispositivo portapezzo |

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
