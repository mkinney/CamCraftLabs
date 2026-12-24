+++
title = "Sondowanie"
description = "Operacja Probe: co znajduje, jej ustawienia i wartości domyślne, co zapisuje w programie oraz zabezpieczenia wokół trzpienia pomiarowego."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona jest opisem referencyjnym operacji **Probe** z grupy **Drilling** na wstążce [operacji](@/guide/operations/_index.md). Informacje o samych kartach i o tym, co wybiera kliknięcie, znajdziesz na tamtej stronie; co ogólnie oznacza odmowa, opisuje [Odczytywanie odmowy](@/guide/reference/refusals.md).

Długości są w mm (w dokumencie calowym w calach), posuwy w mm/min (in/min).

Kolor niebieski pokazuje ruch w operacji; przerywany pomarańczowy pokazuje dojście i powrót; szary pokazuje przedmiot obrabiany. Te schematy nie są wygenerowanymi torami NC i nie mają skali.

## Probe

<!-- catalog:examples:start -->
**Przykłady**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Widok sondy impulsowej, która zbliża się do powierzchni, mierzy i odjeżdża.](../../../operation-paths.svg#Probe)

**Przeznaczenie:** pomiar części na maszynie sondą impulsową zamocowaną we wrzecionie, a następnie albo ustawienie przesunięcia punktu zerowego na podstawie tego, co sonda znajdzie, albo sprawdzenie części względem modelu. Operacja niczego nie tnie i nie usuwa materiału z półfabrykatu.

**Narzędzie.** Sonda impulsowa; wszystko inne zostaje odrzucone: "a probe operation mounts a touch probe, not a ..." (operacja sondowania wymaga sondy impulsowej, a nie innego narzędzia). Średnica kulki trzpienia pomiarowego jest średnicą narzędzia.

**Wybór.** Jeden element na karcie Geometry stanowi punkt wyjścia operacji; wybór zapisuje tryb, kierunki i oczekiwany punkt styku, a jedno cofnięcie to wszystko wycofuje:

- płaska ściana: dotknięcie **Face** przeciwnie do jej normalnej zewnętrznej;
- prosta krawędź: dotknięcie **Edge** na ścianie bocznej pod nią;
- narożnik: **Outside corner**, jedno dotknięcie w X i jedno w Y;
- okrągła pionowa ścianka lub obrzeże: **Bore centre** lub **Boss centre**.

To, czego sonda impulsowa nie może rzetelnie dotknąć, zostaje odrzucone: "the picked face is not planar - a face touch needs a flat face" (wybrana ściana nie jest płaska - dotknięcie ściany wymaga płaskiej ściany); "the picked face looks down - the stylus only descends in Z; probe it from a side" (wybrana ściana jest skierowana w dół - trzpień pomiarowy tylko opuszcza się w Z; sonduj ją z boku); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (wybrana ściana jest odchylona od X, Y i Z - sonda impulsowa dotyka wzdłuż osi); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (wybrana ścianka nie jest pionowa (stożek, zaokrąglenie lub pochylona ścianka) - środek otworu lub nadlewu wyznacza się na pionowej okrągłej ściance).

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Find (wyszukaj) | Ściana (Krawędź, Narożnik zewnętrzny, Środek otworu, Środek nadlewu, Nadlew prostokątny / żebro, Kieszeń prostokątna / rowek) |
| Geometry | Touch toward (kierunek dotknięcia) | -Z (narożnik: kierunki dotknięcia w X i Y, +Y dla Y) |
| Geometry | Radius (promień: otwór / nadlew) | 10 |
| Geometry | Length in X (długość w X) / Width in Y (szerokość w Y), prostokąt | 0 / 0 (0 pomija daną oś) |
| Geometry | Expected contact X / Y / Z (oczekiwany styk) | 0, 0, 0 (ustawia to wybór) |
| Heights (wysokości) | Clearance (wysokość bezpieczna, płaszczyzna bezpieczna) | 25 nad górną powierzchnią półfabrykatu |
| Passes (przejścia) | Approach clearance (odstęp bezpieczeństwa przy dojeździe) | 5 |
| Passes (przejścia) | Probe distance (dystans sondowania) | 1 |
| Passes (przejścia) | Back-off (odjazd) | 1 |
| Passes (przejścia) | Depth below edge (głębokość poniżej krawędzi) / Corner inset (odsunięcie od narożnika) | 3 / 5 |
| Feeds (posuwy) | Seek feed (posuw szukania) / Measure feed (posuw pomiarowy) | 300 / 30 |
| Maszyna | Result (wynik) | Ustaw G54 (Zgłoś i zatrzymaj, Ustaw G54 do G59) |
| Maszyna | Tolerance (tolerancja) | 0.5 |

Każde dotknięcie to szybkie szukanie, odjazd i powolne ponowne sondowanie pomiarowe; środek jest średnią z dotknięć przeciwległych ścianek. **Nadlew prostokątny** (lub żebro) jest dotykany od zewnątrz do środka, dwoma dotknięciami w X i dwoma w Y; do **kieszeni prostokątnej** (lub rowka) sonda wchodzi w jej środku i dotyka ścianek od wewnątrz, w kierunku od środka na zewnątrz. Wymiar 0 pomija swoją oś, więc żebro lub rowek sonduje się tylko w jednej osi. Prostokąt daje też błąd wymiaru w każdej sondowanej osi: odległość między dwoma zadziałaniami pomniejszoną o odległość nominalną (kulka trzpienia się znosi). Wartość dodatnia oznacza większy element. Błąd wymiaru jest tylko raportowany; **Tolerance** dotyczy środka. **Probe distance** to granica szukania poza oczekiwanym stykiem, a nie cel: sonda impulsowa zatrzymuje się tam, gdzie dotknie, i wywołuje alarm, jeśli do tego miejsca nic jej nie wyzwoli.

**Co zapisuje.** Postprocesor zapisuje każde dotknięcie jako ruch sondujący (skip), odjazd jako ruch przyrostowy z miejsca, w którym trzpień pomiarowy zadziałał, a ruchy między dotknięciami jako ruchy chronione, które zatrzymują się przy nieoczekiwanym styku. Potem wynik: przy **Set G54..G59** znalezione położenie jest zapisywane w tym przesunięciu punktu zerowego; przy **Report and stop** nic nie jest ustawiane. W obu przypadkach znalezione położenie odległe od modelu o więcej niż **Tolerance** zatrzymuje program z komunikatem, a dotknięcie, które niczego nie znajdzie, wywołuje alarm.

**Wartości raportowane przez program Tormach (PathPilot).** Wszystkie wartości są w jednostce programu (cale w programie G20, mm w programie G21). Każda wartość ma na wyświetlaczu stanu wiersz `DEBUG`, który podaje jednostkę; program nie zatrzymuje się z jego powodu.

| Parametr | Find (wyszukaj) | Wartość |
|---|---|---|
| `#190`, `#191` | każdy tryb | odchyłka każdej znalezionej osi, w kolejności X, Y, Z: pozycja znaleziona minus pozycja oczekiwana. Dla otworu lub nadlewu jest to błąd środka w X (`#190`) i w Y (`#191`) |
| `#192` | Środek otworu, środek nadlewu, prostokąt sondowany w X i Y | błąd średnicy (lub wymiaru) w X: średnica zmierzona między dotknięciami w X minus dwukrotność wartości **Radius**, a dla prostokąta zmierzona długość minus **Length in X** |
| `#193` | Środek otworu, środek nadlewu, prostokąt sondowany w X i Y | błąd średnicy (lub wymiaru) w Y, tak samo dla dotknięć w Y |

Dodatni błąd średnicy oznacza otwór lub nadlew większy niż jego wymiar nominalny. Średnica to odległość między dwoma przeciwległymi zadziałaniami plus średnica kulki końcówki pomiarowej (otwór) lub minus ta średnica (nadlew). Średnica kulki to średnica narzędzia będącego sondą impulsową. Błąd średnicy jest tylko raportowany: nie dotyczy go żadna tolerancja i nigdy nie zmienia on przesunięcia punktu zerowego. Błąd wymiaru prostokąta to ta sama wielkość dla dwóch przeciwległych dotknięć, a jego wiersz `DEBUG` również zawiera `DIA ERROR`. Prostokąt sondowany tylko w jednej osi (żebro lub rowek) ma jedną znalezioną oś: jego odchyłka to `#190`, a błąd wymiaru to `#191`.

Postprocesory Fanuc, Haas, Sinumerik, Mazak, Doosan DNM i Tormach zapisują sondowanie. Postprocesory Heidenhain i Carvera odmawiają sondowania. Skrypt postprocesora, który nie potrafi zapisać ruchu sondy impulsowej, jest odrzucany z komunikatem, który wymienia go z nazwy ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Postprocesor Tormach raportuje błędy wymiaru otworu, nadlewu i prostokąta. Pozostałe postprocesory tylko ustawiają lub sprawdzają środek.

**Zabezpieczenia.**

- Każdy ruch końcówki pomiarowej jest sprawdzany względem modelu: kulka, która gdziekolwiek przed oczekiwanym kontaktem lub po nim zbliży się do części na mniej niż swój promień, oznacza końcówkę przepychaną przez materiał. Jest to oznaczane jako wcięcie w część, a postprocesowanie zostaje wstrzymane. Zamodelowany korpus sondy impulsowej, znajdujący się powyżej końcówki, również jest sprawdzany.
- Droga sondy impulsowej większa niż 2 mm jest oznaczana ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Częste odmowy:** "the back-off must not exceed the approach clearance" (wycofanie nie może przekraczać odstępu bezpieczeństwa przy dojściu); "probe feeds must be positive and the measuring feed no faster than the seek" (posuwy sondy impulsowej muszą być dodatnie, a posuw pomiarowy nie może być szybszy niż posuw wyszukiwania); "an edge is probed along X or Y, not Z" (krawędź sonduje się wzdłuż osi X lub Y, nie Z); "a corner takes one X touch and one Y touch" (narożnik wymaga jednego dotknięcia w X i jednego w Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (w otworze o tym promieniu nie ma miejsca na kulkę końcówki i jej wycofanie); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (prostokątny nadlew lub kieszeń wymaga wymiaru w X lub w Y; zero pomija oś); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (w kieszeni o tej szerokości w X nie ma miejsca na kulkę końcówki i jej wycofanie); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (płaszczyzna bezpieczna nie zapewnia nad sondowanym elementem miejsca na kulkę końcówki i dojście); "the probe tolerance must be positive" (tolerancja sondy impulsowej musi być dodatnia); "the work offset to set must be one of G54..G59" (ustawiane przesunięcie punktu zerowego musi należeć do podanego zakresu).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
