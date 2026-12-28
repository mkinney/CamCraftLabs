+++
title = "Twój pierwszy program do ciągłej obróbki 4-osiowej"
description = "Przygotuj, wygeneruj i wykonaj pustym przejściem program Rotary Parallel na Tormach 770MX z microARC 4, z osią A obracającą się podczas ruchów z posuwem."
weight = 7
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ten przewodnik prowadzi przez jedno małe zadanie od początku do końca na **Tormach 770MX** z osią obrotową (stołem obrotowym) **microARC 4**: przejście Rotary Parallel wzdłuż okrągłego pręta. Jest to *ciągła* obróbka 4-osiowa: oś A obraca się w trakcie operacji, a w niektórych ruchach z posuwem obraca się razem z X, Y i Z. O obróbce *indeksowanej*, w której A zatrzymuje się przed każdym przejściem, przeczytasz w [Twoja pierwsza część 4-osiowa](@/guide/getting-started/first-4axis-part.md).

**Przed obróbką pręta tym programem wykonaj puste przejście.** Przewodnik obejmuje uruchomienie w symulatorze PathPilot i puste przejście bez pręta w uchwycie, a dopiero potem przejście skrawające. Te dwie próby potwierdzają to, co program ciągły musi potwierdzić w pierwszej kolejności: że sterowanie odczytuje słowa A, posuwy `G93` i powrót do `G94` tak, jak zapisał je postprocesor.

Pręt sięga poza model, w szczęki uchwytu. Dlatego Rotary Parallel nie obrabia czołowej powierzchni modelu od strony uchwytu: przejście w dół po tej powierzchni przecięłoby pręt. Zobacz [Powierzchnia czołowa od strony uchwytu](#the-chuck-side-end-face).

Ciągłe wyjście `tormach.cps` napisano na podstawie czterech ruchów testowych w symulatorze PathPilot. Żaden kompletny program nie został jeszcze uruchomiony w symulatorze ani na maszynie.

Potrzebne są plik maszyny `tormach-770mx-microarc4.mch` i postprocesor `tormach.cps`. Oba są dostarczane z CamCraft, jako maszyna `Tormach 770MX + microARC 4` i postprocesor `Tormach PathPilot`.

Pliki towarzyszące w repozytorium:

- `examples/first-continuous-4axis-part.camproj`: gotowy projekt.
- `examples/models/first-continuous-4axis-part.obj`: model.
- `examples/first-continuous-4axis-part.nc`: program, który projekt generuje przez postprocesor. Każdy fragment G-code na tej stronie skopiowano z tego pliku.

Otwórz projekt w aplikacji za pomocą **Open** lub przetwórz go postprocesorem z [wiersza poleceń](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

W tym przykładzie uchwyt znajduje się po lewej stronie stołu. W przypadku osi obrotowej po prawej stronie zobacz [Oś obrotowa po prawej stronie stołu](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Zadanie i sposób zamocowania pręta

Półfabrykatem jest okrągły pręt 3/4 in w uchwycie microARC 4, wystający 2 in ze szczęk. Model to zwykły walec o średnicy 0.680 in i długości 1.25 in na wolnym końcu pręta. Jedna operacja, przejście Rotary Parallel frezem kulkowym (frez trzpieniowy) 1/8 in, obrabia model na gotowo.

![Widoki pręta w uchwycie z boku i od końca: G54 X0 na czołowej powierzchni wolnego końca, Y0 i Z0 na linii środkowej A oraz model jako zarys linią przerywaną.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Osią pręta jest oś X, ponieważ microARC 4 obraca się wokół X. Przesunięcie punktu zerowego G54 jest na wolnym końcu pręta, na linii środkowej A.

## Maszyna, postprocesor i jednostka

1. **Zamontuj maszynę.** W przeglądarce kliknij wiersz **Machine**. Na liście **Library** wybierz `Tormach 770MX + microARC 4`.
2. **Wybierz postprocesor.** W przeglądarce kliknij wiersz **Post** i wybierz z listy `Tormach PathPilot`.
3. **Ustaw jednostkę.** Na tej samej stronie, w wierszu **Program units**, wybierz **Inches**. Ten program zaczyna się od `G20`.

Plik maszyny podaje cztery informacje o osi A. Zanim zaufasz programowi, porównaj każdą z nich ze swoją maszyną:

| W pliku maszyny | Wartość | Co z tego korzysta |
|---|---|---|
| Oś obrotowa A wokół X | `axis` 1, 0, 0 | Dopasowana oś operacji musi leżeć na tej linii. Postprocesor zapisuje literę A. |
| Przesuw osi A | Nie podano | Dostarczony plik dopuszcza ciągłe zliczanie A. Nie podaje żadnego ograniczenia położenia A ani dla kontroli maszyny, ani dla postprocesora. |
| `nose_to_axis` | 10.6 (cale) | [Kontrola przestrzeni obrotu przy indeksowaniu](@/guide/multi-axis/checks.md). To katalogowa odległość od czoła wrzeciona do linii środkowej A przy górnym położeniu Z. |
| A `max_normal_speed` | 360 (stopni na minutę) | Postprocesor ogranicza każdy obrót A do tej prędkości. Plik maszyny bez prędkości osi A jest odrzucany. |

Prędkość osi A równa 360 stopni na minutę to prędkość, z jaką symulator PathPilot wykonał ruchy testowe. Nie jest to wartość podana przez firmę Tormach. Przesuw osi A nie jest podany ani w dostarczonym pliku, ani w tym przykładowym projekcie. Nie stanowi to weryfikacji ustawień PathPilot ani przewodów i uchwytów obróbkowych maszyny. Jeśli Twoja maszyna ma inne wartości, edytuj kopię pliku maszyny: zobacz [Typy maszyn](@/guide/check-and-post/machines.md).

## Model, półfabrykat i przesunięcie punktu zerowego

1. **Zaimportuj model.** Wybierz **File** > **Import model…** i wskaż `examples/models/first-continuous-4axis-part.obj`. Plik OBJ nie ma jednostki i CamCraft odczytuje zapisane w nim liczby jako milimetry. Osią modelu jest oś X. Jego wolny koniec znajduje się w X 0, a oś przechodzi przez Y 0, Z 0.
2. **Ustaw półfabrykat.** Otwórz menu grupy **Setup** (kliknij jej nazwę pod przyciskami) i wybierz {{ <icon name="tree-stock" /> }} **Stock**. Wybierz **Box** i **Fixed size**. Wpisz **Length (X)** 2, **Width (Y)** 0.75 i **Height (Z)** 0.75, a następnie, w sekcji **Position and rotation**, **X center** -1, **Y center** 0 i **Z bottom** -0.375. Każda wartość jest stosowana po opuszczeniu jej pola. Prostopadłościan to 2 in pręta wystające ze szczęk. Półfabrykat Cylinder zawsze stoi wzdłuż Z, więc nie może być prętem wzdłuż X.
3. **Sprawdź przesunięcie punktu zerowego.** Kliknij {{ <icon name="tree-wcs" /> }} **Origin**. Pozostaw **X origin**, **Y origin** i **Z origin** równe 0.

Nie podaje się CamCraft, gdzie znajduje się oś obrotowa. Operacja na osi obrotowej dopasowuje oś obrotu na podstawie modelu i ta oś musi leżeć na linii osi A maszyny. Następnie postprocesor obraca każdy punkt wokół przesunięcia punktu zerowego. Dlatego Y0 i Z0 układu G54 muszą leżeć na linii, wokół której obraca się stół obrotowy. Na maszynie:

- Ustaw G54 X0 na swobodnej powierzchni czołowej pręta.
- Znajdź linię środkową osi A w Y: zmierz czujnikiem obie strony okrągłego pręta w uchwycie i wyznacz środek. Ustaw tam G54 Y0.
- Znajdź linię środkową osi A w Z: dotknij wierzchu pręta i odejmij jego promień, 0.375 in. Ustaw tam G54 Z0. Z0 to środek pręta, a nie jego wierzch.
- Sprawdź to: obróć oś A o 180 stopni i ponownie zmierz pręt czujnikiem. Jeśli oba odczyty są różne, pręt ma bicie w uchwycie, a połowa różnicy to błąd wyznaczonej linii środkowej.
- Ustaw A na 0 tam, gdzie chcesz. To zadanie nie ma żadnego elementu, który wymagałby określonego kąta, ale pierwszy ruch osi A w programie jest absolutny.

## Narzędzie

Użyj frezu trzpieniowego 1/8 in typu frez kulkowy. Jego zaokrąglona końcówka podąża za radialnymi punktami styku przejścia. Rotary Parallel planuje również z płaskim frezem trzpieniowym lub narzędziem z narożem zaokrąglonym (bull-nose), ale takiego programu nie można jeszcze wygenerować w postprocesorze: pozostawiany przez niego półfabrykat nie jest mierzony. W przypadku części, na której chcesz wykonać rzeczywiste przejścia, użyj narzędzia typu frez kulkowy.

Kliknij {{ <icon name="tools" /> }} **Tools**, następnie **New...** i **New tool…**. Ustaw **Type** na **Ball nose** i wpisz te wartości:

| Pole | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Posuw (in/min) | 8 |

Wybierz **Add tool**. Prędkość obrotowa i posuwy w tym projekcie to liczby z przykładu. Nie są one zaleceniem dla Twojej maszyny, narzędzia ani materiału.

Długość ostrzy jest większa niż promień pręta, 0.375 in, ponieważ narzędzie schodzi po powierzchni czołowej wolnego końca do linii środkowej osi A. Zobacz [Sprawdzenie](#check-it).

## Operacja

Dodaj {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** z grupy **Multi-axis** na wstążce. Ustaw w tej operacji **Tool** na `BN 1/8`, czyli frez trzpieniowy (frez kulkowy), a **Source** na model, `first-continuous-4axis-part`. Kliknij **Rename**, wpisz `Journal` i wybierz **Apply name**. Następnie ustaw te wartości:

| Karta | Ustawienie | Wartość |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (wyłącz **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | włączone |

Kliknij {{ <icon name="act-generate" /> }} **Generate**.

Poniższe punkty objaśniają te liczby:

- **Odstęp bezpieczeństwa jest promieniem.** Rotary Parallel odczytuje **Clearance Z** jako odległość od osi pręta. 0.875 in to 1/2 in na zewnątrz powierzchni pręta. Narzędzie odsuwa się na ten promień, zanim oś A obróci się między dwoma przejściami.
- **Góra i dół obejmują cały pręt.** **Bottom Z** to najniższy punkt, w którym narzędzie dotyka pręta w jego bieżącym położeniu. Przy -0.375 przejścia obiegają cały pręt dookoła. Wartość Bottom Z powyżej osi ogranicza przejście do górnego łuku pręta.
- **Tolerancja i szerokość frezowania są zgrubne.** Dzięki nim program jest krótki (2871 wierszy) na pierwsze uruchomienie. Nie dają dobrej powierzchni.

Poniższe punkty wskazują, czym różnią się pozostałe operacje ciągłe:

- **Rotary Contour** wykonuje przejścia w postaci pierścieni wokół pręta, który stoi na swojej osi. Odrzuca pręt leżący wzdłuż X i wskazuje na Rotary Parallel.
- **Rotary Offset** obrabia zgrubnie pierścieniami wokół pręta. Każdy poziom z przejściem skrawającym wymaga dwóch obrotów osi A. Dostarczony plik maszyny dopuszcza teraz ciągłe zliczanie kąta A, więc dawna odmowa z powodu zakresu ruchu -360..360 już nie obowiązuje. Ten przewodnik używa Rotary Parallel jako przejścia w ramach obróbki wykańczającej. Nie potwierdzono tu żadnego uruchomienia Rotary Offset na maszynie.
- Żadna operacja nie owija rysunku (tekstu ani wzoru rowków) wokół walca. Zobacz [Ciągła obróbka 4-osiowa](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Sprawdź

Kliknij {{ <icon name="act-show-paths" /> }} **Paths** i obejrzyj ścieżkę narzędzia. Poniższy rysunek pokazuje każdy ruch programu z postprocesora, z osią X wzdłuż pręta i kątem A w górę strony.

![Każdy ruch programu w rozwinięciu: przejścia z posuwem, które biegną wzdłuż pręta przy jednym kącie A, obracają oś A w poprzek powierzchni czołowej wolnego końca i wracają przy innym kącie, z ruchami szybkimi na końcu od strony uchwytu.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Ruchy z posuwem tworzą przejścia wzdłuż pręta. Przejście biegnie wzdłuż pręta przy jednym kącie A. Na wolnym końcu wychodzi poza koniec modelu, obraca oś A w poprzek powierzchni czołowej i wraca przy innym kącie. Na końcu od strony uchwytu narzędzie zatrzymuje się w X-1.25, odsuwa się na promień odstępu bezpieczeństwa, obraca tam oś A ruchami szybkimi w małych krokach i wraca do materiału.

**Powierzchnia czołowa wolnego końca.** Na wolnym końcu przejścia wychodzą 1/16 in (promień narzędzia) poza model i tam narzędzie schodzi po powierzchni czołowej do linii środkowej osi A: program ma ruchy z posuwem w X0.0625 przy Z poniżej 0. Jest to puste przejście, ponieważ półfabrykat kończy się w X0.

<a id="the-chuck-side-end-face"></a>

### Powierzchnia czołowa od strony uchwytu

Na końcu od strony uchwytu półfabrykat ciągnie się 3/4 in poza model, w głąb szczęk. Przejście w dół po tej powierzchni czołowej utworzyłoby rowek o szerokości 1/8 in od powierzchni pręta do jego środka i część odpadłaby od pręta. Rotary Parallel odczytuje półfabrykat i pomija tę powierzchnię czołową. Program nie ma żadnego ruchu z posuwem poza X-1.25, a w X-1.25 narzędzie pozostaje na promieniu modelu. Operacja informuje o tym w uwadze, w milimetrach:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Reguła jest następująca. Tam, gdzie półfabrykat wystaje poza koniec modelu o więcej niż jedną średnicę narzędzia, środek kuli nie wychodzi poza ten koniec modelu. Połowa kuli wychodzi poza niego i tam przejście nie sięga głębiej niż powierzchnia modelu. Tam, gdzie półfabrykat kończy się razem z modelem lub wystaje o jedną średnicę narzędzia albo mniej, przejście po powierzchni czołowej sięga do linii środkowej, tak jak na wolnym końcu.

Operacja ma drugą uwagę. Mówi ona, że przejścia obiegają cały pręt dookoła, więc maszyna musi obrócić część o pełny obrót osi A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft zna tylko ten półfabrykat, który ustawisz. Ustaw półfabrykat tak długi, jak pręt wystający ze szczęk. Jeśli półfabrykat kończy się tam, gdzie kończy się model, CamCraft przyjmuje, że w tym miejscu nie ma materiału, a program wykonuje przejście, które przecina pręt.

Podczas postprocesowania CamCraft wykonuje także te kontrole:

- **Kontrola maszyny.** Jeśli plik maszyny określa zakres ruchu osi A, każdy kąt A musi mieścić się w tym zakresie. Dostarczony plik i ten przykład nie określają zakresu ruchu osi A, więc ta kontrola nie wprowadza żadnego ograniczenia położenia osi A.
- **Kontrola radialna.** Podczas generowania operacji frez jest sprawdzany względem modelu pod kątem wcięć w część.

Widok półfabrykatu może pokazywać usuwanie materiału, gdy część się obraca. Werdykt dotyczący półfabrykatu nie ocenia programu z osią obrotową. Obraz z {{ <icon name="act-simulate" /> }} **Simulate** nie jest kontrolą wcięć w część. **Deviate** i wynik postprocesora zgłaszają, że półfabrykat nie został oceniony. Wynik postprocesora zaczyna się tak:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Jest to stwierdzenie, że półfabrykat nie został oceniony. Nie oznacza to wyniku pozytywnego. Program nadal jest generowany przez postprocesor. Zobacz [Kontrole](@/guide/multi-axis/checks.md).

## Postprocesowanie programu

Kliknij {{ <icon name="act-post" /> }} **Post** i zapisz `first-continuous-4axis-part.nc`. Program zaczyna się tak jak program indeksowany: oś Z przechodzi na górny kraniec zakresu ruchu, a oś A przechodzi na swój pierwszy kąt w osobnym wierszu.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Po pierwszym ruchu osi A wartość Z to odległość od linii środkowej osi A. Pierwsze przejście znajduje się w Z0.3399, czyli na promieniu modelu. Ruch, który nie obraca osi A, jest zwykłym ruchem `G94`: jego słowo F to cale na minutę.

### Ruch, który obraca oś A razem z X, Y i Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprocesor zapisuje `G93` przy pierwszym ruchu z posuwem, który obraca oś A jednocześnie z X, Y lub Z. `G93` to posuw w trybie odwrotności czasu: słowo F nie jest prędkością. Jest to 1 podzielone przez czas ruchu w minutach, a każdy wiersz `G93` ma własne słowo F.

- `F7.347` to 1/7.347 minuty, czyli około 8.2 sekundy, dla ruchu o długości 1.089 in. Odpowiada to posuwowi operacji 8 in/min.
- Krótki ruch ma duże słowo F. `F812.641` to ruch trwający 0.07 sekundy. Duże słowo F w `G93` nie oznacza dużej prędkości.

Postprocesor używa `G93` ze względu na to, co symulator PathPilot zrobił w drugim trybie. W `G94` ruch `G1 X4 A180 F20` trwał 12 sekund: sterowanie zastosowało F tylko do drogi w X, Y, Z, a oś A przesunęła się w tym samym czasie (odczyt nr 2 z Hub). Ruch z małą drogą w X, Y, Z i dużym obrotem A wykonywałby więc obrót A tak szybko, jak pozwala na to krótka droga. Przy `G93` postprocesor podaje czas każdego ruchu. Symulator przyjął `G93` i wykonał `G93 G1 X4 A180 F5` w 12 sekund, czyli 1/5 minuty (odczyt nr 3 z Hub).

### Ograniczenie prędkości osi A oraz ruch obracający tylko oś A

Postprocesor przydziela każdemu ruchowi dłuższy z dwóch czasów: czas, w którym narzędzie przejdzie wzdłuż swojego toru z posuwem operacji, oraz czas, w którym oś A obróci się z prędkością osi A z pliku maszyny. Górne oszacowanie długości toru obejmuje zakrzywioną trajektorię względem części między zaokrąglonymi słowami XYZ i A. Zaokrąglenie sprawia, że ruch jest wolniejszy, a nie szybszy.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Te ruchy odbywają się na wolnej powierzchni czołowej, gdzie tor jest krótki, a obrót A duży. O czasie decyduje prędkość osi A: od A186.086 do A183.75 jest 2.336 stopnia, a 2.336 x 154.109 to 360 stopni na minutę.
- `G94` znajduje się w osobnym wierszu przed ruchem, który nie jest posuwem `G93`.
- `G1 A182.334 F360` obraca tylko oś A. Pozostaje w `G94`, a jego słowo F oznacza stopnie na minutę: w symulatorze `G1 A180 F360` trwał 30 sekund (odczyt nr 4 z Hub).
- `G93` znajduje się przy następnym ruchu, który obraca oś A razem z X, Y lub Z.

### Kąt A jest liczony dalej

Ten sam fragment przechodzi przez 180 stopni: A182.334, A180, A178.582. Postprocesor nie zapisuje A-177.666 dla kąta poprzedzającego 180. W symulatorze z pozycji A350 ruch `G1 A10 F360` obrócił oś A wstecz o 340 stopni i zatrzymał się na 10 (odczyt nr 1 z Hub): PathPilot odczytuje A jako zwykłą liczbę stopni. Nie przeskakuje po 360 i nie wybiera krótszej drogi. Dlatego każde słowo A to kąt najbliższy poprzedniemu, a liczenie trwa dalej powyżej 180 i powyżej 360.

![Słowo A w każdym wierszu programu: pozostaje w przedziale od -85.741 do 265.687 stopnia; skala wykresu nie jest ograniczeniem maszyny, a wiersze w G93 zaznaczono poniżej.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

W tym programie oś A pozostaje w przedziale od -85.741 do 265.687 stopnia. Program, który obraca poza ograniczenie z niestandardowego pliku maszyny, jest odrzucany. Dostarczony plik nie ma takiego ograniczenia osi A. Postprocesor nie zapisuje odwinięcia osi wewnątrz operacji.

### Koniec operacji

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` wraca przed ostatnim szybkim ruchem, więc żadna operacja nie kończy się w `G93`. Program kończy się z osią Z na górnym końcu przesuwu i osią A pod jej ostatnim kątem, 265.686. Następna operacja dłuższego programu podnosi oś Z i podaje swój pierwszy kąt A w przedziale od -180 do 180.

<a id="what-the-post-refuses"></a>

## Czego postprocesor odmawia

`tormach.cps` odrzuca te przypadki, wymieniając je w komunikacie po nazwie, i nie zapisuje pliku:

| Przypadek | Komunikat odmowy zawiera |
|---|---|
| A zmienia się w obrębie jednej operacji, ale plik maszyny nie podaje prędkości osi A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| Oś A obraca się poza przesuw osi A podany w niestandardowym pliku maszyny | `A counts on through 360 (PathPilot does not roll A over)` |
| Łuk, cykl stały lub ruch sondy impulsowej, który obróciłby oś A | `the post writes a turning A on straight G0 / G1 moves only` |
| Ruch obracający oś A z punktu początkowego, którego postprocesor nie zna | `its path and time cannot be judged` |
| Ruch, który obraca oś A i którego nie można podzielić na tyle drobno, aby pozostał na swoim torze | `still bows` |
| Wychylenie, którego oś A wokół X nie może wykonać (pochylenie B lub C) | `the A axis about X cannot reach it` |

Przedostatni wiersz tabeli dotyczy toru między dwoma punktami. Maszyna przesuwa osie X, Y i Z po linii prostej, podczas gdy oś A się obraca, więc narzędzie nie przechodzi prosto po części. Postprocesor dzieli każdy taki ruch na krótsze ruchy, aż błąd będzie mniejszy niż 0.0002 in. Dlatego program ma wiele krótkich wierszy `G93`.

Odmowa nie jest błędem w Twoim projekcie. Oznacza, że postprocesor nie może zapisać bezpiecznego programu dla tego przypadku. Zobacz [Jak czytać komunikat odmowy](@/guide/reference/refusals.md).

## Sprawdź program w symulatorze PathPilot

Przed uruchomieniem na maszynie uruchom program w symulatorze PathPilot. PathPilot HUB firmy Tormach ma symulator 770MX.

1. Uruchom symulator 770MX. W ustawieniach PathPilot włącz 4. oś. Cztery ruchy testowe wykonano w PathPilot v2.14.4 z typem 4. osi `4" 4th Axis`. Dokumenty firmy Tormach dotyczące microARC 4 opisują kroki dla maszyny.
2. Wprowadź T1 do tabeli narzędzi, wraz z długością.
3. Ustaw G54 tak, aby program miał miejsce: Z0 to linia środkowa osi A, a narzędzie schodzi od Z0.875 do nieco poniżej Z0.
4. Wczytaj `first-continuous-4axis-part.nc` i uruchom go.

Sprawdź poniższe punkty. Aby zgłosić wynik, otwórz nowe zgłoszenie (issue) z wersjami CamCraft i PathPilot, użytym programem i tym, co zaobserwowano:

- Program wczytuje się bez błędu w wierszu `G93` ani `G94` i wykonuje się do `M30`.
- W wierszu 2686 pozycja osi A wynosi 180. W wierszach przed nim A wynosi 183.75 i 182.334. W następnych wierszach schodzi do 178.582 i 176.25. Nie przechodzi przez 0.
- Pozycja osi A pozostaje w przedziale od -85.741 do 265.687.
- Wiersz 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, trwa około 8 sekund.
- Po zakończeniu programu sterowanie jest w trybie `G94`.

## Na maszynie: praca blok po bloku, potem puste przejście

Symulator nie pokazuje Twojego uchwytu, długości narzędzia ani kierunku, w którym obraca się Twój stół. Ustaw przesunięcie punktu zerowego z prętem w uchwycie, jak opisano wyżej. Następnie wyjmij pręt i wykonaj poniższe kroki w podanej kolejności.

1. **Sprawdź kierunek osi A.** Tylko na czas tego kroku włóż do uchwytu pręt lub wskaźnik. W MDI, z narzędziem odsuniętym na bezpieczną odległość, wykonaj `G0 A90` z pozycji A0. Strona, która była zwrócona do Ciebie (przód), musi znaleźć się na górze. Jeśli na górze znajdzie się tył, zatrzymaj się: kierunek dla tego postprocesora jest odwrócony. Nie uruchamiaj programu.
2. **Opróżnij uchwyt.** Program dochodzi do X-1.25, a szczęki są na X-2. Upewnij się, że przy tym X, z narzędziem na promieniu pręta, nakrętka tulejki zaciskowej nie zawadza o korpus uchwytu ani o szczęki.
3. **Poznaj swoją pozycję G30.** Zmiana narzędzia odbywa się w zapisanej pozycji G30, a oś A może się tam obracać. Utrzymuj zapisaną pozycję Z dla G30 na górnym końcu przesuwu.
4. **Wykonaj początek programu blok po bloku.** Ustaw niskie wartości korekcji posuwu i posuwu szybkiego. Przechodź krok po kroku przez wiersze do pierwszego wiersza `G93` (wiersz 255). Sprawdź, czy `G53 G0 Z0` podnosi oś Z przed `G0 A44.604` i czy każdy szybki ruch między dwoma przejściami odbywa się na Z0.875.
5. **Wykonaj puste przejście całego programu.** Uchwyt ma pozostać pusty, a korekcje ustawione nisko; trzymaj rękę na przycisku wstrzymania posuwu (feed hold). Obserwuj, czy w pobliżu wiersza 2686 pozycja osi A przechodzi przez 180 bez przeskoku.
6. **Skrawaj dopiero po udanym pustym przejściu.** Jeśli któryś z powyższych kroków nie przebiegł zgodnie z opisem, zatrzymaj się: nie wkładaj pręta do uchwytu dla tego programu.

Jeśli każdy krok przebiega zgodnie z opisem, Twoja maszyna odczytuje ciągłą oś A, `G93` i `G94` tak, jak zapisuje je postprocesor. Zapisz wersję PathPilot i wynik w nowym zgłoszeniu (issue), wraz z wersją CamCraft i użytym programem.

## Zanim zaczniesz skrawać pręt

Program pozostawia powierzchnię czołową od strony uchwytu, więc nie przecina pręta. Żaden kompletny program ciągły nie został jeszcze wykonany na maszynie. Te kwestie pozostają po Twojej stronie:

- Półfabrykatem w projekcie musi być pręt, który znajduje się w uchwycie: 3/4 in średnicy, wysunięty 2 in ze szczęk, z wolnym końcem na G54 X0. Przy dłuższym lub grubszym pręcie zmień półfabrykat i wygeneruj ponownie.
- Przejście zbiera 0.035 in z promienia pręta za jednym razem. Przejście, które zaczyna się na X-1.25, rozpoczyna się od zagłębiania w naskórek pręta.
- Prędkość obrotowa i posuwy to liczby z przykładu. Nie są zaleceniem.
- Pierwsze skrawanie wykonaj z nisko ustawionymi korekcjami (override) i z ręką na przycisku wstrzymania posuwu (feed hold).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
