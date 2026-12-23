> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Obsługa SolidCraft i CamCraft za pomocą jednego zewnętrznego agenta

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Jeden zewnętrzny klient MCP, taki jak Claude Code, może w jednej rozmowie połączyć się z obiema aplikacjami desktopowymi. SolidCraft wykonuje część. CamCraft importuje zapisaną geometrię i programuje jej przejścia. Nie jest to wbudowany czat AI programu CamCraft działający jako klient SolidCraft.

Ten przewodnik korzysta z plików lokalnych i dwóch widocznych okien na pulpicie. Kończy się na weryfikacji programowej. Nie uruchamia maszyny ani nie potwierdza bezpieczeństwa obróbki na maszynie. Przykłady poleceń sprawdzono względem kodu źródłowego i pomocy, ale nie wykonano ich jako pełnej sesji z dwiema aplikacjami. Używaj schematów narzędzi z zainstalowanych wersji.

## Połączenie obu okien

Najpierw zainstaluj obie aplikacje desktopowe i odpowiadające im programy CLI. Dodaj programy CLI do `PATH` albo użyj poniżej pełnych ścieżek do ich plików wykonywalnych. Utwórz osobny folder lokalny dla tego przykładu. Folder musi istnieć przed uruchomieniem SolidCraft. Wszędzie poniżej zastąp `/home/USER/cad-cam-demo` jego ścieżką bezwzględną. Nie dawaj agentowi dostępu do całego folderu domowego.

Uruchom aplikacje w osobnych terminalach:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

To dwa różne porty pętli zwrotnej, a nie adresy URL HTTP. Pozostaw je lokalne; nie przekierowuj ich na inny komputer ani nie udostępniaj publicznie. SolidCraft odczytuje token sterujący z pliku, który jego aplikacja zapisuje dla tego portu. Nie kopiuj tokenu do czatu ani do konfiguracji klienta. Informacje o pakietach w piaskownicy i wyszukiwaniu pliku z tokenem znajdziesz w publicznej [dokumentacji MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md).

W przypadku Claude Code scal te wpisy z plikiem `.mcp.json` projektu. Zachowaj wszystkie istniejące wpisy. W razie potrzeby zastąp nazwy plików wykonywalnych pełnymi ścieżkami. W systemie Windows w ścieżkach w JSON zapisuj ukośniki odwrotne jako `\\`.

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

Uruchom ponownie klienta i zatwierdź dwa wpisy serwerów. Każdy serwer po stronie klienta komunikuje się przez MCP za pomocą stdio. Każdy program CLI łączy się mostem z oknem własnej aplikacji. W przypadku innego klienta MCP użyj jego formatu konfiguracji serwera stdio z tymi samymi poleceniami i tablicami argumentów; `.mcp.json` dotyczy wyłącznie Claude Code. Nie rejestruj tych portów jako punktów końcowych Streamable HTTP.

Skorzystaj z listy narzędzi klienta, aby potwierdzić oba połączenia. Poproś SolidCraft o `version {}` i `inspect_design {}`. Poproś CamCraft o `get_job {}`. Przed wprowadzeniem zmian potwierdź, że odpowiedzi opisują właściwe okna. Klient może poprzedzać nazwy narzędzi nazwą serwera. W tym przewodniku **SolidCraft** i **CamCraft** wskazują serwer; nazwy zapisane jako kod to narzędzia publikowane przez każdy serwer, bez prefiksów dodawanych przez klienta.

Bez `--connect` CamCraft tworzy osobny dokument w trybie bez okna. Jego okno nie pokaże tych zmian. Jego serwer działający bez okna zapisuje łącza modeli, ale nie uruchamia mechanizmu śledzenia plików, który działa w oknie.

## Przykład: płyta z jednym otworem przelotowym

Użyj pustych dokumentów przykładowych, a nie istniejącego zadania. Przed rozpoczęciem zapisz wszelkie dotychczasowe prace. Przekaż agentowi:

> Użyj SolidCraft, aby wykonać w milimetrach jedną płytę 40 na 30 na 10 z jednym otworem przelotowym 6 mm w X20 Y15. Zapisz ją lokalnie. Zaimportuj ją do CamCraft i przygotuj jedną operację wiercenia na półwyrobie o z góry dobranym wymiarze. Wygeneruj i zweryfikuj, ale nie uruchamiaj postprocesora. Zapytaj przed zmianami maszyny lub postprocesora. Zatrzymaj się przy każdym błędzie lub nieoczekiwanym wymiarze. Nie wysyłaj zrzutów ekranu ani danych CAD do dostawcy chmurowego bez mojej wyraźnej zgody.

### 1. Wykonanie i zapisanie części w SolidCraft

Sprawdź, czy jednostkami dokumentu SolidCraft są milimetry. Użyj jego narzędzia `describe_command` z `{"id":"solid.box"}` i `{"id":"solid.hole"}`, aby sprawdzić kontrakty zainstalowanych poleceń. Publiczna [dokumentacja modelowania](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) opisuje postać tych poleceń. Wyślij kolejno każdy wiersz do **SolidCraft**:

| Narzędzie | Argumenty |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Prostopadłościan zaczyna się w swoim dolnym narożniku, a nie w środku. Otwór bez `depth` przechodzi na wylot. Sprawdź, czy jest jedna końcowa bryła, czy jej granice sięgają od [0,0,0] do [40,30,10] i czy otwór przechodzi przez górną ścianę. Przed zapisem sprawdź błędy operacji modelowania. Przy zapisie `.sc` pozostaw włączoną natywną pamięć podręczną modelu. Nie traktuj komunikatu narzędzia o powodzeniu jako dowodu poprawności kształtu.

CamCraft odczytuje kontenery `.sc` i `.solidcraft`, ale tylko ich zapisaną w pamięci podręcznej geometrię końcową. Nie odtwarza parametrów, szkiców ani historii operacji SolidCraft. Obecny moduł odczytu wymaga:

- jednej końcowej bryły B-rep, a nie wielu brył, bryły w postaci siatki ani wystąpienia w złożeniu;
- bryły z poziomu głównego projektu, a nie bryły w części składowej. CamCraft odrzuca bryłę z projektu połączonego, z wstawionej kopii lub z przesuniętej części składowej i w komunikacie podaje jej nazwę. Nie stosuje jeszcze położenia części składowej (#6707).
- jednostek dokumentu `mm`, `cm`, `m`, `in` lub `ft` (przy każdej z nich model ma swój rzeczywisty rozmiar);
- prawidłowej pamięci podręcznej, w której skróty SHA-256 dokumentu i danych są zgodne;
- obsługiwanego układu kontenera i pamięci podręcznej oraz kodowania brył `SCBREP05`.

Obecne układy pamięci podręcznej to `solidcraft-model-cache/8` i `solidcraft-model-cache/10`, a ich producentem jest `solidcraft-truck-adapter/4`. Zapis z nowszej wersji SolidCraft może być niezgodny, nawet gdy ma rozszerzenie `.sc`. Przeczytaj komunikat o odrzuceniu; nie obchodź go ani nie zmieniaj rozszerzenia.

Jeśli import natywny zostanie odrzucony, użyj w **SolidCraft** narzędzia `export` z `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Następnie użyj tej ścieżki do pliku STEP przy imporcie i łączeniu w CamCraft opisanych poniżej. Gdy projekt ma inne bryły, wyeksportuj tylko zamierzoną część; użyj filtra eksportu `bodies` w SolidCraft z rzeczywistymi nazwami brył. STEP służy do przekazania geometrii, nie przenosi parametrów ani historii między aplikacjami. Kopia STEP projektu z częściami składowymi (projektem połączonym, wstawioną kopią lub przesuniętą częścią składową) jest złożeniowym plikiem STEP. CamCraft odrzuca go, podając nazwę w komunikacie, gdy złożenie przesuwa, obraca lub powtarza część, ponieważ nie stosuje jeszcze położeń w złożeniu (#6707).

### 2. Import i sprawdzenie łącza w CamCraft

Wyślij te wywołania do **CamCraft**. Gdy pojawi się monit w oknie, zezwól na odczyt dokładnie tego jednego pliku:

| Narzędzie | Argumenty |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Import z pliku od razu tworzy łącze do modelu. W `get_job` sprawdź `models[].source`: zapisane są tam `path` i `sha256`. Potwierdź w oknie wymiary i orientację. Nazwa używana już przez model powoduje aktualizację tego modelu, więc nie używaj ponownie nazwy `Plate` dla niezwiązanej części.

Aby jawnie utworzyć łącze dla istniejącego modelu, użyj w **CamCraft** narzędzia `set_model_link` z `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Zapisuje ono skrót bieżącego pliku; **nie** importuje pliku. Jeśli geometria się różni, przed ustawieniem łącza zsynchronizuj ją za pomocą `import_model`. Aby zakończyć śledzenie, użyj `{"model":"Plate","path":null}` z tym samym narzędziem. `set_model_link` znajduje się w rejestrze składanym przez `tools.rs::all()`. `LinkWatch` to wewnętrzna usługa okna, a nie narzędzie MCP do wywoływania.

### 3. Utworzenie operacji wiercenia w CamCraft

Ten przykład zaczyna się od półwyrobu, który ma już wymiary zewnętrznego prostopadłościanu płyty. Nie obejmuje frezowania planowego półfabrykatu ani frezowania jego obrysu zewnętrznego. Najpierw sprawdź i ręcznie zatwierdź wybór przykładowej maszyny. To szablon programowy, a nie potwierdzona definicja Twojej fizycznej maszyny.

| Narzędzie | Argumenty |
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

Potwierdź, że `DR-0600` w zainstalowanym katalogu to wiertło 6 mm. Przed generowaniem sprawdź jego zasięg, oprawkę narzędziową, posuwy, prędkość obrotową wrzeciona, współrzędne otworu, głębokości, wyjście na wylot, półfabrykat i układ współrzędnych obrabianego przedmiotu. Układ współrzędnych obrabianego przedmiotu znajduje się tutaj w górnym narożniku płyty. `detect_holes` wypełnia istniejącą operację wiercenia, wytaczania lub gwintowania; jego argumentem jest `name` operacji, a nie model. Sprawdź, czy znalazło dokładnie zamierzony otwór. Nie kontynuuj, gdy lista otworów jest pusta lub nieoczekiwana.

W przypadku części z kieszeniami zamiast tego `detect_pockets` w **CamCraft** z `{"model":"Plate"}` wyświetla rozpoznane kieszenie i rowki bez tworzenia operacji. Po ich sprawdzeniu wywołaj to narzędzie, podając zwrócony `index` elementu jako `create`, zgodne `tool` z dokumentu oraz `name` operacji. Na przykład `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` jest prawidłowe dopiero po dodaniu tego narzędzia i potwierdzeniu elementu 0. Płyta z otworem przelotowym nie wymaga operacji obróbki kieszeni. Rozpoznawanie opiera się na geometrii i nie gwarantuje, że każdy element CAD odpowiada operacji CAM.

### 4. Generowanie, weryfikacja i zapis w CamCraft

| Narzędzie | Argumenty |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Przeczytaj każdą uwagę z generowania i każde ustalenie weryfikacji. `verify` zwraca `ok`, `held_by`, ustalenia dotyczące operacji oraz `gate` na poziomie programu. Udana wymiana MCP nie oznacza zaliczonej weryfikacji. Zatrzymaj się przy odmowie, nieaktualnym torze, blokującym ostrzeżeniu lub niezaliczonej bramce. Usuń przyczynę i zweryfikuj ponownie; nie usuwaj zabezpieczenia, aby uzyskać zaliczenie. Gdy pojawi się monit, zatwierdź zapis projektu. Przechowuj zapisany projekt `.cc` oddzielnie od pliku CAD.

## Zmiana pliku CAD bez niezauważonej zmiany programu

Zapisz w SolidCraft zamierzoną zmianę geometrii pod tą samą ścieżką `.sc`. W wariancie zastępczym ze STEP ponownie wyeksportuj STEP pod tą samą połączoną ścieżką STEP; sam zapis `.sc` nie zmienia tego pliku STEP.

Gdy projekt CamCraft jest otwarty w oknie aplikacji na pulpicie, `LinkWatch` sprawdza powiązane pliki mniej więcej raz na sekundę. Skrót pliku sprawdza po zmianie rozmiaru lub czasu modyfikacji. Nowy SHA-256 dodaje do kolejki ponowny import pod tą samą nazwą modelu przez `UpdateModel`. Operacje, których to dotyczy, otrzymują stan **Stale**; półfabrykat utworzony z tego modelu również się aktualizuje. Nic samo się nie generuje ponownie ani nie jest przetwarzane przez postprocesor. Gdy brakuje pliku źródłowego lub nie można go odczytać, stary model pozostaje na miejscu, a problem jest zgłaszany. Przed dalszą pracą poczekaj na zakończenie importu i sprawdź stan modelu i operacji za pomocą `get_job`.

Po edycji otworu sprawdź ponownie wybrane elementy i jeszcze raz uruchom `detect_holes`. Po edycji kieszeni ponownie przejrzyj wynik `detect_pockets` oraz sprawdź geometrię i głębokości jej operacji. Następnie wyraźnie zleć ponowne generowanie i weryfikację. CamCraft w trybie bez okna nie ma automatycznego obserwatora plików: samodzielnie powtórz `import_model` z tą samą nazwą modelu. Ścieżki bezwzględne pozwalają uniknąć niejednoznaczności; łącza względne utworzone w oknie są rozwiązywane względem folderu zapisanego projektu.

## Wybory ścian podążają za nazwami z SolidCraft

Projekt SolidCraft `.sc` (format pamięci podręcznej modelu 10) przechowuje obok fasetek modelu nazwę każdej ściany nadaną w SolidCraft. Plik w formacie 10, którego nazwy nie pasują do fasetek, jest importowany jak dotychczas, z jedną uwagą.

Przy ponownym imporcie modelu wybór ściany lub płata w operacji podąża za swoją ścianą według nazwy z SolidCraft. Wybór podąża tylko wtedy, gdy nazwy nie pozostawiają wątpliwości: dokładnie jedna nowa ściana tego samego rodzaju ma te same nazwy. To przeniesienie wyboru jest częścią kroku cofania aktualizacji.

Operacja z przeniesionym wyborem otrzymuje wiersz przeglądu. Wiersz przeglądu wstrzymuje postprocesowanie, dopóki nie oznaczysz operacji jako sprawdzonej. Każdy wybór, który nie może podążyć za ścianą, jest wymieniony w komunikacie o ponownym imporcie i w kluczu `picks` wyniku `import_model`. Wybierz te ściany ponownie. Plik projektu zapisuje rekord ścian źródłowych modelu pod opcjonalnym kluczem `source_faces`.

## Cofanie, zatwierdzanie i granice prywatności

- **Dwa stosy cofania:** `undo {}` w CamCraft zmienia tylko historię CamCraft. `undo {}` w SolidCraft zmienia tylko historię SolidCraft. Rozmowa nie jest transakcją rozproszoną. **Undo Turn** w AI Chat programu CamCraft nie cofa zmian wprowadzonych w SolidCraft przez zewnętrznego klienta. Przed cofnięciem sprawdź obie aplikacje; człowiek mógł coś edytować między wywołaniami agenta.
- **Pliki są oddzielne:** cofnięcie importu nie cofa zapisu w SolidCraft. Po cofnięciu obserwator w oknie nie stosuje od razu ponownie tego samego skrótu pliku; kolejna zmiana pliku może wywołać następny import. Jeśli przywrócona geometria CAD ma być zamierzonym stanem wspólnym, zapisz ją wyraźnie.
- **Ręczne potwierdzanie:** pozostaw włączone mechanizmy zatwierdzania w zewnętrznym kliencie. Wymagaj wyraźnego potwierdzenia dla `post`, `load_machine` i `edit_machine`, z widocznymi dokładnymi argumentami. Bramka działającego okna CamCraft nigdy nie zatwierdza tych wywołań automatycznie. Zmiany plików i limitów również mogą wymagać potwierdzenia. Gdy wywołanie objęte bramką trafia do działającego okna, CamCraft otwiera w oknie CamCraft okno dialogowe `"Approve <tool>?"` i odrzuca wywołanie, dopóki go tam nie zatwierdzisz, po czym klient musi ponownie wysłać to samo wywołanie z tymi samymi argumentami (jeśli otwarte jest inne okno dialogowe CamCraft, najpierw je zamknij i spróbuj ponownie). Serwer działający bez okna nie zapewnia tego interfejsu zatwierdzania w oknie; nie zakładaj, że go zapewnia. W tym przewodniku nie ma wywołania `post`. Przed każdym późniejszym postprocesowaniem człowiek musi potwierdzić maszynę, sterowanie, postprocesor, mocowanie przedmiotu, narzędzia, przesunięcia punktu zerowego i korekcje narzędzi oraz ścieżkę wyjściową. Weryfikacja programowa nie może certyfikować maszyny.
- **Prywatność w chmurze:** lokalne połączenie MCP nie sprawia, że zewnętrzny agent jest lokalny. Argumenty i odpowiedzi narzędzi mogą przesyłać do dostawcy jego modelu parametry CAD, nazwy, wymiary, ścieżki plików i zrzuty ekranu. Przed użyciem modelu w chmurze uzyskaj wyraźną zgodę na przekazanie tych danych. W przeciwnym razie użyj rzeczywiście lokalnego, działającego offline agenta i modelu. Sprawdź własne ustawienia sieci, rejestrowania i przechowywania danych tego klienta. Pliki przekazywane z CAD przechowuj na dysku lokalnym; nie wklejaj ich surowych bajtów do rozmowy.
- **Bramka prywatności nie jest dziedziczona:** ustawienie `ai_offline_only` w aplikacji CamCraft, przełączniki zaznaczenia i zrzutów ekranu oraz limity odpowiedzi dostawców nie sterują zewnętrznym klientem. Nie zakładaj, że CamCraft usuwa bloki obrazów lub egzekwuje proponowaną zasadę dotyczącą chmury dla poszczególnych serwerów. Wyłącz w zewnętrznym kliencie narzędzia zwracające obrazy, chyba że zostały zatwierdzone. Sprawdzaj także wywołania tylko do odczytu: odczyt projektu może go ujawnić, nawet jeśli żaden plik się nie zmienia.

## Źródła i dalsza lektura

Kontrakty CamCraft sprawdzone na `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Rejestr i schematy narzędzi](../../crates/app/src/mcp/tools.rs), jego [narzędzie łączy modeli](../../crates/app/src/mcp/model_link_tools.rs) oraz [wygenerowany opis narzędzi](../agents/mcp-tools.md).
- [Mostek CLI](../../crates/app/src/mcp/bridge.rs), [opcje uruchamiania](start-options.md) i [bramka zatwierdzania na żywo](../../crates/app/src/mcp/live.rs).
- [Natywny czytnik SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [ograniczenia pamięci podręcznej](../../crates/kernel/src/solidcraft/cache.rs) i [obserwator łączy w oknie](../../crates/ui/src/model_link_watch.rs).

Publiczna dokumentacja MCP i opis modelowania SolidCraft są podlinkowane powyżej w wersji `69ac4646de58dc64befd804157e95120a1622803`. Przeczytaj je, aby poznać zmiany w zainstalowanej wersji. Są to odniesienia dotyczące interfejsów, a nie dowód, że ten przewodnik został wykonany w obu aplikacjach.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
