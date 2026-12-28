+++
title = "Twoja pierwsza część 4-osiowa"
description = "Wykonaj cztery spłaszczenia i rowek poprzeczny na okrągłym pręcie na obrabiarce Tormach 770MX z microARC 4, po jednej indeksowanej ścianie naraz (3+1)."
weight = 6
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ten przewodnik pokazuje od początku do końca wykonanie jednej małej części na obrabiarce **Tormach 770MX** ze stołem obrotowym (osią obrotową) **microARC 4**: okrągłego pręta ze spłaszczeniem na każdej z czterech ścian i rowkiem poprzecznym na jednej z nich. Jest to obróbka *indeksowana*, nazywana też 3+1: oś A obraca pręt do zadanego położenia kątowego i zatrzymuje się, a potem wykonywane jest zwykłe przejście 3-osiowe. Oś A nigdy nie obraca się podczas przejścia.

Potrzebne są plik maszyny `tormach-770mx-microarc4.mch` i postprocesor `tormach.cps`. Oba są dostarczane z CamCraft, jako maszyna `Tormach 770MX + microARC 4` i postprocesor `Tormach PathPilot`.

Pliki towarzyszące w repozytorium:

- `examples/first-4axis-part.camproj`: gotowy projekt.
- `examples/models/first-4axis-part.obj`: model gotowej części.
- `examples/first-4axis-part.nc`: program, który projekt generuje przez postprocesor. Każdy fragment G-code na tej stronie jest skopiowany z tego pliku.

Otwórz projekt w aplikacji za pomocą **Open** lub przetwórz go postprocesorem z [wiersza poleceń](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Ciągła obróbka 4-osiowa, w której oś A obraca się podczas przejścia, to inne zadanie i nie jest tu omawiana. Postprocesor `tormach.cps` generuje dla niej program. Cztery ręcznie napisane testy ruchu w symulatorze PathPilot potwierdzają zachowanie sterowania. Wygenerowany przez postprocesor program ciągły nadal wymaga uruchomienia w symulatorze i sprawdzenia na sprzęcie. Zobacz [Twój pierwszy ciągły program 4-osiowy](@/guide/getting-started/first-continuous-4axis-part.md), [Ciągła obróbka 4-osiowa](@/guide/multi-axis/continuous-4-axis.md) i [Czego odmawia postprocesor](#what-the-post-refuses) poniżej.

W tym przykładzie uchwyt znajduje się po lewej stronie stołu. W przypadku osi obrotowej po prawej stronie zobacz [Oś obrotowa po prawej stronie stołu](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Część i sposób jej mocowania

Półfabrykatem jest okrągły pręt 3/4 in z aluminium 6061, o długości co najmniej 2.5 in. Zamocuj go w uchwycie microARC 4 z wysięgiem 1.5 in poza szczęki. Każde przejście jest płytkie, więc pierwsze uruchomienie wiąże się z małym ryzykiem.

| Operacja | Indeksowanie | Narzędzie | Przejście |
|---|---|---|---|
| Spłaszczenie A-90 | `G0 A-90` | T1, płaski frez trzpieniowy 1/4 in | Spłaszczenie 0.020 in poniżej zewnętrznej powierzchni pręta |
| Spłaszczenie A0 | `G0 A0` | T1 | Spłaszczenie 0.015 in poniżej zewnętrznej powierzchni na górnej ścianie |
| Spłaszczenie A90 | `G0 A90` | T1 | Spłaszczenie 0.018 in poniżej zewnętrznej powierzchni, naprzeciw A-90 |
| Spłaszczenie A180 | `G0 A180` | T1 | Spłaszczenie 0.021 in poniżej zewnętrznej powierzchni, naprzeciw A0 |
| Rowek poprzeczny A0 | `G0 A0` | T2, płaski frez trzpieniowy 1/8 in | Rowek o szerokości 1/8 in w poprzek górnego spłaszczenia, 1/2 in od swobodnego końca, 0.030 in poniżej zewnętrznej powierzchni pręta |

Rowek poprzeczny oznacza ścianę, która przy A0 była na górze.

Każde spłaszczenie ma zaokrąglone końce, ponieważ narzędzie 1/4 in wykonuje je jednym przejściem wzdłuż pręta. Na linii środkowej spłaszczenia każdy koniec wystaje o 0.125 in poza zakres ruchu środka narzędzia. Model `first-4axis-part.obj` zawiera te zaokrąglone końce.

CamCraft nie tworzy osobnego zamocowania dla każdego kąta. Jedno zamocowanie obejmuje wszystkie pięć operacji, a każda operacja ma własne indeksowanie. Zasady, na których opiera się ta strona, opisuje [Obróbka indeksowana](@/guide/multi-axis/indexed.md).

## Maszyna, postprocesor i jednostka

1. **Zamontuj maszynę.** W przeglądarce kliknij wiersz **Machine**. Na liście **Library** wybierz `Tormach 770MX + microARC 4`. Maszyna zostaje zamontowana od razu. Plik maszyny podaje oś obrotową o nazwie A wokół X bez ograniczenia przesuwu (PathPilot traktuje A jako oś ciągłą, bez programowego ograniczenia). Podaje też `nose_to_axis` 10.6 (w calach, od czoła wrzeciona do osi obrotu A, przy Z w górnym położeniu). [Kontrola przestrzeni obrotu przy indeksowaniu](@/guide/multi-axis/checks.md) korzysta z tej liczby.
2. **Wybierz postprocesor.** W przeglądarce kliknij wiersz **Post** i wybierz z listy `Tormach PathPilot`.
3. **Ustaw jednostkę.** Na tej samej stronie, w wierszu **Program units**, wybierz **Inches**. Jednostka dokumentu jest też jednostką programu wynikowego z postprocesora, więc ten program zaczyna się od `G20`.

## Model, półfabrykat i przesunięcie punktu zerowego

1. **Zaimportuj model.** Wybierz **File** > **Import model…** i wskaż `examples/models/first-4axis-part.obj`. Plik OBJ nie ma jednostki, a CamCraft odczytuje zawarte w nim liczby jako milimetry. Strona półfabrykatu pokazuje rozmiar modelu: 1.5 x 0.75 x 0.75 in. Osią pręta jest oś X. Swobodny koniec znajduje się w X 0, a oś przechodzi przez Y 0, Z 0.
2. **Dopasuj półfabrykat.** Otwórz menu grupy **Setup** (kliknij jej nazwę pod przyciskami) i wybierz {{ <icon name="tree-stock" /> }} **Stock**. Wybierz **Box** i **Around the model**, a następnie ustaw **Add sides**, **Add top** i **Add bottom** na 0. Każda wartość jest stosowana po opuszczeniu jej pola. Półfabrykat jest teraz prostopadłościanem, w którym mieści się okrągły pręt: **Length (X)** 1.5, **Width (Y)** 0.75 i **Height (Z)** 0.75, przy czym (w sekcji **Position and rotation**) **X center** -0.75, **Y center** 0 i **Z bottom** -0.375. Półfabrykat typu Cylinder zawsze stoi wzdłuż Z, więc nie może być prętem wzdłuż X. Prostopadłościan styka się z prętem na czterech ścianach, na których w tym zadaniu wykonywane są przejścia.
3. **Sprawdź przesunięcie punktu zerowego.** Kliknij {{ <icon name="tree-wcs" /> }} **Origin**. Pozostaw **X origin**, **Y origin** i **Z origin** równe 0. Przesunięcie punktu zerowego G54 znajduje się wtedy na swobodnym końcu pręta, na osi obrotu A.

Przesunięcie punktu zerowego musi leżeć na osi obrotu A. `tormach.cps` zapisuje każde indeksowane przejście w układzie obróconej części, a jest to poprawne tylko wtedy, gdy G54 Y0 i Z0 leżą na linii, wokół której obraca się część. Na maszynie:

- Ustaw G54 X0 na swobodnej powierzchni czołowej pręta.
- Ustaw G54 Y0 na linii środkowej: zmierz czujnikiem obie strony pręta i przyjmij środek.
- Ustaw G54 Z0 na linii środkowej: dotknij wierzchu pręta i odejmij promień, 0.375 in. Z0 to środek pręta, a nie jego wierzch.
- Zaznacz linię na wierzchu pręta przy A0. Rowek poprzeczny musi przeciąć tę linię.

## Narzędzia

Kliknij {{ <icon name="tools" /> }} **Tools**, następnie **New...** i **New tool…**. Edytor otwiera się z frezem trzpieniowym. Utwórz dwa narzędzia:

| Pole | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Posuw (in/min) | 15 | 8 |

T1 to płaski frez trzpieniowy 1/4 in. Jego płaskie czoło wykonuje każde płytkie spłaszczenie jednym przejściem. T2 to płaski frez trzpieniowy 1/8 in. Jego średnica odpowiada szerokości rowka poprzecznego. Zachowaj w powyższej tabeli zapisane nazwy `EM 1/4` i `EM 1/8`.

Dla każdego narzędzia wybierz **Add tool**. Narzędzia trafiają do programu jako T1 i T2, w kolejności z listy. Jeśli tabela narzędzi Twojej maszyny używa innych numerów, ustaw **Tool number** dla każdego narzędzia (0 przyjmuje następny nieużywany numer). Zobacz [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md).

## Pięć operacji

Każda operacja to {{ <icon name="op-slot" /> }} **Slot** z grupy **2D** na wstążce: jedno proste przejście między dwoma wpisanymi punktami. Dla każdego wiersza poniższych tabel:

1. Dodaj **Slot**. Ustaw **Tool** tej operacji, a **Source** pozostaw ustawione na półfabrykat (Stock).
2. Kliknij **Rename**, wpisz nazwę i wybierz **Apply name**.
3. Na karcie **Geometry** wpisz oba końce w sekcji **Manual** (**A X**, **A Y**, **B X**, **B Y**) oraz **Slot width**.
4. Na karcie **Heights** ustaw trzy wysokości i **Stepdown**. Dla każdej wysokości ustaw **From** na **Top of stock** (góra półfabrykatu) i wpisz **Offset**.
5. Na karcie **Heights** dla indeksowanej ściany zaznacz **Tilted plane (3+2)** i wpisz **Tool axis A** oraz **Tool axis B**. Pozostaw **Plane origin X**, **Plane origin Y** i **Plane origin Z** równe 0: początek płaszczyzny leży wtedy na osi obrotu A. Spłaszczenie przy A0 i rowek poprzeczny nie wymagają pochylenia.
6. Na karcie **Feeds** wpisz **Feed** i **Plunge feed**.
7. Kliknij {{ <icon name="act-generate" /> }} **Generate**.

Indeksowanie każdej operacji:

| Operacja | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Spłaszczenie A-90 | EM 1/4 | włączone | -90 | 0 |
| Spłaszczenie A0 | EM 1/4 | wyłączona | | |
| Spłaszczenie A90 | EM 1/4 | włączone | 90 | 0 |
| Spłaszczenie A180 | EM 1/4 | włączone | 0 | 180 |
| Rowek poprzeczny A0 | EM 1/8 | wyłączona | | |

Przejście każdej operacji (w calach):

| Operacja | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Spłaszczenie A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Spłaszczenie A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Spłaszczenie A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Spłaszczenie A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Rowek poprzeczny A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Pozostałe ustawienia pozostaw domyślne. Nowa operacja ma **Coolant** ustawione na Flood, więc program zapisuje `M8`.

Te liczby wynikają z trzech faktów:

- **Góra półfabrykatu jest taka sama na każdej ścianie.** Pochylona operacja mierzy swoje wysokości wzdłuż osi narzędzia od początku płaszczyzny. Początek płaszczyzny leży na osi obrotu A, a prostopadłościan półfabrykatu jest wyśrodkowany względem tej osi, więc góra półfabrykatu znajduje się 0.375 in od osi obrotu A na wszystkich czterech ścianach. Każde spłaszczenie używa innego odsunięcia dna.
- **Końce rowka wpisuje się w pochylonej płaszczyźnie.** Dla A-90, A90 i A 0 B 180 oś X płaszczyzny jest osią X maszyny, wzdłuż pręta. Użyj zakresu X dla danej ściany, z Y ustawionym na zero na obu końcach.
- **Ściana przeciwległa do górnej to A 0, B 180.** Strona przyjmuje w polu **Tool axis A** tylko wartości od -90 do 90; kąt spoza zakresu `-90..90` jest odrzucany, a komunikat wymienia go z nazwy i wskazuje A 0, B 180. Dla tej ściany wpisz A 0 i B 180. Kontrola maszyny i postprocesor odczytują to położenie jako A180.

Pochylona operacja przyjmuje wpisaną geometrię lub cały model. Odrzuca wskazaną ścianę lub krawędź: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (pochylona płaszczyzna nie potrafi jeszcze indeksować wskazanego wyboru; wybierz zamiast tego cały model). Dlatego ta część korzysta z wpisanych rowków.

<a id="check-it"></a>

## Sprawdź

Kliknij {{ <icon name="act-show-paths" /> }} **Paths** i obejrzyj każdą ścieżkę narzędzia: po jednym przejściu wzdłuż każdej z czterech ścian i jedno przejście w poprzek góry.

Podczas postprocesowania CamCraft wykonuje na indeksowanym programie następujące kontrole:

- **Kontrola maszyny.** Każdy kąt A musi mieścić się w zakresie przesuwu podanym w pliku maszyny.
- **Przestrzeń obrotu przy indeksowaniu.** Przed każdym indeksowaniem program podnosi Z na górny kraniec przesuwu. Kontrola upewnia się, że wierzchołek narzędzia znajduje się poza promieniem, który zataczają półfabrykat i część podczas obrotu A, z marginesem 5 mm. Korzysta z `nose_to_axis` z pliku maszyny. Nie zna Twojego uchwytu ani jego szczęk. Musi też wiedzieć, gdzie znajduje się G54 względem osi obrotu A. Kliknij wiersz **Machine** danego zamocowania i zaznacz **This setup states its WCS origin from the rotary pivot**. X, Y i Z mają na początku wartość 0: w tym zadaniu G54 Y0 Z0 leży na osi obrotu A, więc je pozostaw. Bez tego postprocesowanie zostaje odrzucone (`rotary pivot not stated`).
- **Chwyt i oprawka.** Chwyt i oprawka narzędzia są sprawdzane względem półfabrykatu i części wzdłuż pochylonych ruchów.

Widok półfabrykatu może pokazywać usuwanie materiału przez pochylone narzędzie. Ocena półfabrykatu nie obejmuje pochylonego programu. Obraz z {{ <icon name="act-simulate" /> }} **Simulate** nie jest kontrolą wcięć narzędzia w część. **Deviate** i wynik postprocesora informują, że półfabrykat nie został oceniony. Wynik postprocesora podaje:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Jest to informacja, że półfabrykat nie został oceniony. Nie oznacza to pozytywnego wyniku. Program nadal przechodzi przez postprocesor. Dowodem poprawności dla tej części są symulator PathPilot i puste przejście, opisane poniżej. Zobacz [Kontrole](@/guide/multi-axis/checks.md).

## Postprocesowanie programu

Kliknij {{ <icon name="act-post" /> }} **Post** i zapisz `first-4axis-part.nc`. Wiersz stanu wymienia pięć operacji i powtarza ostrzeżenie "did not judge" (nie oceniono). Aby uzyskać komentarz przy każdym bloku, najpierw zaznacz **Explain G-code (add a comment to each block)** na stronie postprocesora.

Program rozpoczyna się w calach, zmienia narzędzie na T1 i wykonuje pierwsze indeksowanie:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Czytaj go w tej kolejności:

- **Indeksowanie.** `G53 G0 Z0` podnosi Z na górny kraniec przesuwu. Następnie `G0 A-90`, samo w swoim wierszu, obraca stół. Żaden ruch skrawający nie zawiera słowa A.
- **Dwie uwagi** przed pierwszym indeksowaniem informują operatora, gdzie musi znajdować się G54, oraz że program nie zapisuje żadnego kodu zacisku. microARC 4 nie ma zacisku.
- **Przejście.** Po indeksowaniu Z to odległość od linii środkowej. Przy A-90 środek narzędzia przesuwa się od X-0.9 do X-0.4 na Z0.355. Powierzchnia pręta na Z0.375 to wierzch półfabrykatu.
- Wrzeciono pozostaje włączone. Cztery spłaszczenia obrabia T1 przy 6000 rpm. Między nimi program nie zapisuje `M5`, nowego `S6000 M3` ani `M9`. Tylko indeksowanie podnosi Z na górny koniec przesuwu osi.

Każde indeksowanie obraca odpowiednią powierzchnię do narzędzia. Porównaj punkty końcowe X i wysokość Z w dwóch wierszach `G1` każdego spłaszczenia. Y pozostaje równe zero, ponieważ każde przejście biegnie środkiem swojej powierzchni. Ustawienie A 0, B 180 postprocesor zapisuje jako A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Rowek poprzeczny wymaga zmiany na T2. Wymiana narzędzia zaczyna się od `G30`, a `G30` bez słów osi przesuwa każdą oś, także A, do zapisanego położenia G30. Dlatego operacja po wymianie narzędzia ponownie podaje swoje indeksowanie:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Rowek jest pogłębiany krokami po 0.010 in do Z0.345, a program kończy się z Z na górnym końcu przesuwu osi. Na końcu nie zapisuje `G30` ani żadnego ruchu A. Ostatnia operacja jest przy A0, więc stół pozostaje w A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Sprawdź program w symulatorze PathPilot

Symulacja półfabrykatu w CamCraft nie ocenia tego programu, dlatego przed uruchomieniem na maszynie uruchom go w symulatorze PathPilot. PathPilot HUB firmy Tormach ma symulator 770MX.

1. Uruchom symulator 770MX. W ustawieniach PathPilot wybierz microARC 4 jako 4. oś. Kolejne kroki opisują dokumenty firmy Tormach dotyczące microARC 4.
2. Wpisz T1 i T2 do tabeli narzędzi, podając długość dla każdego z nich.
3. Ustaw G54 tak, aby program miał miejsce: Z0 to środek pręta, a przejścia są na około Z0.36.
4. Wczytaj `first-4axis-part.nc` i uruchom.

Sprawdź następujące punkty:

- Program wczytuje się bez błędu i wykonuje się do `M30`.
- Jest pięć wierszy indeksowania, w tej kolejności: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` to wiersz przed każdym indeksowaniem, a Z jest na górnym końcu przesuwu osi, gdy A się obraca.
- A obraca się tylko we własnym wierszu. Położenie A nie zmienia się podczas ruchu `G1`.
- Przy każdym kącie A spłaszczenie ma zakres X i wysokość Z właściwe dla danej powierzchni.

## Na maszynie

Symulator nie pokazuje Twojego uchwytu, długości narzędzi ani kierunku, w którym obraca się Twój stół. Wykonaj te kroki po kolei:

1. **Sprawdź kierunek A.** W trybie MDI, z narzędziem w bezpiecznej odległości, wykonaj `G0 A90` z położenia A0. Bok pręta, który był zwrócony do Ciebie (przód), musi przejść na górę. Jeśli na górę przechodzi tył, zatrzymaj się: kierunek jest odwrotny dla tego postprocesora. Nie uruchamiaj programu.
2. **Sprawdź nakrętkę tulei zaciskowej względem uchwytu.** Spłaszczenie A90 sięga najdalej w stronę uchwytu. Środek narzędzia dochodzi tam do X-1 na Z0.357. Sprawdź odstęp bezpieczeństwa nakrętki w tym położeniu przy 1.5 in pręta wystającego ze szczęk.
3. **Sprawdź przestrzeń obrotu na górze osi Z.** Przesuń ręcznie Z na górę (`G53 G0 Z0`) i upewnij się, że końcówka narzędzia i nakrętka omijają pręt, uchwyt i szczęki podczas jednego pełnego obrotu A. Kontrola przestrzeni obrotu przy indeksowaniu zna tylko półfabrykat i część.
4. **Poznaj swoje położenie G30.** Każda wymiana narzędzia przechodzi do zapisanego położenia G30, a A może się tam obrócić. Zapisane Z dla G30 trzymaj na górnym końcu przesuwu osi i upewnij się, że narzędzie omija część przy zapisanym A.
5. **Najpierw wykonaj puste przejście.** Przesuń G54 Z w górę o 1 in i uruchom program ze zmniejszoną korekcją posuwu i posuwu szybkiego, w trybie blok po bloku. Obserwuj każdy wiersz `G0 A`.
6. **Obróbka.** Następnie przywróć G54 Z i obrób część. Trzymaj rękę na przycisku wstrzymania posuwu (feed hold). W X-0.68 in zmierz 0.712 in między spłaszczeniami A-90 i A90. W X-0.35 in zmierz 0.714 in między spłaszczeniami A0 i A180.

<a id="what-the-post-refuses"></a>

## Czego postprocesor odmawia

`tormach.cps` indeksuje A między operacjami. Zapisuje też operację, która obraca A podczas skrawania (ciągła obróbka 4-osiowa, na przykład Rotary Parallel): A liczy dalej powyżej 360, a ruchy obracające A są wykonywane w `G93`. W poniższych przypadkach odmawia, nazywając przypadek w komunikacie, i nie zapisuje pliku:

| Przypadek | Komunikat odmowy zawiera |
|---|---|
| A zmienia się w obrębie jednej operacji, ale plik maszyny nie podaje prędkości osi A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A obraca się stale w jedną stronę poza przesuw osi A (A liczy dalej, PathPilot nie zaczyna liczenia od nowa) | `A counts on through 360` |
| Wychylenie, którego oś A wokół X nie może wykonać (pochylenie B lub C) | `the A axis about X cannot reach it` |
| Kąt A poza przesuwem osi z pliku maszyny | `is beyond the A axis travel` |
| Łuk w operacji indeksowanej | `arc on an indexed A` ... `the indexed frame posts lines only` |

Ciągłe wyjście 4-osiowe dla microARC 4 jest obsługiwane. Cztery ręcznie napisane testy ruchu w symulatorze PathPilot potwierdzają zachowanie sterowania. Wygenerowany przez postprocesor program ciągły nadal wymaga uruchomienia w symulatorze i sprawdzenia na sprzęcie. Przed obróbką programem ciągłym wykonaj powoli puste przejście.

Inne obecne ograniczenia obróbki indeksowanej:

- Operacja Drill nie przyjmuje wychylenia, więc otwór na powierzchni bocznej nie jest cyklem wiercenia. Zobacz [Obróbka indeksowana](@/guide/multi-axis/indexed.md).
- Symulacja półfabrykatu nie ocenia programu z wychyleniem (powyżej).

## Obrazy do dodania

Dostępne jest przechwytywanie interfejsu w trybie headless. Te obrazy do przewodnika trzeba jeszcze przechwycić i sprawdzić:

- Pręt, prostopadłościan półfabrykatu i przesunięcie punktu zerowego na linii środkowej A.
- Karta Heights z zaznaczonym **Tilted plane (3+2)** dla Flat A90.
- Pięć ścieżek narzędzia z włączonym **Paths**.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
