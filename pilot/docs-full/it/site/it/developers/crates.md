+++
title = "Mappa dei crate"
description = "I crate del workspace e le dipendenze tra loro."
weight = 1
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

CamCraft è un workspace Cargo. Ogni crate si occupa di un solo ambito.

| Crate | Package | Ruolo |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Mesh, slicing, regioni 2D, riparazione delle mesh |
| `crates/cl` | `camcraft-cl` | Il flusso dei movimenti di posizione utensile (CL, cutter location) |
| `crates/tools` | `camcraft-tools` | Libreria utensili e leggi degli utensili |
| `crates/motion` | `camcraft-motion` | Generatori del percorso dell'utensile: 2D, 3D, foratura, a più assi, tornitura |
| `crates/sim` | `camcraft-sim` | Simulazione del grezzo e verificatore |
| `crates/simview` | `camcraft-simview` | Il binario autonomo `camcraft-sim`: `cl` esegue il taglio di un CLFile in un grezzo a forma di parallelepipedo; `check` valuta un file G-code a 3 assi generato dal post rispetto a un file macchina, a un post e al grezzo. La feature `window` aggiunge `camcraft-sim-window`, che mostra tale controllo accanto al programma |
| `crates/post` | `camcraft-post` | Il motore dei post-processor `.cps` e il binario autonomo `post` |
| `crates/kernel` | `camcraft-kernel` | L'interfaccia verso il kernel B-rep: un trait `Kernel` snello (primitive, operazioni booleane, offset, raccordi, misure) e il banco di prova che confronta i motori candidati |
| `crates/gcode` | `camcraft-gcode` | Parser del G-code di fresatura a 3 assi (RS-274/NGC, ISO 6983) in percorsi dell'utensile CL |
| `crates/nclint` | `camcraft-nclint` | Controlla il G-code generato dal post in base alle regole dei dialetti del controllo numerico (dati JSON che citano i manuali dei controlli numerici); comandi di lint tipizzati e il binario CLI `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | I tipi delle fasi di un pianificatore di traiettoria 2D (regione, curve guida, gestione del carico, ordine, collegamento, entrata e uscita) e le loro leggi |
| `crates/gpu` | `camcraft-gpu` | L'interfaccia di calcolo GPU headless: criteri di scelta del dispositivo, rilevamento delle capacità, ripiego sulla CPU |
| `crates/i18n` | `camcraft-i18n` | Lingue dell'interfaccia: il catalogo, il suo parser e il punto di accesso per la ricerca `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Il sistema di design della shell: token e file dei temi, verifiche del contrasto, il binario `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Modello del documento su un world ECS di Flecs, comandi con annulla/ripeti, lavorazioni, post-processing, il binario `camcraft-cli` e il suo server MCP |
| `crates/ui` | `camcraft-ui` | L'interfaccia desktop egui |
| `xtask` | `xtask` | Strumenti di progetto: i gate di test, il confezionamento dei pacchetti e i passaggi di release |

`assets/` contiene i post-processor (`assets/posts/*.cps`), le definizioni delle macchine (`assets/machines/*.mch`), le icone dell'interfaccia, i font e i temi. `testdata/` contiene i modelli di test.

## Stratificazione

La stratificazione è rigida: **ui → app → flecs**. Pannelli, widget e finestre di dialogo dell'interfaccia non accedono mai direttamente al world ECS; mettono in coda dei comandi, e solo i comandi e i sistemi del livello app eseguono chiamate Flecs dirette. I componenti ECS sono dichiarati in un unico punto, `crates/app/src/schema.rs`, e sono registrati all'avvio per ogni binario.

## Struttura del codice

- I file sorgente restano sotto le 400 righe circa; un file che cresce viene suddiviso lungo il confine tra i suoi domini. Gli script dei post-processor sono esentati: un file `.cps` è un unico script che il motore di post esegue per intero.
- Ogni modulo inizia con un commento di provenienza di una riga: che cosa implementa e da quale fonte pubblica è stato scritto.
- Nessuna ipotesi specifica di una piattaforma nel codice di base: lo stesso sorgente si compila su Windows, Linux e macOS.

## Mai andare in crash, mai intaccare il pezzo

La prima regola del progetto: l'output è corretto, oppure viene rifiutato con una diagnostica. `unwrap()`, `expect()` e `panic!()` non si usano al di fuori dei test; gli errori vengono gestiti o propagati. Un input degenere (triangoli di area zero, file STEP danneggiati, tolleranze prive di senso) produce un errore pulito, non un crash né un blocco del programma. Tutto ciò che una verifica di collisione o una simulazione segnala come non sicuro comporta il blocco del post.

## Clean room

CamCraft reimplementa il comportamento visibile all'utente (tipi di lavorazione, parametri, flusso di lavoro) a partire da documentazione pubblica, norme del G-code (RS-274, ISO 6983) e manuali di lavorazione meccanica. Nessun codice, testo, icona, libreria utensili o post-processor di un produttore viene letto o copiato, e i nuovi algoritmi per il percorso dell'utensile sono scritti a partire dalla letteratura tecnica pubblicata. Il protocollo completo è in `AGENTS.md`.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
