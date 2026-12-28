+++
title = "AI agenti (MCP)"
description = "Omogućite AI agentu da upravlja CamCraftom: postavljanje, načini rada, alati, poništavanje i sigurnost."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

CamCraft sadrži poslužitelj za [Model Context Protocol](https://modelcontextprotocol.io) (MCP). AI agent povezan s njim može izraditi posao na isti način kao što biste to učinili vi u prozoru: uvesti model, zadati pripremak, dodati alate i operacije, generirati putanje alata, provjeriti ih, postprocesirati NC program i poništiti ono što je napravio. Svaka promjena koju agent napravi izvršava istu naredbu s mogućnošću poništavanja koju koristi i prozor, pa se provjere i povijest poništavanja ponašaju jednako.

## Pokretanje poslužitelja

Poslužitelj je dio alata naredbenog retka:

```
camcraft-cli mcp
```

Komunicira protokolom JSON-RPC 2.0 preko standardnog ulaza i izlaza, jedna poruka po retku (MCP stdio prijenos), pa se na stdout nikada ne ispisuje ništa drugo. Obično ga ne pokrećete ručno: MCP klijent pokreće ga kao podređeni proces i komunicira s njim.

### Načini rada

| Način rada | Pokretanje | Čime agent upravlja |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Jedan dokument koji poslužitelj drži u memoriji. Bez prozora. |
| **Povezan s otvorenom aplikacijom** | Pokrenite aplikaciju s `camcraft-ui --mcp-port <port>` (ili postavite `CAMCRAFT_MCP_PORT`), a zatim klijent pokreće `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokument u otvorenom prozoru, uživo: gledate kako agent radi, a njegovi koraci upisuju se u povijest poništavanja prozora. |

Povezani način rada isključen je ako ga ne zatražite. Aplikacija sluša samo na povratnoj (loopback) adresi (127.0.0.1), istodobno poslužuje samo jednog klijenta i prema zadanim postavkama prekida vezu s klijentom koji 300 sekundi ne pošalje nijedan cijeli redak. Aktivna sesija `--mcp-port` također popušta mjesto nakon 30 minuta (ili nakon `--mcp-idle-timeout` kada je to dulje) ako drugi klijent čeka na povezivanje. Klijent u redu čekanja koji je poslao poruku prije urednog zatvaranja i dalje se računa kao da čeka, jer TCP ne može razlikovati uredno zatvaranje od jednostranog zatvaranja samo smjera slanja (write-side half-close) koje čeka odgovor. Port `0` odabire slobodan port.

Postavite `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` za dulje dopušteno razdoblje neaktivnosti. `CAMCRAFT_MCP_IDLE_TIMEOUT` zadaje istu vrijednost; opcija ima prednost. Upotrijebite nenegativan cijeli broj sekundi koji stane u 64-bitni cijeli broj bez predznaka. `0` isključuje istek zbog neaktivnosti, uključujući i nakon autentifikacije na vezi s korisničkim sučeljem (UI), te isključuje popuštanje sesije nakon 30 minuta. Prazna varijabla okruženja koristi zadanu vrijednost. Neispravna vrijednost zaustavlja pokretanje uz pogrešku koja je imenuje. Veza s korisničkim sučeljem i dalje zahtijeva valjani pozdrav (hello) unutar pet sekundi. Granice za retke, vlasništvo jednog klijenta i gašenje ostaju nepromijenjeni. Ovu opciju postavite na aplikaciji, a ne na stdio mostu. Most se ne povezuje ponovno automatski kada aplikacija zatvori vezu.

<a id="setting-up-an-mcp-client"></a>

### Postavljanje MCP klijenta

U svom klijentu upotrijebite **lokalni stdio** poslužitelj. Klijent pokreće `camcraft-cli`; nemojte unositi TCP adresu aplikacije kao HTTP ili SSE URL. Povezani način rada i dalje koristi CLI kao stdio most.

Ove su upute provjerene prema izvornom kodu CamCrafta nakon verzije v0.26.0 i povezanoj dokumentaciji klijenata. Izbornici klijenata mogu se promijeniti.

#### Pronalaženje instalirane izvršne datoteke

Koristite punu putanju, a ne samo naziv naredbe koji ovisi o varijabli PATH klijenta. Zadržite cijelu instalaciju, uključujući njezine resurse.

| OS i instalacija | Putanja do CLI-ja | Putanja do aplikacije za povezani način rada |
|---|---|---|
| macOS, aplikacija premještena u `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Instalacijski program za Windows, zadana mapa po korisniku | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Prijenosni zip za Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB ili RPM | `/usr/lib/camcraft/camcraft-cli` (dostupno i preko omotača `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (dostupno i preko omotača `/usr/bin/camcraft`) |
| Tarball za Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Na sustavu macOS drukčija lokacija aplikacije mijenja prefiks. Instalacijski program za Windows prema zadanim postavkama instalira za pojedinog korisnika. Njegov način **all users** umjesto toga predlaže `%ProgramFiles%\camcraft`. Obje se mape mogu promijeniti. Koristite stvarnu mapu iz odredišta prečaca. Prije unosa u konfiguraciju klijenta zamijenite `%LOCALAPPDATA%` ili `%ProgramFiles%` punom putanjom; ove kratice iz tablice nisu prenosive varijable klijenta. Prijenosna arhiva može se raspakirati bilo gdje. Za AppImage, Flatpak ili Snap koristite mehanizam pokretanja tog paketa; nemojte pretpostaviti da je njegova unutarnja izvršna datoteka na istoj putanji kao u tarball paketu.

Mapama za Windows i Linux potrebne su `assets/posts` i `assets/machines` uz izvršnu datoteku. Paket za macOS drži ih u `Contents/Resources/assets`. Simboličke poveznice na instaliranu izvršnu datoteku podržane su od verzije v0.25.0. Sama **kopija** binarne datoteke nije instalacija: ona ne može pronaći te resurse. Nemojte je premještati iz njezine mape.

U primjerima u nastavku koristi se putanja za macOS. Prije upotrebe zamijenite je svojom instalacijskom putanjom. U formatu JSON obrnute kose crte sustava Windows morate zaštititi (escape), na primjer `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. U formatu TOML doslovni niz znakova poput `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` ne treba udvostručene obrnute kose crte. Nemojte stavljati navodnike ljuske unutar vrijednosti naredbe u JSON-u ili TOML-u.

#### Odaberite način bez prozora ili povezani način

| Klijent | Konfiguracija bez prozora | Konfiguracija za povezani način |
|---|---|---|
| Claude Code | `claude mcp add` sa završnim argumentom `mcp`, prikazano u nastavku | Ista naredba s `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Isti unos s `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Ista tablica s `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Isti unos s `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Za **povezani** način najprije pokrenite instaliranu aplikaciju. U Terminalu na sustavu macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Na Linuxu na isti način stavite punu putanju instalirane aplikacije u navodnike. U Windows PowerShellu upotrijebite operator poziva i svoju stvarnu putanju, na primjer:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Ostavite ovu aplikaciju otvorenom. U konfiguraciji klijenta upotrijebite isti port. Odspojite druge povezane klijente: aplikacija poslužuje samo jednoga istodobno. Za port `0` očitajte odabrani port iz zapisnika aplikacije i njime zamijenite `7777` u nastavku. Načinu bez prozora ne treba aplikacija i on ne dijeli dokument ni povijest poništavanja s otvorenim prozorom. Svaki proces bez prozora drži vlastiti dokument u memoriji. Izričito spremite projekt ako trebate sačuvati kasnije izmjene nakon što se proces zatvori.

#### Claude Code

Pokrenite **jednu** od ovih naredbi u svojoj ljusci. Opcije ispred `--` pripadaju programu Claude Code; naredba i argumenti iza toga pripadaju programu CamCraft. Korisnički opseg (user) sprema unos u `~/.claude.json` i vrijedi za sve projekte.

Bez prozora:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Povezano:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Na Windowsu upotrijebite istu naredbu s putanjom izvršne datoteke za Windows u navodnicima. Nemojte ispred te putanje stavljati `&`: pokreće je Claude Code, a ne PowerShell. Za promjenu načina uklonite stari unos naredbom `claude mcp remove --scope user camcraft`, a zatim dodajte drugi oblik. Pokrenite novu sesiju programa Claude Code. Upotrijebite `claude mcp get camcraft` ili `/mcp` za provjeru stanja veze i dozvola alata. Pogledajte [referencu za MCP u programu Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Otvorite **Settings > Developer > Edit Config**. Spojite unos `camcraft` s postojećim objektom `mcpServers`; zadržite ostale svoje poslužitelje.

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

Povezano, nakon pokretanja slušača (listener) u aplikaciji:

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

Spremite, potpuno zatvorite Claude Desktop, a zatim ga ponovno otvorite. U **Connectors** provjerite ima li alata programa CamCraft. Samom programu CamCraft nije potreban omotač Node.js ni `npx`. Pogledajte službeni [vodič za postavljanje lokalnog poslužitelja](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Dodajte **jednu** tablicu u `~/.codex/config.toml` (ili u konfiguraciju u vlastitoj mapi `CODEX_HOME`). Nemojte istu tablicu deklarirati dvaput. Ovaj se unos može nalaziti i u datoteci `.codex/config.toml` pouzdanog projekta.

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

Pokrenite novu sesiju programa Codex. `codex mcp list` prikazuje registrirane poslužitelje; u terminalskom klijentu upotrijebite `/mcp` za pregled dostupnih alata. Pogledajte [referencu za MCP u programu Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Upotrijebite `.cursor/mcp.json` u projektu ili `~/.cursor/mcp.json` za sve projekte na ovom računalu. Dodajte poslužitelj u postojeći objekt. Ovo su lokalne postavke uređivača/CLI-ja, a ne postavljanje hostiranog Cloud Agenta.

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

Spremite datoteku. Provjerite poslužitelj u MCP postavkama programa Cursor, omogućite ga i po potrebi ponovno povežite. Tijekom prve provjere ostavite odobravanje alata uključenim. Pogledajte [referencu za MCP u programu Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Dijagnostika veze

| Simptom | Provjera i postupak |
|---|---|
| Izvršna datoteka nije pronađena, `ENOENT` ili se proces ne pokreće | Provjerite punu putanju iz okruženja klijenta. Razmake zadržite unutar jednog naredbenog niza. Na Windowsu upotrijebite `camcraft-cli.exe`. PATH terminala može se razlikovati od PATH-a stolnog klijenta. |
| `no posts folder found` ili `no machines folder found` | Vratite cijeli paket. Upotrijebite njegovu instaliranu izvršnu datoteku ili simboličku poveznicu, a ne kopiranu binarnu datoteku. Sam uspješan ispis popisa alata ne dokazuje da su resursi postprocesora prisutni. |
| `camcraft-cli: mcp --connect ...` javlja da je veza odbijena | Najprije pokrenite aplikaciju s `--mcp-port 7777`. Port se mora podudarati. Nemojte konfigurirati HTTP/SSE. |
| Povezani klijent čeka ili se odspaja | Odspojite drugog klijenta. Ponovno se povežite nakon isteka od pet minuta neaktivnosti. Provjerite zapisnik aplikacije i MCP zapisnik klijenta. |
| Nema alata nakon izmjene konfiguracije | Provjerite sintaksu JSON-a/TOML-a, ponovno pokrenite ili povežite klijenta te provjerite stanje i dozvole poslužitelja u njemu. |
| MCP alat odbija putanju datoteke | Pročitajte navedeni razlog. Upotrijebite apsolutnu putanju na računalu na kojem radi poslužitelj. Provjerite pristup i ograničenja alata. U povezanom načinu `open_project` i `new_document` odbijaju zamijeniti otvoreni dokument; u aplikaciji upotrijebite File > Open ili File > New. Nemojte ublažavati odbijanje samo da bi test prošao. |

## Što agent može raditi

Uobičajeni je tijek `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. To kaže i odgovor poslužitelja na prvu poruku klijenta, a `get_job` u svakom trenutku vraća cijeli dokument. Trenutačni i mjerodavni popis alata jest ono što vrati klijentov poziv `tools/list`; skupine u nastavku alati su u trenutačnoj grani `main`.

| Područje | Alati |
|---|---|
| Dokument i povijest | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Pomoć | `list_tips` |
| Modeli, grupe modela i zajedničke geometrije | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF i SVG profili | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Tekst za graviranje | `insert_text` |
| Brze operacije (oblici zadani kotama) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Tekst u konturnom fontu (zatvoreni oblici) | `insert_outline_text` |
| Stezanja i nultočke obratka | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Naprave i stezni pribor | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Alati i držači alata | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materijali i parametri rezanja | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Plan stezanja | `export_setup_sheet_pdf` |
| Simulacijski posao | `export_sim_job` |
| Tijela i brojevi alata | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Komponente i sklopovi alata | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operacije | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Mape nizova | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Nizovi provrta zadani brojevima (bez modela) | `add_hole_pattern` |
| Gniježđenje na ploči (raspored bez čuvanja stanja) | `nest_sheet` |
| Dodavanje jednog odabranog provrta na popis provrta ili uklanjanje s njega | `add_picked_hole`, `remove_picked_hole` |
| Nagnuta ravnina (3+2) ravninske operacije iz jedne odabrane ravne plohe | `set_tilt_from_face` |
| Odabir geometrije | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generiranje, verifikacija, postprocesiranje | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Nazivna inspekcija Agie | `create_agie_inspection`, `export_agie_inspection` |
| Uvoz rezultata mjerenja sondom | `import_probe_results` |

Alati za kartice dokumenata rade samo u povezanom otvorenom prozoru. `list_documents` vraća stabilne identifikatore i označava aktivnu karticu. `activate_document` i `close_document` odbijaju izvršenje dok se postprocesiranje izvodi ili zaustavlja. Ostali MCP alati djeluju na aktivnu karticu; agent ne dobiva obavijest kada se kartica promijeni u grafičkom sučelju. Odgođeni rad čeka dok njegova kartica ponovno ne postane aktivna.

Zajednička geometrija imenovani je popis odabira koji će operacije moći dijeliti; operacije se još ne mogu povezati s njom. `create_shared_geometry` prima `picks` (identifikatore iz `list_features` na modelima izradaka ili DXF profilima; potpuna ponavljanja se izostavljaju) i neobaveznu oznaku te geometriji daje stabilan ključ `GeometryN`. Alati za preimenovanje i brisanje primaju ključ ili oznaku. Preimenovanje zadržava ključ i odabire; brisanje ne dira nijedan model, a poništavanje vraća njezine odabire. Svaka je promjena jedan korak poništavanja, a neispravan odabir, prazna ili već zauzeta oznaka ili nepoznat naziv odbijaju se uz poruku koja imenuje sporni unos, bez ikakve promjene. `list_shared_geometries` samo čita. Zajedničke geometrije spremaju se u datoteku projekta; projekt koji sadrži ijednu ne može se otvoriti starijom verzijom programa.

`list_tips` vraća savjete iz pomoći u obliku podataka. Samo čita i ne mijenja ni dokument ni povijest poništavanja. Ista četiri savjeta nalaze se u **Help > Tips** u prozoru, a početna stranica može prikazati jedan savjet ispod uobičajenih radnji. Savjet na početnoj stranici skriven je dok traje generiranje, uvoz, rad umjetne inteligencije ili prethodni izračun pripremka. **Don't show again** čuva se u postavkama pojedinog korisnika, a **Help > Tips** ostaje dostupan i može vratiti savjet na početnoj stranici. **Show me** otvara stranicu vodiča za pojedini savjet.

`finish_setup_guide` izrađuje novo stezanje u jednom pozivu. Njegov neobavezni `builtin` ili `path` daje stezanju vlastiti stroj, a neobavezni `post` (naziv ugrađenog postprocesora iz `list_posts`) daje mu vlastiti postprocesor; ako se `post` izostavi, stezanje koristi postprocesor dokumenta. Poziv koji postavlja postprocesor najprije traži potvrdu, kao i svaka promjena postprocesora.

`list_operation_types` vraća parametre svake vrste operacije, njihove tipove i zadane vrijednosti; `list_tool_catalog` i `list_holder_library` vraćaju ugrađene alate i držače alata koje agent može dodati. `list_tool_catalog` prima filtar: `kind` (na primjer `"drill"`), raspon `min_diameter` / `max_diameter` u mm, `query` (tekst u nazivu) i `compact: true` za kratke retke. Cijeli je katalog predugačak za ograničenje duljine odgovora u ploči AI chata.

`import_model` u odgovoru vraća `source`, odnosno `path` i `sha256` datoteke s kojom je model povezan, i pri prvom uvozu i pri ažuriranju. Prihvaća SolidCraft datoteke `.sc` i `.solidcraft`. Ažuriranje uz to daje `changes`, čini operacije modela zastarjelima te ne generira putanje alata i ne pokreće postprocesiranje. `set_model_link` pripada osnovnom skupu alata koji ploča AI Chat šalje lokalnom modelu.

`turn_part` okreće dijelove stezanja onako kako to rade reci za okretanje na stranici stezanja. `deg` su tri kuta oko X, Y i Z: dijelovi se okreću **na** te kutove, računajući od položaja u kojem su modelirani, ili se, uz `by: true`, okreću **za** te kutove iz položaja u kojem su sada. `pivot` zadržava točku dijela u ishodištu WCS-a (`wcs_origin`, zadana vrijednost) ili zadržava na mjestu središte graničnog okvira dijelova (`part_centre`). `setup` imenuje stezanje; bez njega se koristi aktivno stezanje. Jedan poziv je jedan korak poništavanja. Poziv se odbija, a poruka imenuje razlog, za nepoznato stezanje, `deg` koji nije tri broja, neki drugi pivot, stezanje bez dijela i okretanje koje ništa ne mijenja.

`add_operation` i `edit_operation` prihvaćaju `rest.source` s bilo kojom od dviju riječi koje navodi `list_operation_types`, `entered_tool` ili `previous_operations`. Ključ koji grupa rest nema, kao što je `rest.previous_tool`, i dalje se odbija, a poruka ga imenuje.

Za operaciju `Drill`, `top_z` je R ravnina ciklusa bušenja (mjesto gdje brzi hod završava i počinje posmično gibanje, a ne ulaz rupe). Nova operacija `Drill` za `top_z` prema zadanim postavkama uzima 2 mm iznad vrha modela (ili 2 mm iznad vrha pripremka za `add_hole_pattern`). Ako `top_z` postavite na vrh rupe, generiranje i postprocesiranje i dalje se izvršavaju, uz napomenu `R plane on hole top:`.

Za operaciju `Contour`, `add_operation` i `edit_operation` prihvaćaju neobavezni `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, zadane vrijednosti `0.25`, `1`, `0`) i `finish_feed` (pozitivan broj u mm/min). Prosljeđivanje `"finish": {}` uključuje slijed završne obrade sa zadanim vrijednostima, `"finish": null` ga uklanja, `"finish_feed": null` briše zasebno zadani posmak pa prolazi završne obrade i ponovljeni završni prolazi preuzimaju `feed`, a izostavljanje bilo kojeg od tih ključeva zadržava njegovu trenutnu vrijednost.

`add_accessory` za meku čeljust prihvaća `preset`, jednu od devet standardnih veličina (vidi [Stezni pribor](@/guide/set-up/workholding.md)). `add_accessory` i `set_accessory` za meku čeljust prihvaćaju `bolt_centres`, `screw` i `material`; `null` briše razmak središta vijaka ili vijak. Nepoznat preset, `preset` na drugoj vrsti pribora i nepoznat materijal odbijaju se, a poruka ih imenuje.

### Referenca alata i prompt za lokalni model

`camcraft-cli mcp reference` ispisuje Markdown tablicu svih alata, s njihovim argumentima i potpunim opisom. Čita istu tablicu kao `tools/list`, pa nikada nije zastarjela. `camcraft-cli mcp prompt` ispisuje sažeti prompt za lokalni model (na primjer putem programa Ollama, LM Studio ili `llama-server`): radna pravila, a zatim po jedan redak za svaki alat. Preset Local Prompt-JSON na ploči AI Chat šalje ista pravila.

### Poravnanje i ishodišta

`align_part_cylinder` prihvaća `pick` stijenke valjka iz `list_features`. Odaberite `target: "x"`, `"y"` ili `"z"` (zadano Z). Neobavezni `flip` okreće os u suprotan smjer; `angle_deg` zakreće poravnati dio oko nje. Time se mijenja poravnanje dijela, a ne WCS.

`place_setup_origin` zadržava rotaciju WCS-a. Postavite `source` na `model_box` ili `stock_box`, uz `point: "corner"` ili `"centre"`. Upotrijebite `source: "vertex"` s `pick` vrha kako biste ga postavili na značajku. Oba alata prihvaćaju imenovano stezanje `setup`; ako se izostavi, koristi se aktivno stezanje. Svaka promjena je jedan korak poništavanja.

### Opcije postprocesora

`get_post_options {}` čita opcije dokumenta. Navedite `setup` kako biste pročitali razriješene opcije imenovanog stezanja i stanje `follows_document`. `set_post_options` koristi isti izričiti cilj: bez `setup` mijenja se dokument, čak i kada je aktivno neko drugo stezanje. Izostavljena polja zadržavaju trenutne vrijednosti.

Na primjer, `set_post_options {"setup":"Finish","per_op":true}` daje stezanju Finish vlastite opcije. `set_post_options {"setup":"Finish","follow":true}` vraća ga na praćenje dokumenta. Nemojte kombinirati `follow: true` s poljima opcija. Opcije obuhvaćaju `skip_stops`, `per_op`, `threading` (`g32` ili `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` i `explain`. Prihvaćene vrijednosti pročitajte u `tools/list`.

`detect_holes` u svojem polju `skipped` prijavljuje rupe koje ne izrađuje: pročitajte ga prije nego što pretpostavite da je svaka rupa postala operacija. Odbijena obrada provrta (Bore) ne zamjenjuje se potiho bušenjem (Drill). Uz `model` svaka rupa ima `floor`: `through`, `confirmed` ili `unresolved` (izlaz u prazan prostor, a ne dno).

### Vanjska NC simulacija

`simulate_gcode` dostupan je putem MCP-a bez grafičkog sučelja preko lokalnog stdio. Navedite pouzdanu lokalnu običnu datoteku u kodiranju UTF-8 unutar radnog direktorija poslužitelja. Provjera staze datoteke dogovorno je pravilo za pouzdane ulaze. Unos u direktoriju može se promijeniti između provjere i otvaranja. Datoteke su ograničene na 16 MiB, a parser na 100,000 (sto tisuća) pomaka. Ugrađeni ciklusi obrade broje se prema procijenjenom broju pomaka u koje se razviju, i to prije izvođenja. Proslijedite `path` i stvarni `initial_position_mm` kao `[X, Y, Z]` u radnom koordinatnom sustavu prvog gibanja. Upotrijebite `tool_map` za povezivanje broja alata iz programa s alatom u dokumentu, na primjer `{"7":"EM-0400-2FL"}`. Ostali T brojevi koriste brojeve alata iz dokumenta. Navedite `setup` za odabir imenovanog stezanja ili ga izostavite kako bi se koristilo aktivno stezanje. `dialect` ima zadanu vrijednost `rs274`. Podržane ISO G-kod dijalekte za glodanje potražite u `tools/list`. PICOMAX Klartext izvan je opsega ovog alata.

Odgovor sadrži broj odjeljaka i pomaka, uzorkovani pripremak i odstupanje kada stezanje ima ciljni model. Nalazi sadrže brojeve redaka izvornog programa kada su dostupni. Problemi i napomene koji se odnose na cijeli program opisuju provjere koje nemaju izvorni redak ili se nisu mogle obaviti. Naprave se procjenjuju prema svojim zatvorenim mrežama, kao u `verify`, pa alat može proći kroz razmak u škripcu. Naprava bez zatvorene mreže procjenjuje se prema svojem graničnom kvadru. Izvještaj ne mijenja dokument ni njegove generirane operacije.

### Skripte postprocesora

`list_posts {}` navodi ugrađene postprocesore i korisničke datoteke `.cps`. Svaki redak navodi podržane vrste strojeva, jedinice programa, nastavak datoteke i deklarirane opcije. `select_post {"post":"Haas"}` odabire postprocesor dokumenta u jednom koraku poništavanja. Navedite stazu do datoteke `.cps` za prilagođenu skriptu ili `null` za zadani postprocesor.

`preview_post` pokreće skriptu i vraća tekst NC programa bez zapisivanja datoteke. Navedite `source` ili `path` te `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Izostavite `sample` kako biste koristili operacije dokumenta i strojeve koji su im pridruženi. `machine` navedite samo uz uzorak. Pogreška u skripti vraća `ok: false` i redak pogreške, pri čemu se redci broje od jedan. `findings` daje upozorenja u obliku nalaza alata `verify`.

Kada provjera cijelog NC programa (program gate) ili upozorenje odbije `post` ili `preview_post`, odgovor zadržava svoj tekst i dodaje strukturirani sadržaj: `reason` (isti tekst) i `findings`, u obliku nalaza alata `verify`. Zapisani `post` navodi vlastita upozorenja u `findings`.

`save_post_script {"file":"my-post","source":"..."}` sprema u `CAMCRAFT_POSTS` ili u `camcraft/posts` u mapi korisničkih podataka. Navedite samo naziv datoteke. Upotrijebite `"overwrite": true` za zamjenu postojeće datoteke. Pokrenuta aplikacija traži potvrdu prije spremanja ili odabira postprocesora. Kako biste omogućili spremanje, pokrenite poslužitelj bez grafičkog sučelja (`camcraft-cli mcp`) s opcijom `--allow-post-save`.

`get_readback {}` pokreće postprocesor pridružen dokumentu bez zapisivanja datoteke. Može provjeriti jedan program iz ugrađenog postprocesora Heidenhain Klartext u podržanom koordinatnom sustavu. Savjetodavni izvještaj navodi `verdict`, `blocks_post`, `findings` i broj izostavljenih nalaza (`more`). Svaki nalaz navodi pravilo, ozbiljnost, redak programa ili `null` te poruku. Za nepodržani izlaz ocjena je `not-checked`, a izvještaj navodi razlog. Ako postprocesor odbije program, alat vraća to odbijanje. Odgovor alata `post` sadrži izvještaj `readback` za program koji je zapisao, među ostalim i kada se koristi zamjenski postprocesor.

<a id="agie-nominal-inspection"></a>

### Nazivna inspekcija Agie

Postavite predložak Classic 2S na aktivno stezanje. Smjestite DXF na vrh referentnog kvadra od 10 mm i postavite Z ishodište obratka na njegov vrh. Upotrijebite `list_features` kako biste identificirali zatvoreni lanac. Proslijedite njegov ID, naziv crteža, naziv operacije, žičani alat od 0.25 mm i središte rupe od 3 mm alatu `create_agie_inspection`. Početne koordinate su XY koordinate u globalnom sustavu, u milimetrima. Operacija nema režim obrade te se može spremiti i ponovno otvoriti.

Pozovite `export_agie_inspection` s nazivom spremljene operacije i novim direktorijem. Posljednji dio naziva direktorija daje osnovu naziva DOS datoteke velikim slovima. CLI ekvivalent je `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Obrazac za izradu u stolnoj aplikaciji nalazi se pod **Setup → Post → Agie nominal inspection**. Odaberite spremljenu operaciju kako biste upotrijebili **Export Agie inspection setup**.

Uvezite ISO geometriju i tijekom uvoza skripte držite njezin SBR uz SBL. Izradite novi komad i potvrdite da ima nula radnih koraka. Izvorni komad na upravljačkoj jedinici ima duljinu i širinu nula jer su stvarne XY mjere pripremka nepoznate. Kontura koristi radnu nultočku projekta. Stvarna Z mjera pripremka i hod bez navedenih granica stroja ostaju neprovjereni. Rad (work) odabire zadani okomiti uvodni hod upravljačke jedinice. Držanje obratka, stvarne putanje alata pri ulazu i izlazu te stvarno primijenjene postavke erodiranja ostaju neprovjereni.

Na offline Classic 2S formalna provjera posla prijavljuje nedefiniranu tehnologiju (`Technologie: te definiëren`). Provjera cijelog komada također prijavljuje da su njegove dimenzije premale (`Dimensions X, Y, Z: Waarde te laag`) jer kontrolni komad za svoju nepoznatu duljinu i širinu bilježi nulu.

### Simulacijski posao

`export_sim_job` zapisuje simulacijski posao jednog stezanja u novi ili prazan `directory` (direktorij); `setup` je potreban kada projekt ima više od jednog stezanja. To je isti izvoz kao [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), gdje su navedene datoteke i slučajevi odbijanja. Ne mijenja nijedan dokument.

### Biblioteke alata i tablice alata stroja

`import_tool_library` i `export_tool_library` prihvaćaju izvorne datoteke `.camtools`, kao i tablice alata Tormach PathPilot `.csv` te biblioteke Hurco WinMax `.TCM`. Proslijedite neobavezni `format` (`"auto"`, `"camtools"`, `"pathpilot"` ili `"hurco"`) i `units` (`"mm"` ili `"inch"`, pri čemu su za tablice upravljačke jedinice zadane jedinice dokumenta). Izvoz u Hurco `.TCM` odbija alat za čiji držač alata nije navedena duljina od mjerne linije vretena (gauge length) (nacrtani profil, uvezeno tijelo, složaj komponenti): takav alat izvezite u `.camtools`. Za preslikavanje polja i slučajeve odbijanja vidi [Alati i biblioteke alata](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Komponente i sklopovi alata

Alat s izmjenjivim pločicama može se sastaviti od komponenata: držača alata ili adaptera, tijela rezača sa sjedištima za pločice i izmjenjive rezne pločice. `list_tool_components` ispisuje ugrađene komponente, vašu biblioteku komponenata i komponente u dokumentu. Uz `compatible_with` zadržava samo komponente koje odgovaraju zadanoj, na primjer tijela rezača koja primaju određenu pločicu. `set_tool_assembly` slaže komponente iz dokumenta na alat, a promjer alata, kutni radijus i tijelo držača alata proizlaze iz tog sklopa. `get_tool_assembly` očitava sklop. `upsert_tool_component` uređuje dijeljenu komponentu i svaki alat sastavljen od nje mijenja se u istom koraku poništavanja. `set_tool_component_mesh` daje komponenti njezino tijelo iz STEP, STL ili OBJ datoteke, smješteno prema njezinu montažnom koordinatnom sustavu, na isti način kao tijelo vretena ili tokarilice. `edit_user_holder` uređuje držač alata prema njegovu obliku (konus, način stezanja, provrt, mjerna duljina, nos i najveći promjer), kao i obrazac držača alata, u jednom koraku poništavanja. `sync_tool_component` preuzima u dokument kopiju komponente iz biblioteke. `save_library_component` i `delete_library_component` mijenjaju datoteku vaše biblioteke komponenata. To su izmjene datoteke i ne mogu se poništiti. Ugrađene komponente mogu se samo čitati.

### Generiranje u pozadini i otkazivanje

U načinu rada **Headless** (`camcraft-cli mcp`) `generate` se izvodi u pozadinskoj radnoj niti (jedna po jedna operacija redoslijedom u programu za neimenovani `generate {}`, uz preskakanje operacija koje su već ažurne ili su uklonjene prije nego što su došle na red). Priključeni način rada (`--connect`) ostaje sinkron.

Odbijena operacija ne zaustavlja neimenovani `generate`: svaka sljedeća operacija i dalje se generira, a svako je generiranje stvaran korak koji se može poništiti, kao u aplikaciji. Poziv zatim odgovara pogreškom koja imenuje svaku odbijenu operaciju, po jedan redak za svaku redoslijedom u programu, i posljednjim retkom `generated: A, B` s operacijama koje je generirao. Imenovani `generate` ponovno generira operacije koje navodi, bez obzira na njihovo stanje. `cam.generate()` u skripti radi na isti način. Za ponovnu izradu svih operacija, ažurnih ili ne, pogledajte [Regeneriranje svega](@/guide/automate/mcp-regenerate-all.md).

Dok se izvodi radna nit za `generate` u načinu rada bez sučelja:

- Ostali pozivi odgovaraju odmah u niti sesije, pa JSON-RPC odgovori mogu stići izvan redoslijeda zahtjeva (uparuju se prema `id`).
- `get_job` odmah čita aktivni dokument i javlja trenutačni status operacije (`"never"` ili `"stale"`) sve dok radna nit ne završi i ne upiše putanju alata (`"ok"`).
- `save_project` odgovara odmah i zapisuje dokument u njegovu trenutačnom stanju, bez još neupisane putanje alata (i dalje vrijede uobičajena pravila za datoteke samo za čitanje i za `overwrite` zastarjele datoteke).
- Drugi `generate` odbija se dok je radna nit aktivna, uključujući vrijeme dok se otkazana radna nit još zaustavlja (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` i `new_document` odbijaju se dok se radna nit izvodi (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Uređivanje ili poništavanje ciljne operacije dok se njezina radna nit izvodi je dopušteno, ali kada radna nit završi, CamCraft provjerava odgovaraju li operacija i putanja alata u predmemoriji još uvijek onome što je pripremljeno; ako su se promijenile, rezultat se odbacuje, a `generate` odgovara pogreškom (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Brisanje ciljne operacije dok se njezina radna nit izvodi (`delete_operation`, `undo` njezina dodavanja ili preimenovanje) zaustavlja generiranje. Prvo odgovara poziv koji ju je uklonio. Zatim `generate` odmah odgovara pogreškom (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), s retkom `not generated: A, B` za operacije iz reda čekanja koje ostavlja negeneriranima. Radna nit otkazuje se kako je opisano u nastavku i oslobađa svoje mjesto kada dođe do svoje sljedeće točke otkazivanja.
- Slanje JSON-RPC obavijesti `notifications/cancelled` s `{ "requestId": <id> }` otkazuje odgovarajući `generate` u načinu rada bez sučelja: preostale operacije u redu čekanja uklanjaju se, ne šalje se nikakav odgovor na obavijest ni na otkazani id zahtjeva, a svaki rezultat koji je još u izradi odbacuje se bez diranja dokumenta ili povijesti poništavanja. Podržani generatori kooperativno provjeravaju otkazivanje kako bi se ranije zaustavili i oslobodili mjesto radne niti: stupnjevi obrade džepa 3D Pocket i konturni prstenovi na konstantnoj visini Z (waterline) na svakoj razini Z, rasterska skupina (Parallel, Scallop, Blend i Swarf) na sljedećoj liniji, Morph prijelaz na sljedećoj razini, prolazi Pencil i Corner na sljedećem bridu ili nizu, provjera drške i držača alata u verifikatoru na svakoj visini rezanja te na granicama na početku i nakon obrade ostatka (post-rest) u poslu generiranja. Otkazani generator ne vraća nikakvu putanju alata. Ostali prolazi dovršavaju svoj trenutačni korak prije oslobađanja mjesta, pa se drugi `generate` neko vrijeme može odbijati. Na kraju datoteke (EOF) na standardnom ulazu poslužitelj prije izlaska čeka da aktivna radna nit koja nije otkazana završi i zapiše svoj odgovor.

### Gniježđenje na pločama

`nest_sheet` raspoređuje 2D dijelove na pravokutne ploče i odgovara rasporedom kao prijedlogom bez spremljenog stanja: položajima po ploči, brojevima i iskorištenošću te neraspoređenim dijelovima s razlogom koji navodi algoritam za raspoređivanje. Svaki položaj navodi `tx`, `ty`, `angle_deg` i `mirrored`. Primijenite ih ovim redoslijedom: zrcalite X (`x` u `-x`) kada je postavljeno `mirrored`, zatim zakrenite suprotno od smjera kazaljke na satu oko ishodišta koordinata dijela za `angle_deg`, a zatim pomaknite za `tx` i `ty`. Za zrcaljeni dio na 90 ili 270 stupnjeva drukčiji redoslijed daje drukčiji položaj.

## Primjer sesije

Svaki je poziv `tools/call`; odgovori u nastavku su skraćeni.

1. `import_model { "path": "bracket.step" }` - model se dodaje u dokument.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - pripremak za aktivno stezanje. Kvadar ili valjak zadržava mjesto pripremka u obliku kvadra ili valjka iz tog stezanja (na primjer nakon `fit_stock`); navedite `origin` ([x, y, z], mm) kako biste ga postavili. Stezanje koje još nema pripremak ili ima pripremak iz modela počinje u ishodištu. Pripremak iz modela nalazi se na svom modelu i odbija `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - alat se dodaje u dokument.
4. `list_operation_types {}`, zatim `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - operacija popunjena zadanim vrijednostima te vrste. Još nije generirana.
5. `generate {}` - putanje alata za svaku operaciju koja nije ažurna.
6. `verify {}` - nalazi po operaciji i uvjet za postprocesiranje na razini programa; `"ok"` je istinit samo kada bi se postprocesirani program zapisao.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - nazivi zapisanih datoteka ili razlozi odbijanja.
8. `undo {}` - poništava posljednju promjenu ako rezultat nije ono što ste htjeli.

## Ploča AI Chat

Prozor ima usidrivo okno za razgovor s AI modelom bez napuštanja aplikacije. Otvorite ga iz **View > Panels > AI Chat**; otvara se pokraj okna Properties. Poziva iste MCP alate kao i vanjski agent, pa je svaka izmjena naredba koja se može poništiti, uz iste provjere.

Što okno nudi:

- **Provider** i **Model**. Pružatelji usluge su Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON i Local Q&A (Read-Only). **Choose model** ispisuje modele pružatelja. Retci ispod toga navode gdje se pružatelj izvodi i što model može.
- **Offline only** odbija svaku unaprijed postavljenu konfiguraciju u oblaku prije nego što se išta pošalje.
- **Attach selection** šalje vaš trenutačni odabir zajedno s upitom. Isključeno je dok ga ne označite. **Attach screenshot** je onemogućen: okno javlja da snimanje zaslona prikaza nije dostupno.
- Okvir **Prompt** s gumbima **Send** i **Cancel**. Svaki alat koji model pozove prikazuje se kao kartica sa svojim statusom.
- Model s alatima većinu njih pokreće izravno, ali prvo traži potvrdu za alat koji postprocesira, nešto briše (svaki `delete_` alat), zamjenjuje dokument, čita ili zapisuje datoteku (svaki poziv s `path` ili `output`) ili mijenja stroj, postprocesor, nagibni okretni stol, posao s pločom, način rada s izratkom u vretenu ili nazivne vrijednosti steznog pribora. Primjeri: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** i **load_machine**. Lokalni model bez alata i **Local Prompt-JSON** traže potvrdu prije svakog alata koji mijenja dokument. **Local Q&A (Read-Only)** ne pokreće nikakve alate i prikazuje natpisnu traku. Upit prikazuje **Confirmation required**, alat i njegove argumente, uz **Allow** i **Deny**. Deny javlja modelu da je korisnik odbio.
- **Undo Turn** jednim klikom poništava sve promjene jednog kruga razgovora. Onemogućen je i odbija poništavanje čim nakon toga ručno napravite neku izmjenu.

Izvorno desktop okno povezuje se s pružateljima usluga u oblaku i s lokalnom Ollamom. Ključevi se uzimaju najprije iz varijabli okruženja ili iz spremišta ključeva operacijskog sustava putem **Set API key...** na ploči. Sve lokalne unaprijed postavljene konfiguracije na ploči koriste Ollamu, a ploča nema polje za adresu krajnje točke. Pogledajte [Korištenje AI-ja s programom CamCraft](@/guide/automate/ai.md) za postavljanje pružatelja usluge, vanjske klijente, trenutačne granice i četiri razrađena CAM zadatka.

## Poništavanje i ponavljanje

Svaki alat koji nešto mijenja čini jedan korak poništavanja, a `undo` / `redo` kreću se po istoj povijesti kao Ctrl+Z / Ctrl+Y. U priključenom načinu rada to je povijest otvorenog prozora, pa korak agenta možete poništiti ručno, a agent može poništiti vaš.

## Odbijanja

Alat koji ne može učiniti ono što se od njega traži odgovara pogreškom koja navodi alat i razlog, na primjer `edit_operation: ...`, a dokument ostaje nepromijenjen. Argument koji alat ne poznaje odbija se, a ne zanemaruje, pa se tipfeler nikada ne očituje kao "done". Vrijede isti razlozi koje navodi prozor: pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md). Neočekivana interna pogreška hvata se i prijavljuje kao odbijanje; ona ne prekida sesiju.

`save_project` preko posljednje otvorene ili spremljene datoteke odbija se ako se ta datoteka na disku promijenila nakon što ju je sesija otvorila ili spremila. Na primjer, zapisao ju je drugi prozor programa CamCraft, `git pull` ili kolega u dijeljenoj mapi. Pogreška imenuje datoteku. Spremite na drugu putanju ili ponovno pozovite alat s `overwrite: true` kako biste zamijenili datoteku. U prozoru naredba Save za isti slučaj prikazuje upit.

Neke izmjene ne budu odbijene, nego uspiju uz polje `warning` na najvišoj razini. Kod džepa **2D Pocket** naredbe `add_operation`, `edit_operation`, `set_tool` i `set_operation_area` uključuju `"warning"` kada alat nema nijedan položaj unutar točnog područja koje će `generate` rezati (nakon oduzimanja polumjera alata i `stock_to_leave`), uz upozorenje da će ga `generate` odbiti jer je uže od alata. Nasuprot tome, `edit_operation` operacije **Slot** koji mijenja `width`, `stock_to_leave` ili `floor_radius` tako da je alat širi od `width - 2 * stock_to_leave` odmah se odbija i ostavlja dokument nepromijenjenim.

## Sigurnost

Za agenta vrijede ista pravila kao i za vas. `verify` javlja što bi spriječilo postprocesiranje, a `post` odbija i navodi razloge kada je neka operacija zastarjela, kada su vlastite provjere neke operacije pronašle nešto nesigurno, kada simulacija pronađe neželjeno zarezivanje alata u dio ili kada je prekoračena neka granica stroja. Agent ni na koji način ne može preskočiti te provjere. Postprocesirani program i dalje se provjerava na uobičajen način: pregledajte ga u pregledniku G-koda i isprobajte ga na stroju (probni rad u zraku, izvođenje blok po blok, smanjen override posmaka) prije rezanja materijala. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Prva provjera

Najprije u klijentu provjerite status poslužitelja CamCraft i popis alata. Za ispis alata (`tools/list`) nije potreban zahtjev modelu ni plaćeni poziv pružatelju usluge. Ako upotrijebite upit za agenta, njegov pružatelj usluge može naplatiti taj razgovor:

> Koristi samo CamCraft poslužitelj. Ispiši njegove alate, zatim pozovi `list_operation_types` s `{}`. Navedi dostupne vrste operacija. Nemoj ništa uvoziti, uređivati, generirati, spremati ni postprocesirati.

Uspjeh znači da postoje neprazan popis alata i rezultat s vrstama operacija, parametrima i zadanim vrijednostima, a ne samo da model kaže da se povezao. U priključenom načinu rada pozovite i `get_job` te usporedite njegovo stezanje s otvorenim prozorom. Taj poziv samo čita podatke. U načinu rada bez sučelja (headless) prazan neovisan posao je uobičajen. Nijedna od tih provjera ne dokazuje da je program obrade siguran. Ako provjera ne uspije, pročitajte [Dijagnostiku veze](#connection-diagnostics) prije nego što zatražite bilo kakvu izmjenu.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
