> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testing av postprosessoren for Brother HS-70A

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Postprosessoren `brother-hs-wire.cps` ("Brother HS Wire EDM") og maskinfilen `brother-hs70a.mch` ("Brother HS-70A") er skrevet ut fra håndbøker fra Brother, ikke ut fra en styring i drift (#7518). Ingen har ennå kjørt utdataene deres på en HS-70A. Denne siden forklarer den første testeren hvordan programmet kontrolleres trygt, trinn for trinn, og hva som skal rapporteres.

Kildene og siden for hver opplysning står i `docs/decisions/7518-brother-hs-wire-post.md`.

## Hva postprosessoren skriver

Et kvadratisk stempel på 20 x 20 mm, postprosessert med standardvalgene, gir dette programmet (golden-filen `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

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

Forskyvningen på 0.165 mm kommer fra eksempelbetingelsen (tråd 0.25 mm, gnistgap 0.04 mm).

- `G92 X Y` betyr "tråden står på dette punktet nå". Du setter tråden der før syklusstart (joggkjøring, kantsøking eller hullsentrering, tråden loddrett), slik brukerhåndboken for HS-70A beskriver for startpunktet for bearbeidingen.
- Programmet stopper (`M00`) slik at du kan træ i tråden og laste inn gnistbetingelsen, og stopper igjen slik at du kan klippe tråden og fjerne utfallet.
- Ingen `F`-ord: gnistbetingelsen bestemmer skjærehastigheten.
- Ingen `G41` / `G42`: trådforskyvningen (trådradius pluss gnistgap) ligger allerede i banen. Sett forskyvningen i styringen til null, eller ikke kall opp noe forskyvningsregister.
- Buer er `G2` / `G3` med `I J` målt fra starten av buen.

## Før den første testen

1. Åpne maskinredigereren på "Brother HS-70A". Legg inn vandringene i X, Y, U og V for maskinen din. Håndbøkene oppgir dem ikke, så filen har ingen.
2. Erstatt eksempelbetingelsene `1` og `2`: angi tråddiameteren og gnistgapet for den betingelsen du skal laste inn i styringen. Forskyvningen av banen er halve tråddiameteren pluss gnistgapet. Med eksempeltallene blir målet på delen feil.
3. Postprosesser et kvadratisk stempel på 20 x 20 mm (Wire Contour, side Punch, startpunkt 10 mm utenfor kvadratet) på en flat vrakplate som er omtrent 10 mm tykk.

## Trinn 1 - kontroller programmet på skjermen til styringen (ingen bevegelse)

1. Last filen inn i styringen (se spørsmålene nedenfor for hvordan). Nøkkelen for databeskyttelse må stå på OFF for å laste inn eller redigere et program.
2. Les programmet på PROGRAM-skjermbildet. Se etter alarmer når styringen leser det. Noter alarmnummeret og teksten for hver av dem.
3. Slå på maskinlåsen ([M.LCK]) og kjør programmet i MEM-modus. Aksene beveger seg ikke. Kontroller på grafikk- eller posisjonsskjermbildet at:
   - banen er et kvadrat på 20 x 20, ikke 20 x 20 µm og ikke 1000 ganger for stor (spørsmålet om desimalpunkt);
   - startpunktet er der kommentaren i programmet sier;
   - programmet stopper ved hver `M00`;
   - kjøringen avsluttes ved `M02` uten alarm.
4. Slå av maskinlåsen.

## Trinn 2 - tørrkjøring uten at tråden er tredd i

1. Hev Z slik at den øvre dysen går godt klar av platen.
2. Ikke træ i tråden. La bearbeidingsstrømmen ([ELEC]) og vannet være avslått.
3. Sett trådførerne på startpunktet.
4. Kjør programmet i MEM-modus med lav matehastighet (tørrkjøringsmodus eller den laveste hastigheten på maskinbordet). Trykk [START] igjen ved hver `M00`.
5. Følg med på at trådførerne følger kvadratet. Stopp med [HOLD] hvis en dyse kommer nær en klemme.

## Trinn 3 - skjær kvadratet i vrakmateriale

1. Bruk en skånsom gnistbetingelse fra din egen betingelsestabell (lav effekt).
2. Træ i tråden ved startpunktet, med tråden loddrett.
3. Kjør programmet. Ved den første `M00` laster du inn gnistbetingelsen og trykker deretter [START].
4. Etter snittet, ved den andre `M00`, klipper du tråden og fjerner utfallet.
5. Mål kvadratet. Rapporter målet du fikk, og tråden, gnistgapet og forskyvningen du brukte.

## Postprosessorvalg du kan prøve hvis styringen avviser et ord

| Valg | Standard | Prøv dette når |
|---|---|---|
| Tallformat | Desimalpunkt (`X12.5`) | Kvadratet er 1000 ganger for lite, eller styringen avviser punktet: velg Integer um (`X12500`) |
| Startpunkt | `G92 X Y` | Styringen avviser `G92`: velg Work offset (nullpunktsforflytning), og sett arbeidsstykkets nullpunkt i styringen |
| Skriv G21 / G20 | på | Styringen avviser `G21` |
| Skriv O-linjen | på | Styringen avviser `O`-linjen i en fil |
| Kall av gnistbetingelse | `M00`-stopp og en merknad | Du bekrefter at `G210 U<n>` kaller opp en lagret gnistbetingelse |
| Linjeslutt | LF | Overføringen krever CR LF |

## Åpne spørsmål

Svar på hvert spørsmål i saken eller PR-en, med alarmteksten hvis det finnes en.

1. Leser HS-70A et desimalpunkt (`X12.5`), eller heltall i µm (`X12500`)?
2. Godtar den `G21` og `G20`?
3. Godtar den `G92 X Y`? Hvis ikke, hvilken kode setter startpunktet?
4. Godtar den `%` og en `O`-linje i en fil?
5. Hvilken kode kaller opp en lagret gnistbetingelse (`G210 U<n>`)? Eller setter du betingelser bare på skjermen?
6. Med AWT: hvilken M-kode trer i tråden (M522?), og hvilken M-kode klipper den?
7. Hvilken kode slår på konisk skjæring, og hvilket ord angir vinkelen? (Postprosessoren avviser konisk skjæring inntil dette er kjent.)
8. Bruker verkstedet ditt `G41` / `G42 H<n>` (trådforskyvningen i styringen)?
9. Godtar styringen `M01`? (Postprosessoren skriver `M00` for hver stopp.)
10. Hvordan overføres programmer til styringen (Ethernet, RS-232C, diskett, USB)? Hvilken linjeslutt, baudrate og paritet?
11. Hva er slaglengdene i X, Y, U, V og Z, og den største vinkelen for konisk skjæring?
12. Er funksjonen for fas/avrunding av hjørner slått på som standard?

Når testen er ferdig, rapporterer du den med saksskjemaet "Machine support report".

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
