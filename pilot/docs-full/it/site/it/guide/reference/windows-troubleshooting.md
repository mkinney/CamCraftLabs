+++
title = "Risoluzione dei problemi in Windows"
description = "Provare un altro backend grafico, controllare un PC che si blocca e raccogliere una segnalazione utile del problema."
weight = 6
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## L'app non si avvia o si chiude subito

Provare un altro backend grafico: la via che CamCraft usa per disegnare la propria finestra. Chiudere CamCraft, fare clic con il pulsante destro sul relativo collegamento di Windows, selezionare **Properties** e modificare **Target**. Lasciare il percorso dell'eseguibile tra virgolette e aggiungere l'opzione dopo le virgolette di chiusura. Per esempio, sostituendo il percorso con quello della propria installazione:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Fare clic su **Apply** e avviare quel collegamento. Provare un backend alla volta:

- `--gpu-backend vulkan` usa Vulkan. Su un adattatore AMD integrato, CamCraft prova già Vulkan prima di Direct3D 12. Se con la selezione automatica lo schermo diventa nero, iniziare con questa opzione.
- `--gpu-backend dx12` usa Direct3D 12, l'interfaccia grafica nativa di Windows. Una scheda grafica dedicata, e un portatile ibrido, provano comunque questo backend per primo.
- `--gpu-backend gl` usa OpenGL, un'altra interfaccia grafica che può essere utile quando un driver ha problemi con gli altri backend.

Queste opzioni non riparano un driver e non garantiscono che un backend funzioni sul proprio PC. Annotare quali si avviano correttamente. Rimuovere l'opzione per tornare alla selezione automatica. Per un messaggio di errore specifico, vedere [Risoluzione dei problemi](@/guide/reference/troubleshooting.md).

## L'intero PC si blocca o lo schermo mostra “neve”

Un desktop bloccato o un'immagine corrotta sullo schermo possono indicare un blocco del driver grafico o dell'hardware provocato mentre CamCraft disegna la propria vista 3D. Questo è diverso dalla chiusura della sola finestra di CamCraft. Il sintomo da solo non permette di identificare il componente guasto. Una segnalazione riguardava un PC desktop Ryzen 5 con grafica Radeon integrata; ciò non dimostra che ogni PC simile abbia lo stesso problema.

Salvare il proprio lavoro prima di eseguire le prove. Eseguire questi controlli nell'ordine, cambiando una cosa alla volta:

1. Installare il più recente driver grafico adatto di [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) o [NVIDIA](https://www.nvidia.com/en-us/drivers/), corrispondente al proprio hardware grafico e alla propria versione di Windows. Riavviare e riprovare.
2. La grafica integrata condivide la RAM principale del PC. Se nel BIOS è abilitato un profilo di memoria **XMP** o **EXPO**, provare a disattivarlo per eseguire il test con le impostazioni standard della RAM. Annotare l'impostazione originale in modo da poterla ripristinare. Se la scheda madre offre **UMA Frame Buffer Size**, il punto di partenza è la sua abituale impostazione **Auto**. Provare un'allocazione manuale di 2–4 GB solo se il produttore della scheda la supporta e la RAM è sufficiente; le opzioni disponibili e le dimensioni adatte dipendono dalla RAM installata. Questa è una prova diagnostica, non una soluzione comprovata del blocco. Riserva RAM alla grafica e ne lascia meno a Windows. Vedere [le indicazioni di AMD su UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Controllare se sulla pagina di supporto del produttore del PC o della scheda madre è disponibile un aggiornamento del BIOS. Seguire le istruzioni di quel produttore per il proprio modello esatto e mantenere l'alimentazione collegata per tutta la durata dell'aggiornamento.
4. Controllare le temperature della CPU e della grafica rispetto ai limiti del produttore dell'hardware. Interrompere le prove se le temperature salgono oltre tali limiti. Controllare il raffreddamento e richiedere assistenza hardware se il PC resta instabile.

## Testare il PC stesso

Salvare il lavoro e chiudere prima le altre applicazioni. Gli stress test possono bloccare o riavviare un PC instabile. Questi strumenti hanno edizioni gratuite per uso personale; sono citati come possibili strumenti diagnostici, senza che CamCraft li raccomandi:

| Strumento | Cosa controlla |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testa la RAM dopo l'avvio da un'unità USB. Seguire le relative istruzioni per la preparazione dell'unità USB; la scrittura dell'immagine di test cancella l'unità USB selezionata. |
| [OCCT](https://www.ocbase.com/occt) | Testa la stabilità di CPU, RAM e grafica, con monitoraggio della temperatura. Eseguire un test alla volta. |
| [HWiNFO64](https://www.hwinfo.com/) | Mostra i sensori hardware, comprese le temperature di CPU e grafica; di per sé non li sottopone a stress test. |

Il superamento di un test non dimostra che ogni componente o driver sia integro. Annotare errori e temperature, invece di costringere ripetutamente un PC che si blocca a eseguire lo stesso test.

## Cosa inviarci

Indicare la **version** di CamCraft, la propria versione di Windows, il backend provato e il passaggio esatto in cui si è verificato l'errore. Precisare se si è chiuso solo CamCraft o se l'intero PC ha smesso di rispondere. Includere il testo dell'errore e un piccolo progetto che lo riproduca, se è possibile condividerne uno.

Premere **Windows+R**, digitare `dxdiag`, premere **Enter**, quindi scegliere **Save All Information**. Il rapporto descrive l'hardware e i driver grafici. Include il **PC name**. Leggere il rapporto prima di condividerlo e rimuovere le informazioni personali che non si desidera pubblicare.

CamCraft tiene un file di log, `%APPDATA%\camcraft\camcraft.log`, e scrive le stesse informazioni diagnostiche nel terminale da cui viene avviato. Ogni avvio aggiunge dati al file. Per trovarlo, premere **Windows+R**, digitare `%APPDATA%\camcraft` e premere **Enter**.

Per provare un backend grafico diverso, aprire **Command Prompt** (`cmd.exe`) ed eseguire quanto segue, usando il percorso del proprio eseguibile:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Riprodurre il problema e chiudere CamCraft. Prima di condividere il log, controllare che non contenga informazioni personali. Un blocco dell'intero PC può impedire la scrittura dei messaggi finali.

Inviare il rapporto e il log disponibile in una [segnalazione su GitHub](https://github.com/NeoTech/Camcraft/issues) o nel [Discord di CamCraft](https://discord.gg/bBWjkAgX5). Le segnalazioni lì possono essere pubbliche.

## Windows su ARM e macchine virtuali

La release per Windows è una build x64. Windows 11 su ARM la esegue tramite emulazione x64, che aggiunge un sovraccarico. Anche le macchine virtuali dipendono dagli adattatori grafici e dai driver che mettono a disposizione di Windows.

In un caso segnalato, una macchina virtuale Parallels ARM eseguiva CamCraft usando un renderer software, che disegna sulla CPU ed era più lento. Si tratta di un risultato segnalato per quella configurazione, non di una garanzia di compatibilità per altre VM o PC ARM. Includere nel rapporto il prodotto per VM, la versione di Windows e l'adattatore grafico.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
