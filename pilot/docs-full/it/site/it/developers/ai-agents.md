+++
title = "Contribuire con agenti IA"
description = "Primi passi con Claude Code su CamCraft, il flusso dalla issue al merge e ciò che abbiamo imparato eseguendo agenti su più macchine."
weight = 5
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

La maggior parte delle modifiche a CamCraft è scritta da agenti IA di programmazione (Claude Code, Codex e altri) che i collaboratori eseguono sulle proprie macchine. Questa pagina tratta il lato pratico: come iniziare, come procede il lavoro da una issue a `main` e le insidie che abbiamo incontrato. Le regole vere e proprie si trovano in [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); dove questa pagina e `AGENTS.md` differiscono, ha ragione `AGENTS.md`.

Domande e coordinamento avvengono sul [Discord di CamCraft](https://discord.gg/bBWjkAgX5).

## La tua prima ora

1. **Presentati** sul [Discord di CamCraft](https://discord.gg/bBWjkAgX5): che macchina CNC hai e su cosa ti piacerebbe lavorare.
2. **Cosa ti serve:**
   - un account GitHub e la [GitHub CLI](https://cli.github.com/) con l'accesso effettuato (`gh auth login`): gli agenti la usano per leggere le issue e aprire le PR;
   - [Rust](https://rustup.rs/) stable e `git`; su Linux la compilazione della GUI richiede anche `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` e `libx11-dev` (nomi Debian/Ubuntu);
   - un agente IA di programmazione. Claude Code richiede un piano Claude a pagamento o crediti API; un piano Pro è sufficiente per iniziare, un uso più intenso richiede un piano Max. Funzionano anche altri agenti (Codex e simili): leggono lo stesso `AGENTS.md`;
   - spazio libero su disco: circa 30 GB per iniziare, di più per ogni worktree aggiuntivo (vedi sotto).
3. **Fork, clone, compilazione:** fai il fork di `NeoTech/Camcraft` su GitHub, clona il tuo fork, aggiungi l'originale come `upstream`, poi guardalo in esecuzione:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   La prima compilazione richiede un po' di tempo; le successive sono veloci. La skill `/fork-sync` mantiene `main` e i file di processo del tuo fork allineati al progetto.
4. **Trova una prima issue:** bug aperti, non presi in carico, con un'etichetta di impegno ridotto - [bug P3/P7, impegno basso o medio](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Leggi la issue e i relativi commenti, poi prendila in carico con un commento.
5. **Chiedi al tuo agente di farlo:** in Claude Code, `/work-issue <number>` esegue l'intero flusso descritto sotto. Leggi la sua PR in bozza prima di contrassegnarla come pronta.

## Primi passi con Claude Code

1. Installa [Claude Code](https://claude.com/claude-code) e una toolchain Rust stable, poi fai il fork del repository e clonalo.
2. Avvia Claude Code nel clone. Legge `AGENTS.md` automaticamente, e le skill del progetto in `.claude/skills/` sono disponibili come comandi slash:
   - `/work-issue` - prende in carico una issue, crea un branch dall'ultimo `main`, la corregge con un test di pinning, esegue il gate rapido e apre una PR in bozza.
   - `/gh-issues` - legge, apre e aggiorna le issue nel modo previsto dal progetto.
   - `/gate` - esegue un livello del gate di test.
3. Facoltativo: CamCraft ha un server MCP (`camcraft-cli mcp`), quindi un agente può pilotare un documento CAM senza interfaccia grafica per riprodurre un bug o controllare un risultato ([IA e automazione](@/guide/automate/ai.md)).

Un buon primo compito è una issue `P3` o `P7` con `effort:low` o `effort:medium`. I bug (`P1`-`P3`) sono sempre i più graditi.

## Dalla issue a `main`

1. **Guarda prima cosa è aperto.** Prima di iniziare, cerca tra le PR e le issue aperte la stessa modifica: un altro numero per lo stesso bug, o una PR che modifica gli stessi file (`gh pr list --state open --json number,title,files`). Se qualcuno se ne sta già occupando, commenta lì invece di avviarne una seconda copia: due PR per una sola modifica non possono essere integrate entrambe.
2. **Scegli e prendi in carico.** Le issue aperte sono l'elenco dei lavori, ordinato per priorità (prima `P1`; `P?` è in pausa, lasciala stare). Prendi in carico una issue scrivendo il commento `claimed: <who> · <plan>`: un commento vale come presa in carico. Leggi prima i commenti: se qualcun altro ha una presa in carico ancora attiva, la issue è occupata.
3. **Crea il branch dall'ultimo `main`**, una issue per branch, idealmente un git worktree per issue.
4. **Correggi con un test di pinning**: un test che fallisce prima della correzione e passa dopo. Esegui il gate rapido: `cargo xtask gate quick --base main`.
5. **Apri una PR in bozza.** La descrizione viene controllata dai revisori, quindi includi tutto già la prima volta:
   - cosa è cambiato, le letture (numeri, prima e dopo), i nomi dei test di pinning e ciò che *non* è stato esercitato;
   - `Changelog:` con una riga (oppure `none` per documentazione/test);
   - `Fixes #N` (oppure `Refs #N` per un lavoro parziale);
   - `Process change: yes` se hai toccato un file di processo (`AGENTS.md`, `.claude/`, `xtask/`, gli script del gate);
   - **screenshot prima/dopo** per ogni modifica visibile dell'interfaccia utente, come immagini in un branch del tuo fork che contiene solo immagini (mai nel branch della PR stessa);
   - una motivazione per ogni nuovo eseguibile di test di primo livello (oppure aggiungi il test a una suite esistente).
6. **Contrassegnala come pronta** quando il gate è verde e la descrizione è completa.
7. **Revisione.** I revisori del progetto la controllano: la compilano unita a `main`, eseguono i test che tocca e la leggono alla luce delle regole del progetto. Le modifiche che possono influire sul G-code generato, sulle collisioni, sulla simulazione o sulla geometria ricevono una revisione di sicurezza più approfondita. Le osservazioni arrivano come commento alla PR; correggile sullo stesso branch con un push normale (mai un force-push).
8. **Merge.** Quando la revisione è senza rilievi, i maintainer eseguono il merge. Se `main` è avanzato e la tua PR ha conflitti, quando ti viene chiesto unisci `main` nel tuo branch: non devi rincorrere ogni merge.

**Una serie inizia dalla sua forma.** Se una funzionalità richiede più PR impilate, apri prima la prima e scrivi che avvia una serie. Quando definisce una forma su cui altre si basano (un tipo, un formato di file, un'API, un campo del file di progetto), riceve una revisione di progettazione prima che vengano integrate le parti successive: costa meno che rifare cinque PR.

La documentazione mancante (screenshot, `Process change:`, `Changelog:`) è il motivo più comune di un secondo giro di revisione. Dieci secondi sulla descrizione fanno risparmiare un'ora di nuova revisione.

## Consigli e insidie

- **Disco.** Ogni worktree ha la propria `target/`: 10-25 GB per una compilazione normale e 150-200 GB dopo che vi sono state eseguite le lane pesanti in modalità release. Rimuovi un worktree quando la sua PR è stata integrata (`git worktree remove`) e tieni d'occhio lo spazio libero se esegui più agenti.
- **Cache di compilazione.** [sccache](https://github.com/mozilla/sccache) rende poco costoso un nuovo worktree: `cargo xtask gate` lo usa automaticamente quando si trova in `PATH`. Non impostare mai `CARGO_TARGET_DIR` (compromette la cache tra i worktree e mescola i crate tra compilazioni simultanee). Se le compilazioni si bloccano, un server sccache potrebbe essere in stallo: esegui `sccache --stop-server` e compila di nuovo.
- **Un solo gate per checkout.** Non eseguire pull e non cambiare branch in un checkout mentre vi è in esecuzione un gate; assegna a ogni job simultaneo il proprio worktree.
- **Comandi lunghi.** Le compilazioni e i gate richiedono minuti. Eseguili in background (o in un subagente) invece di bloccare la sessione.
- **Errori non causati da te.** Se un test pesante fallisce, controllalo prima su `main` senza modifiche: un errore che si verifica anche su `main` non blocca la tua PR.
- **Windows.** Il repository impone le terminazioni di riga LF (`.gitattributes`). I test dell'interfaccia utente con GPU possono dare risultati instabili sui portatili con GPU ibrida (due schede grafiche).
- **macOS.** Il volume APFS predefinito non distingue tra maiuscole e minuscole: i test che creano file i cui nomi differiscono solo per maiuscole e minuscole lì si comportano diversamente.

## Più di un computer

Gli agenti si distribuiscono bene su più macchine se ciascuna gestisce un proprio piccolo pool di job:

- **Una coda per macchina.** Un file di testo di job (`work N`, `review N`, `fixup N`) e un numero massimo di job simultanei; un ciclo avvia il job successivo quando si libera un posto. Una sessione di coordinamento alimenta le code tramite SSH.
- **Un worktree e una `target/` per job.** Le directory di compilazione condivise si danneggiano a vicenda.
- **Evita il lavoro duplicato.** Prima di mettere in coda una revisione o una correzione, controlla che nessun'altra macchina ne stia già eseguendo una per la stessa PR e lo stesso commit. Due revisori nello stesso worktree si sovrascrivono a vicenda.
- **Abbina il job alla macchina.** Le PR grandi (gate con 1,000+ (mille o più) passi di test) vanno sulle macchine più veloci; le revisioni piccole possono essere eseguite ovunque.
- **Dosa gli abbonamenti.** Assegna a ogni piano IA un budget settimanale e distribuiscilo nell'arco della settimana, in modo che una giornata intensa non lo esaurisca; invia il lavoro economico (triage, rassegne delle issue, ricerche) a modelli meno costosi.

## Uso dei subagenti

- Lascia che i **subagenti** eseguano gate, revisioni e ricerche mentre la sessione principale continua a pianificare; i loro risultati tornano sotto forma di breve riepilogo.
- **Non far mai revisionare la tua modifica** all'agente che l'ha scritta: un revisore indipendente trova ciò che il contesto dell'autore nasconde.
- Usa il **modello più potente per il lavoro critico per la sicurezza** (percorsi dell'utensile, post processor, simulazione, geometria) e modelli più economici per i controlli formali e lo smistamento.
- Dai ai subagenti istruzioni specifiche: il numero della issue o della PR, che cosa controllare e che cosa non toccare.

## Non sei un programmatore? Come aiutare senza un agente

### Le issue sono il backlog

Ogni lavoro da fare su CamCraft è una [issue di GitHub](https://github.com/NeoTech/Camcraft/issues) aperta: bug, funzionalità, ricerche, documentazione. Non esiste una roadmap separata. Questo significa che l'elenco delle issue è il posto dove l'aiuto arriva a destinazione, anche senza scrivere codice:

- **Leggi e commenta.** "Succede anche a me, su <machine>, nella versione X" oppure un modello che mostra il problema rendono una issue più facile da risolvere e la fanno salire di priorità.
- **Apri buone issue.** Usa i modelli predefiniti (bug, percorso dell'utensile, UI/UX, funzionalità). Una buona segnalazione di bug contiene: che cosa hai fatto, che cosa è successo, che cosa ti aspettavi, la versione di CamCraft, la tua macchina e il controllo, e il file di progetto (`.cc`) o il modello, se puoi condividerlo. Un solo problema per issue.
- **Verifica le correzioni.** Quando una issue riporta "fixed in PR #N", provare la correzione sulla tua macchina e scrivere il risultato in un commento è un aiuto concreto.

### Contribuire con pezzi progettati da te

I pezzi di prova sono preziosi: le forme reali trovano bug reali. Se progetti pezzi (in SolidCraft o in qualsiasi CAD):

- Condividi modelli **tuoi**, o la cui licenza lo consente, nella issue in cui mostrano un problema (allega un file STEP, oppure il progetto `.cc` che lo contiene).
- Il tipo migliore è un pezzo che "dovrebbe essere facile, ma CamCraft lo rifiuta o ne esegue il taglio in modo sbagliato". Di' che cosa ti aspettavi che succedesse.
- Non caricare file CAD di fornitori o modelli scaricati la cui licenza vieta la condivisione; descrivi invece la forma.

## Ho una macchina CNC: come la faccio funzionare con CamCraft?

1. **Controlla che cosa esiste già.** CamCraft include file macchina in [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) e post processor (dialetti G-code) in [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak e altri. Se il dialetto del tuo controllo è presente, scegli un file macchina simile e imposta le corse della tua macchina: puoi iniziare oggi stesso.
2. **Se la tua macchina CNC manca**, apri una issue (o chiedi su Discord) con il titolo `Machine: <make model>`, indicando:
   - il controllo e la sua versione (per esempio "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - la corsa in X, Y e Z, e se in pollici o in mm;
   - l'intervallo del numero di giri del mandrino, cambio utensile automatico o manuale, refrigerante, tastatore;
   - quali origini pezzo usi (G54...);
   - un breve programma che il controllo accetta sicuramente, scritto a mano da te o preso dal manuale del controllo.
3. **Il primo taglio è un taglio a vuoto.** Esegui ogni nuovo programma al di sopra del pezzo (o nel simulatore del controllo) prima di tagliare metallo o legno, e riferisci che cosa ha fatto il controllo: allarmi, la riga su cui si è fermato, qualsiasi cosa inattesa.

## Clean room: che cosa possiamo e non possiamo usare

CamCraft è un progetto clean room: è realizzato solo a partire da standard pubblici, manuali di controlli e macchine, conoscenze generali di lavorazione meccanica e i nostri test, mai dal codice o dall'output di un altro prodotto CAM. Questo mantiene il progetto libero da usare e condividere. In pratica:

- **Sono benvenuti:** i tuoi modelli e file di progetto; programmi scritti a mano da te; manuali di controlli e macchine; riferimenti pubblici sul G-code (RS-274, ISO 6983); misure e foto della tua macchina.
- **Per favore, non inviare:** G-code o post processor prodotti da un altro programma CAM (per esempio Fusion 360 o HSMWorks), le loro librerie utensili, screenshot delle loro finestre di dialogo o testi copiati dalla loro guida. Anche se si tratta di un esempio di "ecco come dovrebbe essere", non possiamo leggerlo. Descrivi invece con parole tue il comportamento che desideri.

## Il tuo agente non ti aiuta solo con il codice

Chiedigli aiuto, con parole semplici, ogni volta che qualcosa ti blocca:

- **Spiegare un passaggio.** "Che cosa mi chiede di fare questo commento di revisione?", "Che cosa significa questo errore?", "Guidami passo per passo in questa issue."
- **Screenshot.** Può ritagliare uno screenshot sulla parte che conta, oppure renderizzare un pannello di CamCraft senza interfaccia grafica tramite l'infrastruttura di test della UI: è comodo per le immagini prima/dopo richieste da una modifica della UI.
- **Mettere tutto per iscritto.** Trasforma ciò che hai visto in una segnalazione di bug chiara, nella descrizione di una PR o in un commento, con i dettagli che i revisori cercano.
- **Leggere il manuale per te.** Trovare la parte del manuale del tuo controllo che serve, o controllare riga per riga un breve programma in G-code.
- **Controllare prima di inviare.** "La descrizione della mia PR contiene tutto quello che i revisori vogliono?"

## Se qualcosa non è chiaro

1. Chiedi prima al tuo agente: ha letto le regole del progetto.
2. Chiedi sul [Discord di CamCraft](https://discord.gg/bBWjkAgX5). Nessuna domanda è troppo banale.
3. Se questa pagina o la guida non è chiara, è un bug: segnalalo su Discord o apri una issue. Preferiamo correggere la documentazione piuttosto che perdere qualcuno che ci aiuta.

## Siamo tutti volontari

Qui ognuno dona il proprio tempo, e ogni contributo aiuta: un commento, una prova sulla tua macchina, la correzione di un refuso, un modello che mostra un bug, una PR. Abbi pazienza: una revisione può richiedere qualche ora o un giorno. Sii gentile: presumi la buona fede, ringrazia le persone e fai commenti sul lavoro, non sulla persona. I nuovi collaboratori sono sempre benvenuti.

## FAQ

**Non conosco Rust. Posso aiutare lo stesso?** Sì. Il codice Rust lo scrive l'agente; tu lo guidi, leggi ciò che dice di aver fatto e controlli che il risultato faccia ciò che la issue richiede. Molti modi di aiutare non richiedono affatto codice: provare una build sulla tua macchina e sul tuo controllo reali, inviare un modello e il G-code che ha dato problemi, controllare un post processor confrontandolo con il manuale del tuo controllo, provare una release e dire che cosa ti ha confuso, oppure migliorare la guida.

**AGENTS.md è lungo. Devo leggerlo?** No, lo legge il tuo agente. Inizia da "La tua prima ora" più sopra. Quando una revisione chiede qualcosa, il commento dice che cosa e perché.

**Ho paura di rompere qualcosa.** Non puoi rompere `main`: ogni modifica passa da una PR, una revisione e i test, e senza questi passaggi nulla arriva a una macchina. Una PR in bozza che non porta a nulla non costa niente; chiudila e prova un'altra issue.

**Il mio agente è andato nella direzione sbagliata.** Fermalo, guarda che cosa ha modificato (`git diff`), e poi riportalo sulla strada giusta oppure ricomincia su un nuovo branch. Mantieni piccole le issue: un bug, una PR.

**Quanto costa, e quanto tempo richiede?** Una piccola correzione richiede di solito una sessione dell'agente e un'ora o due della tua attenzione distribuite nell'arco di una giornata (la revisione avviene mentre fai altro). All'inizio scegli issue `effort:low` o `effort:medium`; sono quelle che consumano la parte più piccola del tuo piano IA.

**Il mio computer è piccolo o lento.** Lavora a una issue alla volta in un solo worktree, installa sccache e rimuovi i worktree dopo il merge delle relative PR. Provare e segnalare aiuta tanto quanto scrivere codice.

**Ho una macchina CNC ma nessun ambiente di sviluppo.** I proprietari di macchine CNC sono tra le persone che aiutano di più: i controlli reali rilevano ciò che i test non possono rilevare. Vedi "Ho una macchina CNC" più sopra e scrivi su Discord che cosa hai; inviamo piccoli programmi da verificare (sempre prima con un taglio a vuoto o un dry run).

**Mi sento sopraffatto. Da dove comincio?** Saluta su Discord e raccontaci che cosa hai e che cosa ti piace fare. Qualcuno ti indicherà una piccola cosa da fare. Ogni collaboratore qui ha iniziato con una piccola issue.

## Dove parlarne

- [Discord di CamCraft](https://discord.gg/bBWjkAgX5): domande, macchine di prova, coordinamento.
- [craftydevs.org](https://www.craftydevs.org/): CamCraft e SolidCraft, la coppia CAM e CAD open source, con link al sito, a GitHub e alla dashboard di stato di ciascun progetto.

Grazie alla guida per i collaboratori di SolidCraft, di cui abbiamo adattato qui le idee "guarda prima che cosa è aperto", "operativi in pochi minuti" e "la prima PR di una serie" (Apache-2.0).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
