> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testing i Milling Machine Simulator 2

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Spillet Milling Machine Simulator 2 har en "Five-axis CNC mill" (femakset CNC-fresemaskin): en horisontal fresemaskin med samme oppbygning som en Grob G550. CamCraft har en maskinfil for den og postprosesserer programmene til den med Fanuc-postprosessoren. Denne veiledningen forklarer hvordan du postprosesserer et program, hvordan du kjører det i spillet første gang, og hva du skal kontrollere. Arbeidet er sak #7522. Fortell oss der hva du ser.

CamCraft er ennå ikke kjørt mot spillet. Regn hvert program som ikke testet til du har kjørt settet for prøvekjøring i luft nedenfor.

## Maskinen

- **Maskinfil:** `Horizontal 5-axis A/B (G550-style, MMS2)` i maskinbiblioteket (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Akser:** spindelen er horisontal, langs Z. X er horisontal, Y går oppover. Bordet sitter på en svingarm (A, om X, -45 til +225 deg). Roteringsaksebordet (B) sitter på armen og kan dreie uten ende.
- **Ved A0 B0 vender bordet opp.** B dreier da om den vertikale linjen (Y). Ved A90 vender bordflaten mot spindelen.
- **Vandringer:** X 510, Y 825, Z 1350 mm (tallene som spillet viser).
- **Styring:** G-kode i Fanuc-stil med 5-akset styring av verktøyets senterpunkt (`G43.4`). Programmet oppgir verktøyspissen i nullpunktsforflytningen, og styringen dreier A og B og flytter X, Y og Z slik at spissen holder seg på banen. Spillet setter nullpunktsforflytningen ved A0 B0.

Verdier som ikke er kjent, er merket EXAMPLE i maskinfilen, eller er ikke oppgitt (se "Åpne spørsmål").

## Sett opp jobben i CamCraft

1. **Maskin:** velg `Horizontal 5-axis A/B (G550-style, MMS2)` for oppspenningen. Postprosessoren for den er `Fanuc`.
2. **Postalternativ:** i alternativene for Fanuc-postprosessoren (gruppen "Behavior") setter du **Tool offset words** til **Mounted tool**. Spillet henter lengden og radiusen til verktøyet i spindelen, så postprosessoren skriver da `G43`, `G43.4` og `G41`/`G42` uten `H`-ord og uten `D`-ord. Med dette alternativet nekter postprosessoren slitasjekorrigering: spillet bruker hele verktøyradiusen i sin forskyvning. Fra kommandolinjen: `--option toolOffsetWords=mounted`.
3. **Nullpunktsforflytning (WCS):** programmets X, Y og Z må være de samme som spillets ved A0 B0. Drei WCS i oppspenningen slik at:
   - WCS X går langs maskinens X (fra venstre til høyre når du står vendt mot bordet);
   - WCS Y peker opp, ut fra bordflaten (for en del modellert med Z opp er WCS Y modellens +Z);
   - WCS Z peker fra delen mot spindelen (horisontalt).

   Kontroller WCS-triaden i visningsvinduet før du kjører postprosessoren. Toppflaten på en del nås da ved A90. En 3-akset operasjon ved A0 B0 tar snitt i den flaten på delen som vender mot spindelen.
4. **Origo:** legg WCS-origoet på B-aksen (sentrum av roteringsaksebordet) der du kan, for eksempel i sentrum av toppflaten på emnet. CamCrafts egen indekskontroll forutsetter at A- og B-linjene går gjennom origo. `G43.4`-utdataene er ikke avhengige av det: spillet holder spissen i forhold til nullpunktsforflytningen du setter.

## Post

Kjør postprosessoren som vanlig og lagre programmet som en `.nc`-fil. Programmet:

- starter med `%` og et `O`-nummer, og skriver `G21` (mm);
- slår på `G43.4` før den første tiltede bevegelsen, og skriver A og B i `G00`/`G01`-blokker; matingen er i mm/min (`G94`);
- skriver maskinens A- og B-vinkler (positiv A dreier bordflaten mot spindelen, se "Åpne spørsmål");
- lar B gå forbi 360 deg: B tar den korteste veien fra forrige vinkel, så en passering over B 180 fortsetter til 190, ikke tilbake til -170;
- mellom operasjoner løfter Z med `G91 G28 Z0` og dreier A og B tilbake til null. Når B står på 270 eller 360 på det tidspunktet, dreier den like mye tilbake ved løftet Z.

CamCraft nekter å poste følgende, og nevner det ved navn:

- en A utenfor -45..225 deg;
- et snitt som ville dreie A eller B mye mer enn verktøyaksen endrer seg. Dette skjer nær A90, der B ikke har noen betydning: hvis en bane går over midtlinjen på bordet med verktøyet langs den, må B dreie en halv omdreining der. Del banen eller tilt verktøyet bort fra vertikalen;
- en tiltet fast syklus (`G81`-`G89` under `G43.4`).

## Last det inn i spillet

Kopier `.nc`-filen til mappen som spillet leser programmene sine fra, og åpne den på femaksefresemaskinen. Spillet viser blokkene på skjermen sin.

## Den første trygge testen: settet for prøvekjøring i luft

Bruk programmene i `docs/tester-kits/horizontal-ab-5axis-mms2/` først. De holder spissen minst 10 mm fra en 100 mm kube og tar aldri noe snitt. Les README-filen i den mappen for å se hva hvert program gjør.

1. Sett en 100 mm kube på bordet, sentrert på B-aksen. Bruk et verktøy med høyst 10 mm diameter og 80 mm lengde.
2. Ved A0 B0 setter du G54 til sentrum av toppflaten på kuben. **For den første kjøringen setter du G54 Y 100 mm høyere enn flaten.** Alt kjøres da 100 mm over kuben.
3. Kjør `indexed_faces.nc` i **enkeltblokk** med **lav overstyring av mating og hurtiggang**, hvis spillet har disse. Følg med på hver blokk før du starter den neste.
4. Når den første kjøringen er god, setter du G54 Y tilbake på flaten og kjører på nytt. Kjør deretter `tcp_cone.nc` på samme måte.

## Hva du skal kontrollere

- **Programmet lastes inn.** Si fra til oss hvis spillet nekter `%`, `O0001`-linjen, `G43 Z200.` uten `H`, eller en annen blokk. Oppgi linjen.
- **+A-retning.** Ved den første `A90.`-blokken må bordflaten dreie mot spindelen. Hvis den dreier bort, stopp: A-fortegnet i maskinfilen er feil for spillet.
- **+B-retning.** I `indexed_faces.nc` fører `B90.`-blokken den flaten på kuben som var ved +X (ved A0 B0), til spindelen. Hvis -X-flaten kommer, er B-fortegnet feil.
- **Styring av verktøyets senterpunkt.** I `tcp_cone.nc` må spissen holde seg i ett punkt mens A og B dreier. I `indexed_faces.nc` må de fire kvadratene over toppflaten (B0, B90, B180, B-90) ligge på samme sted på kuben.
- **B fortsetter videre.** B går opp til 270 i sidene og til 360 i kjeglen. Den må ikke snu ved 180.
- **Ingen kollisjon.** CamCraft har kontrollert verktøykroppen bare mot kuben. Det kjenner ikke formen på svingarmen, bordet eller spindelhuset. Følg med på dem når A tilter mot -45 og mot 90.

## Hva CamCraft ikke kontrollerer her

- `camcraft-sim` kan ikke lese programmer med A- og B-ord, så emnesimuleringen kjører ikke på dem. Testene i testsettet kontrollerer verktøykroppen mot kuben med sin egen modell.
- CamCrafts maskinkontroll vurderer A-vandringen, leddgrenen (hvilken løsning for maskinens ledd som brukes) for hver bevegelse, og X, Y og Z slik programmet oppgir dem (spissen i nullpunktsforflytningen). Den vurderer ikke posisjonene til sleidene under `G43.4`: spillet regner spissen om til sleideposisjoner, og CamCraft vet ikke hvor sentrene for roteringsaksene er. Et program som består kontrollen, kan likevel nå en sleidegrense i spillet.

## Åpne spørsmål

Svar på dem i #7522. Hvert svar endrer maskinfilen, og noen endrer programmet.

1. Hvor ligger A-akselinjen i forhold til maskinnull, og hvor er sentrum av B-bordet? Hvor høyt er bordtoppen over B-sentrum?
2. Hvilken vei dreier bordet for +A og for +B?
3. Hva er hurtiggangshastighetene og den høyeste matingen for X, Y, Z (mm/min) og for A og B (deg/min)?
4. Hvor skjer verktøyskiftet? Hvor er maskinens Z0: er det returposisjonen, bort fra bordet?
5. Nekter eller ignorerer spillet et `H`-ord på `G43`/`G43.4` og et `D`-ord på `G41`/`G42`?
6. Starter B-visningen på nytt ved 360 deg, eller beholder den en verdi over flere omdreininger (for eksempel 720)?
7. Hva er det høyeste turtallet, og hvor mange verktøylommer finnes det?
8. Godtar spillet `%` og linjen med `O`-nummeret i starten av programmet?

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=no&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=no&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).
