+++
title = "Rozwiązywanie problemów"
description = "Znajdź wyświetlony komunikat, dowiedz się, co oznacza i jak usunąć problem."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Ta strona jest uporządkowana według tego, co widzisz. Znajdź komunikat (lub jego początek; części w nawiasach ostrych są zastępowane Twoją operacją, narzędziem lub liczbami), przeczytaj, co oznacza, a następnie zastosuj rozwiązanie. Reguły stojące za odmowami opisano w rozdziale [Jak czytać odmowę](@/guide/reference/refusals.md).

## Aplikacja nie otwiera okna

### `no GPU adapter could render to this window`

**Znaczenie.** CamCraft rysuje za pomocą karty graficznej, a żaden z wypróbowanych adapterów nie mógł wyświetlić obrazu w oknie. W dalszej części komunikatu wymieniono, co wypróbowano i co pominięto.

**Przyczyny.** Stary lub brakujący sterownik graficzny; pulpit zdalny lub maszyna wirtualna bez GPU; sterownik, który działa tylko z jednym backendem graficznym.

**Rozwiązanie.**
1. Zaktualizuj sterownik graficzny i ponownie uruchom aplikację.
2. Wybierz backend: uruchom CamCraft z opcją `--gpu-backend dx12`, `metal`, `vulkan` lub `gl` albo ustaw zmienną środowiskową `CAMCRAFT_GPU_BACKEND` na jedną z tych wartości. Opcja wiersza poleceń ma pierwszeństwo przed zmienną.
3. Jeśli wybierana jest niewłaściwa karta, wskaż właściwą za pomocą `--gpu <part of its name>` (lub `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Znaczenie.** Żądany backend nie jest jednym z czterech obsługiwanych. CamCraft odrzuca go, wymieniając jego nazwę w komunikacie, zamiast po cichu wybrać inny.

**Rozwiązanie.** Popraw pisownię w `--gpu-backend` lub `CAMCRAFT_GPU_BACKEND`. Opcja bez wartości (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) jest odrzucana w ten sam sposób: podaj jej wartość.

## Pulpit zawiesza się lub uruchamia ponownie po otwarciu CamCraft (Linux, dwa GPU)

**Znaczenie.** Masz więcej niż jedną kartę graficzną, a CamCraft narysował okno na karcie dedykowanej, do której nie jest podłączony żaden monitor, podczas gdy monitory są podłączone do drugiej karty (często tej wbudowanej w procesor). Niektóre pulpity Wayland nie potrafią pobrać obrazu z karty, która nie obsługuje żadnego monitora. Zaobserwowano to w KDE Plasma 6.8 z kartą Intel Arc w komputerze stacjonarnym: pulpit zapisuje w dzienniku `Vulkan device lost` i może ulec awarii, co zamyka wszystkie otwarte okna. Inne programy na tej samej karcie powodują to samo, na przykład `vkcube`, więc przyczyną są pulpit i sterownik graficzny, a nie CamCraft.

Dziennik (`camcraft.log`) informuje, której karty użyto. Jeśli dostępna była druga karta, zawiera też wiersz zaczynający się od `gpu: drawing on the discrete`.

**Rozwiązanie.** Wybierz kartę, do której podłączone są monitory:
1. Uruchom CamCraft z opcją `--gpu <part of its name>`, na przykład `--gpu "UHD Graphics 630"`, albo ustaw `CAMCRAFT_GPU` na ten sam tekst. Nazwy znajdują się w wierszach `gpu: seen` dziennika.
2. Możesz też uruchomić go przez X11 zamiast Wayland, co pozwala nadal korzystać z karty dedykowanej: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## Obliczenia GPU przełączają się na CPU

W dzienniku może pojawić się `uncaptured GPU error` lub `GPU compute device lost`. Współdzielone urządzenie obliczeniowe pozostaje wtedy wyłączone do końca działania procesu. CamCraft zachowuje przyczynę pierwszej awarii, zapisuje ją w dzienniku jeden raz i w dalszych obliczeniach skrawania półfabrykatu korzysta ze ścieżki CPU. Nie tworzy wielokrotnie od nowa urządzenia obliczeniowego, które uległo awarii.

Aby uruchomić program z wyłączonymi obliczeniami GPU, ustaw `CAMCRAFT_GPU_COMPUTE=off` przed uruchomieniem CamCraft. Nie wybiera to adaptera, który rysuje okno. Przełączenie obliczeń na CPU nie usuwa skutków każdej awarii sterownika graficznego: jeśli okno nie może być renderowane, wykonaj opisane wyżej kroki rozwiązywania problemów z oknem. Przełączenie na CPU nie omija weryfikacji ani nie stanowi o bezpieczeństwie maszyny.

## Postprocesowanie

Wszystkie te komunikaty pojawiają się w oknie **Post refused**; nic nie zostało zapisane do pliku.

### `no operations to post`

**Znaczenie.** Dokument nie zawiera żadnej operacji do zapisania.

**Rozwiązanie.** Dodaj operację, wygeneruj ją i ponownie uruchom postprocesor.

### `no operations to post: every operation is suppressed`

**Znaczenie.** Operacje istnieją, ale każda z nich jest wyłączona, więc program byłby pusty.

**Rozwiązanie.** Włącz ponownie wstrzymane operacje, które powinny znaleźć się w programie.

### `<operation>: no toolpath yet - generate it first`

**Znaczenie.** Operacja nigdy nie została wygenerowana, więc nie ma czego przetworzyć postprocesorem.

**Rozwiązanie.** Zaznacz operację i kliknij **Generate**, a następnie ponownie uruchom postprocesor.

### `<operation>: inputs moved since generation - regenerate before posting`

**Znaczenie.** Ścieżka narzędzia tej operacji jest nieaktualna. Po jej wygenerowaniu zmienił się model, półfabrykat, narzędzie, przesunięcie punktu zerowego lub ustawienia samej operacji. Strona operacji pokazuje ten sam stan jako `Stale` wraz z jego przyczyną.

**Rozwiązanie.** Zaznacz operację i kliknij **Generate**. Aby znaleźć wszystkie nieaktualne operacje, poszukaj oznaczenia `Stale` na stronach operacji. Narzędzie o tej samej nazwie wczytane z pliku biblioteki narzędzi również powoduje, że korzystające z niego operacje stają się nieaktualne: wygeneruj je ponownie.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Znaczenie.** Narzędzie, z którym utworzono operację, zostało usunięte, nie jest już narzędziem albo nie może wykonywać przejść w operacji tego rodzaju (komunikat podaje, czego wymaga operacja). Ponowne generowanie by nie pomogło, więc postprocesowanie jest zablokowane, a komunikat o blokadzie wymienia nazwę.

**Rozwiązanie.** Otwórz operację, wybierz odpowiednie narzędzie na jej karcie Geometry (lub dodaj narzędzie ponownie) i jeszcze raz użyj **Generate**.

### `<operation>: tool <n> is not in the library`

**Znaczenie.** Numer narzędzia tej operacji nie występuje w bibliotece narzędzi dokumentu.

**Rozwiązanie.** Dodaj narzędzie lub wybierz inne dla tej operacji, a następnie wygeneruj ją ponownie.

### `post blocked - <operation>: <n> warning(s): ...`

**Znaczenie.** Kontrole samej operacji wykryły w jej ścieżce narzędzia coś niebezpiecznego. Oznaczone ruchy są zaznaczone w oknie widoku. Poniższe wiersze wyjaśniają typowe ostrzeżenia.

**Rozwiązanie.** Przeczytaj ostrzeżenia, popraw ustawienie lub geometrię wskazane w każdym z nich i wygeneruj operację ponownie.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Znaczenie.** Symulacja całego programu wykryła materiał usunięty z części w pewnej liczbie komórek siatki; podana jest największa głębokość i jej miejsce.

**Przyczyny.** Zbyt mały lub ujemny naddatek; narzędzie zbyt duże dla naroża; półfabrykat lub model błędnie położone względem siebie; ścieżka narzędzia wcześniejszej operacji, której przejście wcina się w wykończoną powierzchnię.

**Rozwiązanie.**
1. Uruchom **Simulate** i **Deviate**, aby zobaczyć, gdzie to występuje.
2. Popraw operację, która wykonuje tam przejście (sprawdź jej naddatek, narzędzie i głębokości), i wygeneruj ją ponownie.
3. Ponownie uruchom postprocesor.

### `stock sim did not judge this program: ...`

**Znaczenie.** Symulacja półfabrykatu nie mogła sprawdzić programu, więc CamCraft nie może stwierdzić, że jest bezpieczny. Jeśli operacji nie obejmuje też żadna inna kontrola, postprocesowanie zostaje odrzucone, zamiast przepuścić program bez oceny.

**Rozwiązanie.** Przeczytaj przyczynę po dwukropku. Typowe przyczyny to brak półfabrykatu (zobacz punkt `no stock yet` poniżej) lub operacja bez aktualnego wyniku: ustaw półfabrykat, wygeneruj ponownie wymienione operacje i jeszcze raz uruchom postprocesor.

### `<operation> carries no generator-time verify verdict`

**Znaczenie.** Ścieżkę narzędzia tej operacji wygenerowano bez kontroli bezpieczeństwa wykonywanej podczas generowania, więc nic jej nie oceniło.

**Rozwiązanie.** Wygeneruj operację ponownie.

## Operacje stają się nieaktualne po aktualizacji

Nowa wersja programu może naprawiać błąd w generatorze ścieżek narzędzia. Gdy taka poprawka zmienia ścieżkę narzędzia, każda zapisana w pamięci podręcznej ścieżka, którą projekt zachował przed poprawką, jest jednorazowo odczytywana jako nieaktualna. Przed uruchomieniem postprocesora wygeneruj te operacje ponownie. Dzięki temu stary błędny ruch nigdy nie zostanie po cichu przetworzony przez postprocesor.

## Ostrzeżenia weryfikacji (kolizje)

Są one wyświetlane na stronie operacji i w oknie widoku oraz blokują postprocesowanie.

### `shank/holder at move <n> collides with the uncut stock` (lub `... the part or an island`)

**Znaczenie.** Chwyt lub oprawka narzędzia wchodzi w materiał podczas tego ruchu: narzędzie jest za krótkie na tę głębokość albo oprawka jest za szeroka na dostępne miejsce.

**Rozwiązanie.** Użyj dłuższego narzędzia lub większego wysięgu (**Tools**, oprawka i długość narzędzia), smuklejszej oprawki albo mniejszego zagłębienia na przejście i wygeneruj operację ponownie.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Znaczenie.** Oprawka zbliża się do części lub nieobrobionego półfabrykatu na odległość mniejszą niż jej odstęp bezpieczeństwa.

**Rozwiązanie.** Tak samo jak wyżej: większy wysięg lub mniejsza oprawka.

Symulacja NC programu zewnętrznego (programu, którego nie wygenerował CamCraft) również uwzględnia narzędzie tak, jak jest zamontowane: jego wysięg, narysowaną szyjkę i korpus oprawki, oceniane względem części, a nie jako zwykły walec. Dlatego kołnierz oprawki, który w takim programie uderza w część, jest zgłaszany w symulacji jako wykryty problem z korpusem i nie przechodzi po cichu.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Znaczenie.** Ruch szybki przebiegałby przez półfabrykat zamiast nad nim. Ruch przebiega poniżej płaszczyzny odstępu bezpieczeństwa albo na tej płaszczyźnie, a sama płaszczyzna znajduje się wewnątrz półfabrykatu. W drugim przypadku operacja ma też uwagę `Clearance in stock: ...` z podanymi wysokościami.

**Rozwiązanie.** Podnieś wysokość odstępu bezpieczeństwa na karcie Heights operacji do góry półfabrykatu lub wyżej i wygeneruj operację ponownie. Splanowanie półfabrykatu w dół we wcześniejszej operacji nie naprawia płaszczyzny odstępu bezpieczeństwa leżącej wewnątrz półfabrykatu: pierwszy ruch operacji nadal musi omijać półfabrykat w takim stanie, w jakim był na początku (zobacz punkt o pierwszym ruchu szybkim poniżej).

Symulacja NC programu z postprocesora lub zewnętrznego wykonuje przejścia w półfabrykacie w kolejności programu i ocenia każdy szybki ruch względem półfabrykatu, który pozostawiają wcześniejsze ruchy, więc szybki ruch w półfabrykat, w którym nie wykonano jeszcze przejścia, również jest tam wykrywany. Szybki ruch, do którego sprawdzenie nie mogło dotrzeć w ramach swojego limitu, ma komunikat "rapid move <n> was not judged (station budget spent)". To nie oznacza wyniku pozytywnego.

### `tool meets the part on rapid move <n>`

**Znaczenie.** Narzędzie, jego chwyt lub oprawka dotyka gotowej części podczas szybkiego ruchu. Może to być podniesienie lub opuszczenie, a nie tylko przejazd w bok. To nie jest powyższy komunikat o półfabrykacie: płaszczyzna odstępu bezpieczeństwa może być prawidłowa. Diagnostyka pokazuje szybkie ruchy kolidujące z częścią w osobnej grupie, oddzielnie od ruchów kolidujących z półfabrykatem, każdy z numerem ruchu. MCP `verify` zgłasza rodzaj `rapid_in_part`. Takie wykrycie blokuje postprocessing.

**Rozwiązanie.** Zaznacz wskazany ruch w oknie widoku. Odsuń wejście lub ruch łączący od części, zwiększ wysokość powrotu lub odstępu bezpieczeństwa albo użyj krótszego lub smuklejszego zespołu narzędzia. Następnie wygeneruj ponownie.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Znaczenie.** Po wymianie narzędzia maszyna nie wie, gdzie nad stołem stoi narzędzie. Najpierw przesuwa je w górę lub w dół na wysokość odstępu bezpieczeństwa, a następnie na tej wysokości przemieszcza je w bok do początku operacji. Ten ruch może przejść nad dowolną częścią półfabrykatu lub dowolnym uchwytem obróbkowym. (Postprocesor Haas zamiast tego przechodzi w górę na bezpieczną wysokość maszyny, jeśli plik maszyny ją podaje, i opuszcza narzędzie na początku operacji. Sprawdzenie jest takie samo.) W tym przypadku wysokość odstępu bezpieczeństwa `Z<h>` jest mniejsza niż wysokość góry półfabrykatu lub uchwytu obróbkowego (`Z<t>`), więc ruch mógłby w nie uderzyć. Sprawdzenie uwzględnia cały półfabrykat w stanie początkowym i każdy uchwyt obróbkowy w zamocowaniu, gdziekolwiek się znajdują, ponieważ nie wiadomo, skąd przychodzi narzędzie. W operacji pochylonej (3+2) wysokości są mierzone wzdłuż pochylonego narzędzia, od początku układu pochylonej płaszczyzny.

**Rozwiązanie.** Na karcie Heights operacji ustaw wysokość odstępu bezpieczeństwa powyżej `Z<t>` i wygeneruj ponownie. Dotyczy to również operacji w kieszeni, w której wcześniejsza operacja wykonała już przejścia: jej wysokość odstępu bezpieczeństwa musi nadal być powyżej góry półfabrykatu w stanie początkowym oraz góry każdego uchwytu obróbkowego.

Postprocessing i **Verify** wykonują to sprawdzenie ponownie względem uchwytów obróbkowych i półfabrykatu w ich obecnym stanie, bez ponownego generowania. Uchwyt obróbkowy dodany lub podwyższony po Generate zostanie wykryty przy postprocessingu, a uchwyt obróbkowy odsunięty z drogi pierwszego ruchu przestaje wstrzymywać postprocessing. Jeśli tego nowego odczytu nie da się dokończyć lub nie może on ocenić stołu maszyny, pozostają werdykty z ostatniego Generate, o czym informuje wiersz postprocesora. Strona operacji pokazuje werdykt z ostatniego Generate, dopóki operacja nie zostanie wygenerowana ponownie.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Znaczenie.** To samo sprawdzenie co w punkcie powyżej, w operacji pochylonej (3+2). Wysokości są mierzone wzdłuż pochylonego narzędzia. `<h>` to wysokość odstępu bezpieczeństwa ustawiona w operacji, a `<t>` to najwyższy naroż półfabrykatu lub uchwytu obróbkowego, mierzony w ten sam sposób. Najwyższy naroż znajduje się po stronie, którą pochylenie unosi, więc może być wyżej niż góra półfabrykatu ustawionego pionowo.

**Rozwiązanie.** Na karcie Heights operacji zwiększ wysokość odstępu bezpieczeństwa o co najmniej `<d>` mm i wygeneruj ponownie.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Znaczenie.** Narzędzie, oprawka lub szybki ruch uderza w imadło, docisk lub inny uchwyt obróbkowy w zamocowaniu. Sprawdzenie uwzględnia narzędzie tak, jak jest zamontowane: wysięg, narysowaną szyjkę i korpus oprawki. Symulacja NC programu z postprocesora ocenia ten sam zamontowany kształt względem uchwytów obróbkowych.

**Rozwiązanie.** Przesuń uchwyt obróbkowy lub zmień jego wymiary na stronie Fixtures zamocowania albo zmień operację tak, aby go omijała (dłuższe narzędzie, inne dojście), i wygeneruj ponownie.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Znaczenie.** Zamocowanie ma elementy mocujące przedmiot, a sprawdzenie uchwytów wykonano bez obudowy wrzeciona, ponieważ plik maszyny nie podaje jej wymiarów (albo nie zamontowano żadnej maszyny: wiersz brzmi wtedy "no machine is mounted"). Sprawdzono narzędzie, chwyt i oprawkę. CamCraft nigdy nie zakłada wymiarów obudowy. Ten wiersz pojawia się zarówno w raporcie weryfikacji, jak i w symulacji NC. Oznacza on „nie oceniono”, a nie wynik pozytywny.

**Rozwiązanie.** Podaj średnicę i długość korpusu wrzeciona na głowicy maszyny (`body_diameter` i `body_length` w pliku `.mch`) albo zamontuj maszynę, która je podaje, i zweryfikuj ponownie. Do tego czasu sprawdzaj na maszynie odstęp bezpieczeństwa między obudową wrzeciona a mocowaniem przedmiotu.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Znaczenie.** Zamocowanie ma elementy mocujące przedmiot, a plik maszyny podaje tylko końcówkę wrzeciona (`body_nose_only: true`). Sprawdzenie uchwytów oceniło narzędzie, chwyt, oprawkę i końcówkę, ale nie szerszą głowicę wrzeciona powyżej końcówki. Ten wiersz dają pliki Tormach PCNC 770 i PCNC 1100: Tormach publikuje wymiary ich końcówki, ale nie pełny kształt głowicy. Oznacza on „nie oceniono”, a nie wynik pozytywny.

**Rozwiązanie.** Sprawdź na maszynie odstęp bezpieczeństwa między głowicą wrzeciona a wysokim mocowaniem przedmiotu. Jeśli znasz kształt swojej głowicy, podaj we własnej kopii pliku maszyny bryłę, która ją obejmuje, i usuń `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Znaczenie.** Weryfikator Envelope sprawdził pod kątem wcięć w bryłę modelu prostoliniowe ruchy skrawające z pionową osią narzędzia, wykonywane płaskim frezem trzpieniowym lub frezem z promieniem naroża (ruchy po łuku lub z pochyloną osią narzędzia są zawsze z ostrożności traktowane jako wcięcia), ale nie zmierzył materiału półfabrykatu pozostałego po tych frezach. Mierzy go dla 3D Finish Waterline przy podanej dla tej operacji wartości Stepdown (głębokość skrawania); to ostrzeżenie nadal pojawia się tam, gdy model ma więcej ścian, niż obejmuje próbkowanie, albo ścianę skierowaną w dół w zakresie poziomów. MCP `verify` zgłasza to jako rodzaj `rest_unjudged`.

**Rozwiązanie.** Ponieważ niezmierzony pozostały materiał półfabrykatu nigdy nie jest traktowany jako zero, to ostrzeżenie wstrzymuje postprocessing. W operacjach obróbki wykańczającej Envelope użyj freza kulkowego albo przed postprocessingiem sprawdź tryb operacji i rodzaj narzędzia.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Znaczenie.** Operacja 3D Finish Waterline z płaskim frezem trzpieniowym lub frezem z promieniem naroża pozostawia materiał półfabrykatu, do którego frez nie może dotrzeć: ustawiony tak, aby dotykać tam modelu, wciąłby się w sąsiednią ścianę. Zwykłą przyczyną jest wewnętrzny naroż o promieniu mniejszym niż promień narzędzia. Liczba to największa ilość pozostawionego materiału, zmierzona na podstawie przejść tej operacji. MCP `verify` zgłasza to jako rodzaj `rest_unformed`.

**Rozwiązanie.** To ostrzeżenie wstrzymuje postprocessing, nawet jeśli późniejsza operacja usunęłaby materiał z naroża. Użyj narzędzia, którego promień nie jest większy niż promień naroża.

## Limity maszyny

### `machine <name>: <n> limit problem(s): ...`

**Znaczenie.** Program wymaga więcej, niż według swoich danych potrafi zamontowana maszyna. Każdy problem jest nazwany. Dwa, które będziesz często widzieć:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (lub `below`): prędkość obrotowa wrzeciona jest poza zakresem maszyny.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: ruch wychodzi poza koniec osi.

**Przyczyny.** Program rzeczywiście wykracza poza zakres maszyny albo liczba w pliku maszyny jest błędna.

**Rozwiązanie.**
1. W przypadku obr/min zmień prędkość obrotową wrzeciona w operacji (lub w narzędziu).
2. W przypadku skoku osi zmień przesunięcie punktu zerowego lub przesuń część tak, aby ruch mieścił się w skoku, albo wybierz inną maszynę.
3. Jeśli liczba w pliku maszyny jest błędna, popraw ją w edytorze maszyny na podstawie instrukcji maszyny.

## Półfabrykat, zamocowania i uchwyty obróbkowe

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Znaczenie.** Operacja potrzebuje półfabrykatu do obliczeń, a zamocowanie go nie ma.

**Rozwiązanie.** Przejdź do Setup > Stock i zdefiniuj półfabrykat (zobacz [Zamocowania](@/guide/set-up/setups.md)), a następnie wygeneruj ponownie. Okno dialogowe imadła mówi to samo innymi słowami: imadło chwyta półfabrykat, a nie zaimportowany model.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Znaczenie.** Imadło i półfabrykat nachodzą na siebie, więc nie można umieścić imadła.

**Rozwiązanie.** Odsuń imadło od półfabrykatu (albo popraw wymiary lub położenie półfabrykatu na stronie Stock) i umieść je ponownie.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Znaczenie.** Operacja 2D Pocket, 2D Adaptive lub 2D Offset ze źródłem w półfabrykacie, wykonywana wokół zachowywanego materiału części, nie może umieścić frezu nigdzie w pasie półfabrykatu po uwzględnieniu ustawień obszaru i naddatku do pozostawienia. Dla prostokątnego pasa między półfabrykatem a częścią komunikat zawiera `(minimum side width <w>)`; dla pasów zakrzywionych, wklęsłych lub z wieloma wyspami ta szerokość jest pomijana. Wszystkie długości są w jednostkach dokumentu.

**Rozwiązanie.** Użyj mniejszego narzędzia, zwiększ zapas półfabrykatu w Setup > Stock, zmniejsz naddatek do pozostawienia albo zamiast tego wykonaj przejście po zewnętrznej stronie części operacją **2D Contour**.

## Narzędzia

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Znaczenie.** Narzędzie tokarskie nie ma orientacji płytki, więc CamCraft nie może określić, który naroż jest wyznaczany przez dotknięcie przy pomiarze.

**Rozwiązanie.** Otwórz narzędzie w edytorze narzędzi i ustaw jego orientację tokarską na liczbę od 1 do 9 odpowiadającą płytce.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Znaczenie.** Oprawka narysowana, zaimportowana lub wybrana z biblioteki nie została przyjęta. Dalej podana jest przyczyna. Dla oprawki z biblioteki może to być `a Ø<d> mm shank does not fit - the holder takes <sizes>` lub `there is no holder '<name>' in the holder library`; dla korpusu narzędzia – `the tool body reaches into the flutes`.

**Rozwiązanie.** Wybierz oprawkę, która przyjmuje chwyt narzędzia, albo popraw profil tak, aby zaczynał się na końcu chwytu, i zastosuj go ponownie. Narzędzie zachowuje swój walec oprawki, dopóki profil nie zostanie przyjęty.

## Program nie został zapisany

### `cannot write <path>: <reason>`

**Znaczenie.** Nie można było zapisać programu NC w wybranym miejscu. Nic nie zostało wygenerowane przez postprocesor.

**Przyczyny.** Folder nie istnieje lub jest tylko do odczytu, plik jest otwarty w innym programie albo dysk jest pełny.

**Rozwiązanie.** Zamknij plik w drugim programie, wybierz folder, w którym możesz zapisywać, i ponownie uruchom postprocesor.

### `<operation>: no post resolved for its setup`

**Znaczenie.** Zamocowanie tej operacji nie ma postprocesora.

**Rozwiązanie.** Otwórz stronę Post tego zamocowania i wybierz wbudowany postprocesor albo wczytaj skrypt postprocesora `.cps` przyciskiem **Load post (.cps)**.

## Importowanie modelu

### `file is empty`

**Znaczenie.** Wybrany plik nie ma zawartości.

**Rozwiązanie.** Wyeksportuj ponownie model z programu CAD i zaimportuj nowy plik.

### `corrupt STL: <reason>` (także `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Znaczenie.** Pliku nie można było odczytać w formacie, na który wskazuje jego rozszerzenie. Przyczyna po dwukropku mówi, gdzie wystąpił błąd. Nic nie zostało zaimportowane.

**Przyczyny.** Plik urwany wskutek nieudanego kopiowania lub pobierania; plik ze zmienionym rozszerzeniem; eksport, który zapisał coś innego niż model.

**Rozwiązanie.** Wyeksportuj ponownie z programu CAD i sprawdź, czy plik się w nim otwiera.

### `STEP model not meshed: <reason>`

**Znaczenie.** Plik STEP został odczytany, ale CamCraft nie mógł utworzyć dla jednej z brył siatki mieszczącej się w tolerancji importu. Przyczyna wskazuje bryłę i to, co uniemożliwiło utworzenie siatki. Nic nie zostało zaimportowane: siatka, która nie mieści się w swojej tolerancji, nigdy nie jest używana do ścieżki narzędzia.

**Przyczyny.** Najczęściej jest to ograniczenie generatora siatki, a nie błąd w pliku. Na przykład `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` oznacza, że generator siatki przestał zagęszczać ścianę 0, gdy jej trójkąty nadal odbiegały od powierzchni o 0.27 mm, a import wymaga 0.005 mm. Inne przyczyny wskazują bryłę zbyt dużą dla danej tolerancji albo siatkę, która się nie zamyka.

**Rozwiązanie.** W przypadku ściany lub krawędzi oznaczonej jako `capped` wyeksportuj tę powierzchnię lub krzywą ponownie w prostszej postaci (na przykład jako B-splajn stopnia 3) albo zaimportuj plik STL części. W przypadku pozostałych przyczyn wyeksportuj ponownie model albo zaimportuj STL.

### Odmowa podziału krzywej STEP

**Znaczenie.** Krawędź lub krzywa przeciągnięcia jest nieciągła, daje punkty o wartościach nieskończonych lub nieokreślonych albo przekracza ograniczony limit obliczeń. Komunikat wskazuje krawędź i powłokę albo ścianę utworzoną przez przeciągnięcie. CamCraft przerywa taki import, zamiast poświęcać nieograniczony czas na jej podział.

**Rozwiązanie.** Napraw lub wyeksportuj ponownie geometrię źródłową. Połączony węzeł B-splajnu może być poprawny; rzeczywistego skoku nie da się bezpiecznie obsłużyć przez zgrubną tolerancję.

Powłoka, która zawiera tę samą ścianę więcej niż raz, jest odrzucana przy odczycie powłoki, zanim zostanie utworzona siatka jakiejkolwiek ściany. Komunikat wskazuje ścianę, na przykład "face #53 is used twice". Popraw model źródłowy; nie zwiększaj tolerancji, aby to obejść.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Znaczenie.** To uwaga, a nie odmowa. Model powierzchniowy (arkusz, a nie zamknięta bryła) ma dwie ściany, których otwarte krawędzie biegną obok siebie, ale nie są połączone: to pęknięcie wewnątrz arkusza. Uwaga wymienia każdą parę ścian jeden raz (pierwsze osiem, potem "and N more") oraz największą szczelinę. Arkusz jest importowany jak dotąd. W przypadku bardzo dużego arkusza pojawia się zamiast tego "the free edges of the sheet were not checked for gaps between its faces".

**Rozwiązanie.** Jeśli pęknięcie ma znaczenie dla ścieżki narzędzia, zszyj te ściany w programie CAD i zaimportuj plik ponownie.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Znaczenie.** Nie udało się utworzyć zamkniętej siatki bryły, a CamCraft nie mógł wskazać ścian, które pozostają otwarte. Odrzuca import, zamiast udostępnić model z otworem, którego nie wskazuje żaden komunikat.

**Rozwiązanie.** Napraw lub wyeksportuj ponownie bryłę w programie CAD.

### Odmowa importu STEP z powodu wierzchołka odsuniętego od swoich krawędzi

**Znaczenie.** Po naprawie geometrii w bryle nadal występuje szczelina między końcami krawędzi większa niż limit importu. Limit wynosi 0.001 mm, gdy plik nie podaje tolerancji; plik, który ją podaje, otrzymuje tę tolerancję w zakresie od 0.001 do 0.01 mm. Komunikat o odmowie podaje zastosowany limit, wielkość szczeliny i współrzędne wierzchołka z największą szczeliną w milimetrach, na przykład `vertex (40.000000, 40.000000, 60.500000) mm`, aby można go było znaleźć w programie CAD.

**Rozwiązanie.** Napraw lub wyeksportuj ponownie model w miejscu tego wierzchołka.

Niektóre pliki są odczytywane z mniejszymi problemami niż wcześniej. Bryła nie jest już odrzucana, gdy jądro geometryczne kończy utworzoną krzywą na ścianie przed jej krawędzią o wielkość błędu zaokrąglenia (krawędź eliptyczna z programu Fusion na promieniu naroża). Plik, którego zakrzywione krawędzie nie leżą na swoich powierzchniach i który podaje tolerancję, może otrzymać siatkę w kolejnej próbie z tolerancją zgrubniejszą niż żądana, na tyle, na ile pozwalają szczeliny na krawędziach. Taki model ma obniżoną dokładność i kontrole tak go traktują; plik, dla którego nawet wtedy nie można utworzyć siatki, jest odrzucany, a komunikat podaje żądaną tolerancję. Anulowanie odczytu STEP zatrzymuje teraz pracę także w trakcie tworzenia krzywych ściany o wielu krawędziach.

### model '<model>' został `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Znaczenie.** Model został wczytany do przejrzenia, ale po utworzeniu siatki zamkniętej powłoce STEP brakuje ścianek. Strona modelu i status importu wskazują ten otwór. Każda operacja na tym modelu jest odrzucana na etapie postprocesora, ponieważ żadnej kontroli wcięć względem niego nie można ufać.

**Rozwiązanie.** Wyeksportuj ponownie model albo zaimportuj poprawny plik STL. Większy limit faset pomaga przy zgrubnych powierzchniach, ale nie przy tych brakujących ściankach. Import korpusów narzędzi i uchwytów obróbkowych nadal odrzuca takie powłoki, zamiast wczytywać je jako niekompletne.

### `unsupported file type: <ext>`

**Znaczenie.** CamCraft odczytuje pliki STEP, STL i OBJ; to rozszerzenie nie należy do żadnego z nich.

**Rozwiązanie.** Wyeksportuj model jako STEP (najlepiej, bo zachowuje dokładne powierzchnie), STL lub OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Znaczenie.** Pliki IGES (`.iges`, `.igs`) i natywne pliki CAD (na przykład `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) są odrzucane, a komunikat wymienia je z nazwy: CamCraft nie ma dla nich modułu odczytu. Aplikacja desktopowa ma w **Settings > Tools and import** wiersz **cadmpeg program** dla konwertera plików natywnych na STEP, ale żaden format natywny nie jest jeszcze przez niego konwertowany. W wersji przeglądarkowej te same pliki są odrzucane przed rozpoczęciem importu.

**Rozwiązanie.** Wyeksportuj ponownie model z programu CAD jako STEP.

### `model exceeds the import limit`

**Znaczenie.** Model ma więcej faset, niż może zawierać import.

**Rozwiązanie.** Wyeksportuj zgrubniejszą siatkę albo plik STEP (przy imporcie jest on dzielony na trójkąty w ramach limitu).

### `imported mesh contains non-finite coordinates`

**Znaczenie.** Plik zawiera współrzędną, która nie jest liczbą, więc modelowi nie można ufać.

**Rozwiązanie.** Napraw lub wyeksportuj ponownie model w programie CAD.

### `the STEP file states no length unit`

**Znaczenie.** Plik STEP nie ma jednostki długości w swoich kontekstach jednostek. CamCraft nie odczytuje modelu w zgadywanej jednostce, ponieważ błędny wybór sprawia, że część jest 25.4 razy za duża lub za mała.

**Rozwiązanie.** W aplikacji desktopowej wybierz jednostkę w pytaniu **Length unit**, które pojawia się przy imporcie. Skrypt lub klient MCP importuje plik ponownie z parametrem `units` ustawionym na `"mm"` lub `"in"`. W przypadku oprawki narzędziowej lub uchwytu obróbkowego wyeksportuj plik ponownie z podaną jednostką. CamCraft nie zapamiętuje odpowiedzi: przy następnym imporcie pliku, w tym imporcie po zmianie w połączonym pliku, pyta ponownie.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Znaczenie.** Plik STEP deklaruje więcej niż jedną jednostkę długości i są one ze sobą niezgodne. CamCraft odrzuca taki plik, zamiast zgadywać skalę Twojej części.

**Rozwiązanie.** Wyeksportuj ponownie plik STEP z jedną jednostką długości. Plik w calach, który po imporcie jest 25.4 razy za mały lub za duży, został wyeksportowany bez podanej jednostki: sprawdź wymiary na stronie modelu i wyeksportuj ponownie w milimetrach.

### Siatka obróbkowa jest odrzucana lub tworzona ponownie

Siatka obróbkowa to powierzchnia, z której korzystają kontrole wcięć. Jeśli jej zmierzone odchylenie od modelu przekracza żądaną tolerancję, CamCraft ponawia próbę jeden raz z o połowę mniejszą cięciwą, zachowując wszystkie kryteria akceptacji, i zapisuje drobniejszą cięciwę w raporcie siatki. Odchylenie na ścianach splajnowych i obrotowych jest mierzone rzutowaniem prostopadłym, a wyznaczona granica odchylenia obejmuje powierzchnię między punktami próbkowania, a nie tylko same punkty próbkowania. Siatka, której granica odchylenia nadal przekracza tolerancję, jest odrzucana, a komunikat wymienia ją z nazwy. Wyeksportuj ponownie model z prostszymi ścianami albo przyjmij luźniejszą tolerancję tylko wtedy, gdy część na to pozwala.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Znaczenie.** Model STEP został podzielony na trójkąty bardziej zgrubnie niż przy zwykłym limicie, aby zmieścić się w limicie faset, i strona modelu o tym informuje.

**Rozwiązanie.** Jeśli potrzebujesz dokładniejszych kontroli, zwiększ **STEP facet budget** na stronie modelu i zaimportuj ponownie. Jeżeli dla którejś ściany osiągnięto limit obliczeń przy zagęszczaniu albo nie można było zmierzyć zakrzywionej ściany, większy limit nie pomoże: wyeksportuj model ponownie albo zaimportuj STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Znaczenie.** Kontrole bezpieczeństwa tej operacji wymagają dokładniejszego modelu niż zaimportowany, więc postprocesor jest blokowany, zamiast przepuścić program bez oceny. Pokrewna postać komunikatu kończy się na `imported too coarsely to verify; re-import with a larger STEP facet budget`. Dwie inne postacie podają swoją przyczynę: `imported too coarsely to verify because a face hit the refinement evaluation cap` i `imported too coarsely to verify because a curved face could not be measured`. Przyczyna jest zachowywana wraz z modelem przy edycjach, cofaniu i w pliku projektu.

**Rozwiązanie.** Zrób to, co mówi komunikat. W przypadku ogólnej postaci zaimportuj ponownie model z większym **STEP facet budget**, a następnie wygeneruj ponownie. W przypadku limitu obliczeń lub niezmierzonej zakrzywionej ściany większy limit nie pomoże: wyeksportuj model ponownie z programu CAD albo zaimportuj STL, a następnie wygeneruj ponownie.

## Turning (toczenie)

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Znaczenie.** Operacji toczenia przypisano narzędzie, które nie jest płytką tokarską. Komunikat o tym samym brzmieniu pojawia się także dla operacji Profile Rough, Profile Finish, Chamfering, Taper Turning i Multi-Pass Turning, zaczynając się od ich nazw.

**Rozwiązanie.** Wybierz płytkę do toczenia na karcie Geometry operacji.

### `the part's axis of revolution is not the lathe spindle: ...`

**Znaczenie.** Część jest pochylona lub leży poza osią wrzeciona, więc toczona według programu z postprocesora dostałaby stożek lub mimośród. Komunikat podaje pochylenie i odsunięcie od osi.

**Rozwiązanie.** Ustaw oś części zgodnie z osią Z układu globalnego i przenieś przesunięcie punktu zerowego na wrzeciono, jak podaje komunikat, a następnie wygeneruj ponownie.

### `a Plasma Profile operation cannot be posted through a lathe post` (także Probe)

**Znaczenie.** Postprocesor tokarski obraca przedmiot obrabiany z prędkością narzędzia; operacja, która nie jest toczeniem, zostałaby zapisana błędnie. Komunikat zaczynający się od `a <kind> operation would be posted on the work spindle` to taka sama odmowa dla operacji frezowania.

**Rozwiązanie.** Wygeneruj program postprocesorem właściwej dla niej maszyny, wykonaj ją narzędziami napędzanymi z osią C, jeśli maszyna je ma, albo wyłącz operację.

## Plazma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Znaczenie.** Narzędzie operacji nie jest palnikiem.

**Rozwiązanie.** Wybierz narzędzie będące palnikiem; jego średnica to szerokość szczeliny cięcia.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Znaczenie.** Operacja plazmowa nie ma toru narzędzia, więc kontrole kolejności przejść i szczeliny cięcia nie miały czego ocenić.

**Rozwiązanie.** Zaznacz operację, kliknij **Generate**, a następnie ponownie uruchom postprocesor.

### `the 3D stock sim does not run for plasma`

**Znaczenie.** To nie jest błąd: raport informuje, że palnik jest oceniany według reguł cięcia plazmowego (kolejność przejść, przecinanie szczeliny cięcia i tym podobne), a nie przez symulację 3D półfabrykatu.

**Rozwiązanie.** Nie jest potrzebne; jeśli reguły cięcia plazmowego odrzucą program, postprocesor wskaże problem.

## Zgłaszanie problemu lub propozycji nowej funkcji

Otwórz **Report an issue** na pasku stanu, obok **Debug info**. Wpisz krótki tytuł, a następnie wybierz **Report a bug** lub **Request a feature**. CamCraft otworzy w przeglądarce wstępnie wypełnione zgłoszenie GitHub. Tytuł, informacje diagnostyczne i etykieta błędu lub ulepszenia są już uzupełnione. Dopisz, co się stało i jakie kroki pozwalają to odtworzyć, a następnie wyślij zgłoszenie w serwisie GitHub. Samo otwarcie przeglądarki nie wysyła go za Ciebie.

Ten sam przycisk prosi o zrzut ekranu całego okna aplikacji i kopiuje go do schowka. Wklej obraz do opisu zgłoszenia GitHub. Pasek stanu potwierdza skopiowanie lub informuje, że zrzut ekranu nie dotarł. Najpierw przejrzyj otwarte zgłoszenia, aby uniknąć duplikatu. Jeśli CamCraft nie może odczytać obrazu okna, pasek stanu informuje o tym i nie pozostaje na etapie kopiowania. Pełny raport tekstowy zostaje zachowany.

## Ustawienia połączenia AI Chat

Otwórz **AI Chat** z menu **View > Panels**. Wybierz **Provider** i **Model**. Wersje na komputery obsługują Anthropic, OpenAI (modele ChatGPT), Gemini i Ollama. Wszystkie lokalne ustawienia wstępne panelu korzystają z Ollama. Panel nie ma pola na adres punktu końcowego. W sprawie innych środowisk uruchomieniowych i zewnętrznych agentów zobacz [przewodnik po AI](../../automate/ai/). Klucze do usług w chmurze są pobierane najpierw z `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` lub `GEMINI_API_KEY`, a następnie z pęku kluczy systemu operacyjnego. Użyj **Set API key...** w panelu, aby zapisać klucz w pęku kluczy systemu operacyjnego; klucze nie są zapisywane w projekcie ani w preferencjach.

**Offline only** (w **Settings > AI**) jest zapamiętywane między uruchomieniami i dopuszcza tylko punkty końcowe pętli zwrotnej na tym komputerze. Wyłącz tę opcję, aby korzystać z dostawcy w chmurze. Nielokalny punkt końcowy ze zwykłym HTTP jest odrzucany. To tylko krótka wskazówka dotycząca połączenia; pełne kroki konfiguracji zawiera [przewodnik po AI](../../automate/ai/).

## Jeszcze nieopisane

Komunikatów o odmowie dla obróbki elektroerozyjnej drutowej i wgłębnej jeszcze nie ma na tej stronie. Jeśli trafisz na komunikat, którego tu nie ma, [zgłoś go](https://github.com/NeoTech/Camcraft/issues), dołączając jego treść i, jeśli możesz, plik projektu.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
