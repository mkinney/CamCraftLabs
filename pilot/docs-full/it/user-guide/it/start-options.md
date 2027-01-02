> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Avvio di CamCraft: opzioni e variabili d'ambiente

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Eseguire `camcraft-ui --help` per stampare tutte le opzioni di avvio e tutte le variabili d'ambiente. Non si apre alcuna finestra. `camcraft-ui --version` stampa la versione.

Un'opzione può essere scritta come `--option value` o come `--option=value`. Un'opzione prevale sulla relativa variabile d'ambiente. Un'opzione che il programma non conosce genera un errore che ne indica il nome. In tal caso il programma non si avvia.

## Opzioni

| Opzione | Valore | Variabile d'ambiente | Predefinito | Che cosa fa |
|---|---|---|---|---|
| `--help`, `-h` | nessuno | nessuno | disattivato | Stampa il testo della guida ed esce. |
| `--version` | nessuno | nessuno | disattivato | Stampa la versione ed esce. |
| `--headless` | nessuno | nessuno | disattivato | Esecuzione senza finestra: un breve autotest della vista 3D. Con un file, l'esecuzione apre quel file e lo disegna al posto dell'esempio; un file che non si apre fa fallire l'esecuzione. |
| `--ui` | `<name>` | nessuno | `egui` | Sceglie l'interfaccia. Esiste solo `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` o `gl` | `CAMCRAFT_GPU_BACKEND` | automatico | Prova per primo questo sistema grafico. |
| `--gpu` | parte del nome di un adattatore | `CAMCRAFT_GPU` | automatico | Usa la scheda grafica il cui nome contiene questo testo. |
| `--mcp-port` | numero di porta | `CAMCRAFT_MCP_PORT` | disattivato | Apre il server MCP per gli agenti IA su questa porta locale. |
| `--mcp-idle-timeout` | secondi interi (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Intervallo di inattività per i client MCP attivi e per i client autenticati del collegamento dell'interfaccia utente. `0` disattiva la scadenza per inattività e il limite di cessione della sessione. Una sessione `--mcp-port` senza token cede il posto dopo 30 minuti (o dopo questo intervallo, se più lungo) quando si connette un altro client. Un client in coda che ha inviato un messaggio prima di una chiusura regolare conta ancora come in attesa. Per l'hello del collegamento dell'interfaccia utente vale comunque la scadenza di cinque secondi. |
| `--no-activate` | nessuno | nessuno | disattivato | Mostra la finestra senza portarla in primo piano. La finestra che ha il focus lo mantiene. |
| `--minimized` | nessuno | nessuno | disattivato | Avvia con la finestra ridotta a icona. La finestra non prende il focus e non copre nessun'altra finestra. Questa opzione imposta anche `--no-activate`. |
| `--read-only` | nessuno | nessuno | disattivato | Apre il file di progetto in sola lettura. Save non sovrascrive il file: apre Save As, che scrive una copia personale. La barra del titolo indica la sola lettura. Le modifiche sono consentite. Un file modello viene importato come di consueto. |

## Variabili d'ambiente senza un'opzione

| Variabile | Predefinito | Che cosa fa |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Quante informazioni riporta il log. `RUST_LOG` è l'alternativa di riserva. |
| `CAMCRAFT_CONFIG_DIR` | cartella delle impostazioni utente | Cartella per l'elenco dei file recenti. |
| `CAMCRAFT_MACHINES` | cartella dei dati utente | Cartella per i file macchina dell'utente. |
| `CAMCRAFT_FIXTURES` | cartella dei dati utente | Cartella per la libreria dei dispositivi portapezzo dell'utente. |
| `CAMCRAFT_THEMES` | `assets/themes` accanto al programma | Cartella che contiene i file dei temi. |

La tabella delle opzioni si trova in `crates/ui/src/cli_options.rs`. Sia il testo della guida sia il controllo delle opzioni leggono quella tabella.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=it&commit=485ba2026fa8702e87091060be95f53cab10e857) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=it&commit=485ba2026fa8702e87091060be95f53cab10e857).
