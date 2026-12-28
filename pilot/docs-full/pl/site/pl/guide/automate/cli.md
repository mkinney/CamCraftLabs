+++
title = "Wiersz poleceń"
description = "Przetwarzaj projekty i skrypty bez okna lub wysyłaj wywołania MCP do działającego okna."
weight = 1
aliases = ["guide/cli/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

`camcraft-cli` zwykle działa bez okna (headless): te same polecenia i ta sama bramka postprocesora co w oknie, bez interfejsu użytkownika. Z `--ui` steruje zamiast tego istniejącym oknem. Zbuduj go, jak pokazano w sekcji [Instalacja](@/guide/getting-started/install.md) (kompilacja debug to `target/debug/camcraft-cli`; kompilacja release to `target/release/camcraft-cli`). Poniższe przykłady wyników z trybu bez okna uruchomiono na kompilacji 0.18.0 z tego repozytorium, z katalogu głównego repozytorium, a wyniki są przycięte tam, gdzie to zaznaczono. Wiersze dziennika (ze znacznikami czasu) skrócono do samego komunikatu.

<a id="open-a-file-in-the-window"></a>

## Otwieranie pliku w oknie

Aby otworzyć jeden plik z wiersza poleceń, użyj programu okienkowego `camcraft-ui`. Uruchamia to nowe okno; jest to coś innego niż połączenie `--ui` z istniejącym oknem, opisane poniżej.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Okno przyjmuje pliki `.stl`, `.obj`, `.step`, `.stp`, natywne projekty Solidcraft `.sc` i `.solidcraft` oraz projekty (`.cc` lub starszy plik `.camproj`). Model przechodzi przez zwykłe polecenie importu; projekt przechodzi przez zwykłe polecenie otwierania. Wartość opcji nie jest traktowana jako ścieżka pliku.

Więcej niż jeden plik, nieznane rozszerzenie lub ścieżka, która nie wskazuje pliku, są odrzucane, a komunikat (`open refused: ...`) wymienia odrzuconą pozycję z nazwy. Okno i tak uruchamia się z pustym projektem. Pliki nie są przekazywane do już działającego okna. W macOS działa przekazanie programowi ścieżki otwieranego pliku jako argumentu; zdarzenia plików z `open -a` nie są obsługiwane przez tę metodę przekazywania argumentów przy uruchamianiu.

`camcraft-ui --read-only job.cc` otwiera projekt tylko do odczytu. Używaj tego dla dostarczonego przykładu, projektu zwolnionego do produkcji lub kopii referencyjnej w folderze udostępnionym. Możesz wprowadzać zmiany. Save nie nadpisuje otwartego pliku: otwiera Save As. Wybierz inną ścieżkę, aby zapisać własną kopię i dalej ją edytować. Wybranie otwartego pliku w Save As jest odrzucane. Pasek tytułu pokazuje **(read-only)**, dopóki nie zapiszesz do innego pliku. Plik modelu jest importowany jak zwykle, ponieważ import tworzy nowy projekt. Agent uzyskuje ten sam efekt za pomocą narzędzia MCP `open_project` i `read_only: true`.

## Sterowanie działającym oknem

Najpierw uruchom CamCraft. Tryb `--ui` wysyła do tego okna te same [narzędzia MCP](@/guide/automate/mcp.md). Każde wywołanie działa na własnym dokumencie okna i jego historii cofania: zmiany pojawiają się w tym oknie, a **Ctrl+Z** je cofa. Tryb ten nigdy nie przełącza się zastępczo na osobny dokument bez interfejsu.

Używaj następujących postaci poleceń (to nie jest przechwycone wyjście):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` wyświetla z plików wykrywania identyfikatory procesów, wersje i ścieżki otwartych projektów. Okno, które uległo awarii, może pozostawić nieaktualny plik. Gdy okien jest kilka, wybierz jedno za pomocą `--window` oraz jego identyfikatora procesu lub ścieżki otwartego projektu. `call` przyjmuje nazwę narzędzia MCP i opcjonalny obiekt JSON. Wypisuje odpowiedź narzędzia. `mcp` łączy sesję MCP agenta przez stdio z oknem; nie otwiera kolejnego dokumentu. `script` i `process` nie przyjmują `--ui`.

- Brak działającego okna (lub tylko nieaktualne albo niepotwierdzone pliki łącza): kod wyjścia 3, nic nie zostaje wykonane.
- Kilka okien bez dokonanego wyboru lub nieprawidłowe argumenty: kod wyjścia 2.
- Odrzucone wywołanie narzędzia: kod wyjścia 1.
- Okno zajęte innym poleceniem: kod wyjścia 4. Łącze obsługuje jednego klienta naraz. Gdy łącze zajmuje aktywne polecenie (np. długie `generate`) lub otwarta sesja `--ui mcp`, drugie połączenie `call` lub `mcp` czeka do 5 sekund na uzgodnienie połączenia, wypisuje `is busy with another call (nothing ran)` wraz z identyfikatorem procesu i projektem okna (lub `an unsaved document`) i kończy się kodem 4. Poczekaj na zakończenie aktywnego wywołania i spróbuj ponownie, zamiast ponownie uruchamiać okno lub usuwać pliki łącza.
- Udane wywołanie: kod wyjścia 0.

Wykrywanie korzysta z lokalnego folderu łączy bieżącego użytkownika. Nie udostępniaj znajdujących się w nim plików: zawierają token połączenia. `CAMCRAFT_UI_LINK_DIR` zastępuje ten folder innym. Okno uruchomione z `CAMCRAFT_UI_LINK=off` nie ma łącza.

## Pomoc i wersja

Użyj `camcraft-cli help`, aby wyświetlić listę poleceń, lub dodaj `--help` do polecenia, aby przeczytać opis jego flag bez uruchamiania go. `camcraft-cli --ui --help` opisuje tryb działającego okna. Poniższy starszy zapis z trybu bez interfejsu pokazuje ekran użycia z wersji 0.18.0, a nie pełną bieżącą listę poleceń.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Generowanie i postprocesowanie projektu

`process` wczytuje projekt (`.cc` lub starszy `.camproj`), generuje jego ścieżki narzędzia, wykonuje te same kontrole co Post i, z opcją `-o`, zapisuje program NC. Z opcją `-o` można użyć `--post-option <key=value>`, aby nadpisać jedną opcję skryptu postprocesora; dla kolejnych opcji powtórz ten parametr.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Bez `-o` tylko generuje i weryfikuje, niczego nie zapisując (tu również kod wyjścia 0).

Postprocesor wybiera się za pomocą `--cps`: nazwa wbudowana (z rozróżnianiem wielkości liter, zgodnie z listą w komunikacie błędu poniżej) lub ścieżka do pliku `.cps`.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Eksport zadania symulacji

Zadanie symulacji to wszystko, czego symulacja potrzebuje dla jednego zamocowania: część, półfabrykat, mocowanie przedmiotu, narzędzia i zaplanowana ścieżka narzędzia każdej operacji. Ma postać katalogu `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` wskazuje zamocowanie z nazwy i jest wymagane, gdy projekt ma ich więcej niż jedno. Katalog musi być nowy lub pusty. Ścieżki narzędzia muszą być wygenerowane i aktualne: `sim-job` ich nie generuje. Kody wyjścia: 0 zapisano, 1 odrzucono, 2 błąd użycia.

| Plik | Zawartość |
|---|---|
| `setup.json` | manifest, początek przesunięcia punktu zerowego oraz, dla prostopadłościanu lub walca, analityczny opis półfabrykatu |
| `tools.json` | narzędzia operacji: rodzaj, część skrawająca, chwyt i oprawka oraz pełny kąt wierzchołkowy wiertła (`tip_angle_deg`) |
| `part.stl` | część, obrócona tak, jak jest trzymana w zamocowaniu |
| `stock.stl` | półfabrykat, gdy nie jest prostopadłościanem o bokach równoległych do osi ani pionowym walcem |
| `workholding/NN.stl` | uchwyty obróbkowe zamocowania i stół maszyny |
| `plan/NN.cl` | tor środka freza dla każdej operacji, w kolejności programu |

Wszystkie długości są w milimetrach w układzie zamocowania, łącznie z wysokościami Z planu. Współrzędna programu to współrzędna zamocowania pomniejszona o początek przesunięcia punktu zerowego.

`sim-job` niczego nie zapisuje i podaje przyczynę, gdy zadanie nie może wiernie oddać stanu faktycznego: nieaktualny lub brakujący tor narzędzia, brak półfabrykatu lub części, półfabrykat pozostały po wcześniejszym zamocowaniu, narzędzie inne niż frez walcowo-czołowy, kulisty lub torusowy albo wiertło ze stożkowym wierzchołkiem (wiertło punktowe, wiertło z płaskim czołem, gwintownik i pozostałe narzędzia do otworów są odrzucane), operacja tokarska, na blasze, drutowa, pochylona lub z osią obrotową, wzór rozwijany przez postprocesor albo obrócone lub odwrócone przesunięcie punktu zerowego. Zadanie podaje geometrię i tory. Nie jest dowodem, że w programie nie ma kolizji.

<a id="run-a-script"></a>

## Uruchamianie skryptu

`script` uruchamia zadanie JavaScript (plik `.js` lub `.camscript`) za pośrednictwem funkcji `cam` (typy opisano w `assets/scripts/cam.d.ts`; działający przykład to `assets/scripts/example-batch.js`). Każda zmiana stanu dokumentu przechodzi przez te same polecenia z możliwością cofnięcia co w oknie. `cam.log` zapisuje do dziennika, a odpowiedź ostatniej funkcji wywołanej przez skrypt jest wypisywana jako JSON na stdout.

Import modelu i biblioteki narzędzi (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` wypisuje każdy argument w osobnym wierszu.) `importTools` przyjmuje tryb `"add"`, `"update"` lub `"replace"`, opcjonalnie `holders`, opcjonalnie `format` (`"auto"`, `"camtools"`, `"pathpilot"` lub `"hurco"`) oraz opcjonalnie `units` (`"mm"` lub `"inch"`). `exportTools` również przyjmuje opcjonalnie `format` i `units` (lub rozpoznaje PathPilot `.csv` i Hurco `.TCM` po rozszerzeniu w ścieżce). Eksport do formatu Hurco `.TCM` odrzuca narzędzie, którego oprawka nie podaje długości pomiarowej (takie narzędzie wyeksportuj do `.camtools`). Przed zastąpieniem biblioteki przeczytaj [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md). Ta strona opisuje obsługiwane formaty, numery narzędzi i przypadki odrzucenia importu. Jeśli chcesz zachować bieżącą bibliotekę, przed jej zastąpieniem wyeksportuj kopię.

Generowanie i postprocesowanie projektu (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` bez ścieżki zapisuje, nadpisując plik otwarty przez `cam.load`. Odmawia zapisu i podaje nazwę pliku, gdy ten plik na dysku zmienił się po wczytaniu lub ostatnim zapisie. Mogło go na przykład zapisać drugie okno CamCraft, `git pull` lub współpracownik w folderze udostępnionym. Zapisz pod inną ścieżką albo zastąp plik za pomocą `cam.save(null, { overwrite: true })`.

## Kody wyjścia

| Kod | Znaczenie | Zaobserwowano |
|---|---|---|
| 0 | powodzenie: przebieg się zakończył i, w przypadku `process`, weryfikacja wypadła pomyślnie | wszystkie przebiegi powyżej |
| 1 | odrzucenie lub niepowodzenie: odrzucone postprocesowanie, brakujący plik, nieznana nazwa postprocesora, błąd skryptu | poniżej |
| 2 | błąd użycia: brak polecenia lub nieznane polecenie, brakujący argument, plik skryptu niemożliwy do odczytania albo `--ui` przy kilku oknach i bez `--window` | poniżej |
| 3 | tylko `--ui`: żadne działające okno nie odpowiedziało (lub pliki łącza są nieaktualne albo niepotwierdzone); nic nie zostało wykonane | tryb działającego okna |
| 4 | tylko `--ui`: okno jest zajęte innym wywołaniem; nic nie zostało wykonane | tryb działającego okna |

Komunikaty o odrzuceniu są wypisywane na stderr, a odrzucone postprocesowanie nie zapisuje żadnego pliku. Gdy bramka programu lub ostrzeżenie powoduje odrzucenie postprocesowania, na stdout trafia też jeden wiersz JSON: `reason` (tekst ze stderr) i `findings`. Każde zgłoszenie zawiera `op`, `move`, `kind`, `message` i `blocks_post`, tak jak podaje je narzędzie `verify`; problem z bramki zawiera także `gate_kind`. `kind` ma wartość `null` w przypadku tekstu ze skryptu postprocesora. Odrzucenie zawierające sam tekst, takie jak poniższe, nie wypisuje JSON.

Z opcją `-o` odpowiedź JSON polecenia `process` zawiera `post_findings`: ostrzeżenia z postprocesowania, którego wynik zapisano; niczego one nie blokują. W skrypcie zadania `cam.post` zwraca je jako `findings`, a błąd odrzuconego `cam.post` również zawiera `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

Powyższy wiersz dotyczący argumentu `script` pokazuje bieżący tekst.

W skrypcie powłoki sprawdzaj kod, a nie tekst: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalacja umiejętności agenta

`camcraft-cli --skill <folder|claude|copilot> install` zapisuje umiejętność agenta AI, która uczy obsługi tego wiersza poleceń: tryby, kody wyjścia, przykłady i pełny tekst pomocy. `folder` zapisuje `SKILL.md` w folderze wskazanym przez `--dir`; `claude` zapisuje `.claude/skills/camcraft-cli/SKILL.md` w bieżącym folderze lub, z `--user`, w folderze domowym; `copilot` zapisuje plik `.github/instructions/camcraft-cli.instructions.md`. `--force` zastępuje już istniejący plik umiejętności.

Instalacja odmawia działania, gdy sam podany przez Ciebie folder jest dowiązaniem symbolicznym lub gdy takie dowiązanie występuje gdziekolwiek poniżej niego, w tym także wiszące dowiązanie i punkt połączenia (junction) w Windows, nawet z `--force`. Komunikat diagnostyczny podaje ścieżkę dowiązania. Dowiązanie symboliczne powyżej wskazanego folderu jest dozwolone, np. `/tmp` w macOS. `--force` nadal zastępuje zwykły plik.

## Sprawdzanie programu z postprocesora za pomocą camcraft-sim

`camcraft-sim` to samodzielny program. `camcraft-sim check` wczytuje z powrotem plik G-code z postprocesora i bez okna ocenia go względem półfabrykatu, narzędzi, pliku maszyny i uchwytów obróbkowych. Kod wyjścia to 0, gdy każda kontrola została wykonana i wypadła pomyślnie (wymaga to `--start`), 1 przy błędnych danych wejściowych, 2, gdy kontrola wypadła niepomyślnie (każde zgłoszenie podaje swój wiersz NC), i 3, gdy któraś kontrola nie została oceniona.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` i każde `--fixture` przyjmują prostopadłościan `x0,y0,z0,x1,y1,z1` w mm, w układzie pierwszego przesunięcia punktu zerowego programu. `--tools` przypisuje każdemu numerowi narzędzia jego średnicę w mm, z opcjonalnymi słowami: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` i `holder=<diameter>x<length>`, na przykład `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Kontrola wrzeciona uznaje za błąd każdy ruch posuwem, ruch po łuku lub ruch cyklu, który skrawa półfabrykat, gdy wrzeciono jest zatrzymane (brak `M3` lub `M4` od startu, `M5` albo zmiana narzędzia); przy `--dialect haas` cykl gwintowania `G84` z prędkością obrotową większą od zera sam uruchamia wrzeciono, więc podczas jego ruchów wrzeciono się obraca, a po cyklu jest ponownie zatrzymane (`G84` bez słowa `S` lub z `S0` oraz `G74` nadal liczą się jako skrawanie przy zatrzymanym wrzecionie); `probe` oznacza sondę impulsową, która nie usuwa półfabrykatu, i wyłącza to narzędzie z tej kontroli. Ruch przy zatrzymanym wrzecionie, który przebiega w odległości nie większej niż około dwie komórki siatki półfabrykatu od materiału, ale bez skrawania, które siatka półfabrykatu mogłaby pokazać, jest wskazywany jako nieoceniony. `--wcs G54=x,y,z` podaje pozycję maszynową przesunięcia punktu zerowego, po jednym dla każdego przesunięcia od G54 do G59. Kontrola wymagająca pozycji maszynowej przesunięcia punktu zerowego, którego nie podaje żadne `--wcs`, jest wskazywana jako nieoceniona. Ta pozycja to miejsce, w którym znajduje się nos wrzeciona, gdy jest w punkcie zerowym tego przesunięcia: kontrola dodaje całą długość każdego narzędzia (część skrawającą, chwyt i oprawkę). Narzędzie bez `flute=` lub bez `holder=` jest wskazywane jako nieocenione na modelu maszyny, a także względem krańca przesuwu osi Z, gdy jego wierzchołek nie wychodzi poza górny kraniec przesuwu. Dla pliku maszyny bez modelu URDF każdy wiersz, w którym G28, G30 lub G53 podaje Z, jest wskazywany jako nieoceniony: plik nie podaje krańca przesuwu sań osi Z. `--cell <mm>` ustawia rozmiar komórki siatki półfabrykatu; bez niego rozmiar komórki wynika z najmniejszego narzędzia. `--passive-m 10,11` (lub `M10,M11`) wskazuje maszynowe kody M, które nie poruszają żadnej osi, np. docisk lub drzwi: każdy z nich jest zachowywany i niczym nie porusza. Kod, który czytnik już zna (M0 do M9, M30, M88, M89), oraz M98 i M99 są odrzucane.

**Proste zagłębianie.** Kontrola `entry` czyta każdy prostoliniowy ruch posuwem w dół w półfabrykat. Zgłasza błąd, ze wskazaniem wiersza NC, gdy narzędzie nie ma ostrza w osi lub gdy otwór jest głębszy niż długość ostrzy. Określ narzędzie za pomocą `center-cut` lub `no-center-cut` oraz `flute=` w `--tools`, na przykład `T1=10:flute=20:no-center-cut`; narzędzie `ball` nie wymaga żadnego słowa. Zagłębianie narzędziem, które tego nie określa, jest wskazywane jako nieocenione. Tak samo wskazywane jest zagłębianie przy cienkim dnie, obrzeżu lub ściance, których siatka półfabrykatu nie odróżnia od pustej przestrzeni, gdy narzędzie nie mogłoby go wykonać; mniejsza wartość `--cell` daje dokładniejszy odczyt. Zagłębianie przy indeksowanej osi A lub po przejściu wykonanym przy takiej osi również nie jest oceniane.

Ruch posuwem w dół, który nie jest pionowo prosty, jest czytany tylko w jednym przypadku: gdy jest nachylony do poziomu bardziej stromo niż 30 stopni, a jego narzędzie ma słowo `no-center-cut` lub żadnego z tych dwóch słów. Dla takiego narzędzia nie jest to zagłębianie po rampie i nie jest to też proste zagłębianie. Tam, gdzie wchodzi on w materiał lub zbliża się do niego za bardzo, by siatka półfabrykatu mogła to rozróżnić, jest wskazywany jako nieoceniony, z podaniem wiersza NC. Rampa o kilku stopniach i ruch śrubowy G2 lub G3 nie są czytane, o czym informuje wiersz PASS tej kontroli.

Kontrola musi znać pozycję, z której zaczyna się ruch posuwem wzdłuż Z: X, Y i Z. Bez `--start` nie zna żadnej z tych trzech przed pierwszym ruchem, a także po ruchu G28, G30 lub G53 w przesunięciu punktu zerowego, dla którego nie ma `--wcs`. Oś jest ponownie znana po wierszu G0 lub G1 w G90, który ją podaje, a pozycja jest znana, gdy znane są wszystkie trzy. Wcześniejszy ruch posuwem wzdłuż Z jest wskazywany jako nieoceniony, z podaniem wiersza NC; podaj `--wcs` i `--start` albo zapisz X, Y i Z w ruchach szybkich przed rozpoczęciem zagłębiania. Sonda impulsowa (`probe`), która ruchem posuwowym wchodzi prosto w materiał, również jest wskazywana jako nieoceniona i nie wymaga słowa `center-cut` ani `flute=`.

### Kontrola względem zadania symulacji

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Przy `--job` półfabrykat, narzędzia, uchwyty obróbkowe i przesunięcie punktu zerowego pochodzą z zadania symulacji jednego zamocowania, więc `--stock`, `--tools` i `--fixture` są odrzucane. `--job` przyjmuje także sam projekt `.cc` lub `.camproj`, z `--setup`, gdy projekt ma kilka zamocowań: `camcraft-cli` z tego samego folderu co `camcraft-sim` zapisuje zadanie do folderu tymczasowego, który jest potem usuwany.

Kontrola odrzuca program, który używa innego przesunięcia punktu zerowego niż zadanie albo używa `G10`, `G52` lub `G92`. Nie ocenia tego, czego zadanie nie określa dokładnie, i informuje o tym: półfabrykatu podanego jako siatka, narzędzia bez kompletnej oprawki oraz zadania bez uchwytów obróbkowych lub z niekompletną listą uchwytów (taką listą jest stół maszyny bez modelu uchwytu). Uchwyt, którego siatka nie jest zamknięta, jest oceniany jako jego prostopadłościan otaczający.

Przejścia wiertłem są wyznaczane z uwzględnieniem stożka jego wierzchołka, przy każdym zagłębieniu jego cyklu stałego z łamaniem lub usuwaniem wióra. Przy szybkim ruchu prosto w górę wiertło jest uwzględniane z tym stożkiem, więc wycofanie z otworu nie jest zgłaszane. Przy każdym innym szybkim ruchu uwzględniana jest pełna średnica wiertła aż po sam koniec, więc może zostać zgłoszony materiał, w który wierzchołek by nie trafił, na przykład przy szybkim ruchu z powrotem w dół do wywierconego otworu. Zatrzymane wrzeciono, gdy narzędzie jedynie dotyka wywierconego otworu, nie jest oceniane. Narzędzie bez podanego rodzaju w `tools.json` jest oceniane jako frez walcowo-czołowy, kulisty lub torusowy, a uwaga wskazuje je z nazwy.

Kontrola `entry` działa także dla zadania. Wiertło z zadania skrawa w swojej osi. Dla narzędzia innego rodzaju zadanie tego nie określa, więc jego proste zagłębianie w materiał jest wskazywane jako nieocenione.

Pozytywny wynik **nie** oznacza, że program jest zgodny z zaplanowanymi torami narzędzia z zadania ani że nie narusza części: ani jedno, ani drugie nie jest porównywane.

Starsza symulacja półfabrykatu bez interfejsu na podstawie pliku CLFile to teraz `camcraft-sim cl`. `camcraft-sim cl --help` i `camcraft-sim check --help` wypisują opcje każdego z tych poleceń.

**Dialekty.** `--dialect` przyjmuje jedną z wartości `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` lub `carvera`, albo `--post` pobiera dialekt z postprocesora. Dodano następujące reguły czytnika:

- `P` przy `G84` to przerwa czasowa na dnie gwintowanego otworu w dialekcie FANUC (w milisekundach, czyli w jednostce P jego cykli), w dialekcie Tormach i w dialekcie LinuxCNC (w sekundach). Przerwa czasowa obowiązuje modalnie dla całej serii otworów, tak jak przerwa czasowa w pozostałych cyklach, a sam ruch gwintowania się nie zmienia. Każdy inny dialekt nadal odrzuca `P` przy `G84`, wskazując wiersz. Nazwa `linuxcnc` była wcześniej przypisana do zwykłego czytnika `rs274`. Dzięki temu dialekt LinuxCNC odczytuje cykl gwintowania zapisywany przez `linuxcnc.cps`, a dialekt Tormach odczytuje z powrotem gwintowanie z danych wyjściowych `tormach.cps`.
- `G97` jest odczytywane w dialektach LinuxCNC, Tormach i FANUC, gdzie `S` pozostaje w obr/min, a w pozostałych jest odrzucane, przy czym komunikat podaje jego nazwę. `G92.1` jest odczytywane w dialektach RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG i Carvera, a odrzucane w dialektach FANUC i Haas. Czytnik sprawdza `G92.1` względem pozostałych słów grupy 0 oraz sprawdza blok z dwoma słowami trybu wrzeciona. `G96`, `G92`, `G92.2` i `G92.3` są odrzucane, a komunikat podaje ich nazwę. W Carvera słowa osi w bloku resetu nie powodują ruchu, a blok resetu z jawnym kodem ruchu jest odrzucany. Dlatego preambuła zapisywana przez post LinuxCNC jest odczytywana z powrotem w całości.

**Indeksowana oś A.** `--indexed-a +X` (lub `-X` dla przeciwnego zwrotu) określa, że maszyna ma oś A wokół X, przechodzącą przez Y0 Z0 przesunięcia punktu zerowego, tak jak w operacjach 4. osi w CamCraft. Samo słowo A w bloku (G0, G1 lub bez kodu ruchu) obraca część i nie przemieszcza punktu narzędzia; G91 dodaje do indeksu. Nowy indeks rozpoczyna nową sekcję. `--stock` określa półfabrykat w położeniu A0. Przejścia wykonywane przy indeksie A innym niż 0 są oceniane względem półfabrykatu i reguły oprawki w układzie części (wynik kontroli podaje na przykład "part frame, A90"), a także względem przesuwu osi X, Y i Z według ich słów w programie. Uchwyty obróbkowe i model maszyny nie są dla nich oceniane, a indeksowana sekcja, której przesunięcie punktu zerowego różni się w Y lub Z od przesunięcia półfabrykatu, jest w kontroli półfabrykatu wskazywana jako nieoceniona. Blok, który zawiera słowo A obok X, Y lub Z, słowa łuku, zmiany narzędzia, płaszczyzny, jednostek lub korekcji promienia narzędzia, łuk albo cykl stały przy indeksie innym niż 0, lub jakiekolwiek słowo B lub C, jest odrzucany ze wskazaniem wiersza.

**Model maszyny URDF.** `--machine <file.mch>` odczytuje plik maszyny. Gdy ten plik zawiera `kinematics.default.urdf`, model maszyny jest budowany z pliku URDF, który jest odczytywany z folderu pliku `.mch`, a jego siatki z folderu pliku URDF. Moduł wczytujący przyjmuje człony w postaci prostopadłościanu, walca, kuli oraz siatki STL lub OBJ, przelicza metry na mm, a radiany na stopnie, i ustawia model według liter osi. Brakujący, niemożliwy do odczytania lub nieprawidłowy plik URDF albo siatka powoduje odrzucenie z kodem wyjścia 1 i nigdy nie następuje powrót do modelu generowanego; plik `.mch` bez `urdf` zachowuje model generowany. Kontrola kolizji między elementami samej maszyny działa na bryłach URDF i ocenia każdy ruch jako przeciągnięcie, a wynik kontroli wskazuje pierwszy punkt styku. `travel` z pliku maszyny pozostaje limitem dla programu. Ruch poza ogranicznik połączenia URDF kończy się błędem we wskazanym wierszu jako przekroczenie limitu mechanicznego, a żadna wartość nie jest przycinana do limitu. Limit URDF niezgodny z plikiem maszyny powoduje dodanie uwagi.

## Serwer agenta

`camcraft-cli mcp` uruchamia na stdio serwer Model Context Protocol dla agenta AI; `--connect <host:port>` tworzy mostek do działającego okna uruchomionego z `--mcp-port`. Powyższe przykłady tego nie obejmują.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
