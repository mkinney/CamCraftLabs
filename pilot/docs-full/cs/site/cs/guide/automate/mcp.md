+++
title = "Agenti AI (MCP)"
description = "Nechte agenta AI ovládat CamCraft: nastavení, režimy běhu, nástroje, krok zpět a bezpečnost."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

CamCraft obsahuje server [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Agent AI, který je k němu připojen, může sestavit zakázku stejně, jako byste to udělali v okně: importovat model, nastavit polotovar, přidat nástroje a operace, vygenerovat dráhy nástroje, ověřit je, vygenerovat postprocesorem NC program a vrátit zpět, co udělal. Každá změna, kterou agent provede, spouští tentýž vratný příkaz, který používá okno, takže kontroly i historie kroků zpět se chovají stejně.

## Spuštění serveru

Server je součástí nástroje pro příkazový řádek:

```
camcraft-cli mcp
```

Komunikuje protokolem JSON-RPC 2.0 přes standardní vstup a výstup, jedna zpráva na řádek (přenos MCP stdio), takže na stdout se nikdy nevypisuje nic jiného. Obvykle ho nespouštíte ručně: klient MCP ho spustí jako podřízený proces a komunikuje s ním.

### Režimy běhu

| Režim | Spuštění | Co agent ovládá |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Jeden dokument, který server drží v paměti. Žádné okno. |
| **Připojený k otevřené aplikaci** | Spusťte aplikaci pomocí `camcraft-ui --mcp-port <port>` (nebo nastavte `CAMCRAFT_MCP_PORT`), potom klient spustí `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokument v otevřeném okně, živě: sledujete práci agenta a jeho kroky se ukládají do historie kroků zpět daného okna. |

Připojený režim je vypnutý, dokud si ho nevyžádáte. Aplikace naslouchá pouze na adrese zpětné smyčky (127.0.0.1), obsluhuje vždy jen jednoho klienta a ve výchozím nastavení odpojí klienta, který po dobu 300 sekund nepošle žádný úplný řádek. Aktivní relace `--mcp-port` se také po 30 minutách (nebo po `--mcp-idle-timeout`, pokud je to déle) uvolní, jestliže na připojení čeká jiný klient. Klient ve frontě, který před řádným uzavřením poslal zprávu, se stále počítá jako čekající, protože TCP nedokáže rozlišit řádné uzavření od polovičního uzavření (half-close) na straně zápisu, které čeká na odpověď. Port `0` vybere volný port.

Pro delší povolenou dobu nečinnosti nastavte `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800`. Proměnná `CAMCRAFT_MCP_IDLE_TIMEOUT` zadává tutéž hodnotu; volba má přednost. Použijte nezáporný celý počet sekund, který se vejde do 64bitového celého čísla bez znaménka. `0` vypne ukončení z důvodu nečinnosti, a to i po ověření na propojení s UI, a vypne uvolnění relace po 30 minutách. Prázdná proměnná prostředí použije výchozí hodnotu. Neplatná hodnota zastaví spuštění s chybou, která ji jmenuje. Propojení s UI stále vyžaduje platnou zprávu hello do pěti sekund. Omezení řádků, vyhrazení pro jednoho klienta a ukončování se nemění. Tuto volbu nastavte v aplikaci, ne na mostu stdio. Most se automaticky znovu nepřipojí, když aplikace spojení uzavře.

<a id="setting-up-an-mcp-client"></a>

### Nastavení klienta MCP

V klientovi použijte server typu **lokální stdio**. Klient spouští `camcraft-cli`; nezadávejte TCP adresu aplikace jako adresu URL HTTP nebo SSE. Připojený režim i tak používá CLI jako most stdio.

Tyto pokyny byly ověřeny podle zdrojového kódu CamCraft po verzi v0.26.0 a podle odkazované dokumentace klientů. Nabídky klientů se mohou měnit.

#### Vyhledání nainstalovaného spustitelného souboru

Použijte úplnou cestu, ne samotný příkaz, který závisí na proměnné PATH klienta. Zachovejte kompletní instalaci včetně jejích souborů assets.

| Operační systém a instalace | Cesta k CLI | Cesta k aplikaci pro připojený režim |
|---|---|---|
| macOS, aplikace přesunutá do `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Instalátor pro Windows, výchozí složka pro jednotlivého uživatele | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Přenosný zip pro Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB nebo RPM | `/usr/lib/camcraft/camcraft-cli` (lze spustit také přes obalový příkaz `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (lze spustit také přes obalový příkaz `/usr/bin/camcraft`) |
| Tarball pro Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

V macOS se s jiným umístěním aplikace mění předpona. Instalátor pro Windows standardně instaluje jen pro jednoho uživatele. Jeho režim **all users** místo toho navrhuje `%ProgramFiles%\camcraft`. Obě složky lze změnit. Použijte skutečnou složku z cíle zástupce. Před vložením do záznamu klienta rozviňte `%LOCALAPPDATA%` nebo `%ProgramFiles%` na úplnou cestu; tyto zkratky v tabulce nejsou proměnné přenositelné mezi klienty. Přenosný archiv lze rozbalit kamkoli. U AppImage, Flatpak nebo Snap použijte způsob spouštění daného balíčku; nepředpokládejte, že jeho vnitřní spustitelný soubor má stejnou cestu jako v tarballu.

Složky pro Windows a Linux potřebují mít vedle spustitelného souboru `assets/posts` a `assets/machines`. Balíček pro macOS je uchovává v `Contents/Resources/assets`. Symbolické odkazy na nainstalovaný spustitelný soubor jsou podporovány od verze v0.25.0. Samotná **kopie** binárního souboru není instalace: tyto soubory assets nenajde. Nepřesouvejte ho z jeho složky.

Příklady níže používají cestu pro macOS. Před použitím ji nahraďte cestou k vaší instalaci. V JSON escapujte zpětná lomítka Windows, například `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. V TOML doslovný řetězec, jako je `'C:\CAM Tools\CamCraft\camcraft-cli.exe'`, nepotřebuje zdvojená zpětná lomítka. Do hodnoty příkazu v JSON nebo TOML nevkládejte uvozovky shellu.

#### Volba mezi režimem headless a připojeným režimem

| Klient | Konfigurace headless | Konfigurace pro připojený režim |
|---|---|---|
| Claude Code | `claude mcp add` s posledním argumentem `mcp`, uvedeno níže | Stejný příkaz s `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Stejný záznam s `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Stejná tabulka s `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Stejný záznam s `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Pro **připojený** režim nejprve spusťte nainstalovanou aplikaci. V Terminálu macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

V Linuxu stejným způsobem uveďte do uvozovek celou cestu k nainstalované aplikaci. V prostředí Windows PowerShell použijte operátor volání a svou skutečnou cestu, například:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Tuto aplikaci nechte otevřenou. V konfiguraci klienta použijte stejný port. Odpojte ostatní připojené klienty: aplikace obsluhuje vždy jen jednoho. U portu `0` zjistěte zvolený port z protokolu aplikace a nahraďte jím níže uvedené `7777`. Režim headless nepotřebuje žádnou aplikaci a nesdílí dokument ani historii vracení změn s otevřeným oknem. Každý proces headless má v paměti svůj vlastní dokument. Pokud potřebujete pozdější úpravy zachovat i po ukončení procesu, výslovně uložte projekt.

#### Claude Code

Ve svém shellu spusťte **jeden** z těchto příkazů. Volby před `--` patří programu Claude Code; příkaz a argumenty za ním patří programu CamCraft. Uživatelský rozsah ukládá položku do `~/.claude.json` a platí napříč projekty.

Režim headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Připojený režim:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Ve Windows použijte stejný příkaz s cestou ke spustitelnému souboru pro Windows uvedenou v uvozovkách. Před tuto cestu nepište `&`: spouští ji Claude Code, ne PowerShell. Chcete-li přepnout režim, odeberte starou položku příkazem `claude mcp remove --scope user camcraft` a potom přidejte druhou variantu. Spusťte novou relaci Claude Code. Stav připojení a oprávnění nástrojů zkontrolujete pomocí `claude mcp get camcraft` nebo `/mcp`. Viz [referenční dokumentaci MCP pro Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Otevřete **Settings > Developer > Edit Config**. Slučte položku `camcraft` do existujícího objektu `mcpServers`; ostatní servery ponechte.

| OS | Konfigurační soubor |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Režim headless:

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

Připojený režim, po spuštění naslouchání v aplikaci:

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

Uložte soubor, Claude Desktop úplně ukončete a potom jej znovu otevřete. V části **Connectors** zkontrolujte nástroje programu CamCraft. Samotný CamCraft nepotřebuje žádný obalový program Node.js ani `npx`. Viz oficiální [návod k nastavení lokálního serveru](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Slučte **jednu** tabulku do `~/.codex/config.toml` (nebo do konfigurace ve vlastním adresáři `CODEX_HOME`). Stejnou tabulku nedeklarujte dvakrát. Tuto položku může obsahovat i soubor `.codex/config.toml` v důvěryhodném projektu.

Režim headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Připojený režim:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Spusťte novou relaci Codex. Příkaz `codex mcp list` zobrazí zaregistrované servery; dostupné nástroje zkontrolujete pomocí `/mcp` v terminálovém klientovi. Viz [referenční dokumentaci MCP pro Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Použijte `.cursor/mcp.json` v projektu, nebo `~/.cursor/mcp.json` pro všechny projekty na tomto počítači. Slučte server do existujícího objektu. Jde o místní nastavení editoru/CLI, ne o nastavení hostovaného Cloud Agent.

Režim headless:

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

Připojený režim:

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

Uložte soubor. V nastavení MCP programu Cursor zkontrolujte server, povolte jej a v případě potřeby jej znovu připojte. Během první kontroly ponechte schvalování nástrojů zapnuté. Viz [referenční dokumentaci MCP pro Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnostika připojení

| Příznak | Kontrola a opatření |
|---|---|
| Spustitelný soubor nenalezen, `ENOENT` nebo se proces nespustí | Zkontrolujte úplnou cestu z prostředí klienta. Mezery ponechte uvnitř jednoho řetězce příkazu. Ve Windows použijte `camcraft-cli.exe`. Proměnná PATH v terminálu se může lišit od PATH desktopového klienta. |
| `no posts folder found` nebo `no machines folder found` | Obnovte kompletní balíček. Použijte jeho nainstalovaný spustitelný soubor nebo symbolický odkaz, ne zkopírovaný binární soubor. Samotné úspěšné vypsání nástrojů nedokazuje, že jsou přítomny soubory postprocesorů. |
| `camcraft-cli: mcp --connect ...` hlásí odmítnuté připojení | Nejprve spusťte aplikaci s `--mcp-port 7777`. Port se musí shodovat. Nekonfigurujte HTTP/SSE. |
| Připojený klient čeká nebo se odpojuje | Odpojte druhého klienta. Znovu se připojte po vypršení pětiminutového limitu nečinnosti. Zkontrolujte protokol aplikace a protokol MCP klienta. |
| Po úpravě konfigurace nejsou žádné nástroje | Zkontrolujte syntaxi JSON/TOML, restartujte nebo znovu připojte klienta a zkontrolujte stav serveru a oprávnění v klientovi. |
| Nástroj odmítne cestu k souboru | Přečtěte si důvod uvedený v hlášení. Použijte absolutní cestu na počítači, na kterém běží server. Zkontrolujte přístupová práva a omezení nástroje. V živém režimu `open_project` a `new_document` odmítají nahradit otevřený dokument; použijte v aplikaci File > Open nebo File > New. Neoslabujte odmítnutí jen proto, aby prošel test. |

## Co může agent dělat

Obvyklý postup je `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Totéž říká odpověď serveru na první zprávu klienta a `get_job` kdykoli vrátí celý dokument. Aktuální a závazný seznam nástrojů je ten, který vrátí volání `tools/list` klienta; skupiny níže jsou nástroje v aktuální větvi `main`.

| Oblast | Nástroje |
|---|---|
| Dokument a historie | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Nápověda | `list_tips` |
| Modely, skupiny modelů a sdílené geometrie | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Profily DXF a SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Text pro gravírování | `insert_text` |
| Rychlé operace (tvary podle rozměrů) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Text z obrysového fontu (uzavřené tvary) | `insert_outline_text` |
| Upnutí a posunutí počátku | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Upínací přípravky a upínání obrobku | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Nástroje a držáky | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiály a řezné podmínky | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Seřizovací list | `export_setup_sheet_pdf` |
| Simulační úloha | `export_sim_job` |
| Tělesa a čísla nástrojů | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Součásti a sestavy nástrojů | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operace | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Složky vzorů | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Vzory děr zadané čísly (bez modelu) | `add_hole_pattern` |
| Rozmístění dílů na plechu (nesting, bezstavové rozvržení) | `nest_sheet` |
| Přidání jedné vybrané díry do seznamu děr nebo její odebrání | `add_picked_hole`, `remove_picked_hole` |
| Nakloněná rovina (3+2) rovinné operace z jedné vybrané rovinné plochy | `set_tilt_from_face` |
| Výběr geometrie | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generování, ověření, postprocesing | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Nominální kontrola Agie | `create_agie_inspection`, `export_agie_inspection` |
| Import výsledků měření dotykovou sondou | `import_probe_results` |

Nástroje pro karty dokumentů fungují jen v připojeném živém okně. `list_documents` vrací stabilní ID a označuje aktivní kartu. `activate_document` a `close_document` odmítnou požadavek, dokud postprocesor běží nebo se zastavuje. Ostatní nástroje MCP pracují s aktivní kartou; přepnutí karet v grafickém rozhraní se agentovi neoznamuje. Odložená práce čeká, dokud její karta není znovu aktivní.

Sdílená geometrie je pojmenovaný seznam výběrů, který budou moci operace sdílet; zatím na něj operace odkazovat nemohou. `create_shared_geometry` přijímá `picks` (ID z `list_features` na modelech dílů nebo profilech DXF; přesné duplicity se vypustí) a volitelný popisek a dá geometrii stabilní klíč `GeometryN`. Nástroje pro přejmenování a odstranění přijímají klíč nebo popisek. Přejmenování zachová klíč i výběry; odstranění se nedotkne žádného modelu a vrácení změny obnoví výběry odstraněné geometrie. Každá změna je jeden krok vrácení a chybný výběr, prázdný nebo již použitý popisek či neznámý název se odmítne s hlášením, které jej jmenuje, a nic se nezmění. `list_shared_geometries` pouze čte. Sdílené geometrie se ukládají do souboru projektu; projekt, který nějakou obsahuje, nelze otevřít ve starším sestavení.

`list_tips` vrací tipy z nápovědy jako data. Pouze čte a nemění dokument ani historii vracení změn. Stejné čtyři tipy jsou v okně v nabídce **Help > Tips** a úvodní stránka může zobrazit jeden tip pod běžnými akcemi. Tip na úvodní stránce je skrytý, dokud probíhá generování, import, práce AI nebo předběžný výpočet polotovaru. Volba **Don't show again** se ukládá do uživatelských předvoleb a **Help > Tips** zůstává dostupné a může tip na úvodní stránce obnovit. **Show me** otevře stránku příručky k tipu.

`finish_setup_guide` vytvoří nové upnutí jedním voláním. Jeho volitelný parametr `builtin` nebo `path` přiřadí upnutí vlastní stroj a volitelný `post` (název vestavěného postprocesoru z `list_posts`) mu přiřadí vlastní postprocesor; pokud `post` vynecháte, použije se postprocesor dokumentu. Volání, které nastavuje postprocesor, se nejprve zeptá, stejně jako každá jiná změna postprocesoru.

`list_operation_types` vrací parametry každého druhu operace, jejich typy a výchozí hodnoty; `list_tool_catalog` a `list_holder_library` vracejí vestavěné nástroje a držáky, které může agent přidat. `list_tool_catalog` přijímá filtr: `kind` (například `"drill"`), rozsah `min_diameter` / `max_diameter` v mm, `query` (text v názvu) a `compact: true` pro krátké řádky. Celý katalog je pro limit délky odpovědi panelu AI chatu příliš dlouhý.

`import_model` odpovídá údaji `source`, tedy `path` a `sha256` souboru, na který je model propojen, a to při prvním importu i při aktualizaci. Přijímá soubory SolidCraft `.sc` a `.solidcraft`. Aktualizace navíc vrací `changes`, označí operace modelu jako zastaralé a negeneruje ani nespouští postprocesor. `set_model_link` patří do základní sady nástrojů, kterou panel AI Chat posílá lokálnímu modelu.

`turn_part` otáčí díly upnutí stejně jako řádky otáčení na stránce Setups. `deg` jsou tři úhly kolem X, Y a Z: díly se otočí **na** tyto úhly vzhledem k poloze, v jaké byly namodelovány, nebo s `by: true` **o** tyto úhly z polohy, ve které jsou nyní. `pivot` buď ponechá bod dílu v počátku souřadného systému obrobku (`wcs_origin`, výchozí), nebo zachová polohu středu obalových hranic dílů (`part_centre`). `setup` určuje upnutí; bez něj se použije aktivní upnutí. Jedno volání je jeden krok vrácení. Volání se odmítne s hlášením, které příčinu jmenuje, při neznámém upnutí, hodnotě `deg`, která není trojicí čísel, jiném středu otáčení, upnutí bez dílu a otočení, které nic nezmění.

`add_operation` a `edit_operation` přijímají `rest.source` s kterýmkoli ze dvou slov, která uvádí `list_operation_types`: `entered_tool` nebo `previous_operations`. Klíč, který skupina rest nemá, například `rest.previous_tool`, se i nadále odmítne s hlášením, které jej jmenuje.

U operace `Drill` je `top_z` rovina R vrtacích cyklů (místo, kde končí pohyb rychloposuvem a začíná pohyb posuvovou rychlostí, ne ústí díry). U nové operace `Drill` je výchozí hodnota `top_z` 2 mm nad horní plochou modelu (nebo 2 mm nad horní plochou polotovaru u `add_hole_pattern`). Pokud nastavíte `top_z` na horní okraj díry, generování i postprocesing stále proběhnou, s poznámkou `R plane on hole top:`.

U operace `Contour` přijímají `add_operation` a `edit_operation` volitelné `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, výchozí hodnoty `0.25`, `1`, `0`) a `finish_feed` (kladná hodnota v mm/min). Předání `"finish": {}` zapne dokončování s výchozími hodnotami, `"finish": null` je odstraní, `"finish_feed": null` zruší přepsanou posuvovou rychlost, takže dokončovací a vyjiskřovací průchody převezmou `feed`, a vynechání kteréhokoli z obou klíčů zachová jeho současnou hodnotu.

`add_accessory` přijímá `preset` pro měkkou čelist, jednu z devíti standardních velikostí (viz [Upínání obrobku](@/guide/set-up/workholding.md)). `add_accessory` a `set_accessory` přijímají pro měkkou čelist `bolt_centres`, `screw` a `material`; `null` vymaže rozteč šroubů nebo šroub. Neznámá předvolba, `preset` u jiného druhu příslušenství a neznámý materiál se odmítnou s hlášením, které je jmenuje.

### Referenční přehled nástrojů a prompt pro lokální model

`camcraft-cli mcp reference` vypíše tabulku ve formátu Markdown se všemi nástroji, jejich argumenty a úplným popisem. Čte stejnou tabulku jako `tools/list`, takže není nikdy zastaralá. `camcraft-cli mcp prompt` vypíše stručný prompt pro lokální model (například přes Ollama, LM Studio nebo `llama-server`): pracovní pravidla a poté jeden řádek na každý nástroj. Předvolba Local Prompt-JSON v panelu AI Chat posílá stejná pravidla.

### Vyrovnání a počátky

`align_part_cylinder` přijímá výběr `pick` stěny válce z `list_features`. Zvolte `target: "x"`, `"y"` nebo `"z"` (výchozí je Z). Volitelné `flip` obrátí směr, kterým osa ukazuje; `angle_deg` otočí vyrovnanou součást kolem ní. Tím se mění vyrovnání součásti, nikoli souřadný systém obrobku.

`place_setup_origin` zachovává natočení souřadného systému obrobku. Nastavte `source` na `model_box` nebo `stock_box` s hodnotou `point: "corner"` nebo `"centre"`. Pomocí `source: "vertex"` a výběru vrcholu `pick` jej umístíte na prvek. Oba nástroje přijímají pojmenované upnutí `setup`; pokud ho vynecháte, použije se aktivní upnutí. Každá změna je jeden krok zpět.

### Možnosti postprocesoru

`get_post_options {}` čte možnosti dokumentu. Zadáním `setup` načtete vyhodnocené možnosti pojmenovaného upnutí a stav `follows_document`. `set_post_options` používá stejný explicitní cíl: bez `setup` se mění dokument, i když je aktivní jiné upnutí. Vynechaná pole si ponechají aktuální hodnoty.

Například `set_post_options {"setup":"Finish","per_op":true}` dá upnutí Finish vlastní možnosti. `set_post_options {"setup":"Finish","follow":true}` jej vrátí k přebírání možností z dokumentu. Nekombinujte `follow: true` s poli možností. Mezi možnosti patří `skip_stops`, `per_op`, `threading` (`g32` nebo `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` a `explain`. Přijímané hodnoty najdete v `tools/list`.

`detect_holes` uvádí díry, pro které nevytvoří operaci, ve svém poli `skipped`: přečtěte si ho dříve, než budete předpokládat, že z každé díry vznikla operace. Odmítnutá operace Bore (vyvrtávání otvoru) se potichu nenahradí operací Drill (vrtání). S `model` má každá díra údaj `floor` (dno): `through`, `confirmed` nebo `unresolved` (vyústění do volného prostoru, ne dno).

### Simulace externího NC programu

`simulate_gcode` je k dispozici přes MCP v režimu headless po lokálním stdio. Zadejte důvěryhodný lokální běžný soubor v kódování UTF-8 v pracovním adresáři serveru. Kontrola cesty k souboru je konvence pro důvěryhodné vstupy. Položka adresáře se může mezi kontrolou a otevřením změnit. Soubory jsou omezeny na 16 MiB a rozpočet parseru na 100,000 (sto tisíc) pohybů. Pevné cykly se před spuštěním započítávají podle odhadovaného rozvinutí. Předejte `path` a skutečnou hodnotu `initial_position_mm` jako `[X, Y, Z]` v pracovním souřadném rámci prvního pohybu. Pomocí `tool_map` přiřadíte číslo nástroje v programu k nástroji v dokumentu, například `{"7":"EM-0400-2FL"}`. Ostatní čísla T používají čísla nástrojů v dokumentu. Zadáním `setup` vyberete pojmenované upnutí, nebo ho vynechte a použije se aktivní upnutí. Výchozí hodnota `dialect` je `rs274`. Podporované frézovací dialekty ISO G-kódu najdete v `tools/list`. Formát PICOMAX Klartext je mimo rozsah tohoto nástroje MCP.

Odpověď obsahuje počty sekcí a pohybů, vzorkovaný polotovar a odchylku, pokud má upnutí cílový model. Nálezy nesou čísla zdrojových řádků, pokud jsou k dispozici. Problémy a poznámky týkající se celého programu popisují kontroly, které nemají zdrojový řádek nebo je nebylo možné provést. Upínací přípravky se posuzují podle svých uzavřených sítí stejně jako v `verify`, takže nástroj může projít mezerou ve svěráku. Upínací přípravek bez uzavřené sítě se posuzuje podle svého ohraničujícího kvádru. Sestava výsledků ponechává dokument a jeho vygenerované operace beze změny.

### Skripty postprocesorů

`list_posts {}` vypíše vestavěné postprocesory a uživatelské soubory `.cps`. Každý řádek uvádí podporované druhy strojů, jednotky programu, příponu souboru a deklarované možnosti. `select_post {"post":"Haas"}` vybere postprocesor dokumentu v jednom kroku zpět. Pro vlastní skript zadejte cestu k souboru `.cps`, pro výchozí postprocesor zadejte `null`.

`preview_post` spustí skript a vrátí text programu, aniž by zapsal soubor. Zadejte `source` nebo `path` a ukázku `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Když `sample` vynecháte, použijí se operace dokumentu a jejich nasazené stroje. `machine` zadávejte jen pro ukázku. Chyba skriptu vrátí `ok: false` a řádek s chybou, počítáno od jedné. `findings` uvádí varování ve tvaru zjištění z `verify`.

Když brána programu nebo varování odmítne `post` nebo `preview_post`, odpověď si ponechá svůj text a přidá strukturovaný obsah: `reason` (tentýž text) a `findings`, ve tvaru zjištění z `verify`. Zapsaný `post` uvádí vlastní varování v `findings`.

`save_post_script {"file":"my-post","source":"..."}` ukládá do `CAMCRAFT_POSTS` nebo do `camcraft/posts` ve složce uživatelských dat. Zadejte prostý název souboru. Existující soubor nahradíte pomocí `"overwrite": true`. Spuštěná aplikace se před uložením nebo výběrem postprocesoru zeptá. Ukládání povolíte spuštěním serveru v režimu headless (`camcraft-cli mcp`) s `--allow-post-save`.

`get_readback {}` spustí namontovaný postprocesor dokumentu, aniž by zapsal soubor. Dokáže zkontrolovat jeden program z vestavěného postprocesoru Heidenhain Klartext v podporovaném souřadném rámci. Informativní zpráva uvádí `verdict`, `blocks_post`, `findings` a počet vynechaných nálezů (`more`). Každý nález uvádí pravidlo, závažnost, řádek programu nebo `null` a hlášení. U nepodporovaného výstupu je verdikt `not-checked` a zpráva uvádí důvod. Pokud postprocesor program odmítne, nástroj vrátí toto odmítnutí. Odpověď `post` obsahuje zprávu `readback` pro zapsaný program, a to i při použití náhradního postprocesoru.

<a id="agie-nominal-inspection"></a>

### Nominální kontrola Agie

Namontujte šablonu Classic 2S na aktivní upnutí. Umístěte DXF na horní plochu referenčního kvádru o výšce 10 mm a počátek pracovní osy Z nastavte na jeho horní plochu. Uzavřený řetězec určete pomocí `list_features`. Do `create_agie_inspection` předejte jeho ID, název výkresu, název operace, drátový nástroj 0.25 mm a střed díry o průměru 3 mm. Počáteční souřadnice jsou globální XY v milimetrech. Operace nemá žádnou technologickou podmínku obrábění a lze ji uložit a znovu otevřít.

Zavolejte `export_agie_inspection` s názvem uložené operace a novým adresářem. Poslední část názvu adresáře určuje základ názvu souboru DOS velkými písmeny. Ekvivalentem v CLI je `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Formulář pro vytvoření v desktopové aplikaci najdete pod **Setup → Post → Agie nominal inspection**. Chcete-li použít **Export Agie inspection setup**, vyberte uloženou operaci.

Importujte geometrii ISO a při importu skriptu ponechte její SBR vedle SBL. Vytvořte nový kus a ověřte, že má nulový počet pracovních kroků. Nativní kus má nulovou délku a šířku, protože fyzické rozměry XY polotovaru nejsou známé. Obrys používá pracovní vztažný bod projektu. Fyzický rozměr Z polotovaru a pojezd bez uvedených mezí stroje zůstávají neověřené. Úloha volí výchozí kolmé najetí řídicího systému. Přidržení, skutečné dráhy nájezdu a výjezdu a účinná nastavení eroze zůstávají neověřené.

Na offline stroji Classic 2S hlásí formální kontrola úlohy nedefinovanou technologii (`Technologie: te definiëren`). Kontrola celého kusu také hlásí, že jeho rozměry jsou příliš malé (`Dimensions X, Y, Z: Waarde te laag`), protože kontrolní kus má pro svou neznámou délku a šířku zaznamenanou nulu.

### Simulační úloha

`export_sim_job` zapíše simulační úlohu jednoho upnutí do nového nebo prázdného adresáře `directory`; `setup` je nutné zadat, když má projekt více než jedno upnutí. Jde o stejný export jako [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), kde jsou uvedeny soubory a případy odmítnutí. Nemění žádný dokument.

### Knihovny nástrojů a tabulky nástrojů strojů

`import_tool_library` a `export_tool_library` přijímají nativní soubory `.camtools` i tabulky nástrojů Tormach PathPilot `.csv` a knihovny Hurco WinMax `.TCM`. Volitelně předejte `format` (`"auto"`, `"camtools"`, `"pathpilot"` nebo `"hurco"`) a `units` (`"mm"` nebo `"inch"`; u tabulek řídicích systémů jsou výchozí jednotky dokumentu). Export Hurco `.TCM` odmítne nástroj, jehož držák neuvádí referenční délku (nakreslený profil, importované těleso, sestava dílů): takový nástroj exportujte do `.camtools`. Mapování polí a případy odmítnutí popisuje [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Součásti a sestavy nástrojů

Nástroj s vyměnitelnými destičkami lze sestavit ze součástí: držáku nástroje nebo adaptéru, tělesa frézy s lůžky pro destičky a vyměnitelné břitové destičky. `list_tool_components` vypíše vestavěné součásti, vaši knihovnu součástí a součásti dokumentu. S `compatible_with` ponechá jen součásti, které se hodí k dané součásti, například tělesa fréz, do kterých lze osadit určitou destičku. `set_tool_assembly` sestaví součásti dokumentu na nástroji a průměr nástroje, rádius rohu a těleso držáku vyplynou z této sestavy. `get_tool_assembly` sestavu načte zpět. `upsert_tool_component` upraví sdílenou součást a každý nástroj z ní sestavený se změní v témže kroku zpět. `set_tool_component_mesh` dá součásti těleso ze souboru STEP, STL nebo OBJ, umístěné podle jejího montážního souřadného systému, a to buď jako těleso pro vřeteno, nebo jako soustružnické těleso. `edit_user_holder` upraví držák nástroje podle jeho tvaru (kužel, upínací část, otvor, referenční délka, čelo a největší průměr) stejně jako formulář držáku, a to v jednom kroku zpět. `sync_tool_component` převezme do dokumentu kopii součásti z knihovny. `save_library_component` a `delete_library_component` mění soubor vaší knihovny součástí. Jsou to úpravy souboru a nelze je vrátit zpět. Vestavěné součásti jsou jen pro čtení.

### Generování na pozadí a jeho zrušení

V režimu **Headless** (`camcraft-cli mcp`) běží `generate` v pracovním vlákně na pozadí (u nepojmenovaného `generate {}` vždy jedna operace v pořadí programu, přičemž se přeskakují operace, které jsou už aktuální nebo byly odstraněny dříve, než na ně přišla řada). Připojený režim (`--connect`) zůstává synchronní.

Odmítnutá operace nezastaví nepojmenované `generate`: všechny následující operace se přesto vygenerují a každé generování je skutečný krok, který lze vrátit zpět, stejně jako v aplikaci. Volání pak odpoví chybou, která jmenuje každou odmítnutou operaci, po jednom řádku v pořadí programu, a na posledním řádku `generated: A, B` uvede operace, které vygenerovalo. Pojmenované `generate` znovu vygeneruje operace, které jmenuje, bez ohledu na jejich stav. `cam.generate()` ve skriptu funguje stejně. Jak přegenerovat všechny operace, ať jsou aktuální, nebo ne, popisuje [Přegenerovat vše](@/guide/automate/mcp-regenerate-all.md).

Zatímco běží pracovní proces `generate` v režimu headless:

- Ostatní volání odpovídají okamžitě ve vlákně relace, takže odpovědi JSON-RPC mohou přijít v jiném pořadí než požadavky (párují se podle `id`).
- `get_job` okamžitě čte živý dokument a hlásí aktuální stav operace (`"never"` nebo `"stale"`), dokud pracovní proces neskončí a neuloží do dokumentu dráhu (`"ok"`).
- `save_project` odpoví okamžitě a zapíše dokument v jeho aktuálním stavu bez dosud neuložené dráhy nástroje (nadále platí běžná pravidla pro soubory jen pro čtení a pro `overwrite` u zastaralých souborů).
- Druhé volání `generate` je odmítnuto, dokud je aktivní pracovní vlákno, a to i tehdy, když se zrušené pracovní vlákno ještě zastavuje (`generate: another generate is running (<name>) - wait for its worker to finish`).
- Volání `open_project` a `new_document` jsou odmítnuta, dokud běží pracovní vlákno (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Upravit cílovou operaci nebo vrátit její změny, zatímco běží její pracovní vlákno, je dovoleno, ale po dokončení vlákna CamCraft zkontroluje, že operace a dráha v mezipaměti stále odpovídají tomu, co bylo připraveno; pokud se změnily, výsledek se zahodí a `generate` odpoví chybou (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Odstranění cílové operace, zatímco běží její pracovní vlákno (`delete_operation`, `undo` jejího přidání, nebo také samotné přejmenování operace), generování zastaví. Jako první odpoví volání, které ji odstranilo. Potom `generate` ihned odpoví chybou (`generate: <name> - stopped: the operation was deleted or renamed while it generated`) s řádkem `not generated: A, B` pro operace čekající ve frontě, které ponechá nevygenerované. Pracovní vlákno se zruší, jak je popsáno níže, a svoje místo uvolní, až dosáhne dalšího bodu pro zrušení.
- Odeslání oznámení JSON-RPC `notifications/cancelled` s `{ "requestId": <id> }` zruší odpovídající volání `generate` v režimu headless: zbývající operace ve frontě se vymažou, na oznámení ani na zrušené id požadavku se neodesílá žádná odpověď a jakýkoli rozpracovaný výsledek se zahodí, aniž by se změnil dokument nebo historie vracení změn. Podporované generátory kooperativně kontrolují zrušení, aby se zastavily dříve a uvolnily místo pracovního vlákna: stupně operace 3D Pocket a vrstevnicové prstence na každé úrovni Z, rodina rastrových strategií (Parallel, Scallop, Blend a Swarf) na svém dalším řádku, šablonování Morph na své další úrovni, průchody Pencil a Corner na své další hraně nebo úseku, kontrola stopky a držáku nástroje ve verifikátoru v každé výšce řezu a počáteční hranice a hranice po zbytkovém obrábění u generovací úlohy. Zrušený generátor nevrací žádnou dráhu nástroje. Ostatní průchody před uvolněním místa dokončí svůj aktuální krok, takže druhé volání `generate` může být ještě nějakou dobu odmítáno. Po dosažení EOF na standardním vstupu server před ukončením počká, až nezrušené aktivní pracovní vlákno skončí a zapíše svou odpověď.

### Nesting na tabule

`nest_sheet` rozmístí 2D součásti na obdélníkové tabule a vrátí rozložení jako bezstavový návrh: umístění na jednotlivých tabulích, počty a využití a neumístěné součásti s důvodem od řešiče. Každé umístění uvádí `tx`, `ty`, `angle_deg` a `mirrored`. Použijte je v tomto pořadí: zrcadlete v X (`x` na `-x`), je-li nastaveno `mirrored`, potom otočte proti směru hodinových ručiček kolem počátku souřadnic součásti o `angle_deg` a potom posuňte o `tx` a `ty`. U zrcadlené součásti při 90 nebo 270 stupních dá jiné pořadí jinou polohu.

## Ukázková relace

Každé volání je `tools/call`; níže uvedené odpovědi jsou zkrácené.

1. `import_model { "path": "bracket.step" }` - model se přidá do dokumentu.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - polotovar pro aktivní upnutí. Kvádr nebo válec převezme umístění stávajícího polotovaru upnutí ve tvaru kvádru nebo válce (například po `fit_stock`); chcete-li ho umístit, zadejte `origin` ([x, y, z], mm). Upnutí, které ještě nemá polotovar nebo má polotovar z modelu, začíná v počátku. Polotovar z modelu sedí na svém modelu a `origin` odmítá.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - nástroj se přidá do dokumentu.
4. `list_operation_types {}`, potom `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - operace s výchozími hodnotami daného druhu. Zatím není vygenerována.
5. `generate {}` - dráhy nástroje pro každou operaci, která není aktuální.
6. `verify {}` - nálezy pro jednotlivé operace a kontrola před postprocesingem na úrovni programu; `"ok"` má hodnotu true jen tehdy, když by se výstup postprocesoru zapsal.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - názvy zapsaných souborů nebo důvody odmítnutí.
8. `undo {}` - vrátí poslední změnu, pokud výsledek není takový, jaký jste chtěli.

## Panel AI Chat

Okno má dokovací panel, ve kterém můžete hovořit s modelem AI, aniž byste opustili aplikaci. Otevřete ho přes **View > Panels > AI Chat**; otevře se vedle panelu Properties. Volá stejné nástroje MCP jako externí agent, takže každá úprava je příkaz, který lze vrátit zpět, se stejnými kontrolami.

Co panel nabízí:

- **Provider** a **Model**. Poskytovatelé jsou Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON a Local Q&A (Read-Only). **Choose model** vypíše modely poskytovatele. Řádky pod ním uvádějí, kde poskytovatel běží a co model umí.
- **Offline only** odmítne jakoukoli cloudovou předvolbu dříve, než se cokoli odešle.
- **Attach selection** odešle s promptem váš aktuální výběr. Je vypnuto, dokud ho nezaškrtnete. **Attach screenshot** je neaktivní: panel uvádí, že snímání obrazovky z průhledu není k dispozici.
- Pole **Prompt** s tlačítky **Send** a **Cancel**. Každý nástroj, který model zavolá, se zobrazí jako karta se svým stavem.
- Model s nástroji většinu z nich spouští přímo, ale nejprve se zeptá u nástroje, který provádí postprocesing, něco odstraňuje (každý nástroj `delete_`), nahrazuje dokument, čte nebo zapisuje soubor (každé volání s `path` nebo `output`) nebo mění stroj, postprocesor, kolébku, úlohu s tabulemi, režim součásti ve vřetenu nebo hodnocení upínání obrobku. Příklady: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** a **load_machine**. Lokální model bez nástrojů a **Local Prompt-JSON** se zeptají před každým nástrojem, který mění dokument. **Local Q&A (Read-Only)** nespouští žádné nástroje a zobrazuje informační pruh. Výzva zobrazí **Confirmation required**, nástroj a jeho argumenty s tlačítky **Allow** a **Deny**. Volba Deny sdělí modelu, že uživatel odmítl.
- **Undo Turn** vrátí jedním kliknutím všechny změny z jednoho kola konverzace. Jakmile potom provedete ruční úpravu, je neaktivní a akci odmítne.

Nativní panel desktopové aplikace se připojuje ke cloudovým poskytovatelům a k lokální službě Ollama. Klíče se berou nejprve z proměnných prostředí, jinak z klíčenky operačního systému prostřednictvím **Set API key...** v panelu. Všechny lokální předvolby panelu používají Ollama a panel nemá pole pro adresu koncového bodu. Nastavení poskytovatelů, externí klienty, současná omezení a čtyři vypracované úlohy CAM najdete v části [Používání AI s CamCraft](@/guide/automate/ai.md).

## Zpět a znovu

Každý nástroj, který mění dokument, představuje jeden krok zpět a `undo` / `redo` procházejí stejnou historii jako Ctrl+Z / Ctrl+Y. V připojeném režimu je to historie otevřeného okna, takže můžete krok agenta vrátit ručně a agent může vrátit váš.

## Odmítnutí

Nástroj, který nemůže provést, co po něm bylo požadováno, odpoví chybou uvádějící nástroj a důvod, například `edit_operation: ...`, a dokument zůstane beze změny. Argument, který nástroj nezná, je odmítnut, nikoli ignorován, takže se překlep nikdy netváří jako „hotovo“. Platí stejné důvody, jaké uvádí okno: viz [Jak číst odmítnutí](@/guide/reference/refusals.md). Neočekávaná vnitřní chyba se zachytí a nahlásí jako odmítnutí; relaci neukončí.

Volání `save_project`, které by přepsalo naposledy otevřený nebo uložený soubor, je odmítnuto, pokud se tento soubor na disku změnil poté, co ho relace otevřela nebo uložila. Zapsalo do něj například druhé okno CamCraft, `git pull` nebo kolega ve sdílené složce. Chyba uvádí název souboru. Uložte na jinou cestu, nebo nástroj zavolejte znovu s `overwrite: true`, čímž soubor nahradíte. V okně zobrazí Save pro stejný případ výzvu.

Některé úpravy se místo odmítnutí provedou úspěšně s polem `warning` na nejvyšší úrovni. U operace **2D Pocket** obsahují `add_operation`, `edit_operation`, `set_tool` a `set_operation_area` pole `"warning"`, když nástroj nemá žádnou polohu uvnitř přesné oblasti, kterou bude `generate` řezat (po odečtení poloměru nástroje a `stock_to_leave`), a upozorňují tak, že `generate` ji odmítne jako užší než nástroj. Naproti tomu volání `edit_operation` u operace **Slot**, které změní `width`, `stock_to_leave` nebo `floor_radius` tak, že nástroj je širší než `width - 2 * stock_to_leave`, je rovnou odmítnuto a dokument zůstane beze změny.

## Bezpečnost

Pro agenta platí stejná pravidla jako pro vás. `verify` hlásí, co by zablokovalo postprocesing, a `post` odmítne s uvedením důvodů, když je některá operace zastaralá, vlastní kontroly operace zjistily něco nebezpečného, simulace najde zaříznutí do obrobku nebo je překročena mez stroje. Agent nemá žádný způsob, jak tyto kontroly přeskočit. Vygenerovaný program se i nadále ověřuje obvyklým způsobem: zkontrolujte ho v prohlížeči G-kódu a před řezáním materiálu ho ověřte na stroji (řez naprázdno, blok po bloku, override posuvové rychlosti stažený na nízkou procentní hodnotu). Viz [Postprocesing](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## První kontrola

Nejprve zkontrolujte stav serveru CamCraft a seznam nástrojů v klientovi. Výpis nástrojů (`tools/list`) nevyžaduje žádný požadavek na model ani volání placeného poskytovatele. Pokud použijete prompt pro agenta, jeho poskytovatel může tuto konverzaci účtovat:

> Používej pouze server CamCraft. Vypiš jeho nástroje a potom zavolej `list_operation_types` s `{}`. Nahlas dostupné druhy operací. Nic neimportuj, neupravuj, negeneruj, neukládej ani nespouštěj postprocesor.

Úspěch znamená neprázdný seznam nástrojů a výsledek s druhy operací, parametry a výchozími hodnotami, nejen tvrzení modelu, že se připojil. V připojeném režimu zavolejte také `get_job` a porovnejte jeho upnutí s otevřeným oknem. Toto volání pouze čte. V režimu headless je prázdná nezávislá úloha normální. Ani jedna z těchto kontrol nedokazuje, že je program pro obrábění bezpečný. Pokud kontrola selže, přečtěte si [Diagnostiku připojení](#connection-diagnostics) dříve, než požádáte o jakoukoli úpravu.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
