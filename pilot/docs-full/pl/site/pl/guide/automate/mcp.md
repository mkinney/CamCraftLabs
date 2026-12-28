+++
title = "Agenci AI (MCP)"
description = "Pozwól agentowi AI sterować CamCraft: konfiguracja, tryby pracy, narzędzia, cofanie i bezpieczeństwo."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

CamCraft zawiera serwer [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Połączony z nim agent AI może przygotować zadanie tak samo, jak zrobisz to w oknie: zaimportować model, ustawić półfabrykat, dodać narzędzia i operacje, wygenerować ścieżki narzędzia, zweryfikować je, wygenerować postprocesorem program NC i cofnąć to, co zrobił. Każda zmiana wprowadzana przez agenta wykonuje to samo cofalne polecenie, którego używa okno, więc kontrole i historia cofania działają identycznie.

## Uruchamianie serwera

Serwer jest częścią narzędzia wiersza poleceń:

```
camcraft-cli mcp
```

Komunikuje się w protokole JSON-RPC 2.0 przez standardowe wejście i wyjście, po jednym komunikacie w wierszu (transport stdio MCP), więc na stdout nigdy nie jest wypisywane nic innego. Zwykle nie uruchamiasz go ręcznie: klient MCP uruchamia go jako proces potomny i się z nim komunikuje.

### Tryby pracy

| Tryb | Uruchomienie | Czym steruje agent |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Jeden dokument przechowywany w pamięci przez serwer. Bez okna. |
| **Podłączony do otwartej aplikacji** | Uruchom aplikację z `camcraft-ui --mcp-port <port>` (lub ustaw `CAMCRAFT_MCP_PORT`), a następnie klient uruchamia `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokument w otwartym oknie, na żywo: obserwujesz pracę agenta, a jego kroki trafiają do historii cofania okna. |

Tryb podłączony jest wyłączony, dopóki go nie zażądasz. Aplikacja nasłuchuje tylko na adresie pętli zwrotnej (127.0.0.1), obsługuje jednego klienta naraz i domyślnie rozłącza klienta, który przez 300 sekund nie prześle pełnego wiersza. Aktywna sesja `--mcp-port` ustępuje też po 30 minutach (lub po czasie `--mcp-idle-timeout`, gdy jest on dłuższy), jeśli inny klient czeka na połączenie. Klient w kolejce, który wysłał wiadomość przed czystym zamknięciem połączenia, nadal liczy się jako oczekujący, ponieważ TCP nie potrafi odróżnić czystego zamknięcia od zamknięcia tylko strony wysyłającej (write-side half-close), która czeka na odpowiedź. Port `0` wybiera wolny port.

Ustaw `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800`, aby wydłużyć dopuszczalny czas bezczynności. `CAMCRAFT_MCP_IDLE_TIMEOUT` przekazuje tę samą wartość; opcja ma pierwszeństwo. Podaj nieujemną, całkowitą liczbę sekund mieszczącą się w 64-bitowej liczbie całkowitej bez znaku. `0` wyłącza wygasanie z powodu bezczynności, także po uwierzytelnieniu na łączu UI, oraz wyłącza ustępowanie sesji po 30 minutach. Pusta zmienna środowiskowa oznacza użycie wartości domyślnej. Nieprawidłowa wartość zatrzymuje uruchamianie z błędem, który ją wskazuje. Łącze UI nadal wymaga poprawnego komunikatu hello w ciągu pięciu sekund. Limity wierszy, wyłączność jednego klienta i zamykanie pozostają bez zmian. Ustaw tę opcję w aplikacji, a nie w mostku stdio. Mostek nie łączy się ponownie automatycznie, gdy aplikacja zamknie połączenie.

<a id="setting-up-an-mcp-client"></a>

### Konfigurowanie klienta MCP

Użyj w swoim kliencie serwera **lokalnego stdio**. Klient uruchamia `camcraft-cli`; nie wpisuj adresu TCP aplikacji jako adresu URL HTTP ani SSE. Tryb podłączony nadal używa CLI jako mostka stdio.

Te instrukcje sprawdzono ze źródłami CamCraft po wersji v0.26.0 oraz z podlinkowaną dokumentacją klientów. Menu klientów mogą się zmienić.

#### Znajdowanie zainstalowanego pliku wykonywalnego

Używaj pełnej ścieżki, a nie samej nazwy polecenia, która zależy od zmiennej PATH klienta. Zachowaj kompletną instalację, łącznie z jej zasobami.

| System operacyjny i instalacja | Ścieżka CLI | Ścieżka aplikacji dla trybu podłączonego |
|---|---|---|
| macOS, aplikacja przeniesiona do `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Instalator Windows, domyślny folder dla bieżącego użytkownika | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Przenośne archiwum zip dla Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB lub RPM | `/usr/lib/camcraft/camcraft-cli` (dostępny także przez skrypt opakowujący `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (dostępny także przez skrypt opakowujący `/usr/bin/camcraft`) |
| Archiwum tar dla systemu Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

W systemie macOS inne położenie aplikacji zmienia początek ścieżki. Instalator Windows domyślnie instaluje program dla bieżącego użytkownika. Jego tryb **all users** proponuje zamiast tego `%ProgramFiles%\camcraft`. Każdy z tych folderów można zmienić. Użyj rzeczywistego folderu z elementu docelowego skrótu. Rozwiń `%LOCALAPPDATA%` lub `%ProgramFiles%` do pełnej ścieżki przed umieszczeniem jej we wpisie klienta; te skróty w tabeli nie są przenośnymi zmiennymi klienta. Przenośne archiwum można rozpakować w dowolnym miejscu. W przypadku AppImage, Flatpak lub Snap użyj mechanizmu uruchamiania danego pakietu; nie zakładaj, że jego wewnętrzny plik wykonywalny ma taką ścieżkę jak w archiwum tar.

Foldery w systemach Windows i Linux muszą zawierać `assets/posts` i `assets/machines` obok pliku wykonywalnego. Pakiet macOS przechowuje je w `Contents/Resources/assets`. Dowiązania symboliczne do zainstalowanego pliku wykonywalnego są obsługiwane od wersji v0.25.0. Sama **kopia** pliku binarnego nie jest instalacją: nie może on znaleźć tych zasobów. Nie przenoś go poza jego folder.

W poniższych przykładach użyto ścieżki dla macOS. Przed użyciem zastąp ją ścieżką swojej instalacji. W JSON zastosuj znaki ucieczki dla ukośników odwrotnych systemu Windows, na przykład `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. W TOML łańcuch dosłowny, taki jak `'C:\CAM Tools\CamCraft\camcraft-cli.exe'`, nie wymaga podwajania ukośników odwrotnych. Nie umieszczaj cudzysłowów powłoki wewnątrz wartości polecenia w JSON ani TOML.

#### Wybór trybu headless lub podłączonego

| Klient | Konfiguracja trybu headless | Konfiguracja trybu podłączonego |
|---|---|---|
| Claude Code | `claude mcp add` z ostatnim argumentem `mcp`, pokazane poniżej | To samo polecenie z `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | Ten sam wpis z `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | Ta sama tabela z `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | Ten sam wpis z `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

W trybie **podłączonym** najpierw uruchom zainstalowaną aplikację. W Terminalu systemu macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

W systemie Linux w ten sam sposób ujmij w cudzysłów pełną ścieżkę zainstalowanej aplikacji. W Windows PowerShell użyj operatora wywołania i swojej rzeczywistej ścieżki, na przykład:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Pozostaw tę aplikację otwartą. Użyj tego samego portu w konfiguracji klienta. Odłącz pozostałe podłączone klienty: aplikacja obsługuje tylko jeden naraz. W przypadku portu `0` odczytaj wybrany port z dziennika aplikacji i wstaw go poniżej zamiast `7777`. Tryb headless nie wymaga aplikacji i nie współdzieli dokumentu ani historii cofania otwartego okna. Każdy proces headless przechowuje własny dokument w pamięci. Zapisz projekt jawnie, jeśli chcesz zachować późniejsze zmiany po zakończeniu procesu.

#### Claude Code

Uruchom w powłoce **jedno** z tych poleceń. Opcje przed `--` należą do Claude Code; polecenie i argumenty po nim należą do CamCraft. Zakres użytkownika zapisuje wpis w `~/.claude.json`, dla wszystkich projektów.

Tryb headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Tryb podłączony:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

W systemie Windows użyj tego samego polecenia ze ścieżką pliku wykonywalnego Windows ujętą w cudzysłów. Nie poprzedzaj tej ścieżki znakiem `&`: uruchamia ją Claude Code, a nie PowerShell. Aby zmienić tryb, usuń stary wpis poleceniem `claude mcp remove --scope user camcraft`, a następnie dodaj drugi wariant. Rozpocznij nową sesję Claude Code. Użyj `claude mcp get camcraft` lub `/mcp`, aby sprawdzić stan połączenia i uprawnienia narzędzi. Zobacz [dokumentację MCP dla Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Otwórz **Settings > Developer > Edit Config**. Scal wpis `camcraft` z istniejącym obiektem `mcpServers`; zachowaj pozostałe serwery.

| System operacyjny | Plik konfiguracyjny |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Tryb headless:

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

Tryb podłączony, po uruchomieniu nasłuchiwania w aplikacji:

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

Zapisz, całkowicie zamknij Claude Desktop, a następnie otwórz go ponownie. Sprawdź w **Connectors**, czy są tam narzędzia CamCraft. Sam CamCraft nie wymaga nakładki Node.js ani `npx`. Zobacz oficjalny [przewodnik konfiguracji serwerów lokalnych](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Scal **jedną** tabelę z plikiem `~/.codex/config.toml` (lub z konfiguracją w swoim niestandardowym `CODEX_HOME`). Nie deklaruj tej samej tabeli dwa razy. Ten wpis może się też znajdować w pliku `.codex/config.toml` zaufanego projektu.

Tryb headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Tryb podłączony:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Rozpocznij nową sesję Codex. `codex mcp list` pokazuje zarejestrowane serwery; użyj `/mcp` w kliencie terminalowym, aby sprawdzić dostępne narzędzia. Zobacz [dokumentację MCP dla Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Użyj pliku `.cursor/mcp.json` w projekcie lub `~/.cursor/mcp.json` dla wszystkich projektów na tym komputerze. Scal serwer z istniejącym obiektem. Są to lokalne ustawienia edytora/CLI, a nie konfiguracja hostowanego agenta Cloud Agent.

Tryb headless:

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

Tryb podłączony:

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

Zapisz plik. Sprawdź serwer w ustawieniach MCP programu Cursor, włącz go i w razie potrzeby połącz ponownie. Podczas pierwszego sprawdzenia pozostaw włączone zatwierdzanie użycia narzędzi. Zobacz [dokumentację MCP dla Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnostyka połączenia

| Objaw | Sprawdzenie i działanie |
|---|---|
| Nie znaleziono pliku wykonywalnego, pojawia się `ENOENT` lub proces się nie uruchamia | Sprawdź pełną ścieżkę z poziomu środowiska klienta. Spacje muszą pozostać wewnątrz jednego ciągu polecenia. W systemie Windows użyj `camcraft-cli.exe`. Zmienna PATH terminala może się różnić od PATH klienta desktopowego. |
| `no posts folder found` lub `no machines folder found` | Przywróć kompletny pakiet. Użyj zainstalowanego pliku wykonywalnego z tego pakietu lub dowiązania symbolicznego, a nie skopiowanego pliku binarnego. Samo poprawne wyświetlenie listy narzędzi nie dowodzi, że zasoby postprocesorów są obecne. |
| `camcraft-cli: mcp --connect ...` zgłasza odmowę połączenia | Najpierw uruchom aplikację z opcją `--mcp-port 7777`. Port musi się zgadzać. Nie konfiguruj HTTP/SSE. |
| Podłączony klient czeka lub się rozłącza | Odłącz drugiego klienta. Połącz ponownie po upływie pięciominutowego limitu bezczynności. Sprawdź dziennik aplikacji i dziennik MCP klienta. |
| Brak narzędzi po edycji konfiguracji | Sprawdź składnię JSON/TOML, uruchom ponownie lub ponownie połącz klienta i sprawdź w nim stan serwera oraz uprawnienia. |
| Narzędzie odrzuca ścieżkę pliku | Przeczytaj podany w komunikacie powód. Użyj ścieżki bezwzględnej na komputerze, na którym działa serwer. Sprawdź prawa dostępu i ograniczenia narzędzia. Działające w aplikacji na żywo `open_project` i `new_document` odmawiają zastąpienia otwartego dokumentu; użyj w aplikacji File > Open lub File > New. Nie osłabiaj odmowy po to, aby test zakończył się powodzeniem. |

## Co potrafi agent

Typowa kolejność to `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Mówi o tym odpowiedź serwera na pierwszą wiadomość klienta, a `get_job` w dowolnej chwili zwraca cały dokument. Aktualna i wiążąca lista narzędzi to ta, którą zwraca wywołanie `tools/list` klienta; poniższe grupy to narzędzia z bieżącej gałęzi `main`.

| Obszar | Narzędzia |
|---|---|
| Dokument i historia | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Pomoc | `list_tips` |
| Modele, grupy modeli i geometrie współdzielone | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Profile DXF i SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Tekst do grawerowania | `insert_text` |
| Szybkie operacje (kształty z wymiarów) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Tekst czcionką konturową (kształty zamknięte) | `insert_outline_text` |
| Zamocowania i przesunięcia punktu zerowego | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Uchwyty obróbkowe i mocowanie przedmiotu | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Narzędzia i oprawki | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiały i dane skrawania | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Karta ustawcza | `export_setup_sheet_pdf` |
| Zadanie symulacji | `export_sim_job` |
| Korpusy i numery narzędzi | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Części składowe i złożenia narzędzi | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operacje | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Foldery wzorów | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Wzory otworów z liczb (bez modelu) | `add_hole_pattern` |
| Rozkrój na arkuszu (układ bezstanowy) | `nest_sheet` |
| Dodanie jednego wskazanego otworu do listy otworów lub usunięcie go z niej | `add_picked_hole`, `remove_picked_hole` |
| Płaszczyzna pochylona (3+2) operacji płaskiej z jednej wskazanej płaskiej ściany | `set_tilt_from_face` |
| Wskazywanie geometrii | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generowanie, weryfikacja, postprocesor | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Kontrola nominalna Agie | `create_agie_inspection`, `export_agie_inspection` |
| Import pomiarów z sondy impulsowej | `import_probe_results` |

Narzędzia do obsługi kart dokumentów działają tylko w podłączonym, działającym oknie aplikacji. `list_documents` zwraca stałe identyfikatory i wskazuje aktywną kartę. `activate_document` i `close_document` odmawiają działania, gdy postprocesor pracuje lub się zatrzymuje. Pozostałe narzędzia MCP działają na aktywnej karcie; agent nie jest informowany o przełączaniu kart w GUI. Odłożona praca czeka, aż jej karta znów stanie się aktywna.

Geometria współdzielona to nazwana lista wskazań, którą operacje będą mogły współdzielić; na razie operacje nie mogą się z nią łączyć. `create_shared_geometry` przyjmuje `picks` (identyfikatory z `list_features` na modelach części lub profilach DXF; dokładne powtórzenia są pomijane) i opcjonalną etykietę oraz nadaje geometrii stały klucz `GeometryN`. Narzędzia do zmiany nazwy i usuwania przyjmują klucz lub etykietę. Zmiana nazwy zachowuje klucz i wskazania; usunięcie nie narusza żadnego modelu, a cofnięcie przywraca wskazania. Każda zmiana to jeden krok cofania, a błędne wskazanie, pusta lub zajęta etykieta albo nieznana nazwa są odrzucane z komunikatem wymieniającym błędny element po nazwie, bez żadnych zmian. `list_shared_geometries` służy tylko do odczytu. Geometrie współdzielone są zapisywane w pliku projektu; projektu, który zawiera choć jedną, nie można otworzyć w starszej wersji programu.

`list_tips` zwraca wskazówki z pomocy jako dane. Działa tylko do odczytu i nie zmienia ani dokumentu, ani historii cofania. Te same cztery wskazówki są w oknie w **Help > Tips**, a strona startowa może pokazywać jedną wskazówkę pod zwykłymi działaniami. Wskazówka na stronie startowej jest ukryta, gdy trwa generowanie, import, praca AI lub wstępne obliczanie półfabrykatu. Ustawienie **Don't show again** jest przechowywane w preferencjach użytkownika, a **Help > Tips** pozostaje dostępne i pozwala przywrócić wskazówkę na stronie startowej. **Show me** otwiera stronę przewodnika dotyczącą wskazówki.

`finish_setup_guide` tworzy nowe zamocowanie jednym wywołaniem. Opcjonalny parametr `builtin` lub `path` przypisuje zamocowaniu własną maszynę, a opcjonalny `post` (nazwa wbudowanego postprocesora z `list_posts`) przypisuje mu własny postprocesor; pominięty `post` oznacza postprocesor dokumentu. Wywołanie, które ustawia postprocesor, najpierw prosi o potwierdzenie, tak jak każda zmiana postprocesora.

`list_operation_types` zwraca parametry każdego rodzaju operacji, ich typy i wartości domyślne; `list_tool_catalog` i `list_holder_library` zwracają wbudowane narzędzia i oprawki, które agent może dodać. `list_tool_catalog` przyjmuje filtr: `kind` (na przykład `"drill"`), zakres `min_diameter` / `max_diameter` w mm, `query` (tekst w nazwie) oraz `compact: true` dla krótkich wierszy. Cały katalog jest za długi dla limitu odpowiedzi panelu czatu AI.

`import_model` zwraca w odpowiedzi `source`, `path` i `sha256` pliku, z którym powiązany jest model, zarówno przy pierwszym imporcie, jak i przy aktualizacji. Przyjmuje pliki SolidCraft `.sc` i `.solidcraft`. Aktualizacja podaje też `changes`, oznacza operacje modelu jako nieaktualne i niczego nie generuje ani nie uruchamia postprocesora. `set_model_link` należy do podstawowego zestawu narzędzi, który panel AI Chat wysyła do modelu lokalnego.

`turn_part` obraca części zamocowania tak, jak robią to wiersze obrotu na stronie Setups. `deg` to trzy kąty wokół X, Y i Z: części obracają się **do** tych kątów, liczonych od położenia z modelu, lub, przy `by: true`, **o** te kąty od obecnego położenia. `pivot` albo utrzymuje punkt części leżący w początku układu współrzędnych obrabianego przedmiotu (`wcs_origin`, domyślnie), albo utrzymuje w miejscu środek obwiedni części (`part_centre`). `setup` wskazuje zamocowanie po nazwie; bez niego używane jest aktywne zamocowanie. Jedno wywołanie to jeden krok cofania. Wywołanie jest odrzucane z komunikatem wymieniającym przyczynę po nazwie w przypadku nieznanego zamocowania, parametru `deg`, który nie składa się z trzech liczb, innej wartości punktu obrotu, zamocowania bez części oraz obrotu, który niczego nie zmienia.

`add_operation` i `edit_operation` przyjmują `rest.source` z jednym z dwóch słów, które wymienia `list_operation_types`: `entered_tool` lub `previous_operations`. Klucz, którego grupa rest nie ma, na przykład `rest.previous_tool`, nadal jest odrzucany z komunikatem wymieniającym go po nazwie.

W operacji `Drill` parametr `top_z` to płaszczyzna R cykli wiercenia (miejsce, w którym kończy się szybki ruch i zaczyna ruch z posuwem, a nie wlot otworu). Nowa operacja `Drill` przyjmuje domyślnie `top_z` równe 2 mm nad górą modelu (lub 2 mm nad górą półfabrykatu dla `add_hole_pattern`). Po ustawieniu `top_z` na górze otworu program nadal się generuje i przechodzi przez postprocesor, z uwagą `R plane on hole top:`.

W operacji `Contour` polecenia `add_operation` i `edit_operation` przyjmują opcjonalne `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, wartości domyślne `0.25`, `1`, `0`) oraz `finish_feed` (dodatnia wartość w mm/min). Przekazanie `"finish": {}` włącza sekwencję obróbki wykańczającej z wartościami domyślnymi, `"finish": null` ją usuwa, `"finish_feed": null` kasuje osobne ustawienie posuwu, dzięki czemu przejścia wykańczające i wygładzające (spring) przejmują `feed`, a pominięcie któregokolwiek z tych kluczy zachowuje jego bieżącą wartość.

`add_accessory` przyjmuje `preset` dla szczęki miękkiej, czyli jeden z dziewięciu standardowych rozmiarów (zobacz [Mocowanie przedmiotu](@/guide/set-up/workholding.md)). `add_accessory` i `set_accessory` przyjmują dla szczęki miękkiej `bolt_centres`, `screw` i `material`; `null` usuwa rozstaw śrub lub śrubę. Nieznane ustawienie wstępne, `preset` przy innym rodzaju akcesorium oraz nieznany materiał są odrzucane z komunikatem wymieniającym je po nazwie.

### Opis narzędzi i prompt dla modelu lokalnego

`camcraft-cli mcp reference` wypisuje tabelę Markdown ze wszystkimi narzędziami, ich argumentami i pełnymi opisami. Odczytuje tę samą tabelę co `tools/list`, więc nigdy nie jest nieaktualna. `camcraft-cli mcp prompt` wypisuje zwięzły prompt dla modelu lokalnego (na przykład uruchamianego przez Ollama, LM Studio lub `llama-server`): zasady pracy, a potem po jednym wierszu na każde narzędzie. Ustawienie Local Prompt-JSON w panelu AI Chat wysyła te same zasady.

### Wyrównanie i punkty początkowe

`align_part_cylinder` przyjmuje wskazanie `pick` ścianki walcowej pochodzące z `list_features`. Wybierz `target: "x"`, `"y"` lub `"z"` (domyślnie Z). Opcjonalny argument `flip` odwraca oś; `angle_deg` obraca wyrównaną część wokół niej. Zmienia to wyrównanie części, a nie układ współrzędnych obrabianego przedmiotu.

`place_setup_origin` zachowuje obrót układu współrzędnych obrabianego przedmiotu. Ustaw `source` na `model_box` lub `stock_box`, z `point: "corner"` lub `"centre"`. Użyj `source: "vertex"` ze wskazaniem `pick` wierzchołka, aby umieścić początek na elemencie geometrii. Oba narzędzia przyjmują zamocowanie wskazane nazwą w `setup`; jeśli je pominąć, używane jest aktywne zamocowanie. Każda zmiana to jeden krok cofania.

### Opcje postprocesora

`get_post_options {}` odczytuje opcje dokumentu. Podaj `setup`, aby odczytać wynikowe opcje zamocowania wskazanego nazwą oraz stan `follows_document`. `set_post_options` wskazuje cel w ten sam jawny sposób: bez `setup` zmienia dokument, nawet gdy aktywne jest inne zamocowanie. Pominięte pola zachowują bieżące wartości.

Na przykład `set_post_options {"setup":"Finish","per_op":true}` nadaje zamocowaniu Finish własne opcje. `set_post_options {"setup":"Finish","follow":true}` przywraca mu przejmowanie opcji z dokumentu. Nie łącz `follow: true` z polami opcji. Dostępne opcje to między innymi `skip_stops`, `per_op`, `threading` (`g32` lub `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` i `explain`. Dopuszczalne wartości odczytasz z `tools/list`.

`detect_holes` zgłasza w polu `skipped` otwory, których nie tworzy: przeczytaj je, zanim założysz, że z każdego otworu powstała operacja. Odrzucona operacja wytaczania Bore nie jest po cichu zastępowana operacją Drill. Z `model` każdy otwór ma pole `floor` (dno): `through`, `confirmed` lub `unresolved` (wyjście w pustą przestrzeń, a nie dno).

### Symulacja zewnętrznego kodu NC

`simulate_gcode` jest dostępne przez MCP w trybie headless za pośrednictwem lokalnego stdio. Podaj zaufany, lokalny, zwykły plik UTF-8 znajdujący się w katalogu roboczym serwera lub poniżej niego. Sprawdzanie ścieżki to konwencja przeznaczona dla zaufanych danych wejściowych. Wpis w katalogu może się zmienić między sprawdzeniem a otwarciem. Pliki są ograniczone do 16 MiB, a parser do limitu 100,000 (sto tysięcy) ruchów. Cykle stałe są liczone według szacowanej liczby ruchów po ich rozwinięciu, jeszcze przed wykonaniem. Przekaż `path` oraz rzeczywistą wartość `initial_position_mm` jako `[X, Y, Z]` w układzie roboczym pierwszego ruchu. Użyj `tool_map`, aby powiązać numer narzędzia z programu z narzędziem w dokumencie, na przykład `{"7":"EM-0400-2FL"}`. Pozostałe numery T odpowiadają numerom narzędzi w dokumencie. Podaj `setup`, aby wybrać zamocowanie wskazane nazwą, lub pomiń je, aby użyć aktywnego zamocowania. `dialect` ma domyślnie wartość `rs274`. Obsługiwane dialekty G-code ISO do frezowania podaje `tools/list`. PICOMAX Klartext jest poza zakresem tego narzędzia.

Odpowiedź zawiera liczbę sekcji i ruchów, próbkowany półfabrykat oraz odchyłkę, gdy zamocowanie ma model docelowy. Uwagi z kontroli zawierają numery wierszy źródłowych, jeśli są dostępne. Problemy i adnotacje dotyczące całego programu opisują kontrole, które nie mają wiersza źródłowego lub których nie dało się wykonać. Uchwyty obróbkowe są oceniane na podstawie ich zamkniętych siatek, tak jak w `verify`, więc narzędzie może przejść przez szczelinę w imadle. Uchwyt bez zamkniętej siatki jest oceniany na podstawie jego prostopadłościanu otaczającego. Raport nie zmienia dokumentu ani jego wygenerowanych operacji.

### Skrypty postprocesorów

`list_posts {}` wyświetla listę wbudowanych postprocesorów i plików `.cps` użytkownika. Każdy wiersz podaje obsługiwane rodzaje obrabiarek, jednostki programu, rozszerzenie pliku i zadeklarowane opcje. `select_post {"post":"Haas"}` wybiera postprocesor dokumentu w jednym kroku cofania. Podaj ścieżkę do pliku `.cps` dla własnego skryptu lub `null` dla domyślnego.

`preview_post` uruchamia skrypt i zwraca tekst programu bez zapisywania pliku. Podaj `source` lub `path` oraz `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Pomiń `sample`, aby użyć operacji dokumentu i przypisanych do nich obrabiarek. Podawaj `machine` tylko wtedy, gdy używasz jednej z tych przykładowych operacji. Błąd skryptu zwraca `ok: false` i numer wiersza z błędem, liczony od jednego. `findings` podaje ostrzeżenia w takiej samej postaci jak wyniki kontroli z `verify`.

Gdy bramka programu lub ostrzeżenie powoduje odrzucenie `post` lub `preview_post`, odpowiedź zachowuje swój tekst i dodaje treść strukturalną: `reason` (ten sam tekst) oraz `findings`, w takiej samej postaci jak wyniki kontroli z `verify`. Wywołanie `post`, które zapisało plik, wymienia własne ostrzeżenia w `findings`.

`save_post_script {"file":"my-post","source":"..."}` zapisuje w `CAMCRAFT_POSTS` lub w `camcraft/posts` w folderze danych użytkownika. Podaj samą nazwę pliku. Użyj `"overwrite": true`, aby zastąpić istniejący plik. Działająca aplikacja pyta przed zapisaniem lub wybraniem postprocesora. Aby włączyć zapisywanie, uruchom serwer headless (`camcraft-cli mcp`) z opcją `--allow-post-save`.

`get_readback {}` uruchamia postprocesor przypisany do dokumentu bez zapisywania pliku. Może sprawdzić jeden program z wbudowanego postprocesora Heidenhain Klartext w obsługiwanym układzie. Raport o charakterze doradczym podaje `verdict`, `blocks_post`, `findings` oraz liczbę pominiętych uwag (`more`). Każda uwaga podaje regułę, wagę, wiersz programu lub `null` oraz komunikat. Dla nieobsługiwanych danych wyjściowych werdykt to `not-checked`, a raport podaje przyczynę. Jeśli postprocesor odrzuci program, narzędzie zwraca tę odmowę. Odpowiedź `post` zawiera raport `readback` dla zapisanego przez nie programu, także wtedy, gdy użyto zastępczego postprocesora.

<a id="agie-nominal-inspection"></a>

### Kontrola nominalna Agie

Zamontuj szablon Classic 2S w aktywnym zamocowaniu. Umieść rysunek DXF na górnej powierzchni prostopadłościanu odniesienia o wysokości 10 mm i ustaw roboczy początek osi Z na tej powierzchni. Użyj `list_features`, aby zidentyfikować zamknięty łańcuch. Przekaż do `create_agie_inspection` jego identyfikator, nazwę rysunku, nazwę operacji, narzędzie drutowe 0.25 mm i środek otworu 3 mm. Współrzędne startowe to globalne XY w milimetrach. Operacja nie ma warunków obróbki, można ją zapisać i otworzyć ponownie.

Wywołaj `export_agie_inspection` z nazwą zapisanej operacji i nowym katalogiem. Ostatnia część nazwy katalogu określa nazwę pliku DOS bez rozszerzenia, pisaną wielkimi literami. Odpowiednikiem w CLI jest `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Formularz tworzenia w aplikacji desktopowej znajduje się w **Setup → Post → Agie nominal inspection**. Wybierz zapisaną operację, aby użyć **Export Agie inspection setup**.

Zaimportuj geometrię ISO i podczas importu skryptu zachowaj jej plik SBR obok pliku SBL. Utwórz nowy detal i potwierdź, że liczba kroków roboczych wynosi zero. Natywny detal, zapisany w oprogramowaniu sterowania, ma zerową długość i szerokość, ponieważ wymiary XY rzeczywistego półfabrykatu nie są znane. Zarys korzysta z roboczej bazy projektu. Wymiar Z rzeczywistego półfabrykatu i przesuw bez podanych limitów obrabiarki pozostają niezweryfikowane. Praca wybiera domyślne w sterowaniu prostopadłe dojście. Mocowanie, rzeczywiste tory wejścia i wyjścia oraz efektywne ustawienia erozji pozostają niezweryfikowane.

Na Classic 2S w trybie offline formalna kontrola pracy zgłasza niezdefiniowaną technologię (`Technologie: te definiëren`). Kontrola całego detalu zgłasza także, że jego wymiary są zbyt małe (`Dimensions X, Y, Z: Waarde te laag`), ponieważ detal kontrolny ma zapisane zero jako nieznaną długość i szerokość.

### Zadanie symulacji

`export_sim_job` zapisuje zadanie symulacji jednego zamocowania do nowego lub pustego katalogu `directory`; `setup` jest wymagane, gdy projekt ma więcej niż jedno zamocowanie. Jest to taki sam eksport jak [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), gdzie wymieniono pliki i przypadki odmowy. Nie zmienia on dokumentu.

### Biblioteki narzędzi i tabele narzędzi obrabiarek

`import_tool_library` i `export_tool_library` przyjmują natywne pliki `.camtools`, a także tabele narzędzi `.csv` Tormach PathPilot i biblioteki `.TCM` Hurco WinMax. Przekaż opcjonalnie `format` (`"auto"`, `"camtools"`, `"pathpilot"` lub `"hurco"`) oraz `units` (`"mm"` lub `"inch"`; dla tabel sterowania domyślnie jednostki dokumentu). Eksport Hurco `.TCM` odrzuca narzędzie, którego oprawka nie podaje długości pomiarowej (narysowany profil, zaimportowana bryła, zestaw części składowych): takie narzędzie wyeksportuj do `.camtools`. Mapowanie pól i przypadki odmowy opisano w sekcji [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Części składowe i złożenia narzędzi

Narzędzie składane można zbudować z części składowych: oprawki lub adaptera, korpusu narzędzia z gniazdami płytek oraz płytki skrawającej. `list_tool_components` wyświetla wbudowane części składowe, Twoją bibliotekę części składowych i części składowe dokumentu. Z `compatible_with` pozostawia tylko te części składowe, które pasują do wskazanej, na przykład korpusy przyjmujące daną płytkę. `set_tool_assembly` układa części składowe dokumentu w zestaw na narzędziu, a średnica narzędzia, promień naroża i bryła oprawki wynikają z tego zestawu. `get_tool_assembly` odczytuje zestaw. `upsert_tool_component` edytuje współdzieloną część składową, a każde zbudowane z niej narzędzie zmienia się w tym samym kroku cofania. `set_tool_component_mesh` nadaje części składowej bryłę z pliku STEP, STL lub OBJ, umieszczoną według jej układu montażowego, jako bryłę typu wrzecionowego lub tokarskiego. `edit_user_holder` edytuje oprawkę przez jej kształt (stożek, zacisk, otwór, długość pomiarową, czoło i największą średnicę), tak jak formularz oprawki, w jednym kroku cofania. `sync_tool_component` pobiera do dokumentu kopię części składowej z biblioteki. `save_library_component` i `delete_library_component` zmieniają plik Twojej biblioteki części składowych. Są to zmiany w pliku i nie można ich cofnąć. Wbudowane części składowe są tylko do odczytu.

### Generowanie w tle i anulowanie

W trybie **Headless** (`camcraft-cli mcp`) `generate` działa w roboczym wątku w tle (dla `generate {}` bez nazw po jednej operacji naraz, w kolejności programu, z pominięciem operacji, które są już aktualne lub zostały usunięte przed swoją kolejką). Tryb dołączony (`--connect`) pozostaje synchroniczny.

Odrzucona operacja nie zatrzymuje `generate` bez nazw: każda następna operacja nadal jest generowana, a każde generowanie jest rzeczywistym krokiem, który można cofnąć, tak jak w aplikacji. Wywołanie odpowiada wtedy błędem, który wymienia każdą odrzuconą operację, po jednym wierszu na każdą, w kolejności programu, oraz ostatnim wierszem `generated: A, B` z operacjami, które zostały wygenerowane. `generate` z nazwami ponownie generuje wskazane operacje, niezależnie od ich stanu. `cam.generate()` w skrypcie działa tak samo. Aby przebudować wszystkie operacje, aktualne i nieaktualne, zobacz [Ponowne generowanie wszystkiego](@/guide/automate/mcp-regenerate-all.md).

Gdy działa wątek roboczy `generate` w trybie headless:

- Inne wywołania otrzymują odpowiedź natychmiast w wątku sesji, więc odpowiedzi JSON-RPC mogą nadchodzić w innej kolejności niż żądania (dopasowuje się je według `id`).
- `get_job` natychmiast odczytuje aktywny dokument i podaje bieżący status operacji (`"never"` lub `"stale"`), dopóki wątek roboczy nie zakończy pracy i nie zapisze toru w dokumencie (`"ok"`).
- `save_project` odpowiada natychmiast i zapisuje dokument w jego obecnym stanie, bez toru narzędzia, który jeszcze do niego nie trafił (nadal obowiązują zwykłe zasady dla plików tylko do odczytu i zasady `overwrite` dla nieaktualnych plików).
- Drugie wywołanie `generate` jest odrzucane, gdy wątek roboczy jest aktywny, także wtedy, gdy anulowany wątek roboczy jeszcze się zatrzymuje (`generate: another generate is running (<name>) - wait for its worker to finish`).
- Wywołania `open_project` i `new_document` są odrzucane, gdy działa wątek roboczy (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Edytowanie lub cofanie operacji docelowej, gdy działa jej wątek roboczy, jest dozwolone, ale po zakończeniu pracy wątku CamCraft sprawdza, czy operacja i tor w pamięci podręcznej nadal zgadzają się z tym, co przygotowano do generowania; jeśli się zmieniły, wynik jest odrzucany, a `generate` odpowiada błędem (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Usunięcie operacji docelowej, gdy działa jej wątek roboczy (`delete_operation`, `undo` cofające jej dodanie lub zmiana nazwy), zatrzymuje generowanie. Wywołanie, które ją usunęło, otrzymuje odpowiedź jako pierwsze. Następnie `generate` od razu odpowiada błędem (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), z wierszem `not generated: A, B` dotyczącym operacji z kolejki, które pozostawia niewygenerowane. Wątek roboczy jest anulowany w sposób opisany poniżej i zwalnia swoje miejsce, gdy dojdzie do następnego punktu anulowania.
- Wysłanie powiadomienia JSON-RPC `notifications/cancelled` z `{ "requestId": <id> }` anuluje pasujące wywołanie `generate` w trybie headless: pozostałe operacje w kolejce są usuwane, nie jest wysyłana żadna odpowiedź na powiadomienie ani na anulowany identyfikator żądania, a każdy wynik będący w trakcie obliczania jest odrzucany bez zmian w dokumencie i historii cofania. Generatory, które to obsługują, kooperacyjnie sprawdzają anulowanie, aby wcześniej się zatrzymać i zwolnić miejsce wątku roboczego: drabinka poziomów kieszeni 3D i pierścienie warstwicowe (waterline) na każdym poziomie Z, rodzina rastrowa (Parallel, Scallop, Blend i Swarf) przy następnej linii, loft Morph na następnym poziomie, przejścia Pencil i Corner przy następnej krawędzi lub następnym odcinku, kontrola chwytu i oprawki narzędziowej w weryfikatorze na każdej wysokości przejścia oraz granice zadania generowania: początkowa i ta po obróbce resztek. Anulowany generator nie zwraca żadnego toru. Inne przejścia kończą bieżący krok, zanim zwolnią miejsce, więc drugie wywołanie `generate` może być przez pewien czas odrzucane. Po napotkaniu EOF na standardowym wejściu serwer czeka, aż aktywny, nieanulowany wątek roboczy zakończy pracę i zapisze swoją odpowiedź, i dopiero wtedy kończy działanie.

### Rozkrój na arkuszach (nesting)

`nest_sheet` rozmieszcza części 2D na prostokątnych arkuszach i zwraca układ jako bezstanową propozycję: rozmieszczenie na poszczególnych arkuszach, liczby sztuk i stopień wykorzystania oraz nierozmieszczone części z powodem podanym przez solver. Każde rozmieszczenie podaje `tx`, `ty`, `angle_deg` i `mirrored`. Zastosuj je w tej kolejności: odbij lustrzanie w X (`x` na `-x`), gdy ustawione jest `mirrored`, następnie obróć przeciwnie do ruchu wskazówek zegara wokół początku układu współrzędnych części o `angle_deg`, a potem przesuń o `tx` i `ty`. W przypadku części odbitej lustrzanie przy kącie 90 lub 270 stopni inna kolejność daje inne położenie.

## Przykładowa sesja

Każde wywołanie to `tools/call`; poniższe odpowiedzi są skrócone.

1. `import_model { "path": "bracket.step" }` - model zostaje dodany do dokumentu.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - półfabrykat dla aktywnego zamocowania. Prostopadłościan lub walec zachowuje położenie półfabrykatu w kształcie prostopadłościanu lub walca z tego zamocowania (na przykład po `fit_stock`); podaj `origin` ([x, y, z], mm), aby go umieścić. Zamocowanie, które nie ma jeszcze półfabrykatu lub ma półfabrykat z modelu, zaczyna od początku układu współrzędnych. Półfabrykat z modelu leży na swoim modelu i nie przyjmuje `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - narzędzie zostaje dodane do dokumentu.
4. `list_operation_types {}`, a następnie `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - operacja z wartościami domyślnymi danego rodzaju. Nie jest jeszcze wygenerowana.
5. `generate {}` - ścieżki narzędzia dla każdej operacji, która nie jest aktualna.
6. `verify {}` - uwagi dla poszczególnych operacji i bramka postprocesingu na poziomie całego programu; `"ok"` ma wartość true tylko wtedy, gdy postprocesor zapisałby plik.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - nazwy zapisanych plików lub powody odmowy.
8. `undo {}` - cofa ostatnią zmianę, jeśli wynik nie jest taki, jakiego oczekiwano.

## Panel AI Chat

Okno ma dokowany panel do rozmowy z modelem AI bez opuszczania aplikacji. Otwórz go przez **View > Panels > AI Chat**; otwiera się obok panelu Properties. Wywołuje te same narzędzia MCP co zewnętrzny agent, więc każda edycja jest poleceniem, które można cofnąć, z tymi samymi kontrolami.

Co oferuje panel:

- **Provider** i **Model**. Dostawcy to Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON i Local Q&A (Read-Only). **Choose model** wyświetla listę modeli dostawcy. Wiersze pod spodem informują, gdzie działa dostawca i co potrafi model.
- **Offline only** odrzuca każde ustawienie wstępne dostawcy chmurowego, zanim cokolwiek zostanie wysłane.
- **Attach selection** wysyła bieżące zaznaczenie razem z poleceniem. Opcja jest wyłączona, dopóki jej nie zaznaczysz. **Attach screenshot** jest nieaktywne: panel informuje, że przechwytywanie zrzutu ekranu z widoku jest niedostępne.
- Pole **Prompt** z przyciskami **Send** i **Cancel**. Każde narzędzie wywołane przez model jest wyświetlane jako karta ze swoim stanem.
- Model obsługujący narzędzia uruchamia większość z nich bezpośrednio, ale najpierw pyta o zgodę w przypadku narzędzia, które wykonuje postprocesing, coś usuwa (każde narzędzie `delete_`), zastępuje dokument, odczytuje lub zapisuje plik (każde wywołanie z `path` lub `output`) albo zmienia maszynę, postprocesor, stół kołyskowy, zadanie arkuszowe, tryb części we wrzecionie lub parametry znamionowe mocowania przedmiotu. Przykłady: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** i **load_machine**. Model lokalny bez obsługi narzędzi oraz **Local Prompt-JSON** pytają przed każdym narzędziem, które zmienia dokument. **Local Q&A (Read-Only)** nie uruchamia żadnych narzędzi i wyświetla baner. Monit pokazuje **Confirmation required**, narzędzie i jego argumenty oraz przyciski **Allow** i **Deny**. Deny informuje model, że użytkownik odmówił.
- **Undo Turn** cofa jednym kliknięciem wszystkie zmiany z jednej tury czatu. Jest nieaktywne i odmawia działania, jeśli później wprowadzono ręcznie jakąś zmianę.

Natywny panel desktopowy łączy się z dostawcami chmurowymi i lokalną usługą Ollama. Klucze są pobierane najpierw ze zmiennych środowiskowych lub z systemowego magazynu kluczy przez **Set API key...** w panelu. Wszystkie lokalne ustawienia wstępne panelu używają Ollama, a panel nie ma pola punktu końcowego. Zobacz [Używanie AI z CamCraft](@/guide/automate/ai.md), gdzie opisano konfigurację dostawców, klientów zewnętrznych, obecne ograniczenia i cztery przykładowe zadania CAM rozwiązane krok po kroku.

## Cofanie i ponawianie

Każde narzędzie wprowadzające zmiany to jeden krok cofania, a `undo` / `redo` poruszają się po tej samej historii co Ctrl+Z / Ctrl+Y. W trybie dołączonym jest to historia otwartego okna, więc możesz ręcznie cofnąć krok agenta, a agent może cofnąć Twój.

## Odmowy

Narzędzie, które nie może wykonać tego, o co je poproszono, odpowiada błędem z nazwą narzędzia i powodem, na przykład `edit_operation: ...`, a dokument pozostaje niezmieniony. Argument nieznany narzędziu jest odrzucany, a nie ignorowany, więc literówka nigdy nie zostanie odczytana jako „wykonano”. Obowiązują te same powody, które podaje okno: zobacz [Jak czytać odmowę](@/guide/reference/refusals.md). Nieoczekiwany błąd wewnętrzny jest przechwytywany i zgłaszany jako odmowa; nie kończy sesji.

Wywołanie `save_project` nadpisujące ostatnio otwarty lub zapisany plik jest odrzucane, jeśli ten plik na dysku zmienił się po tym, jak sesja go otworzyła lub zapisała. Na przykład zapisało go drugie okno CamCraft, `git pull` lub współpracownik w folderze udostępnionym. Błąd podaje nazwę pliku. Zapisz pod inną ścieżką lub wywołaj narzędzie ponownie z `overwrite: true`, aby zastąpić plik. W oknie polecenie Save wyświetla w takim przypadku monit.

Niektóre edycje kończą się powodzeniem z polem `warning` na najwyższym poziomie zamiast odmową. W przypadku operacji **2D Pocket** (kieszeń) wywołania `add_operation`, `edit_operation`, `set_tool` i `set_operation_area` zawierają `"warning"`, gdy narzędzie nie ma żadnego położenia wewnątrz dokładnego obszaru, w którym `generate` poprowadzi przejścia (po odjęciu promienia narzędzia i `stock_to_leave`), z ostrzeżeniem, że `generate` odrzuci ten obszar jako węższy niż narzędzie. Natomiast wywołanie `edit_operation` dla operacji **Slot**, które zmienia `width`, `stock_to_leave` lub `floor_radius` tak, że narzędzie staje się szersze niż `width - 2 * stock_to_leave`, jest od razu odrzucane i pozostawia dokument bez zmian.

## Bezpieczeństwo

Agenta obowiązują te same zasady co Ciebie. `verify` zgłasza, co zablokowałoby postprocesing, a `post` odmawia i podaje powody, gdy operacja jest nieaktualna, własne kontrole operacji wykryły coś niebezpiecznego, symulacja wykryje wcięcie w część lub przekroczony jest limit maszyny. Agent nie ma możliwości pominięcia tych kontroli. Program z postprocesora nadal trzeba sprawdzić w zwykły sposób: przejrzyj go w przeglądarce G-code i zweryfikuj na maszynie (puste przejście, tryb blok po bloku, zmniejszona korekta posuwu) przed obróbką materiału. Zobacz [Postprocesing](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Pierwsze sprawdzenie

Najpierw sprawdź w kliencie stan serwera CamCraft i listę narzędzi. Pobranie listy narzędzi (`tools/list`) nie wymaga żadnego żądania do modelu ani płatnego wywołania dostawcy. Jeśli użyjesz polecenia dla agenta, jego dostawca może naliczyć opłatę za tę rozmowę:

> Używaj tylko serwera CamCraft. Wypisz jego narzędzia, a następnie wywołaj `list_operation_types` z `{}`. Podaj dostępne rodzaje operacji. Niczego nie importuj, nie edytuj, nie generuj, nie zapisuj i nie uruchamiaj postprocesora.

Powodzenie oznacza niepustą listę narzędzi oraz wynik z rodzajami operacji, parametrami i wartościami domyślnymi, a nie tylko informację modelu, że się połączył. W trybie dołączonym wywołaj także `get_job` i porównaj zwrócone zamocowanie z otwartym oknem. To wywołanie tylko odczytuje dane. W trybie headless puste, niezależne zadanie jest czymś normalnym. Żadne z tych sprawdzeń nie dowodzi, że program obróbki jest bezpieczny. Jeśli sprawdzenie się nie powiedzie, przed zleceniem jakiejkolwiek edycji przeczytaj [Diagnostyka połączenia](#connection-diagnostics).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
