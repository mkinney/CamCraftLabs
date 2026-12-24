+++
title = "Közreműködés MI-ágensekkel"
description = "Kezdeti lépések a Claude Code használatához a CamCraft projekten, az út a hibajegytől az egyesítésig, és amit az ágensek több gépen való futtatása közben tanultunk."
weight = 5
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A CamCraft módosításainak többségét MI kódoló ágensek (Claude Code, Codex és mások) írják, amelyeket a közreműködők a saját gépükön futtatnak. Ez az oldal a gyakorlati oldalról szól: hogyan kezdjen hozzá, hogyan halad a munka a hibajegytől a `main` ágig, és milyen buktatókba ütköztünk. Maguk a szabályok a [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md) fájlban vannak; ahol ez az oldal és az `AGENTS.md` eltér, ott az `AGENTS.md` a helyes.

A kérdések és az egyeztetés helye a [CamCraft Discord](https://discord.gg/bBWjkAgX5).

## Az első órája

1. **Köszönjön be** a [CamCraft Discord](https://discord.gg/bBWjkAgX5) szerveren: írja meg, milyen CNC-gépe van, és min szeretne dolgozni.
2. **Amire szüksége van:**
   - egy GitHub-fiók és a bejelentkezett [GitHub CLI](https://cli.github.com/) (`gh auth login`) - az ágensek ezzel olvassák a hibajegyeket és nyitnak PR-eket;
   - stabil [Rust](https://rustup.rs/) és `git`; Linuxon a grafikus felület fordításához ezek is kellenek: `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` és `libx11-dev` (Debian/Ubuntu csomagnevek);
   - egy MI kódoló ágens. A Claude Code használatához fizetős Claude-előfizetés vagy API-kredit kell; kezdéshez elég a Pro csomag, az intenzívebb használathoz Max csomag szükséges. Más ágensek (Codex és hasonlók) is megfelelnek - ugyanazt az `AGENTS.md` fájlt olvassák;
   - szabad lemezterület: kezdéshez kb. 30 GB, minden további worktree esetén több (lásd alább).
3. **Fork, klónozás, fordítás:** forkolja a `NeoTech/Camcraft` tárolót a GitHubon, klónozza a saját forkját, adja hozzá az eredetit `upstream` néven, majd nézze meg futás közben:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Az első fordítás eltart egy ideig; a későbbiek gyorsak. A `/fork-sync` skill a forkja `main` ágát és a folyamatfájlokat szinkronban tartja a projekttel.
4. **Keressen egy első hibajegyet:** nyitott, még le nem foglalt hibák kis ráfordítást jelző címkével - [P3/P7 hibák, alacsony vagy közepes ráfordítás](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Olvassa el a hibajegyet és a hozzászólásait, majd egy hozzászólással foglalja le.
5. **Kérje meg az ágensét, hogy végezze el:** a Claude Code alkalmazásban a `/work-issue <number>` parancs végigfuttatja az alábbi teljes folyamatot. Olvassa el a piszkozat PR-t, mielőtt késznek jelöli.

## Kezdeti lépések a Claude Code használatához

1. Telepítse a [Claude Code](https://claude.com/claude-code) alkalmazást és egy stabil Rust eszközkészletet, majd forkolja és klónozza a tárolót.
2. Indítsa el a Claude Code alkalmazást a klónban. Automatikusan beolvassa az `AGENTS.md` fájlt, a `.claude/skills/` mappában lévő projektszintű skillek pedig perjeles parancsként érhetők el:
   - `/work-issue` - egy hibajegy lefoglalása, ág létrehozása a legfrissebb `main` ágból, a hiba javítása rögzítő teszttel, a gyors tesztkapu futtatása, piszkozat PR nyitása.
   - `/gh-issues` - hibajegyek olvasása, létrehozása és frissítése a projekt elvárásai szerint.
   - `/gate` - egy tesztkapu-szint futtatása.
3. Nem kötelező: a CamCraft rendelkezik MCP-szerverrel (`camcraft-cli mcp`), így egy ágens felület nélkül is kezelhet egy CAM-dokumentumot, hogy reprodukáljon egy hibát vagy ellenőrizzen egy eredményt ([MI és automatizálás](@/guide/automate/ai.md)).

Jó első feladat egy `P3` vagy `P7` hibajegy `effort:low` vagy `effort:medium` címkével. A hibák (`P1`-`P3`) javítását mindig a legszívesebben fogadjuk.

## A hibajegytől a `main` ágig

1. **Először nézze meg, mi van nyitva.** Mielőtt hozzákezd, keressen a nyitott PR-ek és hibajegyek között ugyanerre a módosításra: ugyanannak a hibának egy másik számát, vagy olyan PR-t, amely ugyanazokat a fájlokat módosítja (`gh pr list --state open --json number,title,files`). Ha valaki már foglalkozik vele, ott szóljon hozzá, és ne indítson második példányt - ha ugyanarra a módosításra két PR készül, nem kerülhet be mindkettő.
2. **Válasszon és foglaljon le.** A nyitott hibajegyek alkotják a munkalistát, prioritás szerint rendezve (először a `P1`; a `P?` szünetel, ne nyúljon hozzá). Egy hibajegyet ilyen hozzászólással foglalhat le: `claimed: <who> · <plan>` - a hozzászólás maga a foglalás. Először olvassa el a hozzászólásokat: ha valaki másnak élő foglalása van rajta, a hibajegy foglalt.
3. **Hozzon létre ágat a legfrissebb `main` ágból**, ágankként egy hibajeggyel, ideális esetben hibajegyenként egy git worktree-vel.
4. **Javítson rögzítő teszttel** - olyan teszttel, amely a javítás előtt elbukik, utána pedig sikeres. Futtassa a gyors tesztkaput: `cargo xtask gate quick --base main`.
5. **Nyisson piszkozat PR-t.** A leírást a bírálók ellenőrzik, ezért már elsőre írjon bele mindent:
   - mi változott, a mért értékek (számok, előtte és utána), a rögzítő tesztek nevei, és hogy mit *nem* próbáltak ki;
   - `Changelog:` egyetlen sorral (vagy dokumentáció/tesztek esetén `none`);
   - `Fixes #N` (vagy részleges munka esetén `Refs #N`);
   - `Process change: yes`, ha módosított egy folyamatfájlt (`AGENTS.md`, `.claude/`, `xtask/`, a tesztkapu szkriptjei);
   - **előtte/utána képernyőképek** a felhasználói felület minden látható módosításához, képként a forkja egy csak képeket tartalmazó ágán (soha nem magán a PR ágán);
   - minden új, legfelső szintű tesztbinárishoz indoklás (vagy adja hozzá a tesztet egy meglévő tesztcsomaghoz).
6. **Jelölje késznek**, amikor a tesztkapu zöld és a leírás teljes.
7. **Bírálat.** A projekt bírálói ellenőrzik: a `main` ággal egyesítve lefordítják, lefuttatják az érintett teszteket, és a projekt szabályai alapján átolvassák. Azok a módosítások, amelyek hatással lehetnek a posztprocesszált G-kódra, az ütközésekre, a szimulációra vagy a geometriára, alaposabb biztonsági bírálaton esnek át. Az észrevételek PR-hozzászólásként érkeznek; javítsa őket ugyanazon az ágon, egyszerű push paranccsal (soha ne használjon force-push műveletet).
8. **Egyesítés.** Ha a bírálat tiszta, a karbantartók egyesítik. Ha a `main` ág előrébb haladt, és a PR-je ütközik vele, kérésre egyesítse a `main` ágat a saját ágába - nem kell minden egyesítés után szaladnia.

**Egy sorozat a formája meghatározásával kezdődik.** Ha egy funkcióhoz több, egymásra épülő PR kell, először az elsőt nyissa meg, és jelezze, hogy egy sorozat kezdete. Ha olyan formát határoz meg, amelyre mások építenek (típus, fájlformátum, API, projektfájlmező), akkor tervezési bírálatot kap, mielőtt a későbbi részek bekerülnek - ez olcsóbb, mint öt PR átdolgozása.

A hiányzó adminisztráció (képernyőképek, `Process change:`, `Changelog:`) a második bírálati kör leggyakoribb oka. A leírásra fordított tíz másodperc egy órányi újbóli bírálatot spórol meg.

## Tippek és buktatók

- **Lemezterület.** Minden worktree saját `target/` mappával rendelkezik: ez normál fordításnál 10-25 GB, és 150-200 GB, miután a release módú nehéz tesztsávok lefutottak benne. Törölje a worktree-t, amint a PR-jét egyesítették (`git worktree remove`), és figyelje a szabad helyet, ha több ágenst futtat.
- **Fordítási gyorsítótár.** Az [sccache](https://github.com/mozilla/sccache) olcsóvá teszi az új worktree-ket: a `cargo xtask gate` automatikusan használja, ha szerepel a `PATH` változóban. Soha ne állítsa be a `CARGO_TARGET_DIR` változót (ez elrontja a worktree-k közötti gyorsítótárat, és összekeveri a crate-eket a párhuzamos fordítások között). Ha a fordítások lefagynak, lehet, hogy egy sccache-szerver beragadt: futtassa a `sccache --stop-server` parancsot, és fordítson újra.
- **Checkoutonként egy tesztkapu.** Ne végezzen pull műveletet és ne váltson ágat egy checkoutban, amíg ott tesztkapu fut; minden párhuzamos feladatnak adjon saját worktree-t.
- **Hosszú parancsok.** A fordítások és a tesztkapuk percekig tartanak. Futtassa őket a háttérben (vagy egy alágensben), hogy ne blokkolják a munkamenetet.
- **Nem az Ön hibái.** Ha egy nehéz teszt elbukik, először ellenőrizze a módosítás nélküli `main` ágon: az a hiba, amely a `main` ágon is előfordul, nem akadályozza a PR-jét.
- **Windows.** A tároló rögzíti az LF sorvégeket (`.gitattributes`). A GPU-s felülettesztek ingatagok lehetnek a hibrid GPU-s laptopokon (két grafikus adapter).
- **macOS.** Az alapértelmezett APFS-kötet nem különbözteti meg a kis- és nagybetűket: azok a tesztek, amelyek csak a betűk kis- vagy nagy voltában eltérő nevű fájlokat hoznak létre, ott másképp viselkednek.

## Több számítógép

Az ágensek jól skálázhatók több gépre, ha mindegyik a saját kis feladatkészletét futtatja:

- **Gépenként egy várólista.** Egy szöveges fájl a feladatokkal (`work N`, `review N`, `fixup N`) és az egyidejű feladatok legnagyobb számával; egy ciklus elindítja a következő feladatot, amikor felszabadul egy hely. Egy koordináló munkamenet SSH-n keresztül tölti fel a várólistákat.
- **Feladatonként egy worktree és egy `target/` mappa.** A megosztott build-könyvtárak tönkreteszik egymást.
- **Kerülje a kétszeres munkát.** Mielőtt sorba állít egy bírálatot vagy javítást, ellenőrizze, hogy nem fut-e már ilyen egy másik gépen ugyanarra a PR-re és commitra. Két bíráló ugyanabban a worktree-ben felülírja egymás munkáját.
- **Igazítsa a feladatot a géphez.** A nagy PR-ek (1,000+, azaz ezer vagy több tesztlépésből álló kapuk) a leggyorsabb gépekre valók; a kis felülvizsgálatok bárhol futhatnak.
- **Ossza be az előfizetéseket.** Adjon minden AI-előfizetésnek heti keretet, és ossza el a hét folyamán, hogy egy mozgalmas nap ne merítse ki; az olcsó munkát (osztályozás, issue-k átfésülése, kutatás) küldje olcsóbb modellekhez.

## Alügynökök használata

- Hagyja, hogy **alügynökök** futtassák a kapukat, a felülvizsgálatokat és a kutatást, miközben a fő munkamenet tovább tervez; az eredményeik rövid összefoglalóként érkeznek vissza.
- **Soha ne vizsgáltassa felül a saját módosítását** azzal az ügynökkel, amelyik írta – egy független felülvizsgáló megtalálja azt, amit a szerző kontextusa elrejt.
- Használja az **erősebb modellt a biztonsági szintű munkához** (szerszámpályák, posztprocesszorok, szimuláció, geometria), és az olcsóbbakat az adminisztratív ellenőrzésekhez és az osztályozáshoz.
- Az alügynököknek adott utasítás legyen konkrét: az issue vagy a PR száma, mit kell ellenőrizni, és mihez nem szabad hozzányúlni.

## Nem programozó? Így segíthet ügynök nélkül

### Az issue-k alkotják a teendőlistát

A CamCraft minden munkadarabkája egy nyitott [GitHub issue](https://github.com/NeoTech/Camcraft/issues): hibák, funkciók, kutatás, dokumentáció. Nincs külön ütemterv. Ez azt jelenti, hogy a segítség az issue-listára érkezik, akár kódírás nélkül is:

- **Olvasson és szóljon hozzá.** A „Nálam is előjön, ezen: <machine>, az X verzióban” megjegyzés vagy egy, a problémát bemutató modell megkönnyíti az issue javítását, és előrébb sorolja.
- **Jelentsen be jó issue-kat.** Használja a sablonokat (hiba, szerszámpálya, UI/UX, funkció). Egy jó hibajelentés tartalmazza: mit tett, mi történt, mit várt, a CamCraft verzióját, a gépét és a vezérlőjét, valamint a projektfájlt (`.cc`) vagy a modellt, ha meg tudja osztani. Issue-nként egy probléma.
- **Ellenőrizze a javításokat.** Ha egy issue azt írja, hogy "fixed in PR #N" (javítva a PR-ben), akkor valódi segítség, ha kipróbálja a saját gépén, és hozzászólásban megírja az eredményt.

### Járuljon hozzá tervekkel

A tesztalkatrészek értékesek: a valódi alakzatok valódi hibákat tárnak fel. Ha alkatrészeket tervez (SolidCraftban vagy bármilyen CAD-ben):

- Ossza meg a **saját** modelljeit, vagy olyanokat, amelyek licence ezt megengedi, annál az issue-nál, amelynek a problémáját bemutatják (csatoljon STEP-fájlt, vagy vele együtt a `.cc` projektet).
- A legjobb az olyan alkatrész, amelynek „könnyűnek kellene lennie, de a CamCraft elutasítja, vagy hibásan munkálja meg”. Írja le, mire számított.
- Ne töltsön fel gyártói CAD-fájlokat, sem olyan letöltött modelleket, amelyek licence tiltja a megosztást; inkább írja le az alakzatot.

## Van egy CNC-gépem – hogyan vehetem használatba a CamCraftban?

1. **Nézze meg, mi létezik már.** A CamCraft gépfájlokat szállít itt: [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines), és posztprocesszorokat (G-kód-dialektusokat) itt: [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak és egyebek. Ha a vezérlője dialektusa köztük van, válasszon egy hasonló gépfájlt, és állítsa be a gépe mozgástartományát – még ma elkezdheti.
2. **Ha a CNC-gépe hiányzik**, nyisson egy issue-t (vagy kérdezzen a Discordon) `Machine: <make model>` címmel, a következő adatokkal:
   - a vezérlő és annak verziója (például "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - mozgástartomány X, Y és Z irányban, valamint hüvelyk vagy mm;
   - orsófordulatszám-tartomány, szerszámcserélő vagy kézi szerszámcsere, hűtő-kenő folyadék, tapintó;
   - mely nullponteltolásokat használja (G54...);
   - egy rövid program, amelyet a vezérlő ismerten elfogad, és amelyet Ön írt kézzel, vagy a vezérlő kézikönyvéből vett.
3. **Az első fogás üresjárati fogás.** Minden új programot futtasson le az alkatrész fölött (vagy a vezérlő szimulátorában), mielőtt fémet vagy fát forgácsolna, és jelentse, mit csinált a vezérlő – riasztások, a sor, amelynél megállt, bármi váratlan.

## Tiszta szoba: mit használhatunk, és mit nem

A CamCraft tiszta szobás (clean-room) projekt: kizárólag nyilvános szabványokból, vezérlő- és gépkézikönyvekből, általános forgácsolási ismeretekből és saját tesztjeinkből épül – soha nem más CAM-termék kódjából vagy kimenetéből. Így a projekt szabadon használható és megosztható marad. A gyakorlatban:

- **Szívesen fogadjuk:** a saját modelljeit és projektfájljait; a kézzel írt programjait; a vezérlő- és gépkézikönyveket; a nyilvános G-kód-referenciákat (RS-274, ISO 6983); a saját gépén végzett méréseket és készített fényképeket.
- **Kérjük, ne küldje:** más CAM-program (például Fusion 360 vagy HSMWorks) által előállított G-kódot vagy posztprocesszorokat, azok szerszámkönyvtárait, a párbeszédablakaikról készült képernyőképeket vagy a súgójukból másolt szöveget. Még „így kellene kinéznie” példaként sem olvashatjuk el. Inkább írja le a saját szavaival a kívánt viselkedést.

## Az ügynöke nem csak a kódban segít

Kérje meg egyszerű szavakkal, valahányszor valami az útjában áll:

- **Magyaráztasson el vele egy lépést.** „Mit kér tőlem ez a felülvizsgálati megjegyzés?”, „Mit jelent ez a hiba?”, „Vezessen végig ezen az issue-n.”
- **Képernyőképek.** Körbe tud vágni egy képernyőképet a lényeges részre, vagy megjelenít egy CamCraft-panelt látható ablak nélkül a UI-tesztkörnyezeten keresztül – ez hasznos az előtte/utána képekhez, amelyek egy UI-módosításhoz kellenek.
- **Írassa meg.** Alakítsa a látottakat világos hibajelentéssé, PR-leírássá vagy hozzászólássá, azokkal a részletekkel, amelyeket a felülvizsgálók keresnek.
- **Olvastassa el vele a kézikönyvet.** Keresse meg vele a vezérlője kézikönyvének lényeges részét, vagy ellenőriztessen egy rövid G-kód-programot soronként.
- **Ellenőrizzen küldés előtt.** „Megvan a PR-leírásomban minden, amit a felülvizsgálók várnak?”

## Ha valami nem világos

1. Először kérdezze meg az ügynökét – elolvasta a projekt szabályait.
2. Kérdezzen a [CamCraft Discord](https://discord.gg/bBWjkAgX5) szerveren. Nincs túl apró kérdés.
3. Ha ez az oldal vagy az útmutató nem világos, az hiba: szóljon a Discordon, vagy nyisson egy issue-t. Inkább kijavítjuk a dokumentációt, mint hogy elveszítsünk egy segítőt.

## Mindannyian önkéntesek vagyunk

Itt mindenki a saját idejét adja, és minden apróság segít: egy hozzászólás, egy teszt a gépén, egy elírás javítása, egy hibát bemutató modell, egy PR. Legyen türelmes – egy felülvizsgálat néhány órát vagy egy napot is igénybe vehet. Legyen kedves – feltételezzen jó szándékot, köszönje meg mások munkáját, és a visszajelzés a munkáról szóljon, ne a személyről. Az új segítőket mindig szívesen látjuk.

## GYIK

**Nem ismerem a Rustot. Így is segíthetek?** Igen. Az ügynök írja a Rust-kódot; Ön irányítja, elolvassa, mit állít, mit csinált, és ellenőrzi, hogy az eredmény azt teszi-e, amit az issue kér. Sok segítséghez egyáltalán nem kell kód: egy build tesztelése a valódi gépén és vezérlőjén, egy modell és a hibásan lett G-kód elküldése, egy posztprocesszor összevetése a vezérlője kézikönyvével, egy kiadás kipróbálása és annak leírása, mi zavarta meg, vagy az útmutató javítása.

**Az AGENTS.md hosszú. El kell olvasnom?** Nem – az ügynöke olvassa el. Kezdje a fenti „Az első órája” résszel. Ha egy felülvizsgálat kér valamit, a hozzászólás megmondja, mit és miért.

**Attól tartok, hogy elrontok valamit.** A `main` ágat nem tudja elrontani: minden módosítás PR-en, felülvizsgálaton és a teszteken megy keresztül, és ezek nélkül semmi sem jut el egy gépre. Egy sehova sem vezető vázlat-PR nem kerül semmibe; zárja le, és próbálkozzon egy másik issue-val.

**Az ügynököm rossz irányba indult el.** Állítsa le, nézze meg, mit módosított (`git diff`), majd vagy terelje vissza, vagy kezdje újra egy friss ágon. Az issue-k maradjanak kicsik: egy hiba, egy PR.

**Mennyibe kerül, és mennyi időt vesz igénybe?** Egy kis javítás általában egy ügynök-munkamenet, és egy-két órányi figyelem Öntől, egy napra elosztva (a felülvizsgálat addig zajlik, amíg Ön mást csinál). Eleinte `effort:low` vagy `effort:medium` címkéjű issue-kat válasszon; ezek használják el a legkevesebbet az AI-előfizetéséből.

**A számítógépem kicsi vagy lassú.** Egyszerre egy issue-n dolgozzon egy worktree-ben, telepítse az sccache-t, és távolítsa el a worktree-ket, miután a PR-jeik be lettek olvasztva. A tesztelés és a hibajelentés ugyanannyit segít, mint a kód.

**Van CNC-gépem, de nincs fejlesztői környezetem.** A CNC-gépek tulajdonosai a leghasznosabb segítők közé tartoznak: a valódi vezérlők elkapják azt, amit a tesztek nem tudnak. Lásd fent a „Van egy CNC-gépem” részt, és írja meg a Discordon, mije van; kis programokat küldünk ellenőrzésre (először mindig üresjáratban vagy száraz futtatással).

**Elveszettnek érzem magam. Hol is kezdjem?** Köszönjön be a Discordon, és mondja el, mije van és mit szeret csinálni. Valaki mutat majd egy kis feladatot. Itt minden közreműködő egyetlen kis issue-val kezdte.

## Hol lehet beszélgetni

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) – kérdések, tesztgépek, egyeztetés.
- [craftydevs.org](https://www.craftydevs.org/) – a CamCraft és a SolidCraft, a nyílt forráskódú CAM- és CAD-páros, az egyes projektek webhelyére, GitHub-oldalára és állapot-irányítópultjára mutató hivatkozásokkal.

Köszönet a SolidCraft közreműködői útmutatójának, amelynek „először nézze meg, mi van nyitva”, „percek alatt működik” és „egy sorozat első PR-je” ötleteit itt átvettük (Apache-2.0).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
