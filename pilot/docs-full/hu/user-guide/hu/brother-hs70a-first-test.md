> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# A Brother HS-70A posztprocesszor tesztelése

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A `brother-hs-wire.cps` posztprocesszor ("Brother HS Wire EDM") és a `brother-hs70a.mch` gépfájl ("Brother HS-70A") a Brother kézikönyvei alapján készült, nem egy működő vezérlő alapján (#7518). A kimenetüket még senki sem futtatta HS-70A gépen. Ez az oldal lépésről lépésre leírja az első tesztelőnek, hogyan ellenőrizheti biztonságosan a programot, és mit jelentsen.

A források és az egyes adatok oldalszáma itt található: `docs/decisions/7518-brother-hs-wire-post.md`.

## Mit ír ki a posztprocesszor

Egy 20 x 20 mm-es négyzetes bélyeg az alapértelmezett beállításokkal posztprocesszálva a következő programot adja (a `crates/app/tests/golden/nc/brother-hs-wire/punch.nc` referenciafájl):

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

A 0.165 mm-es eltolás a példa paraméterkészletből adódik (0.25 mm-es huzal, 0.04 mm-es rés).

- A `G92 X Y` jelentése: „a huzal most ezen a ponton áll”. A huzalt a ciklusindítás előtt Önnek kell oda állítania (kézi mozgatással, élkereséssel vagy furatközpontosítással, függőleges huzallal), ahogy a HS-70A kezelési kézikönyve a megmunkálás kezdőpontjára leírja.
- A program megáll (`M00`), hogy befűzhesse a huzalt és betölthesse a paraméterkészletet, majd még egyszer, hogy elvághassa a huzalt és eltávolíthassa a hulladékdarabot.
- Nincs `F` szó: a vágási sebességet a paraméterkészlet határozza meg.
- Nincs `G41` / `G42`: a huzaleltolás (huzalsugár plusz szikrarés) már benne van a pályában. Állítsa a vezérlő eltolását nullára, vagy ne hívjon eltolási regisztert.
- Az ívek `G2` / `G3` utasítások, az `I J` értékek az ív kezdőpontjától mérve.

## Az első teszt előtt

1. Nyissa meg a gépszerkesztőben a "Brother HS-70A" gépet. Adja meg a saját gépe X, Y, U és V mozgástartományát. A kézikönyvek nem adják meg ezeket, ezért a fájlban nincsenek benne.
2. Cserélje le a `1` és `2` példa paraméterkészletet: adja meg annak a paraméterkészletnek a huzalátmérőjét és szikraréset, amelyet a vezérlőn be fog tölteni. A pálya eltolása a huzalátmérő fele plusz a rés. A példaértékekkel az alkatrész mérete hibás lesz.
3. Posztprocesszáljon egy 20 x 20 mm-es négyzetes bélyeget (Wire Contour, azaz huzalkontúr, oldal: Punch, kezdőpont 10 mm-re a négyzeten kívül) egy kb. 10 mm vastag, sík hulladéklemezen.

## Az 1. lépés - a program ellenőrzése a vezérlő képernyőjén (mozgás nélkül)

1. Töltse be a fájlt a vezérlőbe (a módjáról lásd az alábbi kérdéseket). Program betöltéséhez vagy szerkesztéséhez az adatvédelmi kulcsnak OFF állásban kell lennie.
2. Olvassa végig a programot a PROGRAM képernyőn. Figyelje, jelez-e riasztást a vezérlő a program beolvasásakor. Írja fel mindegyik riasztás számát és szövegét.
3. Kapcsolja be a gépreteszelést ([M.LCK]), és futtassa a programot MEM módban. A tengelyek nem mozognak. Ellenőrizze a grafikus vagy a pozícióképernyőn, hogy:
   - a pálya egy 20 x 20-as négyzet, nem 20 x 20 µm-es, és nem 1000-szer nagyobb a kelleténél (a tizedespont kérdése);
   - a kezdőpont ott van, ahol a program megjegyzése írja;
   - a program minden `M00` utasításnál megáll;
   - a futás riasztás nélkül ér véget az `M02` utasításnál.
4. Kapcsolja ki a gépreteszelést.

## A 2. lépés - szárazfutás befűzetlen huzallal

1. Emelje meg a Z tengelyt úgy, hogy a felső fúvóka jóval a lemez fölött legyen.
2. Ne fűzze be a huzalt. A megmunkálóáram ([ELEC]) és a víz maradjon kikapcsolva.
3. Állítsa a huzalvezetőket a kezdőpontra.
4. Futtassa a programot MEM módban lassú előtolással (szárazfutás módban vagy a legkisebb asztalsebességgel). Minden `M00` utasításnál nyomja meg újra a [START] gombot.
5. Figyelje, ahogy a huzalvezetők bejárják a négyzetet. Ha egy fúvóka leszorító közelébe ér, állítsa meg a [HOLD] gombbal.

## A 3. lépés - a négyzet kivágása hulladékanyagból

1. Használjon kíméletes paraméterkészletet a saját paramétertáblázatából (kis teljesítmény).
2. Fűzze be a huzalt a kezdőpontban, függőleges huzallal.
3. Futtassa a programot. Az első `M00` utasításnál töltse be a paraméterkészletet, majd nyomja meg a [START] gombot.
4. A fogás után, a második `M00` utasításnál vágja el a huzalt, és távolítsa el a hulladékdarabot.
5. Mérje meg a négyzetet. Jelentse a mért méretet, valamint a használt huzalt, rést és eltolást.

## Kipróbálható posztprocesszor-beállítások, ha a vezérlő elutasít egy szót

| Beállítás | Alapértelmezés | Akkor próbálja ki, ha |
|---|---|---|
| Számformátum | Tizedespont (`X12.5`) | A négyzet 1000-szer kisebb a kelleténél, vagy a vezérlő elutasítja a tizedespontot: válassza az Integer um (egész µm) beállítást (`X12500`) |
| Kezdőpont | `G92 X Y` | A vezérlő elutasítja a `G92` utasítást: válassza a Work offset (nullponteltolás) beállítást, és a nullapontot a vezérlőn állítsa be |
| G21 / G20 kiírása | bekapcsolva | A vezérlő elutasítja a `G21` utasítást |
| Az O sor kiírása | bekapcsolva | A vezérlő elutasítja a fájlban az `O` sort |
| Paraméterkészlet hívása | `M00` megállás és egy megjegyzés | Megerősíti, hogy a `G210 U<n>` egy tárolt paraméterkészletet hív |
| Sorvég | LF | Az átvitelhez CR LF szükséges |

## Nyitott kérdések

Kérjük, mindegyikre válaszoljon az issue-ban vagy a PR-ben, és ha van riasztás, adja meg a szövegét is.

1. A HS-70A tizedespontos értéket (`X12.5`) vagy egész µm-t (`X12500`) olvas?
2. Elfogadja a `G21` és a `G20` utasítást?
3. Elfogadja a `G92 X Y` utasítást? Ha nem, melyik kód állítja be a kezdőpontot?
4. Elfogadja a fájlban a `%` jelet és az `O` sort?
5. Melyik kód hív meg egy tárolt paraméterkészletet (`G210 U<n>`)? Vagy a paraméterkészleteket csak a képernyőn lehet beállítani?
6. AWT esetén: melyik M kód fűzi be a huzalt (M522?), és melyik M kód vágja el?
7. Melyik kód kapcsolja be a kúpot, és melyik szó adja meg a szöget? (Amíg ez nem ismert, a posztprocesszor elutasítja a kúpot.)
8. Használja az Önök műhelye a `G41` / `G42 H<n>` utasítást (a vezérlő huzaleltolását)?
9. Elfogadja a vezérlő a `M01` utasítást? (A posztprocesszor minden megálláshoz `M00` utasítást ír.)
10. Hogyan jutnak el a programok a vezérlőhöz (Ethernet, RS-232C, hajlékonylemez, USB)? Milyen sorvég, átviteli sebesség (baud) és paritás szükséges?
11. Mekkora az X, Y, U, V és Z löket, és mekkora a legnagyobb kúpszög?
12. A sarokletörés/-kerekítés funkció alapértelmezés szerint be van kapcsolva?

Ha a teszt elkészült, jelentse a "Machine support report" issue-űrlapon.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
