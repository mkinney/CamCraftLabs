+++
title = "Kontrole w obróbce wieloosiowej"
description = "Zasięg i zakres ruchu, tolerancja wychylenia, kolizja narzędzia i oprawki, przestrzeń obrotu przy indeksowaniu oraz to, co jest odrzucane lub wywołuje tylko ostrzeżenie."
weight = 5
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Wszystko, co kontrola oznaczy jako niebezpieczne, blokuje postprocesowanie. Poniższe kontrole są wykonywane dla obróbki wieloosiowej. Przy każdej podano, co obejmuje, a czego nie.

## Kontrola maszyny: zasięg i zakres ruchu dla każdej osi

Przed postprocesowaniem programu kontrola maszyny ocenia zapisane w pamięci podręcznej ruchy każdej operacji względem pliku zamontowanej maszyny, po jednym zdaniu na każdy problem. Dla ruchów z wychyleniem i ruchów osi obrotowych zgłasza:

- ruch wychyla narzędzie, ale maszyna nie deklaruje żadnej wychylnej osi obrotowej;
- ruch zadaje literę osi obrotowej, dla której maszyna nie deklaruje żadnej osi;
- zadany kąt jest poza zakresem ruchu tej osi obrotowej (wypisywany jest ten zakres);
- pojedyncza oś obrotowa wokół X nie może osiągnąć tej pozycji, co ocenia się na podstawie osi narzędzia;
- obrót C wrzeciona na maszynie bez osi C lub poza jej zakresem ruchu.

Maszyna, która nie podaje zakresu ruchu dla danej osi, nie jest pod tym względem sprawdzana ("the unstated-limit law", czyli zasada niepodanego limitu). Porównaj liczby w pliku maszyny z instrukcją maszyny. Jeśli liczba problemów przekroczy limit raportu, pozostałe są zliczane.

Odmowa z powodu zakresu ruchu na maszynie AC wskazuje pierwotny ruch z programu, dzięki czemu można go znaleźć w torze narzędzia.

## Tolerancja wychylenia

Reguły zasięgu traktują narzędzie jako pionowe, gdy jego wychylenie od +Z mieści się w 1e-9 radiana (`UPRIGHT_TILT_RAD`), więc ruch wychylony tylko przez szum zmiennoprzecinkowy (około 1e-10 stopnia, jaki może powstać w obróconym zamocowaniu) jest oceniany jako pionowy i nie wywołuje fałszywej kolizji oprawki. Rzeczywiste wychylenie większe od tej wartości jest obsługiwane ścieżką dla wychylonego narzędzia.

## Kolizja chwytu, oprawki i uchwytu obróbkowego

Wzdłuż ruchów z wychyleniem weryfikator sprawdza chwyt i oprawkę narzędzia względem nieobrobionego półfabrykatu i części, a pasma uchwytów obróbkowych względem narzędzia, w pozycji każdego ruchu. Uderzenie jest zgłaszane jako uderzenie chwytem (raz na ruch). Funkcja Shank avoid w operacjach 5-osiowych odsuwa pozycję od takiego uderzenia w obrębie stożka Max tilt, zanim zostanie ono zgłoszone.

Operacja Rotary Flow na obracającej się osi A nie dostaje już fałszywej odmowy "spindle housing strikes a fixture" (obudowa wrzeciona uderza w uchwyt obróbkowy), gdy radialna pozycja przecina równik linii osi A.

## Odtwarzanie przy osi obrotowej obracającej przedmiot

Na maszynie z osią obrotową obracającą przedmiot (na przykład osią A w stole) odtwarzanie symulacji rysuje rzeczywistą kinematykę. Część, półfabrykat i mocowanie przedmiotu obracają się wokół zadeklarowanej linii osi obrotowej. Narzędzie pozostaje pionowe. Wcześniejsze wersje rysowały narzędzie wychylane wokół jego własnego wierzchołka. To zmiana tylko w wyświetlaniu: żadna kontrola jej nie odczytuje. Śledzony półfabrykat, który odtwarzanie pokazuje zamiast zwykłego prostopadłościanu półfabrykatu, także obraca się razem z przedmiotem, więc prostopadłościan, część i śledzony półfabrykat po przejściach pozostają w jednym układzie, zamiast żeby półfabrykat stał w miejscu, podczas gdy część się obraca.

## Odtwarzanie na maszynie z wychylną głowicą

Na maszynie z wychylną głowicą, na której jedna oś obrotowa przenosi drugą, postprocesor zapisuje, a kontrola zakresu ruchu ocenia kąty w parach obrotowych wyznaczone przez łańcuch wychylenia. Powtórka symulacji korzysta z tego samego rozwiązania: pasmo osi obrotowych i czasy odcinków używają kątów w parach obrotowych, a odczyt na pasku odtwarzania podaje te kąty, a nie litery A i B ze strumienia. Maszyna bez łańcucha wychylenia działa bez zmian. Dotyczy to tylko wyświetlania i szacowania czasu; słowa w wygenerowanym programie się nie zmieniają.

<a id="index-swing"></a>

## Przestrzeń obrotu przy indeksowaniu

Zanim oś obrotowa obracająca przedmiot (oś A lub B w stole) wykona indeksowanie, postprocesor programuje powrót narzędzia na bezpieczną wysokość Z maszyny. Następnie bramka postprocesora sprawdza, czy wierzchołek narzędzia na tej wysokości omija z zapasem 5 mm promień, jaki wokół linii osi obrotowej zataczają półfabrykat, części i mocowanie przedmiotu obracające się razem z osią obrotową. Zbyt mały odstęp bezpieczeństwa powoduje odrzucenie postprocesowania z komunikatem, który wymienia przyczynę po nazwie.

- Wymaga podania w pliku maszyny wartości `nose_to_axis` dla osi obrotowej (odległości od czoła wrzeciona do linii środkowej przy bezpiecznej wysokości Z). Niepodana lub nieprawidłowa wartość powoduje odmowę, ponieważ bramka nie może wykazać, że przy obrocie zachowany jest wystarczający odstęp.
- Mierzy zataczany obszar od punktu obrotu zamocowania: punktu na linii osi obrotowej (dla dwóch osi obrotowych obracających przedmiot jest to punkt przecięcia ich linii). Zamocowanie podaje, gdzie względem tego punktu obrotu leży początek jego układu współrzędnych obrabianego przedmiotu: początek tego układu minus punkt obrotu, w mm wzdłuż osi dokumentu. `[0, 0, 0]` oznacza, że początek leży w punkcie obrotu.
  - **Na stronie zamocowania.** Kliknij wiersz **Machine** tego zamocowania. Pod wierszami linii środkowej osi obrotowej pozycja **WCS origin from the rotary pivot** pokazuje `not stated`, dopóki zamocowanie nie poda tej wartości. Zaznacz **This setup states its WCS origin from the rotary pivot**: wartość zaczyna się od X 0, Y 0, Z 0 (początek na punkcie obrotu), i strona to informuje. Wpisz w polach inne X, Y lub Z, w jednostce dokumentu. Każda zmiana to jeden krok cofania, a odznaczenie pola wyboru usuwa wartość. Pole odrzuca tekst, który nie jest skończoną liczbą, oraz wartość powyżej 100000 mm, i podaje przyczynę; wartość pozostaje taka, jaka była.
  - **Przez MCP.** `set_setup_wcs_from_pivot` przyjmuje `[x, y, z]`, a `null` usuwa wartość. Współrzędna, która nie jest skończona lub przekracza 100000 mm, oraz wywołanie, które niczego nie zmienia, są odrzucane. `get_rotary_stack` odczytuje tę wartość jako `stated_wcs_from_pivot`.

  Kontrola obszaru zataczanego przez obracający się przedmiot względem powierzchni montażowej i nieruchomych uchwytów obróbkowych (poniżej) używa tego samego punktu obrotu. Postprocesor odrzuca zamocowanie, które niczego nie podaje (`rotary pivot not stated`): odczyt względem początku układu współrzędnych obrabianego przedmiotu może być zbyt wysoki lub zbyt niski, gdy punkt zerowy przedmiotu leży na górze półfabrykatu lub na płycie.
- Ocenia poziomą linię osi obrotowej (A wokół X, B wokół Y). Pionowa (C) zachowuje wszystkie wysokości. Pochyła linia powoduje odmowę z komunikatem, który ją wymienia.
- Nie dotyczy osi obrotowej, która niesie głowicę (głowica uchylna).

Bramka kontrolna sprawdza też obszar zataczany przez obracający się przedmiot względem powierzchni montażowej osi obrotowej i nieruchomych uchwytów obróbkowych. Parametr maszyny `axis_to_table` podaje odległość od linii środkowej osi obrotowej do jej powierzchni montażowej. Kolizja powoduje odrzucenie przez postprocesor. Niepodana wysokość powierzchni montażowej albo nieruchome elementy stalowe, których kontrola promienia nie potrafi ocenić, dają nazwany wynik "not judged" (nie oceniono). Sprawdź te odstępy bezpieczeństwa samodzielnie; "not judged" nie oznacza, że jest bezpiecznie.

## Odrzucenie czy tylko ostrzeżenie

| Condition (warunek) | Result (wynik) |
|---|---|
| Wychylenie na maszynie bez uchylnej osi obrotowej | Odrzucone przez kontrolę maszyny i postprocesor |
| Kąt osi obrotowej poza zakresem przesuwu maszyny | Odrzucone |
| Wychylenie poza trybami indeksowanymi lub symultanicznymi obsługiwanymi przez wybrany postprocesor | Odrzucone przez postprocesor; zliczone ostrzeżenie blokuje postprocesor |
| Zbyt mały odstęp bezpieczeństwa przy obrocie indeksującym lub niepodane `nose_to_axis` | Odrzucone z komunikatem wymieniającym nazwę |
| Chwyt lub oprawka narzędziowa w części lub półfabrykacie | Ostrzeżenie, które blokuje postprocesor |
| Symulacja półfabrykatu dla programu z wychylonymi pozycjami | "Not judged" (nie oceniono), z podaniem nazwy: silnik kolumnowy nie potrafi ocenić wychylonego narzędzia, więc nie deklaruje się pozytywnego wyniku |
| Obszar zataczany przez obracający się przedmiot względem podanej powierzchni montażowej lub względem nieruchomego uchwytu obróbkowego, który bramka kontrolna potrafi ocenić | Kolizja powoduje odrzucenie przez postprocesor; nieznana geometria daje "not judged" (nie oceniono) |
| Podana bryła wrzeciona względem geometrii uchwytu obróbkowego | Wykryta kolizja blokuje postprocesor |
| Wrzeciono lub cała bryła maszyny względem części i półfabrykatu | Niesprawdzane przez kontrolę wrzeciona względem uchwytu obróbkowego |

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
