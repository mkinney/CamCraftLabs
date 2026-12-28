+++
title = "AI agenti (MCP)"
description = "Prepustite AI agentu da upravlja CamCraftom: postavljanje, načini rada, alati, poništavanje i sigurnost."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

CamCraft sadrži [Model Context Protocol](https://modelcontextprotocol.io) (MCP) server. AI agent povezan s njim može izraditi posao na isti način kao vi u prozoru: uvesti model, zadati pripremak, dodati alate i operacije, generisati putanje alata, provjeriti ih, postprocesorom generisati NC program i poništiti ono što je uradio. Svaka izmjena koju agent napravi izvršava istu poništivu naredbu koju koristi prozor, pa se provjere i historija poništavanja ponašaju identično.

## Pokretanje servera

Server je sastavni dio alata komandne linije:

```
camcraft-cli mcp
```

Komunicira putem JSON-RPC 2.0 preko standardnog ulaza i izlaza, jedna poruka po liniji (MCP stdio transport), pa se na stdout nikada ne ispisuje ništa drugo. Obično ga ne pokrećete ručno: MCP klijent ga pokreće kao podređeni proces i komunicira s njim.

### Načini rada

| Način | Pokretanje | Čime agent upravlja |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Jedan dokument koji server drži u memoriji. Bez prozora. |
| **Povezan s otvorenom aplikacijom** | Pokrenite aplikaciju sa `camcraft-ui --mcp-port <port>` (ili postavite `CAMCRAFT_MCP_PORT`), zatim klijent pokreće `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokument u otvorenom prozoru, uživo: gledate kako agent radi, a njegovi koraci upisuju se u historiju poništavanja tog prozora. |

Povezani način rada je isključen ako ga ne zatražite. Aplikacija sluša samo na loopback adresi (127.0.0.1), poslužuje jednog po jednog klijenta i po zadanim postavkama prekida vezu s klijentom koji 300 sekundi ne pošalje nijednu potpunu liniju. Aktivna `--mcp-port` sesija također ustupa mjesto nakon 30 minuta (ili nakon `--mcp-idle-timeout` kada je to duže) ako drugi klijent čeka na povezivanje. Klijent u redu čekanja koji je poslao poruku prije urednog zatvaranja i dalje se računa kao da čeka, jer TCP ne može razlikovati uredno zatvaranje od poluzatvaranja strane za pisanje koje čeka odgovor. Port `0` bira slobodan port.

Za duže dopušteno vrijeme neaktivnosti postavite `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800`. `CAMCRAFT_MCP_IDLE_TIMEOUT` zadaje istu vrijednost; opcija ima prednost. Koristite nenegativan cijeli broj sekundi koji stane u 64-bitni neoznačeni cijeli broj. `0` isključuje istek zbog neaktivnosti, uključujući i nakon autentifikacije na UI vezi, te isključuje ustupanje sesije nakon 30 minuta. Prazna varijabla okruženja koristi zadanu vrijednost. Neispravna vrijednost zaustavlja pokretanje uz imenovanu grešku. UI veza i dalje zahtijeva ispravan pozdrav (hello) u roku od pet sekundi. Ograničenja linija, vlasništvo jednog klijenta i gašenje ostaju nepromijenjeni. Ovu opciju postavite na aplikaciji, a ne na stdio mostu. Most se ne povezuje ponovo automatski kada aplikacija zatvori vezu.

<a id="setting-up-an-mcp-client"></a>

### Podešavanje MCP klijenta

U svom klijentu koristite **lokalni stdio** server. Klijent pokreće `camcraft-cli`; nemojte unositi TCP adresu aplikacije kao HTTP ili SSE URL. Povezani način rada i dalje koristi CLI kao stdio most.

Ova uputstva provjerena su prema izvornom kodu CamCrafta nakon v0.26.0 i prema povezanoj dokumentaciji klijenata. Meniji klijenata mogu se promijeniti.

#### Pronalaženje instalirane izvršne datoteke

Koristite punu putanju, a ne samo naziv naredbe koji ovisi o klijentovoj varijabli PATH. Zadržite kompletnu instalaciju, uključujući njene prateće datoteke.

| OS i instalacija | Putanja za CLI | Putanja aplikacije za povezani način |
|---|---|---|
| macOS, aplikacija premještena u `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows instalacijski program, zadana mapa po korisniku | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows prenosivi zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB ili RPM | `/usr/lib/camcraft/camcraft-cli` (dostupan i preko omotača `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (dostupan i preko omotača `/usr/bin/camcraft`) |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Na macOS-u drugačija lokacija aplikacije mijenja prefiks. Windows instalacijski program po zadanom instalira za pojedinog korisnika. Njegov način **all users** umjesto toga predlaže `%ProgramFiles%\camcraft`. Obje mape mogu se promijeniti. Koristite stvarnu mapu iz odredišta prečice. Proširite `%LOCALAPPDATA%` ili `%ProgramFiles%` u punu putanju prije nego što ih stavite u unos klijenta; ove skraćenice iz tabele nisu prenosive varijable klijenta. Prenosiva arhiva može se raspakovati bilo gdje. Za AppImage, Flatpak ili Snap koristite mehanizam pokretanja tog paketa; nemojte pretpostaviti da njegova unutrašnja izvršna datoteka ima istu putanju kao u tarball arhivi.

U mapama za Windows i Linux pored izvršne datoteke moraju biti `assets/posts` i `assets/machines`. macOS paket drži ih pod `Contents/Resources/assets`. Simboličke veze na instaliranu izvršnu datoteku podržane su od verzije v0.25.0. Sama **kopija** binarne datoteke nije instalacija: ona ne može pronaći te prateće datoteke. Nemojte je premještati iz njene mape.

Primjeri u nastavku koriste macOS putanju. Prije upotrebe zamijenite je svojom instaliranom putanjom. U JSON-u koristite izlazne znakove za obrnute kose crte u Windows putanjama, na primjer `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. U TOML-u doslovni niz znakova kao što je `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` ne zahtijeva udvostručene obrnute kose crte. Nemojte stavljati navodnike ljuske operativnog sistema unutar vrijednosti naredbe u JSON-u ili TOML-u.

#### Odaberite način bez prozora ili povezani način

| Klijent | Konfiguracija bez prozora | Konfiguracija povezanog načina |
|---|---|---|
| Claude Code | `claude mcp add` sa završnim argumentom `mcp`, prikazano u nastavku | Ista naredba sa `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Isti unos sa `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Ista tabela sa `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Isti unos sa `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Za **povezani** način prvo pokrenite instaliranu aplikaciju. U macOS Terminalu:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Na Linuxu na isti način stavite punu putanju instalirane aplikacije u navodnike. U Windows PowerShellu koristite operator poziva i svoju stvarnu putanju, na primjer:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Ostavite ovu aplikaciju otvorenu. Koristite isti port u konfiguraciji klijenta. Prekinite vezu s drugim povezanim klijentima: aplikacija opslužuje samo jednog po jednog. Za port `0` pročitajte odabrani port iz dnevnika aplikacije i njime zamijenite `7777` u nastavku. Način bez prozora ne treba aplikaciju i ne dijeli dokument otvorenog prozora niti njegovu historiju poništavanja. Svaki proces bez prozora ima vlastiti dokument u memoriji. Izričito sačuvajte projekat ako trebate zadržati kasnije izmjene nakon što se proces završi.

#### Claude Code

Pokrenite **jednu** od ovih naredbi u svojoj ljusci. Opcije prije `--` pripadaju alatu Claude Code; naredba i argumenti nakon toga pripadaju programu CamCraft. Korisnički opseg pohranjuje unos u `~/.claude.json`, za sve projekte.

Bez prozora:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Povezano:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Na Windowsu koristite istu naredbu s Windows putanjom izvršne datoteke u navodnicima. Nemojte ispred te putanje stavljati `&`: pokreće je Claude Code, a ne PowerShell. Za promjenu načina rada uklonite stari unos naredbom `claude mcp remove --scope user camcraft`, a zatim dodajte drugi oblik. Pokrenite novu Claude Code sesiju. Koristite `claude mcp get camcraft` ili `/mcp` za pregled stanja veze i dozvola za alate. Pogledajte [Claude Code MCP referencu](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Otvorite **Settings > Developer > Edit Config**. Spojite unos `camcraft` u postojeći objekat `mcpServers`; zadržite ostale svoje servere.

| OS | Konfiguracijska datoteka |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Bez prozora:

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

Povezano, nakon pokretanja slušača u aplikaciji:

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

Sačuvajte, potpuno zatvorite Claude Desktop, a zatim ga ponovo otvorite. U **Connectors** potražite CamCraft alate. Sam CamCraft ne treba omotač Node.js niti `npx`. Pogledajte zvanični [vodič za postavljanje lokalnog servera](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Spojite **jednu** tabelu u `~/.codex/config.toml` (ili u konfiguraciju pod vašim prilagođenim `CODEX_HOME`). Nemojte istu tabelu deklarisati dvaput. Ovaj unos može sadržavati i datoteka `.codex/config.toml` pouzdanog projekta.

Bez prozora:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Povezano:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Pokrenite novu Codex sesiju. `codex mcp list` prikazuje registrovane servere; u terminalskom klijentu koristite `/mcp` za pregled dostupnih alata. Pogledajte [Codex MCP referencu](https://developers.openai.com/codex/mcp).

#### Cursor

Koristite `.cursor/mcp.json` u projektu ili `~/.cursor/mcp.json` za sve projekte na ovom računaru. Spojite server u postojeći objekat. Ovo su lokalne postavke editora/CLI-ja, a ne postavke hostovanog Cloud Agenta.

Bez prozora:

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

Povezano:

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

Sačuvajte datoteku. Pregledajte server u Cursorovim MCP postavkama, omogućite ga i po potrebi ponovo povežite. Tokom prve provjere ostavite uključeno odobravanje alata. Pogledajte [Cursor MCP referencu](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Dijagnostika veze

| Simptom | Provjera i postupak |
|---|---|
| Izvršna datoteka nije pronađena, `ENOENT`, ili se proces ne može pokrenuti | Provjerite punu putanju iz okruženja klijenta. Razmake zadržite unutar jednog niza znakova naredbe. Na Windowsu koristite `camcraft-cli.exe`. Varijabla PATH u terminalu može se razlikovati od one u desktop klijentu. |
| `no posts folder found` ili `no machines folder found` | Vratite kompletan paket. Koristite njegovu instaliranu izvršnu datoteku ili simboličku vezu, a ne kopiranu binarnu datoteku. Sama uspješno dobijena lista alata ne dokazuje da su datoteke postprocesora prisutne. |
| `camcraft-cli: mcp --connect ...` javlja da je veza odbijena | Prvo pokrenite aplikaciju sa `--mcp-port 7777`. Uskladite port. Nemojte konfigurisati HTTP/SSE. |
| Povezani klijent čeka ili prekida vezu | Prekinite vezu s drugim klijentom. Ponovo se povežite nakon isteka petominutnog vremena neaktivnosti. Provjerite dnevnik aplikacije i MCP dnevnik klijenta. |
| Nema alata nakon izmjene konfiguracije | Provjerite JSON/TOML sintaksu, ponovo pokrenite ili povežite klijenta i pregledajte stanje njegovog servera i dozvole. |
| Alat odbija putanju datoteke | Pročitajte navedeni razlog. Koristite apsolutnu putanju na računaru na kojem radi server. Provjerite pristup i ograničenja alata. U povezanom načinu `open_project` i `new_document` odbijaju zamijeniti otvoreni dokument; koristite File > Open ili File > New u aplikaciji. Nemojte ublažavati odbijanje da bi test prošao. |

## Šta agent može raditi

Uobičajeni tok je `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. To se navodi i u odgovoru servera na prvu poruku klijenta, a `get_job` u svakom trenutku vraća cijeli dokument. Trenutna, mjerodavna lista alata je ono što vrati klijentov poziv `tools/list`; grupe u nastavku su alati u trenutnoj grani `main`.

| Oblast | Alati |
|---|---|
| Dokument i historija | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Pomoć | `list_tips` |
| Modeli, grupe modela i zajedničke geometrije | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF i SVG profili | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Tekst za graviranje | `insert_text` |
| Brze operacije (oblici prema dimenzijama) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Tekst konturnim fontom (zatvoreni oblici) | `insert_outline_text` |
| Postavke i nulte tačke radnog predmeta | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Stezne naprave i stezanje obratka | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Alati i držači | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materijali i režimi rezanja | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Plan stezanja | `export_setup_sheet_pdf` |
| Posao za simulaciju | `export_sim_job` |
| Tijela i brojevi alata | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Komponente i sklopovi alata | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operacije | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Mape nizova | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Nizovi rupa iz brojeva (bez modela) | `add_hole_pattern` |
| Gniježđenje na limu (raspored bez pohranjivanja stanja) | `nest_sheet` |
| Dodavanje jedne odabrane rupe na listu rupa ili njeno uklanjanje s liste | `add_picked_hole`, `remove_picked_hole` |
| Nagnuta ravan (3+2) planarne operacije iz jedne odabrane ravne površine | `set_tilt_from_face` |
| Odabir geometrije | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generisanje, provjera, pokretanje postprocesora | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie nominalna inspekcija | `create_agie_inspection`, `export_agie_inspection` |
| Uvoz mjerenja sondom | `import_probe_results` |

Alati za kartice dokumenata rade samo u povezanom otvorenom prozoru. `list_documents` vraća stabilne ID-ove i označava aktivnu karticu. `activate_document` i `close_document` odbijaju izvršenje dok postprocesor radi ili se zaustavlja. Ostali MCP alati djeluju na aktivnu karticu; promjene kartica u grafičkom sučelju ne javljaju se agentu. Odloženi rad čeka dok njegova kartica ponovo ne postane aktivna.

Zajednička geometrija je imenovana lista odabira koju će operacije moći dijeliti; operacije se još ne mogu povezati s njom. `create_shared_geometry` prima `picks` (ID-ove iz `list_features` na modelima dijelova ili DXF profilima; potpuna ponavljanja se izostavljaju) i neobaveznu oznaku, te geometriji daje stabilan ključ `GeometryN`. Alati za preimenovanje i brisanje primaju ključ ili oznaku. Preimenovanje zadržava ključ i odabire; brisanje ne dira nijedan model, a poništavanje vraća njene odabire. Svaka izmjena je jedan korak poništavanja, a neispravan odabir, prazna ili već zauzeta oznaka ili nepoznat naziv odbijaju se uz poruku koja ih imenuje, bez ikakve izmjene. `list_shared_geometries` služi samo za čitanje. Zajedničke geometrije čuvaju se u datoteci projekta; projekat koji sadrži neku od njih ne može se otvoriti starijom verzijom programa.

`list_tips` vraća savjete iz pomoći kao podatke. Služi samo za čitanje i ne mijenja ni dokument ni historiju poništavanja. Ista četiri savjeta nalaze se u **Help > Tips** u prozoru, a početna stranica može prikazati jedan savjet ispod uobičajenih radnji. Savjet na početnoj stranici skriven je dok traje generisanje, uvoz, rad AI-ja ili prethodno izračunavanje pripremka. **Don't show again** čuva se u postavkama pojedinog korisnika, a **Help > Tips** ostaje dostupan i može vratiti savjet na početnu stranicu. **Show me** otvara stranicu vodiča za savjet.

`finish_setup_guide` pravi novu postavku jednim pozivom. Njegov neobavezni `builtin` ili `path` daje postavci vlastitu mašinu, a neobavezni `post` (naziv ugrađenog postprocesora iz `list_posts`) daje joj vlastiti postprocesor; ako se `post` izostavi, postavka prati postprocesor dokumenta. Poziv koji postavlja postprocesor prvo traži potvrdu, kao i svaka promjena postprocesora.

`list_operation_types` vraća parametre svake vrste operacije, njihove tipove i zadane vrijednosti; `list_tool_catalog` i `list_holder_library` vraćaju ugrađene alate i držače koje agent može dodati. `list_tool_catalog` prima filter: `kind` (na primjer `"drill"`), raspon `min_diameter` / `max_diameter` u mm, `query` (tekst u nazivu) i `compact: true` za kratke redove. Cijeli katalog je predug za ograničenje dužine odgovora na panelu AI razgovora.

`import_model` odgovara poljem `source`, koje sadrži `path` i `sha256` datoteke s kojom je model povezan, i pri prvom uvozu i pri ažuriranju. Prihvata SolidCraft datoteke `.sc` i `.solidcraft`. Ažuriranje također daje `changes`, čini operacije modela zastarjelim i ne generiše putanje niti pokreće postprocesor. `set_model_link` pripada osnovnom skupu alata koji panel AI Chat šalje lokalnom modelu.

`turn_part` okreće dijelove jedne postavke kao što to rade redovi za okretanje na stranici Setups. `deg` su tri ugla oko X, Y i Z: dijelovi se okreću **na** te uglove u odnosu na modelirani položaj ili, uz `by: true`, **za** te uglove iz položaja u kojem se sada nalaze. `pivot` zadržava tačku dijela na koordinatnom početku WCS-a (`wcs_origin`, zadano) ili zadržava središte graničnog okvira dijelova na mjestu (`part_centre`). `setup` imenuje postavku; bez toga se koristi aktivna postavka. Jedan poziv je jedan korak poništavanja. Poziv se odbija, uz poruku koja imenuje problem, za nepoznatu postavku, `deg` koji nisu tri broja, neki drugi pivot, postavku bez dijela i okretanje koje ništa ne mijenja.

`add_operation` i `edit_operation` prihvataju `rest.source` s bilo kojom od dvije riječi koje navodi `list_operation_types`, `entered_tool` ili `previous_operations`. Ključ koji grupa za preostali materijal (rest) nema, kao što je `rest.previous_tool`, i dalje se odbija uz navođenje njegovog imena.

Kod operacije `Drill`, `top_z` je R ravan ciklusa bušenja (gdje brzi hod staje i počinje kretanje posmakom, a ne otvor rupe). Nova operacija `Drill` po zadanom postavlja `top_z` na 2 mm iznad vrha modela (ili 2 mm iznad vrha pripremka za `add_hole_pattern`). Ako `top_z` postavite na vrh rupe, generisanje i postprocesor i dalje rade, uz napomenu `R plane on hole top:`.

Za operaciju `Contour`, `add_operation` i `edit_operation` prihvataju neobavezni `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, zadane vrijednosti `0.25`, `1`, `0`) i `finish_feed` (pozitivan broj u mm/min). Prosljeđivanje `"finish": {}` uključuje slijed sa zadanim vrijednostima, `"finish": null` ga uklanja, `"finish_feed": null` briše zasebno zadani posmak, pa prolazi završne obrade i prazni prolazi preuzimaju `feed`, a izostavljanje bilo kojeg od ta dva ključa zadržava njegovu trenutnu vrijednost.

`add_accessory` prihvata `preset` za meku čeljust, jednu od devet standardnih veličina (pogledajte [Stezanje obratka](@/guide/set-up/workholding.md)). `add_accessory` i `set_accessory` prihvataju `bolt_centres`, `screw` i `material` za meku čeljust; `null` briše središta vijaka ili vijak. Nepoznat preset, `preset` na drugoj vrsti pribora i nepoznat materijal odbijaju se uz navođenje njihovog imena.

### Referenca alata i prompt za lokalni model

`camcraft-cli mcp reference` ispisuje Markdown tabelu svih alata, s njihovim argumentima i punim opisom. Čita istu tabelu kao `tools/list`, pa nikada nije zastarjela. `camcraft-cli mcp prompt` ispisuje sažet prompt za lokalni model (na primjer preko programa Ollama, LM Studio ili `llama-server`): radna pravila, a zatim po jedan red za svaki alat. Preset Local Prompt-JSON na panelu AI Chat šalje ista pravila.

### Poravnanje i koordinatni počeci

`align_part_cylinder` prihvata `pick` cilindrične stijenke iz `list_features`. Odaberite `target: "x"`, `"y"` ili `"z"` (zadano Z). Neobavezni `flip` obrće smjer ose; `angle_deg` okreće poravnati dio oko nje. Time se mijenja poravnanje dijela, a ne koordinatni sistem obratka (WCS).

`place_setup_origin` zadržava rotaciju koordinatnog sistema obratka (WCS). Postavite `source` na `model_box` ili `stock_box`, uz `point: "corner"` ili `"centre"`. Koristite `source: "vertex"` s `pick` vrha (vertex) da ga postavite na element modela. Oba alata prihvataju imenovani `setup`; ako se izostavi, koristi se aktivna postavka. Svaka promjena je jedan korak poništavanja.

### Opcije postprocesora

`get_post_options {}` čita opcije dokumenta. Navedite `setup` da pročitate razriješene opcije imenovane postavke i stanje `follows_document`. `set_post_options` koristi isto izričito određivanje cilja: bez `setup` mijenja se dokument, čak i kada je aktivna druga postavka. Izostavljena polja zadržavaju svoje trenutne vrijednosti.

Na primjer, `set_post_options {"setup":"Finish","per_op":true}` daje postavci Finish vlastite opcije. `set_post_options {"setup":"Finish","follow":true}` vraća je na praćenje dokumenta. Nemojte kombinovati `follow: true` s poljima opcija. Opcije obuhvataju `skip_stops`, `per_op`, `threading` (`g32` ili `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` i `explain`. Prihvaćene vrijednosti pročitajte u `tools/list`.

`detect_holes` u svom polju `skipped` prijavljuje rupe koje ne kreira: pročitajte ga prije nego što pretpostavite da je svaka rupa postala operacija. Odbijena operacija izbušivanja (Bore) ne zamjenjuje se prešutno operacijom bušenja (Drill). Uz `model`, svaka rupa ima `floor`: `through`, `confirmed` ili `unresolved` (izlaz u slobodan prostor, a ne dno).

### Vanjska NC simulacija

`simulate_gcode` je dostupan kroz headless MCP preko lokalnog stdio. Navedite pouzdanu lokalnu običnu UTF-8 datoteku unutar radnog direktorija servera. Provjera putanje je konvencija za pouzdane ulazne podatke. Stavka u direktoriju može se promijeniti između provjere i otvaranja. Datoteke su ograničene na 16 MiB i na ograničenje parsera od 100,000 (sto hiljada) pomaka. Fiksni ciklusi se prije izvršavanja broje prema procijenjenom broju pomaka nakon razlaganja. Proslijedite `path` i stvarni `initial_position_mm` kao `[X, Y, Z]` u radnom koordinatnom okviru prvog kretanja. Koristite `tool_map` da broj alata iz programa povežete s alatom iz dokumenta, na primjer `{"7":"EM-0400-2FL"}`. Ostali T brojevi koriste brojeve alata iz dokumenta. Navedite `setup` da odaberete imenovanu postavku ili ga izostavite da se koristi aktivna postavka. Zadana vrijednost za `dialect` je `rs274`. Podržane ISO G-code dijalekte za glodanje pogledajte u `tools/list`. PICOMAX Klartext nije obuhvaćen ovim alatom.

Odgovor sadrži broj sekcija i pomaka, uzorkovani pripremak i odstupanje kada postavka ima cilj. Nalazi sadrže brojeve redova izvornog koda kada su dostupni. Problemi i napomene koji se odnose na cijeli program opisuju provjere koje nemaju red izvornog koda ili se nisu mogle izvršiti. Stezne naprave se procjenjuju prema njihovim zatvorenim mrežama, kao u `verify`, pa alat može proći kroz otvor u škripcu. Stezna naprava bez zatvorene mreže procjenjuje se prema svom graničnom okviru. Izvještaj ostavlja dokument i njegove generisane operacije netaknutim.

### Skripte postprocesora

`list_posts {}` navodi ugrađene postprocesore i korisničke `.cps` datoteke. Svaki red daje podržane vrste mašina, jedinice programa, ekstenziju datoteke i deklarisane opcije. `select_post {"post":"Haas"}` odabire postprocesor dokumenta u jednom koraku poništavanja. Navedite `.cps` putanju za vlastitu skriptu ili `null` za zadani postprocesor.

`preview_post` izvršava skriptu i vraća tekst NC programa bez upisivanja datoteke. Navedite `source` ili `path`, te `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Izostavite `sample` da biste koristili operacije dokumenta i njihove montirane mašine. `machine` navedite samo uz uzorak. Greška u skripti vraća `ok: false` i red s greškom, brojano od jedan. `findings` daje upozorenja u obliku nalaza alata `verify`.

Kada provjera NC programa ili upozorenje odbije `post` ili `preview_post`, odgovor zadržava svoj tekst i dodaje strukturirani sadržaj: `reason` (isti tekst) i `findings`, u obliku nalaza alata `verify`. Zapisani `post` navodi vlastita upozorenja u `findings`.

`save_post_script {"file":"my-post","source":"..."}` sprema u `CAMCRAFT_POSTS` ili u `camcraft/posts` u folderu korisničkih podataka. Navedite samo ime datoteke. Koristite `"overwrite": true` da zamijenite postojeću datoteku. Pokrenuta aplikacija pita prije spremanja ili odabira postprocesora. Pokrenite headless server (`camcraft-cli mcp`) s `--allow-post-save` da omogućite spremanje.

`get_readback {}` izvršava montirani postprocesor dokumenta bez upisivanja datoteke. Može provjeriti jedan program iz ugrađenog Heidenhain Klartext postprocesora u podržanom koordinatnom okviru. Savjetodavni izvještaj daje `verdict`, `blocks_post`, `findings` i broj izostavljenih nalaza (`more`). Svaki nalaz daje pravilo, ozbiljnost, red programa ili `null` i poruku. Za nepodržani izlaz, verdict je `not-checked`, a izvještaj navodi razlog. Ako postprocesor odbije program, alat vraća to odbijanje. Odgovor `post` sadrži izvještaj `readback` za program koji je upisao, uključujući i kada se koristi zamjenski postprocesor.

<a id="agie-nominal-inspection"></a>

### Agie nominalna inspekcija

Montirajte predložak Classic 2S na aktivnu postavku. Postavite DXF na vrh referentnog kvadra od 10 mm i postavite radni koordinatni početak po Z na njegovom vrhu. Koristite `list_features` da prepoznate zatvoreni lanac. Proslijedite njegov ID, naziv crteža, naziv operacije, žičani alat od 0.25 mm i središte rupe od 3 mm u `create_agie_inspection`. Početne koordinate su globalne XY koordinate u milimetrima. Operacija nema skup parametara generatora za rez i može se spremiti i ponovo otvoriti.

Pozovite `export_agie_inspection` s nazivom spremljene operacije i novim direktorijem. Posljednji dio naziva direktorija daje osnovu imena DOS datoteke velikim slovima. CLI ekvivalent je `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Obrazac za kreiranje u desktop aplikaciji nalazi se pod **Setup → Post → Agie nominal inspection**. Odaberite spremljenu operaciju da biste koristili **Export Agie inspection setup**.

Uvezite ISO geometriju i tokom uvoza skripte držite njen SBR pored SBL. Kreirajte novi komad i potvrdite da ima nula radnih koraka. Izvorni komad ima nultu dužinu i širinu jer su stvarne XY mjere pripremka nepoznate. Kontura koristi radnu nultu tačku projekta. Stvarna Z mjera pripremka i hod bez navedenih granica mašine ostaju neprovjereni. Posao bira zadani okomiti prilaz upravljačke jedinice. Stezanje, stvarne putanje ulaza i izlaza te efektivni parametri erozije ostaju neprovjereni.

Na offline Classic 2S, formalna provjera posla prijavljuje nedefinisanu tehnologiju (`Technologie: te definiëren`). Provjera cijelog komada također prijavljuje da su njegove dimenzije premale (`Dimensions X, Y, Z: Waarde te laag`), jer kontrolni komad bilježi nulu za svoju nepoznatu dužinu i širinu.

### Posao za simulaciju

`export_sim_job` upisuje simulacijski posao jedne postavke u novi ili prazan `directory`; `setup` je potreban kada projekat ima više od jedne postavke. To je isti izvoz kao [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), gdje su navedene datoteke i slučajevi odbijanja. Ne mijenja nijedan dokument.

### Biblioteke alata i tabele alata mašine

`import_tool_library` i `export_tool_library` prihvataju izvorne `.camtools` datoteke, kao i Tormach PathPilot `.csv` tabele alata i Hurco WinMax `.TCM` biblioteke. Proslijedite neobavezni `format` (`"auto"`, `"camtools"`, `"pathpilot"` ili `"hurco"`) i `units` (`"mm"` ili `"inch"`, a za tabele upravljačke jedinice zadane su jedinice dokumenta). Hurco `.TCM` izvoz odbija alat čiji držač alata ne navodi dužinu od mjerne linije vretena (nacrtani profil, uvezeno tijelo, složaj komponenti): takav alat izvezite u `.camtools`. Za mapiranje polja i slučajeve odbijanja pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Komponente i sklopovi alata

Alat s izmjenjivim pločicama može se sastaviti od komponenti: držača alata ili adaptera, tijela glodala s ležištima za pločice i pločice. `list_tool_components` prikazuje ugrađene komponente, vašu biblioteku komponenti i komponente dokumenta. Uz `compatible_with` zadržava samo komponente koje odgovaraju zadanoj, na primjer tijela glodala koja primaju određenu pločicu. `set_tool_assembly` slaže komponente dokumenta na alat, a prečnik alata, radijus ugla i tijelo držača proizlaze iz tog sklopa. `get_tool_assembly` očitava taj sklop. `upsert_tool_component` uređuje dijeljenu komponentu i svaki alat sastavljen od nje mijenja se u istom koraku poništavanja. `set_tool_component_mesh` daje komponenti njeno tijelo iz STEP, STL ili OBJ datoteke, postavljeno prema njenom montažnom koordinatnom sistemu, na isti način kao tijelo vretena ili struga. `edit_user_holder` uređuje držač alata prema njegovom obliku (konus, stega, provrt, dužina od mjerne linije, vrh i najveći prečnik), kao i obrazac za držač, u jednom koraku poništavanja. `sync_tool_component` preuzima bibliotečku kopiju komponente u dokument. `save_library_component` i `delete_library_component` mijenjaju datoteku vaše biblioteke komponenti. To su izmjene datoteke i ne mogu se poništiti. Ugrađene komponente su samo za čitanje.

### Generisanje u pozadini i otkazivanje

U načinu rada **Headless** (`camcraft-cli mcp`), `generate` se izvršava u pozadinskoj radnoj niti (jedna po jedna operacija redoslijedom programa za neimenovani `generate {}`, uz preskakanje operacija koje su već ažurne ili su uklonjene prije nego što su došle na red). Priključeni način rada (`--connect`) ostaje sinhron.

Odbijena operacija ne zaustavlja neimenovani `generate`: svaka kasnija operacija se i dalje generiše, a svako generisanje je stvaran korak koji se može poništiti, kao u aplikaciji. Poziv zatim odgovara greškom koja navodi svaku odbijenu operaciju, po jedan red za svaku, redoslijedom programa, i posljednjim redom `generated: A, B` s operacijama koje jeste generisao. Imenovani `generate` ponovo generiše operacije koje navodi, bez obzira na njihovo stanje. `cam.generate()` u skripti radi na isti način. Za ponovnu izradu svih operacija, bile ažurne ili ne, pogledajte [Ponovno generisanje svega](@/guide/automate/mcp-regenerate-all.md).

Dok headless radna nit za `generate` radi:

- Ostali pozivi odmah dobijaju odgovor na niti sesije, pa JSON-RPC odgovori mogu stići drugačijim redoslijedom od zahtjeva (uparuju se po `id`).
- `get_job` odmah čita aktivni dokument i javlja trenutni status operacije (`"never"` ili `"stale"`) dok radna nit ne završi i ne upiše putanju (`"ok"`).
- `save_project` odmah odgovara i zapisuje dokument u trenutnom stanju, bez još neupisane putanje alata (uobičajena pravila za datoteke samo za čitanje i zastarjele datoteke `overwrite` i dalje važe).
- Drugi `generate` se odbija dok je radna nit aktivna, uključujući i vrijeme dok se otkazana radna nit još zaustavlja (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` i `new_document` se odbijaju dok radna nit radi (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Uređivanje ili poništavanje ciljne operacije dok njena radna nit radi je dozvoljeno, ali kada radna nit završi, CamCraft provjerava da li operacija i keširana putanja i dalje odgovaraju onome što je bilo pripremljeno; ako su se promijenile, rezultat se odbacuje i `generate` odgovara greškom (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Brisanje ciljne operacije dok njena radna nit radi (`delete_operation`, `undo` njenog dodavanja ili preimenovanje) zaustavlja generisanje. Poziv koji ju je uklonio odgovara prvi. Zatim `generate` odmah odgovara greškom (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), s redom `not generated: A, B` za operacije iz reda čekanja koje ostavlja. Radna nit se otkazuje kako je opisano u nastavku i oslobađa svoje mjesto kada dođe do sljedeće tačke otkazivanja.
- Slanje JSON-RPC obavještenja `notifications/cancelled` s `{ "requestId": <id> }` otkazuje odgovarajući headless `generate`: preostale operacije u redu čekanja se brišu, ne šalje se odgovor ni na obavještenje ni na otkazani ID zahtjeva, a svaki rezultat koji je još u obradi odbacuje se bez diranja dokumenta ili historije poništavanja. Podržani generatori kooperativno provjeravaju otkazivanje kako bi se ranije zaustavili i oslobodili mjesto radne niti: stepenasti niz dubinskih nivoa operacije 3D Pocket i konturni prstenovi s konstantnim Z (waterline) na svakom Z nivou, rasterska porodica (Parallel, Scallop, Blend i Swarf) na sljedećoj liniji, Morph prelaz (loft) na sljedećem nivou, prolazi Pencil i Corner na sljedećoj ivici ili neprekinutom dijelu prolaza, provjera drške i držača alata u verifikatoru na svakoj visini reza, te granice početka i faze nakon rest obrade (post-rest) u zadatku generisanja. Otkazani generator ne vraća putanju alata. Ostali prolazi dovršavaju svoj trenutni korak prije oslobađanja mjesta, pa drugi `generate` neko vrijeme može biti odbijen. Na EOF standardnog ulaza, server čeka da aktivna radna nit koja nije otkazana završi i zapiše svoj odgovor prije izlaska.

### Raspoređivanje dijelova na limu (nesting)

`nest_sheet` raspoređuje 2D dijelove na pravougaone limove i vraća raspored kao prijedlog bez čuvanja stanja: položaje po limu, brojeve komada i iskorištenost, te neraspoređene dijelove s razlogom koji navodi algoritam za raspoređivanje. Svaki položaj navodi `tx`, `ty`, `angle_deg` i `mirrored`. Primijenite ih ovim redoslijedom: preslikajte po X kao u ogledalu (`x` u `-x`) kada je `mirrored` postavljeno, zatim zarotirajte u smjeru suprotnom od kazaljke na satu oko koordinatnog početka dijela za `angle_deg`, a zatim pomjerite za `tx` i `ty`. Za preslikani dio pod 90 ili 270 stepeni, drugačiji redoslijed daje drugačiji položaj.

## Primjer sesije

Svaki poziv je `tools/call`; odgovori u nastavku su skraćeni.

1. `import_model { "path": "bracket.step" }` - model se dodaje u dokument.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - pripremak za aktivnu postavku. Kvadar ili valjak zadržava mjesto postojećeg pripremka u obliku kvadra ili valjka u toj postavci (na primjer nakon `fit_stock`); navedite `origin` ([x, y, z], mm) da biste ga postavili. Postavka koja još nema pripremak ili ima pripremak iz modela počinje u koordinatnom početku. Pripremak iz modela nalazi se na svom modelu i odbija `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - alat se dodaje u dokument.
4. `list_operation_types {}`, zatim `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - operacija popunjena zadanim vrijednostima te vrste. Još nije generisana.
5. `generate {}` - putanje alata za svaku operaciju koja nije ažurna.
6. `verify {}` - nalazi po operaciji i završna provjera za postprocesor na nivou programa; `"ok"` ima vrijednost true samo kada bi izlaz postprocesora bio zapisan.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - nazivi zapisanih datoteka ili razlozi odbijanja.
8. `undo {}` - poništava posljednju promjenu ako rezultat nije ono što ste željeli.

## Panel AI Chat

Prozor ima usidreni panel za razgovor s AI modelom bez napuštanja aplikacije. Otvorite ga preko **View > Panels > AI Chat**; otvara se pored panela Properties. Poziva iste MCP alate kao i vanjski agent, pa je svaka izmjena naredba koja se može poništiti, uz iste provjere.

Šta panel nudi:

- **Provider** i **Model**. Pružaoci usluge su Anthropic (Cloud), OpenAI (ChatGPT modeli), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON i Local Q&A (Read-Only). **Choose model** prikazuje modele pružaoca usluge. Redovi ispod toga navode gdje pružalac usluge radi i šta model može.
- **Offline only** odbija svaku unaprijed zadanu postavku u oblaku prije nego što se išta pošalje.
- **Attach selection** šalje vaš trenutni odabir zajedno s upitom. Isključeno je dok ga ne označite. **Attach screenshot** je onemogućeno: panel navodi da snimanje ekrana prikaza nije dostupno.
- Polje **Prompt** s **Send** i **Cancel**. Svaki alat koji model pozove prikazuje se kao kartica sa svojim statusom.
- Model s alatima većinu njih pokreće direktno, ali prvo traži dozvolu za alat koji pokreće postprocesor, briše nešto (svaki alat `delete_`), zamjenjuje dokument, čita ili zapisuje datoteku (svaki poziv s `path` ili `output`), ili mijenja mašinu, postprocesor, nagibni obrtni sto (trunnion), zadatak s limom, način rada s dijelom u vretenu ili nazivnu vrijednost stezanja obratka. Primjeri: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** i **load_machine**. Lokalni model bez alata i **Local Prompt-JSON** traže dozvolu prije svakog alata koji mijenja dokument. **Local Q&A (Read-Only)** ne pokreće nikakve alate i prikazuje traku s obavještenjem. Upit prikazuje **Confirmation required**, alat i njegove argumente, uz **Allow** i **Deny**. Deny javlja modelu da je korisnik odbio.
- **Undo Turn** jednim klikom vraća sve promjene iz jednog kruga razgovora. Onemogućeno je i odbija izvršenje kada ste nakon toga ručno napravili izmjenu.

Izvorni desktop panel povezuje se s pružaocima usluga u oblaku i s lokalnom Ollamom. Ključevi se prvo uzimaju iz varijabli okruženja ili iz spremišta ključeva operativnog sistema putem **Set API key...** u panelu. Sve lokalne unaprijed zadane postavke panela koriste Ollamu, a panel nema polje za krajnju tačku (endpoint). Pogledajte [Korištenje AI u programu CamCraft](@/guide/automate/ai.md) za podešavanje pružaoca usluge, vanjske klijente, trenutna ograničenja i četiri razrađena CAM zadatka.

## Poništavanje i ponavljanje

Svaki alat koji nešto mijenja predstavlja jedan korak poništavanja, a `undo` / `redo` prolaze kroz istu historiju kao Ctrl+Z / Ctrl+Y. U priključenom načinu rada to je historija otvorenog prozora, pa možete ručno poništiti korak agenta, a agent može poništiti vaš.

## Odbijanja

Alat koji ne može uraditi ono što se od njega traži odgovara greškom koja navodi alat i razlog, na primjer `edit_operation: ...`, a dokument ostaje nepromijenjen. Argument koji alat ne poznaje se odbija, a ne zanemaruje, pa se greška u kucanju nikada ne protumači kao "done" (obavljeno). Važe isti razlozi koje daje i prozor: pogledajte [Čitanje poruke o odbijanju](@/guide/reference/refusals.md). Neočekivana interna greška se hvata i prijavljuje kao odbijanje; ona ne prekida sesiju.

`save_project` preko posljednje otvorene ili sačuvane datoteke se odbija kada se ta datoteka na disku promijenila nakon što ju je sesija otvorila ili sačuvala. Na primjer, zapisao ju je drugi CamCraft prozor, `git pull` ili kolega u dijeljenom folderu. Greška navodi datoteku. Sačuvajte na drugu putanju ili ponovo pozovite alat s `overwrite: true` da biste zamijenili datoteku. U prozoru, Save za isti slučaj prikazuje upit.

Neke izmjene uspiju i vrate polje `warning` na najvišem nivou umjesto odbijanja. Za džep, operaciju **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` i `set_operation_area` uključuju `"warning"` kada alat nema nijedan položaj unutar tačnog područja u kojem će `generate` napraviti rez (nakon oduzimanja radijusa alata i `stock_to_leave`), uz upozorenje da će `generate` odbiti to područje kao uže od alata. Nasuprot tome, **Slot** `edit_operation` koji promijeni `width`, `stock_to_leave` ili `floor_radius` tako da je alat širi od `width - 2 * stock_to_leave` odmah se odbija i ostavlja dokument nepromijenjenim.

## Sigurnost

Za agenta važe ista pravila kao i za vas. `verify` javlja šta bi spriječilo obradu postprocesorom, a `post` odbija i navodi razloge kada je operacija zastarjela, kada su provjere same operacije našle nešto nesigurno, kada simulacija nađe neželjeno zasijecanje alata u komad ili kada je prekoračena granica mašine. Agent ne može ni na koji način preskočiti te provjere. Program dobijen postprocesorom i dalje se provjerava na uobičajen način: pregledajte ga u pregledniku G-koda i provjerite ga na mašini (probni rez u prazno, rad rečenicu po rečenicu, smanjen override posmaka) prije rezanja materijala. Pogledajte [Obrada postprocesorom](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Prva provjera

Prvo provjerite status CamCraft servera u klijentu i listu alata. Za ispis liste alata (`tools/list`) nije potreban zahtjev modelu ni plaćeni poziv provajderu. Ako koristite prompt za agenta, njegov provajder može naplatiti taj razgovor:

> Koristi samo CamCraft server. Izlistaj njegove alate, a zatim pozovi `list_operation_types` s `{}`. Prijavi dostupne vrste operacija. Ništa ne uvozi, ne uređuj, ne generiši, ne spremaj i ne pokreći postprocesor.

Uspjeh znači da postoje neprazna lista alata i rezultat s vrstama operacija, parametrima i zadanim vrijednostima, a ne samo da model kaže da se povezao. U povezanom (attached) načinu rada pozovite i `get_job` te uporedite njegovu postavku s otvorenim prozorom. Ovo samo čita podatke. U headless načinu rada prazan nezavisan posao je normalan. Nijedna od ovih provjera ne dokazuje da je program za mašinsku obradu siguran. Ako ne uspije, pročitajte [Dijagnostika veze](#connection-diagnostics) prije nego što zatražite bilo kakvu izmjenu.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
