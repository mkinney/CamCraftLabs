> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testiranje postprocesora za Brother HS-70A

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Postprocesor `brother-hs-wire.cps` ("Brother HS Wire EDM") i datoteka s opisom mašine `brother-hs70a.mch` ("Brother HS-70A") napisani su prema priručnicima firme Brother, a ne prema upravljačkoj jedinici u radu (#7518). Njihov izlaz još niko nije pokrenuo na mašini za žičanu eroziju HS-70A. Ova stranica govori prvom testeru kako da sigurno, korak po korak, provjeri program i šta da prijavi.

Izvori i stranica za svaku činjenicu nalaze se u `docs/decisions/7518-brother-hs-wire-post.md`.

## Šta postprocesor zapisuje

Kvadratni žig 20 x 20 mm, obrađen postprocesorom sa zadanim opcijama, daje ovaj program (referentna datoteka `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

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

Odmak od 0.165 mm odgovara primjeru skupa parametara (žica 0.25 mm, radni zazor 0.04 mm).

- `G92 X Y` znači „žica sada stoji na ovoj tački“. Žicu tu postavljate prije starta ciklusa (ručnim pomicanjem (jog), traženjem ivice ili centriranjem u rupi, uz vertikalnu žicu), kako uputstvo za rukovanje mašinom HS-70A opisuje za početnu tačku obrade.
- Program se zaustavlja (`M00`) da biste mogli uvući žicu i učitati skup parametara, a zatim ponovo da biste mogli prerezati žicu i ukloniti otpadni komad.
- Nema riječi `F`: brzinu rezanja određuje skup parametara.
- Nema `G41` / `G42`: korekcija žice (polumjer žice plus radni zazor) već je uključena u putanju. Postavite korekciju na upravljačkoj jedinici na nulu ili ne pozivajte registar korekcije.
- Lukovi su `G2` / `G3`, pri čemu se `I J` mjeri od početka luka.

## Prije prvog testa

1. Otvorite uređivač mašine za "Brother HS-70A". Unesite hodove osa X, Y, U i V svoje mašine. Priručnici ih ne navode, pa ih datoteka nema.
2. Zamijenite primjere skupova parametara `1` i `2`: postavite promjer žice i radni zazor za skup parametara koji ćete učitati na upravljačkoj jedinici. Odmak putanje jednak je polovini promjera žice plus zazor. S brojevima iz primjera dimenzija dijela je pogrešna.
3. Obradite postprocesorom kvadratni žig 20 x 20 mm (Wire Contour, strana Punch, početna tačka 10 mm izvan kvadrata) na ravnoj otpadnoj ploči debljine oko 10 mm.

## Korak 1 - provjerite program na ekranu upravljačke jedinice (bez kretanja)

1. Učitajte datoteku u upravljačku jedinicu (kako, pogledajte pitanja u nastavku). Ključ za zaštitu podataka mora biti na OFF da bi se program mogao učitati ili uređivati.
2. Pročitajte program na ekranu PROGRAM. Pazite na alarme dok ga upravljačka jedinica čita. Zapišite broj i tekst svakog alarma.
3. Uključite zaključavanje mašine ([M.LCK]) i pokrenite program u režimu MEM. Ose se ne pomiču. Na grafičkom ekranu ili ekranu pozicija provjerite da:
   - je putanja kvadrat 20 x 20, a ne 20 x 20 µm i ne 1000 puta prevelika (pitanje decimalne tačke);
   - je početna tačka tamo gdje navodi komentar u programu;
   - se program zaustavlja na svakom `M00`;
   - se izvođenje završava na `M02` bez alarma.
4. Isključite zaključavanje mašine.

## Korak 2 - probni hod bez uvučene žice

1. Podignite Z tako da gornja mlaznica bude dovoljno udaljena od ploče.
2. Ne uvlačite žicu. Napajanje za obradu ([ELEC]) i vodu držite isključenim.
3. Postavite vodilice na početnu tačku.
4. Pokrenite program u režimu MEM sa sporim posmakom (režim probnog hoda ili najmanja brzina stola). Na svakom `M00` ponovo pritisnite [START].
5. Posmatrajte vodilice dok prate kvadrat. Zaustavite s [HOLD] ako se mlaznica približi stezi.

## Korak 3 - rezanje kvadrata u otpadnom materijalu

1. Koristite blag skup parametara iz vlastite tabele skupova parametara (mala snaga).
2. Uvucite žicu na početnoj tački, sa žicom postavljenom vertikalno.
3. Pokrenite program. Na prvom `M00` učitajte skup parametara, zatim pritisnite [START].
4. Nakon reza, na drugom `M00`, prerežite žicu i uklonite otpadni komad.
5. Izmjerite kvadrat. Prijavite izmjerenu dimenziju te žicu, zazor i odmak koje ste koristili.

## Opcije postprocesora koje treba probati ako upravljačka jedinica odbije neku riječ

| Opcija | Zadano | Probajte ovo kada |
|---|---|---|
| Format brojeva | Decimalna tačka (`X12.5`) | Kvadrat je 1000 puta premalen ili upravljačka jedinica odbija tačku: odaberite Integer um (`X12500`) |
| Početna tačka | `G92 X Y` | Upravljačka jedinica odbija `G92`: odaberite Work offset (nulta tačka radnog predmeta) i postavite nultu tačku radnog predmeta na upravljačkoj jedinici |
| Zapis G21 / G20 | uključeno | Upravljačka jedinica odbija `G21` |
| Zapis O reda | uključeno | Upravljačka jedinica odbija red `O` u datoteci |
| Pozivanje skupa parametara | Zaustavljanje `M00` i napomena | Potvrdite da `G210 U<n>` poziva pohranjeni skup parametara |
| Završetak reda | LF | Prijenos zahtijeva CR LF |

## Otvorena pitanja

Molimo odgovorite na svako pitanje u issueu ili PR-u, uz tekst alarma ako ga ima.

1. Čita li HS-70A decimalnu tačku (`X12.5`) ili cijele µm (`X12500`)?
2. Prihvata li `G21` i `G20`?
3. Prihvata li `G92 X Y`? Ako ne, koji kod postavlja početnu tačku?
4. Prihvata li `%` i `O` red u datoteci?
5. Koji kod poziva pohranjeni skup parametara (`G210 U<n>`)? Ili skupove parametara postavljate samo na ekranu?
6. Uz AWT: koji M kod uvlači žicu (M522?), a koji M kod je reže?
7. Koji kod uključuje konus i koja riječ zadaje ugao? (Postprocesor odbija konus dok se to ne sazna.)
8. Koristi li vaša radionica `G41` / `G42 H<n>` (korekciju žice na upravljačkoj jedinici)?
9. Prihvata li upravljačka jedinica `M01`? (Postprocesor zapisuje `M00` za svako zaustavljanje.)
10. Kako programi dolaze do upravljačke jedinice (Ethernet, RS-232C, disketa, USB)? Koji završetak reda, koja brzina prijenosa (baud) i koji paritet?
11. Koliki su hodovi osa X, Y, U, V i Z i najveći ugao konusa?
12. Je li funkcija skošenja/zaobljenja uglova uključena prema zadanim postavkama?

Kada test bude završen, prijavite ga pomoću obrasca za issue "Machine support report".

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
