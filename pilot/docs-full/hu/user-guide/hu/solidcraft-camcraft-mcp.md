> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# A SolidCraft és a CamCraft irányítása egyetlen külső ügynökkel

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Egyetlen külső MCP-kliens, például a Claude Code, egy beszélgetésen belül mindkét asztali alkalmazáshoz tud csatlakozni. A SolidCraft elkészíti az alkatrészt. A CamCraft importálja az elmentett geometriát, és beprogramozza a hozzá tartozó fogásokat. Ez nem azt jelenti, hogy a CamCraft beépített AI Chat funkciója működik SolidCraft-kliensként.

Ez az útmutató helyi fájlokat és két látható asztali ablakot használ. A szoftveres ellenőrzésnél megáll. Nem futtat gépet, és nem igazolja a gép biztonságát. A parancspéldákat a forráskód és a súgó alapján ellenőrizték, de nem próbálták ki teljes, kétalkalmazásos munkamenetben. Használja a telepített verziók eszközsémáit.

## A két ablak csatlakoztatása

Először telepítse mindkét asztali alkalmazást és a hozzájuk tartozó CLI-ket. Vegye fel a CLI-ket a `PATH` változóba, vagy az alábbiakban használja a futtatható fájlok teljes útvonalát. Hozzon létre ehhez a példához egy külön helyi mappát. A mappának már a SolidCraft indítása előtt léteznie kell. Az alábbiakban mindenhol cserélje le a `/home/USER/cad-cam-demo` szöveget a mappa abszolút útvonalára. Ne adjon az ügynöknek hozzáférést az Ön teljes felhasználói (home) mappájához.

Indítsa el az alkalmazásokat külön terminálokban:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Ez két különböző visszacsatolási (loopback) port, nem HTTP URL. Tartsa őket helyben; ne továbbítsa őket másik számítógépre, és ne tegye őket nyilvánosan elérhetővé. A SolidCraft a vezérlési tokent abból a fájlból olvassa ki, amelyet az alkalmazása ír az adott porthoz. Ne másolja be a tokent csevegésbe vagy klienskonfigurációba. A sandboxban futó csomagokról és a tokenfájl felderítéséről lásd a nyilvános [MCP-dokumentációt](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md).

Claude Code esetén illessze be ezeket a bejegyzéseket a projekt `.mcp.json` fájljába. A meglévő bejegyzéseket tartsa meg. Szükség esetén cserélje le a futtatható fájlok nevét teljes útvonalra. Windowson a JSON-útvonalakban a fordított perjelet `\\` formában írja (escape-elve).

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Indítsa újra a klienst, és hagyja jóvá a két kiszolgálóbejegyzést. Mindkét, a klienssel kommunikáló kiszolgáló stdio-n keresztül beszél MCP protokollon. Mindegyik CLI a saját alkalmazásablakához képez hidat. Más MCP-kliens esetén használja annak stdio-kiszolgálókhoz való konfigurációs formátumát ugyanezekkel a parancsokkal és argumentumtömbökkel; a `.mcp.json` a Claude Code sajátja. Ne regisztrálja ezeket a portokat Streamable HTTP végpontként.

A kliens eszközlistájával győződjön meg mindkét kapcsolatról. Kérje le a SolidCrafttól a `version {}` és a `inspect_design {}` hívás eredményét. Kérje le a CamCrafttól a `get_job {}` hívás eredményét. Mielőtt bármit módosítana, ellenőrizze, hogy a válaszok a kívánt ablakokat írják le. A kliens az eszközneveket kiegészítheti előtagként a kiszolgáló nevével. Ebben az útmutatóban a **SolidCraft** és a **CamCraft** a kiszolgálót jelöli; a kódként írt nevek az egyes kiszolgálók által közzétett eszközök, a kliensfüggő előtagok nélkül.

A `--connect` nélkül a CamCraft külön, ablak nélküli (headless) dokumentumot hoz létre. Az ablakában ezek a módosítások nem jelennek meg. Az ablak nélküli kiszolgálója rögzíti a modellcsatolásokat, de nem futtatja az ablak fájlfigyelőjét.

## Példa: lemez egy átmenő furattal

Üres példadokumentumokat használjon, ne meglévő munkát. Mielőtt elkezdi, mentse el a meglévő munkáit. Adja ezt az utasítást az ügynöknek:

> Készíts a SolidCraft segítségével egy milliméter mértékegységű, 40 × 30 × 10 méretű lemezt egy 6 mm-es átmenő furattal az X20 Y15 pontban. Mentsd el helyben. Importáld a CamCraftba, és készíts elő egy fúró műveletet egy előre méretre vágott nyersdarabon. Generáld le és ellenőrizd, de ne posztold. A gép vagy a posztprocesszor módosítása előtt kérdezz. Minden hibánál vagy váratlan méretnél állj meg. A kifejezett engedélyem nélkül ne küldj képernyőképet vagy CAD-adatot felhőszolgáltatónak.

### 1. Az alkatrész elkészítése és mentése a SolidCraftban

Ellenőrizze, hogy a SolidCraft dokumentumának mértékegysége milliméter. A telepített parancsok specifikációjának ellenőrzéséhez használja a `describe_command` eszközt a `{"id":"solid.box"}` és a `{"id":"solid.hole"}` argumentummal. A nyilvános [modellezési referencia](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) dokumentálja ezeket a parancsformákat. Küldje el sorban az egyes sorokat a **SolidCraft** kiszolgálónak:

| Eszköz | Argumentumok |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

A hasáb az alsó sarkától indul, nem a középpontjától. A `depth` nélküli furat mindenen átmegy. Ellenőrizze, hogy egyetlen végső test van, a befoglaló határok [0,0,0]-tól [40,30,10]-ig tartanak, és a furat átmegy a felső lapon. Mentés előtt vizsgálja meg az elemhibákat. A `.sc` mentésekor hagyja bekapcsolva a natív modell-gyorsítótárat. Az eszköz sikert jelző üzenetét ne tekintse az alakzat bizonyítékának.

A CamCraft olvassa a `.sc` és a `.solidcraft` konténereket, de csak a gyorsítótárazott végső geometriájukat. Nem játssza vissza a SolidCraft paramétereit, vázlatait vagy elemtörténetét. A jelenlegi olvasó a következőket követeli meg:

- egyetlen végső B-rep test, nem több test, nem rácsháló-test és nem összeállítás-példány;
- a terv gyökeréhez tartozó test, nem egy alkatrészben lévő test. A CamCraft a csatolt tervhez, elhelyezett másolathoz vagy elmozgatott alkatrészhez tartozó testet elutasítja, és az üzenetben megnevezi. Az alkatrész elhelyezését még nem alkalmazza (#6707).
- a dokumentum mértékegysége `mm`, `cm`, `m`, `in` vagy `ft` (a modell mindegyikben a valódi méretével rendelkezik);
- érvényes gyorsítótár, amelynek a dokumentumra és a hasznos adatra vonatkozó SHA-256 lenyomatai egyeznek;
- támogatott konténer/gyorsítótár-felépítés és `SCBREP05` testkódolás.

A jelenlegi gyorsítótár-felépítések: `solidcraft-model-cache/8` és `solidcraft-model-cache/10`, `solidcraft-truck-adapter/4` előállítóval. Egy újabb SolidCraft-mentés akkor is lehet inkompatibilis, ha a kiterjesztése `.sc`. Olvassa el az elutasítás szövegét; ne kerülje meg, és ne nevezze át a kiterjesztést.

Ha a natív importálást a program elutasítja, használja a **SolidCraft** `export` eszközét ezzel: `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Ezután az alábbi CamCraft-importáláshoz és -csatoláshoz ezt a STEP-útvonalat használja. Ha a tervben más testek is vannak, csak a kívánt alkatrészt exportálja; használja a SolidCraft `bodies` exportszűrőjét a tényleges testnevekkel. A STEP a geometria átadására szolgál, nem parametrikus és nem alkalmazások közötti előzményátvitel. Egy alkatrészeket tartalmazó terv (csatolt terv, elhelyezett másolat vagy elmozgatott alkatrész) STEP-másolata összeállítás STEP-fájl. A CamCraft ezt elutasítja, és az üzenetben megnevezi, ha az összeállítás egy alkatrészt elmozgat, elforgat vagy megismétel, mert az összeállításbeli elhelyezéseket még nem alkalmazza (#6707).

### 2. Importálás és a csatolás ellenőrzése a CamCraftban

Küldje el ezeket a hívásokat a **CamCraft** kiszolgálónak. Amikor az ablak rákérdez, engedélyezze pontosan annak az egy fájlnak a beolvasását:

| Eszköz | Argumentumok |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

A fájlból történő importálás már csatolja is a modellt. A `get_job` eredményében vizsgálja meg a `models[].source` mezőt: ez rögzíti a `path` és a `sha256` értéket. Az ablakban ellenőrizze a méreteket és a tájolást. Egy modell által már használt név azt a modellt frissíti, ezért a `Plate` nevet ne használja újra egy másik, független alkatrészhez.

Meglévő modell kifejezett csatolásához használja a **CamCraft** `set_model_link` eszközét ezzel: `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Ez rögzíti a fájl aktuális lenyomatát; a fájlt **nem** importálja. Ha a geometria eltér, a csatolás beállítása előtt szinkronizálja a `import_model` eszközzel. A figyelés leállításához használja ugyanazt az eszközt ezzel: `{"model":"Plate","path":null}`. A `set_model_link` a `tools.rs::all()` által összeállított regiszterben található. A `LinkWatch` belső ablakszolgáltatás, nem meghívható MCP-eszköz.

### 3. A fúró művelet elkészítése a CamCraftban

Ez a példa olyan nyersdarabból indul ki, amely már a lemez befoglaló hasábjának méretére van vágva. Nem végez síkmarást az előgyártmányon, és nem marja meg a külső kontúrját. Először vizsgálja meg és kézzel hagyja jóvá a példagép kiválasztását. Ez egy szoftveres sablon, nem az Ön fizikai gépének igazolt leírása.

| Eszköz | Argumentumok |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Győződjön meg arról, hogy a `DR-0600` a telepített katalógusban 6 mm-es fúró. Generálás előtt ellenőrizze az elérését, a szerszámtartót, az előtolásokat, az orsófordulatszámot, a furatkoordinátákat, a mélységeket, az átfúrási túlfutást, az előgyártmányt és az MKR-t. Itt az MKR a lemez felső sarka. A `detect_holes` egy meglévő Drill (fúró), Bore (furat) vagy Thread (menet) műveletet tölt ki; az argumentuma a művelet `name` értéke, nem a modell. Ellenőrizze, hogy pontosan a kívánt furatot találta meg. Üres vagy váratlan furatlista esetén ne folytassa.

Zsebeket tartalmazó alkatrésznél ehelyett a **CamCraft** `detect_pockets` eszköze ezzel: `{"model":"Plate"}` kilistázza a felismert zsebeket és hornyokat anélkül, hogy műveletet hozna létre. Az átvizsgálás után hívja meg úgy, hogy a visszaadott elem `index` értékét adja meg `create` paraméterként, továbbá egy kompatibilis, a dokumentumban lévő szerszámot (`tool`) és egy művelet `name` értékét. Például a `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` csak akkor érvényes, ha ezt a szerszámot már hozzáadta, és a 0 jelű elemet megerősítette. Az átmenő furatos lemezhez nincs szükség zsebmarási műveletre. A felismerés a geometrián alapul, nem ígéri, hogy minden CAD-elem megfeleltethető egy CAM-műveletnek.

### 4. Generálás, ellenőrzés és mentés a CamCraftban

| Eszköz | Argumentumok |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Olvasson el minden generálási megjegyzést és ellenőrzési észrevételt. A `verify` a következőket adja vissza: `ok`, `held_by`, műveleti észrevételek és egy programszintű `gate`. A sikeres MCP-üzenetváltás még nem jelent sikeres ellenőrzést. Elutasítás, elavult pálya, blokkoló figyelmeztetés vagy sikertelen kapu (gate) esetén álljon meg. Szüntesse meg az okot, és ellenőrizzen újra; ne távolítson el biztonsági ellenőrzést azért, hogy sikeres legyen az eredmény. Amikor a program rákérdez, hagyja jóvá a projekt írását. Az elmentett `.cc` projektet tartsa a CAD-fájltól elkülönítve.

## A CAD-fájl módosítása úgy, hogy a program ne változzon észrevétlenül

A SolidCraftban a szándékos geometriamódosítást ugyanarra a `.sc` útvonalra mentse. A STEP-es kerülőút esetén exportálja újra a STEP-fájlt ugyanarra a csatolt STEP-útvonalra; a `.sc` mentése önmagában nem módosítja azt a STEP-fájlt.

Amíg a CamCraft projektje nyitva van az asztali ablakban, a `LinkWatch` körülbelül másodpercenként egyszer ellenőrzi a csatolt fájlokat. A méret vagy a módosítási idő megváltozása után ellenőrzi az ellenőrzőösszeget. Egy új SHA-256 érték az `UpdateModel` révén, ugyanazon a modellnéven, újraimportálást állít sorba. Az érintett műveletek **Stale** (elavult) állapotúak lesznek; az abból a modellből készült előgyártmány is frissül. Magától semmi sem generálódik újra, és semmi sem kerül posztprocesszálásra. Hiányzó vagy nem olvasható forrás esetén a régi modell a helyén marad, és a program jelzi a problémát. Mielőtt továbblépne, várja meg az importálás végét, és ellenőrizze a modell és a műveletek állapotát a `get_job` segítségével.

Furat szerkesztése után ellenőrizze újra az elemkijelöléseket, és futtassa újra a `detect_holes` eszközt. Zseb szerkesztése esetén vizsgálja meg újra a `detect_pockets` eredményét, és ellenőrizze a művelet geometriáját és mélységeit. Ezután kifejezetten generáljon és ellenőrizzen újra. A felület nélküli (headless) CamCraftnak nincs automatikus fájlfigyelője: saját maga ismételje meg az `import_model` hívást ugyanazzal a modellnévvel. Az abszolút elérési utak elkerülik a félreérthetőséget; az asztali ablakban használt relatív hivatkozások a mentett projekt mappájához képest oldódnak fel.

## A lapkijelölések a SolidCraft-neveket követik

Egy SolidCraft `.sc` terv (10-es modell-gyorsítótár-formátum) a modell háromszöglapjai mellett megőrzi minden lap SolidCraft-nevét. Az a 10-es formátumú fájl, amelynek nevei nem illeszkednek a háromszöglapokhoz, a korábbiak szerint importálódik, egyetlen megjegyzéssel.

A modell újraimportálásakor egy művelet lap- vagy felületfolt-kijelölése a SolidCraft-név alapján követi a lapját. A kijelölés csak akkor követi, ha a nevek nem hagynak kétséget: pontosan egy azonos fajtájú új lapnak vannak ugyanazok a nevei. A követés a frissítés visszavonási lépésének része.

A követett kijelöléssel rendelkező művelet felülvizsgálati sort kap. A felülvizsgálati sor visszatartja a posztprocesszálást, amíg Ön felülvizsgáltként meg nem jelöli a műveletet. Minden olyan kijelölést, amely nem tud követni, megnevez az újraimportálási üzenet és az `import_model` eredményének `picks` kulcsa. Jelölje ki újra ezeket a lapokat. A projektfájl a modell forráslap-rekordját az opcionális `source_faces` kulcs alatt menti.

## Visszavonás, jóváhagyás és adatvédelmi határok

- **Két visszavonási verem:** a CamCraft `undo {}` csak a CamCraft előzményeit módosítja. A SolidCraft `undo {}` csak a SolidCraft előzményeit módosítja. A beszélgetés nem elosztott tranzakció. A CamCraft AI Chat **Undo Turn** funkciója nem vonja vissza egy külső kliens SolidCraft-módosításait. Visszavonás előtt vizsgálja meg mindkét alkalmazást; az ügynök hívásai között egy ember is végezhetett szerkesztéseket.
- **A fájlok különállóak:** egy importálás visszavonása nem vonja vissza a SolidCraft mentését. Az ablak fájlfigyelője visszavonás után nem alkalmazza újra azonnal ugyanazt a fájl-ellenőrzőösszeget; egy másik fájlmódosítás újabb importálást indíthat. Ha az a szándékolt közös állapot, mentse kifejezetten a visszaállított CAD-geometriát.
- **Kézi megerősítés:** tartsa bekapcsolva a külső kliens jóváhagyáskérő funkcióit. Követeljen kifejezett megerősítést a `post`, a `load_machine` és az `edit_machine` hívásához, úgy, hogy a pontos argumentumok láthatók legyenek. A CamCraft élő ablakos jóváhagyási kapuja ezeket a hívásokat soha nem hagyja jóvá automatikusan. A fájlok és a korlátok módosításai is kérhetnek megerősítést. Ha egy kapuzott hívás az élő ablakon fut, a CamCraft egy `"Approve <tool>?"` párbeszédablakot nyit meg a CamCraft ablakában, és elutasítja a hívást, amíg Ön ott jóvá nem hagyja; ezután a kliensnek ugyanazt a hívást ugyanazokkal az argumentumokkal újra el kell küldenie (ha egy másik CamCraft-párbeszédablak van nyitva, először zárja be, majd próbálja újra). A felület nélküli (headless) szerver nem biztosít ilyen ablakos jóváhagyási felületet; ne feltételezze, hogy biztosít. Ez az útmutató egyetlen `post` hívást sem végez. Minden későbbi posztprocesszálás előtt egy embernek meg kell erősítenie a gépet, a vezérlőt, a posztprocesszort, a munkadarab-befogást, a szerszámokat, az eltolásokat és a kimeneti elérési utat. A szoftveres ellenőrzés nem tanúsíthat egy gépet.
- **Felhővel kapcsolatos adatvédelem:** a helyi MCP-kapcsolat nem teszi helyivé a külső ügynököt. Az eszközök argumentumai és válaszai CAD-paramétereket, neveket, méreteket, fájlelérési utakat és képernyőképeket küldhetnek a modell szolgáltatójának. Felhőalapú modell használata előtt szerezzen kifejezett engedélyt ezekre az adatokra. Ellenkező esetben használjon valóban helyi/offline ügynököt és modellt. Ellenőrizze az adott kliens saját hálózati, naplózási és adatmegőrzési beállításait. A CAD átadási fájlokat tartsa helyi lemezen; ne illessze be a nyers bájtjaikat a beszélgetésbe.
- **Nincs örökölt adatvédelmi kapu:** a CamCraft alkalmazáson belüli `ai_offline_only` beállítása, a kijelölés/képernyőkép kapcsolói és a szolgáltatói válaszkorlátok nem vezérlik a külső klienst. Ne feltételezze, hogy az eltávolítja a képblokkokat, vagy érvényesít egy javasolt, szerverenkénti felhőszabályzatot. A külső kliensben tiltsa le a képet visszaadó eszközöket, hacsak nincsenek jóváhagyva. A csak olvasási hívásokat is vizsgálja felül: egy terv beolvasása akkor is felfedheti azt, ha egyetlen fájl sem változik.

## Források és további olvasnivaló

A CamCraft interfészszerződéseit ennél a verziónál ellenőrizték: `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Eszközjegyzék és sémák](../../crates/app/src/mcp/tools.rs), a hozzá tartozó [modellcsatolási eszköz](../../crates/app/src/mcp/model_link_tools.rs), valamint a [generált eszközreferencia](../agents/mcp-tools.md).
- [CLI-híd](../../crates/app/src/mcp/bridge.rs), [indítási opciók](start-options.md) és [élő jóváhagyási kapu](../../crates/app/src/mcp/live.rs).
- [Natív SolidCraft-olvasó](../../crates/kernel/src/solidcraft/mod.rs), [gyorsítótár-korlátozások](../../crates/kernel/src/solidcraft/cache.rs) és [az ablak csatolásfigyelője](../../crates/ui/src/model_link_watch.rs).

A SolidCraft nyilvános MCP-dokumentációjára és modellezési referenciájára fent, a `69ac4646de58dc64befd804157e95120a1622803` verziónál mutatnak hivatkozások. A telepített verzió változásaiért olvassa el ezeket. Ezek interfészreferenciák, nem pedig annak bizonyítékai, hogy ezt az útmutatót mindkét alkalmazáson lefuttatták.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
