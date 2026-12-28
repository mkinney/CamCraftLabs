+++
title = "MI-ügynökök (MCP)"
description = "Egy MI-ügynök vezérelheti a CamCraftot: beállítás, futási módok, eszközök, visszavonás és biztonság."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A CamCraft tartalmaz egy [Model Context Protocol](https://modelcontextprotocol.io) (MCP) szervert. A hozzá csatlakozó MI-ügynök ugyanúgy állíthat össze egy munkát, ahogy Ön tenné az ablakban: modellt importálhat, megadhatja az előgyártmányt, szerszámokat és műveleteket adhat hozzá, szerszámpályákat generálhat, ellenőrizheti azokat, posztprocesszálhatja az NC programot, és visszavonhatja, amit tett. Az ügynök minden módosítása ugyanazt a visszavonható parancsot futtatja, amelyet az ablak is használ, így az ellenőrzések és a visszavonási előzmények azonos módon működnek.

## A szerver indítása

A szerver a parancssori eszköz része:

```
camcraft-cli mcp
```

JSON-RPC 2.0 protokollon kommunikál a szabványos bemeneten és kimeneten, soronként egy üzenettel (az MCP stdio átvitele), így a stdout kimenetre soha semmi más nem kerül. Rendes esetben nem kézzel futtatja: egy MCP kliens indítja el gyermekfolyamatként, és az kommunikál vele.

### Futási módok

| Mód | Indítás | Amit az ügynök vezérel |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Egyetlen dokumentum, amelyet a szerver a memóriában tart. Nincs ablak. |
| **A megnyitott alkalmazáshoz csatolva** | Indítsa el az alkalmazást a `camcraft-ui --mcp-port <port>` paranccsal (vagy állítsa be a `CAMCRAFT_MCP_PORT` változót), majd a kliens futtatja a `camcraft-cli mcp --connect 127.0.0.1:<port>` parancsot | A megnyitott ablakban lévő dokumentum, élőben: Ön figyelheti az ügynök munkáját, és annak lépései az ablak visszavonási előzményeibe kerülnek. |

A csatolt mód ki van kapcsolva, hacsak nem kéri. Az alkalmazás csak a visszacsatolási (loopback) címen (127.0.0.1) figyel, egyszerre egy klienst szolgál ki, és alapértelmezés szerint bontja a kapcsolatot azzal a klienssel, amely 300 másodpercig nem küld teljes sort. Az aktív `--mcp-port` munkamenet 30 perc után (vagy a `--mcp-idle-timeout` értéke után, ha az hosszabb) is átadja a helyét, ha egy másik kliens csatlakozásra vár. Az a sorban álló kliens, amely szabályos lezárás előtt üzenetet küldött, továbbra is várakozónak számít, mert a TCP nem tudja megkülönböztetni a szabályos lezárást a csak a küldési irány lezárásától (write-side half-close), amely választ vár. A `0` port egy szabad portot választ.

Hosszabb tétlenségi időkorláthoz adja meg ezt: `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800`. A `CAMCRAFT_MCP_IDLE_TIMEOUT` ugyanezt az értéket adja meg; a kapcsoló élvez elsőbbséget. Nemnegatív, egész másodpercértéket használjon, amely elfér egy 64 bites előjel nélküli egész számban. A `0` kikapcsolja a tétlenség miatti lejáratot, a UI-kapcsolaton történő hitelesítés után is, és kikapcsolja a 30 perces munkamenet-átadást is. Az üres környezeti változó az alapértelmezett értéket használja. Az érvénytelen érték megnevezett hibával leállítja az indítást. A UI-kapcsolat továbbra is érvényes hello üzenetet követel meg öt másodpercen belül. A sorhosszkorlátok, az egyetlen klienshez kötött használat és a leállítás változatlan. Ezt a kapcsolót az alkalmazáson állítsa be, ne a stdio hídon. A híd nem csatlakozik újra automatikusan, ha az alkalmazás bont egy kapcsolatot.

<a id="setting-up-an-mcp-client"></a>

### MCP kliens beállítása

A kliensben **helyi stdio** szervert használjon. A kliens indítja el a `camcraft-cli` programot; ne adja meg az alkalmazás TCP címét HTTP vagy SSE URL-ként. A csatolt mód is a CLI-t használja stdio hídként.

Ezeket az utasításokat a v0.26.0 utáni CamCraft forráskód és a hivatkozott kliensdokumentáció alapján ellenőriztük. A kliensek menüi változhatnak.

#### A telepített futtatható fájl megkeresése

A teljes elérési utat használja, ne egy olyan puszta parancsot, amely a kliens PATH változójától függ. A teljes telepítést tartsa meg, az asset fájlokkal együtt.

| Operációs rendszer és telepítés | A CLI elérési útja | Az alkalmazás elérési útja csatolt módhoz |
|---|---|---|
| macOS, az alkalmazás ide áthelyezve: `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows telepítő, alapértelmezett felhasználónkénti mappa | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows hordozható zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB vagy RPM | `/usr/lib/camcraft/camcraft-cli` (a `/usr/bin/camcraft-cli` is becsomagolja) | `/usr/lib/camcraft/camcraft-ui` (a `/usr/bin/camcraft` is becsomagolja) |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

macOS rendszeren az alkalmazás eltérő helye megváltoztatja az előtagot. A Windows telepítő alapértelmezés szerint felhasználónként telepít. Az **all users** módja ehelyett a `%ProgramFiles%\camcraft` mappát ajánlja fel. Mindkét mappa módosítható. A parancsikon céljában szereplő tényleges mappát használja. A `%LOCALAPPDATA%` vagy `%ProgramFiles%` változót bontsa ki teljes elérési útra, mielőtt egy kliensbejegyzésbe írná; a táblázatban szereplő ezen rövidítések nem hordozható kliensváltozók. A hordozható archívum bárhová kicsomagolható. AppImage, Flatpak vagy Snap esetén az adott csomag indítási módját használja; ne feltételezze, hogy a belső futtatható fájl elérési útja megegyezik a tarballéval.

A Windows és Linux mappákban a futtatható fájl mellett szükség van az `assets/posts` és az `assets/machines` mappára. A macOS csomag ezeket itt tárolja: `Contents/Resources/assets`. A telepített futtatható fájlra mutató szimbolikus hivatkozások a v0.25.0 óta támogatottak. A bináris fájl **másolata** önmagában nem telepítés: nem találja meg ezeket az asset fájlokat. Ne helyezze át a mappájából.

Az alábbi példák a macOS elérési utat használják. Használat előtt cserélje le a saját telepítési útvonalára. JSON-ban a Windows fordított perjeleit escape-elni kell, például `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. TOML-ban az olyan literális karakterláncban, mint a `'C:\CAM Tools\CamCraft\camcraft-cli.exe'`, nem kell megkettőzni a fordított perjeleket. JSON vagy TOML parancsértéken belül ne tegyen shell-idézőjeleket.

#### Headless vagy csatolt mód kiválasztása

| Kliens | Headless konfiguráció | Csatolt konfiguráció |
|---|---|---|
| Claude Code | `claude mcp add`, utolsó argumentumként `mcp`, lásd alább | Ugyanaz a parancs, ezzel: `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Ugyanaz a bejegyzés, ezzel: `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Ugyanaz a tábla, ezzel: `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Ugyanaz a bejegyzés, ezzel: `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

**Csatolt** módhoz először indítsa el a telepített alkalmazást. macOS Terminalban:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Linuxon ugyanígy tegye idézőjelbe a telepített alkalmazás teljes elérési útját. Windows PowerShellben használja a hívás operátort és a saját tényleges elérési útját, például:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Hagyja nyitva ezt az alkalmazást. A kliens konfigurációjában ugyanazt a portot adja meg. Válassza le a többi csatolt klienst: az alkalmazás egyszerre csak egyet szolgál ki. A `0` port esetén olvassa ki az alkalmazás naplójából a kiválasztott portot, és írja azt az alábbi `7777` helyére. A felület nélküli (headless) módhoz nem kell alkalmazás, és ez a mód nem osztozik a nyitott ablak dokumentumán és visszavonási előzményein. Minden felület nélküli folyamat a saját dokumentumát tárolja a memóriában. Ha a későbbi módosításokat a folyamat kilépése után is meg kell tartania, mentse a projektet kifejezetten.

#### Claude Code

Futtassa a parancsértelmezőben az alábbi parancsok **egyikét**. A `--` előtti kapcsolók a Claude Code-hoz tartoznak; az utána következő parancs és argumentumok a CamCrafthoz. A felhasználói hatókör (user scope) a bejegyzést a `~/.claude.json` fájlban tárolja, minden projektre érvényesen.

Felület nélküli:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Csatolt:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Windowson ugyanezt a parancsot használja, a Windows alatti futtatható fájl idézőjelbe tett elérési útjával. Ne írjon `&` jelet az elérési út elé: a fájlt a Claude Code indítja el, nem a PowerShell. Módváltáshoz távolítsa el a régi bejegyzést a `claude mcp remove --scope user camcraft` paranccsal, majd adja hozzá a másik formát. Indítson új Claude Code-munkamenetet. A kapcsolat állapotát és az eszközjogosultságokat a `claude mcp get camcraft` vagy a `/mcp` paranccsal ellenőrizheti. Lásd a [Claude Code MCP-referenciát](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Nyissa meg a **Settings > Developer > Edit Config** menüpontot. Illessze be a `camcraft` bejegyzést a meglévő `mcpServers` objektumba; a többi szervert tartsa meg.

| Operációs rendszer | Konfigurációs fájl |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Felület nélküli:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Csatolt, az alkalmazás figyelőjének (listener) elindítása után:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Mentse a fájlt, lépjen ki teljesen a Claude Desktopból, majd nyissa meg újra. A CamCraft eszközeit a **Connectors** alatt ellenőrizheti. Magának a CamCraftnak nincs szüksége sem Node.js-, sem `npx`-burkolóra. Lásd a hivatalos [útmutatót a helyi szerverek beállításához](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Illesszen be **egy** táblát a `~/.codex/config.toml` fájlba (vagy az egyéni `CODEX_HOME` mappa alatti konfigurációba). Ne deklarálja kétszer ugyanazt a táblát. Egy megbízható projekt `.codex/config.toml` fájlja is tartalmazhatja ezt a bejegyzést.

Felület nélküli:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Csatolt:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Indítson új Codex-munkamenetet. A `codex mcp list` parancs kilistázza a regisztrált szervereket; a terminálos kliensben a `/mcp` paranccsal ellenőrizheti az elérhető eszközöket. Lásd a [Codex MCP-referenciát](https://developers.openai.com/codex/mcp).

#### Cursor

Használja a projektben a `.cursor/mcp.json` fájlt, vagy a számítógép összes projektjéhez a `~/.cursor/mcp.json` fájlt. Illessze be a szervert a meglévő objektumba. Ezek a szerkesztő/CLI helyi beállításai, nem egy felhőben futtatott Cloud Agent konfigurációja.

Felület nélküli:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Csatolt:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Mentse a fájlt. Ellenőrizze a szervert a Cursor MCP-beállításaiban, engedélyezze, és szükség esetén csatlakoztassa újra. Az első ellenőrzés alatt hagyja bekapcsolva az eszközhasználat jóváhagyását. Lásd a [Cursor MCP-referenciát](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Kapcsolati hibák diagnosztikája

| Tünet | Ellenőrzés és teendő |
|---|---|
| A futtatható fájl nem található, `ENOENT`, vagy a folyamat nem indul el | Ellenőrizze a teljes elérési utat a kliens környezetéből. A szóközök maradjanak egyetlen parancs-karakterláncon belül. Windowson a `camcraft-cli.exe` fájlt használja. A terminál PATH változója eltérhet az asztali kliensétől. |
| `no posts folder found` vagy `no machines folder found` | Állítsa helyre a teljes csomagot. A telepített futtatható fájlt vagy egy arra mutató szimbolikus linket használjon, ne a bináris fájl másolatát. Az eszközlista sikeres lekérése önmagában nem bizonyítja, hogy a posztprocesszorok fájljai megvannak. |
| A `camcraft-cli: mcp --connect ...` a kapcsolat elutasítását jelzi | Először indítsa el az alkalmazást a `--mcp-port 7777` kapcsolóval. A portnak egyeznie kell. Ne állítson be HTTP/SSE-kapcsolatot. |
| A csatolt kliens várakozik, vagy megszakad a kapcsolata | Válassza le a másik klienst. Az ötperces tétlenségi időkorlát után csatlakozzon újra. Ellenőrizze az alkalmazás naplóját és a kliens MCP-naplóját. |
| A konfiguráció szerkesztése után nincsenek eszközök | Ellenőrizze a JSON/TOML szintaxist, indítsa újra vagy csatlakoztassa újra a klienst, és ellenőrizze a szerver állapotát és jogosultságait a kliensben. |
| Egy eszköz elutasít egy fájl elérési útját | Olvassa el az üzenetben megnevezett okot. Abszolút elérési utat adjon meg a szervert futtató számítógépen. Ellenőrizze a hozzáférést és az eszköz korlátozásait. Élő (csatolt) módban az `open_project` és a `new_document` nem hajlandó lecserélni a megnyitott dokumentumot; használja az alkalmazásban a File > Open vagy a File > New menüpontot. Ne enyhítsen egy elutasításon azért, hogy egy teszt sikeres legyen. |

## Mit tud egy ügynök

A szokásos munkamenet: `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. A szerver a kliens első üzenetére adott válaszában ugyanezt közli, a `get_job` pedig bármikor visszaadja a teljes dokumentumot. Az aktuális, mérvadó eszközlista az, amit a kliens `tools/list` hívása visszaad; az alábbi csoportok a jelenlegi `main` eszközei.

| Terület | Eszközök |
|---|---|
| Dokumentum és előzmények | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Súgó | `list_tips` |
| Modellek, modellcsoportok és megosztott geometriák | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF- és SVG-profilok | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Gravírozandó szöveg | `insert_text` |
| Gyorsműveletek (alakzatok méretek alapján) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Körvonalas betűtípusú szöveg (zárt alakzatok) | `insert_outline_text` |
| Felfogások és nullponteltolások | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Befogókészülékek és munkadarab-befogás | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Szerszámok és szerszámtartók | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Anyagok és forgácsolási adatok | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Felfogási lap | `export_setup_sheet_pdf` |
| Szimulációs feladat | `export_sim_job` |
| Szerszámtestek és szerszámszámok | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Szerszám-alkatrészek és összeállítások | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Műveletek | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Mintamappák | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Furatminták számadatokból (modell nélkül) | `add_hole_pattern` |
| Lemezterítés (állapot nélküli elrendezés) | `nest_sheet` |
| Egy kijelölt furat felvétele egy furatlistába vagy eltávolítása onnan | `add_picked_hole`, `remove_picked_hole` |
| Síkbeli (planar) művelet döntött síkja (3+2) egyetlen kijelölt sík lapból | `set_tilt_from_face` |
| Geometria kijelölése | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generálás, ellenőrzés, posztprocesszálás | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie névleges ellenőrzés | `create_agie_inspection`, `export_agie_inspection` |
| Tapintóval mért eredmények importálása | `import_probe_results` |

A dokumentumfülek eszközei csak csatolt, élő ablakban működnek. A `list_documents` stabil azonosítókat ad vissza, és jelzi az aktív fület. Az `activate_document` és a `close_document` elutasítja a kérést, amíg egy posztprocesszor fut vagy leáll. A többi MCP-eszköz az aktív fülre hat; a grafikus felületen végzett fülváltásokról az ügynök nem kap értesítést. A várakoztatott munka addig vár, amíg a füle újra aktív nem lesz.

A megosztott geometria egy névvel ellátott kijelöléslista, amelyet a műveletek majd közösen használhatnak; a műveletek még nem tudnak hivatkozni rá. A `create_shared_geometry` a `picks` paramétert (alkatrészmodellek vagy DXF-profilok `list_features` szerinti azonosítói; a pontos ismétlődéseket elhagyja) és egy nem kötelező címkét fogad, és a geometriának állandó `GeometryN` kulcsot ad. Az átnevező és a törlő eszköz a kulcsot vagy a címkét fogadja. Az átnevezés megtartja a kulcsot és a kijelöléseket; a törlés egyetlen modellt sem érint, és a visszavonás visszahozza a geometria kijelöléseit. Minden módosítás egy visszavonási lépés, a hibás kijelölést, az üres vagy már foglalt címkét és az ismeretlen nevet pedig a program a hibás elemet megnevezve, módosítás nélkül utasítja el. A `list_shared_geometries` csak olvas. A megosztott geometriák a projektfájlba mentődnek; az ilyet tartalmazó projektet régebbi programverzió nem tudja megnyitni.

A `list_tips` adatként adja vissza a súgótippeket. Csak olvas, és nem módosítja sem a dokumentumot, sem a visszavonási előzményeket. Ugyanez a négy tipp megtalálható az ablakban a **Help > Tips** menüpontban, a kezdőlap pedig egy tippet megjeleníthet a szokásos műveletek alatt. A kezdőlapi tipp rejtve marad, amíg generálás, importálás, MI-munka vagy az előgyártmány előzetes kiszámítása fut. A **Don't show again** választást a program a felhasználónkénti beállításokban tárolja, a **Help > Tips** pedig továbbra is elérhető, és vissza tudja állítani a kezdőlapi tippet. A **Show me** megnyitja a tipphez tartozó útmutatóoldalt.

A `finish_setup_guide` egyetlen hívással új felfogást hoz létre. A nem kötelező `builtin` vagy `path` paraméter saját gépet ad a felfogásnak, a nem kötelező `post` paraméter (beépített posztprocesszornév a `list_posts` listájából) pedig saját posztprocesszort; ha a `post` elmarad, a felfogás a dokumentum posztprocesszorát követi. A posztprocesszort beállító hívás előbb megerősítést kér, ahogy a posztprocesszor bármely módosítása is.

A `list_operation_types` visszaadja az egyes művelettípusok paramétereit, azok típusát és alapértékét; a `list_tool_catalog` és a `list_holder_library` azokat a beépített szerszámokat és szerszámtartókat adja vissza, amelyeket egy ügynök hozzáadhat. A `list_tool_catalog` szűrőt fogad: `kind` (például `"drill"`), `min_diameter` / `max_diameter` tartomány mm-ben, `query` (szöveg a névben), valamint `compact: true` a rövid sorokhoz. A teljes katalógus túl hosszú az AI chat panel válaszkorlátjához.

Az `import_model` válaszában a `source` mező szerepel: annak a fájlnak a `path` és `sha256` adata, amelyhez a modell kapcsolódik, mind az első importáláskor, mind frissítéskor. SolidCraft `.sc` és `.solidcraft` fájlokat fogad el. A frissítés a `changes` mezőt is megadja, elavulttá teszi a modell műveleteit, és nem generál, illetve nem posztprocesszál. A `set_model_link` annak az alap eszközkészletnek a része, amelyet az AI Chat panel a helyi modellnek küld.

A `turn_part` ugyanúgy forgatja el egy felfogás alkatrészeit, mint a Setups oldal forgatási sorai. A `deg` három szög az X, Y és Z tengely körül: az alkatrészek a modellezett helyzetükhöz képest ezekre a szögekre **állnak be**, vagy `by: true` esetén a jelenlegi helyzetükből ezekkel a szögekkel **fordulnak tovább**. A `pivot` az alkatrész pontját az MKR origóján tartja (`wcs_origin`, az alapértelmezés), vagy az alkatrészek befoglaló határainak középpontját tartja a helyén (`part_centre`). A `setup` megnevezi a felfogást; ha elmarad, a program az aktív felfogást használja. Egy hívás egy visszavonási lépés. A program a hibát megnevezve utasítja el a hívást ismeretlen felfogás, nem három számból álló `deg`, más forgáspont, alkatrész nélküli felfogás vagy semmit sem változtató forgatás esetén.

Az `add_operation` és az `edit_operation` a `rest.source` paramétert a `list_operation_types` által felsorolt két szó bármelyikével elfogadja: `entered_tool` vagy `previous_operations`. Az olyan kulcsot, amely a rest csoportban nem szerepel, például `rest.previous_tool`, a program továbbra is a kulcsot megnevezve utasítja el.

`Drill` műveletnél a `top_z` a fúróciklusok R síkja (ahol a gyorsmenet megáll és az előtolásos mozgás elindul, nem a furat szája). Új `Drill` műveletnél a `top_z` alapértéke 2 mm a modell teteje fölött (illetve `add_hole_pattern` esetén 2 mm az előgyártmány teteje fölött). Ha a `top_z` értékét egy furat tetejére állítja, a generálás és a posztprocesszálás ekkor is lefut, egy `R plane on hole top:` megjegyzéssel.

`Contour` műveletnél az `add_operation` és az `edit_operation` elfogadja a nem kötelező `finish` paramétert (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, alapértékek: `0.25`, `1`, `0`) és a `finish_feed` paramétert (pozitív érték, mm/min). A `"finish": {}` átadása bekapcsolja a simítási sorozatot az alapértékekkel, a `"finish": null` eltávolítja, a `"finish_feed": null` törli az előtolás felülírását, így a simító és a kirugózó fogások a `feed` értékét öröklik, bármelyik kulcs elhagyása pedig megtartja annak jelenlegi értékét.

Az `add_accessory` a `preset` paraméterrel puha pofát ad hozzá, a kilenc szabványos méret egyikében (lásd: [Munkadarab-befogás](@/guide/set-up/workholding.md)). Az `add_accessory` és a `set_accessory` puha pofához a `bolt_centres`, a `screw` és a `material` paramétert fogadja; a `null` törli a csavarfurat-középpontokat vagy a csavart. Az ismeretlen előbeállítást, a más tartozéktípusnál megadott `preset` paramétert és az ismeretlen anyagot a program a hibás elemet megnevezve utasítja el.

### Eszközreferencia és prompt helyi modellekhez

A `camcraft-cli mcp reference` parancs Markdown-táblázatban írja ki az összes eszközt az argumentumaikkal és a teljes leírásukkal együtt. Ugyanazt a táblázatot olvassa, mint a `tools/list`, ezért soha nem elavult. A `camcraft-cli mcp prompt` parancs tömör promptot ír ki helyi modell számára (például Ollama, LM Studio vagy `llama-server` használatával): a munkaszabályokat, majd eszközönként egy sort. Az AI Chat panel Local Prompt-JSON előbeállítása ugyanezeket a szabályokat küldi el.

### Igazítás és origók

Az `align_part_cylinder` egy hengeres falhoz tartozó `pick` értéket vesz át a `list_features` eredményéből. Válasszon: `target: "x"`, `"y"` vagy `"z"` (alapértelmezés: Z). Az elhagyható `flip` megfordítja a tengelyt; az `angle_deg` a tengely körül forgatja el az igazított alkatrészt. Ez az alkatrész igazítását módosítja, nem az MKR-t.

A `place_setup_origin` megtartja az MKR elforgatását. A `source` értéke legyen `model_box` vagy `stock_box`, a következővel: `point: "corner"` vagy `"centre"`. Ha elemre szeretné helyezni, használja a `source: "vertex"` beállítást egy csúcsponthoz tartozó `pick` értékkel. Mindkét eszköz elfogad megnevezett `setup` paramétert; ha elhagyja, az aktív felfogás érvényes. Minden módosítás egyetlen visszavonási lépés.

### Posztprocesszor-beállítások

A `get_post_options {}` a dokumentum beállításait olvassa ki. Adja meg a `setup` paramétert, ha egy megnevezett felfogás ténylegesen érvényes beállításait és `follows_document` állapotát szeretné kiolvasni. A `set_post_options` ugyanezt a kifejezett célmegadást használja: `setup` nélkül a dokumentumot módosítja, akkor is, ha másik felfogás az aktív. A kihagyott mezők megtartják jelenlegi értéküket.

Például a `set_post_options {"setup":"Finish","per_op":true}` saját beállításokat ad a Finish felfogásnak. A `set_post_options {"setup":"Finish","follow":true}` visszaállítja úgy, hogy ismét a dokumentumot kövesse. A `follow: true` értéket ne kombinálja beállításmezőkkel. A beállítások közé tartozik: `skip_stops`, `per_op`, `threading` (`g32` vagy `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` és `explain`. Az elfogadott értékeket lásd itt: `tools/list`.

A `detect_holes` a `skipped` mezőben jelzi azokat a furatokat, amelyeket nem hoz létre: olvassa el, mielőtt feltételezné, hogy minden furatból művelet lett. Az elutasított furatmegmunkálást (Bore) a program nem cseréli le csendben fúróműveletre (Drill). A `model` megadásakor minden furathoz tartozik egy `floor` érték: `through`, `confirmed` vagy `unresolved` (a szabadba nyíló kilépés, nem fenék).

### Külső NC-szimuláció

A `simulate_gcode` a headless MCP-n keresztül, helyi stdio kapcsolaton érhető el. Adjon meg egy megbízható, helyi, UTF-8 kódolású, közönséges fájlt a kiszolgáló munkakönyvtára alatt. Az útvonal ellenőrzése megbízható bemenetekre vonatkozó konvenció. Egy könyvtárbejegyzés megváltozhat az ellenőrzés és a megnyitás között. A fájlok mérete legfeljebb 16 MiB, az elemző kerete pedig 100,000 (százezer) mozgás. A fix ciklusok a futtatásuk előtt becsült kifejtett terjedelmük szerint számítanak. Adja meg a `path` paramétert és a tényleges `initial_position_mm` értéket `[X, Y, Z]` alakban, az első mozgás munkadarab-koordinátarendszerében. A `tool_map` segítségével rendelhet egy programbeli szerszámszámot a dokumentum egyik szerszámához, például: `{"7":"EM-0400-2FL"}`. A többi T-szám a dokumentum szerszámszámait használja. Megnevezett felfogás kiválasztásához adja meg a `setup` paramétert, vagy hagyja el az aktív felfogás használatához. A `dialect` alapértelmezése `rs274`. A támogatott, marásra szolgáló ISO G-kód-dialektusokat lásd itt: `tools/list`. A PICOMAX Klartext kívül esik ennek az eszköznek a hatókörén.

A válasz tartalmazza a szakaszok és a mozgások számát, a mintavételezett előgyártmányt, valamint az eltérést, ha a felfogásnak van célalakja. A megállapítások, ha rendelkezésre áll, tartalmazzák a forrássor számát. Az egész programra vonatkozó problémák és megjegyzések olyan ellenőrzéseket írnak le, amelyekhez nincs forrássor, vagy amelyeket nem lehetett elvégezni. A befogókészülékeket a zárt rácshálójuk alapján értékeli, ugyanúgy, mint a `verify`, így a szerszám áthaladhat a satu résén. A zárt rácsháló nélküli befogókészüléket a befoglaló hasábja alapján értékeli. A jelentés nem módosítja a dokumentumot és a generált műveleteit.

### Posztprocesszor-szkriptek

A `list_posts {}` felsorolja a beépített posztprocesszorokat és a felhasználói `.cps` fájlokat. Minden sor megadja a támogatott géptípusokat, a program mértékegységeit, a fájlkiterjesztést és a deklarált beállításokat. A `select_post {"post":"Haas"}` egyetlen visszavonási lépésben kiválasztja a dokumentum posztprocesszorát. Egyéni szkripthez adjon meg egy `.cps` útvonalat, az alapértelmezetthez pedig `null` értéket.

A `preview_post` lefuttat egy szkriptet, és fájl írása nélkül adja vissza a program szövegét. Adja meg a `source` vagy a `path` paramétert, valamint egy `sample` értéket (`Facing`, `Contour`, `Pocket`, `Drilling`). Hagyja el a `sample` paramétert, ha a dokumentum műveleteit és a hozzájuk rendelt gépeket szeretné használni. A `machine` paramétert csak mintához adja meg. Szkripthiba esetén a válasz `ok: false`, valamint a hibás sor száma, egytől számozva. A `findings` a figyelmeztetéseket a `verify` észrevételeinek formájában adja meg.

Ha a program ellenőrző kapuja vagy egy figyelmeztetés elutasítja a `post` vagy a `preview_post` hívást, a válasz megtartja a szövegét, és strukturált tartalmat is hozzáad: `reason` (ugyanaz a szöveg) és `findings`, a `verify` észrevételeinek formájában. A kiírt `post` a saját figyelmeztetéseit a `findings` mezőben sorolja fel.

A `save_post_script {"file":"my-post","source":"..."}` a `CAMCRAFT_POSTS` alá ment, vagy a felhasználói adatmappában lévő `camcraft/posts` alá. Egyszerű fájlnevet adjon meg. Meglévő fájl felülírásához használja a `"overwrite": true` értéket. A futó alkalmazás rákérdez, mielőtt posztprocesszort mentene vagy választana ki. A mentés engedélyezéséhez indítsa a headless kiszolgálót (`camcraft-cli mcp`) a `--allow-post-save` kapcsolóval.

A `get_readback {}` fájl írása nélkül futtatja a dokumentumhoz beállított posztprocesszort. Egy programot tud ellenőrizni a beépített Heidenhain Klartext posztprocesszorból, támogatott koordináta-rendszerben. A tájékoztató jellegű jelentés a következőket adja meg: `verdict`, `blocks_post`, `findings` és a kihagyott megállapítások száma (`more`). Minden megállapítás tartalmaz egy szabályt, a súlyosságot, a programsort vagy `null` értéket, és egy üzenetet. Nem támogatott kimenet esetén az eredmény `not-checked`, és a jelentés megadja az okát. Ha a posztprocesszor elutasítja a programot, az eszköz ezt az elutasítást adja vissza. A `post` válasza tartalmaz egy `readback` jelentést a kiírt programról, akkor is, ha felülbíráló posztprocesszort használ.

<a id="agie-nominal-inspection"></a>

### Agie névleges ellenőrzés

Helyezze fel a Classic 2S sablont az aktív felfogásra. Helyezzen egy DXF-et egy 10 mm-es referenciahasáb tetejére, és állítsa a munkadarab Z origóját a tetejére. A zárt lánc azonosításához használja a `list_features` eszközt. Adja át az azonosítóját, a műszaki rajz nevét, a művelet nevét, a 0.25 mm-es huzalszerszámot és a 3 mm-es furat középpontját a `create_agie_inspection` eszköznek. A kezdőkoordináták globális XY koordináták milliméterben. A műveletnek nincs megmunkálási feltétele, és menthető, majd újra megnyitható.

Hívja meg az `export_agie_inspection` eszközt a mentett művelet nevével és egy új könyvtárral. A könyvtárnév utolsó része adja a nagybetűs DOS-fájlnév törzsét. A CLI-megfelelője: `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Az asztali alkalmazás létrehozási űrlapja itt található: **Setup → Post → Agie nominal inspection**. Az **Export Agie inspection setup** használatához válassza ki a mentett műveletet.

Importálja az ISO-geometriát, és a szkript importálásakor tartsa az SBR fájlt az SBL mellett. Hozzon létre egy új darabot, és ellenőrizze, hogy nulla munkalépés van. A natív darab hossza és szélessége nulla, mert a fizikai előgyártmány XY mérete ismeretlen. A kontúr a projekt munkadarab-nullapontját használja. A fizikai előgyártmány Z mérete és azok a mozgástartományok, amelyekhez nincsenek gépi korlátok megadva, ellenőrizetlenek maradnak. A munka a vezérlő alapértelmezett merőleges ráfutását választja. A rögzítés, a tényleges rá- és kifutási pályák, valamint a ténylegesen érvényes erodálási beállítások ellenőrizetlenek maradnak.

Az offline Classic 2S gépen a munka formai ellenőrzése meghatározatlan technológiát jelez (`Technologie: te definiëren`). Az egész darab ellenőrzése azt is jelzi, hogy a méretei túl kicsik (`Dimensions X, Y, Z: Waarde te laag`), mert az ellenőrző darab az ismeretlen hosszát és szélességét nullaként rögzíti.

### Szimulációs feladat

Az `export_sim_job` egy felfogás sim jobját írja egy új vagy üres `directory` könyvtárba; a `setup` akkor szükséges, ha a projektben egynél több felfogás van. Ugyanaz az exportálás, mint a [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), amelynek leírása felsorolja a fájlokat és az elutasításokat. Egyetlen dokumentumot sem módosít.

### Szerszámkönyvtárak és gépi szerszámtáblázatok

Az `import_tool_library` és az `export_tool_library` a natív `.camtools` fájlokat, valamint a Tormach PathPilot `.csv` szerszámtáblázatokat és a Hurco WinMax `.TCM` könyvtárakat fogadja el. Megadható a `format` (`"auto"`, `"camtools"`, `"pathpilot"` vagy `"hurco"`) és a `units` (`"mm"` vagy `"inch"`; vezérlőtáblázatoknál alapértelmezés szerint a dokumentum mértékegységei). A Hurco `.TCM` exportálás elutasítja azt a szerszámot, amelynek a tartója nem ad meg mérőhosszt (rajzolt profil, importált test, alkatrész-összeépítés): az ilyen szerszámot `.camtools` formátumba exportálja. A mezők megfeleltetését és az elutasításokat lásd itt: [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Szerszám-alkatrészek és összeállítások

Váltólapkás szerszám felépíthető alkatrészekből: egy szerszámtartóból vagy adapterből, egy lapkafészkes marótestből és egy váltólapkából. A `list_tool_components` felsorolja a beépített alkatrészeket, az alkatrészkönyvtárát és a dokumentum alkatrészeit. A `compatible_with` megadásakor csak azokat az alkatrészeket tartja meg, amelyek illesztése egy adott alkatrészhez megfelelő, például azokat a marótesteket, amelyek befogadnak egy adott váltólapkát. A `set_tool_assembly` a dokumentum alkatrészeit egymásra építi egy szerszámon, és a szerszám átmérője, sarokrádiusza és a tartó teste ebből az összeállításból adódik. A `get_tool_assembly` visszaolvassa az összeállítást. Az `upsert_tool_component` egy közös alkatrészt szerkeszt, és minden belőle felépített szerszám ugyanabban a visszavonási lépésben módosul. A `set_tool_component_mesh` STEP, STL vagy OBJ fájlból ad testet egy alkatrésznek, amelyet a rögzítési koordináta-rendszere alapján helyez el, orsótestként vagy esztergatestként. Az `edit_user_holder` a tartót az alakja alapján szerkeszti (kúp, befogás, furat, mérőhossz, orr és legnagyobb átmérő), ahogyan a tartó űrlapja is, egyetlen visszavonási lépésben. A `sync_tool_component` átveszi a dokumentumba egy alkatrész könyvtári példányát. A `save_library_component` és a `delete_library_component` az alkatrészkönyvtár fájlját módosítja. Ezek fájlmódosítások, és nem vonhatók vissza. A beépített alkatrészek csak olvashatók.

### Háttérben végzett generálás és megszakítás

**Headless** módban (`camcraft-cli mcp`) a `generate` egy háttérben futó munkaszálon fut (névmegadás nélküli `generate {}` esetén egyszerre egy műveletet dolgoz fel programsorrendben, és kihagyja azokat a műveleteket, amelyek már naprakészek, vagy amelyeket eltávolítottak, mielőtt sorra kerültek volna). A csatolt mód (`--connect`) továbbra is szinkron működésű.

Egy elutasított művelet nem állítja le a névmegadás nélküli `generate` futását: minden további művelet generálása megtörténik, és minden generálás valódi, visszavonható lépés, ugyanúgy, mint az alkalmazásban. A hívás ezután hibával válaszol, amely megnevez minden elutasított műveletet, programsorrendben, soronként egyet, és egy utolsó `generated: A, B` sor felsorolja azokat a műveleteket, amelyeket legenerált. A névmegadással indított `generate` a megnevezett műveleteket generálja újra, bármilyen állapotban vannak. A `cam.generate()` egy szkriptben ugyanígy működik. Az összes művelet újraépítéséhez, akár naprakész, akár nem, lásd: [Az összes újragenerálása](@/guide/automate/mcp-regenerate-all.md).

Amíg egy headless `generate` munkaszál fut:

- A többi hívás azonnal választ kap a munkamenet szálán, ezért a JSON-RPC válaszok a kérések sorrendjétől eltérő sorrendben is megérkezhetnek (a párosítás alapja: `id`).
- A `get_job` azonnal kiolvassa az élő dokumentumot, és a művelet aktuális állapotát (`"never"` vagy `"stale"`) jelzi, amíg a munkaszál be nem fejeződik, és be nem írja a pályát (`"ok"`).
- A `save_project` azonnal válaszol, és a dokumentumot a jelenlegi állapotában írja ki, a még be nem írt szerszámpálya nélkül (a csak olvasható és az elavult fájlra vonatkozó szokásos `overwrite` szabályok továbbra is érvényesek).
- A második `generate` hívást a program elutasítja, amíg egy munkaszál aktív, akkor is, amikor egy megszakított munkaszál még éppen leáll (`generate: another generate is running (<name>) - wait for its worker to finish`).
- A program elutasítja az `open_project` és a `new_document` hívást, amíg egy munkaszál fut (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- A célművelet szerkesztése vagy visszavonása megengedett, amíg a munkaszála fut, de amikor a munkaszál végez, a CamCraft ellenőrzi, hogy a művelet és a gyorsítótárazott pálya még megegyezik-e az előkészítettel; ha megváltoztak, az eredményt eldobja, és a `generate` hibával válaszol (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Ha a célműveletet törlik, amíg a munkaszála fut (`delete_operation`, a hozzáadásának `undo` hívása vagy átnevezés), a generálás leáll. Először az a hívás válaszol, amelyik eltávolította a műveletet. Ezután a `generate` azonnal hibával válaszol (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), egy `not generated: A, B` sorral a sorban álló műveletekről, amelyeket generálatlanul hagy. A munkaszál az alább leírt módon megszakad, és akkor szabadítja fel a helyét, amikor eléri a következő megszakítási pontját.
- A `notifications/cancelled` JSON-RPC értesítés elküldése a `{ "requestId": <id> }` tartalommal megszakítja a megfelelő, headless módban futó `generate` hívást: a még várakozó műveletek kikerülnek a generálási sorból (a dokumentumban megmaradnak), sem az értesítésre, sem a megszakított kérésazonosítóra nem érkezik válasz, és a folyamatban lévő eredmény elvész anélkül, hogy a dokumentumhoz vagy a visszavonási előzményekhez hozzányúlna. A támogatott generátorok együttműködő módon figyelik a megszakítást, hogy korán leálljanak, és felszabadítsák a munkaszál helyét: a 3D Pocket szintsorozata és a waterline gyűrűk minden Z szinten, a raszteres család (Parallel, Scallop, Blend és Swarf) a következő sornál, a Morph áthúzás a következő szintnél, a Pencil és a Corner fogások a következő élnél vagy szakasznál, az ellenőrző szár- és szerszámtartó-ellenőrzése minden fogásmagasságnál, valamint egy generálási feladat kezdő és maradékmegmunkálás utáni határpontjain. A megszakított generátor nem ad vissza szerszámpályát. A többi fogástípus az aktuális lépését befejezi, mielőtt felszabadítja a helyet, ezért egy második `generate` hívást a program egy ideig még elutasíthat. A szabványos bemenet EOF jelére a szerver megvárja, hogy a meg nem szakított aktív munkaszál végezzen és megírja a válaszát, és csak azután lép ki.

### Lemezterítés

A `nest_sheet` 2D alkatrészeket helyez el téglalap alakú lemezeken, és az elrendezést állapotmentes javaslatként adja vissza: a lemezenkénti elhelyezéseket, a darabszámokat és a kihasználtságot, valamint az el nem helyezett alkatrészeket a megoldó által adott indokkal. Minden elhelyezés megadja a `tx`, `ty`, `angle_deg` és `mirrored` értékét. Ezeket ebben a sorrendben alkalmazza: tükrözze X-ben (`x` helyett `-x`), ha a `mirrored` be van állítva, majd forgassa el az óramutató járásával ellentétesen az alkatrész koordinátáinak origója körül a `angle_deg` értékével, majd tolja el a `tx` és `ty` értékével. Egy 90 vagy 270 fokkal elforgatott tükrözött alkatrésznél más sorrend más pozíciót ad.

## Példa munkamenet

Minden hívás egy `tools/call`; az alábbi válaszok rövidítettek.

1. `import_model { "path": "bracket.step" }` - a modell bekerül a dokumentumba.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - előgyártmány az aktív felfogáshoz. A hasáb vagy henger megtartja a felfogás meglévő hasáb vagy henger alakú előgyártmányának helyét (például egy `fit_stock` után); az elhelyezéséhez adja meg az `origin` értékét ([x, y, z], mm). Az a felfogás, amelynek még nincs előgyártmánya, vagy modellből származó előgyártmánya van, az origóból indul. A modellből származó előgyártmány a modelljén helyezkedik el, és nem fogadja el az `origin` értéket.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - a szerszám bekerül a dokumentumba.
4. `list_operation_types {}`, majd `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - a művelettípus alapértékeivel létrehozott művelet. Még nincs generálva.
5. `generate {}` - szerszámpályák minden olyan művelethez, amely nem naprakész.
6. `verify {}` - észrevételek műveletenként, valamint a programszintű posztprocesszálási kapu; az `"ok"` csak akkor igaz, ha a posztprocesszálás kiírná a fájlt.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - a kiírt fájlok neve vagy az elutasítás okai.
8. `undo {}` - visszavonja az utolsó módosítást, ha az eredmény nem az, amit szeretett volna.

## Az AI Chat panel

Az ablakban van egy dokkolható panel, amelyen az alkalmazás elhagyása nélkül beszélgethet egy AI-modellel. Nyissa meg innen: **View > Panels > AI Chat**; a Properties mellett nyílik meg. Ugyanazokat az MCP-eszközöket hívja, mint egy külső ágens, ezért minden módosítás visszavonható parancs, ugyanazokkal az ellenőrzésekkel.

A panel a következőket kínálja:

- **Provider** és **Model**. A szolgáltatók: Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON és Local Q&A (Read-Only). A **Choose model** felsorolja a szolgáltató modelljeit. Az alatta lévő sorok megmutatják, hol fut a szolgáltató, és mire képes a modell.
- Az **Offline only** minden felhős előbeállítást elutasít, mielőtt bármi elküldésre kerülne.
- Az **Attach selection** a prompttal együtt elküldi az aktuális kijelölést. Ki van kapcsolva, amíg be nem jelöli. Az **Attach screenshot** le van tiltva: a panel azt írja, hogy a nézetablakról nem készíthető képernyőkép.
- Egy **Prompt** mező a **Send** és a **Cancel** gombbal. A modell által hívott minden eszköz kártyaként jelenik meg az állapotával együtt.
- Az eszközöket használó modell a legtöbbet közvetlenül futtatja, de előbb engedélyt kér az olyan eszközhöz, amely posztprocesszál, töröl valamit (minden `delete_` eszköz), lecseréli a dokumentumot, fájlt olvas vagy ír (minden `path` vagy `output` paraméterű hívás), illetve megváltoztatja a gépet, a posztprocesszort, a bölcsőt (trunnion), a lemezmunkát, az alkatrész az orsóban üzemmódot vagy a munkadarab-befogás névleges értékét. Példák: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** és **load_machine**. Az eszközök nélküli helyi modell és a **Local Prompt-JSON** minden, a dokumentumot módosító eszköz előtt engedélyt kér. A **Local Q&A (Read-Only)** nem futtat eszközöket, és figyelmeztető sávot jelenít meg. A kérdés a **Confirmation required** feliratot, az eszközt és annak argumentumait mutatja, az **Allow** és a **Deny** gombbal. A Deny közli a modellel, hogy a felhasználó elutasította.
- Az **Undo Turn** egyetlen kattintással visszaállítja egy csevegési forduló összes módosítását. Ha azóta kézzel módosított valamit, le van tiltva, és elutasítja a műveletet.

A natív asztali panel a felhős szolgáltatókhoz és a helyi Ollamához csatlakozik. A kulcsok elsősorban környezeti változókból származnak, egyébként az operációs rendszer kulcstárából, a panel **Set API key...** funkcióján keresztül. A panel összes helyi előbeállítása az Ollamát használja, és a panelen nincs végpontmező. A szolgáltatók beállításáról, a külső kliensekről, a jelenlegi korlátokról és négy kidolgozott CAM-feladatról lásd: [AI használata a CamCrafttal](@/guide/automate/ai.md).

## Visszavonás és újra végrehajtás

Minden módosító eszköz egy visszavonási lépés, és a `undo` / `redo` ugyanabban az előzménylistában lépked, mint a Ctrl+Z / Ctrl+Y. Csatolt módban ez a nyitott ablak előzménylistája, ezért kézzel is visszavonhatja az ágens egy lépését, és az ágens is visszavonhatja az Önét.

## Elutasítások

Az az eszköz, amely nem tudja elvégezni a kérést, az eszközt és az okot megnevező hibával válaszol, például `edit_operation: ...`, és a dokumentum változatlan marad. Az eszköz számára ismeretlen argumentumot a program elutasítja, nem pedig figyelmen kívül hagyja, így egy elírás soha nem tűnik „kész” eredménynek. Ugyanazok az okok érvényesek, mint amelyeket az ablak ad meg: lásd [Elutasítás értelmezése](@/guide/reference/refusals.md). A váratlan belső hibát a program elkapja, és elutasításként jelzi; ez nem zárja le a munkamenetet.

A `save_project` hívást a program elutasítja, ha az utoljára megnyitott vagy mentett fájlt írná felül, de a lemezen lévő fájl megváltozott, miután a munkamenet megnyitotta vagy mentette. Például egy második CamCraft ablak, egy `git pull` vagy egy kolléga egy megosztott mappában írta. A hiba megnevezi a fájlt. Mentsen másik útvonalra, vagy hívja meg újra az eszközt a `overwrite: true` paraméterrel a fájl lecseréléséhez. Az ablakban a Save ugyanebben az esetben rákérdez.

Egyes módosítások nem elutasítással végződnek, hanem sikeresek, és a legfelső szinten `warning` mezőt adnak vissza. **2D Pocket** esetén a `add_operation`, `edit_operation`, `set_tool` és `set_operation_area` válasza tartalmazza a `"warning"` mezőt, ha a szerszámnak nincs helyzete azon a pontos tartományon belül, amelyet a `generate` megmunkál (a szerszámsugár és a `stock_to_leave` levonása után), és figyelmeztet, hogy a `generate` a szerszámnál keskenyebbként el fogja utasítani. Ezzel szemben azt a **Slot** műveletre vonatkozó `edit_operation` hívást, amely úgy módosítja a `width`, a `stock_to_leave` vagy a `floor_radius` értékét, hogy a szerszám szélesebb lesz, mint `width - 2 * stock_to_leave`, a program azonnal elutasítja, és a dokumentum változatlan marad.

## Biztonság

Az ágensre ugyanazok a szabályok vonatkoznak, mint Önre. A `verify` jelzi, mi akadályozná a posztprocesszálást, a `post` pedig az okok megadásával elutasítja a kérést, ha egy művelet elavult, egy művelet saját ellenőrzései nem biztonságos dolgot találtak, a szimuláció a modellbe való belevágást talál, vagy egy gépi korlát túllépése történik. Az ágens semmilyen módon nem hagyhatja ki ezeket az ellenőrzéseket. A posztprocesszált programot továbbra is a szokásos módon kell kipróbálni: nézze át a G-kód-megjelenítőben, és próbálja ki a gépen (üresjárati futtatás, mondatonkénti üzem, visszavett előtolás-override), mielőtt anyagot forgácsol. Lásd: [Posztprocesszálás](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Első ellenőrzés

Először ellenőrizze a kliensben a CamCraft szerver állapotát és az eszközlistát. Az eszközök listázásához (`tools/list`) nem kell modellkérés vagy fizetős szolgáltatói hívás. Ha ágenspromptot használ, annak szolgáltatója kiszámlázhatja ezt a beszélgetést:

> Csak a CamCraft-kiszolgálót használja. Listázza az eszközeit, majd hívja meg a(z) `list_operation_types` eszközt ezzel: `{}`. Adja meg az elérhető művelettípusokat. Semmit ne importáljon, szerkesszen, generáljon, mentsen vagy posztoljon.

A siker azt jelenti, hogy nem üres az eszközlista, és olyan eredmény érkezik, amely művelettípusokat, paramétereket és alapértékeket tartalmaz, nem csupán azt, hogy a modell szerint a csatlakozás megtörtént. Csatolt módban hívja meg a `get_job` eszközt is, és vesse össze a kapott felfogást a nyitott ablakkal. Ez csak olvasási művelet. Headless módban az üres, független munka normális. Egyik ellenőrzés sem bizonyítja, hogy egy megmunkálóprogram biztonságos. Ha az ellenőrzés sikertelen, olvassa el a [Csatlakozási diagnosztika](#connection-diagnostics) részt, mielőtt bármilyen módosítást kérne.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
