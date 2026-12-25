+++
title = "Obróbka indeksowana: 3+1 i 3+2"
description = "Obróć oś obrotową do stałego położenia kątowego, a następnie skrawaj zwykłymi operacjami 3-osiowymi."
weight = 2
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

W obróbce indeksowanej osie obrotowe pozostają nieruchome podczas skrawania narzędziem. Narzędzie lub część są utrzymywane w jednej orientacji przez całą operację, więc samo przejście to zwykła obróbka 3-osiowa. Stosuj ją do kilku powierzchni jednej części w jednym zamocowaniu, do dostępu do powierzchni ustawionej pod kątem oraz aby użyć krótszych narzędzi przy głębokich elementach.

CamCraft ma jeden element interfejsu dla obu rodzajów: grupę **Tilted plane (3+2)** w operacji płaskiej. Nie jest to osobny tryb maszyny.

## Konfiguracja

1. Zamontuj plik maszyny z potrzebną osią obrotową (zobacz [listę dostarczanych plików](@/guide/multi-axis/_index.md)).
2. Dodaj operację płaską. Pochylenie przyjmują: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer i Circular. Nie mają go: wiercenie, operacje 3D i operacje obróbki wieloosiowej, toczenie, Trochoidal Slot, Probe i Plasma.
3. We właściwościach operacji zaznacz **Tilted plane (3+2)**. Ustaw **Tool axis A** i **Tool axis B** (w stopniach) oraz **Plane origin** X, Y i Z (punkt, w którym zakotwiczona jest płaszczyzna skrawania, w mm w układzie globalnym). Przy tworzeniu polecenia A jest ograniczone do -90..90, a B do -180..180; wszystko inne jest odrzucane. C pozostawia się maszynie.
4. Każdy ruch operacji utrzymuje tę jedną orientację. Wskazania, odsunięcia i granice operacji są odczytywane w pochylonej płaszczyźnie, z własnymi osiami X i Y tej płaszczyzny.

Każda operacja ma własne pochylenie, więc jedno zamocowanie może zawierać kilka pozycji indeksowania: ustaw inne pochylenie w każdej operacji. Zmiana pochylenia to zwykła edycja parametru, którą można cofnąć.

**3+1** to pochylenie z ustawionym A i z B równym zeru na maszynie z jednym stołem A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** ustawia zarówno A, jak i B na maszynie z dwiema osiami obrotowymi (`tilthead.mch`).

## Przesunięcie punktu zerowego przy każdym indeksowaniu

Na maszynie ze stołową osią obrotową przesunięcie punktu zerowego jest umieszczone w układzie zamocowania, a postprocesor indeksowany obraca stół wokół linii środkowej osi obrotowej. `tormach.cps` i `haas.cps` zapisują swój pochylony tor w układzie indeksowanym, więc Y0 i Z0 przesunięcia punktu zerowego muszą leżeć na linii środkowej osi A; każdy z nich informuje o tym w uwadze przy pierwszym indeksowaniu. Kontrola przestrzeni obrotu przy indeksowaniu przyjmuje to samo założenie: początek układu współrzędnych obrabianego przedmiotu leży na linii osi obrotowej. Zamocowanie, w którym początek układu współrzędnych obrabianego przedmiotu znajduje się gdzie indziej (pierwsza strona z punktem zerowym przedmiotu na górze półfabrykatu), podaje, jak daleko ten początek jest od osi obrotu, a kontrola mierzy od tego miejsca ([Przestrzeń obrotu przy indeksowaniu](@/guide/multi-axis/checks.md#index-swing)).

Sposób zapisu pozycji indeksowanej zależy od postprocesora:

- `tormach.cps` zapisuje samo A, jako `G0 A..` po powrocie na bezpieczną wysokość Z maszyny, na początku sekcji. Na powierzchni obrabianej w pozycji indeksowanej nie zapisuje słowa A w ruchu roboczym. Odrzuca wychylenie B lub C, wartość A poza podanym zakresem przesuwu, łuk przy wychyleniu (tor przy wychyleniu składa się z cięciw), ruch obracający A inny niż prostoliniowy `G0` / `G1` oraz wychylenie na maszynie bez osi A wokół X. Ruch A wewnątrz operacji jest zapisywany w `G93` (zobacz [Ciągła obróbka 4-osiowa](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` zapisuje A w ten sam sposób, jako `G53 G0 Z` na bezpieczną wysokość Z maszyny, a następnie samo `G0 A..`, na początku sekcji, z `M11` przed nim i `M10` po nim, gdy włączona jest opcja **Use rotary brake codes**. Na końcu programu obraca oś obrotową A z powrotem do 0. Odrzuca wychylenie B lub C, wartość A poza podanym zakresem przesuwu, łuk, cykl stały lub ruch sondy impulsowej przy zaindeksowanej osi A albo taki, który obraca A, obrót A wewnątrz operacji na maszynie, która nie podaje prędkości posuwu osi A, oraz wychylenie na maszynie bez osi A wokół X. Ruch A wewnątrz operacji jest zapisywany w `G93` (zobacz [Ciągła obróbka 4-osiowa](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` i `doosan-dnm.cps`, gdy `machine.rtcp` ma wartość true, włączają `G43.4` i zapisują kąty (zobacz [Maszyny, kinematyka i TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` obsługuje indeksowaną obróbkę AC na maszynie stół–stół ze zmierzonymi danymi punktów obrotu. Odrzuca jednoczesny ruch osi obrotowych. Przykładowego stołu kołyskowego używaj dopiero po zastąpieniu jego wymyślonych wymiarów wartościami zmierzonymi.
- Pozostałe postprocesory odrzucają wychylenie.

## DXF w zamocowaniu 3+2

Gdy drugie zamocowanie przejmuje półfabrykat z modelu i obraca go za pomocą wyrównania części (na przykład A -90), dawna górna powierzchnia półfabrykatu stoi bokiem. `import_dxf` do tego zamocowania układa profil na własnej górnej płaszczyźnie zamocowania: wysokością jest najwyższa współrzędna Z obróconego półfabrykatu w układzie współrzędnych zamocowania, czyli góra półfabrykatu, którą pokazuje `get_job`. Płaszczyzna musi być płaska w układzie współrzędnych zamocowania, więc obrót jest tylko wokół Z. Początek XY i obrót wokół Z pochodzą z półfabrykatu sprzed wyrównania, więc wyrównanie nie przesuwa profilu. Półfabrykat z modelu wychylony bez wyrównania, które tłumaczy to wychylenie, oraz półfabrykat bez skończonej góry są odrzucane, a komunikat je wymienia. `import_svg`, `insert_text` i `insert_outline_text` podają tę samą przyczynę, gdy półfabrykat nie ma płaskiej góry. Niewychylony półfabrykat i każde zwykłe zamocowanie 3-osiowe zachowują swoje rozmieszczenie.

## Co jest sprawdzane

- Kontrola maszyny podczas generowania programu postprocesorem: wychylenie na maszynie, która nie podaje wychylnej osi obrotowej, kąt poza zakresem przesuwu osi obrotowej oraz orientacja, której jedyna oś obrotowa maszyny nie może osiągnąć, są za każdym razem wymieniane w komunikacie i blokują wygenerowanie programu.
- Korekcja promienia frezu po stronie sterowania nie działa w wychylonej operacji zarysu 2D Contour: wybierz **In computer**.
- Chwyt narzędzia i oprawka względem części i uchwytów obróbkowych wzdłuż wychylonych ruchów.
- Przestrzeń obrotu przy indeksowaniu: zobacz [Kontrole](@/guide/multi-axis/checks.md).

![Niebezpieczny przykład indeksowanego frezowania planowego w CamCraft z ostrzeżeniami o wcięciu w część na prostokątnym przedmiocie obrabianym](../../../images/guide/op-indexed-3plus2.png)

**Niebezpieczny przykład. Nie generuj programu postprocesorem i nie obrabiaj.** Zrzut ekranu pokazuje wcześniejszy tor dla `Indexed Face1` w `examples/guide-multiaxis.camproj`. Widać na nim **30 ostrzeżeń o wcięciu w część** w miejscach, gdzie frez wchodzi w chronioną powierzchnię wykończoną, oraz **1 ostrzeżenie o zbyt niskim pierwszym przejeździe**. Po zmianie narzędzia pierwszy przejazd może przeciąć dowolną część półfabrykatu. Na zrzucie ekranu najwyższy naroż leży 11.114 mm od początku płaszczyzny wzdłuż wychylonej osi narzędzia, a wysokość odstępu bezpieczeństwa wynosi wzdłuż tej osi tylko 10 mm.

Zapisana operacja ustawia teraz wysokość odstępu bezpieczeństwa na 34 mm i Top Z na 30 mm, z głębokością skrawania 1.5 mm. W odniesieniu wysokości tej operacji najwyższy naroż półfabrykatu leży na 31.114 mm. Pierwsze przejście usuwa najwyżej 1.114 mm półfabrykatu, a wysokość odstępu bezpieczeństwa jest powyżej tego naroża. Ponownie wygenerowany tor nadal ma **51 ostrzeżeń o wcięciu w część** tam, gdzie przecina chronioną powierzchnię wykończoną. Postprocesor odrzuca projekt, dopóki te ostrzeżenia pozostają.

W zamocowaniu do obróbki ustaw wysokość odstępu bezpieczeństwa powyżej półfabrykatu i wszystkich uchwytów obróbkowych. Wyrównaj wychyloną płaszczyznę i jej początek z zamierzoną powierzchnią, a następnie popraw głębokość przejścia i granicę obróbki tak, aby frez omijał chroniony model gotowy. Przed uruchomieniem postprocesora lub obróbką wygeneruj tor narzędzia ponownie i sprawdź, czy nie ma ostrzeżeń o wcięciu w część ani o kolizji. Wychylony program, który symulacja półfabrykatu zgłasza jako "not judged" (nie oceniono), nie przeszedł kontroli bezpieczeństwa. Zobacz [Kontrole](@/guide/multi-axis/checks.md).

## Przepis: blok obrabiany z trzech stron, 3+1

Na maszynie ze stołem A (na przykład z plikiem Tormach microARC 4).

1. Zamocuj blok na osi obrotowej i umieść przesunięcie punktu zerowego na jej linii środkowej.
2. Op 1: 2D Pocket lub Face na górze, bez wychylenia (A0).
3. Op 2: skopiuj ją, zaznacz **Tilted plane (3+2)**, A = 90, B = 0 i ustaw Plane origin, czyli początek płaszczyzny, w punkcie na tej powierzchni.
4. Op 3: to samo z A = -90.
5. Uruchom każdą operację, a następnie Post.

Na stole z jedną osią A ta kontrolka pochylonej płaszczyzny obejmuje kąty A od -90 do 90 stopni. Aby dostać się do przeciwległej strony, użyj drugiego zamocowania z wyrównaniem części **Flip over X**. W tak wyrównanym zamocowaniu używaj operacji płaskich bez pochylonej płaszczyzny; połączenie wyrównania zamocowania z pochyloną płaszczyzną jest odrzucane.

## Przepis: otwór pod kątem, 3+2

Operacja Drill w CamCraft nie obsługuje wychylenia, więc otwór odchylony od pionu obrabia się jako okrąg: na maszynie z głowicą wychylną dodaj operację **Circular** (kieszeń kołową o podanym środku i promieniu), zaznacz **Tilted plane (3+2)**, ustaw A i B tak, aby oś narzędzia biegła wzdłuż otworu, ustaw Plane origin (początek płaszczyzny) w punkcie wejścia otworu i ustaw głębokość. Cykl wiercenia pod kątem nie jest zaimplementowany.

## Niezaimplementowane

- Wychylone cykle wiercenia.
- Ocena wychylonego programu w symulacji półfabrykatu: wychylony program jest wprost zgłaszany jako "not judged" (nie oceniono), zamiast być oceniany tak, jakby narzędzie stało pionowo. Opisane wyżej kontrole zasięgu i chwytu nadal działają.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).
