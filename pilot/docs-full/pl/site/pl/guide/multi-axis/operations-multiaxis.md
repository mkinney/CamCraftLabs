+++
title = "Operacje obróbki wieloosiowej"
description = "Po jednej sekcji na każdy rodzaj obróbki wieloosiowej: do czego służy, jego najważniejsze ustawienia i wartości domyślne, co się w nim wskazuje, kontrole zasięgu i kolizji oraz odmowy, które najpewniej napotkasz."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona jest opisem referencyjnym rodzajów obróbki z grupy **Multi-axis** na wstążce [operacji](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough i Multi-Axis Deburr. Informacje o samych kartach i o tym, co wskazuje kliknięcie, znajdziesz na tamtej stronie; ogólne znaczenie odmowy opisuje [Jak czytać odmowę](@/guide/reference/refusals.md).

Długości są podane w mm (w calach w dokumencie calowym), posuwy w mm/min (in/min), kąty w stopniach. Nowo utworzona operacja ma na początku następujące wartości domyślne: posuw 1200, posuw zagłębiania 300, frezowanie współbieżne włączone, odstęp bezpieczeństwa 25 nad wierzchem półfabrykatu, góra na wierzchu modelu, dół na spodzie modelu, głębokość skrawania 5, szerokość frezowania 3 i tolerancja 0.05. Operacja, której zmieniono typ, zachowuje liczby, które już miała; zmiana typu z operacji indeksowanej (3+2) usuwa jej wychylenie.

Kolor niebieski pokazuje ruch w operacji; przerywany pomarańczowy pokazuje dojście i powrót; szary pokazuje przedmiot obrabiany. Te schematy nie są wygenerowanymi torami NC i nie mają skali.

## Cechy wspólne wszystkich rodzajów obróbki wieloosiowej

**Narzędzie.** Wymienione niżej rodzaje obróbki wykańczającej i zgrubnej używają frezu kulkowego. Rotary Parallel, Rotary Flow i Rotary Guided przyjmują też płaski frez trzpieniowy lub frez z zaokrąglonymi narożami, ale programu z jednym z tych narzędzi nie można jeszcze przetworzyć postprocesorem (zobacz [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) i [Rotary Guided](#rotary-guided)). Multi-Axis Deburr używa zamiast tego frezu do fazowania. Niewłaściwe narzędzie jest odrzucane, a komunikat podaje jego nazwę.

**Orientacja: wyprzedzenie, wychylenie boczne i maksymalne wychylenie.** Każdy rodzaj obróbki ma te same trzy kąty na swojej karcie Passes. Wartości domyślne to 0 / 0 / 90, z wyjątkiem Multi-Axis Deburr, gdzie maksymalne wychylenie ma na początku 30 stopni:

| Ustawienie | Działanie |
|---|---|
| Tool lead angle (kąt wyprzedzenia narzędzia) | ze znakiem, wzdłuż kierunku posuwu: dodatnie wyprzedzenie pochyla narzędzie do przodu zgodnie z posuwem, od normalnej do powierzchni (dla rodzajów obrotowych: od kierunku radialnego). Ujemne wyprzedzenie pochyla je do tyłu, tak że ciągnie się za przejściem: mechanicy nazywają to opóźnieniem |
| Side tilt angle (kąt wychylenia bocznego) | w poprzek kierunku posuwu: wartość dodatnia pochyla koniec wrzeciona na prawo od kierunku posuwu, patrząc od strony wrzeciona; wartość ujemna pochyla go na lewo |
| Max tilt (maksymalne wychylenie) | stożek, w obrębie którego wrzeciono może odchylać się od normalnej; gdy powierzchnia wymaga więcej, wychylenie zostaje ograniczone do krawędzi stożka |

Plik projektu i MCP zachowują zapisaną nazwę `lag_deg` dla wychylenia bocznego, więc starsze projekty i skrypty zachowują swoje wartości. Multi-Axis Deburr działa inaczej: jego wyprzedzenie i **Tool lag angle** pochylają narzędzie wzdłuż kierunku ruchu, a podczas prowadzenia narzędzie pochyla się o wyprzedzenie pomniejszone o opóźnienie ([Multi-Axis Deburr](#multi-axis-deburr)).

Środek kuli nie przesuwa się, gdy narzędzie się wychyla: orientacja decyduje o tym, w którą stronę skierowane jest wrzeciono, a nie o tym, gdzie trafia przejście. Rodzaje z narzędziem kulkowym weryfikują swoje przejścia względem modelu jako kulę przeciąganą wzdłuż ruchu, w granicach tolerancji danego rodzaju. Multi-Axis Deburr sprawdza zamiast tego swój stożek, chwyt i oprawkę.

**Uwagi planu bazowego.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf i Multi-Axis Rough najpierw planują punkty przejść, a potem ustawiają w nich orientację narzędzia. Tor z ustawioną orientacją zachowuje uwagi tego planu, na początku i w tej samej kolejności, więc uwaga taka jak odrzucona próbka lub nieobrobiony stromy bok pojawia się w linii statusu i przy operacji i nie ginie po ustawieniu orientacji narzędzia.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour i Multi-Axis Rough; domyślnie wyłączone). Gdy chwyt zorientowanego narzędzia dotknąłby części, wrzeciono wychyla się do najbliższego bezkolizyjnego kąta wewnątrz stożka maksymalnego wychylenia; pozycje nigdy się nie przesuwają. Gdy żaden kąt w stożku nie jest bezkolizyjny, generowanie zatrzymuje się: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Przy wyłączonym przełączniku dotykający chwyt i tak zostanie wykryty przez weryfikację na bramce postprocesora.

**Zmiany orientacji odbywają się w powietrzu.** Zmiana orientacji o więcej niż 30 stopni między ruchami poniżej płaszczyzny odstępu bezpieczeństwa jest odrzucana ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"); zamiast tego ruchy łączące wykonują powrót, obrót i zagłębianie.

**Maszyna musi móc osiągnąć tę orientację.** Ruch z wychyleniem wymaga maszyny z wychylnymi osiami obrotowymi. Kontrola maszyny odrzuca każdy ruch, którego zamontowana maszyna nie może wykonać, i wskazuje go w komunikacie: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Maszyna, której jedyna oś obrotowa obraca się wokół X (stół 4. osi), jest oceniana na podstawie tej jednej osi: "<machine>'s only rotary, A about X, cannot reach that pose". Wbudowana maszyna **Tilt-head 5-axis** może przyjąć te orientacje; zwykłe VMC nie może, dlatego programy obróbki wieloosiowej przetwarzaj postprocesorem z maszyną, która deklaruje swoje osie obrotowe.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Przykłady**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Widok przejść na stałych poziomach z wychyloną osią narzędzia.](../../../operation-paths.svg#Contour5D)

**Zastosowanie:** obróbka wykańczająca stromych ścianek pierścieniami na stałych poziomach Z, z narzędziem odchylonym od ścianki. Wybierz tę operację zamiast trybu waterline operacji 3D Finish, gdy przy pionowej orientacji oprawka lub chwyt ocierałyby o głęboką ściankę.

**Wskazania:** brak; pierścienie obejmują cały model.

Operacja prowadzi narzędzie tylko po zewnętrznej stronie modelu. Gdy jej zakres Z napotyka ściankę wewnętrzną otwartą od góry (przelotowe okno, otwór lub kieszeń), ta ścianka zostałaby nieobrobiona, dlatego operacja odrzuca ten poziom i wskazuje go w komunikacie wraz z Z oraz X Y otworu: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Przesuń zakres (Top Z i Bottom Z) poza otwór albo obrób ściankę wewnętrzną operacją 2D Contour lub 2D Pocket. Otwór, do którego narzędzie nie może wejść od góry (kieszeń otwarta tylko od dołu), nie jest odrzucany.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top Z (górne Z) / Bottom Z (dolne Z) | Góra to płaszczyzna pierwszego pierścienia, dół to płaszczyzna ostatniego poziomu |
| Heights (wysokości) | Hop below clearance (przeskok poniżej bezpiecznej wysokości; Retract Z) | wyłączona |
| Passes (przejścia) | Lead / side tilt / max tilt (wyprzedzenie / wychylenie boczne / maksymalne wychylenie) | 0 / 0 / 90 |
| Passes (przejścia) | Avoid shank collisions (unikaj kolizji chwytu) | wyłączona |
| Passes (przejścia) | Cusp height (wysokość grzbietu) | 0.05: poziomy obniżają się o 2 x sqrt(promień narzędzia x wysokość grzbietu) |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) / Climb milling (frezowanie współbieżne) | 1200 / 300 / wł. |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Widok równoległych przejść po powierzchni z wychyloną osią narzędzia.](../../../operation-paths.svg#Parallel5D)

**Zastosowanie:** rastrowa obróbka wykańczająca otwartych obszarów, od płaskich do umiarkowanie stromych, wychylonym narzędziem. Wybierz tę operację zamiast trybu parallel operacji 3D Finish, gdy kąt wyprzedzenia sprawia, że na niemal płaskim obszarze kula nie pracuje swoim martwym środkiem.

**Wskazania:** brak; operacja obejmuje cały model.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Passes (przejścia) | Stepover (szerokość frezowania) | Auto: z wysokości grzbietu i narzędzia według zależności dla grzbietów, razy cosinus nachylenia |
| Passes (przejścia) | Lead / side tilt / max tilt (wyprzedzenie / wychylenie boczne / maksymalne wychylenie) | 0 / 0 / 90 |
| Passes (przejścia) | Avoid shank collisions (unikaj kolizji chwytu) | wyłączona |
| Passes (przejścia) | Cusp height (wysokość grzbietu) | 0.05 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) / Climb milling (frezowanie współbieżne) | 1200 / 300 / wł. |

Podana szerokość frezowania to odstęp na płaskim obszarze; na pochyłości jest ona dostosowywana według cosinusa nachylenia terenu.

5-Axis Parallel przyjmuje punkt początkowy i punkt wyjścia. Przejście zaczyna się w narożniku rastra najbliższym punktowi początkowemu. Ostatnie przejście kończy się w narożniku najbliższym punktowi wyjścia. Wskazanie, w pobliżu którego nie ma żadnego narożnika, jest odrzucane z komunikatem, który je wymienia.

## 5-Axis Flow (obróbka przepływowa)

<!-- catalog:examples:start -->
**Przykłady**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Widok przejść po zakrzywionej powierzchni, biegnących zgodnie z kierunkiem powierzchni.](../../../operation-paths.svg#Flow5D)

**Zastosowanie:** linie jak w 5-Axis Parallel, ale biegnące w kierunku najmniejszej krzywizny samej powierzchni zamiast prostego rastra. Wybierz ją na płynnie przechodzących, rozciągniętych powierzchniach, gdzie proste linie przecinają ich przebieg; płaskie obszary są obrabiane prostymi przejściami. Ustawienia i wartości domyślne są takie jak w 5-Axis Parallel; kierunek jest odczytywany z modelu, nie ustawia się go.

## Multi-Axis Contour (zarys)

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Widok pochylonego narzędzia prowadzonego po wskazanym łańcuchu przestrzennym.](../../../operation-paths.svg#MultiAxisContour)

**Zastosowanie:** prowadzenie kulki freza po wskazanych krawędziach modelu, niezależnie od ich położenia, pochylonym narzędziem: fazowanie lub trasowanie wzdłuż krawędzi 3D. Wybierz tę operację zamiast 2D Trace, gdy krawędź nie leży w jednej płaszczyźnie.

**Wskazania:** jeden lub więcej łańcuchów krawędzi na karcie Geometry. Nowa operacja nie wykonuje żadnego przejścia, dopóki nie zostaną wskazane łańcuchy: "multi-axis contour needs at least one picked edge chain of two distinct points" (zarys w obróbce wieloosiowej wymaga co najmniej jednego wskazanego łańcucha krawędzi o dwóch różnych punktach).

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top Z (górne Z) / Bottom Z (dolne Z) | okno obróbki; łańcuch poza nim jest odrzucany, nigdy nie jest przycinany |
| Passes (przejścia) | Lead / side tilt / max tilt (wyprzedzenie / wychylenie boczne / maksymalne wychylenie) | 0 / 0 / 90 |
| Passes (przejścia) | Avoid shank collisions (unikaj kolizji chwytu) | wyłączona |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 (tylko limit dla weryfikacji; niczego nie tworzy) |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) / Climb milling (frezowanie współbieżne) | 1200 / 300 / wł. |

**Typowe odmowy:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (zarys w obróbce wieloosiowej wymaga narzędzia typu frez kulkowy); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (poszerz Top/Bottom zakresu Z części lub wskaż ponownie); "multi-axis contour found no model to ride" (zarys w obróbce wieloosiowej nie znalazł modelu, po którym mógłby prowadzić narzędzie).

## Swarf

<!-- catalog:examples:start -->
**Przykłady**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Widok przejść po prostokreślnej powierzchni bocznej wykonywanych pochylonym narzędziem.](../../../operation-paths.svg#Swarf)

**Zastosowanie:** obróbka wykańczająca prostokreślnych powierzchni bocznych (powierzchni prostych w jednym kierunku, takich jak ściana z pochyleniem) przejściami wzdłuż tworzących. Wybierz ją dla ścian prostokreślnych; powierzchnie o podwójnej krzywiźnie to zadanie dla 5-Axis Parallel.

**Wskazania:** brak; tworzące są odczytywane z modelu.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top Z (górne Z) / Bottom Z (dolne Z) | Top to płaszczyzna pierwszej linii, Bottom – ostatniej |
| Passes (przejścia) | Stepover (szerokość frezowania) | Auto: według zależności na wysokość grzbietu, w poprzek tworzących |
| Passes (przejścia) | Lead / side tilt / max tilt (wyprzedzenie / wychylenie boczne / maksymalne wychylenie) | 0 / 0 / 90 |
| Passes (przejścia) | Cusp height (wysokość grzbietu) | 0.05 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) / Climb milling (frezowanie współbieżne) | 1200 / 300 / wł. |

![Niebezpieczny przykład pięcioosiowej operacji Swarf w CamCraft z czerwonymi torami kolizyjnymi wzdłuż cylindrycznej łopatki](../../../images/guide/op-multiaxis-swarf.png)

**Niebezpieczny przykład – nie generuj z niego programu i nie obrabiaj według niego.** W pliku `examples/guide-multiaxis.camproj` operacja `Swarf1` ma **1197 ostrzeżeń o uderzeniu chwytem** (chwyt lub oprawka przenika materiał), **19 ostrzeżeń o uderzeniu w ruchu zmiany orientacji** (zespół narzędziowy przenika materiał podczas zmiany orientacji), **9 ostrzeżeń o szybkim ruchu w półfabrykacie** (szybkie ruchy wchodzą w pozostały materiał) oraz **6 ostrzeżeń o szybkim ruchu w części** (narzędzie styka się z częścią podczas szybkiego ruchu). Czerwone tory pokazują ten niebezpieczny stan; to nie jest zweryfikowana receptura obróbki Swarf. Postprocesor odrzuca projekt i wymienia te kolizje. Ta odmowa jest prawidłowa. Przed użyciem tego zamocowania usuń obróbką zgrubną przeszkadzający materiał półfabrykatu i dobierz zespół narzędziowy o zasięgu wystarczającym, aby ominąć część. Skoryguj kąt wyprzedzenia lub pochylenie boczne albo podziel i zorientuj na nowo przejścia tam, gdzie zespół nie może ominąć powierzchni bocznej. Ustaw wysokości odstępu bezpieczeństwa i powrotu tak, aby szybkie ruchy i zmiany orientacji odbywały się z dala od pozostałego półfabrykatu, części i uchwytów. Przed wygenerowaniem programu postprocesorem lub obróbką wygeneruj ponownie tor narzędzia i sprawdź, że poprawiona operacja nie ma ostrzeżeń o uderzeniu chwytem, szybkim ruchu w półfabrykacie, uderzeniu w ruchu zmiany orientacji ani o wcięciu w część. Program ze zmienną orientacją narzędzia zgłoszony przez symulację półfabrykatu jako "not judged" (nieoceniony) nie oznacza pozytywnego wyniku kontroli bezpieczeństwa; zobacz [Kontrole](@/guide/multi-axis/checks.md).

**Typowe odmowy:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (Swarf nie znalazł tworzącej, za którą mógłby podążać – ta powierzchnia jest zakrzywiona mniej więcej tak samo w każdym kierunku; obszary o podwójnej krzywiźnie to zadanie dla pięcioosiowych operacji Parallel lub Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (tworząca tego modelu biegnie wzdłuż Z (ścianki pionowe): jego boki należą do pierścieni warstwicowych, a to zadanie dla pięcioosiowej operacji zarysu Contour); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (tworząca obraca się w obrębie obszaru – żaden pojedynczy prostoliniowy kierunek przejść za nią nie podąża; podziel ściany prostokreślne lub wykończ pięcioosiową operacją Parallel); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (siatka jest zbyt zgrubna, aby tworząca była gdziekolwiek widoczna: zagęść siatkę lub wykończ pięcioosiową operacją Parallel).

Każde uniesienie na wyjściu przy leżącym narzędziu jest sprawdzane na podstawie dokładnej odległości od bryły zakreślanej przez narzędzie. Szybki ruch powrotu, który nie może unieść się prosto w górę, najpierw odsuwa się wzdłuż normalnej w punkcie styku.

## Advanced Swarf (zaawansowany)

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Widok kolejnych przejść zgrubnych i dokładnych po prostokreślnej powierzchni bocznej.](../../../operation-paths.svg#AdvancedSwarf)

**Zastosowanie:** operacja Swarf wykonywana od zgrubnej do dokładnej. Każde przejście zgrubne czterokrotnie zwiększa wartość Cusp height i podwaja odstęp; ostatnie przejście uzyskuje zadaną wartość Cusp height. Wybierz ją zamiast Swarf, gdy jedno przejście zbierałoby zbyt dużo naraz.

Ustawienia jak w Swarf, a dodatkowo **Pass count** na karcie Passes: 2 w nowej operacji, od 1 do 4 (panel ogranicza wartość do tego zakresu). Odmowy jak w Swarf.

## Rotary Contour (zarys z osią obrotową)

<!-- catalog:examples:start -->
**Przykłady**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Widok przejść pierścieniowych wokół dopasowanej osi obrotu.](../../../operation-paths.svg#RotaryContour)

**Zastosowanie:** obróbka wykańczająca toczonego przedmiotu obrabianego pierścieniami wokół jego osi, z narzędziem ustawianym względem kierunku radialnego. Oś wynika z ustawienia **Rotation axis** operacji, w przeciwnym razie z zamontowanej maszyny, a w przeciwnym razie z dopasowania do modelu. Wybierz ją dla części stojącej na swojej osi; leżący płasko pręt to zadanie dla Rotary Parallel. Ikony paska narzędzi dla Rotary Contour i Rotary Parallel pokazują tę różnicę: pionową oś Z części i poziomą oś X części.

**Wskazania:** brak.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top Z (górne Z) / Bottom Z (dolne Z) | odwzorowane na pozycje wzdłuż dopasowanej osi: Top tam, gdzie przebieg się zaczyna, Bottom tam, gdzie się kończy |
| Heights (wysokości) | Clearance radius (promień odstępu bezpieczeństwa) | wyłączony; gdy jest włączony, ten promień odstępu bezpieczeństwa wyznacza szybkie ruchy i łączniki, a przy Clearance Z pozostaje uwaga. Utrzymuj Clearance Z powyżej przedmiotu: wartość poniżej niego może zmienić program. Top Z i Bottom Z pozostają: są to pozycje wzdłuż osi |
| Passes (przejścia) | Lead / side tilt / max tilt (wyprzedzenie / wychylenie boczne / maksymalne wychylenie) | 0 / 0 / 90, liczone od kierunku radialnego |
| Passes (przejścia) | Cusp height (wysokość grzbietu) | 0.05: odstępy kolejnych pozycji wynikają z zależności na wysokość grzbietu |
| Lead in (dobieg) / Lead out (wybieg) | Lead in/out / Lead arc radius | None: radialne zagłębianie na wejściu i radialne podniesienie na wyjściu (Tangential wstępnie ustawia promień 2 mm) |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) / Climb milling (frezowanie współbieżne) | 1200 / 300 / wł. |

**Lead in / Lead out.** Gdy **Lead in/out** ma wartość **Tangential**, każde przejście (w Rotary Contour każdy pierścień), które rozpoczyna się radialnym zagłębianiem, wchodzi na część po półokręgu o promieniu z pola **Lead arc radius**, stycznym do przejścia w jego początku. Każde przejście, które kończy się radialnym podniesieniem, schodzi z części po lustrzanym półokręgu. Okrąg leży w płaszczyźnie wyznaczonej przez przejście i kierunek radialny, więc zagłębianie kończy się w odległości dwóch promieni od części. Narzędzie zachowuje jedną orientację przez cały dobieg lub wybieg, więc oś obrotowa się nie obraca. Każdy dobieg i wybieg jest sprawdzany względem części tą samą kontrolą odstępu bezpieczeństwa kuli co przejścia i musi pozostać poniżej promienia powrotu. Gdy w Rotary Parallel ustawiono **Stock to leave**, kontrola uwzględnia kulę, chwyt i oprawkę powiększone o tę wartość, więc dobieg i wybieg także zachowują naddatek. Gdy w Rotary Parallel są elementy **Do not touch**, każdy dobieg i wybieg musi również zachować ich odstęp bezpieczeństwa. W przypadku narzędzia, które nie skrawa w osi, dobieg lub wybieg, który zagłębiałby się w półfabrykat, nie jest zapisywany. Dobieg lub wybieg, który nie przejdzie kontroli, jest pomijany: to przejście zachowuje swoje zagłębianie lub podniesienie, a uwaga podaje przejście i przyczynę. Uwagi podają też liczbę zapisanych dobiegów i wybiegów. Połączenie, które nie jest radialne, nie otrzymuje dobiegu ani wybiegu, na przykład osiowe połączenia stojącej części bez wysokości radialnych. Promień, który nie jest liczbą większą od 0, jest odrzucany, a komunikat go wskazuje. W Rotary Parallel dobieg i wybieg Tangential jest także odrzucany, a komunikat go wskazuje, przy płaskim frezie trzpieniowym lub frezie z zaokrąglonymi narożami ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), a także razem z **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): wyłącz dobieg i wybieg dla poziomów obróbki zgrubnej albo pozostaw głębokość skrawania pustą. **None** to program bez dobiegów i wybiegów, bez zmian.

**Wyznaczona oś obrotu.** Na karcie **Passes** operacje Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided pokazują **Resolved rotation axis** wraz ze źródłem (**Stated by operation**, **Stated by machine** lub **Fitted from model**), **Axis point (setup frame)** (punkt osi w układzie zamocowania) oraz **Axis direction**. Wiersze odczytują bieżącą wersję roboczą i korzystają z tego samego mechanizmu wyznaczania co generowanie. Pokazują **Unavailable**, gdy mechanizm ten nie może wyznaczyć prostej.

**Typowe odmowy:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (normalne modelu nie mają wspólnej osi obrotu – toczony przedmiot obrabiany to zadanie dla osi obrotowej; kształt swobodny wykończ operacjami pięcioosiowymi); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (każda oś odpowiada temu modelowi jednakowo – jest on zakrzywiony tak samo dookoła; obszary kopułowe to zadanie dla pięcioosiowej operacji zarysu Contour lub operacji Parallel); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (oś przedmiotu obrabianego leży płasko na stole – leżący pręt wykańcza się przejściami wzdłuż niego: Rotary Parallel).

**Część, która nie jest bryłą obrotową.** Na zadanej prostej obrotu (własnej osi operacji lub osi maszyny) Rotary Contour wykańcza pierścieniami część owalną, z garbami lub ze spłaszczeniami. W każdej pozycji osiowej kulka obiega część raz dookoła, opuszczona na nią wzdłuż kierunku radialnego, a kontrola zakreślanej przez kulkę bryły sprawdza każdy ruch. Pierścień zatrzymuje się tam, gdzie kulka prowadzona radialnie nie może wykończyć powierzchni: na ścianie przy równiku kulki, na obszarze węższym niż kulka albo tam, gdzie zadany chwyt lub oprawka znalazłyby się w odległości do 0.5 mm od części. Uwaga wymienia każdy rodzaj zatrzymania wraz z jego pozycjami osiowymi i pozostawionym tam materiałem półfabrykatu. Weryfikacja nie zgłasza brakującego przejścia, więc wykończ ten materiał inną operacją. W przypadku takiej części kąt wyprzedzenia, pochylenie boczne, pas radialny, wskazane ściany i elementy Do not touch są odrzucane z komunikatem, który je wymienia. Każdy zamknięty pierścień obraca oś A o jeden pełny obrót w tym samym kierunku, więc A nawija się pierścień po pierścieniu, a następna operacja ją odwija. Kosztuje to czas cyklu: przy prędkości osi A równej 360 stopni na minutę każdy pierścień trwa co najmniej jedną minutę. Uwaga w programie podaje liczbę obrotów.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Walce wysokości w operacjach z osią obrotową

Wysokość będąca promieniem względem osi obrotu jest pokazywana w widoku 3D jako przezroczysty walec wokół tej osi. Ma kolor swojej wysokości (odstęp bezpieczeństwa, powrót, góra, dół), okrąg na każdym końcu, linie wzdłuż długości, lekkie wypełnienie i etykietę z nazwą. Zaczyna się nieco przed półfabrykatem i kończy nieco za nim. Bez półfabrykatu obejmuje długość modelu.

- W operacjach Rotary Contour, Rotary Parallel i Rotary Offset walec stoi tam, gdzie porusza się **wierzchołek narzędzia**. Wysokość bez promienia jest wartością Z i jest pokazywana jako płaska płaszczyzna. Gdy **Clearance radius** jest włączony, szybkie ruchy używają tego promienia odstępu bezpieczeństwa, a nie wartości Clearance Z znajdującej się nad nim na stronie.
- W Rotary Parallel z ustawieniem **Stock to leave** szybkie ruchy i łączniki przebiegają o wartość naddatku dalej na zewnątrz niż walec. Na przykład przy naddatku 0.5 mm do pozostawienia walec odstępu bezpieczeństwa o promieniu 16.2 mm ma szybkie ruchy na promieniu 16.7 mm.
- W operacjach Rotary Flow i Rotary Guided walec stoi tam, gdzie porusza się **środek kulki**. Etykieta z nazwą i legenda wysokości zawierają napis "(ball center)" (środek kulki).
- W operacjach Rotary Contour i Rotary Parallel łączniki przeskakują na mniejszym z dwóch promieni. Jeśli ustawisz tam wysokość powrotu (Retract) powyżej odstępu bezpieczeństwa (Clearance), jej walec jest pokazywany na promieniu odstępu bezpieczeństwa.
- Walec podąża za wartością podczas jej edycji. Legenda wysokości podaje wartość z literą "R".
- Kliknięcie przechodzi przez walec do części. Walec nie zmienia żadnego toru narzędzia.
- Jeśli widok nie pokazuje walca, nie można odczytać osi lub promienia. Na przykład "Stock OD" (średnica zewnętrzna półfabrykatu) wymaga półfabrykatu.

<a id="rotary-parallel"></a>

## Rotary Parallel (obróbka równoległa z osią obrotową)

<!-- catalog:examples:start -->
**Przykłady**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Widok przejść wzdłuż pręta w kolejnych położeniach osi obrotowej.](../../../operation-paths.svg#RotaryParallel)

**Zastosowanie:** obróbka wykańczająca toczonego pręta przejściami wzdłuż jego dopasowanej osi, rozmieszczonymi na obwodzie. Wybierz ją dla pręta leżącego na stole.

Ustawienia jak w Rotary Contour (wraz z uwagą o **Clearance radius** na karcie Heights), a dodatkowo **Stepover** (Auto: według prawa wysokości grzbietu, na obwodzie; podana wartość to odstęp na obwodzie). Wysokości są tu odczytywane jako promienie wokół osi pręta. Widok 3D pokazuje ustawiony promień jako przezroczysty walec (patrz [Walce wysokości](#height-cylinders-of-the-rotary-kinds)).

**Narzędzie.** Frez kulkowy, płaski frez trzpieniowy lub frez z promieniem naroża. Dwa ostatnie prowadzone są po przejściach freza kulkowego, a każdy punkt jest odsuwany, aż rzeczywisty frez oprze się o część.

> Programu z płaskim frezem trzpieniowym lub frezem z promieniem naroża **nie można jeszcze przetworzyć postprocesorem**. Sprawdzenie wykrywa wcięcie w część przez rzeczywisty frez, ale nie mierzy materiału, który frez pozostawia, dlatego przetwarzanie postprocesorem jest odrzucane. Do części, którą chcesz obrobić, użyj narzędzia typu frez kulkowy.

Z tymi dwoma narzędziami operacja odrzuca, wymieniając w komunikacie z nazwy:

- część, która nie jest okrągła;
- naddatek na wykończenie;
- elementy **Do not touch**;
- kąt wyprzedzenia lub opóźnienia;
- wskazane ściany;
- radialną wysokość górną lub dolną;
- półfabrykat sięgający poza któryś koniec modelu;
- narzędzie, które nie skrawa w swojej osi, tam gdzie potrzebowałoby wejścia po pochylni.

**Stock to leave** na karcie Passes (mm, domyślnie 0) pozostawia na części radialny naddatek, tak jak w Rotary Flow (patrz tam [Naddatek na wykończenie](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Głębokość skrawania w Rotary Parallel

**Stepdown (radial)** na karcie Passes (mm, domyślnie puste) obrabia pręt zgrubnie poziomami, tymi samymi przejściami, które go wykańczają, tak jak w Rotary Flow (o poziomach, pomijanych pustych przejściach, walcach łączników i **Max passes** patrz [Głębokość skrawania w Rotary Flow](#stepdown-on-rotary-flow)). Różnice:

- Przejścia są planowane jeden raz, przy wartości **Stock to leave** ustawionej w operacji. Każdy poziom utrzymuje te przejścia na zewnątrz własnego walca wokół osi obrotu, więc każdy poziom jest rastrem, jaki wykonuje obróbka wykańczająca, uniesionym tam, gdzie część leży wewnątrz walca.
- Przy pomijaniu pustych przejść półfabrykat jest odczytywany jako walec opisany wokół półfabrykatu danego zamocowania, a nie położenie po położeniu. Dlatego nad prętem stopniowanym więcej pustych przejść wykonuje się z posuwem niż w Rotary Flow, nigdy mniej. Przy wyprzedzeniu lub opóźnieniu ruchy, którymi poziom wyżej już skrawał, są ponownie wykonywane z posuwem.
- Każdy poziom wchodzi wzdłuż promienia w każdy odcinek, który skrawa. Dlatego głębokość skrawania wymaga freza kulkowego skrawającego w osi: narzędzie, które musi wchodzić po pochylni, jest odrzucane, a komunikat wymienia je z nazwy.
- Drabinka poziomów odczytuje swoją górę z półfabrykatu zamocowania, a dół z części. Podana radialna wartość **Top** lub **Bottom** na karcie Heights jest odrzucana, a komunikat wymienia ją z nazwy; pasmo Z (Top i Bottom w Part Z) nadal ogranicza przejścia wzdłuż pręta. Wskazane ściany utrzymują przejście każdego poziomu nad wskazaniami.
- Elementy **Do not touch** są omijane tylko przy pojedynczym przejściu. Głębokość skrawania przy jakimkolwiek takim elemencie jest odrzucana, a komunikat wymienia go z nazwy: usuń te elementy albo pozostaw głębokość skrawania pustą. Część, która nie jest bryłą obrotową (przejścia owijające), również nie przyjmuje głębokości skrawania.
- Każdy poziom jest sprawdzany względem części z zaplanowanym frezem kulkowym. Obok ścianki zwróconej w poprzek promienia (bok rowka wpustowego) poziom, który musiałby wycofać się w tę ściankę, jest odrzucany, a komunikat wymienia go z nazwy; taki poziom nigdy nie jest skrawany.
- Puste pole daje ten sam program co wcześniej, a plik projektu nie zapisuje tych kluczy. Przez MCP ustaw `stepdown` i `max_passes` w `params` polecenia `add_operation` lub `edit_operation`. Głębokość skrawania, która nie jest większa od 0, wartość Max passes poniżej 1 lub Max passes bez głębokości skrawania są odrzucane przy zastosowaniu lub przy otwieraniu pliku.

**Częste odmowy:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (przedmiot stoi na swojej osi – przejściami wzdłuż stojącego pręta są jego pierścienie: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel odczytuje wysokość jako promień wokół osi pręta, a podana wartość nie wychodzi poza promień przedmiotu – zwiększ ją); "Rotary Parallel: a stepdown needs the setup's stock ..." (głębokość skrawania wymaga półfabrykatu zamocowania); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (głębokość skrawania odczytuje górę z promienia półfabrykatu, a dół z części); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (przy głębokości skrawania wejście w każdy odcinek następuje wzdłuż promienia i wymagany jest frez kulkowy skrawający w osi); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (potrzeba N poziomów, a max passes wynosi M – zwiększ max passes lub głębokość skrawania); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (głębokość skrawania nie uwzględnia elementów „Do not touch” – usuń je w tej operacji albo pozostaw głębokość skrawania pustą); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (głębokość skrawania tworzy radialne poziomy przejść na części obracającej się wokół swojej osi, a ta część nie jest bryłą obrotową); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes ogranicza liczbę poziomów głębokości skrawania – ustaw stepdown albo wyczyść max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (Rotary Parallel z płaskim frezem trzpieniowym: dobieg i wybieg przejścia, którego ruchy są dodawane po osadzeniu narzędzia i sprawdzone dla kuli, nie jest jeszcze sprawdzony dla narzędzia płaskiego ani z zaokrąglonymi narożami – ustaw dobieg i wybieg przejścia na none) (tak samo z "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (łuk stycznego dobiegu i wybiegu jest sprawdzany względem części, a nie względem półfabrykatu pozostawionego przez poziomy głębokości skrawania – wyłącz styczny dobieg i wybieg albo pozostaw głębokość skrawania pustą).

**Do not touch** na **Geometry > Boundary** chroni ściany modelu lub łańcuchy krawędzi, tak jak w 3D Finish (o tym, jak przejścia się przy nich zatrzymują, patrz [Rotary Guided](#rotary-guided)).

## Rotary Offset

<!-- catalog:examples:start -->
**Przykłady**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Widok przejść, którymi obróbka zgrubna owija toczony przedmiot obrabiany.](../../../operation-paths.svg#RotaryOffset)

**Zastosowanie:** obróbka zgrubna toczonego pręta przez owijanie: każdy poziom zdejmuje z powierzchni zewnętrznej warstwę o grubości radialnego dosuwu, a przejścia są rozłożone wokół pręta. Wybierz tę operację do obróbki zgrubnej przed Rotary Contour lub Rotary Parallel.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top Z (górne Z) / Bottom Z (dolne Z) | pozycje wzdłuż dopasowanej osi; drabinka poziomów wykonuje obróbkę zgrubną tylko między nimi |
| Heights (wysokości) | Clearance radius (promień odstępu bezpieczeństwa) | wyłączone; gdy jest włączone, wiersz Clearance Z jest ukryty: Rotary Offset nie odczytuje Clearance Z, a jego wartość wraca po wyłączeniu promienia. Top Z pozostaje: to pozycja wzdłuż osi |
| Heights (wysokości) | Stepdown (głębokość skrawania, radialna) | 5 |
| Passes (przejścia) | Stepover (szerokość frezowania) | 3, jako długość łuku w rozwinięciu wokół pręta |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0 |
| Passes (przejścia) | Strategy (strategia) | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes (przejścia) | Lead / side tilt / max tilt (wyprzedzenie / wychylenie boczne / maksymalne wychylenie) | 0 / 0 / 90 |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 (budżet weryfikacji) |
| Lead in (dobieg) / Lead out (wybieg) | Entry (wejście) | Zagłębianie (Plunge), w dół w kierunku radialnym (także Ramp, Helix, Arc) |
| Lead in (dobieg) / Lead out (wybieg) | Level end (koniec poziomu) | Proste uniesienie (także Arc) |

**Wejście i koniec poziomu.** Gdy **Entry** ma wartość **Plunge**, każdy poziom zaczyna się zanurzeniem w półfabrykat w dół w kierunku radialnym. **Ramp** i **Helix** schodzą na każdy poziom wzdłuż przejścia lub wokół otworu. Kąt pochylni i kąt linii śrubowej to rzeczywiste kąty na końcówce narzędzia, przy promieniu danego poziomu, a nie na rozwiniętym arkuszu, więc żaden fragment wejścia nie jest bardziej stromy niż ustawiony kąt (w środku kuli, położonym dalej na zewnątrz, jest łagodniejszy). Linia śrubowa zadana podziałką zachowuje to obniżenie na obrót. Ramp bez własnego kąta porusza się zygzakiem pod kątem pochylni między poziomami. Gdy **Entry** ma wartość **Plunge**, nic nie jest odwzorowywane: łącznik poziomów Keep down, który schodzi po pochylni wzdłuż pierścienia, zachowuje swój kąt pochylni między poziomami mierzony na rozwiniętym arkuszu. Gdy **Level end** ma wartość **Arc**, każdy poziom kończy się łukiem ćwierćkołowym wznoszącym się wzdłuż ostatniego przejścia zamiast prostego uniesienia. Jego promieniem jest promień łuku, a jeśli nie ustawiono promienia łuku, średnica narzędzia.

Każde wejście i każdy wybieg muszą zmieścić się w obszarze oczyszczonym przez dany poziom, poniżej promienia odstępu bezpieczeństwa, i nie mogą kolidować z częścią w programie z ustawionymi pozami narzędzia. Jeśli któryś się nie mieści, ten poziom zachowuje zagłębianie lub proste uniesienie. Wiersz stanu wskazuje poziom przez jego promień i podaje przyczynę, na przykład "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead" (poziom R: wybieg: miejsce na łuk wybiegu jest zablokowane – zamiast niego proste uniesienie). Jeśli w programie z ustawionymi pozami wejście lub wybieg przebiega zbyt blisko części (chodzi o frez kulkowy lub narzędzie nad nim wzdłuż jego pozy, pochylone z ewentualnym wyprzedzeniem lub wychyleniem bocznym: jego ostrza, chwyt i oprawkę narzędziową na ich własnych średnicach albo narysowaną szyjkę narzędzia i zamodelowany korpus oprawki, jeśli je ma), wszystkie poziomy używają zagłębiania i prostego uniesienia, a wiersz stanu podaje dlaczego. Ten program jest sprawdzany w taki sam sposób; jeśli również nie przejdzie sprawdzenia, operacja zostaje odrzucona z podaniem obu przyczyn. **Level end: Arc** jest dostępne tylko w Rotary Offset. Przez MCP jest to parametr operacji `links.approach.level_exit_arc` (`true` dla łuku). Plik projektu zapisuje ten klucz tylko wtedy, gdy łuk jest włączony.

Gdy **Strategy** ma wartość **Zigzag**, każdy poziom wykańcza swoje ścianki pierścieniem zamykającym. Usuwa to grzbiety między końcami rzędów na powierzchniach płaskich i innych ściankach prostopadłych do rzędów. Pierścień owijający pełny obrót pomija zdublowane krawędzie szwu, więc nie skrawa dwukrotnie tej samej linii szwu. Granica, która nie przechodzi przez szew dookoła, zamyka się normalnie. Sprawdź wygenerowany tor; nie zmienia to opisanych poniżej odmów Adaptive związanych ze szwem.

Owijanie rozcina część wzdłuż jednego szwu. Jeśli przy żadnym kącie szew nie omija operacji modelowych części, na przykład na bębnie stopniowanym z pliku STEP z kieszenią nawiniętą na jego powierzchnię zewnętrzną, owijanie prowadzi szew prosto przez gładki pas powierzchni zewnętrznej lub przez denko, pośrodku najszerszego takiego pasa, z dala od wszystkich operacji modelowych. Część jest odrzucana tylko wtedy, gdy któraś operacja modelowa obiega ją dookoła, tak że każdy kąt na nią trafia.

**Typowe odmowy:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (owinięcie wokół osi obrotowej wymaga zamkniętej bryły, ale siatka jest otwarta: krawędzie ograniczają tylko jedną ściankę, czyli w powłoce jest dziura); "at every angle the seam could take (a feature all the way round), ..." (przy każdym kącie, jaki mógłby przyjąć szew, występuje element biegnący dookoła); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (element nietoczony, taki jak spłaszczenie, rowek wpustowy lub otwór poprzeczny, przecina szew owinięcia wokół osi obrotowej); "the wrapped work has no radial extent to rough" (owinięty przedmiot nie ma radialnego zakresu do obróbki zgrubnej); "the height window leaves no station of the work to rough" (zakres wysokości nie pozostawia żadnego miejsca przedmiotu do obróbki zgrubnej).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Widok przejść przepływowych, które płynnie przechodzą między dwiema wybranymi krawędziami śrubowymi na toczonym wirniku.](../../../operation-paths.svg#RotaryFlow)

**Zastosowanie:** obróbka wykańczająca śrubowego pasa na toczonej części, takiego jak bok wirnika śrubowego lub rowek spiralny, na ciągłej osi obrotowej w układzie 4-osiowym. Przejścia płynnie przechodzą od jednej wybranej krawędzi prowadzącej do następnej, więc każde przejście podąża za linią śrubową. Wybierz tę operację, gdy pierścienie (Rotary Contour) lub proste przejścia (Rotary Parallel) przecinają pas pod niekorzystnym kątem.

**Wybór:** jeden lub więcej łańcuchów krawędzi na karcie Geometry: krawędzie pasa. Nie ma Top Z ani Bottom Z: pas ograniczają wybrane łańcuchy. Wybrane łańcuchy są odczytywane jako jeden uporządkowany zestaw:

- Dwa łańcuchy obrabiają jeden pas między sobą.
- Trzy lub więcej łańcuchów obrabia po jednym pasie dla każdej sąsiedniej pary. Łańcuch będący wspólną granicą otrzymuje jedno przejście, a nie dwa.
- Pojedynczy łańcuch śrubowy obrabia pełny obrót: jego drugą krawędzią jest następny zwój tego samego łańcucha.
- Łańcuch biegnący przeciwnie do łańcucha z pary jest przechodzony wstecz, o czym informują uwagi. Nie trzeba odwracać wyboru.

Rotary Flow odrzuca zestaw prowadnic, w którym dowolne dwa łańcuchy prowadzące stykają się lub przecinają, nie tylko sąsiednie. Komunikat odmowy wymienia obie prowadnice i punkt przecięcia.

**Oś obrotu.** Oś jest określona, a nie tylko dopasowana: jest to własna oś operacji, a w przeciwnym razie oś obrotowa maszyny przechodząca przez przesunięcie punktu zerowego. Gdy nie ma żadnej z nich, oś jest dopasowywana do modelu tak jak dla Rotary Contour.

Podana oś nie wymaga bryły obrotowej. Walec ścięty ukośnie (jeden koniec prostopadły, drugi ścięty pod kątem), wirnik śrubowy, część owalna lub z garbami oraz część ze spłaszczeniem w kształcie litery D przyjmują podaną linię, niezależnie od tego, czy jest to własna oś operacji, czy linia osi obrotowej maszyny. Moduł oceniający odczytuje samą podaną linię i nigdy nie dopasowuje jej ponownie. Gdy wiarygodne dopasowanie części leży na tej samej linii, podana linia jest akceptowana. Gdy wiarygodne dopasowanie leży na innej linii, operacja jest odrzucana z komunikatem, który wymienia własną dopasowaną oś części i prosi o wyrównanie części, a podana linia nigdy nie jest po cichu zastępowana. Część bez wiarygodnej osi obrotu (o dowolnym kształcie) przyjmuje pierwszą podaną linię. W części, która jest bryłą obrotową z kilkoma elementami na końcach, takimi jak skośna płaszczyzna końcowa, bramka toleruje mniejszość ścianek, które nie są z nią zgodne. Kula sięga do zagłębień części z garbami, a kontrola przestrzeni zakreślanej przez kulę nadal sprawdza każdy wygenerowany ruch względem każdej ścianki. Pozostałe rodzaje operacji obrotowych nadal odrzucają część, która nie jest bryłą obrotową.

**Keep the cut off the tool's tip.** Na wierzchołku frez kulkowy obraca się prawie bez prędkości skrawania, więc trze zamiast skrawać. Ten wiersz na karcie Passes odsuwa przejście od osi narzędzia jedną z dwóch metod, które służą temu samemu. Wybierz metodę z listy rozwijanej; pod listą pojawiają się tylko wiersze tej metody, z jednym wierszem opisującym, co robi ona na maszynie:

- **Off** (domyślnie): narzędzie stoi nad osią i skrawa swoją osią.
- **Tilt the tool**: wiersze **Tool lead angle**, **Side tilt angle** i **Max tilt**. Narzędzie wychyla się od kierunku radialnego o podane kąty; **Max tilt** to stożek, w którym może się mieścić wychylenie, i nie ogranicza niczego innego. Na maszynie z dwiema osiami obrotowymi obie poruszają się, aby utrzymać wychylenie. Na maszynie z jedną osią obrotową (stół 4-osiowy) kąt wyprzedzenia obraca narzędzie wokół tej osi obrotowej, wychylając je w tę stronę, w którą dane przejście obraca się wokół osi; przejście biegnące wzdłuż osi lub obracające się w obie strony (prowadnica w kształcie litery S) jest odrzucane podczas generowania, a komunikat je wskazuje; tak samo odrzucane jest wychylenie boczne, które wychyla narzędzie w kierunku osi obrotowej. Na centrum tokarsko-frezarskim, którego jedyną osią obrotową jest oś C wrzeciona, zapis C utrzymuje narzędzie napędzane na jego radialnym stanowisku, więc każde wychylenie jest odrzucane podczas generowania, a komunikat je wskazuje. Narzędzie przyjmuje wychyloną orientację przejścia w powietrzu, nad częścią, i zagłębia się już w tej orientacji.
- **Shift the tool**: wiersz **Lateral shift**. Narzędzie pozostaje wyprostowane, w kierunku radialnym, a kula stoi o tę wartość obok osi, więc skrawa jej bok, a nie wierzchołek: wartość dodatnia oznacza przód (-Y maszyny, dla osi A wokół +X), a wartość ujemna tył. Wysokości pozostają składową radialną. Przesunięcie wymaga podanej osi (własnej osi operacji lub osi obrotowej maszyny); przy osi dopasowanej jest odrzucane, ponieważ oś dopasowana nie ma przodu ani tyłu. Przesunięcie zbyt duże, aby kula mogła sięgnąć części, jest odrzucane, a komunikat je wskazuje.

Zmiana metody na liście rozwijanej nie zmienia żadnej wartości: stara metoda pozostaje w programie, dopóki nie ustawisz wartości nowej, i dopiero wtedy stara zostaje odłożona. **Off** ustawia obie metody na 0; dopóki strona pozostaje na tej operacji, ponowne wybranie metody przywraca jej wartości. Projekt, który podaje zarówno wychylenie, jak i przesunięcie (zapisany, zanim zaczęły się wzajemnie wykluczać, albo ustawiony przez MCP), pokazuje ten wybór jako wymagający poprawienia, z rozwiniętymi wierszami obu metod, a generowanie go odrzuca: "Rotary Flow: lead/side tilt and shift both set; pick one" (ustawiono jednocześnie wychylenie wyprzedzające lub boczne oraz przesunięcie; wybierz jedno). Ustaw jedną z nich na 0 albo wybierz metodę, którą chcesz zachować.

**Narzędzie.** Frez kulkowy, płaski frez trzpieniowy lub frez toroidalny. Dwa ostatnie podążają po przejściach przepływowych freza kulkowego: każdy punkt jest odsuwany na zewnątrz wzdłuż osi narzędzia, aż rzeczywisty frez oprze się na części. Na płaskiej powierzchni narzędzie stoi prostopadle do niej, tak jak w pozycji kulki, i przechodzi przez nią jednym ruchem.

> Programu z płaskim frezem trzpieniowym lub frezem z promieniem naroża **nie można jeszcze przetworzyć postprocesorem**. Sprawdzenie wykrywa wcięcie w część przez rzeczywisty frez, ale nie mierzy materiału, który frez pozostawia, dlatego przetwarzanie postprocesorem jest odrzucane. Do części, którą chcesz obrobić, użyj narzędzia typu frez kulkowy.

Z tymi dwoma narzędziami operacja odrzuca, wymieniając w komunikacie z nazwy:

- naddatek na wykończenie;
- głębokość skrawania;
- najazd i zjazd przejścia: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (najazd i zjazd przejścia, którego ruchy są planowane i sprawdzane dla kulki, nie jest jeszcze sprawdzony dla narzędzia płaskiego ani toroidalnego – ustaw najazd i zjazd przejścia na brak);
- kąt wyprzedzenia lub opóźnienia;
- przesunięcie boczne;
- style łączenia **Spiral** i **Spiral lap** (użyj **Lift**).

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance radius (promień odstępu bezpieczeństwa) | 25 nad wierzchem półfabrykatu, odczytywane jako promień do środka kuli względem osi; wyświetlane jako [walec](#height-cylinders-of-the-rotary-kinds) |
| Heights (wysokości) | Retract radius (promień powrotu) | wył.: połączenia na promieniu odstępu bezpieczeństwa |
| Passes (przejścia) | Rotation axis (oś obrotu) | zgodnie z maszyną |
| Passes (przejścia) | Przejście z dala od wierzchołka narzędzia | Off: kula stoi nad osią |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0: kula prowadzona po części |
| Passes (przejścia) | Stepdown (głębokość skrawania, radialna) | Jedno przejście: cała głębokość na jednym poziomie (zobacz [Głębokość skrawania w Rotary Flow](#stepdown-on-rotary-flow)) |
| Passes (przejścia) | Max passes (maks. liczba przejść) | Bez limitu; pokazywane po ustawieniu głębokości skrawania |
| Passes (przejścia) | Stepover (szerokość frezowania) | Auto: według zależności na wysokość grzbietu; podana wartość to odstęp na największym promieniu pasa |
| Passes (przejścia) | Link style (styl łączenia) | Lift |
| Passes (przejścia) | Wyprzedzenie / wychylenie boczne / maks. wychylenie (Tilt) | 0 / 0 / 90 |
| Passes (przejścia) | Przesunięcie boczne (Shift) | 0 |
| Passes (przejścia) | Cusp height (wysokość grzbietu) | 0.05: dopuszczalna wysokość grzbietu między przejściami |
| Lead in (dobieg) / Lead out (wybieg) | Tangential lead (styczne wejście i wyjście) | wył.: radialne zagłębianie na początek każdego przejścia i radialne uniesienie z jego końca; wł.: promień w mm (2 po włączeniu) |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) / Climb milling (frezowanie współbieżne) | 1200 / 300 / wł. |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Naddatek w operacjach z osią obrotową i frezem kulistym

**Stock to leave** na karcie Passes (mm, domyślnie 0) pozostawia materiał na części dla późniejszego przejścia. Działa tak samo w Rotary Flow, Rotary Guided i Rotary Parallel. Środek kuli stoi o tyle dalej od części, wzdłuż normalnej do powierzchni: operacja planuje na części kulę o promieniu `r + stock to leave`. Ograniczniki stromego końca, ograniczniki cienkiego końca i zabezpieczenia przestrzeni zakreślanej przez kulę są obliczane dla tej większej kuli, więc każdy ruch zachowuje naddatek. Program NC nadal podaje wierzchołek rzeczywistej kuli.

- Użyj go do obróbki zgrubnej lub półwykańczającej dużą kulą, a następnie wykończ tym samym rodzajem operacji i mniejszą kulą przy wartości 0.
- Verify ocenia program względem części powiększonej o naddatek. Naddatek nie jest zgłaszany jako materiał resztkowy. Kula wchodząca w naddatek oznacza wcięcie w część. Grzbiet między przejściami jest mierzony dla rzeczywistej kuli na powiększonej powierzchni, więc jest to grzbiet, który pozostawia rzeczywista kula.
- Limit odstępu między przejściami wynika z rzeczywistej kuli. Odstęp zbyt duży dla rzeczywistej kuli przy wartości 0 jest odrzucany także z naddatkiem.
- 0 daje ten sam program co wcześniej, a plik projektu nie zapisuje tego klucza.
- Wartość ujemna jest odrzucana przy jej zastosowaniu lub otwarciu pliku. Wartość tak duża, że powiększona kula nie ma skończonego rozmiaru, jest odrzucana przy generowaniu.
- Uwagi podają naddatek.
- Promienie odstępu bezpieczeństwa i powrotu są promieniami do środka kuli, więc się nie zmieniają. W Rotary Parallel są to promienie do wierzchołka: szybkie ruchy i połączenia leżą wtedy o naddatek dalej na zewnątrz.
- W Rotary Parallel podany pas radialny ogranicza przejście: przejścia pozostają z naddatkiem między podanymi Top R i Bottom R. Jeśli przejście nie może pozostać w pasie, operacja jest odrzucana, a komunikat wskazuje ten ruch. W Rotary Guided pas jest podany w promieniach do środka kuli, więc naddatek go nie zmienia.
- Następna operacja jest oceniana względem zadeklarowanego półfabrykatu, a nie półfabrykatu pozostawionego po przejściu z naddatkiem. Jest to bezpieczne, ale następna operacja może zgłosić połączenie lub oprawkę w materiale półfabrykatu, który został już usunięty.

<a id="stepdown-on-rotary-flow"></a>

### Głębokość skrawania w Rotary Flow

**Stepdown (radial)** na karcie Passes (mm, domyślnie puste) wykonuje obróbkę zgrubną pasa poziomami, tym samym wzorem przepływu, który go wykańcza. Każdy poziom to wzór obróbki wykańczającej utrzymywany na zewnątrz walca wokół osi obrotu:

- Walec pierwszego poziomu leży o jedną głębokość skrawania do wewnątrz od zewnętrznego promienia półfabrykatu danego zamocowania. Każdy kolejny poziom trzyma się o jedną głębokość skrawania dalej do wewnątrz. Ostatni poziom to sam wzór obróbki wykańczającej, z własną wartością **Stock to leave** operacji (lub na części, gdy wynosi ona 0).
- Tam, gdzie część leży wewnątrz cylindra poziomu, ten poziom prowadzi po cylindrze. Tam, gdzie część wystaje poza niego, poziom prowadzi po części. Dzięki temu na żadnym stanowisku wzdłuż osi żaden poziom nie wykonuje przejścia głębszego niż jedna głębokość skrawania poniżej poziomu nad nim, mierząc radialnie. Obowiązuje to zarówno w rowku zbyt wąskim dla górnych poziomów, jak i na otwartej średnicy.
- Każdy poziom jest sprawdzany względem części powiększonej o naddatek na wykończenie, według tej samej zasady co przy naddatku na wykończenie. Verify usuwa materiał półfabrykatu ruch po ruchu, więc chwyt i oprawka narzędziowa każdego poziomu są sprawdzane względem półfabrykatu, jaki zostawiły poziomy przed nim.
- **Puste przejścia są pomijane.** Ruch, w którym całe narzędzie pozostaje poza półfabrykatem, nie jest wykonywany z posuwem. Ruch, w którym poziom wyżej wykonał już to przejście, również nie jest ponownie wykonywany z posuwem. Przy stylu połączenia **Lift** przejście jest wykonywane w odcinkach, które faktycznie skrawają. Między dwoma odcinkami narzędzie wykonuje powrót na cylinder połączeń, indeksuje i wykonuje zagłębianie, tak jak między dwoma przejściami. Poziom, który niczego nie skrawa, jest pomijany.
  - Półfabrykat jest odczytywany dookoła osi, położenie po położeniu: pręt stopniowany albo pręt, w którym wcześniejsza obróbka zgrubna zostawiła rowek lub spłaszczenie, jest odczytywany w swoim rzeczywistym kształcie, a nie jako cylinder opisany wokół niego. Każda ścianka siatki półfabrykatu liczy się według swojego najbardziej zewnętrznego naroża, ponieważ siatka pręta okrągłego jest wielokątem z cięciw, a rzeczywisty pręt sięga do naroży. Dlatego płaskie boki półwyrobu prostopadłościennego lub sześciokątnego liczą się na całej swojej szerokości według swoich naroży.
  - Test odczytuje całe narzędzie wzdłuż ruchu: kulę, ostrza, chwyt i oprawkę narzędziową (tak, jak podaje je biblioteka narzędzi; nic powyżej oprawki). Przy kącie wyprzedzenia lub bocznym wychyleniu narzędzie odchyla się od kierunku radialnego i ruch nad niskim stopniem może mimo to wprowadzić ostrza lub chwyt w wysoki stopień obok. Taki ruch wykonuje przejście skrawające.
  - Bez kąta wyprzedzenia i bez bocznego wychylenia ruch jest tym samym ruchem co na poziomie wyżej, gdy oba jego środki kuli leżą poza cylindrem tamtego poziomu. Przy kącie wyprzedzenia lub bocznym wychyleniu położenie narzędzia zależy od kierunku ruchu, więc ruch liczy się jako ruch poziomu wyżej tylko wtedy, gdy któryś poziom wyżej wykonał dokładnie ten sam ruch: te same punkty wierzchołka i te same położenia narzędzia.
  - Siatka półfabrykatu musi być zamknięta. Jeśli nie jest, funkcja głębokości skrawania odczytuje cylinder opisany wokół niej, a Notes o tym informują.
  - To, co usunęły wcześniejsze operacje frezowania w tym samym zamocowaniu, również liczy się jako puste przejście: indeksowana (3+2) obróbka zgrubna, obróbka zgrubna z osią obrotową lub 3-osiowa, wykonana monolitycznym frezem trzpieniowym, frezem toroidalnym lub frezem kulkowym. Notes podają, ile operacji odczytano. Liczy się tylko to, w czym te narzędzia na pewno wykonały przejście, o kilka setnych milimetra do wewnątrz ich torów. W razie wątpliwości ruch wykonuje przejście skrawające.
  - Narzędzie jest odczytywane na podstawie swoich wartości liczbowych (średnica, promień naroża, długość ostrzy), a nie na podstawie narysowanego kształtu frezu.
  - Nie są odczytywane: cykle otworów, toczenie, narzędzia składane z płytkami wymiennymi, wyłączone operacje, elementy folderu wzoru ani tory z korekcją w sterowaniu. Operacja, która nie została jeszcze wygenerowana, również nie jest odczytywana. Operacja z głębokością skrawania w folderze wzoru nie odczytuje żadnej wcześniejszej operacji.
  - Nic nie jest odczytywane, gdy program pozwala sterowaniu wygładzać lub zaokrąglać tor: **Smoothing** włączone w opcjach postprocesora aktywnego zamocowania lub własnego zamocowania operacji z głębokością skrawania (niezależnie od rodzaju wcześniejszej operacji); Fanuc ze sterowaniem zarysem AI (AI contour control); LinuxCNC ze sterowaniem torem G64 P (ustawienie domyślne); Tormach PathPilot, Mach3, Mach4 i TinyG, których nagłówki zawsze zapisują G64; plik skryptu postprocesora albo postprocesor niewymieniony tutaj, albo zmodyfikowana kopia dostarczonego postprocesora. Aby operacja z głębokością skrawania odczytała wcześniejsze przejścia, użyj LinuxCNC ze sterowaniem torem G61 albo postprocesora, który nie zapisuje żadnego słowa wygładzania toru.
  - Postprocesor lub opcje postprocesora wybrane dopiero przy generowaniu kodu (`cam.post` w skrypcie albo `--cps` i `--post-option` w wierszu poleceń) są sprawdzane w tym momencie. Jeśli wygładzają tor, a operacja z głębokością skrawania odczytała wcześniejsze przejścia, program odmawia postprocesowania, a komunikat wymienia tę operację. Wybierz ten postprocesor i te opcje dla zamocowania i ponownie wygeneruj operację z głębokością skrawania: wtedy wykona ona także te puste przejścia.
  - Żadne przejście wykonane przed cyklem sondy impulsowej, który ustawia przesunięcie punktu zerowego, nie jest odczytywane: sonda przesuwa układ współrzędnych. Wyłączona operacja sondowania nie trafia do programu i niczego nie przesuwa.
  - Przyjmuje się, że korekcje długości i zużycia narzędzia oraz wygładzanie, które sterowanie stosuje zgodnie z własnymi ustawieniami, są ustawione przez operatora, tak jak przy każdej innej operacji. Na sterowaniu, które domyślnie wygładza (na przykład Haas z domyślnie włączonym G187 albo Fanuc, którego sterowanie zarysem AI (AI contour control) ustawia się parametrem), wyłącz tę funkcję albo nie stosuj głębokości skrawania po wcześniejszych operacjach.
  - Puste przejścia położone głębiej, niż mogą sięgnąć ostrza kuli, nie są pomijane.
  - Gdy wcześniejsza operacja się zmieni, zostanie przeniesiona w inne miejsce programu lub wyłączona albo gdy zmieni się postprocesor, jego opcje lub **Smoothing**, operacja z głębokością skrawania staje się nieaktualna: wygeneruj ją ponownie.
  - Jeśli po wcześniejszych operacjach nie zostało nic do skrawania (żadne przejście), głębokość skrawania jest planowana tak, jakby nie wykonały żadnego przejścia, a Notes o tym informują.
- Cylindry połączeń i odstępu bezpieczeństwa są w razie potrzeby podnoszone tak, aby kula omijała półfabrykat. Notes informują, kiedy tak się dzieje.
- **Max passes** ogranicza liczbę poziomów. Półfabrykat, który wymaga większej liczby poziomów, jest odrzucany i nigdy nie jest obrabiany w mniejszej liczbie poziomów. Tę wartość można ustawić tylko razem z głębokością skrawania: przywrócenie głębokości skrawania do jednego przejścia usuwa tę wartość.
- Notes podają głębokość skrawania, poziomy i ich cylindry, ruchy pominięte na każdym poziomie oraz każdy pominięty poziom.
- Puste pole daje taki sam program jak dotąd, a plik projektu nie zapisuje tych kluczy. Przez MCP ustaw `stepdown` i `max_passes` w `params` polecenia `add_operation` lub `edit_operation`.
- **Przy spiralnym stylu połączenia** każdy poziom to cała spirala, utrzymywana na zewnątrz cylindra danego poziomu, a narzędzie nie unosi się w obrębie poziomu. Ostatni poziom to sama spirala obróbki wykańczającej. Między dwoma poziomami narzędzie odjeżdża na cylinder odstępu bezpieczeństwa, indeksuje i wykonuje zagłębianie z posuwem zagłębiania.
  - Puste przejścia są pomijane tylko przed pierwszym przejściem skrawającym poziomu i po jego ostatnim przejściu skrawającym. Między nimi narzędzie pozostaje na dole z posuwem roboczym, także tam, gdzie poziom wyżej już wykończył ten obszar. Notes podają, ile ruchów każdego poziomu i ile milimetrów jest wykonywanych z posuwem tam, gdzie nie pozostał już materiał półfabrykatu.
  - **Lift** pomija te puste przejścia, ale w każdej przerwie wykonuje powrót i zagłębianie. Na pręcie okrągłym w okrągłym półwyrobie nie ma prawie nic lub zupełnie nic do pominięcia, a spirala daje krótszy program. Przy owalu lub spłaszczeniu w okrągłym półwyrobie głębokie poziomy wykonują przejście tylko na części każdego obrotu, a spirala porusza się z posuwem dookoła pozostałej części.
  - Każdy poziom obraca oś obrotową w tym samym kierunku, więc kąt tej osi stale rośnie z poziomu na poziom.
  - Tam, gdzie spirala schodzi radialnie w dół po ściance, jak w rowek pierścieniowy, każdy poziom schodzi w tym samym miejscu głębiej niż poziom nad nim, a głębiej położona kula obejmuje szerszy kąt. W tym miejscu bok kuli może napotkać więcej półfabrykatu niż jedną głębokość skrawania, w cienkim pasku wzdłuż ścianki, a jej rdzeń nieco więcej. Na rowku 3 mm obrabianym kulą 2.5 mm z głębokością skrawania 1 mm zmierzyliśmy do 1.06 mm na rdzeniu i 2.56 mm z boku przy **Spiral** oraz 1.13 mm i 2.68 mm przy **Spiral lap**. Każdy poziom, który schodzi w ten sposób, daje ostrzeżenie: operacja pokazuje **Review**, jej strona i lista Issues wymieniają ten poziom, a postprocesowanie nie jest wstrzymywane. Ostrzeżenie uwzględnia tylko tor narzędzia, a nie półfabrykat obok zejścia, dlatego jest ostrożne: może wymienić poziom, którego bok nie przekracza jednej głębokości skrawania przejścia. Użyj **Lift** tam, gdzie to obciążenie ma znaczenie: jego przejścia nie schodzą w ten sposób.
- Głębokość skrawania wymaga półfabrykatu zamocowania. Głębokość skrawania, która nie jest większa od 0, wartość Max passes mniejsza niż 1 lub wartość Max passes bez głębokości skrawania są odrzucane przy ich zastosowaniu lub przy otwieraniu pliku.

**Ograniczenia głębokości skrawania.**

- Poziomy wykonują przejścia tylko w obrębie pasma. Półfabrykat obok pasma, które nie obejmuje całej części, pozostaje na pełnej wysokości. Chwyt lub oprawka narzędziowa na głębokim poziomie mogą uderzyć w tę ściankę. Verify zgłasza wtedy kolizję chwytu lub oprawki i blokuje postprocesowanie. Użyj pasma, które obejmuje półfabrykat, dłuższych ostrzy albo najpierw obrób zgrubnie resztę.
- Głębokość skrawania ogranicza radialną głębokość każdego poziomu. Na ściance nachylonej w poprzek przejścia kula skrawa także bokiem, tak jak przy każdym przejściu obróbki wykańczającej. Obciążenie skrawania nie jest sprawdzane.
- Kąt wyprzedzenia lub boczne wychylenie, którego poprawności nie da się potwierdzić dla przejścia obróbki wykańczającej, jest odrzucane na każdym poziomie, a komunikat wymienia je z nazwy.

**Styl połączeń.** **Lift**, ustawienie domyślne, wykonuje powrót każdego przejścia na cylinder połączeń i przesuwa narzędzie w bok. **Spiral** utrzymuje narzędzie w przejściu. Na pełnym pasie, gdzie obie krawędzie są zamkniętymi pętlami spotykającymi się w granicach szerokości frezowania, pas jest jedną ciągłą spiralą: wchodzi ona na pierwszej krawędzi, obraca się tylko w jedną stronę, przesuwa się o jedną szerokość frezowania na każdy obrót i schodzi na drugiej krawędzi. Nie ma szwu, ruchu łączącego ani owinięcia dłuższą drogą dookoła, więc przy szwie nie zostaje żaden nieobrobiony wąski pasek. Przy otwartej parze krawędzi **Spiral** w każdym okrążeniu przemieszcza się po rampie w poprzek powierzchni pasa o jedną szerokość frezowania; gdzie na powierzchni nie da się potwierdzić, że to przecięcie pasa jest bezpieczne, stosowany jest tam przeskok **Lift**. **Spiral lap** zachowuje ten wzór okrążenia i rampy, także na pełnym pasie. Gdy pas obraca się na osi C o ograniczonym zakresie ruchu, oba style spiralne są odrzucane, a komunikat podaje ich nazwę: nie mają połączenia z powrotem, na którym można by odwinąć oś C. Należy tam użyć **Lift** albo maszyny, której oś C obraca się bez ograniczeń.

**Styczny dobieg i wybieg.** Karta Lead in / Lead out ma ten sam dobieg i wybieg co Rotary Guided. Przy włączonym dobiegu i wybiegu narzędzie nie wykonuje już zagłębiania prosto w dół na początek każdego przejścia ani nie podnosi się prosto z jego końca, gdzie takie ślady zostałyby na gotowym pasie. Wchodzi po półokręgu o podanym promieniu, który spotyka przejście, poruszając się wzdłuż niego, a schodzi po lustrzanym półokręgu. Okrąg leży w płaszczyźnie wyznaczonej przez przejście i kierunek radialny od osi, a narzędzie zachowuje na nim swoją orientację: oś obrotowa nie obraca się podczas dobiegu i wybiegu. Przy kącie wyprzedzenia lub opóźnienia albo przy przesunięciu bocznym dobieg i wybieg również zachowują tę orientację. Dobieg lub wybieg jest stosowany wszędzie, gdzie narzędzie się podnosi: na wejściu w pierwsze przejście, między przejściami z połączeniem **Lift**, między pasami i na zejściu z ostatniego przejścia. Połączenie **Spiral**, które pozostaje w przejściu, nie otrzymuje dobiegu ani wybiegu: spirala dostaje jeden dobieg na wejściu i jeden wybieg na zejściu. Tam, gdzie połączenie **Spiral** zostaje zastąpione przeskokiem **Lift**, ten przeskok otrzymuje dobieg i wybieg. Każdy dobieg i wybieg jest sprawdzany przed zapisaniem, tak jak w Rotary Guided: musi pozostać poniżej promienia powrotu (lub promienia odstępu bezpieczeństwa) i żadna część narzędzia - kulka, część skrawająca, chwyt i oprawka narzędziowa, każda o własnej średnicy i z własnym płaskim końcem - nie może dotknąć części w żadnym miejscu wzdłuż zagłębiania lub podniesienia, półokręgu ani obrotu pochylonego narzędzia w powietrzu. Dobiegi i wybiegi są sprawdzane względem modelu, a nie półfabrykatu. Dobieg lub wybieg, który nie przejdzie sprawdzenia, jest pomijany: to przejście zachowuje swoje zagłębianie lub podniesienie, a uwagi podają przejście (przejście 3 pasa 1) i przyczynę. Ostatnia uwaga podaje liczbę zapisanych dobiegów i wybiegów. Promień, który nie jest większy od 0, jest odrzucany, a komunikat go wymienia. Dobiegu i wybiegu nie można jeszcze łączyć z **Stepdown** ani z **Stock to leave** powyżej 0: każde z nich jest odrzucane z podaniem nazwy ("the tangential lead is not proved on a stepdown level" (styczny dobieg i wybieg nie jest zweryfikowany na poziomie głębokości skrawania), "... with a stock to leave" (z naddatkiem na wykończenie)), ponieważ dobieg i wybieg na danym poziomie nie są jeszcze sprawdzane względem półfabrykatu pozostawionego przez poziom wyżej, a dobieg i wybieg z naddatkiem nie są jeszcze w pełni zweryfikowane w całym przebiegu operacji. Dla tych przejść należy wyłączyć dobieg i wybieg.

**Typowe odmowy:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (potrzebny jest co najmniej jeden wybrany łańcuch prowadzący, a nie wybrano żadnego); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (pasy biegną w przeciwnych kierunkach; łańcuchy należy wybrać w kolejności pasów wzdłuż powierzchni); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (wysokość odstępu bezpieczeństwa jest odczytywana jako promień środka kulki wokół podanej osi; należy ją zwiększyć); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (potrzebne narzędzie to frez kulkowy, płaski frez trzpieniowy lub frez toroidalny); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (nie jest to jeszcze sprawdzone dla narzędzia płaskiego ani toroidalnego); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (ruch N obraca narzędzie po torze, którego adresy sterownika nie odwzorowują, ponieważ B zawija się przez kąt półpełny – obrabiaj część z obrotem wokół osi X albo użyj freza kulkowego) (płaskie lub toroidalne narzędzie na części obracanej podczas obróbki wokół osi Y, gdzie obrót narzędzia powodowałby zawinięcie `B` przez 180 stopni); "Rotary Flow: a stepdown needs the setup's stock ..." (głębokość skrawania wymaga półfabrykatu danego zamocowania); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (potrzeba więcej poziomów, niż dopuszcza maksymalna liczba przejść); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (ten parametr ogranicza liczbę poziomów wynikających z głębokości skrawania); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (poziom nie może tu utrzymać spirali poza swoim dnem, ponieważ krzywa przecina oś obrotu).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Przykłady**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Widok przejść biegnących wzdłuż toczonego pręta, z których każde jest wygięte tak jak wybrana krawędź prowadząca, która nim steruje.](../../../operation-paths.svg#RotaryGuided)

**Do czego:** obróbka wykańczająca skręconej lub rowkowanej części na ciągłej 4. osi (oś obrotowa), np. półwyrobu wiertła krętego, skręconego pręta lub śruby o zmiennym skoku, przejściami biegnącymi wzdłuż części. Każde przejście podąża za skrętem wybranych prowadnic, więc narzędzie skrawa wzdłuż rowków, a nie w poprzek nich. Należy ją wybrać, gdy proste przejścia Rotary Parallel przecinają skręt pod niekorzystnym kątem lub gdy kierunek skrętu zmienia się wzdłuż części.

**Wybór:** co najmniej jeden łańcuch krawędzi na karcie Geometry: prowadnice. Prowadnica to krawędź biegnąca wzdłuż części, w jedną stronę wzdłuż osi, w kierunku ruchu przejść: krawędź rowka, załamanie lub szew wzdłuż pręta. Nie należy wybierać pętli końcowej ani obrzeża obiegającego część. Rotary Flow przyjmuje je jako boki swojego pasa, ale prowadnica nie może być taką krawędzią: zawraca ona wzdłuż osi i Rotary Guided ją odrzuca, wymieniając ją w komunikacie. Informuje o tym pierwszy wiersz grupy Selection na karcie Geometry, a dymek po najechaniu kursorem podaje pełną regułę.

Łańcuchy o wspólnym końcu łączą się w jedną prowadnicę, a karta Geometry nazywa je **Guide 1**, **Guide 2** i tak dalej: Ctrl+kliknięcie (Cmd+kliknięcie w macOS) dodaje kolejny fragment szwu. Ściana lub punkt są odrzucane. Styczny szew modelu STEP (gdzie zaokrąglenie łączy się ze ścianką) można wybrać tylko wtedy, gdy model ma tabelę ścian B-rep. Jeśli szew się nie podświetla, należy ponownie zaimportować model.

**Prowadnice sterują, ale nie ograniczają.** Inaczej niż w Rotary Flow, prowadnice nie wyznaczają krawędzi obszaru. Przejścia pokrywają całą część dookoła i od końca do końca wzdłuż osi. Między dwiema prowadnicami skręt każdego przejścia przechodzi płynnie od jednej prowadnicy do następnej. Aby obrobić tylko fragment długości, należy podać okno osiowe **Axial window**.

- Każde przejście biegnie w jedną stronę wzdłuż osi i w ten sam sposób wykonuje frezowanie współbieżne (lub frezowanie przeciwbieżne). Między przejściami narzędzie podnosi się na promień powrotu (lub promień odstępu bezpieczeństwa) i wraca na stronę początkową.
- Tam, gdzie kierunek skrętu się zmienia, przejścia podążają za nim, a oś A zmienia w tym miejscu kierunek; uwagi podają, w którym położeniu wzdłuż części to następuje.
- Prowadnica, która zawraca wzdłuż osi (na przykład pętla końcowa), jest odrzucana, a komunikat ją wymienia: przejście nie może podążać za nią od końca do końca. Odrzucana jest też prowadnica krótsza wzdłuż osi niż jedna średnica kulki (prostopadłe do osi obrzeże czoła nie ma wzdłuż niej żadnej długości). Obie odmowy informują, co należy wybrać zamiast tego.

**Oś obrotu.** Tak jak w Rotary Flow: oś podana w samej operacji, w przeciwnym razie oś obrotowa maszyny przechodząca przez przesunięcie punktu zerowego, w przeciwnym razie oś dopasowana do modelu. **Lateral shift** wymaga podanej osi.

**Keep the cut off the tool's tip.** Ten sam wiersz co w [Rotary Flow](#rotary-flow), ale z zablokowaną opcją **Tilt the tool**: ten rodzaj operacji nie ma jeszcze wychylenia narzędzia, a kąt wyprzedzenia lub wychylenie boczne podane w projekcie są odrzucane przy generowaniu (wybór pokazuje wtedy Tilt, z rozwiniętymi wierszami, aby można je było ustawić na 0). **Shift the tool** otwiera **Lateral shift**.

**Nie dotykać.** Na karcie Geometry, w sekcji **Boundary** (granica), należy wybrać **Pick protected**, wskazać ściany lub łańcuchy krawędzi, od których narzędzie musi trzymać się z dala (gotową ścianę, ścianę bazową, zamocowany koniec), wybrać **Done**, ustawić **Clearance** i nacisnąć **Apply**. Przejście, które zbliżyłoby kulkę, część skrawającą lub chwyt do chronionego elementu bardziej niż na odstęp bezpieczeństwa, zatrzymuje się przed nim, podnosi się na promień powrotu i rozpoczyna się ponownie za nim. Uwagi podają nazwę każdego chronionego elementu i liczbę odcinków, które się przy nim zatrzymały. Sprawdzane jest również połączenie nad elementem: jeśli promień powrotu jest tak mały, że podniesienie, przejazd w poprzek lub zagłębianie zbliża się bardziej niż na odstęp bezpieczeństwa, operacja jest odrzucana z komunikatem "raise the retract" (należy zwiększyć powrót); należy zwiększyć **Retract** (oraz **Clearance**) albo zmniejszyć odstęp bezpieczeństwa. Następnie każdy ruch jest sprawdzany względem chronionych elementów z całym narzędziem, łącznie z oprawką; ruch, który nadal przebiega zbyt blisko, jest odrzucany, a komunikat go wymienia, i nie można wygenerować dla niego programu. Oś obrotu i prowadnice nadal są odczytywane z całego modelu. Przy **Stock to leave** narzędzie pozostaje w odległości od chronionego elementu równej odstępowi bezpieczeństwa powiększonemu o naddatek na wykończenie, tak jak w innych rodzajach operacji. Rotary Parallel działa w ten sam sposób.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance radius (promień odstępu bezpieczeństwa) | 25 nad wierzchem półfabrykatu, odczytywane jako promień do środka kuli względem osi; wyświetlane jako [walec](#height-cylinders-of-the-rotary-kinds) |
| Heights (wysokości) | Retract radius (promień powrotu) | wył.: połączenia na promieniu odstępu bezpieczeństwa |
| Passes (przejścia) | Rotation axis (oś obrotu) | zgodnie z maszyną |
| Passes (przejścia) | Przejście z dala od wierzchołka narzędzia | Off; Shift the tool otwiera **Lateral shift** (0). Nie można wybrać Tilt the tool: w tym rodzaju operacji nie ma jeszcze wychylenia narzędzia |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0: kulka styka się bezpośrednio z powierzchnią części (tak jak w [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Passes (przejścia) | Stepdown (głębokość skrawania, radialna) | Jedno przejście: cała głębokość na jednym poziomie (zob. [Głębokość skrawania w Rotary Guided](#stepdown-on-rotary-guided)) |
| Passes (przejścia) | Max passes (maks. liczba przejść) | Bez limitu; pokazywane po ustawieniu głębokości skrawania |
| Passes (przejścia) | Stepover (szerokość frezowania) | Auto: według prawa wysokości grzbietu; podana wartość to największa odległość między środkami kulki w sąsiednich przejściach, w każdym położeniu wzdłuż osi (przejścia są rozmieszczone nierównomiernie) |
| Passes (przejścia) | Cusp height (wysokość grzbietu) | 0.05: dopuszczalna wysokość grzbietu między przejściami |
| Passes (przejścia) | Axial window (okno osiowe) | wył.: cała część wzdłuż osi; od i do w mm wzdłuż osi od początku układu przesunięcia punktu zerowego |
| Lead in (dobieg) / Lead out (wybieg) | Tangential lead (styczne wejście i wyjście) | wył.: radialne zagłębianie na początek każdego przejścia i radialne uniesienie z jego końca; wł.: promień w mm (2 po włączeniu) |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) / Climb milling (frezowanie współbieżne) | 1200 / 300 / wł. |

**Narzędzie.** Frez kulkowy, płaski frez trzpieniowy lub frez toroidalny. Płaski frez trzpieniowy i frez toroidalny podążają po przejściach freza kulkowego, a każdy punkt jest odsuwany na zewnątrz wzdłuż swojego kierunku radialnego, aż rzeczywisty frez (jego płaskie czoło, krawędź lub naroże) oprze się na części. Każdy ruch między dwoma takimi punktami jest sprawdzany z rzeczywistym frezem i tam, gdzie to konieczne, dzielony na krótsze odcinki. Tam, gdzie przejście przecina płaską powierzchnię przy nieruchomej osi obrotowej, odcinki leżące na jednej linii są ponownie łączone, więc przejście pozostaje jednym długim ruchem. Frez toroidalny, którego długość części skrawającej jest mniejsza niż jego promień naroża, jest odrzucany z podaniem nazwy: kontrola nie potrafi odczytać naroża takiego narzędzia na przejściu, podczas którego oś obrotowa się obraca.

> Programu z płaskim frezem trzpieniowym lub frezem z promieniem naroża **nie można jeszcze przetworzyć postprocesorem**. Sprawdzenie wykrywa wcięcie w część przez rzeczywisty frez, ale nie mierzy materiału, który frez pozostawia, dlatego przetwarzanie postprocesorem jest odrzucane. Do części, którą chcesz obrobić, użyj narzędzia typu frez kulkowy.

Z płaskim frezem trzpieniowym lub narzędziem toroidalnym operacja odrzuca poniższe ustawienia, wymieniając w komunikacie ich nazwę:

- przesunięcie boczne;
- naddatek na wykończenie;
- głębokość skrawania lub maksymalną liczbę przejść (max passes);
- styczny najazd i zjazd;
- elementy **Do not touch**;
- półfabrykat, który wychodzi poza koniec modelu, chyba że okno osiowe kończy się przed tym końcem w odległości co najmniej równej średnicy narzędzia powiększonej o tolerancję;
- kąt wyprzedzenia lub wychylenia bocznego (odrzucany dla każdego narzędzia w tym rodzaju operacji).

Narzędzie stoi na kierunku radialnym od osi. Wyprzedzenie i wychylenie boczne nie są jeszcze dostępne w tym rodzaju operacji; projekt, który je podaje, zostaje odrzucony z podaniem ich nazwy, a karta Passes pokazuje wtedy oba kąty, aby można było ustawić je na 0.

**Tangential lead.** Przy włączonym stycznym najeździe i zjeździe narzędzie nie zagłębia się już prosto w dół na początku każdego przejścia ani nie unosi się prosto z jego końca, gdzie takie ślady zostałyby na wykończonej powierzchni. Wchodzi po półokręgu o zadanym promieniu, który dochodzi do przejścia stycznie, w kierunku ruchu, i wychodzi po półokręgu będącym jego lustrzanym odbiciem. Okrąg leży w płaszczyźnie przejścia i kierunku radialnego od osi, więc unosi się od części tak jak ruch zagłębiania, a narzędzie utrzymuje na nim swoją orientację: oś obrotowa nie obraca się podczas najazdu ani zjazdu. Najazd lub zjazd jest stosowany wszędzie tam, gdzie narzędzie się unosi: na pierwsze przejście, między przejściami, tam, gdzie szczelina powietrzna dzieli przejście, oraz przy zejściu z ostatniego przejścia. Każdy najazd i zjazd jest sprawdzany przed zapisaniem: musi pozostać poniżej promienia powrotu (lub promienia odstępu bezpieczeństwa), a żadna część narzędzia - kulka, ostrze, chwyt i oprawka, każde z własną średnicą i z własnym płaskim końcem, powiększone ze wszystkich stron o ewentualny naddatek (także ich płaski koniec) - nie może dotknąć części w żadnym miejscu wzdłuż zagłębiania lub uniesienia, półokręgu ani obrotu pochylonego narzędzia w wolnej przestrzeni. Najazdy i zjazdy są sprawdzane względem modelu, a nie półfabrykatu: najazd w szczelinę, w której nadal jest półfabrykat, przechodzi przez niego ruchem roboczym z posuwem, tak jak zrobiłoby to zagłębianie. Najazd lub zjazd, który nie przejdzie kontroli, jest pomijany: to przejście zachowuje swoje zagłębianie lub uniesienie, a uwagi podają to przejście i przyczynę. Ostatnia uwaga podaje liczbę zapisanych najazdów i zjazdów. Promień, który nie jest większy od 0, zostaje odrzucony z podaniem jego nazwy.

<a id="stepdown-on-rotary-guided"></a>

### Głębokość skrawania w Rotary Guided

**Stepdown (radial)** na karcie Passes (mm, domyślnie puste) wykonuje obróbkę zgrubną części poziomami, tymi samymi prowadzonymi przejściami, które ją wykańczają. Poziomy działają według zasady opisanej w sekcji [Głębokość skrawania w Rotary Flow](#stepdown-on-rotary-flow):

- Pierwszy poziom utrzymuje przejścia na zewnątrz walca leżącego o jedną głębokość skrawania do wewnątrz od zewnętrznego promienia półfabrykatu danego zamocowania; każdy kolejny poziom utrzymuje je o jedną głębokość skrawania dalej do wewnątrz. Ostatni poziom to samo przejście obróbki wykańczającej, z własnym ustawieniem **Stock to leave** tej operacji (lub na części, gdy wynosi ono 0). Żaden poziom nie skrawa więc więcej niż jedną głębokość skrawania poniżej poziomu nad nim, mierząc radialnie.
- **Puste przejścia są pomijane.** Odcinek przejścia leżący poza półfabrykatem lub już wycięty przez poziom powyżej nie jest wykonywany z posuwem. Każde przejście jest wykonywane w tych zakresach, w których skrawa półfabrykat. Między dwoma zakresami narzędzie wykonuje powrót wzdłuż kierunku radialnego do walca łączącego, indeksuje oś i zagłębia się wzdłuż następnego kierunku radialnego, tak jak między dwoma przejściami. Poziom, który niczego nie skrawa, jest usuwany, a uwagi o tym informują. Ta wersja przyjmuje jako półfabrykat walec otaczający półfabrykat zamocowania, a nie materiał pozostały po usunięciu przez wcześniejsze operacje.
- Każdy poziom jest sprawdzany względem części powiększonej o naddatek, a cały program ponownie z rzeczywistą kulką względem części. Verify usuwa materiał półfabrykatu ruch po ruchu, więc chwyt i oprawka na każdym poziomie są sprawdzane względem półfabrykatu pozostawionego przez wcześniejsze poziomy.
- **Do not touch** działa na każdym poziomie tak samo jak na przejściu obróbki wykańczającej: każdy poziom zatrzymuje się przed elementem chronionym i biegnie dalej za nim, a każde połączenie i każde złączenie między poziomami jest sprawdzane względem tych elementów. Poziom, któremu elementy chronione nie zostawiają nic do skrawania, jest usuwany, a uwagi o tym informują.
- Cylindry połączeń i odstępu bezpieczeństwa są w razie potrzeby podnoszone tak, aby kula omijała półfabrykat. Notes informują, kiedy tak się dzieje.
- **Max passes** ogranicza liczbę poziomów. Półfabrykat, który wymaga większej liczby poziomów, jest odrzucany i nigdy nie jest obrabiany w mniejszej liczbie poziomów. Tę wartość można ustawić tylko razem z głębokością skrawania: przywrócenie głębokości skrawania do jednego przejścia usuwa tę wartość.
- Uwagi podają głębokość skrawania, poziomy i ich walce oraz każdy usunięty poziom.
- Puste pole daje taki sam program jak dotąd, a plik projektu nie zapisuje tych kluczy. Przez MCP ustaw `stepdown` i `max_passes` w `params` polecenia `add_operation` lub `edit_operation`.
- Głębokość skrawania wymaga półfabrykatu zamocowania i kulki tnącej przez środek: w każdy zakres narzędzie wchodzi przez zagłębianie wzdłuż promienia, w półfabrykat pozostawiony przez poziom powyżej. **Lateral shift** działa z głębokością skrawania; wyprzedzenie i wychylenie boczne pozostają odrzucane w tym rodzaju operacji, z głębokością skrawania lub bez niej.
- Głębokość skrawania z włączonym **Tangential lead** zostaje odrzucona z podaniem nazwy. Najazd lub zjazd jest sprawdzany względem części, a nie względem półfabrykatu pozostawionego przez poziomy powyżej, a jego łuk wychodzi poza początek zakresu: za końcem części jest to półfabrykat, którego nie skrawał jeszcze żaden poziom. Wyłącz najazd i zjazd dla poziomów obróbki zgrubnej; przejście obróbki wykańczającej bez głębokości skrawania może je zachować. Głębokość skrawania, która nie jest większa od 0, Max passes poniżej 1 lub Max passes bez głębokości skrawania zostaje odrzucone, gdy zastosujesz to ustawienie lub otworzysz plik.

**Częste odmowy:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (operacja obrabia wskazane łańcuchy krawędzi – wskaż je w sekcji Geometry); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (wymagane narzędzie to frez kulkowy, płaski frez trzpieniowy lub frez toroidalny); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (długość części skrawającej freza toroidalnego jest mniejsza niż jego promień naroża – użyj freza toroidalnego, którego ostrze obejmuje całe naroże); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (naddatek nie jest jeszcze sprawdzony dla freza płaskiego ani z promieniem naroża); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (łańcuch prowadzący zawraca wzdłuż osi – wskaż krawędź biegnącą wzdłuż części w kierunku przejścia); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (łańcuch prowadzący jest osiowo krótszy niż jedna średnica kulki – wskaż dłuższą krawędź prowadzącą); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (łańcuchy prowadzące są niezgodne w danym położeniu osiowym); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (kulka przecięłaby oś obrotu – użyj mniejszej); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (przesunięcie boczne wymaga podanej osi obrotu); "Rotary Guided: a stepdown needs the setup's stock ..." (głębokość skrawania wymaga półfabrykatu zamocowania); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (wejście w każdy zakres to zagłębianie wzdłuż kierunku radialnego, a ta kulka nie tnie przez środek); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (wyłącz styczny najazd i zjazd albo zostaw głębokość skrawania pustą); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (potrzeba więcej poziomów, niż pozwala maksymalna liczba przejść); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes ogranicza liczbę poziomów głębokości skrawania – ustaw stepdown albo wyczyść max_passes). Na maszynie z ograniczonym zakresem ruchu osi obrotowej przejście, które obraca się poza ten zakres, zostaje odrzucone, a postprocesor zostaje zablokowany z podaniem nazwy.

## Multi-Axis Rough (obróbka zgrubna)

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Widok poziomów obróbki zgrubnej z osiami narzędzia pochylonymi przy ściankach.](../../../operation-paths.svg#MultiAxisRough)

**Zastosowanie:** obróbka zgrubna poziom po poziomie jak w operacji kieszeni 3D Pocket, ruch w ruch, z wrzecionem ustawionym pod kątem tam, gdzie wymaga tego ścianka lub naroże, i pionowo tam, gdzie dno tego nie wymaga. Wybierz ją zamiast 3D Pocket, gdy chwyt lub oprawka przy pionowym ustawieniu dosięgałyby głębokiej ścianki.

**Wskazania:** brak; obróbka zgrubna obejmuje cały model. Tak jak kieszeń [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) na całym modelu, wybiera materiał aż do konturu półfabrykatu, łącznie z materiałem daleko od sylwetki, i wychodzi przez otwarte wyloty wcięć, nie zostawiając grzbietu o szerokości promienia narzędzia. Inne części pozostają chronione przez te same kontrole.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Passes (przejścia) | Stepover (szerokość frezowania) / Stock to leave (naddatek) | 3 / 0 |
| Passes (przejścia) | Strategy (strategia) | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes (przejścia) | Lead / side tilt / max tilt (wyprzedzenie / wychylenie boczne / maksymalne wychylenie) | 0 / 0 / 90 |
| Passes (przejścia) | Avoid shank collisions (unikaj kolizji chwytu) | wyłączona |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 (budżet weryfikacji) |
| Lead in (dobieg) / Lead out (wybieg) | Entry (wejście) | Zagłębianie |

Odmowy są takie same jak w operacji kieszeni 3D Pocket, a do tego dochodzą opisane wyżej kontrole orientacji.

<a id="multi-axis-deburr"></a>

## Multi-Axis Deburr (usuwanie zadziorów)

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Przekrój narzędzia do fazowania pochylonego na załamaniu krawędzi, z jedną powierzchnią boczną na płaszczyźnie fazowania.](../../../operation-paths.svg#MultiAxisDeburr)

**Zastosowanie:** załamanie krawędzi jak w operacji [usuwanie zadziorów](@/guide/operations/operations-3d.md#deburr), z osią narzędzia pochyloną na każde załamanie. Jedna powierzchnia boczna stożka leży na płaszczyźnie fazowania, więc krawędzie, do których pionowy stożek nie sięga, otrzymują takie samo załamanie.

**Wskazania:** brak; tak jak operacja Gratowanie, ta operacja sama znajduje odsłonięte krawędzie modelu, z tymi samymi filtrami krawędzi i tą samą wielkością załamania. Półfabrykatem musi być sam model źródłowy. Zamocowanie może zawierać inne części. Każdy ruch jest sprawdzany względem nich przy własnym wychyleniu, a także podczas zmiany wychylenia. Narzędzie nie omija innej części: tor, który w nią wchodzi, nadal powstaje, ale weryfikacja go oznacza, a postprocesor go odrzuca. Ta sama kontrola jest wykonywana ponownie podczas postprocesowania, więc wykrywana jest także część dodana lub przesunięta później.

Zamknięta pętla krawędzi zwrócona w stronę narzędzia, taka jak obrys otworu okiennego lub brzeg kieszeni, jest obrabiana dookoła w jednym przejściu. W każdym narożu narzędzie skręca w punkcie, w którym spotykają się linie czubka narzędzia dla obu krawędzi (na ukos), a nie w wierzchołku, dzięki czemu załamanie obejmuje naroże i oba końce każdej prostej krawędzi.

**Narzędzie:** frez do fazowania. Inny rodzaj narzędzia jest odrzucany ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (Gratowanie w obróbce wieloosiowej układa tworzącą stożka na załamaniu – wymaga frezu do fazowania, ...).

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Break width (szerokość załamania) | 0.5 |
| Geometry | Minimum edge angle (minimalny kąt krawędzi) | 40 |
| Geometry | Unreachable edges (nieosiągalne krawędzie) | Pomiń z uwagą (lub Odmów) |
| Passes (przejścia) | Axis mode (tryb osi) | Wychylenie 5-osiowe (lub 4-osiowo z osią obrotową, A wokół X) |
| Passes (przejścia) | Lead / lag / max tilt (wyprzedzenie / opóźnienie / maks. wychylenie) | 0 / 0 / 30 |
| Passes (przejścia) | Shank and holder guard (ochrona chwytu i oprawki) | Zawsze włączona |

Limit wychylenia, wyprzedzenie i opóźnienie są ograniczone, każde z nich, do zakresu od 0 do 85 stopni, a wartość 0 jest dozwolona. Wartość spoza zakresu jest odrzucana z podaniem nazwy pola, zakresu i wartości, na przykład "max_tilt_deg must be from 0 to 85 degrees (got 86)". Pochylenie, czyli różnica między wyprzedzeniem a opóźnieniem, większe niż limit wychylenia jest odrzucane z podaniem tych trzech wartości. MCP `list_operation_types` podaje zakres tych trzech pól.

**Zasięg.** Tutaj maksymalne wychylenie jest mierzone od naturalnej orientacji krawędzi, a wyprzedzenie minus opóźnienie musi się w nim mieścić. Krawędź, dla której w granicach maksymalnego wychylenia nie ma wolnej od kolizji orientacji, jest poza zasięgiem: **Skip with note** pomija ją i załamuje pozostałe, a **Refuse** zatrzymuje operację. Stożek, chwyt i oprawka są sprawdzane względem części przy każdej orientacji. Gdy istnieją odsłonięte krawędzie, ale żadna orientacja nie sięga żadnej z nich, operacja jest odrzucana z komunikatem "no pose reaches the picked edges" (żadna orientacja nie sięga wskazanych krawędzi) (lub odsłoniętych krawędzi wewnątrz zaprogramowanego okna). Komunikat podaje maksymalne wychylenie, liczbę odcinków poza nim oraz liczbę odcinków zablokowanych przez chwyt, oprawkę lub stożek, w każdym przypadku z pierwszym takim miejscem. Zwiększ **Max tilt**, użyj Axis5, użyj narzędzia sięgającego dalej od oprawki albo załam te krawędzie w innym zamocowaniu.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).
