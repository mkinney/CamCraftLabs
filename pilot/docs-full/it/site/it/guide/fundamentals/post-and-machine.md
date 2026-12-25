+++
title = "Particolarità del post e della macchina"
description = "Il blocco iniziale, le unità, l'uscita riferita al punto centrale dell'utensile e il controllo del primo programma su una macchina nuova."
weight = 8
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## I principi

**Un post è un dialetto.** Lo stesso percorso dell'utensile viene scritto in modo diverso per controlli numerici diversi: come si richiama un cambio utensile, come si scrive un ciclo fisso, quali parole un controllo numerico accetta su una stessa riga.

**Un blocco iniziale sicuro.** Un programma non deve dipendere da ciò che ha lasciato attivo quello precedente. Il primo blocco dichiara esplicitamente le modalità: posizionamento assoluto (G90), compensazione raggio utensile disattivata (G40), compensazione lunghezza utensile annullata (G49), cicli fissi annullati (G80), l'origine pezzo (G54 e le analoghe) e il piano. Seguono il cambio utensile e la correzione lunghezza utensile.

**Pollici o millimetri.** Un controllo numerico lasciato in pollici dall'ultimo programma legge i numeri in millimetri come pollici, un errore di 25 volte. L'unità è dichiarata con G20 (pollici) o G21 (millimetri), in un blocco a sé prima di qualsiasi movimento, secondo RS-274.

**Punto centrale dell'utensile (TCP) oppure no.** Su una macchina con assi inclinabili, il controllo numerico può mantenere la punta dell'utensile nel punto programmato mentre gli assi si inclinano (TCP, detto anche RTCP o TCPM, con una parola come G43.4), oppure il programma può essere scritto in termini di posizioni degli assi. Una macchina a tre assi non ha né l'uno né l'altro.

**Il primo programma di una macchina nuova.** Eseguire prima un taglio a vuoto. Controllare le unità, i valori dell'origine pezzo e delle lunghezze utensile confrontandoli con quelli memorizzati nella macchina, il senso di rotazione del mandrino e il modo in cui la macchina gestisce un cambio utensile. Passare poi al [collaudo del programma](@/guide/fundamentals/proving-out.md).

## Che cosa fa CamCraft

- **I post integrati** sono script. Tra gli esempi ci sono Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera e Fanuc Lathe. È anche possibile caricarne di propri. Il piazzamento sceglie il proprio post e la propria macchina; vedere [Piazzamenti](@/guide/set-up/setups.md) e [Tipi di macchina](@/guide/check-and-post/machines.md).
- **Blocchi iniziali.** A ogni lavorazione il post della famiglia Fanuc scrive la modalità assoluta, l'origine pezzo, la compensazione raggio utensile disattivata, la correzione lunghezza utensile annullata e i cicli fissi annullati, poi il cambio utensile e la correzione lunghezza utensile. Sia il post Fanuc sia il post Haas dichiarano il piano XY.
- **Unità.** L'impostazione **Program units** del documento sceglie millimetri o pollici per la visualizzazione e per il programma generato dal post. Il file macchina non la sceglie. I post Fanuc e Haas scrivono G21 (millimetri) o G20 (pollici) in un blocco a sé prima di qualsiasi movimento. Il post Carvera rifiuta un documento in pollici perché il suo firmware accetta solo millimetri. Controllare il primo blocco rispetto alle unità che il controllo numerico si aspetta.
- **Uscita inclinata.** Il post Fanuc attiva la sua modalità punto centrale dell'utensile (G43.4) quando la traiettoria inclina l'utensile. Il flusso intermedio è specificato in modo che un post che mantiene la macchina prismatica rifiuti un record inclinato anziché reinterpretarlo ([la specifica del flusso](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Vedere [Tipi di macchina](@/guide/check-and-post/machines.md) e [Lavorazioni a più assi](@/guide/multi-axis/operations-multiaxis.md).
- **I file macchina** dichiarano dati (corsa degli assi, campo di giri del mandrino, cambio utensile, maschiatura rigida, codici del refrigerante) e il programma viene controllato rispetto ai dati dichiarati. Un file macchina non garantisce che una macchina reale sia sicura: controllarne i numeri sul manuale. La documentazione di una nuova macchina è trattata nella [guida all'inserimento di una macchina](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

L'uscita del post è sempre una prima bozza. Leggere il primo programma riga per riga, confrontandolo con il manuale del proprio controllo numerico, prima di eseguirlo. Vedere [Post-elaborazione](@/guide/check-and-post/posting.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
