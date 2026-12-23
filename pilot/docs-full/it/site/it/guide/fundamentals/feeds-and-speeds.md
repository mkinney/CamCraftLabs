+++
title = "Avanzamenti e velocità"
description = "Velocità di taglio, carico truciolo, impegno e assottigliamento del truciolo, e dove CamCraft li memorizza e li limita."
weight = 1
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Avanzamento e velocità sono i due numeri che decidono se un taglio è rapido, pulito e sostenibile: quanto velocemente ruota l'utensile e quanto velocemente si muove.

## I principi

La **Surface speed** (velocità di taglio) indica quanto velocemente il tagliente si sposta attraverso il materiale in corrispondenza del diametro esterno dell'utensile. Dipende dal materiale da lavorare e dal materiale dell'utensile, non dalla dimensione dell'utensile. Il **carico truciolo** (avanzamento per dente, `fz`) è la quantità di materiale che ogni tagliente asporta a ogni giro. Se è troppo basso, il tagliente sfrega invece di tagliare e si usura; se è troppo alto, lo sovraccarica.

Le due formule che li trasformano in impostazioni della macchina:

- numero di giri del mandrino: `n = Vc x 1000 / (pi x D)`, con `Vc` in m/min, `D` in mm e `n` in rpm (in unità in pollici, `n = Vc x 12 / (pi x D)` con `Vc` in piedi al minuto e `D` in pollici);
- velocità di avanzamento: `vf = fz x z x n`, con `z` pari al numero di taglienti.

**Impegno.** L'impegno radiale (`ae`, il passo laterale) indica quanta parte del diametro è lateralmente nel taglio; l'impegno assiale (`ap`, la profondità di passata) indica quanto si va in profondità. Una grande profondità assiale con un impegno radiale ridotto è il modo consueto di sfruttare l'intera lunghezza dei taglienti.

**Assottigliamento del truciolo.** Quando l'impegno radiale è inferiore a metà del diametro, ogni tagliente esce dal taglio prima di aver prodotto un truciolo a spessore pieno. Il truciolo reale è più sottile di `fz`. Per un taglio a spallamento retto il rapporto è `2 x sqrt(r - r^2)`, con `r = ae / D`. Per mantenere lo spessore del truciolo voluto con passi laterali ridotti, aumentare l'avanzamento programmato secondo l'inverso di quel rapporto. La compensazione ha un limite: con passi laterali molto ridotti il fattore cresce senza controllo, perciò viene limitato.

**Avanzamenti di penetrazione e di rampa.** La penetrazione carica l'utensile assialmente, dove una fresa a candela è più debole e i trucioli non possono uscire, quindi l'avanzamento di penetrazione è molto inferiore all'avanzamento di taglio. Un inserimento in rampa o a elica distribuisce la discesa su una traiettoria più lunga.

**Interpretare il taglio.** Un suono costante e uniforme è corretto. Uno stridio o delle vibrazioni (chatter) indicano che la velocità o l'impegno è sbagliato. I trucioli devono staccarsi come riccioli puliti e di colore uniforme. Trucioli blu o scuri nell'acciaio, oppure trucioli fusi o saldati nell'alluminio, indicano troppo calore per quell'avanzamento. Sono indizi per i primi tagli, non valori numerici.

**Una macchina meno rigida** richiede un impegno minore e un avanzamento più basso prima di richiedere una velocità più bassa. Ridurre l'impegno radiale è di solito la prima modifica.

## Che cosa fa CamCraft

Nella scheda **Feeds** di una lavorazione:

- **Spindle speed** è mostrato e modificabile in rpm, oppure come velocità di taglio riferita al diametro dell'utensile: m/min in un documento in millimetri, piedi di superficie al minuto (SFM) in uno in pollici. La velocità è memorizzata nell'utensile.
- **Feed** e **Plunge feed** sono numeri separati nella lavorazione.
- **Climb milling** è una casella di controllo (vedere [Strategia del percorso dell'utensile](@/guide/fundamentals/toolpath-strategy.md)).
- Il gruppo **Cutting data** contiene il materiale del pezzo da lavorare definito nel documento, il materiale del tagliente dell'utensile (HSS o metallo duro) e il numero di taglienti. Quando tutti e tre sono indicati, **Suggested** mostra un numero di giri e un avanzamento iniziali calcolati con le formule sopra. Nulla cambia finché non si fa clic su **Apply suggestion**, e l'applicazione è un unico passaggio annullabile.
- `camcraft-tools speeds` rifiuta un diametro utensile che sia zero, negativo, non finito o superiore a 1000 mm, e un diametro così piccolo che il numero di giri del mandrino o l'avanzamento va in overflow. In tal caso non stampa alcun valore. Il messaggio di rifiuto indica il materiale dell'utensile e il diametro. Il comando accetta un diametro maggiore di 0 e fino a 1000 mm. Anche **Suggest feeds and speeds** della libreria utensili rifiuta un diametro non maggiore di zero.
- I numeri del suggerimento provengono da una piccola tabella integrata di gruppi di materiali del pezzo da lavorare, che comprende metalli, plastiche e materiali a base di legno per fresatrici a portale (router), con valori iniziali prudenti. Sono un punto di partenza, non un limite. Il suggerimento rispetta il limite del mandrino della macchina del piazzamento. Se non è montata alcuna macchina, rispetta il limite del file macchina predefinito, che è quello rispetto al quale il post-processor verifica il piazzamento, così il numero di giri suggerito supera il post-processing. Le note lo dicono ("no machine is mounted on this setup: the post checks it against the default machine file"). La tabella non copre tutti i tipi di utensile: quando non può dare un suggerimento, lo dice indicando il tipo per nome.
- La compensazione dell'assottigliamento del truciolo viene applicata solo dove la lavorazione indica un carico di impegno ottimale. La sgrossatura adattiva (Adaptive clearing) lo fa.
- Gli utensili da tornio possono indicare una velocità di taglio costante e un avanzamento al giro; il post-processor scrive quindi la velocità di taglio costante con un limite massimo di rpm.

**Limiti imposti da CamCraft.** Il suggerimento viene limitato al campo di giri del mandrino e all'avanzamento massimo dichiarati dalla macchina montata, e ogni limitazione è indicata nel suggerimento. Indipendentemente da questo, la barriera del programma rifiuta il post-processing di una lavorazione il cui utensile gira al di sopra o al di sotto degli rpm dichiarati dalla macchina, e di una la cui potenza stimata al mandrino supera la potenza dichiarata della macchina (solo quando macchina, materiale, taglienti e impegno sono tutti indicati; CamCraft non fa alcuna affermazione a partire da un numero non indicato).

Un piazzamento che mette in rotazione il pezzo può anche dichiarare un **limite di giri del bloccaggio del pezzo** (il limite nominale dell'autocentrante o della bussola di chiusura). Con velocità di taglio costante, il limite massimo di giri diventa il più basso tra quello della macchina, quello dell'utensile e quello del bloccaggio del pezzo. Con giri costanti, una lavorazione che supera tale limite viene rifiutata con un messaggio che la nomina, e i suoi giri non vengono ridotti al limite, perché il taglio è stato pianificato a quella velocità. Questo include la tornitura su una fresatrice con il pezzo montato nel mandrino, che richiede il limite nominale della bussola di chiusura. La fresatura ordinaria non mette in rotazione il pezzo. Vedere [Piazzamenti](@/guide/set-up/setups.md) e [Bloccaggio del pezzo](@/guide/set-up/workholding.md).

CamCraft non misura il rumore né il colore del truciolo e non modella la rigidezza della macchina. Il primo taglio è il momento in cui si scopre se i valori sono adatti.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
