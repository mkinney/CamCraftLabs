> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Brother HS-70A postprozesatzailea probatzea

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

`brother-hs-wire.cps` postprozesatzailea ("Brother HS Wire EDM") eta `brother-hs70a.mch` makina-fitxategia ("Brother HS-70A") Brother-en eskuliburuetatik abiatuta idatzi dira, ez martxan dagoen kontrol batetik abiatuta (#7518). Oraindik inork ez du haien irteera HS-70A batean exekutatu. Orri honek lehen probatzaileari azaltzen dio programa modu seguruan nola egiaztatu, urratsez urrats, eta zer jakinarazi.

Iturriak eta datu bakoitzaren orrialdea hemen daude: `docs/decisions/7518-brother-hs-wire-post.md`.

## Postprozesatzaileak idazten duena

Aukera lehenetsiekin postprozesatutako 20 x 20 mm-ko puntzoi karratu bat programa hau da (erreferentziazko `crates/app/tests/golden/nc/brother-hs-wire/punch.nc` fitxategia):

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

0.165 mm-ko konpentsazioa adibideko baldintzarena da (0.25 mm-ko haria, 0.04 mm-ko tartea).

- `G92 X Y` aginduak "haria orain puntu honetan dago" esaten du. Haria zuk jartzen duzu han zikloa abiarazi aurretik (jog bidez, ertza bilatuz edo zuloa zentratuz, haria bertikal dagoela), HS-70A makinaren eragiketa-eskuliburuak mekanizazioaren hasiera-punturako azaltzen duen bezala.
- Programa gelditu egiten da (`M00`) zuk haria pasa eta baldintza karga dezazun, eta berriro gelditzen da hariaren ebaketa egin eta barruko hondakina ken dezazun.
- Ez dago `F` hitzik: baldintzak ezartzen du ebaketa-abiadura.
- Ez dago `G41` / `G42` agindurik: hariaren konpentsazioa (hariaren erradioa gehi deskarga-tartea) dagoeneko ibilbidean dago. Jarri kontrolaren konpentsazioa zero balioan, edo ez deitu konpentsazio-erregistrorik.
- Arkuak `G2` / `G3` dira, eta `I J` arkuaren hasieratik neurtzen dira.

## Lehen probaren aurretik

1. Ireki Machine editor "Brother HS-70A" makinarekin. Sartu zure makinaren X, Y, U eta V ibiltarteak. Eskuliburuek ez dituzte ematen, beraz fitxategiak ez du bat ere.
2. Ordeztu `1` eta `2` adibide-baldintzak: ezarri kontrolean kargatuko duzun baldintzaren hari-diametroa eta deskarga-tartea. Ibilbidearen konpentsazioa hariaren diametroaren erdia gehi tartea da. Adibideko zenbakiekin, piezaren neurria okerra da.
3. Postprozesatu 20 x 20 mm-ko puntzoi karratu bat (Wire Contour, Punch aldea, hasiera-puntua karratutik 10 mm kanpora) 10 mm inguruko lodiera duen hondakin-plaka lau batean.

## Urratsa 1 - egiaztatu programa kontrolaren pantailan (mugimendurik gabe)

1. Kargatu fitxategia kontrolean (nola egin jakiteko, ikus beheko galderak). Datuak babesteko giltzak OFF posizioan egon behar du programa bat kargatzeko edo editatzeko.
2. Irakurri programa PROGRAM pantailan. Begiratu alarmarik agertzen den kontrolak programa irakurtzen duenean. Idatzi alarma bakoitzaren zenbakia eta testua.
3. Aktibatu makinaren blokeoa ([M.LCK]) eta exekutatu programa MEM moduan. Ardatzak ez dira mugitzen. Egiaztatu pantaila grafikoan edo posizio-pantailan honako hauek:
   - ibilbidea 20 x 20 karratu bat da, ez 20 x 20 µm-koa, eta ez 1000 aldiz handiegia (puntu hamartarraren galdera);
   - hasiera-puntua programaren iruzkinak dioen lekuan dago;
   - programa `M00` bakoitzean gelditzen da;
   - exekuzioa `M02` aginduan amaitzen da, alarmarik gabe.
4. Desaktibatu makinaren blokeoa.

## Urratsa 2 - entsegu hutsa, haria pasatu gabe

1. Igo Z, goiko tobera plakatik ondo aldenduta egon dadin.
2. Ez pasatu haria. Eduki mekanizazio-potentzia ([ELEC]) eta ura itzalita.
3. Jarri gidak hasiera-puntuan.
4. Exekutatu programa MEM moduan aitzinapen motelarekin (dry run modua edo mahaiaren abiadurarik txikiena). `M00` bakoitzean, sakatu [START] berriro.
5. Begiratu gidek karratuari nola jarraitzen dioten. Gelditu [HOLD] bidez tobera bat brida batera hurbiltzen bada.

## Urratsa 3 - karratuaren ebaketa hondakin-material batean

1. Erabili baldintza leun bat zure baldintza-taulatik (potentzia txikia).
2. Pasatu haria hasiera-puntuan, haria bertikal dagoela.
3. Exekutatu programa. Lehen `M00` aginduan, kargatu baldintza eta sakatu [START].
4. Ebaketaren ondoren, bigarren `M00` aginduan, moztu haria eta kendu barruko hondakina.
5. Neurtu karratua. Jakinarazi neurtu duzun neurria eta erabili dituzun haria, tartea eta konpentsazioa.

## Kontrolak hitz bat onartzen ez badu probatzeko postprozesatzaile-aukerak

| Aukera | Lehenetsia | Probatu hau honako kasuan |
|---|---|---|
| Zenbaki-formatua | Puntu hamartarra (`X12.5`) | Karratua 1000 aldiz txikiegia da edo kontrolak ez du puntua onartzen: aukeratu Integer um (`X12500`) |
| Hasiera-puntua | `G92 X Y` | Kontrolak ez du `G92` onartzen: aukeratu Work offset eta ezarri pieza-zeroa kontrolean |
| Idatzi G21 / G20 | aktibatuta | Kontrolak ez du `G21` onartzen |
| Idatzi O lerroa | aktibatuta | Kontrolak ez du fitxategiko `O` lerroa onartzen |
| Baldintzaren deia | `M00` geldialdia eta ohar bat | Baieztatzen duzu `G210 U<n>` aginduak gordetako baldintza bati deitzen diola |
| Lerro-amaiera | LF | Transferentziak CR LF behar du |

## Erantzun gabeko galderak

Erantzun galdera bakoitzari issue-an edo PR-an, eta erantsi alarmaren testua, alarmarik bada.

1. HS-70A makinak puntu hamartarra irakurtzen du (`X12.5`), ala µm osoak (`X12500`)?
2. `G21` eta `G20` onartzen ditu?
3. `G92 X Y` onartzen du? Ez badu onartzen, zein kodek ezartzen du hasiera-puntua?
4. Fitxategi batean `%` eta `O` lerro bat onartzen ditu?
5. Zein kodek deitzen dio gordetako baldintza bati (`G210 U<n>`)? Ala baldintzak pantailan bakarrik ezartzen dituzue?
6. AWT erabiliz: zein M kodek pasatzen du haria (M522?) eta zein M kodek egiten du hariaren ebaketa?
7. Zein kodek aktibatzen du konikotasuna, eta zein hitzek ematen du angelua? (Postprozesatzaileak ez du konikotasunik onartzen hori jakin arte.)
8. Zuen lantegiak `G41` / `G42 H<n>` erabiltzen du (kontrolaren hari-konpentsazioa)?
9. Kontrolak `M01` onartzen du? (Postprozesatzaileak `M00` idazten du geldialdi bakoitzerako.)
10. Nola iristen dira programak kontrolera (Ethernet, RS-232C, disketea, USB)? Zein lerro-amaiera, baud-abiadura eta paritate?
11. Zein dira X, Y, U, V eta Z ibiltarteak, eta zein da gehieneko konikotasun-angelua?
12. Izkinen alaka/biribiltze funtzioa lehenespenez aktibatuta dago?

Proba amaitutakoan, jakinarazi emaitza "Machine support report" issue-inprimakiarekin.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
