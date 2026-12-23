+++
title = "Passare da un altro sistema CAM"
description = "Che cosa si può portare in CamCraft dal sistema CAM attuale, come portarlo e che cosa va rifatto."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

CamCraft legge i propri formati e formati neutri. Non legge i file di libreria utensili, i file di progetto né i post-processori di nessun altro sistema CAM, e nulla di quanto descritto qui glielo richiede. Si trasferiscono un pezzo e un elenco utensili in formati semplici, e si ricrea il resto. Questa pagina illustra la procedura, a cominciare dagli utensili.

## Aggiornamento a 0.26.0

CamCraft 0.26.0 salva il formato di progetto **78**. Apre i progetti meno recenti supportati e li converte al caricamento. Le build precedenti, compresa la 0.25.0, rifiutano un progetto salvato da 0.26.0. Conservare una copia precedente se un'altra persona ha ancora bisogno di una build precedente. Questa modifica di formato comprende il significato della larghezza di corda in Deburr, l'ordine di creazione dei piazzamenti e le prenotazioni di utensili memorizzate.

Generare di nuovo ogni lavorazione di **troncatura** prima di eseguire il post di un progetto meno recente. Il solco di taglio ora si trova interamente sul lato barra del piano di troncatura; per una traiettoria in cache generata in precedenza non si può eseguire il post finché non viene rigenerata.

Le versioni successive hanno modificato di nuovo il formato di progetto. Le note di rilascio elencano ogni modifica, e un CamCraft meno recente rifiuta un progetto più recente.

Per un file **STEP** senza unità di lunghezza, l'app desktop chiede se il modello è stato disegnato in **millimetri** o in **pollici**. Scegliere l'unità voluta; con Cancel non viene importato nulla. CamCraft non presume più che si tratti di millimetri. Le importazioni tramite MCP e script devono specificare `units` (`"mm"` o `"in"`). Vedere [Unità e coordinate](@/guide/reference/units-and-coordinates.md#imported-models) per le regole esistenti sulle unità e i limiti per portautensili e dispositivi portapezzo.

## Strumenti

Il percorso è questo: esportare l'elenco utensili dal sistema CAM attuale in una forma neutra (la maggior parte dei sistemi può scrivere un elenco utensili in CSV o in un foglio di calcolo), associare le sue colonne ai campi utensile di CamCraft, scrivere un file di libreria utensili di CamCraft e importarlo.

Una tabella utensili Tormach PathPilot (`.csv`) o una tabella Hurco WinMax (`.TCM`) non richiede un file di questo tipo: CamCraft la importa direttamente. Vedere [Tabelle utensili della macchina](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Il file di libreria utensili

Una libreria utensili è un file JSON nel formato `camcraft-tools` proprio di CamCraft, versione 1. L'app propone l'estensione `.camtools`; va bene anche un nome `.json`. Si presenta così:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` deve essere esattamente come indicato. `version` è 1 per questa forma semplice; CamCraft legge le versioni da 1 a 11 (un utensile con un `max_chip_load` dichiarato rende il file di versione 11). `units` è facoltativo e, se presente, deve essere `"mm"`: ogni lunghezza nel file è in millimetri, qualunque sia l'unità visualizzata dall'app. Prima di scrivere il file, convertire in millimetri le schede utensili espresse in pollici.
- Ogni utensile richiede un `name` non vuoto e univoco. Un nome ripetuto, una definizione mancante o una definizione che non supera il controllo di coerenza di CamCraft causano il rifiuto dell'intero file, con un messaggio che indica per nome l'elemento in errore; nulla viene importato a metà.
- È accettato anche un semplice elenco di oggetti `{name, definition}` senza la struttura che li racchiude.

La `definition` di un utensile contiene questi campi. Ogni campo è obbligatorio se non è indicato come facoltativo; usare `0` dove un campo non si applica al tipo di utensile:

| Campo | Significato |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, i tipi di tornitura `turning`, `groove`, `thread` e `form`, e altri; per un tipo non elencato qui, copiare la parola da un'esportazione di un utensile di quel tipo (vedere sotto). |
| `diameter` | Diametro di taglio, mm. Deve essere maggiore di 0 e al massimo 500. |
| `corner_r` | Raggio di arrotondamento sugli spigoli, mm. `0` per una fresa a candela piana; al massimo metà del diametro. |
| `tip_angle` | Angolo di punta incluso in gradi, letto dalle punte da trapano (per esempio `118`). Facoltativo, il valore predefinito è `0`. |
| `pitch` | Passo della filettatura in mm per giro, letto dai maschi per filettare. Facoltativo, il valore predefinito è `0`. |
| `flute_len` | Lunghezza delle scanalature taglienti, mm. |
| `shank_d`, `shank_len` | Diametro e lunghezza del gambo, mm. |
| `holder_d`, `holder_len` | Diametro e lunghezza del cilindro del portautensile, mm: il corpo semplificato del portautensile usato dai controlli di collisione. |
| `material_group` | Etichetta di testo del materiale a cui si riferiscono le velocità suggerite. |
| `rpm`, `feed` | Velocità di rotazione del mandrino (rpm) e avanzamento (mm/min) suggeriti. |

I campi facoltativi includono `flutes` (il numero di taglienti, letto dal suggerimento dell'avanzamento per dente) e `number` (il numero utensile del controllore; senza di esso il post scrive come numero dell'utensile la sua posizione nell'elenco).

Il modo più rapido per vedere tutti i campi di un tipo che serve è aggiungere nell'app un utensile di quel tipo, eseguire **Export library...** nella pagina **Tool library** e aprire il file; l'esportazione è un JSON formattato in modo leggibile, che si può leggere e modificare a mano.

### Un esempio pratico: da CSV a `camcraft-tools`

Si supponga che l'esportazione del proprio elenco utensili abbia questo aspetto (lunghezze in mm; i nomi delle colonne sono quelli che scrive il proprio sistema, li si associa una sola volta):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Il file CamCraft corrispondente contiene gli stessi tre utensili:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Si noti che cosa ha dovuto decidere la conversione. La colonna `stick_out` è diventata `shank_len`; le dimensioni del portautensile non sono nel CSV, quindi lo script inserisce un cilindro portautensile predefinito (qui 40 mm per 50 mm) da sostituire in seguito con i propri portautensili reali; `tip_angle` è l'angolo di punta di una punta da trapano, che il CSV non riportava, quindi lo script indica 118 gradi. Controllare ciascuno di questi valori rispetto alla propria scheda utensili.

Un breve script esegue la conversione. Si tratta di Python 3, senza pacchetti aggiuntivi:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Eseguirlo con `python convert.py tools.csv shop.camtools`. Se la propria scheda utensili è in pollici, nello script moltiplicare le lunghezze per 25.4 e gli avanzamenti (pollici al minuto) per 25.4. Controllare il risultato dello script importandolo: CamCraft rifiuta un file che non comprende e indica l'utensile e il campo che causano l'errore.

### Importazione della libreria

Nella pagina **Tool library** scegliere **Import library...** e selezionare il file. Accanto al pulsante, la scelta della modalità stabilisce che cosa fare con i nomi già presenti nel documento:

- **Add (rename duplicates)**: non sovrascrive mai. Un utensile identico a uno già presente viene saltato; un utensile con lo stesso nome ma diverso viene importato con un nuovo nome, ad esempio `Name (2)`.
- **Update same-named**: un utensile con lo stesso nome assume sul posto la definizione del file, mantenendo il proprio numero utensile; le lavorazioni che lo usano restano quindi collegate e risultano non aggiornate finché non vengono rigenerate. I nomi che mancano nel documento vengono aggiunti.
- **Replace library**: il file diventa l'intero insieme di utensili del documento. Gli utensili che mancano nel file vengono rimossi; se una lavorazione usa uno di essi, l'intera importazione viene rifiutata e non cambia nulla.

L'importazione riporta che cosa ha fatto (aggiunti, rinominati, saltati, aggiornati e, per Replace, rimossi), e ogni importazione è un singolo passo di annullamento. La stessa importazione è disponibile da script come `cam.importTools(path, "add" | "update" | "replace")`, e `cam.exportTools(path)` riscrive gli utensili del documento in un file di libreria, che è anche un comodo backup. Eseguire uno script con `camcraft-cli script`; i comandi sono elencati in `assets/scripts/cam.d.ts`.

### Portautensili

Un utensile parte con il semplice cilindro portautensile definito da `holder_d` e `holder_len`. Un utensile può anche avere un profilo del portautensile disegnato o un modello di portautensile posizionato, impostato nella sezione Body dell'editor utensili (**Import body...**). Un file di libreria contiene tali corpi sotto una chiave `body` e li importa per impostazione predefinita (`holders` è true in `cam.importTools`; passare `false` per escluderli, e il riepilogo conta allora i portautensili esclusi). Un modello di portautensile importato da un file STEP del fornitore segue gli stessi controlli di unità e posizionamento descritti nella [guida ai dispositivi portapezzo dei fornitori](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Controllare prima del taglio

Dopo l'importazione, confrontare alcuni utensili con la propria scheda utensili: diametro, lunghezza del tagliente, sporgenza e numero utensile. I numeri utensile sono la cosa più importante. Per un utensile senza `number` il post scrive come numero la sua posizione nell'elenco, e CamCraft rifiuta di generare con il post un programma in cui due utensili avrebbero lo stesso numero.

## Modelli

Caricare il pezzo con **File > Model**. STEP è il formato preferito; sono accettate anche le mesh STL e OBJ. Il modello è memorizzato in millimetri. Un file STEP che dichiara i pollici viene letto in pollici e visualizzato in millimetri, quindi controllare una quota nota rispetto al proprio disegno: se è errata di un fattore 25.4, correggere il file prima di proseguire.

Un modello STEP viene trasformato in una mesh di triangoli. Il limite di tale mesh è il budget di faccette STEP, per impostazione predefinita 30 milioni di triangoli. Un modello troppo grande per il budget viene importato ridotto, e CamCraft indica con quale precisione ne sono approssimate le superfici: i controlli rispetto a esso sono più severi, e le lavorazioni su un modello troppo grossolano per essere controllato vengono rifiutate in fase di post. Per eliminare il problema, importarlo di nuovo con un budget maggiore: impostare **STEP facet budget (next import)** nella pagina del modello prima di importare, oppure passarlo da script, `cam.import(path, name, facetBudget)`. In entrambi i casi accetta da 1 000 a 60 000 000.

## Macchine e post

Scegliere in **Setup** la macchina e il post integrati più vicini alla propria macchina; vedere [Piazzamenti](@/guide/set-up/setups.md) e [Generazione con il post](@/guide/check-and-post/posting.md). CamCraft include file macchina (`.mch`) per fresatrici generiche, un tornio e un centro di tornitura-fresatura (un tornio con utensili motorizzati), e per diverse macchine Tormach e di altre marche, oltre ai post (script `.cps`) per Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera e Fanuc Lathe. Per una macchina che non ne ha, la guida per i collaboratori [Integrazione di una macchina](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) spiega che cosa registra un file macchina e da dove provengono i suoi dati.

Il post processor del proprio sistema attuale non viene trasferito, e il suo output non va copiato. Ricreare la macchina in un file `.mch` a partire dal manuale della propria macchina, e usare o scrivere un post CamCraft. Nulla viene importato dai file macchina o dai file post di un altro sistema.

Il primo programma che CamCraft genera con il post per una macchina va collaudato come per qualsiasi nuovo post: leggere il codice G, eseguirne una prova a vuoto con il mandrino fermo e Z sollevato, ed eseguirlo blocco per blocco prima di qualsiasi taglio. Il superamento dei controlli di CamCraft non certifica che la macchina sia sicura.

## Concetti

Il proprio sistema attuale usa nomi suoi per questi concetti; quelli di CamCraft sono:

| Concetto | In CamCraft |
|---|---|
| Un fissaggio e orientamento del pezzo | Un **piazzamento**, con macchina e post propri se lo si desidera |
| Il sistema di coordinate del pezzo | L'**origine pezzo** del piazzamento, impostata da **Setup > Origin** |
| Il materiale di partenza | **Stock**, che può essere ripreso da un piazzamento precedente |
| Una fase di taglio | Una **operation**, nell'elenco del piazzamento |
| Un utensile da taglio | Un **tool** nella libreria utensili, con un numero del controllore |
| Il generatore del file NC | Un **post** (`.cps`), eseguito con i dati `.mch` della macchina |

CamCraft rifiuta di eseguire il post quando non può dimostrare che un programma è sicuro rispetto al modello, al grezzo, ai dispositivi portapezzo e ai dati macchina che conosce. Ciò può sembrare più severo di quanto si è abituati; vedere [Quando CamCraft rifiuta](@/guide/reference/refusals.md).

## Che cosa non si trasferisce

I percorsi dell'utensile e i programmi NC esistenti non vengono importati. Le lavorazioni vengono rigenerate in CamCraft a partire dal pezzo, e il programma viene generato di nuovo con il post. Avanzamenti, velocità e tutti i parametri delle lavorazioni vanno inseriti di nuovo; mentre lo si fa, tenere accanto allo schermo la vecchia scheda di piazzamento. Macchine e post vengono ricreati come descritto sopra.

## Lista di controllo per il primo lavoro

1. Installare e controllare l'app ([Installazione](@/guide/getting-started/install.md), [Primo avvio](@/guide/getting-started/first-run.md)).
2. Importare il proprio elenco utensili e confrontarlo con la propria scheda utensili.
3. Importare il pezzo e controllare una quota, compresa la sua unità di misura.
4. Impostare la macchina, il post, il grezzo e l'origine pezzo ([Piazzamenti](@/guide/set-up/setups.md)).
5. Aggiungere le lavorazioni e generarle; leggere i messaggi diagnostici.
6. Eseguire il post ([Generazione con il post](@/guide/check-and-post/posting.md)). Un rifiuto è un risultato, non un guasto: leggerlo ([Rifiuti](@/guide/reference/refusals.md)).
7. Leggere il codice G. Eseguire una prova a vuoto con il mandrino fermo e Z sollevato, quindi eseguire blocco per blocco sul controllo numerico prima di tagliare il materiale.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
