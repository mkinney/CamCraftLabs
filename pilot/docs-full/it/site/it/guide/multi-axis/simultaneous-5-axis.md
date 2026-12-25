+++
title = "5 assi simultanei"
description = "Swarf, flusso, contornatura e sgrossatura con l'asse utensile in movimento: anticipo, inclinazione laterale e limite di inclinazione."
weight = 4
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Nella lavorazione simultanea a 5 assi l'**asse utensile si muove rispetto al pezzo** mentre gli assi lineari seguono. La macchina può ruotare la testa, il pezzo o entrambi. CamCraft ha otto lavorazioni per questo: Contornatura a 5 assi, Parallela a 5 assi, Flusso a 5 assi, Swarf, Advanced Swarf, Sgrossatura a più assi, Contornatura a più assi e Sbavatura a più assi, tutte nel gruppo **Multi-axis**. Le impostazioni, i valori predefiniti, l'anticipo, l'inclinazione laterale, l'inclinazione massima, la funzione per evitare le collisioni del gambo e i rifiuti di ogni lavorazione sono nel riferimento [Lavorazioni a più assi](@/guide/multi-axis/operations-multiaxis.md). Questa pagina tratta ciò che quel riferimento non comprende: che cosa devono offrire la macchina e il post, i controlli e una procedura.

## Che cosa serve

- Una macchina che inclina in due direzioni: `tilthead.mch` è l'unico file fornito con due assi rotativi di inclinazione. La tavola basculante di esempio `ac-trunnion-mach4.mch` inclina con A e ruota il pezzo con C, ma il suo post `mach4.cps` rifiuta un movimento simultaneo. I file Doosan e microARC 4 hanno una sola tavola A, che può raggiungere un orientamento solo nel piano trasversale ad A; la verifica della macchina rifiuta un orientamento che non può raggiungere.
- Un post che scriva in TCP: `fanuc.cps` o `doosan-dnm.cps`. Tutti gli altri post forniti sono privi di questa modalità a 5 assi simultanei. I post Tormach e Haas supportano la lavorazione continua con l'asse A attorno a X, che è una modalità diversa. Il post Mach4 supporta solo la lavorazione AC indexata. Il post Haas scrive inoltre una sezione simultanea su una culla A B senza TCP: risolve autonomamente le posizioni dei giunti e le scrive in tempo inverso G93 (vedere [Postprocessing](@/guide/check-and-post/posting.md)).

## Checks

Vedere [Controlli](@/guide/multi-axis/checks.md). In breve: la verifica della macchina valuta i movimenti con assi orientati rispetto alla corsa degli assi rotativi, le regole di raggiungibilità con utensile inclinato valutano il gambo e il portautensile rispetto al pezzo e ai dispositivi portapezzo, e la simulazione del grezzo non valuta i programmi con assi orientati.

## Ricetta: finitura di una parete rigata con Swarf

1. Montare `tilthead.mch` con `fanuc.cps` o `doosan-dnm.cps`.
2. Importare un pezzo con una parete rigata (la parete laterale di una pala o una parete laterale conica).
3. Aggiungere **Swarf** con una fresa sferica come utensile. Lasciare a zero l'angolo di anticipo e l'inclinazione laterale, impostare Max tilt su 90 e lasciare **Stepover** vuoto, in modo che sia Cusp height a determinarlo.
4. Eseguirla. Se il modello è a doppia curvatura, il messaggio di rifiuto lo dichiara; usare invece **5-Axis Parallel**.
5. Eseguire il postprocessing, quindi leggere l'esito della verifica della macchina eseguita da CamCraft e le eventuali avvertenze prima di tagliare.

## Non implementato

- La prevenzione generale delle singolarità per configurazioni di macchina arbitrarie. Il risolutore supportato dei giunti A/B mantiene il proprio stato precedente e rifiuta i cambi di ramo durante il taglio, ma non modella la dinamica degli assi rotativi di ogni controllo numerico.
- Una simulazione completa delle collisioni del corpo macchina. Un corpo del mandrino dichiarato partecipa ai controlli dei dispositivi portapezzo; ciò non dimostra che vi sia la distanza di sicurezza per ogni testa, tavola, cavo o altro componente della macchina.
- La valutazione di un programma con assi orientati nella simulazione del grezzo.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
