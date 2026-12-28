+++
title = "Műveletek"
description = "A művelettípusok, a beállítási lapjaik és a szerszámpályák generálása."
sort_by = "weight"
weight = 3
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A művelet egy megmunkálási lépés: egy szerszám, egy megmunkálandó terület és a forgácsolás módja. A menüszalag azokat a műveletcsoportokat mutatja, amelyeket a felszerelt gép végre tud hajtani, így a marási dokumentumban nincsenek esztergálási műveletek, az esztergálási dokumentumban pedig nincs 3D marás. A maró-eszterga (hajtott szerszámos eszterga) mindkettőt mutatja.

## Művelettípusok

| Csoport | Műveletek |
|---|---|
| 2D marás | Síkmarás, Kontúr, Zseb, Horony, Örvénymarásos horony, Horony alászúrás, Követés, Adaptív, Eltolás, Gravírozás, V-vésés, Letörés, Körmarás, Menet |
| 3D marás | 3D zseb, 3D simítás, Sorjázás |
| Fúrás | Fúró, Furat, Tapintó |
| Többtengelyes | 5 tengelyes kontúr, 5 tengelyes párhuzamos, Swarf, Adv. Swarf, Forgótengelyes kontúr, Forgótengelyes párhuzamos, Forgótengelyes eltolás, Forgótengelyes áramlás, Forgótengelyes vezetett, Többtengelyes nagyolás, 5 tengelyes áramlás, Többtengelyes kontúr, Többtengelyes sorjázás |
| Esztergálás | Oldalazás, Profilnagyolás, Profilsimítás, Horonynagyolás, Horonysimítás, Leszúrás, Menetesztergálás, Letörés, Kúp, Többfogásos, Alakesztergálás, Furatesztergálás |
| Plazma | Plazmaprofil, Pontozás |
| Huzalszikra-forgácsoló | Huzalkontúr |
| Tömbszikra-forgácsoló | Tömbös szikraforgácsolás, Oldalszikráztatás |
| Vízsugaras vágógép | Vízsugaras profil |
| Lézer | Lézerprofil |

Minden 3D marási típusnak saját szakasza van a beállításaival, alapértékeivel és gyakori elutasításaival a [3D marási műveletek](@/guide/operations/operations-3d.md) oldalon.

Egyes típusok több stratégiát is tartalmaznak. A 3D típusok a szintenkénti adaptív nagyolást, valamint a szintvonalas, párhuzamos, állandó barázdamagasságú, radiális, spirális, átmenetes, áramlásos, ceruza- és meredek/lapos simítást fedik le. A Fúró a központfúró, fúró, forgácstöréses, mélyfúró, menetfúró és furatmegmunkáló ciklusokat fedi le, a **Detect holes** pedig megkeresi Ön helyett a modell furatait. A marási műveletek döntött síkra is indexelhetők (3+2) olyan gépen, amely képes billenteni.

Minden 2D marási és furattípusnak saját szakasza van a beállításaival, alapértékeivel és gyakori elutasításaival a [2D marási műveletek](@/guide/operations/operations-2d.md) oldalon.

<a id="the-settings-tabs"></a>

## A beállítási lapok

A művelet oldala lapokra csoportosítja a beállításokat. Egy típus csak azokat a lapokat mutatja, amelyekhez van beállítása. A 2D kontúr a kivétel: az oldala egyetlen oszlopnyi összecsukható csoportból áll, felül egy állapotsávval (lásd: [2D kontúr](@/guide/operations/operations-2d.md#2d-contour)).

A lapok a következők:

- **Geometry:** a szerszám és a megmunkálandó geometria. Jelöljön ki felületeket, éleket vagy élhurkokat a nézetablakban, majd állítsa be a bezárást, az eltolást, a meghosszabbítást, valamint a további vagy nyitott határolásokat, ha a típusnak van területe. Ha a **Source** beállítása Selection, a **Align WCS (3-2-1)** gomb csak azoknál a típusoknál jelenik meg, amelyek bázisválasztást fogadnak (egy sík felület, egy egyenes élekből álló lánc és egy csúcspont vagy furat). A Forgótengelyes áramlás, a Forgótengelyes vezetett, a Többtengelyes kontúr, a Huzalkontúr, a Tömbös szikraforgácsolás és a Tömbös oldalszikráztatás nem fogad ilyen választást, ezért nem jelenít meg gombot.
- **Heights:** a biztonsági magasság, a visszahúzási magasság, a felső és az alsó magasság, valamint hogy mindegyik honnan mérendő.
- **Passes:** a marási szélesség, a fogásmélység, a ráhagyás és a típus saját stratégiabeállításai.
- **Lead in / Lead out:** hogyan végzi a szerszám a ráállást, hogyan mozog a szintek között és hogyan történik a leállás a fogásról, valamint a fogások közötti átkötések.
- **Feeds:** az orsófordulatszám és az előtolási sebességek.
- **Machine:** csak azon a néhány típuson, amely saját gépfunkciót vezérel.

Az oldalon végzett módosítások függőben maradnak, amíg rá nem kattint az **Apply** vagy a {{ <icon name="act-generate" /> }} **Generate** gombra. A **Close** és a másik oldalra váltás szintén alkalmazza őket; az oldal további lehetőségek menüjében lévő **Discard edits** elveti őket. Az alkalmazott módosítások a Ctrl+Z billentyűkombinációval (macOS rendszeren Cmd+Z) visszavonhatók.

Minden esztergálási típusnak saját szakasza van a beállításaival, alapértékeivel és gyakori elutasításaival az [Esztergálási műveletek](@/guide/operations/operations-turning.md) oldalon.

## Mit jelöl ki egy kattintás

A **Pick** gombok tétlen állapotban halvány kijelölési árnyalatot kapnak. Az élesített gomb a teljes kijelölési színt és egy körvonalat kap. Ez jelöli az aktív kijelölési célt. Vigye az egérmutatót a nézetablakban egy kijelölt felület, él vagy sarok fölé, hogy kiemelje a hozzá tartozó sort a Geometry lapon.

Minden oldal, amely a nézetablakból fogad kijelölést (műveleti geometria, határolások, a felfogás igazítása, befogókészülék-illesztések, a munkadarab origója), ugyanazt a szabályt követi:

- **A felület a teljes felületet jelenti.** Ha egy sík felületen vagy egy sima, görbült falon bárhová kattint, az egészet kijelöli, soha nem a modell megjelenítéséhez használt háromszögek egyikét.
- **Egy kattintás egy lapot jelöl ki, a dupla kattintás az érintőleges lapokat.** Az egyszeri kattintás a kurzor alatti egyetlen lapot jelöli ki. A dupla kattintás hozzáadja azokat a lapokat, amelyek törés nélkül folytatódnak belőle (egy lekerekítést és az általa összekötött falakat), az első kattintással azonos visszavonási lépésben. A Face mód súgója ezt jelzi: "Click: one face · Double-click: tangent faces" (kattintás: egy lap, dupla kattintás: érintőleges lapok). A keretes kijelölés minden sík vagy görbült lapot egy-egy elemként jelöl ki. A **Do not touch** ugyanezt a szabályt követi: egy kattintás egy lapot véd, a dupla kattintás az érintőleges sávot védi.
- **Az él a modell valódi éle:** ahol két lap törésben találkozik, vagy egy lemez nyitott pereme. A háromszögek közötti vonalak, akár egy lapon belül, akár egy sima fal felületén körben, soha nem jelölhetők ki.
- **A pont egy sarok**, ahol a modell élei találkoznak, vagy egy nyitott él végpontja. A lapon belüli vagy egy íves él mentén lévő csúcspont nem pont.
- **Csak az, ami látható.** A kattintás az elöl lévő felületet jelöli ki, élt vagy sarkot pedig csak akkor, ha ott látható. Az alkatrész mögött lévő dolgok nem jelölhetők ki rajta keresztül; az eléréséhez forgassa el a nézetet.
- **Csak az, amit az oldal kér.** Egy elem közelében a sarok elsőbbséget élvez az éllel szemben, az él pedig a lappal szemben, de csak az oldal által elfogadott típusok között: a síkot egy lappal lehet kijelölni, ezért soha nem ugrik élre.

Az Edge mód az élek közötti lapot jelöli ki, ha nincs él a kurzor alatt; az Alt+click (macOS rendszeren Option+click) a teljes lánc helyett egyetlen élszakaszt jelöl ki. Ugyanez a szabály érvényes azokra a kijelölésekre, amelyeket egy AI-ügynök MCP-n keresztül, elemazonosító alapján végez: azt az azonosítót, amelyet kattintással nem lehetett volna kijelölni, a program megnevezve utasítja el.

## Sorrend

A műveletek abban a sorrendben kerülnek a posztprocesszált programba, ahogyan a böngésző felsorolja őket. Hogy melyik sorrendet válassza, és miért, azt [A műveletek sorrendje](@/guide/check-and-post/order-of-operations.md) ismerteti.

## Fogásreceptek

A fogásrecept egy jól forgácsoló művelet beállításait őrzi meg, hogy más geometrián is újra használhassa őket. Tartalmazza a művelet típusát, a szerszámát, minden paraméterét (mélységek, fogásmélység, előtolások, tartófülek, rá- és kifutások, rámpák) és az érvényes munkadarab-anyagot. A receptek az Ön saját receptkönyvtárában tárolódnak, nem a dokumentumban.

- **Mentés:** kattintson jobb gombbal egy műveletre a böngészőben, és válassza a **Save as Cut Recipe** parancsot (mentés fogásreceptként). Írjon be egy nevet a **Recipe name** mezőbe, majd kattintson a **Save** gombra. Ha a név már szerepel a könyvtárban, a program rákérdez, mielőtt lecserélné azt a receptet.
- **Alkalmazás:** kattintson jobb gombbal a **Operations** sorra, és válassza az **Apply Cut Recipe…** parancsot (fogásrecept alkalmazása). Válasszon ki egy receptet, majd kattintson az **Apply to Current Pick** gombra, hogy a művelet arra a modellre vagy geometriára kerüljön, amelyet a lista megnyitása előtt jelölt ki, vagy az **Apply to Stock** gombra (alkalmazás az előgyártmányra). Az új művelet egyetlen visszavonási lépés, és addig nem jön létre a szerszámpályája, amíg Ön nem generálja.

Ha a recept szerszáma már nincs a dokumentumban, vagy az anyaga nem az érvényes anyag, a program a receptet a nevét megadva utasítja el; az új műveletekre vonatkozó minden ellenőrzés is érvényes. MCP-n keresztül a `save_cut_recipe`, a `list_cut_recipes` és a `apply_cut_recipe` ugyanezt végzi. A megnyitott ablakban egy ügynök `save_cut_recipe`, `rename_cut_recipe` vagy `delete_cut_recipe` hívása addig vár, amíg Ön nem engedélyezi a fájlírást.

Ez a recept nem azonos a [Gépek](@/guide/check-and-post/machines.md) oldalon található, vízsugaras vagy lézeres szerszámhoz tartozó fogásadatokkal (anyagonként és vastagságonként).

<a id="generating"></a>

## Generálás

A {{ <icon name="act-generate" /> }} **Generate** gomb kiszámítja és ellenőrzi a szerszámpályát. Egy művelet a három állapot egyikében lehet (ezt a böngészőbeli ikonja mutatja):

- {{ <icon name="badge-never" /> }} **Never generated:** (még soha nem generált) a műveletet még soha nem generálták.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** (újragenerálandó) valami, amitől függ (a modell, az előgyártmány, a szerszám, a nullponteltolás vagy a saját beállításai), megváltozott a generálás óta. Generálja újra.
- {{ <icon name="badge-ok" /> }} **Up to date:** (naprakész) a gyorsítótárazott szerszámpálya megfelel a bemeneteinek.

Az asztali alkalmazásban a szerszámpálya a háttérben generálódik. Futás közben a nézetablak felső részének közepén egy kártya jelenik meg **Generálás** felirattal, a művelet nevével, a "(2 of 5)" szöveggel, ha további műveletek várnak a sorukra, az eltelt másodpercekkel, egy folyamatjelző sávval és egy **Cancel generation** gombbal. A kártya eltűnik, amikor a szerszámpálya elkészül, amikor a program elutasítja a generálást (az ok az **Issues** kártyán marad), vagy amikor Ön megszakítja. A megszakítás megtartja a régi szerszámpályát, és elveti a várakozó műveleteket.

Az ablak közben használható marad: forgathatja a nézetet, kijelölhet és szerkeszthet. Ha a generálás közben szerkeszti, visszavonja vagy törli a műveletet, az eredményét a program elveti, és egy üzenet kéri, hogy generálja újra, így egy régi eredmény soha nem írja felül az újabb beállításokat. A **Regenerate all stale** ugyanazt a háttérfolyamatot és folyamatjelző kártyát használja. A teljes köteg egyetlen visszavonható lépésként kerül be. A **Cancel generation** leállítja a köteget a régi szerszámpályák lecserélése nélkül. Az egyetlen műveletre közben elindított Generate megvárja, amíg a köteg befejeződik.

Ha a CamCraft nem tud biztonságos pályát számítani egy művelet {{ <icon name="badge-warning" /> }} valamely részéhez, nem ad részleges vagy találgatott pályát: a generálás leáll egy üzenettel, amely megnevezi a hibás beállítást vagy geometriát. Az ellenőrzések által nem biztonságosnak jelölt mozgásokat a program a nézetablakban megjelöli, a helyet megnevező üzenetre kattintva pedig a nézet ráközelít arra a helyre.

### Sikertelen állapot, folyamatjelzés és megszakítás

Az elutasított generálás egy negyedik állapotot eredményez, ez a **Failed** (sikertelen): a művelet eltárolja az okot és a helyet, az okot ott jeleníti meg, ahol a művelet állapotát mutatja, és soha nem kerül posztprocesszálásra. Hogy mi szünteti meg ezt az állapotot, azt az [Elutasítás értelmezése](@/guide/reference/refusals.md) ismerteti.

Amíg egy feladat fut, a művelet oldala és a folyamatjelző kártya mutatja, hol tart. A 3D művelet százalékos értéket mutat, vagy "step 7" (lépés) feliratot, ha csak a lépéseket számolja. A 2D művelet nem mutat százalékot: a nézet tetején lévő kártya a műveletet, az eltelt másodperceket és egy üres sávot mutat, a művelet oldalának állapotsora pedig csak annyit ír, hogy "Generating" (generálás). A sáv csak akkor telik, és százalék csak akkor jelenik meg, ha a generátor ismeri a teljes mennyiséget. A százalék soha nem csökken, és csak akkor mutat 100 % értéket, amikor a szerszámpálya elkészült.

Az átfedő panelen lévő **Cancel generation** gomb a következő ellenőrzési pontján állítja le a háttérfolyamatot. A megszakított feladat nem ír sem szerszámpályát, sem előzménybejegyzést, így a soha nem generált művelet az is marad, a régi szerszámpálya pedig megtartja a saját jelölését: aktuális vagy elavult. A megszakítás törli a sorban várakozó feladatokat és a Regenerate All kört is. A 2D generátor csak a két ellenőrzési pontján állítható le: a második utáni megszakítás elveti az eredményt, de a számítás a háttérben még befejeződhet. Egy művelet nyitott problémái, a sikertelen műveletét is beleértve, [az Issues kártyán](@/guide/getting-started/first-run.md) is megjelennek.

<a id="checking"></a>

## Ellenőrzés

- A {{ <icon name="act-show-paths" /> }} **Paths** (rejtett állapotban {{ <icon name="act-hide-paths" /> }}) egyszerre jeleníti meg az összes gyorsítótárazott szerszámpályát.
- A {{ <icon name="act-simulate" /> }} **Simulate** lejátssza a programot az előgyártmányon. A nézet alján lévő lejátszókártyán található a vissza, a lejátszás vagy szünet és az előre gomb, egy idővonal műveletenként egy-egy elnevezett szakasszal, az idő, a sebesség és a **Stop**, amely kilép a szimulációból. A lejátszófej mozgatásához kattintson az idővonalra, vagy húzza rajta az egeret; egy művelet elejére a nevére kattintva ugorhat. Tartsa az egeret az idővonal valamely művelethez tartozó szakasza fölött, hogy elolvashassa a nevét, az idejét, valamint a kezdetét és a végét. Az összes művelet ideje adja ki a teljes időt. Az idővonal nem számolja a szerszámcseréket, a szüneteket és a felfogásváltásokat. Ezek szimulációs idők: a gép sebességértékeivel számolnak, és a művelethez vezető gyorsmenet az adott műveletbe számít. Eltérnek a szerszámlistán, a művelet oldalán, a felfogási lapon és az MCP-ben látható becslésektől, amelyek minden művelet saját pályáját 100 mm/s gyorsmenettel számolják, és minden szerszámcseréhez 20 s időt adnak hozzá. Ha az ablak túl alacsony a kártyához, a Pause és a Stop egy kis sávban marad a nézet jobb alsó részén. A **Next op** (Page Down) és a **Previous op** (Page Up) egy művelet elején szünetelteti a lejátszást, azzal az előgyártmány-állapottal, amelyet a korábbi műveletek hagytak maguk után. A kijelzés megnevezi a műveletet és az éppen forgácsoló szerszámot, annak T-számával együtt. Az idővonalon egy vékony jel mutatja az egyes szerszámcseréket, az egyes szakaszok súgóbuborékja pedig megadja a művelet T-számát. Ha az ablak túl alacsony a lejátszás gombjaihoz, a nézet jobb alsó részén egy kis sávban megmarad a **Pause** (vagy **Play**) és a **Stop**, így a lejátszást mindig leállíthatja.
- A {{ <icon name="tree-stock" /> }} **Deviate** összehasonlítja a megmunkált előgyártmányt a modellel, és kiszínezi, ahol anyag maradt, vagy ahol a program belevágott az alkatrészbe. A **Frame rest** és a **Frame gouge** a nézetet az egyes esetek legrosszabb helyére viszi.

A többtengelyes típusoknak, a Probe, a Plasma Profile, a Waterjet Profile, a Laser Profile és az EDM-típusoknak (Wire Contour, Sinker Burn, Sinker Side Burn) saját referenciaoldaluk van a beállításokkal, az alapértékekkel és a gyakori elutasításokkal: [Többtengelyes műveletek](@/guide/multi-axis/operations-multiaxis.md), [Mérés tapintóval](@/guide/operations/operations-probing.md), [Plazmavágás](@/guide/operations/operations-plasma.md), [Vízsugaras vágás](@/guide/operations/operations-waterjet.md), [Lézervágás](@/guide/operations/operations-laser.md) és [Huzalos és tömbös szikraforgácsolás](@/guide/operations/operations-edm.md).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
