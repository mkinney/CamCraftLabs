+++
title = "Twoja pierwsza część na frezarce typu router"
description = "Zaprogramuj część z materiału płytowego na Sienci AltMill 4x4 (grblHAL) i przygotuj dane wyjściowe dla warsztatowych frezarek typu router RichAuto DSP A11."
weight = 5
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ten przewodnik prowadzi przez zadanie frezowania materiału płytowego na routerze CNC, od ustawienia półfabrykatu do sprawdzonego pliku `.nc`, z użyciem profilu maszyny **Sienci AltMill 4x4** z CamCraft i wbudowanego postprocesora **grblHAL** (`assets/posts/grblhal.cps`), a także zawiera uwagi warsztatowe dla frezarek typu router ze sterownikiem ręcznym **RichAuto DSP A11**.

Projekt towarzyszący w repozytorium: `examples/first-router-part.camproj` (płyta wspornika `140 × 100 × 12 mm` wyśrodkowana na półfabrykacie z arkusza `200 × 160 × 12 mm`). Możesz go otworzyć w aplikacji poleceniem **Open** lub uruchomić bez interfejsu graficznego, korzystając z [przewodnika po CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Krok po kroku: od rysunku 2D do programu dla routera

Poniższe rozdziały szczegółowo omawiają część z projektu towarzyszącego. Te same kroki mają zastosowanie do każdej części z arkusza wycinanej na podstawie rysunku 2D:

1. **Przygotuj arkusz i maszynę.** Wczytaj swoją frezarkę typu router (na przykład **Tormach 24R** lub **Sienci AltMill 4x4**), na stronie **Stock** ustaw półfabrykat **Box** zgodny z grubością i wymiarami arkusza, a następnie zaimportuj swój profil DXF 2D na górną powierzchnię półfabrykatu.
2. **Wykonaj przejście po obrysie z mostkami.** Dodaj operację zarysu **2D Contour** na zewnętrznym łańcuchu profilu, wybierz płaski frez (na przykład `EM-0400-2FL`) i na karcie **Passes** ustaw **Tab count**, **Tab width** oraz **Tab height**, aby w dolnym przejściu część pozostała połączona z arkuszem. Mostki są włączone, gdy `Tab count` jest większe niż `0`; nie ma osobnego przełącznika. Kliknij **Generate** i sprawdź ścieżkę narzędzia w oknie widoku.
3. **Postprocesowanie i puste przejście.** Kliknij **Post**, aby zapisać plik z kodem G dla sterowania routera. Przed obróbką materiału zawsze wykonaj na sucho puste przejście nad płytą ochronną.

## Maszyna, półfabrykat z arkusza i G54 w narożniku

1. **Wybierz profil routera i postprocesor.** Otwórz okno wyboru maszyny i wybierz **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, wrzeciono `1200–24000 RPM`). Ustaw postprocesor na **grblHAL** (`grblhal.cps`). W części [Maszyny](@/guide/check-and-post/machines.md) opisano, jak CamCraft modeluje routery w ramach rodzaju maszyny `mill`.
2. **Zdefiniuj półfabrykat z arkusza (`Setup > Stock`).** Użyj półfabrykatu `Box` o wymiarach `200 × 160 × 12 mm` wokół modelu `140 × 100 × 12 mm`. Pozostawia to ze wszystkich czterech stron obrzeże mocujące `30 mm` na dociski na obwodzie, wkręty mosiężne lub taśmę dwustronną na płycie ochronnej z MDF.
3. **Zamodeluj dociski, jeśli znajdują się blisko przejścia.** CamCraft nie ma jeszcze dedykowanego generatora płyty ochronnej, stołu podciśnieniowego ani docisków dla routerów — zamodeluj fizyczne dociski jako uchwyty obróbkowe (zobacz [Mocowanie przedmiotu](@/guide/set-up/workholding.md)) albo utrzymuj wysokość powrotu bezpiecznie powyżej łbów elementów złącznych.
4. **Ustaw przesunięcie punktu zerowego w narożniku (`G54`).** W **Setup > Origin** umieść `G54` w **przednim lewym górnym narożniku** półfabrykatu z arkusza (`X = -100`, `Y = -80`, `Z = 12` we współrzędnych dokumentu). W wygenerowanym kodzie G (`G54`) każda współrzędna X/Y pozostaje dodatnia, w zakresie `0..200 mm × 0..160 mm`. Głębokości skrawania są ujemne względem wierzchu arkusza: zarys sięga `-12 mm`, a wiertło sięga `-14.803 mm`, aby się przebić (`1 mm` poza pełną średnicę plus `1.803 mm` na wierzchołek wiertła `118°` poniżej półfabrykatu `12 mm`). Odpowiada to narożnikowej płytce dotykowej Z lub krążkowi do ustawiania punktu zerowego leżącemu na arkuszu. Więcej o orientacji układu współrzędnych obrabianego przedmiotu (WCS) znajdziesz w części [Jednostki i współrzędne](@/guide/reference/units-and-coordinates.md).

## Dobór narzędzi (płaski frez trzpieniowy i wiertło)

Otwórz **Setup > Tools** i dodaj dwa narzędzia z katalogu:

- **Płaski frez trzpieniowy (`EM-0600-4FL`):** średnica `6 mm`, promień naroża `0 mm`, długość ostrzy `15 mm`, średnica chwytu `8 mm`, `9500 RPM`, posuw `1800 mm/min`. Płaskim czołem to samo narzędzie wykonuje przejścia na dnie kieszeni i po zewnętrznym profilu. Przed obróbką profilu zawsze porównaj użyteczną długość ostrzy z grubością arkusza: tutaj ostrza `15 mm` z zapasem obejmują arkusz `12 mm`, natomiast arkusz `18 mm` spowodowałby, że szerszy chwyt `8 mm` naparłby na nieobrobioną ściankę półfabrykatu i wywołał odmowę z powodu zasięgu.
- **Wiertło (`DR-0600`):** wiertło kręte `6 mm` (długość rowków `18 mm`, `7500 RPM`, posuw `620 mm/min`) do czterech narożnych otworów montażowych `Ø6.2 mm`. Wiertło kręte wykonuje otwory przelotowe, zanim przejścia frezowania poluzują część.

Przy suchym drewnie, MDF lub sklejce ustaw w każdej operacji chłodziwo na **Coolant = Off**, aby postprocesor nie włączył chłodzenia zalewowego (`M8`). Zobacz [Narzędzia](@/guide/set-up/tools.md) i [Zamocowania](@/guide/set-up/setups.md).

## Kolejność przejść i operacje

Ułóż operacje od wewnątrz na zewnątrz, aby otaczający arkusz sztywno utrzymywał część aż do ostatniego przejścia (zobacz [Kolejność operacji](@/guide/check-and-post/order-of-operations.md) i [Operacje 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Kliknij **Detect holes** na `router-part`, aby dodać cztery otwory przelotowe, gdy arkusz jest jeszcze całkowicie nienaruszony. Pozostaw **Cycle** na `Auto` (`grblhal.cps` generuje dziobanie z łamaniem wióra `G73`, gdy ustawiono dziobanie `4 mm`), odstęp bezpieczeństwa **Clearance** na `Top of stock + 15 mm`, powrót **Retract** na `Top of stock + 5 mm`, a chłodziwo na **Coolant = Off**. Wykryte otwory przelotowe obejmują przebicie `1 mm` poza pełną średnicę (plus `1.803 mm` na wierzchołek wiertła `118°`) poniżej półfabrykatu `12 mm`: dno wiercenia w wygenerowanym programie wynosi `-14.803 mm` w `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` dla pierwszego otworu). Przed uruchomieniem wiercenia sprawdź tę głębokość.
2. **`2D Pocket1` (2D tab > Pocket).** Wskaż powierzchnię dna centralnego zagłębienia `50 × 30 × 4 mm`, używając `EM-0600-4FL`. Użyj strategii `Waterline`, wejścia **Entry = Helix** (promień linii śrubowej `1.2 mm`), szerokości frezowania `3 mm`, głębokości skrawania `2 mm`, posuwu zagłębiania `400 mm/min`, a chłodziwo ustaw na **Coolant = Off**.
3. **`2D Contour1` (2D tab > Contour — zarys na końcu, z mostkami).** Wskaż zewnętrzne łańcuchy dolnych krawędzi `router-part`, używając tego samego płaskiego freza trzpieniowego `EM-0600-4FL`, tak aby sekwencja `Drill` -> `Pocket` -> `Contour` wymagała tylko jednej ręcznej zmiany narzędzia (`T1 M6` -> `T2 M6`):
   - Pozostaw **Side = Outside** oraz korekcję frezu **In computer** (`G40`).
   - Ustaw **Top** na `Top of stock (0 mm)`, **Bottom** na `Bottom of stock (0 mm)`, a **Stepdown** na `4 mm` (trzy przejścia na głębokość: `-4`, `-8`, `-12 mm`).
   - Na karcie **Passes** ustaw mostki: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. W ostatnim przejściu na pełnej głębokości frez przechodzi górą nad czterema mostkami `8 mm` na obwodzie, dzięki czemu gotowy wspornik pozostaje przytwierdzony do arkusza i nie odrywa się, wpadając na frez.

## Symulacja, sprawdzenie odstępów bezpieczeństwa i postprocesowanie do `.nc`

Kliknij **Simulate**, przewiń symulację przez `Drill1` -> `2D Pocket1` -> `2D Contour1` i sprawdź **Deviate**:

- Sprawdź, czy liczba wcięć w część wynosi `0`, i upewnij się, że cztery mostki na obwodzie nadal łączą część z zewnętrznym odpadem arkusza.
- Małe zaokrąglenia `3 mm` w narożach wewnętrznych pozostają nieobrobione w ostrych narożach kieszeni `90°` (to nadmiar materiału pozostawiony przez okrągły frez trzpieniowy `6 mm`, a nie wcięcie w część).
- Sprawdź odstęp bezpieczeństwa zarówno dla zarysu (`-12 mm` Z w `G54`), jak i dla przebicia wiertłem (`-14.803 mm` Z: `1 mm` poza pełną średnicę plus `1.803 mm` na wierzchołek wiertła poniżej półfabrykatu `12 mm`). Upewnij się, że płyta ochronna dopuszcza takie zagłębienie, a wszystkie wkręty i inne elementy złączne nie znajdują się na drodze torów wiercenia i zarysu na całej głębokości skrawania.

Kliknij **Post** (przy wybranym **grblHAL**), aby zapisać `first-router-part.nc`. Prawidłowy program zaczyna się metrycznym nagłówkiem `grblhal.cps`, przed każdym `T<n> M6` wykonuje uniesienie przez `G53 G0 Z0`, wykonuje `G54`, dziobanie `G73` dla `Drill1`, wejście śrubowe dla `2D Pocket1`, przejścia obwodowe z mostkami dla `2D Contour1` i kończy się poprawnie poleceniami `G53 G0 Z0` / `M30` (i nie zawiera linii `G43`, `G49` ani `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Częste odmowy dla routerów

Zanim plik `.nc` zostanie zapisany, zadania na router chroni kilka zabezpieczeń (zobacz [Postprocesowanie i weryfikacja](@/guide/check-and-post/posting.md) oraz [Wykaz odmów](@/guide/reference/refusals.md)):

- **Korekcja frezu `G41` / `G42`:** `grblhal.cps` odrzuca korekcję w sterowaniu (Control) oraz korekcję zużycia (Wear) i w komunikacie wymienia je z nazwy (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Pozostaw wybrane **In computer**.
- **Gwintowanie sztywne (`G84`):** `grblhal.cps` odrzuca cykle gwintowania `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Brak wysokości odstępu bezpieczeństwa lub powrotu / `AfterOperation::Home`:** `grblhal.cps` odrzuca operację bez określonej płaszczyzny odstępu bezpieczeństwa lub płaszczyzny powrotu, a także odrzuca akcję `Home` po operacji.
- **Limity prędkości obrotowej wrzeciona:** wartości RPM powyżej `24000` (a także ujemne lub niebędące liczbami skończonymi) są odrzucane jako niezgodne z zakresem wrzeciona `Sienci AltMill 4x4`.
- **Sondowanie w grblHAL:** `grblhal.cps` odrzuca operacje sondowania.
- **Zasięg przy danym chwycie i kolizje ze stołem / uchwytami:** głębokie wycięcia przekraczające użyteczną wartość `flute_len` przy większym chwycie albo tory narzędzia powodujące kolizję z uchwytami lub limitami Z nie przechodzą weryfikacji i blokują postprocesowanie.

## Routery warsztatowe z RichAuto DSP A11

CamCraft zawiera dedykowany postprocesor `richauto.cps` dla **RichAuto DSP A11**. Zapisuje on metryczne pliki `.mmg`. Profile maszyn Laguna i Grizzly nie są jeszcze dostarczane; skonfiguruj i sprawdź plik maszyny dla swojego routera. Powyższy program dla grblHAL nie jest programem dla RichAuto.

Postprocesor RichAuto domyślnie przyjmuje jedno narzędzie na program. Ręczna zmiana narzędzia w obrębie programu wymaga opcji postprocesora `ReadT`, pilota ustawionego na Read T oraz pliku maszyny, który deklaruje ręczne zmiany narzędzi. Przy przygotowaniu sterowania stosuj poniższe praktyki z publicznie dostępnych instrukcji obsługi OEM RichAuto DSP A11:

- **Formatowanie pamięci USB (`FAT16` / `FAT32`) i nazwy plików `8.3`:** Sformatuj pamięć USB jako **`FAT32`** (lub `FAT16`; zwykle najbardziej niezawodne są nośniki `2–8 GB` — unikaj exFAT i NTFS) i nadaj każdemu plikowi nazwę ściśle w formacie **`8.3`**, wielkimi literami ASCII i bez spacji (na przykład `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Programy większe niż kilkaset kilobajtów przed naciśnięciem startu skopiuj z `U-Disk` do wewnętrznej pamięci DSP (`512 MB`), aby rozłączenia USB nie mogły zatrzymać ruchu w trakcie przejścia.
- **Sprawdź `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Ustaw **`AbsCntr = Off`**, aby używane były przyrostowe środki łuków (`I`/`J`, zgodnie z `G91.1`), zamiast interpretowania `I`/`J` jako absolutnych współrzędnych środka, co zniekształca małe łuki w rozległe okręgi.
  - Przed obróbką półfabrykatu sprawdź `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` i `Ign G40` pod kątem okablowania swojego routera.
- **Skalibruj krążek dotykowy osi Z (`C.A.D Thickness`):** Zmierz suwmiarką w milimetrach wysokość aluminiowego lub mosiężnego krążka dotykowego i zapisz dokładnie tę wartość w **`MENU -> Machine Setup -> C.A.D Thickness`**. Dojedź ręcznie w osiach X i Y do przedniego lewego narożnika arkusza (`G54` `(0, 0)`) i naciśnij **`XY→0`**, aby ustawić punkt zerowy przedmiotu w X/Y. **`ORIGIN/OK`** powraca do istniejącego punktu zerowego przedmiotu; nie ustawia go. Zobacz [instrukcję OEM RichAuto A11, punkty 2.3 i 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Połóż krążek płasko na powierzchni arkusza pod frezem (w razie potrzeby podłącz zacisk masy) i naciśnij **`ON/OFF + MENU`**, aby automatycznie wyzerować Z (albo dotknij przez kartkę papieru i wyzeruj Z ręcznie).
- **Przy domyślnych ustawieniach postprocesora używaj jednego pliku `.mmg` na każdy frez lub wiertło.** Wstrzymaj w CamCraft operacje drugiego narzędzia, wybierz postprocesor RichAuto DSP A11 i wygeneruj dla każdego narzędzia jeden plik **z jednym narzędziem**: `DRILL1.MMG` dla `DR-0600`, a następnie `MILL1.MMG` dla `EM-0600-4FL`. Przed **pustym przejściem** nad przedmiotem obrabianym sprawdź ustawienia programu i pilota pod kątem zamierzonego punktu zerowego przedmiotu i odstępu bezpieczeństwa. Warunki ręcznej zmiany narzędzia w obrębie jednego programu podano powyżej.

## Lista zrzutów ekranu

Dostępne jest przechwytywanie interfejsu w trybie headless. Poniższe obrazy do przewodnika trzeba jeszcze wykonać i sprawdzić:

- Prostopadłościan półfabrykatu (`200 × 160 × 12 mm`), model wspornika i przedni lewy początek układu `G54`
- `2D Pocket1`: rampa śrubowa i współśrodkowe przejścia warstwicowe wewnątrz centralnego zagłębienia
- `2D Contour1`: tor po obwodzie pokazujący cztery mostki `8 mm` w ostatnim przejściu
- `Simulate` + `Deviate`: widok usuwania materiału dla gotowego wspornika z mostkami

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
