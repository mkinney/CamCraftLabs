> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testning av Brother HS-70A-posten

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Posten `brother-hs-wire.cps` ("Brother HS Wire EDM") och maskinfilen `brother-hs70a.mch` ("Brother HS-70A") är skrivna från Brother-manualer, inte från ett styrsystem som körs (#7518). Ingen har ännu kört deras utdata på en HS-70A. Den här sidan talar om för den första testaren hur programmet kontrolleras säkert, steg för steg, och vad som ska rapporteras.

Källorna och sidan för varje faktum finns i `docs/decisions/7518-brother-hs-wire-post.md`.

## Vad posten skriver

En fyrkantig stans 20 x 20 mm, postad med standardalternativen, är detta program (den gyllene `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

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

Offsetet på 0.165 mm är exempelvillkoret (0.25 mm tråd, 0.04 mm gap).

- `G92 X Y` säger "the wire stands on this point now" (tråden står på den här punkten nu). Placera tråden där före cykelstart (jog, kantsökning eller hålcentrering, tråden vertikal), som drifthandboken för HS-70A beskriver för bearbetningens startpunkt.
- Programmet stannar (`M00`) så att du kan träda tråden och ladda villkoret, och igen så att du kan skära av tråden och ta bort kärnan.
- Inget `F`-ord: villkoret anger skärhastigheten.
- Inget `G41` / `G42`: trådoffsetet (trådradie plus gnistgap) ligger redan i banan. Sätt styrsystemets offset till noll, eller anropa inte ett offsetregister.
- Bågar är `G2` / `G3` med `I J` mätt från bågens start.

## Före första testet

1. Öppna Machine editor på "Brother HS-70A". Ange X-, Y-, U- och V-rörelseområdena för din maskin. Handböckerna anger dem inte, så filen har inga.
2. Ersätt exempelvillkoren `1` och `2`: ställ in tråddiametern och gnistgapet för det villkor som du laddar i styrsystemet. Banans offset är halva tråddiametern plus gapet. Med exempeltalen blir detaljstorleken fel.
3. Posta en fyrkantig stans 20 x 20 mm (trådkontur, sida Punch, startpunkt 10 mm utanför den fyrkantiga) på en plan skrotplatta cirka 10 mm tjock.

## Steg 1 - kontrollera programmet på styrsystemets skärm (ingen rörelse)

1. Ladda filen i styrsystemet (se frågorna nedan för hur). Dataskyddsnyckeln måste stå på OFF för att ladda eller redigera ett program.
2. Läs programmet på PROGRAM-skärmen. Leta efter larm när styrsystemet läser det. Skriv ned larmnumret och texten för varje larm.
3. Slå på maskinlås ([M.LCK]) och kör programmet i MEM-läge. Axlarna rör sig inte. Kontrollera på grafik- eller positionsskärmen att:
   - banan är fyrkantig 20 x 20, inte 20 x 20 µm och inte 1000 gånger för stor (decimalpunktsfrågan);
   - startpunkten är där programkommentaren säger;
   - programmet stannar vid varje `M00`;
   - körningen slutar vid `M02` utan larm.
4. Slå av maskinlås.

## Steg 2 - torrkörning utan trädd tråd

1. Höj Z så att det övre munstycket är väl fritt från plattan.
2. Träd inte tråden. Håll bearbetningseffekten ([ELEC]) och vattnet avstängda.
3. Sätt trådstyrningarna på startpunkten.
4. Kör programmet i MEM-läge med långsam matning (torrkörningsläge eller bordets lägsta hastighet). Vid varje `M00` trycker du på [START] igen.
5. Iaktta hur trådstyrningarna följer fyrkanten. Stanna med [HOLD] om ett munstycke kommer nära en klämma.

## Steg 3 - skär den fyrkantiga i skrot

1. Använd ett milt villkor från din egen villkorstabell (låg effekt).
2. Träd tråden vid startpunkten, tråden vertikal.
3. Kör programmet. Vid det första `M00` laddar du villkoret och trycker sedan på [START].
4. Efter skäret, vid det andra `M00`, skär av tråden och ta bort kärnan.
5. Mät den fyrkantiga. Rapportera måttet som du mätte och tråden, gapet och offsetet som du använde.

## Postalternativ att prova om styrsystemet vägrar ett ord

| Alternativ | Standard | Prova detta när |
|---|---|---|
| Talformat | Decimalpunkt (`X12.5`) | Den fyrkantiga är 1000 gånger för liten eller styrsystemet vägrar punkten: välj Integer um (`X12500`) |
| Startpunkt | `G92 X Y` | Styrsystemet vägrar `G92`: välj arbetsoffset, ställ in arbetsnollpunkten i styrsystemet |
| Skriv G21 / G20 | på | Styrsystemet vägrar `G21` |
| Skriv O-raden | på | Styrsystemet vägrar `O`-raden i en fil |
| Villkorsanrop | `M00`-stopp och en notis | Du bekräftar att `G210 U<n>` anropar ett lagrat villkor |
| Radslut | LF | Överföringen behöver CR LF |

## Öppna frågor

Svara vänligen på var och en i ärendet eller i PR:en, med larmtexten om det finns någon.

1. Läser HS-70A en decimalpunkt (`X12.5`), eller heltals-µm (`X12500`)?
2. Accepterar den `G21` och `G20`?
3. Accepterar den `G92 X Y`? Om inte, vilken kod ställer in startpunkten?
4. Accepterar den `%` och en `O`-rad i en fil?
5. Vilken kod anropar ett lagrat villkor (`G210 U<n>`)? Eller ställer du in villkor bara på skärmen?
6. Med AWT: vilken M-kod träder tråden (M522?) och vilken M-kod skär av den?
7. Vilken kod slår på konan, och vilket ord ger vinkeln? (Posten vägrar kona tills detta är känt.)
8. Använder din verkstad `G41` / `G42 H<n>` (styrsystemets trådoffset)?
9. Accepterar styrsystemet `M01`? (Posten skriver `M00` för varje stopp.)
10. Hur kommer programmen till styrsystemet (Ethernet, RS-232C, floppy, USB)? Vilket radslut, vilken baudhastighet och vilken paritet?
11. Vilka är X-, Y-, U-, V- och Z-slagen, och konans maximala vinkel?
12. Är funktionen för hörnfas/rundning på som standard?

När testet är klart, rapportera det med ärendeformuläret "Machine support report".

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=sv&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=sv&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
