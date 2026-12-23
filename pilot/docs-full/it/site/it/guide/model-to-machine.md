+++
title = "Dal modello alla macchina"
description = "Come un pezzo passa da un modello 3D a una macchina in movimento: CAD, CAM, postprocessore, controllo numerico e macchina, e dove si collocano il file macchina (.mch) e il postprocessore (.cps)."
weight = 0
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Questa pagina risponde alle domande che i nuovi utenti fanno per prime. Che cos'è un postprocessore? In che cosa differisce dal file macchina? Quale postprocessore è adatto al mio controllo numerico? Quale file devo portare dal mio programma CAD? Dove si colloca la stampa 3D? Ogni sezione rimanda alla pagina con i dettagli.

<a id="the-five-steps"></a>

## Le cinque fasi

Un pezzo passa attraverso cinque fasi. Ogni fase consegna una cosa alla successiva.

| Fase | Che cosa fa | Esempi | Consegna |
|---|---|---|---|
| 1. **CAD** | Disegna la forma. Non sa nulla di utensili o macchine. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Definisce grezzo, bloccaggio del pezzo, utensili e lavorazioni. Genera il percorso dell'utensile, quindi vi cerca eventuali intaccature del pezzo e collisioni. | CamCraft | Dati CL (all'interno del progetto), salvati come `.cc` |
| 3. **Post** | Trasforma il percorso dell'utensile neutro nel dialetto G-code di un solo controllo numerico: parole, formato dei numeri, intestazione, cambio utensile, refrigerante. | I postprocessori `.cps` forniti con CamCraft | G-code (`.nc` e altre estensioni) |
| 4. **Controllo numerico** | Legge il G-code riga per riga e comanda i motori. Ogni marca parla il proprio dialetto e rifiuta ciò che non conosce. | PathPilot, Mach3 e Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Il programma in esecuzione, con le origini pezzo e i correttori utensile impostati dall'operatore |
| 5. **Machine** | Assi, mandrino o filo, cambio utensile, tavola rotativa. Le sue dimensioni e i suoi limiti determinano che cosa è possibile. | Tormach, Sienci AltMill, Haas | Trucioli (o scintille) |

CamCraft copre le fasi 2 e 3. Un programma CAD copre la fase 1. Le fasi 4 e 5 spettano all'officina: il controllo numerico viene fornito con la macchina.

Il postprocessore è un traduttore e nulla più. Se il percorso dell'utensile è sbagliato, il postprocessore scrive fedelmente codice sbagliato. Per questo CamCraft controlla il programma prima di eseguire il postprocessore. Vedere [Postprocessare](@/guide/check-and-post/posting.md) e [Particolarità di postprocessori e macchine](@/guide/fundamentals/post-and-machine.md).

## Conversazionale: la scorciatoia in macchina

**La programmazione conversazionale** salta le fasi da 1 a 3. Al controllo numerico l'operatore compila un modulo per un lavoro semplice (fresatura a spianare di un blocco, svuotamento di una tasca rettangolare, foratura di fori su una circonferenza, taglio di una filettatura) e il controllo numerico scrive da sé il G-code. Non ci sono modello CAD, CAM né postprocessore.

- **Adatta per:** pezzi unici veloci e forme semplici. È rapida in macchina e non serve alcun computer.
- **Usare invece CAD e CAM per:** forme 3D vere e proprie, molte lavorazioni, pezzi ripetitivi e tutto ciò che si vuole simulare e controllare per individuare intaccature del pezzo prima del taglio.

Esempi di controlli numerici conversazionali sono PathPilot conversazionale (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS e la parte conversazionale di un controllo numerico Sodick per EDM a filo. Molte officine usano entrambi i metodi: il conversazionale per i lavori veloci, il CAM per il resto. CamCraft non sostituisce un controllo numerico conversazionale.

## Tipi di macchine CNC

Le cinque fasi sono le stesse per ogni tipo di macchina. Cambia il modo in cui la macchina asporta il materiale, e quindi quali lavorazioni, file macchina e postprocessore servono. [Tipi di macchine](@/guide/check-and-post/machines.md) elenca ciò che ogni tipo consente.

| Tipo | Asporta materiale con | Macchine di esempio | In CamCraft |
|---|---|---|---|
| Fresatrice (3 assi) | una fresa rotante, con il pezzo fermo | Tormach 770MX e 1100MX, Haas VF-2, Makera Carvera, fresatrici LinuxCNC | Sì |
| Fresatrice con un 4º o 5º asse | una fresa più una tavola rotativa o una testa basculante | Tormach con un microARC 4 | Sì: 3+1, 4 assi e 5 assi (vedere [Lavorazione a più assi](@/guide/multi-axis/_index.md)) |
| Router | un mandrino veloce sopra una grande tavola piana | Sienci AltMill, Tormach 24R | Sì |
| Tornio | un utensile fisso, con il pezzo in rotazione | Tormach 8L, 15L, 15LX | Sì: tornitura (vedere [Tornitura](@/guide/operations/operations-turning.md)) |
| Plasma | un arco elettrico attraverso la lamiera | Tormach 1300PL | Sì (vedere [Plasma](@/guide/operations/operations-plasma.md)) |
| Taglio a getto d'acqua | un getto ad alta pressione di acqua e abrasivo | File macchina per il getto d'acqua scritti dall'utente | La lavorazione Waterjet Profile (profilo a getto d'acqua) e il postprocessore `waterjet-iso.cps`. Non viene fornito alcun file macchina per il getto d'acqua. Vedere [Taglio a getto d'acqua](@/guide/operations/operations-waterjet.md). |
| EDM a filo | scintille da un filo sottile, con il pezzo in acqua | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Sì: Wire Contour (contornatura a filo). I postprocessori per il filo sono elencati in [Postprocessare](@/guide/check-and-post/posting.md#post-processors). Vedere [EDM](@/guide/operations/operations-edm.md). |
| EDM a tuffo | scintille da un elettrodo sagomato | Qualsiasi macchina a tuffo con parole in stile ISO | Un modello generico `sinker-edm.mch` e il postprocessore `sinker-iso.cps`. I relativi codici EDM vanno inseriti dall'utente. |

## La stampa 3D segue una strada diversa

Per **stampare** un pezzo invece di ricavarlo per taglio, la catena è **CAD, poi STL (o 3MF), poi uno slicer, poi la stampante**. Lo slicer taglia il modello in strati e scrive il G-code della stampante. Questo è **al di fuori dell'ambito di CamCraft**. CamCraft crea percorsi dell'utensile per il taglio, non strati per la stampa.

- **Slicer open source:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Slicer commerciali:** Simplify3D. Per le stampanti a resina: Lychee Slicer e Chitubox.

La maggior parte dei produttori di stampanti indica uno di questi. Usare quello che dispone di un profilo per la propria stampante.

<a id="design-files-native-and-neutral"></a>

## File di progettazione: nativi e neutri

Ogni programma CAD salva il proprio file **nativo**. Contiene la cronologia completa delle feature (schizzi, estrusioni e raccordi ancora modificabili). Un file **neutro** come STEP contiene solo la forma finale, perciò qualsiasi programma può leggerlo.

| File | Origine | Tipo | Si apre in CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Nativo | Sì, direttamente |
| `.step`, `.stp` | Qualsiasi programma CAD (esportazione) | Neutro, solo la forma | Sì, direttamente |
| `.f3d` | Fusion | Nativo | No. CamCraft lo rifiuta con un messaggio che ne riporta il nome. Esportare in STEP o convertirlo con Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Nativo | No. Esportare in STEP o convertirlo con Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Nativo | No. Esportare in STEP o convertirlo con Dutchman. |
| `.stl`, `.obj` | Stampa 3D, scansioni | Solo triangoli | Sì, ma non ci sono vere curve né facce. Vedere [Primo avvio](@/guide/getting-started/first-run.md). |
| `.dxf` | Disegni 2D | Profili 2D | Sì, come profilo sul grezzo. Vedere [Posizionare un profilo DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, loghi, insegne | Grafica vettoriale 2D | Sì, come profilo sul grezzo, tramite i comandi `import_svg` di MCP e degli script. La finestra desktop non ha ancora una voce di menu per SVG. |

Ci sono due strade per partire dal programma CAD di qualcun altro:

- **Esportare in STEP.** Conserva solo la forma e funziona ovunque.
- **Convertire con Dutchman.** Conserva una cronologia modificabile in SolidCraft.

**Dutchman** è un convertitore separato da file CAD nativi a progetti SolidCraft. Legge i file nativi di diversi programmi CAD e scrive un progetto SolidCraft (`.sc`). Conserva le feature modificabili dove trovano una corrispondenza e conserva la forma finale dove non la trovano. Quindi SolidCraft modifica il progetto e CamCraft lo lavora. Dutchman è nelle prime fasi di sviluppo: controllare nel risultato che cosa è stato trasferito. Non fa parte di CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Chi copre quali fasi

| Suite | CAD | CAM | Post | Controllo numerico | Macchina | Nota |
|---|---|---|---|---|---|---|
| SolidCraft e CamCraft | Sì | Sì | Sì | | | Due applicazioni. CamCraft apre direttamente `.sc` e STEP e include i propri postprocessori. |
| Fusion | Sì | Sì | Sì | | | Un'unica applicazione per progettazione, CAM e postprocessori. |
| SolidWorks e un componente aggiuntivo CAM | Sì | Sì | Sì | | | CAD da SolidWorks. CAM e postprocessori dal componente aggiuntivo. |
| Tormach e PathPilot | | | | Sì | Sì | Il produttore della macchina fornisce il controllo numerico. PathPilot è basato su LinuxCNC. |
| Mach3 o Mach4 | | | | Sì | | Un programma di controllo numerico su PC per molte macchine hobbistiche e retrofit. Richiede una scheda di controllo assi. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## File macchina e postprocessore: a che cosa risponde ciascuno

Entrambi i file descrivono il lato macchina, ma per destinatari diversi. Il **file macchina** è per CamCraft. Il **postprocessore** è per il controllo numerico.

**File macchina (`.mch`): "Che cosa può fare fisicamente questa macchina?"**

- Corse e limiti degli assi (X, Y, Z, assi rotativi A e B, assi del filo U e V).
- Cinematica: dove si trova un asse rotativo e in quale verso ruota.
- Intervallo del numero di giri del mandrino e potenza, e limiti di avanzamento.
- Dimensione del cambio utensile.
- Per l'EDM a filo: i suoi codici EDM e i dati del filo.
- Quale postprocessore CamCraft propone per la macchina, quando il file ne indica uno.

CamCraft lo usa per pianificare e per controllare. Rifiuta una traiettoria che la macchina non può raggiungere. **Show work envelope** disegna nella vista la corsa della macchina come un contorno. Un esempio è `assets/machines/tormach-770mx-microarc4.mch`. Vedere [Tipi di macchine](@/guide/check-and-post/machines.md).

**Postprocessore (`.cps`): "In che modo questo controllo numerico vuole che sia scritto il programma?"**

- Parole G, M e T, e quali il controllo numerico accetta.
- Formato dei numeri (punto decimale, cifre, pollici o mm).
- Intestazione del programma, cambio utensile, refrigerante e fine programma.
- Archi (I/J o R), cicli fissi e origini pezzo.
- Particolarità del dialetto, come Heidenhain Klartext rispetto a DIN/ISO.

Un esempio è `assets/posts/tormach.cps`. Vedere [Postprocessare](@/guide/check-and-post/posting.md#post-processors).

Un postprocessore può servire molte macchine. Diversi file macchina condividono, per esempio, il postprocessore Tormach PathPilot. Una macchina ha bisogno del postprocessore che parla la lingua del suo controllo numerico. Un file macchina da solo non significa che esista un postprocessore corrispondente.

## Utensili: la terza cosa che serve al postprocessore

Oltre al pezzo e alla macchina, al CAM servono i vostri **utensili da taglio**: diametro, taglienti, raggio di arrotondamento sugli spigoli, lunghezza e portautensile. Il controllo numerico ha la propria **tabella utensili**: numeri di posto e le lunghezze e i diametri che ha misurato. Il **numero** utensile collega le due cose. Il postprocessore scrive `T5 M6` e il controllo numerico cerca l'utensile 5.

| In CamCraft | Importazione ed esportazione |
|---|---|
| Un **catalogo** integrato di utensili comuni tra cui scegliere | `.camtools`: la libreria propria di CamCraft, con i portautensili |
| La propria **libreria**: salvare gli utensili e riutilizzarli in più progetti | `.csv`: la tabella utensili di Tormach PathPilot |
| **Portautensili**: scegliere dalla libreria dei portautensili o disegnare il profilo di un portautensile | `.TCM`: la libreria utensili di Hurco WinMax |
| **Numeri utensile** impostati in modo che corrispondano ai posti utensile della macchina | |

L'importazione di una tabella del controllo numerico porta con sé i suoi numeri utensile, così i programmi postprocessati richiamano gli utensili giusti. Vedere [Utensili e librerie utensili](@/guide/set-up/tools.md) per la procedura, le modalità di importazione e i limiti.

## Cosa entra ed esce da CamCraft

| | Importa | Esporta |
|---|---|---|
| **Modello del pezzo** | STEP, `.sc`, STL, OBJ | Rimane nel progetto |
| **Profili** | DXF, SVG | Rimane nel progetto |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, modelli del corpo utensile | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | File macchina `.mch` | Modificata e salvata nel progetto |
| **Fixtures** | Modelli di morse da macchina utensile e di dispositivi portapezzo. Vedere [Bloccaggio del pezzo](@/guide/set-up/workholding.md). | |
| **Program** | | G-code tramite il post scelto e schede di piazzamento |
| **Progetto** | `.cc` (file meno recenti: `.camproj`) | `.cc` (tutto quanto sopra in un unico file; un file `.camproj` si apre ancora) |

## Coppie macchina e post

Questi file macchina e post sono forniti con CamCraft. Un file macchina è un punto di partenza: verificarne la corsa, gli utensili e la distanza di sicurezza rispetto alla propria macchina. [Post-elaborazione](@/guide/check-and-post/posting.md#post-processors) riporta l'elenco completo.

| Macchina | Controllo numerico | File macchina | Post | Stato |
|---|---|---|---|---|
| Tormach 770MX con microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Fornito |
| Plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Fornito |
| Sienci AltMill 2x4, 4x4 e 4x8 | grblHAL | `sienci-altmill-4x4.mch` e le altre due misure | `grblhal.cps` | Fornito |
| Fresatrici Haas | Haas | `haas-vf2.mch` e altri | `haas.cps` | Fornito |
| Fresatrice con controllo numerico Heidenhain | Heidenhain TNC (DIN/ISO) | Nessuno dedicato | `heidenhain.cps` | Fornito |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Fornito |
| Fresatrice LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Fornito |
| Fresatrice Mach3 | Mach3 | Modelli dell'epoca Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Fornito. Selezionare manualmente il post e verificare il controllo numerico installato. |
| Fresatrice Mach4 | Mach4 | Nessuno dedicato | `mach4.cps` | Fornito |
| EDM a filo Sodick ALC400G | **Non confermato.** Il post è scritto per Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Fornito. Selezionare manualmente il post. Non è stato confermato che il controllo numerico ALC400G corrisponda al post Mark 21. |
| EDM a filo Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Fornito. Solo millimetri. Prima di eseguire il taglio, sostituire i valori tecnologici di esempio (condizioni, altezze delle guide) con i valori del proprio controllo numerico. |
| EDM a filo Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | In bozza, non verificato su un controllo numerico. Inserire le corse e sostituire le condizioni di esempio. Leggere `docs/user-guide/brother-hs70a-first-test.md` prima del primo taglio. |

## Quale post scegliere?

1. **Individuare il proprio controllo numerico.** Cercare marca e modello nella schermata iniziale o sulla targhetta del controllo numerico: per esempio Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL o Sodick LN2W. La marca della macchina non basta: uno stesso modello di router può essere fornito con controlli numerici diversi.
2. **Usare una corrispondenza esatta.** Se CamCraft ha un post per quel controllo numerico, usarlo. Usare il file macchina corrispondente, se esiste.
3. **Altrimenti scegliere il dialetto più vicino.** La maggior parte delle fresatrici di tipo Fanuc legge il post Fanuc. LinuxCNC e PathPilot sono parenti stretti. Siemens e Heidenhain hanno post propri.
4. **Prima un taglio a vuoto.** La prima volta che si prova un post, eseguire un taglio a vuoto (mandrino fermo, Z sollevata). Annotare ogni riga che il controllo numerico rifiuta o per la quale segnala un avviso.
5. **Ancora nessuna corrispondenza?** Chiedere sul [Discord di CamCraft](https://discord.gg/bBWjkAgX5) o aprire una issue. Indicare il modello del controllo numerico e i suoi messaggi. Descrivere cosa richiede il controllo numerico. Non inviare programmi creati con altri software CAM.

<a id="at-the-machine"></a>

## Alla macchina

Il programma è scritto. Prima di eseguire il taglio del metallo, sul controllo numerico avvengono tre cose.

1. **Caricare il programma.** Usare una chiavetta USB, una condivisione di rete o il DNC. Alcune macchine accettano una scheda SD. PathPilot, Mach4 e LinuxCNC aprono direttamente il file. I controlli numerici industriali possono richiedere un numero di programma o un nome file prestabilito.
2. **Impostare lo spostamento origine e le lunghezze utensile.**
   - Lo **spostamento origine** (`G54` e gli altri) indica dove si trova il punto zero del pezzo. Trovarlo con un cercabordi o una sonda.
   - Le **lunghezze utensile** vengono rilevate a contatto, oppure misurate con un presetter, e memorizzate nella tabella utensili del controllo numerico sotto ciascun numero utensile.
   - La scheda di piazzamento di CamCraft indica quale punto zero e quali utensili il programma si aspetta. Vedere [Schede di piazzamento](@/guide/set-up/setups.md#setup-sheets).
3. **Collaudare il programma.** Eseguire un **taglio a vuoto** sopra il pezzo (un dry run). Poi eseguire in **blocco singolo** con l'**override dell'avanzamento** ridotto per i primi movimenti, e tenere una mano vicino al feed hold (arresto avanzamento). Controllare la prima penetrazione e ogni cambio utensile prima di lasciar girare il programma. Vedere [Collaudo del programma](@/guide/fundamentals/proving-out.md).

## Come aiutare CamCraft a supportare la propria macchina

La maggior parte delle nuove macchine e dei nuovi post nasce da proprietari che ci dicono cosa fa il loro controllo numerico. Le verifiche su macchine reali sono la prova migliore che possiamo ottenere.

**Si prega di condividere:**

- **La propria macchina e il controllo numerico:** marca, modello, modello del controllo numerico e versione del software, dalla schermata iniziale o dalla targhetta.
- **I manuali del costruttore:** manuali di programmazione o d'uso ed elenchi dei codici G, M e T del costruttore della macchina o del controllo numerico, in PDF o come link.
- **Cosa accetta il proprio controllo numerico**, con parole proprie. Per esempio: "va in allarme con G21", "vuole Z0 prima della filettatura", "gli archi richiedono R, non I/J".
- **I messaggi di allarme esatti**, e la riga che ha causato ciascuno di essi.
- **I risultati del taglio a vuoto e del dry run** dei programmi CamCraft che vi inviamo.
- **I dati della propria macchina:** corse, gamma di velocità del mandrino, capacità del cambio utensili, disposizione degli assi rotativi, altezze delle guide.

**Si prega di non condividere:**

- Programmi creati con altri software CAM.
- File di post processor di altri prodotti CAM.
- Schermate o documenti di altri software CAM.
- Qualsiasi materiale coperto da un NDA, o file che non si è autorizzati a trasmettere.

CamCraft è sviluppato con metodo clean-room. Può imparare dai documenti del costruttore della macchina e dal comportamento della vostra macchina. Non impara mai dal codice o dall'output di un altro prodotto CAM.

Inviare il materiale al [Discord di CamCraft](https://discord.gg/bBWjkAgX5), oppure aprire una issue su [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Parole che sentirete

Questi termini si trovano anche nel [glossario](@/guide/reference/glossary.md).

| Termine | Significato |
|---|---|
| **STEP** (`.step`, `.stp`) | Il formato neutro per modelli 3D che la maggior parte dei programmi CAD e CAM è in grado di leggere. |
| **File nativo** (`.f3d`, `.sldprt`) | Il file proprio di un programma CAD, con la sua cronologia modificabile delle feature. |
| **Dutchman** | Un convertitore da file CAD nativi a design SolidCraft. |
| **`.sc`** | Un file di design SolidCraft. CamCraft lo apre direttamente. |
| **Dati CL** | Cutter location (posizione dell'utensile): l'elenco neutro delle posizioni utensile che il CAM genera prima di qualsiasi post. |
| **G-code** | Il programma di testo che il controllo numerico esegue, un movimento o comando per riga. |
| **Dialetto** | La variante di G-code di un determinato controllo numerico. Due controlli numerici possono non concordare sulla stessa parola. |
| **Work offset** (`G54` e altri) | Dove si trova il punto zero del pezzo sulla tavola, impostato dall'operatore sulla macchina. |
| **Correzione lunghezza utensile e raggio** (`H`, `D`) | La lunghezza e il raggio misurati di un utensile, memorizzati nel controllo numerico sotto il suo numero utensile. |
| **Numero di tasca (nel cambio utensili) o numero utensile** | Il numero `T` richiamato dal programma. Deve corrispondere all'utensile caricato in quella posizione sulla macchina. |
| **Blocco singolo** | Il controllo numerico esegue una riga, poi attende. È il modo sicuro per avanzare passo passo in un programma nuovo. |
| **Dry run o taglio a vuoto** | Eseguire il programma senza tagliare, per trovare in sicurezza allarmi e movimenti errati. |

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
