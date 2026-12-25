> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testning i Milling Machine Simulator 2

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Spelet Milling Machine Simulator 2 har en "Five-axis CNC mill" (femaxlig CNC-fräs): en horisontell fräs med samma uppbyggnad som en Grob G550. CamCraft har en maskinfil för den och postprocessar dess program med Fanuc-postprocessorn. Den här guiden beskriver hur du postprocessar ett program, hur du kör det i spelet första gången och vad du ska kontrollera. Arbetet är ärende #7522. Berätta där vad du ser.

CamCraft har ännu inte körts mot spelet. Betrakta varje program som otestat tills du har kört tomskärspaketet nedan.

## Maskinen

- **Maskinfil:** `Horizontal 5-axis A/B (G550-style, MMS2)` i maskinbiblioteket (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Axlar:** spindeln är horisontell, längs Z. X är horisontell, Y pekar uppåt. Bordet sitter på en svängarm (A, kring X, -45 till +225 deg). Rundmatningsbordet (B) sitter på armen och roterar utan ändläge.
- **Vid A0 B0 är bordet vänt uppåt.** B roterar då kring den vertikala linjen (Y). Vid A90 är bordsytan vänd mot spindeln.
- **Rörelseområden:** X 510, Y 825, Z 1350 mm (de värden som spelet visar).
- **Styrsystem:** G-kod av Fanuc-typ med 5-axlig styrning av verktygets centrumpunkt (`G43.4`). Programmet anger verktygsspetsen i nollpunktsförskjutningen, och styrsystemet vrider A och B och förflyttar X, Y och Z så att spetsen stannar på banan. Spelet ställer in nollpunktsförskjutningen vid A0 B0.

Värden som inte är kända är märkta EXAMPLE i maskinfilen, eller anges inte (se "Öppna frågor").

## Ställ upp jobbet i CamCraft

1. **Maskin:** välj `Horizontal 5-axis A/B (G550-style, MMS2)` för uppställningen. Dess postprocessor är `Fanuc`.
2. **Postprocessoralternativ:** i alternativen för Fanuc-postprocessorn (gruppen "Behavior"), ställ in **Tool offset words** på **Mounted tool**. Spelet tar längden och radien från verktyget i spindeln, så postprocessorn skriver då `G43`, `G43.4` och `G41`/`G42` utan `H`-ord och utan `D`-ord. Med det här alternativet avvisar postprocessorn slitagekompensering: spelet tillämpar hela verktygsradien. Från kommandoraden: `--option toolOffsetWords=mounted`.
3. **Nollpunktsförskjutning (arbetsstyckskoordinatsystem, WCS):** programmets X, Y och Z måste vara spelets vid A0 B0. Vrid uppställningens koordinatsystem (WCS) så att:
   - X i koordinatsystemet WCS löper längs maskinens X (från vänster till höger när du står vänd mot bordet);
   - Y i koordinatsystemet WCS pekar uppåt, ut från bordsytan (för en detalj som är modellerad med Z uppåt är WCS Y modellens +Z);
   - Z i koordinatsystemet WCS pekar från detaljen mot spindeln (horisontellt).

   Kontrollera koordinatsystemets (WCS) axelkors i visningsfönstret innan du postprocessar. En detaljs översida nås då vid A90. En 3-axlig operation vid A0 B0 skär den sida av detaljen som är vänd mot spindeln.
4. **Origo:** lägg origo för koordinatsystemet (WCS) på B-axeln (rundmatningsbordets centrum) där det går, till exempel i centrum av detaljämnets översida. CamCrafts egen indexeringskontroll förutsätter att A- och B-linjerna går genom origo. Utdata för `G43.4` beror inte på det: spelet håller spetsen i förhållande till den nollpunktsförskjutning som du ställer in.

## Postprocessa

Postprocessa som vanligt och spara programmet som en `.nc`-fil. Programmet:

- börjar med `%` och ett `O`-nummer, och skriver `G21` (mm);
- aktiverar `G43.4` före den första lutade förflyttningen och skriver A och B i `G00`/`G01`-block; matningen anges i mm/min (`G94`);
- skriver maskinens A- och B-vinklar (positivt A vrider bordsytan mot spindeln, se "Öppna frågor");
- låter B gå förbi 360 deg: B tar den kortaste vägen från föregående vinkel, så ett stick över B 180 fortsätter till 190, inte tillbaka till -170;
- mellan operationer lyfter Z med `G91 G28 Z0` och vrider tillbaka A och B till nollpunkten. När B då står på 270 eller 360 vrider den tillbaka lika mycket vid det lyfta Z.

CamCraft vägrar att postprocessa följande, och meddelandet namnger det:

- ett A utanför -45..225 deg;
- en skärrörelse som skulle vrida A eller B mycket mer än dess verktygsaxel ändras. Detta händer nära A90, där B saknar betydelse: om en bana går över bordets centrumlinje med verktyget längs den, måste B vridas ett halvt varv där. Dela banan eller luta verktyget bort från lodlinjen;
- en lutad fast cykel (`G81`-`G89` under `G43.4`).

## Läs in det i spelet

Kopiera `.nc`-filen till den mapp som spelet läser sina program från och öppna den i den femaxliga fräsen. Spelet visar blocken på sin skärm.

## Det första säkra testet: tomskärspaketet

Använd först programmen i `docs/tester-kits/horizontal-ab-5axis-mms2/`. De håller spetsen minst 10 mm från en 100 mm kub och skär aldrig. Läs mappens README för att se vad varje program gör.

1. Placera en 100 mm kub på bordet, centrerad på B-axeln. Använd ett verktyg med högst 10 mm diameter och 80 mm längd.
2. Vid A0 B0, ställ in G54 i centrum av kubens översida. **Vid första körningen, ställ in G54 Y 100 mm högre än ytan.** Allt körs då 100 mm ovanför kuben.
3. Kör `indexed_faces.nc` i **enkelblock** med **låg override för matning och snabbmatning**, om spelet har dessa. Titta på varje block innan du startar nästa.
4. När den första körningen har gått bra, ställ tillbaka G54 Y på ytan och kör programmet igen. Kör sedan `tcp_cone.nc` på samma sätt.

## Vad du ska kontrollera

- **Programmet läses in.** Berätta för oss om spelet avvisar `%`, raden `O0001`, `G43 Z200.` utan `H` eller något annat block. Ange raden.
- **+A-riktningen.** Vid det första `A90.`-blocket måste bordsytan vridas mot spindeln. Om den vrids bort, stoppa: maskinfilens tecken för A är fel för spelet.
- **+B-riktningen.** I `indexed_faces.nc` för `B90.`-blocket fram den sida av kuben som låg vid +X (vid A0 B0) till spindeln. Om -X-sidan kommer fram är tecknet för B fel.
- **Styrning av verktygets centrumpunkt.** I `tcp_cone.nc` måste spetsen stanna i en punkt medan A och B vrids. I `indexed_faces.nc` måste de fyra fyrkantiga figurerna över översidan (B0, B90, B180, B-90) ligga på samma ställe på kuben.
- **B fortsätter.** B stiger till 270 i sidorna och till 360 i konen. Den får inte vända tillbaka vid 180.
- **Ingen kollision.** CamCraft har kontrollerat verktygskroppen endast mot kuben. CamCraft känner inte till formen på svängarmen, bordet eller spindelhuset. Håll uppsikt över dem när A lutar mot -45 och mot 90.

## Vad CamCraft inte kontrollerar här

- `camcraft-sim` kan inte läsa program med A- och B-ord, så simuleringen av detaljämnet körs inte på dem. Testpaketets tester kontrollerar verktygskroppen mot kuben med en egen modell.
- CamCrafts maskinkontroll bedömer A-axelns rörelseområde, de rörliga ledernas gren vid varje förflyttning samt X, Y och Z så som programmet anger dem (spetsen i nollpunktsförskjutningen). Den bedömer inte slidernas lägen under `G43.4`: spelet räknar om spetsen till slidlägen, och CamCraft vet inte var rotationsaxlarnas centrum ligger. Ett program som klarar kontrollen kan ändå nå en slidgräns i spelet.

## Öppna frågor

Besvara dem i #7522. Varje svar ändrar maskinfilen, och vissa ändrar programmet.

1. Var ligger A-axelns linje i förhållande till maskinens nollpunkt, och var ligger B-bordets centrum? Hur högt ligger bordets ovansida över B-centrum?
2. Åt vilket håll vrids bordet för +A och för +B?
3. Vilka är snabbmatningshastigheterna och den högsta matningen för X, Y, Z (mm/min) och för A och B (deg/min)?
4. Var sker verktygsbytet? Var ligger maskinens Z0: är det återdragningsläget, bort från bordet?
5. Avvisar eller ignorerar spelet ett `H`-ord vid `G43`/`G43.4` och ett `D`-ord vid `G41`/`G42`?
6. Börjar B-visningen om vid 360 deg, eller behåller den ett värde över flera varv (till exempel 720)?
7. Vilket är det högsta spindelvarvtalet, och hur många verktygsplatser finns det?
8. Accepterar spelet `%` och raden med `O`-numret i början av programmet?

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
