> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Test af Brother HS-70A-postprocessoren

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Postprocessoren `brother-hs-wire.cps` ("Brother HS Wire EDM") og maskinfilen `brother-hs70a.mch` ("Brother HS-70A") er skrevet ud fra Brothers manualer, ikke ud fra en styring i drift (#7518). Ingen har endnu kørt deres output på en HS-70A. Denne side fortæller den første tester, hvordan programmet kontrolleres sikkert, trin for trin, og hvad der skal rapporteres.

Kilderne og sidetallet for hver oplysning står i `docs/decisions/7518-brother-hs-wire-post.md`.

## Hvad postprocessoren skriver

Et kvadratisk stempel på 20 x 20 mm, postprocesseret med standardindstillingerne, giver dette program (golden-filen `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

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

Forskydningen på 0.165 mm svarer til eksempelskærebetingelsen (0.25 mm tråd, 0.04 mm gnistgab).

- `G92 X Y` betyder "tråden står nu på dette punkt". De placerer tråden dér før cyklusstart (jog, kantsøgning eller hulcentrering, tråden lodret), som HS-70A-betjeningsmanualen beskriver for bearbejdningens startpunkt.
- Programmet stopper (`M00`), så De kan isætte tråden og indlæse skærebetingelsen, og igen, så De kan klippe tråden over og fjerne udfaldsstykket.
- Intet `F`-ord: skærebetingelsen bestemmer skærehastigheden.
- Ingen `G41` / `G42`: trådforskydningen (trådradius plus gnistgab) er allerede indregnet i banen. Sæt styringens forskydning til nul, eller undlad at kalde et offsetregister.
- Buer er `G2` / `G3` med `I J` målt fra buens start.

## Før den første test

1. Åbn maskineditoren for "Brother HS-70A". Indtast Deres maskines vandringer for X, Y, U og V. Manualerne angiver dem ikke, så filen indeholder ingen.
2. Erstat eksempelskærebetingelserne `1` og `2`: angiv tråddiameteren og gnistgabet for den skærebetingelse, De vil indlæse på styringen. Baneforskydningen er den halve tråddiameter plus gnistgabet. Med eksempeltallene bliver maskindelens mål forkert.
3. Postprocessér et kvadratisk stempel på 20 x 20 mm (Wire Contour, side Punch, startpunkt 10 mm uden for kvadratet) på en plan kasseret plade, der er ca. 10 mm tyk.

## Trin 1 - kontrollér programmet på styringens skærm (ingen bevægelse)

1. Indlæs filen i styringen (se spørgsmålene nedenfor om hvordan). Databeskyttelsesnøglen skal stå på OFF for at indlæse eller redigere et program.
2. Læs programmet på PROGRAM-skærmen. Hold øje med alarmer, når styringen læser det. Notér alarmnummeret og teksten for hver.
3. Slå maskinlåsen ([M.LCK]) til, og kør programmet i MEM-tilstand. Akserne bevæger sig ikke. Kontrollér på grafik- eller positionsskærmen, at:
   - banen er et kvadrat på 20 x 20, ikke 20 x 20 µm og ikke 1000 gange for stor (spørgsmålet om decimalpunktum);
   - startpunktet er dér, hvor programkommentaren angiver;
   - programmet stopper ved hver `M00`;
   - kørslen slutter ved `M02` uden alarm.
4. Slå maskinlåsen fra.

## Trin 2 - tørkørsel uden isat tråd

1. Hæv Z, så den øverste dyse går helt fri af pladen.
2. Isæt ikke tråden. Hold bearbejdningsstrømmen ([ELEC]) og vandet slået fra.
3. Placér trådførene på startpunktet.
4. Kør programmet i MEM-tilstand med langsom tilspænding (tørkørselstilstand eller den laveste bordhastighed). Tryk på [START] igen ved hver `M00`.
5. Hold øje med, at trådførene følger kvadratet. Stop med [HOLD], hvis en dyse kommer tæt på et spændejern.

## Trin 3 - snit af kvadratet i et kasseret emne

1. Brug en skånsom skærebetingelse fra Deres egen tabel over skærebetingelser (lav effekt).
2. Isæt tråden ved startpunktet, med tråden lodret.
3. Kør programmet. Ved den første `M00` indlæser De skærebetingelsen og trykker derefter på [START].
4. Efter snittet klipper De tråden over ved den anden `M00` og fjerner udfaldsstykket.
5. Mål kvadratet. Rapportér det mål, De har målt, samt den tråd, det gnistgab og den forskydning, De har brugt.

## Postindstillinger, der kan prøves, hvis styringen afviser et ord

| Indstilling | Standard | Prøv dette, når |
|---|---|---|
| Talformat | Decimalpunktum (`X12.5`) | Kvadratet er 1000 gange for lille, eller styringen afviser punktummet: vælg Integer um (`X12500`) |
| Startpunkt | `G92 X Y` | Styringen afviser `G92`: vælg Work offset (nulpunktforskydning), og indstil emnets nulpunkt på styringen |
| Skriv G21 / G20 | til | Styringen afviser `G21` |
| Skriv O-linjen | til | Styringen afviser `O`-linjen i en fil |
| Kald af skærebetingelse | `M00`-stop og en bemærkning | De får bekræftet, at `G210 U<n>` kalder en gemt skærebetingelse |
| Linjeafslutning | LF | Overførslen kræver CR LF |

## Åbne spørgsmål

Besvar venligst hvert spørgsmål i issuet eller PR'en, med alarmteksten, hvis der er en.

1. Læser HS-70A et decimalpunktum (`X12.5`) eller heltal i µm (`X12500`)?
2. Accepterer den `G21` og `G20`?
3. Accepterer den `G92 X Y`? Hvis ikke, hvilken kode sætter så startpunktet?
4. Accepterer den `%` og en `O`-linje i en fil?
5. Hvilken kode kalder en gemt skærebetingelse (`G210 U<n>`)? Eller indstiller I skærebetingelser kun på skærmen?
6. Med AWT: hvilken M-kode isætter tråden (M522?), og hvilken M-kode klipper den over?
7. Hvilken kode slår konicitet til, og hvilket ord angiver vinklen? (Postprocessoren afviser konicitet, indtil dette er kendt.)
8. Bruger jeres værksted `G41` / `G42 H<n>` (styringens trådforskydning)?
9. Accepterer styringen `M01`? (Postprocessoren skriver `M00` for hvert stop.)
10. Hvordan overføres programmer til styringen (Ethernet, RS-232C, diskette, USB)? Hvilken linjeafslutning, baudrate og paritet?
11. Hvad er slaglængderne for X, Y, U, V og Z, og den maksimale konicitetsvinkel?
12. Er funktionen til affasning/afrunding af hjørner slået til som standard?

Når testen er udført, skal den rapporteres med issue-formularen "Machine support report".

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
