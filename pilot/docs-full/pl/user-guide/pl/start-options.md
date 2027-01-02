> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Uruchamianie CamCraft: opcje i zmienne środowiskowe

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Uruchom `camcraft-ui --help`, aby wypisać wszystkie opcje uruchamiania i wszystkie zmienne środowiskowe. Nie otwiera się żadne okno. `camcraft-ui --version` wypisuje wersję.

Opcję można podać jako `--option value` lub jako `--option=value`. Opcja ma pierwszeństwo przed odpowiadającą jej zmienną środowiskową. Opcja, której program nie zna, powoduje błąd z jej nazwą. W takim przypadku program się nie uruchamia.

## Opcje

| Opcja | Wartość | Zmienna środowiskowa | Domyślnie | Działanie |
|---|---|---|---|---|
| `--help`, `-h` | brak | brak | wyłączona | Wypisz tekst pomocy i zakończ działanie. |
| `--version` | brak | brak | wyłączona | Wypisz wersję i zakończ działanie. |
| `--headless` | brak | brak | wyłączona | Uruchom bez okna: krótki autotest widoku 3D. Jeśli podano plik, przebieg otwiera ten plik i rysuje go zamiast próbki; plik, który się nie otwiera, powoduje niepowodzenie przebiegu. |
| `--ui` | `<name>` | brak | `egui` | Wybierz interfejs. Istnieje tylko `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` lub `gl` | `CAMCRAFT_GPU_BACKEND` | automatycznie | Najpierw spróbuj użyć tego systemu graficznego. |
| `--gpu` | część nazwy karty graficznej | `CAMCRAFT_GPU` | automatycznie | Użyj karty graficznej, której nazwa zawiera ten tekst. |
| `--mcp-port` | numer portu | `CAMCRAFT_MCP_PORT` | wyłączona | Otwórz serwer MCP dla agentów AI na tym porcie lokalnym. |
| `--mcp-idle-timeout` | całkowita liczba sekund (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Dopuszczalny czas bezczynności klientów MCP na żywo i uwierzytelnionych klientów łącza UI. `0` wyłącza wygasanie z powodu bezczynności oraz limit, po którym sesja ustępuje miejsca. Sesja `--mcp-port` bez tokenu ustępuje miejsca po 30 minutach (lub po upływie tego czasu bezczynności, jeśli jest dłuższy), gdy łączy się inny klient. Klient w kolejce, który wysłał wiadomość przed czystym zamknięciem połączenia, nadal liczy się jako oczekujący. Komunikat powitalny (hello) łącza UI nadal ma swój limit czasu wynoszący pięć sekund. |
| `--no-activate` | brak | brak | wyłączona | Pokaż okno, ale nie ustawiaj go jako okna pierwszoplanowego. Okno, które ma fokus, zachowuje go. |
| `--minimized` | brak | brak | wyłączona | Uruchom ze zminimalizowanym oknem. Nie przejmuje ono fokusu i nie zasłania żadnego innego okna. Ta opcja ustawia także `--no-activate`. |
| `--read-only` | brak | brak | wyłączona | Otwórz plik projektu tylko do odczytu. Zapis nie nadpisuje pliku: otwiera okno Zapisz jako, które zapisuje Twoją własną kopię. Pasek tytułu informuje, że plik jest tylko do odczytu. Zmiany są dozwolone. Plik modelu jest importowany jak zwykle. |

## Zmienne środowiskowe bez odpowiadającej opcji

| Zmienna | Domyślnie | Działanie |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Szczegółowość dziennika. `RUST_LOG` jest zmienną zapasową. |
| `CAMCRAFT_CONFIG_DIR` | folder ustawień użytkownika | Folder z listą ostatnio używanych plików. |
| `CAMCRAFT_MACHINES` | folder danych użytkownika | Folder na pliki maszyn użytkownika. |
| `CAMCRAFT_FIXTURES` | folder danych użytkownika | Folder na bibliotekę uchwytów obróbkowych użytkownika. |
| `CAMCRAFT_THEMES` | `assets/themes` obok programu | Folder zawierający pliki motywów. |

Tabela opcji znajduje się w `crates/ui/src/cli_options.rs`. Tekst pomocy i sprawdzanie opcji korzystają z tej samej tabeli.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=pl&commit=485ba2026fa8702e87091060be95f53cab10e857) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=pl&commit=485ba2026fa8702e87091060be95f53cab10e857).
