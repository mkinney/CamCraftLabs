+++
title = "Plazmavágás"
description = "A Plasma Profile művelet: vágórés, fogásirány, ráállások és leállások, kis furatok, a szükséges plazmaasztal és posztprocesszor, valamint a leggyakrabban előforduló elutasítások."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a **Plasma Profile** és a **Center Punch** referenciája a [műveletek](@/guide/operations/_index.md) szalag **Plasma** csoportjában. Magukról a tartófülekről és arról, hogy egy kattintás mit választ ki, lásd azt az oldalt; arról, hogy általában mit jelent egy elutasítás, lásd: [Az elutasítások értelmezése](@/guide/reference/refusals.md).

A hosszak mm-ben (hüvelykes dokumentumban hüvelykben), az előtolások mm/min (in/min) egységben értendők.

A kék a művelet mozgását, a szaggatott narancssárga a ráállást és a visszahúzást, a szürke a munkadarabot mutatja. Ezek a vázlatok nem generált NC-pályák, és nincs méretarányuk.

## A gép, a szerszám és a posztprocesszor

**Plazmaasztal.** A Plasma Profile olyan felfogást igényel, amelynek gépe plazmaasztal, például a beépített **Tormach 1300PL**; a marógépet, az esztergát és az eszterga-maró (hajtott szerszámos) gépet a program elutasítja ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). A plazmaasztal pedig semmilyen más fajta műveletet nem fogad ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)"), azaz csak plazmaműveleteket vág.

**Pisztoly.** A szerszám egy plazmapisztoly, és az átmérője a vágórés szélessége. Minden mást a program elutasít ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); a pisztolyhoz nem tartozik fordulatszám ("a plasma torch turns no spindle - its rpm must be 0 ..."), mert a plazmapisztoly nem forgat orsót.

**Plazma-posztprocesszor.** A **Tormach PathPilot Plasma** posztprocesszor a plazmaasztalokat szolgálja ki, és csak azokat. A gépellenőrzés az X/Y mozgástartományt és az előtolást az asztalhoz méri, és elutasítja az orsóra vonatkozó szót, a döntött vagy elfordított mozgást, valamint az asztal által hordozottnál több szerszámot. A Z a pisztolyemelő: a lyukasztási magasságot és a fogásmagasságot a vezérlő állítja be, ezért a vágási mélységet és a Z mozgástartományt a program nem ellenőrzi, és a 3D előgyártmány-szimuláció pisztolynál nem fut. Az átmenő fogást ehelyett a plazmaszabályok ellenőrzik a posztprocesszálás előtti ellenőrzésnél (lásd lent).

## Plasma Profile

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![A pisztoly mozgása felülnézetben egy lyukasztási ponttól a ráállás és a lemez külső profilja mentén.](../../../operation-paths.svg#PlasmaProfile)

A Plasma Profile egy kezdőpontot és egy kilépési pontot használ. A lyukasztás annak a ráállásnak az elején van, amely a kezdőpontba érkezik. A leállás és a pisztoly kikapcsolása a kilépési pontban történik. Az olyan kijelölést, amely nem teljesíthet egy plazmaszabályt, a program elutasítja, és az üzenet megnevezi azt.

<a id="stored-torch-recipes"></a>

### Tárolt pisztolyreceptek

A plazmapisztoly anyag és pontos lemezvastagság szerint tárolhat fogásadat-recepteket. Minden recept megadja a fogás előtolását és a vágórést. Tartalmazhat ezenkívül vágási, lyukasztási és átviteli magasságot, lyukasztási késleltetést, az olvadéktócsa átugrásának százalékát és várakozási idejét, áramerősséget, ívfeszültséget, lyukasztási kapacitást és élről indítást jelző beállítást. Az üresen hagyott nem kötelező értékek a vezérlő saját táblázatát jelentik; a program nem ad meg és nem következtet ki vágási táblázatbeli értékeket.

A receptek projekten, szerszámkönyvtáron vagy MCP-szerszámdefiníción keresztül kerülhetnek be. A szerszámszerkesztő megőrzi őket, de receptszerkesztője még nincs. **A tárolt receptek még nem állítják be a műveleti paramétereket, a szerszámpályákat és a posztprocesszált kimenetet.** A műveletet vagy a vezérlő táblázatát továbbra is kifejezetten be kell állítani.

A hibás receptet a program elutasítja, és az üzenet megnevezi a szerszámot. A vastagságnak, a vágórésnek és az előtolásnak pozitívnak kell lennie. Az azonos anyagra és vastagságra vonatkozó ismétlődő bejegyzéseket a program elutasítja. A megadott lyukasztási kapacitásnál vastagabb lemez élről indítást igényel. Az anyag önmagában soha nem választ ki vastagsági receptet, és a program nem használja a legközelebbi vastagságot sem.

### Műveleti beállítások

**Mire való:** alkatrészek kivágása sík lemezből: kontúronként egy átmenő fogás, a vágórés eltolásával a hulladék oldalára, íves ráállások és leállások, a furatok az alkatrészt leválasztó külső kontúr előtt, a kis furatoknál pedig lassabb, középen lyukasztott fogás.

**Kijelölések:** a vágandó zárt kontúrok és nyitott vonalak, a Geometry lapon. Kijelölés nélkül a modell átmenő sziluettjét vágja ki. A zárt kontúrt úgy vágja, hogy a vágórés a hulladék oldalán van; a nyitott vonalat a középvonalán vágja, vágórés-oldal, ráállás és leállás nélkül.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Vágásrés szélessége | Pisztoly: a pisztoly átmérője |
| Geometry | Korrekció | In computer (eltolt pálya); vagy In control (a vezérlőben, G41/G42) |
| Geometry | Irány | Külső CW, furatok CCW; vagy Reversed: külső CCW, furatok CW |
| Magasságok | Biztonsági távolság (pisztoly kikapcsolva) | 25 az előgyártmány teteje fölött |
| Magasságok | Lemez teteje / Lemez alja | modell teteje / modell alja |
| Magasságok | Lyukasztási magasság / Fogásmagasság | Vezérlő (üres) |
| Fogások | Kis furat ez alatt | 32 |
| Fogások | Kis furat előtolása | 65 % |
| Fogások | Túlégetés | 0 |
| Fogások | Tartás tartófülekkel | ki |
| Ráállás / leállás | Ráállás hossza / Leállás hossza | 5 / 3 |
| Előtolások | Fogás előtolása / Lyukasztási késleltetés | AutoFS (üres: a vezérlő anyagtáblázata) |

**Vágórés.** A pálya a pisztoly középvonala: minden égő ívvel végzett mozgás a vágórés felével tér el az alkatrésztől a hulladék oldalán. Az **In control** az alkatrész körvonalát G41/G42 kóddal posztprocesszálja, és az eltolást a vezérlőre bízza; ehhez legalább a vágórés sugarával megegyező hosszúságú egyenes ráállások és leállások szükségesek.

**Irány.** Alapértelmezés szerint a külső kontúrok az óramutató járásával megegyezően, a furatok azzal ellentétesen futnak, így az ív merőleges éle az alkatrészre, a ferde éle pedig a hulladékra esik. A **Reversed** mindkettőt felcseréli, és a pálya ezt jelzi.

**Ráállások és leállások.** Ívek a hulladék oldalán. Ha egy ráállásnak vagy leállásnak nincs helye az alkatrész mellett, a program lerövidíti, és a pálya megnevezi azt ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). A helyet a program a teljes ráállás vagy leállás mentén, húronként vizsgálja, így a ráállás vagy leállás két pontja közé eső vékony szomszédos alkatrészt soha nem keresztezi: a ráállást vagy leállást lerövidíti, vagy ha egyik hossz sem fér el, elutasítja, és az üzenet megnevezi azt. Ugyanez a vizsgálat érvényes a vízsugaras és a lézeres ráállásokra és leállásokra, a kis furatok ráállására és a lyukasztási vonalra.

**Kis furatok.** Az a furat, amelynek átmérője kisebb, mint **Small hole below**, vagy kisebb a lemezvastagság 1.5x értékénél, a középpontja közeléből kap ráállást, nincs leállása (helyette a **Overburn** fut túl a kezdőponton), és a fogás előtolásának **Small hole feed** értékével vágja a program.

**Tartófülek.** A **Hold with tabs** **Tab width** szélességű, átvágatlan réseket hagy, amelyek az alkatrészt a lemezben tartják, hogy ne billenhessen fel a pisztolyba. Az **Automatic tabs** megadott számú tartófület, vagy osztásközönként egy-egy tartófület helyez el egyenletesen minden külső kontúr körül, az éles sarkoktól távol. Osztásköz megadásakor két tartófül között egyetlen fogás sem hosszabb az osztásköznél: ha egy tartófülnek el kell mozdulnia egy sarokról, a CamCraft még egy tartófület ad hozzá. A tartófül-pozíció az X, Y koordinátájához legközelebbi kontúrt tartja. A kontúrfelülbírálás a pontjához legközelebbi kontúrnak saját automatikus tartófüleket ad, vagy egyet sem. A tartófüles kontúrt a program szakaszokban vágja: a pisztoly minden tartófülnél kialszik, majd utána újra begyújt, egyenes ráállásokkal és leállásokkal. A kis furaton, illetve a kezdő- vagy kilépési ponttal rendelkező kontúron lévő tartófület a program elutasítja, és az üzenet megnevezi azt. Minden szakasz a kontúrja ráállási és leállási hosszait veszi át, a ráállás felülbírálását is beleértve; az olyan ráállási vagy leállási stílust, amely átfutna a tartófülön, a program a fogásra merőlegesen helyezi el. Élről indításnál minden szakasz külön, a lemez szélén kívülről indul, és az olyan szakaszt, amelyet a lemez szélétől egyetlen egyenes pálya sem ér el, a program elutasítja, és az üzenet megnevezi azt.

**Egy automatikus tartófül elhagyása.** A Passes lap tartófülsorai a **Suppress an automatic tab** beállítást mutatják, amíg egy kontúrnak vannak automatikus tartófülei. Adjon meg neki egy pontot: az az automatikus tartófül, amelynek résközepe a ponthoz a legközelebb van, a tartófül szélessége plusz a vágórés sugara távolságon belül, kimarad, a többi tartófül pedig a helyén marad. A **Remove suppressed tab** ismét törli a pontot. Az olyan pontot, amely egyetlen automatikus tartófület sem jelöl ki, a két olyan pontot, amely ugyanazt a tartófület jelöli ki, a nem véges pontot, valamint az automatikus tartófül nélküli műveleten megadott elhagyást a program elutasítja, és az üzenet megnevezi azt. Az MCP `edit_operation` a listát a következővel állítja be: `{"tabs": {"suppress": [[x, y]]}}`, és üres listával törli.

**Az automatikus tartófülek elmozgatása.** Az **Automatic tabs start offset** (Passes lap; akkor látható, amikor egy kontúrnak vannak automatikus tartófülei) minden kontúr első automatikus tartófülét ennyivel mozgatja el a fogás mentén, az óramutató járásával ellentétes irányban, a kontúr leghosszabb élének közepétől. A többi tartófül ugyanazzal az osztással követi, és a darabszám nem változik. Az eltolás körbefordul a kontúron, és minden tartófül a korábbiak szerint továbbra is elmozdul az éles sarokról vagy a kézi tartófülről. A 0 (az alapértelmezés) a tartófüleket oda helyezi, ahol mindig is voltak. A nem szám értéket, a negatív értéket, a 100000 mm-nél nagyobb értéket és az automatikus tartófülek nélkül megadott eltolást a program elutasítja, és az üzenet megnevezi azt. Az MCP `edit_operation` a következővel állítja be: `{"tabs": {"start_offset": 10}}`.

**Sarokhurkok és túlvágás.** Minden olyan külső sarok, amelynél a fogás iránya a megadott szöggel vagy annál nagyobb mértékben fordul el, kaphat egy háromszög vagy ív alakú hurkot a hulladékban: a fogás egyenesen túlfut a sarkon, a hulladékban megfordul, és visszatér a következő élre, így a pisztoly nem lassul le, és nem keletkezik várakozási idő az alkatrészen a saroknál. A **túlvágás** minden zárt kontúrt a kezdőpontján túl is tovább vág; a leállás a túlvágás végéről indul. Mindkettő MCP-n keresztül állítható be (`corner_loops`, benne `min_angle`, `size` és `shape`, valamint `overcut` mm-ben); a Passes fül nem jeleníti meg őket. A rendszer minden hurkot a vágási rés sugarával megnövelt alkatrészhez és a szomszédaihoz képest ellenőriz. Ha egy huroknak nincs helye, a rendszer lerövidíti (összesen négy próbálkozás, elsőként a megadott méret), és ezt a pályához tartozó megjegyzések jelzik; ha egyik próbálkozás sem fér el, a rendszer a műveletet megnevezve elutasítja. A pályához tartozó megjegyzés megadja a lerakott hurkok legnagyobb kinyúlását: vesse össze a lemez szélével és a leszorítókkal. **In control** (vezérlőben végzett) korrekció esetén a rendszer mindkettőt elutasítja. A tartófüles kontúr nem kap sem hurkot, sem túlvágást, a kis furat pedig nem kap hurkot (a kis furatnál megmarad az **Overburn**). A plazma kilépési pontjának a túlvágás végén vagy azon túl kell lennie.

**Pályaszabályok és műveleti pontok.** A Passes fül és a Lead in / Lead out (ráállás / leállás) fül sorai mutatják és szerkesztik azokat a szabályokat, amelyek a fogás mentén változtatják az előtolást. Minden szabály egy kapcsolósor; a sorai csak bekapcsolt állapotban látszanak, az előtolási szorzó pedig a vágási előtolás százalékaként jelenik meg.

- A **Lock THC on small holes** a kis furatoknál zárolja a pisztolymagasság-vezérlőt.
- **Corner rule:** a **Corner under angle** értéknél kisebb szögű sarkon a fogás **Corner feed** előtolással halad, a sarok előtti **Corner before** távolságtól a sarok utáni **Corner after** távolságig, opcionális **Corner THC lock** zárolással. A **Corner dwell** (alapértelmezés szerint kikapcsolva) a begyújtott pisztolyt minden ilyen saroknál a **Corner dwell time** idejére megállítja, 0.001 és 60 s között. A Tormach PathPilot plazma-posztprocesszor ott ezt írja ki: `G4 P<seconds>`; az a posztprocesszor, amely nem tud várakozási időt kiírni, megnevezve elutasítja. A saroknál tartott várakozási idő nem kombinálható sarokhurkokkal.
- **Cut end rule:** a fogás utolsó, **Cut end distance** hosszúságú szakasza **Cut end feed** előtolással fut, opcionális zárolással.
- **Lead-in rule** (Lead in / Lead out, azaz ráállás / leállás fül): a ráállás **Lead-in feed** előtolással fut, opcionális zárolással.
- **Action points:** az **Add action point** egy pontot (X, Y), egy hosszt, egy előtolási szorzót, egy THC-zárolást és egy opcionális jelnevet (A-Z, 0-9, `_`) vesz fel. A pont a fogásnak a helyzetéhez legközelebbi szakaszára hat, a megadott hosszon. Legfeljebb 256 pont tárolható; a **Remove action point** egyet töröl.

A szabályokhoz a vágási rés számítógép által végzett eltolása szükséges, nem G41/G42. Az Apply egyetlen visszavonható szerkesztésként rögzíti őket.

**Magasságok és előtolások.** Egyetlen átmenő fogás a lemez tetején; mélységi lépések nincsenek. Az üresen hagyott magasságok, előtolás és lyukasztási késleltetés a vezérlőre (AutoFS) maradnak; a megadott értéknek pozitívnak kell lennie ("a stated feed must be positive - leave it blank for the controller's" – a megadott előtolásnak pozitívnak kell lennie; hagyja üresen, ha a vezérlő értékét szeretné).

**A plazma törvényei.** A generálás elutasít minden olyan, begyújtott pisztollyal végzett mozgást, amelynek vágási rése elérné az alkatrészt, és minden olyan élt, amelyet a vágási rés soha nem érhet el. A posztprocesszálás kapujánál a fogássorrend és a fogáskereszteződés elutasítást okoz; a vágási rések kereszteződése és a felbillenés figyelmeztetést ad, a sorban megnevezve:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (a kontúron a mozgás a vágási rést az alkatrészbe vinné – elutasítva);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (C... kontúr: a pisztoly soha nem közelíti meg vágási résnyire az alkatrész élét X... Y... közelében: a vágási résnél keskenyebb hornyot, bevágást vagy reteszhornyot az eltolás átíveli, és nem vágja ki; szélesítse a vágási résnél nagyobbra, vagy használjon keskenyebb vágási rést);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (fogássorrend: a kontúr az őt körülvevő kontúr után kerül vágásra – a körvonala után vágott furat (vagy a furata után vágott sziget) egy már felszabadult alkatrészbe vesz fogást);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (fogáskereszteződés: az egyik kontúr fogása keresztezi a másikét – a vágási rés egy már kivágott alkatrészen halad át);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (vágási rések kereszteződése: a kontúr vágási résnyire megközelíti egy másik kontúr fogását – a pisztolymagasság-vezérlő belemerülhet a nyitott vágási résbe).

A két figyelmeztetés nem tartja vissza a posztprocesszálást. A Verify mindegyiket `plasma_kerf_crossing` vagy `plasma_tip_up` fajtájú észrevételként sorolja fel, `blocks_post: false` értékkel. Ugyanez a szöveg szerepel a művelet figyelmeztetései között. Posztprocesszálás előtt olvassa el őket: a hibátlan ellenőrzési eredmény nem jelenti azt, hogy nincsenek plazmára vonatkozó figyelmeztetések.

**Gyakori elutasítások:** "plasma profile: no contour to cut" (nincs vágandó kontúr); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (a kijelölt kontúr keresztezi önmagát – a fogás pályája nem keresztezheti a saját vágási rését); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (a kijelölt kontúrnak nincs területe (nulla hosszúságú vagy egy egyenesbe eső gyűrű) – nincs mit körbevágni); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (a vezérlőben végzett korrekcióhoz legalább a vágási rés sugarával egyező hosszú, egyenes ráállás szükséges – a vezérlő ezen építi fel az eltolást; a jelenlegi ráállás hossza is megjelenik); "the clearance plane (...) must stand above the cut plane (...)" (a biztonsági távolság síkjának a vágási sík felett kell lennie); "plasma profile: the plate's bottom (...) stands above its top (...)" (a lemez alja a teteje felett van).

## Center Punch

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![A fej felülnézete az egyes kis körök középpontjában, minden ilyen középpontban egy jelöléssel, a nagy körben pedig jelölés nélkül.](../../../operation-paths.svg#CenterPunch)

A Center Punch megjelöli minden olyan furat középpontját, amely túl kicsi a tiszta lyukasztáshoz. A jelölés helyén később fúró fúr. A művelet nem vesz fogást.

- **Geometry.** Jelölje ki a köröket, vagy használja a modellt: a modell körvonalának minden zárt köre szóba jöhet. A **Minimum diameter** és a **Maximum diameter** egy sávot határoz meg. A sávba eső átmérőjű kör egy jelölést kap a középpontjában. A többi kör és a többi kontúr nem kap jelölést. Ha egyetlen kör sem esik a sávba, a rendszer a műveletet megnevezve elutasítja.
- **Dwell.** Az egyes jelölések várakozási ideje, 0.001 s és 60 s között.
- **Mark with.** A **Torch** a várakozási idő tartamára begyújtja a pisztolyt: a posztprocesszor ezeket írja ki: `M200`, `M209 P<dwell>`, `G15`, `G16` és `M205`, vágómozgás nélkül. A **Marking head** a gép második fejét használja. Ezt a fejet a gépfájl adja meg (lásd: [Gépek](../../check-and-post/machines/)). A posztprocesszor a pisztolyt a jelölés helyéből a fej eltolását levonva kapott pozícióba küldi, majd kiírja a fej bekapcsoló kódját, a `G4 P<dwell>` utasítást és a fej kikapcsoló kódját. A pisztoly nem gyújt be.

A Center Punch műveletet a felfogás fogásai elé tegye. A program a fa sorrendjében kerül posztprocesszálásra. A Plasma Profile után álló Center Punch műveletet a rendszer a posztprocesszálás kapujánál megnevezve elutasítja: a fogás már felszabadította az alkatrészt, ezért a későbbi jelölés nem biztonságos.

A gépellenőrzés azt vizsgálja, hová megy a pisztoly az egyes jelöléseknél, a fej eltolását is figyelembe véve. Azt a jelölést, amely a pisztolyt az X vagy az Y mozgástartományon kívülre viszi, a rendszer megnevezve elutasítja. Azt a jelölőfejet, amelyet a gépfájl nem ad meg, szintén megnevezve elutasítja.

A vízsugaras és a lézeres felfogásokban ez a művelet még nem érhető el.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
