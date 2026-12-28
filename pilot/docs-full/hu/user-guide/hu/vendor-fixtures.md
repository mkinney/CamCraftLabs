> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Gyártói befogókészülék vagy satu STEP-modelljének használata

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A felfogólapok, alaplapok és moduláris satuk gyártói STEP-modelleket tesznek közzé az eszközeikről. Ez az oldal bemutatja, hogyan hozhat be egy ilyet a CamCraftba befogókészülékként, hogyan forgathatja a megfelelő tájolásba, helyezheti el a gépen, és mentheti a befogókészülék-könyvtárba. Az alábbi feliratok megegyeznek az alkalmazásban láthatókkal.

## 1. Nyissa meg a modellt: mértékegység és méretarány

1. Válassza a **File > Model** menüpontot (Ctrl+O), és jelölje ki a `.step` (vagy `.stp`) fájlt.
2. A hüvelyk mértékegységet megadó STEP-fájlt a CamCraft hüvelykben olvassa be, és milliméterben jeleníti meg. Ellenőrizzen egy ismert méretet a gyártó műszaki rajza alapján (például egy lemez teljes hosszát). Ha az eltérés 25.4-szeres, a fájl mértékegysége nem az, amit a műszaki rajz megad; mielőtt folytatná, kérjen a gyártótól metrikus vagy javított modellt.
3. A felfogás **Post** oldalán van egy **Program units** választó: **Millimeters** vagy **Inches**. Módosítja a számok megjelenítését és beírását, valamint a posztolt program mértékegységét. Magát a modellt a program mindig milliméterben tárolja.
4. A CamCraft elutasítja az olyan STEP-összeállítást, amely az előfordulásain keresztül elmozgat, elforgat vagy megismétel egy alkatrészt, és az üzenet megnevezi a testet. A CamCraft még nem alkalmazza az összeállítási elhelyezéseket (#6707). A #6707 előtt az ilyen alkatrész rossz helyre került, vagy csak egy példányban jelent meg. Kérje a gyártótól a modellt egyetlen alkatrészként, vagy exportálja egy CAD-programból egyetlen alkatrészként, az összeállítási struktúra nélkül.

## 2. Tájolja úgy, hogy az asztalon üljön

A modellnek a felfogó felületével lefelé kell a gépasztalon ülnie.

1. Jelölje ki az importált modellt a böngészőfában a **Model** oldalának megnyitásához. A **Turn X+ / X- / Y+ / Y- / Z+ / Z-** gombok a modellt a globális tengelyek körül negyed fordulattal forgatják el, és azonnal érvénybe lépnek.
2. Bármely más szöghöz írja be a **Tilt about X (roll)**, **Tilt about Y (pitch)** és **Turn about Z (yaw)** értékét fokban (az elmozgatásához pedig az **X**, **Y**, **Z** értéket), majd nyomja meg az **Apply** gombot. Minden módosítás egy visszavonási lépés. (A **Setup > Origin** alatti forgatási és **Align WCS (3-2-1)** vezérlőelemek a felfogás munkadarab-koordináta-rendszerét mozgatják, nem a modellt. Ne használja őket befogókészülék felállítására.)
3. Mielőtt folytatná, nézze meg a modellt felülről: az alkatrésznek úgy kell állnia, ahogyan a gépen fog ülni.

## 3. Jelölje meg befogókészülékként

1. A böngészőfában nyissa meg a modell menüjét, és válassza a **Use as fixture** parancsot (vagy a visszavonásához a **Stop using as fixture** parancsot).
2. A program a befogókészüléknél ellenőrzi a szerszámpályákkal való ütközéseket. A készüléket nem munkálja meg: a CamCraft elutasítja az olyan műveletet, amelynek forrása befogókészülék.
3. Ha közvetlenül fájlból szeretne befogókészüléket hozzáadni, nyissa meg a felfogás **Fixtures** csomópontját, és válassza az **Import fixture…** parancsot.

## 4. Helyezze el a gépen

1. Nyissa meg a **Setup > Setups** menüpontot, keresse meg a befogókészüléket a **Fixtures** szakaszban, és válassza a sorában a **Locate part…** parancsot.
2. Adjon meg egytől háromig terjedő számú illesztést: jelölje ki az alkatrész egy lapját vagy csúcspontját, majd a befogókészülék azon lapját vagy csúcspontját, amelyen az felfekszik. Jellemző illesztés egy fenékfelület, egy álló pofa és egy ütköző (három pont, 3-2-1).
3. Szükség esetén adjon meg eltolást milliméterben vagy elforgatást fokban, majd válassza az **Apply locate** parancsot. A CamCraft elutasítja az olyan elhelyezést, amely az alkatrészt a befogókészülék belsejébe teszi, és megindokolja.
4. Ugyanez az elhelyezés elindítható az alkatrész modelloldalán lévő **Locate in fixture** sorból is.

## 5. Mentse a könyvtárba, és használja újra

1. A felfogás **Fixtures** csomópontján válassza a **Save fixture to library…** parancsot. A CamCraft rákérdez, mielőtt lecserél egy azonos nevű bejegyzést.
2. Egy másik felfogásban vagy dokumentumban nyissa meg a **Fixtures** csomópontot, válassza az **Insert from library…** parancsot, majd jelölje ki a bejegyzést.

## 6. Ismerendő korlátok

- **Nem változtatható pofanyílás.** A gyártótól származó satumodellnek egyetlen pofanyílása van. Modellezze azzal a nyílással, amelyet használni fog, vagy használja a beépített parametrikus satukat (megjelent a #802 PR-ben, #788).
- **A felfogólap furathálója.** A beépített felfogólapok egyetlen lépésben helyezik el a befogókészülékeket a furathálón (megjelent a #823 PR-ben, #819). A lemez furathálóján kívüli befogókészülék elhelyezéséhez használja a **Locate part…** parancsot.
- **Ellenőrizze a biztonsági távolságokat.** A modell csak annyira pontos, amennyire a gyártó fájlja. Az első fogás előtt ellenőrizze a biztonsági távolságot a valódi eszközön.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
