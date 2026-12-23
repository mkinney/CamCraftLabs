+++
title = "Lavorazione indicizzata: 3+1 e 3+2"
description = "Portare l'asse rotativo a un angolo fisso, poi eseguire il taglio con normali lavorazioni a 3 assi."
weight = 2
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

La lavorazione indicizzata mantiene fermi gli assi rotativi mentre l'utensile è in taglio. L'utensile o il pezzo è tenuto in un unico orientamento per l'intera lavorazione, quindi il taglio in sé è un normale lavoro a 3 assi. Si usa per più facce di uno stesso pezzo in un unico piazzamento, per raggiungere una faccia inclinata e per usare utensili più corti su elementi profondi.

CamCraft ha un unico comando per entrambi i tipi: il gruppo **Tilted plane (3+2)** in una lavorazione piana. Non è una modalità macchina separata.

## Impostazione

1. Montare un file macchina con l'asse rotativo necessario (vedere l'[elenco delle macchine fornite](@/guide/multi-axis/_index.md)).
2. Aggiungere una lavorazione piana. Accettano l'inclinazione: Fresatura a spianare, Contornatura 2D, Tasca 2D, Scanalatura, Tracciatura, Adattiva 2D, Offset 2D, Incisione, Smusso 2D e Circolare. La foratura, le lavorazioni 3D e a più assi, la tornitura, Scanalatura trocoidale, Sonda e Plasma non la prevedono.
3. Nelle sue proprietà spuntare **Tilted plane (3+2)**. Impostare **Tool axis A** e **Tool axis B** (gradi) e **Plane origin** X, Y e Z (il punto a cui è ancorato il piano di taglio, in mm nel sistema globale). Alla creazione del comando, A è limitato a -90..90 e B a -180..180; qualsiasi altro valore viene rifiutato. C è lasciato alla macchina.
4. Ogni movimento della lavorazione mantiene quell'unico orientamento. Le selezioni, gli offset e le limitazioni della lavorazione vengono letti nel piano inclinato, con gli assi X e Y propri del piano.

Ogni lavorazione ha la propria inclinazione, quindi un unico piazzamento può contenere più posizioni indicizzate: impostare un'inclinazione diversa in ogni lavorazione. La modifica dell'inclinazione è una normale modifica di parametro, che si può annullare.

**3+1** è un'inclinazione con A impostato e B a zero su una macchina con una sola tavola A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** imposta sia A sia B su una macchina con due assi rotativi (`tilthead.mch`).

## L'origine pezzo in ogni posizione indicizzata

Su una macchina con un asse rotativo a tavola, l'origine pezzo è posta nel riferimento del piazzamento e il post processor indicizzato ruota la tavola attorno alla mezzeria dell'asse rotativo. `tormach.cps` e `haas.cps` scrivono la traiettoria inclinata nel riferimento indicizzato, quindi Y0 e Z0 dell'origine pezzo devono trovarsi sulla mezzeria dell'asse A; ciascuno lo segnala in una nota alla prima posizione indicizzata. Il controllo della rotazione di indicizzazione fa la stessa ipotesi: l'origine del sistema di coordinate pezzo si trova sulla linea dell'asse rotativo. Un piazzamento la cui origine del sistema di coordinate pezzo è altrove (un primo lato con il punto zero del pezzo sulla faccia superiore del grezzo) dichiara quanto l'origine dista dal centro di rotazione, e il controllo misura da lì ([Rotazione di indicizzazione](@/guide/multi-axis/checks.md#index-swing)).

Il modo in cui una posizione indicizzata viene scritta dal post dipende dal post processor:

- `tormach.cps` scrive solo A, come `G0 A..` dopo un ritiro alla Z di sicurezza della macchina, all'inizio di una sezione. Su una faccia indicizzata non scrive alcuna parola A in un movimento di taglio. Rifiuta un'inclinazione B o C, un A oltre la corsa dichiarata, un arco in presenza di inclinazione (una traiettoria inclinata è composta da corde), un movimento che ruota A diverso da un `G0` / `G1` rettilineo e un'inclinazione su una macchina priva di un asse A attorno a X. Un A che ruota all'interno di una lavorazione viene scritto in `G93` (vedere [4 assi in continuo](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` scrive A allo stesso modo, come `G53 G0 Z` alla Z di sicurezza della macchina e poi `G0 A..` da solo, all'inizio di una sezione, con `M11` prima e `M10` dopo quando l'opzione **Use rotary brake codes** è attiva. Alla fine del programma riporta A a 0. Rifiuta un'inclinazione B o C, un A oltre la corsa dichiarata, un arco, un ciclo fisso o un movimento del tastatore con A indicizzato o in un movimento che ruota A, un A che ruota all'interno di una lavorazione su una macchina che non dichiara una velocità dell'asse A e un'inclinazione su una macchina priva di un asse A attorno a X. Un A che ruota all'interno di una lavorazione viene scritto in `G93` (vedere [4 assi in continuo](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` e `doosan-dnm.cps` con `machine.rtcp` impostato a true attivano `G43.4` e scrivono gli angoli (vedere [Macchine, cinematica e TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` supporta la lavorazione indicizzata AC tavola-tavola con dati di pivot misurati. Rifiuta il moto rotativo simultaneo. Usare la culla (trunnion) di esempio solo dopo aver sostituito le sue quote inventate con valori misurati.
- Gli altri post processor rifiutano l'inclinazione.

## Un DXF in un piazzamento 3+2

Quando un secondo piazzamento prende il grezzo dal modello e lo ruota con un allineamento del pezzo (ad esempio A -90), la vecchia faccia superiore del grezzo si trova sul fianco. `import_dxf` in quel piazzamento dispone il profilo sul piano superiore del piazzamento stesso: l'altezza è la Z più alta del grezzo ruotato nel riferimento del piazzamento, cioè la sommità del grezzo mostrata da `get_job`. Il piano deve essere piatto nel riferimento del piazzamento, quindi la rotazione è solo attorno a Z. L'origine XY e la rotazione attorno a Z sono quelle del grezzo prima dell'allineamento, quindi l'allineamento non sposta il profilo. Un grezzo da modello inclinato senza un allineamento che spieghi l'inclinazione, e un grezzo la cui sommità non ha un valore di altezza definito, vengono rifiutati con un messaggio che ne indica il nome. `import_svg`, `insert_text` e `insert_outline_text` indicano lo stesso motivo quando il grezzo non ha una sommità piatta. Un grezzo diritto e ogni normale piazzamento a 3 assi mantengono il loro posizionamento.

## Che cosa viene controllato

- Il controllo della macchina in fase di post: un'inclinazione su una macchina che non dichiara alcun asse rotativo inclinabile, un angolo fuori dalla corsa di un asse rotativo e un orientamento che l'unico asse rotativo della macchina non può raggiungere vengono ciascuno indicati per nome e bloccano il post.
- La compensazione fresa lato controllo numerico non si applica a una Contornatura 2D inclinata: scegliere **In computer**.
- Gambo dell'utensile e portautensile rispetto al pezzo e ai dispositivi portapezzo lungo i movimenti inclinati.
- La rotazione di indicizzazione: vedere [Controlli](@/guide/multi-axis/checks.md).

![Esempio non sicuro di spianatura indicizzata in CamCraft con avvisi di intacco su un pezzo rettangolare](../../../images/guide/op-indexed-3plus2.png)

**Esempio non sicuro. Non eseguire il post né la lavorazione.** La schermata mostra una traiettoria precedente di `Indexed Face1` in `examples/guide-multiaxis.camproj`. Mostra **30 avvisi di intacco**, dove la fresa penetra nella superficie di finitura protetta, e **1 avviso di primo spostamento rapido troppo basso**. Dopo un cambio utensile, il primo spostamento rapido può attraversare qualsiasi zona del grezzo. Nella schermata, il vertice più alto si trova a 11.114 mm dall'origine del piano lungo l'asse utensile inclinato e l'altezza della distanza di sicurezza è di soli 10 mm lungo tale asse.

La lavorazione salvata ora imposta la quota della distanza di sicurezza a 34 mm e Top Z a 30 mm, con una profondità di passata di 1.5 mm. Nel riferimento delle quote della lavorazione, l'angolo più alto del grezzo si trova a 31.114 mm. Il primo taglio asporta al massimo 1.114 mm di grezzo e la quota della distanza di sicurezza è al di sopra di quell'angolo. La traiettoria rigenerata presenta ancora **51 avvisi di intaccatura** dove attraversa la superficie finita protetta. La postelaborazione rifiuta il progetto finché questi avvisi rimangono.

Per un piazzamento destinato alla lavorazione, impostare la quota della distanza di sicurezza al di sopra del grezzo e di tutti i dispositivi portapezzo. Allineare il piano inclinato e la sua origine alla faccia prevista, quindi correggere la profondità di taglio e la limitazione di taglio in modo che la fresa non tocchi il modello finito protetto. Rigenerare il percorso dell'utensile e verificare che non ci siano avvisi di intaccatura o di collisione prima della postelaborazione o della lavorazione. Un programma con utensile orientato che la simulazione del grezzo segnala come "not judged" (non valutato) non ha superato una verifica di sicurezza. Vedere [Verifiche](@/guide/multi-axis/checks.md).

## Procedura: un blocco su tre lati, 3+1

Su una macchina con una tavola A (per esempio il file Tormach microARC 4).

1. Fissare il blocco sull'asse rotativo e porre l'origine pezzo sulla sua linea d'asse.
2. Op 1: tasca 2D o fresatura a spianare sulla parte superiore, senza inclinazione (A0).
3. Op 2: copiarla, spuntare **Tilted plane (3+2)**, A = 90, B = 0, e impostare l'origine del piano sul punto su quella faccia.
4. Op 3: lo stesso con A = -90.
5. Eseguire ogni lavorazione, quindi Post.

Su una tavola con un solo asse A, questo comando del piano inclinato raggiunge angoli A da -90 a 90 gradi. Per raggiungere la faccia opposta, usare un secondo piazzamento con l'allineamento del pezzo **Flip over X**. In quel piazzamento allineato usare lavorazioni piane senza piano inclinato; la combinazione dell'allineamento del piazzamento con un piano inclinato viene rifiutata.

## Procedura: un foro inclinato, 3+2

La lavorazione con punta da trapano (Drill) di CamCraft non prevede alcuna inclinazione, quindi un foro non verticale si esegue a taglio come un cerchio: su una macchina con testa inclinabile, aggiungere una lavorazione **Circular** (una tasca circolare con centro e raggio indicati), spuntare **Tilted plane (3+2)**, impostare A e B in modo che l'asse utensile corra lungo il foro, impostare l'origine del piano sul punto di ingresso del foro e impostare la profondità. Un ciclo di foratura inclinato non è implementato.

## Non implementato

- Cicli di foratura inclinati.
- La valutazione di un programma inclinato nella simulazione del grezzo: un programma con utensile orientato viene segnalato espressamente come "not judged" (non valutato), invece di essere valutato come se l'utensile fosse verticale. Le verifiche di raggiungibilità e del gambo descritte sopra vengono comunque eseguite.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
