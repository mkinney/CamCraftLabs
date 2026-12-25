+++
title = "Korzystanie z AI w CamCraft"
description = "Skonfiguruj AI Chat lub zewnętrznego agenta MCP, utwórz zadanie CAM, cofaj zmiany i potwierdzaj postprocessing."
weight = 3
aliases = ["guide/ai/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Użyj **AI Chat**, aby korzystać z modelu wewnątrz aplikacji, albo podłącz zewnętrznego agenta MCP do otwartego okna. Oba sposoby korzystają z poleceń dokumentu i kontroli bezpieczeństwa. Odpowiedź AI jest propozycją. Zanim zaakceptujesz program, sprawdź karty wywołań narzędzi, geometrię i ścieżki narzędzia.

## Konfiguracja panelu w aplikacji

Użyj natywnej aplikacji desktopowej. Otwórz **View > Panels > AI Chat**. Wybierz **Provider**, wybierz model z listy **Choose model** lub wpisz jego nazwę w polu **Model**, a następnie wpisz treść w polu **Prompt**. Wybierz **Send**, aby rozpocząć turę. **Cancel** zatrzymuje dalszą pracę; potem sprawdź karty zakończonych wywołań narzędzi.

### Dostawcy chmurowi

Klucz API to poufny ciąg, który pozwala CamCraft korzystać z Twojego konta u dostawcy. Zachowaj go w tajemnicy, jak hasło. Nie umieszczaj go w prompcie czatu ani w pliku projektu. Korzystanie z chmury może kosztować, niezależnie od subskrypcji czatu.

Wybierz chmurowego dostawcę w polu **Provider**, a następnie wybierz **Set API key...**. Wklej klucz w pole hasła i wybierz **Save key** (lub **Cancel key entry**, aby zamknąć bez zapisywania). CamCraft przechowuje klucz w pęku kluczy systemu operacyjnego. Pole jest czyszczone po zapisaniu, anulowaniu lub zmianie dostawcy. CamCraft nigdy nie pokazuje zapisanego klucza. Aby go zastąpić, ponownie użyj **Set API key...**.

Status pojawia się po wybraniu dostawcy. **Ready (key from keychain)** lub **Ready (key from environment; overrides the keychain)** oznacza, że CamCraft znalazł klucz. Nie dowodzi to, że klucz działa ani że na koncie są środki. **No key - Set API key...** oznacza, że musisz dodać klucz. **Test** pozostaje nieaktywny, dopóki CamCraft nie znajdzie klucza. Wybierz **Test**, aby sprawdzić dostęp małym żądaniem do wybranego modelu. CamCraft usuwa spacje wokół tekstu w polu **Model**. Gdy pole **Model** jest puste, używany jest domyślny model dostawcy, a jego ID jest widoczne jako podpowiedź w polu. Wynik podaje nazwę przetestowanego modelu. Jeśli po teście zmienisz pole **Model**, status ma treść `Model changed. Click Test to test this model.`. Otwórz **API key help** w panelu, aby zobaczyć łącza dotyczące klucza dostawcy, rozliczeń i limitów wydatków. Nieudany test pokazuje przyczynę (na przykład odrzucony klucz, nieznany model, rozliczenia, limit liczby żądań lub sieć), model i host, co można spróbować zrobić oraz tekst błędu od dostawcy. Klucz nigdy nie jest pokazywany. Ten sam tekst trafia do dziennika aplikacji, więc możesz dołączyć go do zgłoszenia błędu. Dostawca może naliczyć opłatę za to żądanie. Przed testem chmurowym odznacz **Offline only** w **Settings > AI**. **Remove** usuwa tylko wpis w pęku kluczy. Nie unieważnia klucza u dostawcy ani nie usuwa zmiennej środowiskowej.

#### Uzyskiwanie klucza Anthropic

1. Zaloguj się do [konsoli Anthropic](https://platform.claude.com/settings/keys), a następnie otwórz **Settings > API keys**.
2. Wybierz **Create key**. Nadaj kluczowi nazwę, na przykład **CamCraft on my Mac**. Dzięki temu później możesz unieważnić tylko ten klucz. Jeśli konsola zapyta **Where does your code run?**, wybierz **Somewhere else - Use an API key**. Pozostałe opcje nie dają klucza.
3. Od razu skopiuj klucz. Zaczyna się on od `sk-ant-`, a konsola pokazuje go tylko raz.
4. Wklej go w **Set API key...** w CamCraft i zapisz.
5. Zachowaj go w tajemnicy. Aby go unieważnić, usuń go na tej samej stronie kluczy API.
6. Przed użyciem sprawdź [rozliczenia](https://platform.claude.com/settings/billing) i [limity wydatków](https://platform.claude.com/settings/spend-limits). Żądania chmurowe zużywają środki.

Zobacz [instrukcje Anthropic dotyczące klucza API](https://platform.claude.com/docs/en/get-api-key).

#### Uzyskiwanie klucza OpenAI

1. Zaloguj się na [stronie kluczy API OpenAI](https://platform.openai.com/api-keys).
2. Utwórz tajny klucz. Nadaj mu nazwę, na przykład **CamCraft on my Mac**.
3. Od razu go skopiuj. Zapisz tajny klucz, gdy strona go pokazuje.
4. Wklej go w **Set API key...** w CamCraft i zapisz.
5. Zachowaj go w tajemnicy. Aby go unieważnić, usuń go na tej samej stronie kluczy API.
6. Przed użyciem sprawdź [rozliczenia API](https://platform.openai.com/settings/organization/billing/overview) i [limity](https://platform.openai.com/settings/organization/limits). Subskrypcja ChatGPT nie zapewnia środków na API.

#### Uzyskiwanie klucza Gemini

Subskrypcja aplikacji Gemini nie obejmuje klucza API. Utwórz klucz w Google AI Studio za pomocą swojego konta Google.

1. Zaloguj się do [Google AI Studio](https://aistudio.google.com/api-keys).
2. Utwórz klucz API dla swojego projektu Google Cloud. Nadaj mu nazwę identyfikującą ten komputer.
3. Skopiuj klucz i zachowaj go w tajemnicy.
4. Wklej go w **Set API key...** w CamCraft i zapisz.
5. Aby unieważnić klucz, usuń go na tej samej stronie kluczy API.
6. Przeczytaj [informacje o rozliczeniach Gemini API](https://ai.google.dev/gemini-api/docs/billing). Przed użyciem sprawdź rozliczenia i limity projektu.

#### Klucze ze środowiska i wybór modelu

| Wybór dostawcy | Dane uwierzytelniające | Model domyślny | Konfiguracja |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Wybierz to ustawienie wstępne, aby użyć modelu domyślnego, albo wybierz lub wpisz inne ID modelu Claude w polu **Model**. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Korzysta z Responses API. Nie można użyć modelu, który obsługuje tylko Chat Completions. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Wybierz to ustawienie wstępne, aby użyć modelu domyślnego, albo wybierz lub wpisz inne ID modelu Google Gemini. |

Aby korzystać z dostawcy chmurowego, odznacz **Offline only** w **Settings > AI**. Wyślij żądanie tylko do odczytu: „Odczytaj bieżące zadanie i powiedz mi, które zamocowanie jest aktywne. Niczego nie zmieniaj.” Sprawdź, czy zwrócone zamocowanie zgadza się z tym, które pokazuje Browser.

Aplikacja najpierw odczytuje niepustą zmienną środowiskową, a potem pęk kluczy systemu operacyjnego. Klucz ze środowiska ma pierwszeństwo przed zapisanym kluczem, także przed nowym kluczem, który zapiszesz w jego miejsce. Aby użyć zapisanego klucza, usuń zmienną ze środowiska uruchomieniowego aplikacji. Po zmianie środowiska uruchomieniowego aplikacji uruchom ją ponownie. Aplikacja uruchomiona z Docka zwykle nie otrzymuje zmiennych z powłoki.

Usługa w pęku kluczy to **camcraft-ai**. Konta to **anthropic**, **openai** i **gemini**. Do natywnego przechowywania służy macOS Keychain, Windows Credential Manager lub freedesktop Secret Service w systemie Linux. CamCraft zgłasza nieudany dostęp do pęku kluczy i podaje nazwę tego błędu. Klucze nie są przechowywane w projekcie CAM ani w pliku preferencji.

#### Monity systemu o dostęp do pęku kluczy

Przy pierwszym **Send** po zapisaniu klucza system macOS może poinformować, że CamCraft chce użyć poufnych informacji przechowywanych w **camcraft-ai**. Może poprosić o hasło pęku kluczy **login**. Zwykle jest to Twoje hasło logowania do Maca. Wpisz je w monicie macOS, nigdy w polu klucza w CamCraft. Wybierz **Always Allow**, aby zezwolić na kolejne odczyty. **Allow** zezwala na jeden odczyt, więc macOS może zapytać ponownie przy następnym **Send**. Ten monit może się też pojawić z powodu sprawdzenia gotowości lub użycia **Test**.

CamCraft nie ma podpisu kodu. Po aktualizacji macOS może zapytać ponownie, ponieważ aplikacja się zmieniła. Jest to oczekiwane zachowanie.

Windows przechowuje klucz w **Credential Manager**. Windows może poprosić o pozwolenie lub uwierzytelnienie konta albo zezwolić na dostęp bez monitu. Linux korzysta z **Secret Service**, na przykład z pęku kluczy środowiska graficznego. Środowisko graficzne może poprosić o odblokowanie pęku kluczy lub zatwierdzenie dostępu. Jeśli żadna usługa Secret Service nie jest dostępna, CamCraft zgłasza, że przechowywanie jest niedostępne.

### Ollama i tryb tylko offline

Zainstaluj Ollama ze [strony pobierania](https://ollama.com/download), a następnie ją uruchom. Postępuj zgodnie z [przewodnikiem szybkiego startu](https://docs.ollama.com/quickstart), aby zainstalować model. Na przykład uruchom `ollama pull ornith-1.5:35b` w Terminalu. Wybierz model, który mieści się w pamięci Twojego komputera.

Ollama działa pod adresem http://localhost:11434. Panel korzysta z jej punktu końcowego zgodnego z OpenAI pod adresem http://localhost:11434/v1. CamCraft nie uruchamia Ollamy. Najpierw uruchom aplikację Ollama albo wykonaj `ollama serve`. Jeśli aplikacja Ollama jest na pasku menu, serwer już działa. Jeśli aplikacja nie jest uruchomiona, uruchom serwer poleceniem `ollama serve`. Sprawdź go poleceniem `curl http://localhost:11434/api/version` lub `ollama list`. W systemie Linux polecenie `systemctl status ollama` sprawdza zainstalowaną usługę. Status wskazuje po nazwie niedostępny serwer lub niezainstalowany model, zanim wyślesz polecenie do modelu. Dopóki serwer jest niedostępny, CamCraft sprawdza go ponownie co 5 sekund. **Test** pokazuje **Testing...**, a następnie wynik pozytywny lub negatywny. Jeśli serwer jest niedostępny, uruchom Ollamę. Jeśli brakuje modelu podanego w polu **Model**, zainstaluj dokładnie ten model, a następnie ponownie wybierz **Test**.

1. Wybierz **Offline local (Ollama)** (albo **Local Prompt-JSON** lub **Local Q&A (Read-Only)**).
2. Pozostaw pole **Model** puste (`Automatic: installed tool-capable model`) albo wybierz zainstalowany model z **Choose model**, albo wpisz jego dokładną nazwę w polu **Model**. Wybierz **Get Ollama models**, aby przeglądać bibliotekę Ollama, lub otwórz **Ollama setup**, aby uzyskać odnośniki do pobrania i instalacji.
3. Zaznacz **Offline only** w **Settings > AI**. AI Chat ma odnośnik do tego ustawienia.
4. Wyślij podane wyżej żądanie tylko do odczytu.

Gdy pole **Model** jest puste w presecie lokalnym, **Send** wywołuje `GET /api/tags` i sprawdza każdy zainstalowany model, w kolejności podanej przez serwer, za pomocą `POST /api/show`. CamCraft wybiera pierwszy zainstalowany model obsługujący narzędzia i zachowuje tryb potwierdzania wybranego presetu. Nazwa wpisana jawnie w polu **Model** pozostaje taka, jak ją wpisano, i nigdy nie jest zastępowana automatycznie. Jeśli sprawdzenie możliwości jednego modelu się nie powiedzie, CamCraft sprawdza pozostałe zainstalowane modele. Wyszukiwanie zatrzymuje się po 5 s na żądanie i 20 s łącznie. Gdy wyszukiwanie sprawdzi wszystkie zainstalowane modele i nie znajdzie żadnego obsługującego narzędzia, CamCraft podaje przyczynę i proponuje `ollama pull ornith-1.5:35b`. Jeśli wyczerpie się łączny limit czasu, prosi o wpisanie nazwy modelu w polu **Model**. Jeśli żądanie listy modeli się nie powiedzie, prosi o uruchomienie Ollamy i ponowne wysłanie. Jeśli żądanie czatu nie powiedzie się po wyborze automatycznym, komunikat o błędzie podaje nazwę modelu, który został wybrany, jako `automatic model`.

Ustaw te zmienne środowiskowe przed wykonaniem `ollama serve`:

| Zmienna | Działanie |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Zmienia port. Klient wymagałby wtedy adresu `http://127.0.0.1:11500/v1`. Panel nie ma jeszcze pola punktu końcowego; dla CamCraft zachowaj adres domyślny. |
| `OLLAMA_HOST=0.0.0.0:11434` | Udostępnia serwer innym komputerom. Każdy w tej sieci może z niego korzystać. Lokalny panel CamCraft łączy się tylko z interfejsem loopback; nie może jeszcze połączyć się ze zdalnym serwerem z GPU. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Daje liście narzędzi więcej miejsca w kontekście. Użyj tej zmiennej, jeśli komputer ma dość pamięci. Mały kontekst może spowodować obcięcie narzędzi. |
| `OLLAMA_KEEP_ALIVE=30m` | Utrzymuje model załadowany między wiadomościami. Pozwala to uniknąć ponownego ładowania przy każdym Send. |

W trybie **Offline local (Ollama)** CamCraft przy każdym **Send** pyta Ollamę, co potrafi wskazany model. Model z narzędziami zmienia projekt. Model bez narzędzi proponuje zmiany, a Ty potwierdzasz każdą z nich. Model, który nie potrafi prowadzić czatu, zostaje odrzucony, a komunikat podaje jego nazwę. **Local Prompt-JSON** zawsze pyta przed każdą edycją dokumentu. **Local Q&A (Read-Only)** nie uruchamia żadnych narzędzi i wyświetla baner. Te dwa presety zachowują swój tryb dla każdego modelu Ollama.

Lokalny zestaw narzędzi obejmuje `rename_operation`, `edit_tool` i `set_work_material`. Model lokalny może więc zmienić nazwę operacji, edytować narzędzie i ustawić materiał obrabianego przedmiotu. Te narzędzia zachowują swoje zwykłe kontrole, potwierdzanie i cofanie.

Opcja **Offline only** znajduje się w **Settings > AI** i jest zapisywana w preferencjach aplikacji. Blokuje presety chmurowe, zanim żądanie opuści aplikację. Klient HTTP również ogranicza połączenia do punktów końcowych loopback. Opcja ta nie konfiguruje agenta zewnętrznego: model i zasady sieciowe tego agenta ustaw osobno.

### Inne lokalne środowiska uruchomieniowe: obecne ograniczenie

Biblioteka dostawców definiuje następujące punkty końcowe:

| Środowisko uruchomieniowe | Punkt końcowy | Ograniczenie konfiguracji w dostarczanym panelu |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Adres bazowy tego środowiska to http://127.0.0.1:8888. W panelu nie ma presetu, który można wybrać. |
| LM Studio | http://localhost:1234/v1 | W panelu nie ma presetu, który można wybrać. |
| llama-server | http://127.0.0.1:8080/v1 | Preset biblioteki do wywoływania narzędzi wymaga, aby środowisko uruchomieniowe wystartowało z opcją **--jinja**. W panelu nie ma presetu, który można wybrać. |

Panel nie ma pola punktu końcowego. Wszystkie trzy lokalne opcje panelu łączą się z Ollamą. Uruchomienie Unsloth Studio, LM Studio lub llama-server nie sprawia, że panel się z nim połączy. W tej wersji nie ma obsługiwanej konfiguracji panelu dla tych środowisk uruchomieniowych. Użyj zgodnego zewnętrznego agenta MCP, jeśli obsługuje Twoje środowisko uruchomieniowe. Skonfiguruj to połączenie w agencie zewnętrznym. Flaga **--jinja** należy do llama-server, a nie do CamCraft.

### Co wysyła tura czatu w trybie Native

W trybie Native każda tura wysyła listę narzędzi i krótki prompt systemowy złożony z trzech części: wspólnych reguł MCP (tekstu, który wypisuje `camcraft-cli mcp prompt`), reguł czatu i jednego wiersza o otwartym dokumencie. Reguły czatu mówią, że `params` to jeden płaski obiekt, którego nigdy nie opakowuje się w nazwę rodzaju, że `source` to `"stock"` albo nazwa modelu lub profilu z dokumentu, że należy używać `edit_operation` zamiast usuwania i dodawania oraz że przed usunięciem trzeba Cię zapytać. Wiersz o dokumencie podaje jednostki, modele, profile, narzędzia i operacje (operacje wraz z ich rodzajami), najwyżej dwadzieścia nazw na każdej liście, a następnie "and N more (see get_job)" (i jeszcze N, zob. get_job). Długość promptu jest ograniczona do 4,000 (czterech tysięcy) znaków, ponieważ jest on dołączany do każdego żądania. Dzięki tym nazwom model rzadziej zgaduje nazwy i struktury parametrów. Tryby Prompt-JSON i Read-Only nie ulegają zmianie.

W trybie **Offline local (Ollama)** tryb tury zależy od modelu. Zanim proces roboczy zbuduje dane narzędzi do wysłania, i dopóki preset nie narzuca trybu, pyta on Ollamę o model jeden raz w każdej turze: model z narzędziami otrzymuje tryb Native, a model czatu bez narzędzi otrzymuje tryb Prompt-JSON. Błąd sprawdzenia modelu zatrzymuje turę, a model, który nie potrafi prowadzić czatu, zostaje odrzucony, a komunikat podaje jego nazwę. **Local Prompt-JSON** i **Local Q&A (Read-Only)** zachowują własny tryb, a sprawdzenie modelu nigdy nie wybiera trybu tylko do odczytu. Lista dostawców ma jeden wiersz OpenAI, **OpenAI (ChatGPT models)**.

### Zewnętrzne serwery MCP w preferencjach

Plik preferencji może zawierać listę zewnętrznych serwerów MCP w `externalMcpServers`. Każdy wpis ma `id` (przestrzeń nazw jego narzędzi, które mają wtedy postać `<id>__<tool>`), `command`, czyli polecenie uruchamiane bezpośrednio, bez powłoki, jego `args` oraz `enabled`, które jest domyślnie wyłączone; CamCraft uruchamia tylko wpis z `enabled: true`. CamCraft ma dla nich klienta stdio, ale nie ma dla nich strony ustawień, a panel czatu jeszcze z nich nie korzysta. Proces potomny otrzymuje wyczyszczone środowisko: przekazywana jest tylko krótka lista nazw (PATH, HOME, USER, LANG, folder tymczasowy i wyświetlacz, wraz z ich odpowiednikami w systemie Windows) oraz nazwy, które wpis wymienia w `passEnv`. `passEnv` zawiera wyłącznie nazwy zmiennych, nigdy wartości. Wiersz polecenia, który wygląda na zawierający tajne dane, jest odrzucany. Wpis może też zawierać `trustedHash`, `allowCloudData` i `allowReadOnlyAuto`; CamCraft przechowuje je i jeszcze na ich podstawie nie działa. Wpis odrzucony przez CamCraft jest pomijany na liście, z której korzysta CamCraft, a przy wczytywaniu preferencji pojawia się uwaga. Plik zachowuje tekst wpisu bez zmian, dopóki samodzielnie nie zmienisz listy.

## Podłączanie agenta zewnętrznego

Postępuj według rozdziału [Konfigurowanie klienta MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client), aby znaleźć ścieżki zainstalowanych plików wykonywalnych oraz kompletne przykłady trybu headless i attached dla Claude Code, Claude Desktop, Codex CLI i Cursor. Ta strona objaśnia również pliki konfiguracyjne, stosowanie cudzysłowów, ponowne uruchamianie i błędy połączenia. Inne klienty, takie jak Gemini CLI lub Antigravity CLI, muszą obsługiwać lokalne MCP przez stdio; skorzystaj z ich aktualnych instrukcji konfiguracji, używając tego samego mostu.

Dla zadania, które możesz obserwować, wybierz tryb **attached**. Konfiguracja uruchamia `camcraft-ui --mcp-port 7777`, a następnie klient uruchamia `camcraft-cli mcp --connect 127.0.0.1:7777`, używając ścieżek zainstalowanych programów. Agent współdzieli otwarty dokument i jego historię cofania. Tryb headless przechowuje osobny dokument, a nie ten w oknie. Przed edycją potwierdź połączenie, wykonując [pierwsze sprawdzenie](#first-check). Aplikacja nasłuchuje tylko na interfejsie loopback i obsługuje jednego klienta naraz. Przed podłączeniem kolejnego klienta odłącz pierwszego. Bezczynny klient jest odłączany po upływie pięciu minut bez kompletnego żądania.

### Skrypty w trybie headless

Aby pracować na niezależnym dokumencie bez okna aplikacji, zarejestruj ten sam serwer z samym argumentem **mcp** albo uruchom:

```text
camcraft-cli mcp
```

Serwer odczytuje ze standardowego wejścia po jednym komunikacie JSON-RPC w wierszu. Odpowiedzi protokołu zapisuje na standardowym wyjściu. Skrypt musi utrzymywać proces przy życiu przez całe zadanie, wysyłać żądania po kolei i sprawdzać każdą odpowiedź przed wysłaniem żądania, które od niej zależy.

Zainicjuj sesję, wyślij powiadomienie o inicjalizacji, a następnie zażądaj aktualnego schematu:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Poniższe przykłady to pojedyncze żądania `tools/call`. Zwykle wykonuje je za Ciebie agent zewnętrzny. Skrypt w trybie headless może wysyłać je bezpośrednio. Tryb headless nie ma monitu o potwierdzenie w panelu, dlatego operator skryptu musi kontrolować ścieżki plików i postprocesowanie. Jeśli chcesz zachować dokument procesu, zapisz projekt, zanim proces się zakończy.

## Cztery przykładowe zadania CAM

W tym przykładzie użyj wspornika w formacie STEP z płaskim dnem kieszeni. Przed rozpoczęciem sprawdź jego jednostki, wyrównanie i wymiary. Przykładowy półfabrykat ma wymiary 100 × 60 × 25 mm, jest wyśrodkowany w XY i rozciąga się od Z=0 do Z=25. Musi obejmować Twoją rzeczywistą część. Dostosuj te wymiary i układ współrzędnych obrabianego przedmiotu do swojego półwyrobu i uchwytu obróbkowego. Do tego ćwiczenia użyj nowego dokumentu.

Każdy blok JSON poniżej to osobne żądanie. Zastąp ścieżkę modelu, nazwę z katalogu i ID elementu rzeczywistymi wartościami ze swojej sesji. Żądania pokazują argumenty narzędzi; nie zapewniają, że konkretny wspornik, frez lub maszyna są bezpieczne.

## 1. Zaimportuj model oraz utwórz zamocowanie i półfabrykat

Polecenie w panelu: „Zaimportuj bracket.step jako bracket. Utwórz zamocowanie o nazwie Top. Ustaw półfabrykat w kształcie prostopadłościanu 100 na 60 na 25 mm. Umieść punkt zerowy przedmiotu na środku jego górnej powierzchni. Pokaż mi wynik i zatrzymaj się przed dodaniem operacji.”

Import prosi o dostęp do pliku. Sprawdź jego ścieżkę i wybierz **Allow** albo **Deny**, jeśli jest błędna.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Sprawdź w oknie aktywne zamocowanie, położenie modelu, półfabrykat i układ współrzędnych obrabianego przedmiotu. Zadeklarowane zamocowanie staje się aktywne. Polecenia dotyczące półfabrykatu i układu współrzędnych obrabianego przedmiotu działają na tym zamocowaniu. Inne położenie modelu wymaga innego umieszczenia półfabrykatu lub wyrównania; same wymiary prostopadłościanu nie wyrównują części.

## 2. Obrób kieszeń na wskazanej ścianie, wygeneruj tory narzędzia i przeczytaj ostrzeżenia

Wskaż w widoku płaskie dno kieszeni. Przed wysłaniem zaznacz **Attach selection**: „Dodaj na tej ścianie operację 2D Pocket o nazwie Pocket floor. Użyj odpowiedniego frezu trzpieniowego z katalogu. Wygeneruj ją, zweryfikuj i zgłoś każde ostrzeżenie. Nie uruchamiaj postprocesora.”

Odczytaj faktyczne zaznaczenie i sprawdź dostępne narzędzia oraz parametry:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Użyj rzeczywistej nazwy z katalogu dla frezu, który mieści się w kieszeni. Wyświetlana operacja **2D Pocket** używa rodzaju **Pocket**. Potwierdź jej aktualne parametry na zwróconej liście operacji.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Skopiuj **model** i **id** zaznaczonej ściany z **geometry_picks**. Możesz też użyć pasującego wiersza ściany z `list_features`. Zastąp poniższe ID; nigdy go nie zgaduj. Nie kopiuj wyświetlanej nazwy **name** do pola ID. Tryb bez okna (headless) nie ma zaznaczania w widoku, więc przed generowaniem użyj listy elementów i sprawdź zamierzoną geometrię.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Przeczytaj każdą pozycję w **findings**: **op**, **move**, **kind**, **message** i **blocks_post**. Uwagi na poziomie programu mogą nie mieć operacji ani ruchu. Pomyślnie zakończone wywołanie narzędzia nie dowodzi, że program jest bezpieczny. Usuń przyczyny uwag blokujących i sprawdź wygenerowany tor nad częścią. Zobacz [Jak czytać odmowę](@/guide/reference/refusals.md).

## 3. Zmień parametr i cofnij turę

Najpierw odczytaj `get_job` i schemat parametrów danego rodzaju operacji. Zanotuj bieżący posuw. W osobnej turze w panelu poproś: „Zmień posuw operacji Pocket floor na 300 mm/min. Nie wprowadzaj żadnych innych zmian. Podaj mi poprzednią i nową wartość.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Sprawdź nową wartość i status nieaktualności. Wybierz **Undo Turn** przy tej zakończonej turze, aby cofnąć jej zmiany razem. Ten przycisk jest dostępny tylko dopóty, dopóki zmiany z tej tury pozostają ostatnimi wpisami w historii. Późniejsza ręczna zmiana wyłącza go; nie oczekuj, że nadpisze późniejszą pracę. Odczytaj zadanie ponownie, aby potwierdzić pierwotny posuw.

W przypadku zewnętrznego agenta `undo` cofa ostatnie polecenie, a nie wskazaną turę czatu. W tym przykładzie z jedną zmianą jedno wywołanie przywraca posuw:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Nie wysyłaj dodatkowo tego wywołania po użyciu **Undo Turn**. Cofnęłoby ono wcześniejsze polecenie. Po zmianie parametru lub cofnięciu wygeneruj i zweryfikuj ponownie za każdym razem, gdy operacja jest nieaktualna.

## 4. Zweryfikuj program i wygeneruj G-kod postprocesorem z potwierdzeniem w panelu

Najpierw wybierz właściwą maszynę i postprocesor dla rzeczywistego sterowania. Na stronach zamocowania i maszyny sprawdź przesuwy osi, narzędzia, oprawki narzędziowe, uchwyty obróbkowe, przesunięcie punktu zerowego i limity. Zmiany maszyny również wymagają zatwierdzenia. Nie używaj wygodnego postprocesora tylko po to, aby usunąć odmowę.

Polecenie w panelu: „Wygeneruj ponownie zadanie i zweryfikuj cały program. Wyjaśnij każdą uwagę. Jeśli weryfikacja się powiedzie, zaproponuj zapisanie bracket.nc z wybranym przeze mnie postprocesorem. Poczekaj na moje potwierdzenie.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Sprawdź wynik **ok** dla całego programu, problemy **gate** i **findings**. Najpierw usuń przyczyny wszystkich uwag blokujących. Następny przykład używa Fanuc tylko wtedy, gdy pasuje on do wybranej maszyny i sterowania; w przeciwnym razie zastąp go nazwą właściwego wbudowanego postprocesora lub ścieżką do pliku .cps.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panel pokazuje **Confirmation required**, narzędzie i jego argumenty. Sprawdź miejsce docelowe i postprocesor. **Allow** zezwala na to żądanie; **Deny** je odrzuca. W działającej aplikacji generowanie postprocesorem zawsze wymaga zatwierdzenia. Zatwierdzenie nie omija bramki postprocesora. Nieaktualna operacja, wcięcie w część, kolizja lub przekroczony limit maszyny nadal powodują odmowę wygenerowania wyniku.

Sprawdź zwrócone ścieżki plików. Obejrzyj program NC w przeglądarce G-kodu i przed skrawaniem sprawdź go na maszynie zgodnie ze zwykłą procedurą warsztatową. Zobacz [Generowanie postprocesorem](@/guide/check-and-post/posting.md).

## Prywatność i rozwiązywanie problemów

Żądania do chmury wysyłają do wybranego dostawcy polecenie, opisy narzędzi oraz treść rozmowy i wyniki narzędzi. Model może odczytywać szczegóły dokumentu za pomocą swoich narzędzi. Używaj dostawcy chmurowego tylko do danych, które wolno Ci do niego wysłać. **Attach selection** trzeba włączyć samodzielnie. **Attach screenshot** jest wyłączone, ponieważ przechwytywanie widoku jest niedostępne. Tryb offline-only decyduje o transmisji z samej aplikacji, a nie o innych programach ani ich aktywności sieciowej.

| Objaw | Co sprawdzić |
|---|---|
| Model nie może wywoływać narzędzi | Dla modelu Ollama bez obsługi narzędzi CamCraft stosuje proponowane zmiany, a Ty potwierdzasz każdą z nich. Wybierz model z obsługą narzędzi, aby uruchamiać je bezpośrednio. |
| Małe okno kontekstu gubi wcześniejsze szczegóły | Pracuj w krótkich turach, po jednej czynności na turę. Poproś ponownie o odczytanie bieżącego zadania obróbkowego z dokumentu i sprawdź odpowiedzi narzędzi. Nie traktuj niepełnej odpowiedzi jako wykonanej zmiany. |
| Błąd odmowy połączenia (connection refused) lub „could not be reached” | Najpierw uruchom lokalne środowisko uruchomieniowe lub nasłuch aplikacji. Sprawdź dokładny host i port. Lokalne ustawienia wstępne w panelu wymagają Ollama na porcie 11434. Mostek MCP używa osobnego portu aplikacji, w tym przewodniku 7777. |
| HTTP 401 lub 403 albo odrzucony klucz | Sprawdź wskazaną zmienną środowiskową lub konto w pęku kluczy, dostęp u dostawcy i ID modelu. Nieaktualny klucz w zmiennej środowiskowej ma pierwszeństwo przed pękiem kluczy. Po zmianie zmiennych środowiskowych, z którymi uruchamiana jest aplikacja, uruchom ją ponownie. Nie wklejaj klucza do rozmowy. |
| „offline-only mode blocks cloud provider” (tryb offline-only blokuje dostawcę chmurowego) | Wybierz lokalne ustawienie wstępne albo odznacz Offline only, jeśli zamierzasz korzystać z chmury. |
| Narzędzie zostaje odrzucone | Przeczytaj podaną przyczynę odmowy i sprawdź bieżący dokument. Nieudane wywołanie narzędzia nie jest udaną zmianą. |
| Agent w działającej aplikacji nie może otworzyć projektu | Otwórz go samodzielnie przez File > Open. Sesje w działającej aplikacji nie pozwalają zastąpić dokumentu za pomocą `open_project`. |

Niektóre narzędzia odczytu, takie jak `list_features`, przyjmują `compact`, aby odpowiedzi były krótkie, a modele lokalne otrzymują mniejszy podstawowy zestaw narzędzi. Ten przewodnik opisuje elementy interfejsu, flagi i narzędzia, które zostały już udostępnione.

<a id="first-check"></a>

## Pierwsze sprawdzenie

W przypadku zewnętrznego klienta najpierw sprawdź w nim status serwera CamCraft i listę narzędzi. Pobranie listy narzędzi (`tools/list`) nie wymaga żądania do modelu ani płatnego wywołania u dostawcy. Jeśli użyjesz polecenia dla agenta, jego dostawca może naliczyć opłatę za tę rozmowę:

> Używaj tylko serwera CamCraft. Wypisz jego narzędzia, a następnie wywołaj `list_operation_types` z `{}`. Podaj dostępne rodzaje operacji. Niczego nie importuj, nie edytuj, nie generuj, nie zapisuj i nie uruchamiaj postprocesora.

Sukces to niepusta lista narzędzi oraz wynik z rodzajami operacji, parametrami i wartościami domyślnymi, a nie tylko informacja od modelu, że się połączył. W trybie dołączonym (attached) wywołaj też `get_job` i porównaj zwrócone zamocowanie z otwartym oknem. To wywołanie tylko odczytuje dane. W trybie bez okna (headless) puste, niezależne zadanie jest czymś normalnym. Żadne z tych sprawdzeń nie dowodzi, że program obróbki jest bezpieczny. W razie niepowodzenia skorzystaj z sekcji [Diagnostyka połączenia](@/guide/automate/mcp.md#connection-diagnostics). W przypadku panelu w aplikacji użyj polecenia tylko do odczytu o bieżącym zadaniu z opisu konfiguracji dostawcy powyżej; konfiguracja zewnętrznego klienta nie konfiguruje AI Chat.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).
