> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Test i Milling Machine Simulator 2

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Spillet Milling Machine Simulator 2 har en "Five-axis CNC mill" (femakset CNC-fræsemaskine): en horisontal fræsemaskine opbygget som en Grob G550. CamCraft har en maskinfil til den og postprocesserer dens programmer med Fanuc-postprocessoren. Denne vejledning fortæller, hvordan De postprocesserer et program, hvordan De kører det i spillet første gang, og hvad De skal kontrollere. Arbejdet er issue #7522. Fortæl os dér, hvad De ser.

CamCraft er endnu ikke blevet afprøvet mod spillet. Betragt hvert program som uafprøvet, indtil du har kørt luftsnit-sættet nedenfor.

## Maskinen

- **Maskinfil:** `Horizontal 5-axis A/B (G550-style, MMS2)` i maskinbiblioteket (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Akser:** spindlen er vandret, langs Z. X er vandret, Y går opad. Bordet sidder på en svingarm (A, om X, -45 til +225 deg). Drejeaksebordet (B) kører med på armen og drejer uden ende.
- **Ved A0 B0 vender bordet opad.** B drejer da om den lodrette linje (Y). Ved A90 vender bordfladen mod spindlen.
- **Vandringer:** X 510, Y 825, Z 1350 mm (de tal, som spillet viser).
- **Styring:** G-kode i Fanuc-stil med 5-akset styring af værktøjets centerpunkt (`G43.4`). Programmet angiver værktøjets spids i nulpunktforskydningen, og styringen drejer A og B og flytter X, Y og Z, så spidsen bliver på banen. Spillet sætter nulpunktforskydningen ved A0 B0.

Værdier, der ikke kendes, er markeret EXAMPLE i maskinfilen eller er ikke angivet (se "Open questions" (Åbne spørgsmål)).

## Opsæt jobbet i CamCraft

1. **Maskine:** vælg `Horizontal 5-axis A/B (G550-style, MMS2)` til opspændingen. Dens post er `Fanuc`.
2. **Postindstilling:** i indstillingerne for Fanuc-posten (gruppen "Behavior") skal du sætte **Tool offset words** til **Mounted tool**. Spillet tager længden og radius fra værktøjet i spindlen, så posten skriver da `G43`, `G43.4` og `G41`/`G42` uden `H`-ord og uden `D`-ord. Med denne indstilling afviser posten slidkorrektur: spillet anvender den fulde værktøjsradius. Fra kommandolinjen: `--option toolOffsetWords=mounted`.
3. **Nulpunktforskydning (WCS):** programmets X, Y og Z skal være spillets ved A0 B0. Drej opspændingens WCS, så:
   - WCS X løber langs maskinens X (fra venstre mod højre, når du står vendt mod bordet);
   - WCS Y peger opad, ud af bordfladen (for en maskindel modelleret med Z opad er WCS Y modellens +Z);
   - WCS Z peger fra maskindelen mod spindlen (vandret).

   Kontrollér WCS-akserne i viewporten, før du poster. En maskindels overside nås da ved A90. En 3-akset operation ved A0 B0 laver snit i den flade på maskindelen, der vender mod spindlen.
4. **Referencepunkt:** læg WCS-referencepunktet på B-aksen (centrum af drejeaksebordet), hvor du kan, for eksempel i centrum af råemnets overside. CamCrafts eget indekseringstjek forudsætter, at A- og B-linjerne går gennem referencepunktet. `G43.4`-outputtet afhænger ikke af det: spillet holder spidsen i forhold til den nulpunktforskydning, du sætter.

## Post

Post som normalt, og gem programmet som en `.nc`-fil. Programmet:

- begynder med `%` og et `O`-nummer og skriver `G21` (mm);
- slår `G43.4` til før den første vippede bevægelse og skriver A og B i `G00`/`G01`-blokke; tilspændingen er i mm/min (`G94`);
- skriver maskinens A- og B-vinkler (positiv A drejer bordfladen mod spindlen, se "Open questions" (Åbne spørgsmål));
- lader B gå forbi 360 deg: B tager den korteste vej fra den sidste vinkel, så et gennemløb hen over B 180 fortsætter til 190, ikke tilbage til -170;
- mellem operationerne løfter den Z med `G91 G28 Z0` og drejer A og B tilbage til nul. Når B står på 270 eller 360 på det tidspunkt, drejer den lige så meget tilbage med Z løftet.

CamCraft nægter at poste følgende og nævner det ved navn:

- et A uden for -45..225 deg;
- et snit, der ville dreje A eller B meget mere, end dets værktøjsakse ændrer sig. Det sker nær A90, hvor B ikke har nogen betydning: hvis en bane passerer hen over bordets centerlinje med værktøjet langs den, skal B dreje en halv omgang dér. Del banen, eller vip værktøjet væk fra lodret;
- en vippet fast cyklus (`G81`-`G89` under `G43.4`).

## Indlæs det i spillet

Kopiér `.nc`-filen til den mappe, som spillet læser sine programmer fra, og åbn den på den femaksede fræsemaskine. Spillet viser blokkene på sin skærm.

## Den første sikre test: luftsnit-sættet

Brug først programmerne i `docs/tester-kits/horizontal-ab-5axis-mms2/`. De holder spidsen mindst 10 mm fra en 100 mm terning og laver aldrig et snit. Læs mappens README for at se, hvad hvert program gør.

1. Sæt en 100 mm terning på bordet, centreret på B-aksen. Brug et værktøj med højst 10 mm diameter og 80 mm længde.
2. Ved A0 B0 skal du sætte G54 til centrum af terningens overside. **Ved den første kørsel skal du sætte G54 Y 100 mm højere end fladen.** Alt kører da 100 mm over terningen.
3. Kør `indexed_faces.nc` i **single block** med **lav override for både tilspænding og ilgang**, hvis spillet har disse funktioner. Hold øje med hver blok, mens den kører, før du starter den næste.
4. Når den første kørsel er god, skal du sætte G54 Y tilbage på fladen og køre programmet igen. Kør derefter `tcp_cone.nc` på samme måde.

## Det skal du kontrollere

- **Programmet indlæses.** Fortæl os, hvis spillet afviser `%`, linjen `O0001`, `G43 Z200.` uden `H` eller en hvilken som helst anden blok. Angiv linjen.
- **+A-retningen.** Ved den første `A90.`-blok skal bordfladen dreje mod spindlen. Hvis den drejer væk, så stop: A-fortegnet i maskinfilen er forkert for spillet.
- **+B-retningen.** I `indexed_faces.nc` fører `B90.`-blokken den flade på terningen, der var ved +X (ved A0 B0), hen til spindlen. Hvis -X-fladen kommer, er B-fortegnet forkert.
- **Styring af værktøjets centerpunkt.** I `tcp_cone.nc` skal spidsen blive i ét punkt, mens A og B drejer. I `indexed_faces.nc` skal de fire kvadrater oven over oversiden (B0, B90, B180, B-90) ligge på samme sted på terningen.
- **B fortsætter.** B stiger til 270 i siderne og til 360 i keglen. Den må ikke vende tilbage ved 180.
- **Ingen kollision.** CamCraft har kun kontrolleret værktøjskroppen mod terningen. Det kender ikke formen på svingarmen, bordet eller spindelhuset. Hold øje med dem, når A vipper mod -45 og mod 90.

## Det kontrollerer CamCraft ikke her

- `camcraft-sim` kan ikke læse programmer med A- og B-ord, så materialesimuleringen kører ikke på dem. Testsættets tests kontrollerer værktøjskroppen mod terningen med deres egen model.
- CamCrafts maskintjek vurderer A-vandringen, ledgrenen for hver bevægelse samt X, Y og Z, sådan som programmet angiver dem (spidsen i nulpunktforskydningen). Det vurderer ikke slædernes positioner under `G43.4`: spillet omsætter spidsen til slædepositioner, og CamCraft ved ikke, hvor drejeaksernes centre er. Et program, der består, kan stadig nå en slædegrænse i spillet.

## Åbne spørgsmål

Besvar dem på #7522. Hvert svar ændrer maskinfilen, og nogle ændrer programmet.

1. Hvor ligger A-aksens linje i forhold til maskinens nulpunkt, og hvor er B-bordets centrum? Hvor højt ligger bordets overside over B-centrummet?
2. Hvilken vej drejer bordet for +A og for +B?
3. Hvad er ilganghastighederne og den højeste tilspænding for X, Y, Z (mm/min) og for A og B (deg/min)?
4. Hvor sker værktøjsskiftet? Hvor er maskinens Z0: er det tilbagekørselspositionen, væk fra bordet?
5. Afviser eller ignorerer spillet et `H`-ord på `G43`/`G43.4` og et `D`-ord på `G41`/`G42`?
6. Starter B-visningen forfra ved 360 deg, eller beholder den en værdi over flere omgange (for eksempel 720)?
7. Hvad er det højeste spindelomdrejningstal, og hvor mange værktøjslommer er der?
8. Accepterer spillet `%` og linjen med `O`-nummeret i starten af programmet?

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
