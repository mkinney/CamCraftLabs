> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testiranje postprocesora za Brother HS-70A

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Postprocesor `brother-hs-wire.cps` ("Brother HS Wire EDM") i datoteka stroja `brother-hs70a.mch` ("Brother HS-70A") napisani su prema Brotherovim priručnicima, a ne prema upravljačkoj jedinici u radu (#7518). Njihov izlazni program još nitko nije pokrenuo na stroju HS-70A. Ova stranica prvom ispitivaču korak po korak objašnjava kako sigurno provjeriti program i što prijaviti.

Izvori i stranica za svaki podatak navedeni su u `docs/decisions/7518-brother-hs-wire-post.md`.

## Što postprocesor zapisuje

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

Odmak od 0.165 mm odgovara oglednom režimu obrade (žica 0.25 mm, iskrišni razmak 0.04 mm).

- `G92 X Y` znači „žica sada stoji na ovoj točki“. Žicu postavljate na to mjesto prije pokretanja ciklusa (ručnim pomicanjem, traženjem ruba ili centriranjem u rupi, s okomitom žicom), kako priručnik za rukovanje strojem HS-70A opisuje za početnu točku obrade.
- Program se zaustavlja (`M00`) kako biste mogli udjenuti žicu i učitati režim obrade, a zatim ponovno kako biste mogli prerezati žicu i ukloniti otpadni komad.
- Nema riječi `F`: brzinu rezanja određuje režim obrade.
- Nema `G41` / `G42`: odmak žice (polumjer žice plus međuelektrodni razmak) već je uračunat u putanju alata. Postavite korekciju u upravljačkoj jedinici na nulu ili nemojte pozivati registar korekcije.
- Lukovi su `G2` / `G3`, a `I J` mjere se od početka luka.

## Prije prvog testa

1. Otvorite uređivač stroja za "Brother HS-70A". Unesite hodove osi X, Y, U i V svojeg stroja. Priručnici ih ne navode, pa ih datoteka nema.
2. Zamijenite ogledne režime obrade `1` i `2`: postavite promjer žice i međuelektrodni razmak režima obrade koji ćete učitati na upravljačkoj jedinici. Odmak putanje alata jednak je polovici promjera žice plus međuelektrodni razmak. S oglednim vrijednostima mjera izratka je pogrešna.
3. Postprocesorom izradite program za kvadratni žig 20 x 20 mm (Wire Contour, strana Punch, početna točka 10 mm izvan kvadrata) na ravnoj otpadnoj ploči debljine oko 10 mm.

## Korak 1 - provjerite program na zaslonu upravljačke jedinice (bez gibanja)

1. Učitajte datoteku u upravljačku jedinicu (kako to učiniti, pogledajte u pitanjima u nastavku). Ključ za zaštitu podataka mora biti u položaju OFF da biste mogli učitati ili uređivati program.
2. Pregledajte program na zaslonu PROGRAM. Pazite na alarme dok ga upravljačka jedinica čita. Zapišite broj i tekst svakog alarma.
3. Uključite blokadu stroja ([M.LCK]) i pokrenite program u načinu rada MEM. Osi se ne pomiču. Na grafičkom zaslonu ili zaslonu položaja provjerite sljedeće:
   - putanja alata je kvadrat 20 x 20, a ne 20 x 20 µm i nije 1000 puta prevelika (pitanje decimalne točke);
   - početna točka je ondje gdje navodi komentar u programu;
   - program se zaustavlja na svakom `M00`;
   - izvođenje završava na `M02` bez alarma.
4. Isključite blokadu stroja.

## Korak 2 - probni rad bez rezanja, bez udjenute žice

1. Podignite os Z tako da gornja mlaznica bude dovoljno daleko od ploče.
2. Nemojte udijevati žicu. Strujno napajanje obrade ([ELEC]) i vodu držite isključenima.
3. Postavite vodilice na početnu točku.
4. Pokrenite program u načinu rada MEM s malim posmakom (način probnog rada bez rezanja ili najmanja brzina stola). Na svakom `M00` ponovno pritisnite [START].
5. Promatrajte kako vodilice opisuju kvadrat. Zaustavite tipkom [HOLD] ako se mlaznica približi stezaljci.

## Korak 3 - izrežite kvadrat u otpadnom materijalu

1. Upotrijebite blagi režim obrade iz vlastite tablice režima (mala snaga).
2. Udjenite žicu u početnoj točki, sa žicom u okomitom položaju.
3. Pokrenite program. Na prvom `M00` učitajte režim obrade, a zatim pritisnite [START].
4. Nakon reza, na drugom `M00`, prerežite žicu i uklonite otpadni komad.
5. Izmjerite kvadrat. Prijavite izmjerenu mjeru te žicu, iskrišni razmak i odmak koje ste upotrijebili.

## Opcije postprocesora koje treba isprobati ako upravljačka jedinica odbije neku riječ

| Opcija | Zadano | Isprobajte ovo kada |
|---|---|---|
| Format brojeva | Decimalna točka (`X12.5`) | Kvadrat je 1000 puta premalen ili upravljačka jedinica odbija točku: odaberite Integer um (`X12500`) |
| Početna točka | `G92 X Y` | Upravljačka jedinica odbija `G92`: odaberite Work offset i postavite nultočku obratka na upravljačkoj jedinici |
| Zapis G21 / G20 | uključeno | Upravljačka jedinica odbija `G21` |
| Zapis retka O | uključeno | Upravljačka jedinica odbija redak `O` u datoteci |
| Pozivanje režima obrade | Zaustavljanje `M00` i napomena | Potvrdili ste da `G210 U<n>` poziva spremljeni režim obrade |
| Završetak retka | LF | Prijenos zahtijeva CR LF |

## Otvorena pitanja

Na svako pitanje odgovorite u prijavi (issue) ili PR-u i priložite tekst alarma ako ga ima.

1. Čita li HS-70A decimalnu točku (`X12.5`) ili cjelobrojne µm (`X12500`)?
2. Prihvaća li `G21` i `G20`?
3. Prihvaća li `G92 X Y`? Ako ne, koji kod postavlja početnu točku?
4. Prihvaća li `%` i redak `O` u datoteci?
5. Koji kod poziva spremljeni režim obrade (`G210 U<n>`)? Ili režime obrade postavljate samo na zaslonu?
6. S AWT-om: koji M kod udijeva žicu (M522?), a koji je M kod reže?
7. Koji kod uključuje konus i kojom se riječju zadaje kut? (Postprocesor odbija konus dok se to ne sazna.)
8. Koristi li vaša radionica `G41` / `G42 H<n>` (korekciju žice u upravljačkoj jedinici)?
9. Prihvaća li upravljačka jedinica `M01`? (Postprocesor za svako zaustavljanje zapisuje `M00`.)
10. Kako programi dolaze do upravljačke jedinice (Ethernet, RS-232C, disketa, USB)? Koji su završetak retka, brzina prijenosa (baud) i paritet?
11. Koliki su hodovi osi X, Y, U, V i Z te najveći kut konusa?
12. Je li funkcija skošenja/zaobljenja kutova zadano uključena?

Kada test bude gotov, prijavite ga putem obrasca za prijavu (issue) "Machine support report".

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
