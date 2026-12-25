> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Prova del postprocessore Brother HS-70A

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Il postprocessore `brother-hs-wire.cps` ("Brother HS Wire EDM") e il file macchina `brother-hs70a.mch` ("Brother HS-70A") sono scritti in base ai manuali Brother, non a partire da un controllo numerico in funzione (#7518). Nessuno ha ancora eseguito il loro output su una HS-70A. Questa pagina spiega al primo collaudatore come controllare il programma in sicurezza, passo per passo, e che cosa segnalare.

Le fonti e la pagina di ciascun dato sono in `docs/decisions/7518-brother-hs-wire-post.md`.

## Che cosa scrive il post

Un punzone quadrato di 20 x 20 mm, elaborato con il post usando le opzioni predefinite, è questo programma (il golden `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

L'offset di 0.165 mm è quello della condizione di esempio (filo da 0.25 mm, gap di 0.04 mm).

- `G92 X Y` dice "ora il filo si trova in questo punto". Il filo va portato lì prima dell'avvio ciclo (jog, ricerca bordo o centratura su foro, filo verticale), come descrive il manuale operativo dell'HS-70A per il punto di inizio lavorazione.
- Il programma si arresta (`M00`) per consentire di infilare il filo e caricare la condizione, e di nuovo per consentire di tagliare il filo e rimuovere lo sfrido.
- Nessuna parola `F`: la velocità di taglio è stabilita dalla condizione.
- Nessun `G41` / `G42`: l'offset del filo (raggio del filo più gap di scintillazione) è già compreso nella traiettoria. Impostare a zero l'offset del controllo numerico, oppure non richiamare un registro di offset.
- Gli archi sono `G2` / `G3` con `I J` misurati dall'inizio dell'arco.

## Prima della prima prova

1. Aprire il Machine editor su "Brother HS-70A". Inserire le corse X, Y, U e V della propria macchina. I manuali non le indicano, quindi il file non ne contiene.
2. Sostituire le condizioni di esempio `1` e `2`: impostare il diametro del filo e il gap di scintillazione della condizione che verrà caricata sul controllo numerico. L'offset della traiettoria è metà del diametro del filo più il gap. Con i numeri di esempio la dimensione del pezzo è sbagliata.
3. Elaborare con il post un punzone quadrato di 20 x 20 mm (Wire Contour, lato Punch, punto di partenza 10 mm all'esterno del quadrato) su una lamiera grossa piana di scarto spessa circa 10 mm.

## Passo 1 - controllare il programma sullo schermo del controllo numerico (nessun movimento)

1. Caricare il file nel controllo numerico (per il modo, vedere le domande più avanti). Per caricare o modificare un programma, la chiave di protezione dati deve essere su OFF.
2. Leggere il programma nella schermata PROGRAM. Verificare se compaiono allarmi quando il controllo numerico lo legge. Annotare il numero e il testo di ciascun allarme.
3. Attivare il blocco macchina ([M.LCK]) ed eseguire il programma in modalità MEM. Gli assi non si muovono. Controllare nella schermata grafica o delle posizioni che:
   - la traiettoria sia un quadrato 20 x 20, non 20 x 20 µm e non 1000 volte troppo grande (questione del punto decimale);
   - il punto di partenza sia dove indica il commento del programma;
   - il programma si arresti a ogni `M00`;
   - l'esecuzione termini su `M02` senza allarmi.
4. Disattivare il blocco macchina.

## Passo 2 - prova a vuoto con il filo non infilato

1. Alzare Z in modo che l'ugello superiore sia ben distante dalla lamiera grossa.
2. Non infilare il filo. Tenere disattivate la potenza di lavorazione ([ELEC]) e l'acqua.
3. Portare le guide sul punto di partenza.
4. Eseguire il programma in modalità MEM con un avanzamento lento (modalità dry run o la velocità più bassa della tavola). A ogni `M00` premere di nuovo [START].
5. Osservare le guide mentre seguono il quadrato. Arrestare con [HOLD] se un ugello si avvicina a una brida.

## Passo 3 - tagliare il quadrato in materiale di scarto

1. Usare una condizione leggera dalla propria tabella delle condizioni (bassa potenza).
2. Infilare il filo nel punto di partenza, con il filo verticale.
3. Eseguire il programma. Al primo `M00` caricare la condizione, quindi premere [START].
4. Dopo il taglio, al secondo `M00`, tagliare il filo e rimuovere lo sfrido.
5. Misurare il quadrato. Riportare la dimensione misurata e il filo, il gap e l'offset utilizzati.

## Opzioni del post da provare se il controllo numerico rifiuta una parola

| Opzione | Predefinito | Da provare quando |
|---|---|---|
| Formato numerico | Punto decimale (`X12.5`) | Il quadrato è 1000 volte troppo piccolo o il controllo numerico rifiuta il punto: scegliere Integer um (`X12500`) |
| Punto di partenza | `G92 X Y` | Il controllo numerico rifiuta `G92`: scegliere Work offset (origine pezzo), impostare il punto zero del pezzo sul controllo numerico |
| Scrivi G21 / G20 | attivo | Il controllo numerico rifiuta `G21` |
| Scrivi la riga O | attivo | Il controllo numerico rifiuta la riga `O` in un file |
| Richiamo della condizione | Arresto `M00` e una nota | È confermato che `G210 U<n>` richiama una condizione memorizzata |
| Fine riga | LF | Il trasferimento richiede CR LF |

## Domande aperte

Rispondere a ciascuna domanda nella issue o nella PR, con il testo dell'allarme se ce n'è uno.

1. L'HS-70A legge il punto decimale (`X12.5`) oppure i µm interi (`X12500`)?
2. Accetta `G21` e `G20`?
3. Accetta `G92 X Y`? Se no, quale codice imposta il punto di partenza?
4. Accetta `%` e una riga `O` in un file?
5. Quale codice richiama una condizione memorizzata (`G210 U<n>`)? Oppure le condizioni si impostano solo sullo schermo?
6. Con AWT: quale codice M infila il filo (M522?) e quale codice M lo taglia?
7. Quale codice attiva la conicità e quale parola indica l'angolo? (Il post rifiuta la conicità finché questo non è noto.)
8. La vostra officina usa `G41` / `G42 H<n>` (l'offset del filo del controllo numerico)?
9. Il controllo numerico accetta `M01`? (Il post scrive `M00` per ogni arresto.)
10. Come arrivano i programmi al controllo numerico (Ethernet, RS-232C, floppy, USB)? Quale fine riga, baud rate e parità?
11. Quali sono le corse X, Y, U, V e Z e l'angolo massimo di conicità?
12. La funzione di smusso/raccordo sugli spigoli è attiva per impostazione predefinita?

A prova conclusa, segnalarla con il modulo issue "Machine support report" (rapporto sul supporto macchina).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
