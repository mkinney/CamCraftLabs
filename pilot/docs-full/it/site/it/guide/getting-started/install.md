+++
title = "Installazione"
description = "Scaricare l'unico file necessario per il proprio computer e installarlo, passo dopo passo."
weight = 1
aliases = ["guide/install/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

CamCraft è un software pre-1.0 destinato ai test. Prima di eseguire un taglio nel metallo, controllare ogni programma nella simulazione propria della macchina ed eseguirlo a vuoto con il mandrino spento e Z sollevato.

Per scaricare non serve un account GitHub. Aprire l'[ultima versione](https://github.com/NeoTech/Camcraft/releases/latest), scorrere fino all'elenco **Assets** e fare clic su un file. Ignorare i due file denominati **Source code**: sono per i programmatori.

## Quale file scaricare?

| Il proprio computer | Scaricare questo file | Poi |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, per esempio `camcraft-0.30.0-win-x64-setup.exe` | Fare doppio clic sul file e seguire il programma di installazione. |
| Mac con Apple Silicon (M1 o successivo) | `camcraft-<version>-macos-arm64.dmg`, per esempio `camcraft-0.30.0-macos-arm64.dmg` | Aprirlo e trascinare CamCraft in Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, per esempio `camcraft-0.30.0-linux-x86_64.AppImage`, oppure il `.deb` su Ubuntu o Debian | Vedere i passaggi per Linux qui sotto. |

`<version>` indica il numero di versione, per esempio `0.30.0`. Il file scaricato ha il numero nel nome.

Mac Intel: non è ancora disponibile un download pronto; chiedere su [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Scaricare `camcraft-<version>-win-x64-setup.exe`.
2. Fare doppio clic sul file. L'installazione avviene solo per il proprio utente e non richiede una password di amministratore.
3. Windows può mostrare un riquadro blu **Windows protected your PC** (SmartScreen), perché il programma di installazione è nuovo e non è stato scaricato da molti. Fare clic su **More info**, poi su **Run anyway**. Eseguirlo solo se è stato scaricato dalla pagina delle versioni di CamCraft.
4. Avviare **CamCraft** dal menu Start.

Se l'app si chiude all'avvio, lo schermo si blocca o si deve segnalare un problema, vedere [Risoluzione dei problemi su Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Scaricare `camcraft-<version>-macos-arm64.dmg`. È per i Mac con Apple Silicon (M1 o successivo).
2. Aprirlo e trascinare `CamCraft.app` in Applications.
3. Aprire CamCraft da Applications. Se macOS segnala che non può controllare l'app o la blocca, provare prima ad aprire l'app una volta. Se si ritiene affidabile il download, andare in **System Settings → Privacy & Security**, scorrere verso il basso e scegliere **Open Anyway**. Vedere le [istruzioni di Apple per il primo avvio](https://support.apple.com/en-us/102445).

Le versioni compilate con credenziali Developer ID sono firmate e autenticate da Apple (notarized). Le altre build usano una firma ad hoc, ed è per questo che macOS 15 o successivo può richiedere il passaggio descritto sopra.

## Linux

AppImage (qualsiasi distribuzione; non viene installato nulla):

1. Scaricare il file `.AppImage`.
2. Nel gestore dei file, fare clic destro sul file, scegliere **Properties**, poi **Permissions**, e consentire l'esecuzione del file come programma (la dicitura varia a seconda del desktop). In un terminale, `chmod +x` applicato al file fa lo stesso.
3. Fare doppio clic sul file, oppure eseguirlo dal terminale.

Ubuntu o Debian: scaricare il file `.deb`, aprirlo con il programma di installazione del software (oppure installarlo con il proprio gestore di pacchetti), quindi avviare **CamCraft** dal menu delle applicazioni, oppure eseguire `camcraft`.

## Altri formati

- **Zip portatile per Windows:** decomprimerlo in qualsiasi posizione ed eseguire `camcraft-ui.exe`.
- **Linux DEB o RPM:** installare il pacchetto e avviare **CamCraft** dal menu delle applicazioni, oppure eseguire `camcraft`.
- **Linux TAR.GZ:** estrarlo ed eseguire `./camcraft-ui` dalla cartella estratta.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, poi eseguire `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, poi `flatpak run io.github.NeoTech.Camcraft`. Il runtime Freedesktop viene scaricato separatamente la prima volta.
- **Arch Linux:** installare il file `pkg.tar.zst` della versione pubblicata, oppure compilare la ricetta nella cartella `aur/` del repository con `makepkg -si`.
- **ZIP per macOS:** estrarlo invece di usare il DMG. L'app si esegue da `CamCraft.app/Contents/MacOS/camcraft-ui`, e lo strumento a riga di comando (`camcraft-cli`) e il post processor (`post`) si trovano nella stessa cartella `MacOS`. Il file è `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` elenca un checksum per ogni file, se si vuole verificare un download.

## Contenuto degli archivi

Gli archivi portatili contengono l'app desktop (`camcraft-ui`), lo strumento a riga di comando (`camcraft-cli`), il post processor autonomo (`post`) e le risorse necessarie all'app: post processor, definizioni delle macchine, icone, font e temi. `TESTING.md` in ogni archivio elenca i controlli da provare manualmente.

## Compilazione dal codice sorgente

Serve Rust 1.95 o successivo.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

La riga di comando è descritta, con esempi eseguibili, in [Riga di comando](@/guide/automate/cli.md).

Passo successivo: il primo pezzo, in [Primo avvio](@/guide/getting-started/first-run.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
