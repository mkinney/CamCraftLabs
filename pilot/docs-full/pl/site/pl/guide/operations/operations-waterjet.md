+++
title = "Cięcie strumieniem wody"
description = "Operacja Waterjet Profile: szczelina cięcia, kierunek przejścia, najazdy i wyjazdy, mostki, wymagana maszyna waterjet i postprocesor oraz odmowy, z którymi najprawdopodobniej się spotkasz."
weight = 7
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona opisuje **Profil strumieniem wody**, jedyny rodzaj operacji w grupie **Waterjet** na wstążce [operacji](@/guide/operations/_index.md). Same karty oraz to, co wybiera kliknięcie, opisuje tamta strona; ogólne znaczenie odmowy wyjaśnia [Jak czytać odmowę](@/guide/reference/refusals.md).

Długości podano w mm (w dokumencie calowym w calach), posuwy w mm/min (in/min), czasy w sekundach.

Kolor niebieski pokazuje ruch w operacji; przerywany pomarańczowy pokazuje dojście i powrót; szary pokazuje przedmiot obrabiany. Te schematy nie są wygenerowanymi torami NC i nie mają skali.

## Maszyna, narzędzie i postprocesor

**Maszyna waterjet.** Waterjet Profile wymaga zamocowania (setup), którego maszyną jest waterjet (zobacz [Maszyny](@/guide/check-and-post/machines.md)).

**Dysza.** Narzędziem jest **Waterjet nozzle**, a jej średnica to szerokość szczeliny cięcia. Inny rodzaj narzędzia powoduje odmowę ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (w profilu waterjet montuje się dyszę waterjet, a nie ... – jej średnica to szerokość szczeliny cięcia)).

**Postprocesor waterjet.** Uniwersalny postprocesor ISO do cięcia wodno-ściernego (`waterjet-iso.cps`) obsługuje wyłącznie maszyny waterjet. Otwiera i zamyka strumień dla każdego zarysu, a dla sterowania bez G2/G3 może wysyłać łuki jako odcinki proste. Gdy postprocesor bez funkcji obsługi strumienia trafi na sekcję waterjet, ostrzeżenia postprocesora wymieniają jego nazwę ("... does not define onJetOn / onJetOff - use a waterjet post" (nie definiuje onJetOn / onJetOff – użyj postprocesora waterjet)).

## Profil strumieniem wody

{{ <icon name="op-waterjet-profile" /> }} ![Widok z góry na ruch strumienia od punktu przebijania w odpadzie, po łukowym najeździe i wokół zewnętrznego profilu arkusza.](../../../operation-paths.svg#WaterjetProfile)

**Zastosowanie:** wycinanie części z płaskiego arkusza: jedno przejście na wylot dla każdego zarysu, z korekcją o szczelinę cięcia w stronę odpadu, z najazdami rozpoczynającymi się w odpadzie i z otworami wycinanymi przed konturem zewnętrznym, który uwalnia część.

**Wskazania:** zamknięte zarysy i otwarte odcinki do wycięcia, na karcie Geometry. Bez wskazań operacja wycina przelotową sylwetkę modelu.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Kerf width (szerokość szczeliny cięcia) | Dysza: średnica dyszy |
| Geometry | Compensation (korekcja) | W komputerze (tor z korekcją); lub W sterowaniu (G41/G42) |
| Geometry | Direction (kierunek) | Zewnętrzne CW, otwory CCW; lub Odwrotnie: zewnętrzne CCW, otwory CW |
| Geometry | Open run side (strona otwartego ciągu) | Na linii środkowej |
| Geometry | Send arcs as lines (wysyłaj łuki jako odcinki) | wył. (tolerancja odcinków 0.01 po włączeniu) |
| Heights (wysokości) | Clearance (wysokość bezpieczna, strumień wyłączony) / Top of sheet (góra arkusza) / Bottom of sheet (dół arkusza) | z zamocowania |
| Passes (przejścia) | Hold with tabs (przytrzymanie mostkami) | wyłączona |
| Lead in (dobieg) / Lead out (wybieg) | Lead shape (kształt dobiegu i wybiegu) | Łuk |
| Lead in (dobieg) / Lead out (wybieg) | Lead-in length (długość dobiegu) / Lead-out length (długość wybiegu) | 3 / 2 |
| Feeds (posuwy) | Cut feed (posuw cięcia) | 100 |
| Feeds (posuwy) | Pierce time (czas przebijania) / Abrasive delay (opóźnienie ścierniwa) | 1 / 0 |

**Szczelina cięcia.** Torem jest środek strumienia: każdy ruch tnący przebiega po stronie odpadu, w odległości połowy szerokości szczeliny od części. Na górze arkusza wykonywane jest jedno przejście na wylot; nie ma stopni głębokości.

**Mostki.** **Hold with tabs** pozostawia nieprzecięte przerwy o wielkości **Tab width**, które utrzymują część w arkuszu. **Automatic tabs** rozmieszcza równomiernie wokół każdego zarysu zewnętrznego zadaną liczbę mostków albo po jednym mostku co zadany rozstaw, z dala od ostrych naroży. Przy zadanym rozstawie żadne przejście między dwoma mostkami nie jest dłuższe niż rozstaw: jeśli mostek musi zostać odsunięty od naroża, CamCraft dodaje jeszcze jeden mostek. Pozycja mostka przytrzymuje zarys najbliższy jej X, Y. Nadpisanie ustawień zarysu nadaje zarysowi najbliższemu jego punktowi własne automatyczne mostki albo żadnych. **Suppress an automatic tab** (karta Passes) pomija automatyczny mostek najbliższy podanemu punktowi, w odległości nie większej niż szerokość mostka plus promień szczeliny cięcia; pozostałe mostki zachowują swoje miejsca. Punkt, który nie wskazuje żadnego automatycznego mostka, albo dwa punkty wskazujące ten sam mostek są odrzucane z podaniem nazwy. W MCP `edit_operation` ustawia tę listę za pomocą `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (karta Passes) przesuwa pierwszy automatyczny mostek każdego zarysu o tę odległość wzdłuż przejścia od środka jego najdłuższej krawędzi; pozostałe mostki przesuwają się za nim, ich liczba się nie zmienia, a przesunięcie zawija się wokół zarysu. 0 (wartość domyślna) rozmieszcza mostki tam, gdzie były zawsze. W MCP `edit_operation` ustawia to za pomocą `{"tabs": {"start_offset": 10}}`.

**Pętle narożne i overcut.** Tak jak w [Plasma Profile](@/guide/operations/operations-plasma.md), naroże zewnętrzne, w którym przejście skręca o podany kąt lub większy, może otrzymać w odpadzie pętlę trójkątną lub łukową, a **overcut** prowadzi cięcie każdego zamkniętego zarysu dalej, poza jego początek. Ustawia się je przez MCP (`corner_loops` i `overcut`), są odrzucane przy korekcji **In control** i są oceniane względem części oraz części sąsiednich z uwzględnieniem szczeliny cięcia. Pętla, na którą nie ma miejsca, jest skracana albo odrzucana z podaniem nazwy.

**Najazdy i wyjazdy.** Przebijanie odbywa się w odpadzie. Najazd lub wyjazd, na który brakuje miejsca obok części, jest skracany, a ciasny otwór jest przebijany w swoim środku.

**Posuwy.** Podaj parametry przejścia dla materiału i grubości arkusza według receptury dyszy. Domyślny posuw i czas przebijania to tylko bezpieczny punkt wyjścia.

**Częste odmowy:** "waterjet profile: no contour to cut" (profil waterjet: brak zarysu do wycięcia); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (profil waterjet: dół arkusza (...) leży powyżej jego góry (...)); "the kerf width must be a positive number (it is ...)" (szerokość szczeliny cięcia musi być liczbą dodatnią (wynosi ...)); "the cut feed must be a positive number (it is ...)" (posuw przejścia musi być liczbą dodatnią (wynosi ...)).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
