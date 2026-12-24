+++
title = "FAQ"
description = "Risposte rapide e dove trovare aiuto."
weight = 7
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## CamCraft non si avvia su Windows, oppure il mio PC si blocca. Che cosa devo provare?

Iniziare da [Risoluzione dei problemi su Windows](@/guide/reference/windows-troubleshooting.md). Spiega le opzioni del backend grafico, le verifiche per un PC che si blocca e che cosa includere in una segnalazione di un problema. Se CamCraft mostra un messaggio di rifiuto, cercarlo in [Risoluzione dei problemi](@/guide/reference/troubleshooting.md).

## Il mio programma generato dal post sembra sbagliato in un visualizzatore di codice G online

Confrontare prima il programma con la vista del percorso dell'utensile in CamCraft. Se la vista del percorso dell'utensile appare corretta, controllare le impostazioni del visualizzatore prima di segnalare un bug del post:

- **Modalità tornio o diametro**: disattivare la modalità tornio/diametro per i programmi di fresatura (per esempio, **Diameter Mode (Lathe)** in NC Viewer dimezza i valori X e distorce gli archi).
- **Unità**: far corrispondere le unità del visualizzatore (`mm` o `inch`) all'output del post.
- **Modalità del centro dell'arco**: far corrispondere `G90.1` (assoluto) o `G91.1` (incrementale) a ciò che il post emette.

Se il programma sembra ancora sbagliato dopo aver controllato queste impostazioni, includere nella segnalazione del bug il nome del post, il file di progetto e il codice G generato dal post.

<a id="support-camcraft"></a>

## Sostenere CamCraft

Sostenere CamCraft tramite [GitHub Sponsors](https://github.com/sponsors/NeoTech) o fare una [donazione su Ko-fi](https://ko-fi.com/camcraft).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
