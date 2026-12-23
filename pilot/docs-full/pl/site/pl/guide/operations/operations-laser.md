+++
title = "Cięcie laserowe"
description = "Operacja Laser Profile: szczelina cięcia, kierunek cięcia, dobiegi i wybiegi, mostki, moc, wymagana wycinarka laserowa oraz najczęściej spotykane odmowy."
weight = 8
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona jest opisem referencyjnym operacji **Profil laserowy**, jedynego rodzaju w grupie **Laser** na wstążce [operacji](@/guide/operations/_index.md). Same karty i to, co wybiera kliknięcie, opisano na tamtej stronie; ogólne znaczenie odmowy opisano w sekcji [Jak czytać odmowę](@/guide/reference/refusals.md).

Długości są w mm (w dokumencie calowym w calach), posuwy w mm/min (in/min), czasy w sekundach, moc w procentach maksymalnej mocy źródła laserowego.

Kolor niebieski pokazuje ruch w operacji, a szary przedmiot obrabiany. Schemat nie jest wygenerowanym torem NC i nie ma skali.

## Maszyna, narzędzie i postprocesor

**Wycinarka laserowa.** Laser Profile wymaga zamocowania, którego maszyną jest wycinarka laserowa (rodzaj maszyny `laser`, zobacz [Maszyny](@/guide/check-and-post/machines.md)).

**Głowica laserowa.** Narzędziem jest **Laser head**, a jego średnica to szerokość szczeliny cięcia. Katalog startowy zawiera `LZ-KERF-020` (szczelina cięcia 0.2 mm). Inny rodzaj narzędzia jest odrzucany ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (profil laserowy wymaga głowicy laserowej, a nie innego narzędzia – jej średnica to szerokość szczeliny cięcia)).

**Postprocesor Grbl 1.1 Laser.** Dostarczany szablon maszyny `Grbl laser cutter (template)` (tryb maszyny **Laser cutting**) wskazuje postprocesor `Grbl 1.1 Laser` i jest to jedyny postprocesor, jaki otrzymuje wycinarka laserowa. Dla każdego przejścia zapisuje on szybki ruch do punktu przebijania, przebijanie ze stałą mocą (`M3` z przerwą czasową `G4` równą czasowi przebijania, bez przerwy, gdy czas przebijania wynosi 0), następnie przejście z mocą dynamiczną (`M4`) oraz `M5` przed następnym szybkim ruchem. Słowo S to moc: pełna moc to S1000, chyba że zmienisz opcję postprocesora `maxPower`. Nagłówek programu nakazuje przed uruchomieniem ustawić w sterowaniu `$32=1` (tryb laserowy) oraz `$30` na tę wartość.

Postprocesor odrzuca, wskazując z nazwy: sekcję bez mocy lasera (tor frezowania, cięcia plazmowego lub cięcia wodą), maszynę, która nie jest wycinarką laserową, prędkość obrotową wrzeciona, chłodziwo, korekcję **In control** (G41/G42), przejście zmieniające Z, cykl stały oraz przejście poza podanym zakresem przesuwu. Inny postprocesor na wycinarce laserowej jest odrzucany z podaniem jego nazwy. Symulacja półfabrykatu nie ocenia usuwania materiału laserem.

## Profil laserowy

{{ <icon name="op-laser-profile" /> }} ![Widok z góry: wiązka wycina najpierw otwór od punktu przebijania wewnątrz niego, a następnie zarys płyty od punktu przebijania w odpadzie.](../../../operation-paths.svg#LaserProfile)

**Zastosowanie:** wycinanie części z płaskiego arkusza wiązką lasera: jedno przejście na wylot na każdy zarys, z korekcją o szczelinę cięcia na stronę odpadu, z dobiegami zaczynającymi się w odpadzie i z otworami wycinanymi przed konturem zewnętrznym, który uwalnia część. Przejście podlega tym samym zasadom co [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Wybór:** zamknięte zarysy i otwarte ciągi do wycięcia, na karcie Geometry. Bez wyboru wycinana jest sylwetka przelotowa modelu. Jako źródło działa też cały umieszczony profil DXF: każdy łańcuch szkicu jest odczytywany z uwzględnieniem jego umieszczenia, szczelina cięcia leży po stronie odpadu (na zewnątrz konturu zewnętrznego, wewnątrz otworu), a otwory są wycinane najpierw. Pierścień, który nie jest prawidłowy, jest odrzucany z podaniem jego nazwy. Wybrane łańcuchy profilu DXF nadal są odrzucane z podaniem nazwy.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Kerf width (szerokość szczeliny cięcia) | Głowica laserowa: średnica głowicy laserowej |
| Geometry | Compensation (korekcja) | W komputerze (tor z korekcją); lub W sterowaniu (G41/G42) |
| Geometry | Direction (kierunek) | Zewnętrzne CW, otwory CCW; lub Odwrotnie: zewnętrzne CCW, otwory CW |
| Geometry | Open run side (strona otwartego ciągu) | Na linii środkowej |
| Geometry | Send arcs as lines (wysyłaj łuki jako odcinki) | wył. (tolerancja odcinków 0.01 po włączeniu) |
| Heights (wysokości) | Clearance (wysokość bezpieczna, wiązka wyłączona) / Top of sheet (góra arkusza) / Bottom of sheet (dół arkusza) | z zamocowania |
| Passes (przejścia) | Hold with tabs (przytrzymanie mostkami) | wyłączona |
| Lead in (dobieg) / Lead out (wybieg) | Lead shape (kształt dobiegu i wybiegu) | Łuk |
| Lead in (dobieg) / Lead out (wybieg) | Lead-in length (długość dobiegu) / Lead-out length (długość wybiegu) | 2 / 1 |
| Feeds (posuwy) | Cut feed (posuw cięcia) | 600 |
| Feeds (posuwy) | Power (moc) | 50 % |
| Feeds (posuwy) | Pierce time (czas przebijania) | 0.5 |

**Szczelina cięcia.** Tor to środek wiązki: każdy ruch tnący przebiega w odległości połowy szczeliny cięcia od części, po stronie odpadu. Wykonywane jest jedno przejście na wylot, na wysokości góry arkusza; nie ma kroków głębokości.

**Mostki.** **Hold with tabs** pozostawia nieprzecięte przerwy o wielkości **Tab width**, które utrzymują część w arkuszu. **Automatic tabs** rozmieszcza równomiernie wokół każdego zarysu zewnętrznego zadaną liczbę mostków albo po jednym mostku co zadany rozstaw, z dala od ostrych naroży. Przy zadanym rozstawie żadne przejście między dwoma mostkami nie jest dłuższe niż rozstaw: jeśli mostek musi zostać odsunięty od naroża, CamCraft dodaje jeszcze jeden mostek. Pozycja mostka przytrzymuje zarys najbliższy jej X, Y. Nadpisanie ustawień zarysu nadaje zarysowi najbliższemu jego punktowi własne automatyczne mostki albo żadnych. **Suppress an automatic tab** (karta Passes) pomija automatyczny mostek najbliższy podanemu punktowi, w odległości nie większej niż szerokość mostka plus promień szczeliny cięcia; pozostałe mostki zachowują swoje miejsca. Punkt, który nie wskazuje żadnego automatycznego mostka, albo dwa punkty wskazujące ten sam mostek są odrzucane z podaniem nazwy. W MCP `edit_operation` ustawia tę listę za pomocą `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (karta Passes) przesuwa pierwszy automatyczny mostek każdego zarysu o tę odległość wzdłuż przejścia od środka jego najdłuższej krawędzi; pozostałe mostki przesuwają się za nim, ich liczba się nie zmienia, a przesunięcie zawija się wokół zarysu. 0 (wartość domyślna) rozmieszcza mostki tam, gdzie były zawsze. W MCP `edit_operation` ustawia to za pomocą `{"tabs": {"start_offset": 10}}`.

**Pętle narożne i overcut.** Tak jak w [Plasma Profile](@/guide/operations/operations-plasma.md), naroże zewnętrzne, w którym przejście skręca o podany kąt lub większy, może otrzymać w odpadzie pętlę trójkątną lub łukową, a **overcut** prowadzi cięcie każdego zamkniętego zarysu dalej, poza jego początek. Ustawia się je przez MCP (`corner_loops` i `overcut`), są odrzucane przy korekcji **In control** i są oceniane względem części oraz części sąsiednich z uwzględnieniem szczeliny cięcia. Pętla, na którą nie ma miejsca, jest skracana albo odrzucana z podaniem nazwy.

**Moc.** Moc to procent maksymalnej mocy źródła: więcej niż 0 i najwyżej 100. Strona wskazuje moc spoza tego zakresu, a polecenie ją odrzuca.

**Posuwy.** Podaj moc i posuw dla materiału i grubości arkusza na podstawie danych cięcia źródła. Wartości domyślne to tylko punkt wyjścia.

**Częste odmowy:** "laser profile: no contour to cut" (profil laserowy: brak zarysu do wycięcia); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (profil laserowy: moc musi być większa niż zero i nie większa niż sto procent maksymalnej mocy źródła); "laser profile: the kerf width must be a positive number (it is ...)" (profil laserowy: szerokość szczeliny cięcia musi być liczbą dodatnią); "laser profile: the sheet's bottom (...) stands above its top (...)" (profil laserowy: dół arkusza leży powyżej jego góry).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
