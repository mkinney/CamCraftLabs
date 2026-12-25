+++
title = "Zamocowania"
description = "Półfabrykat, przesunięcia punktu zerowego, maszyny, postprocesory i uchwyty obróbkowe dla każdego zamocowania."
weight = 1
aliases = ["guide/setups/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Zamocowanie obejmuje półfabrykat, przesunięcie punktu zerowego, maszynę, postprocesor, uchwyty obróbkowe i narzędzia dla jednego mocowania przedmiotu. **Create first setup** (Setup > Setups) przekształca półfabrykat i przesunięcie punktu zerowego dokumentu w jawne zamocowanie. **New setup** dodaje kolejne. Puste zamocowanie bez odziedziczonej maszyny używa maszyny ustawionej w Machines Library przez **Set as default**. Operacje zakończone błędem i operacje wyłączone też się liczą. **Issues** wyjaśnia pominięte lub odrzucone ustawienia domyślne, dopóki zamocowanie znajduje się w otwartym projekcie i nie ma maszyny.

## Zamocowanie w przeglądarce

Każde zamocowanie pojawia się w przeglądarce. Kliknij własny wiersz zamocowania {{ <icon name="tree-setup" /> }}, aby otworzyć jego stronę **Settings**: informuje ona, czy jest to aktywne zamocowanie, skąd pochodzi jego półfabrykat, jak wyrównana jest część i jaką etykietę układu współrzędnych obrabianego przedmiotu zapisuje postprocesor. Poniżej znajdują się wiersze zamocowania:

- {{ <icon name="tree-wcs" /> }} **WCS:** przesunięcie punktu zerowego zamocowania.
- {{ <icon name="tree-stock" /> }} **Stock:** półfabrykat zamocowania.
- {{ <icon name="tree-op-group" /> }} **Operations:** operacje zamocowania.
- {{ <icon name="tree-machine" /> }} **Machine:** maszyna zamocowania. Zamocowanie może korzystać z maszyny dokumentu i podążać za jej zmianami albo mieć własną maszynę. **Load machine (.mch)** wczytuje plik maszyny. W przeglądarce wczytany plik maszyny lub postprocesora pozostaje dostępny do końca sesji i jest oznaczony na listach jako **(this session)**. Wczytanie pliku, którego nazwa maszyny jest już zajęta, a treść inna, zostaje odrzucone i oryginał pozostaje dostępny. Pojedynczy plik maszyny lub postprocesora większy niż 32 MiB zostaje odrzucony, zanim przeglądarka go odczyta. Na maszynie, która obraca przedmiot w osi obrotowej, ta strona podaje też położenie początku układu współrzędnych obrabianego przedmiotu dla zamocowania względem punktu obrotu osi obrotowej, którego potrzebuje postprocesor: zobacz [Index swing](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** postprocesor, którym zapisuje zamocowanie: wbudowany postprocesor albo **Load post (.cps)** dla własnego skryptu.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** imadła, dociski i inne elementy mocujące przedmiot, zaimportowane lub wstawione z biblioteki uchwytów obróbkowych. Zobacz [Mocowanie przedmiotu i uchwyty obróbkowe](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** narzędzia używane przez operacje tego zamocowania, w kolejności wymiany.

![Przegląd zamocowania w CamCraft: drzewo przeglądarki, część, kontur półfabrykatu, przesunięcie punktu zerowego i wygenerowane ścieżki narzędzia 2D](../../../images/guide/setup-overview.png)

## Grupy w przeglądarce

Modele można porządkować w przeglądarce w trwałe **grupy modeli**. Grupa ma stały klucz (`ModelGroup1`, `ModelGroup2`, ...), który nigdy się nie zmienia, oraz wyświetlaną etykietę, której nazwę można zmienić. Model należy najwyżej do jednej grupy, a grupa nie zawiera geometrii: nigdy nie jest źródłem operacji i nie zmienia półfabrykatu, symulacji ani danych wyjściowych postprocesora.

Kliknij model prawym przyciskiem myszy i w menu **Group** wybierz **Add to group…** (zawiera polecenie **New model group…** i istniejące grupy), **Move to group…** lub **Remove from group**. Kliknij wiersz grupy prawym przyciskiem myszy, aby użyć poleceń **Rename**, **Add models…**, **Hide group** lub **Show group** oraz **Delete group (keep models)**. Wiersz grupy otwiera stronę Model Group; zaznacza on grupę, a nie jej elementy. Przełącznik rozwijania w wierszu pokazuje lub ukrywa elementy grupy. **Hide group** ukrywa elementy grupy w widoku niezależnie od ikony oka każdego modelu, więc model ukryty wcześniej pozostaje ukryty po ponownym pokazaniu grupy. Usunięcie grupy zachowuje jej modele, a cofnięcie usunięcia modelu przywraca go na jego miejsce w grupie.

Grupy są zapisywane w pliku projektu, a plik bez grup pozostaje bez zmian. Narzędzia MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` i `remove_model_from_group` robią to samo co przeglądarka, każde jako jeden krok cofania. Przekształcenia grup, kopie, szyki i grupy zagnieżdżone nie wchodzą w skład tego wydania.

<a id="place-a-dxf-profile"></a>

## Umieszczanie profilu DXF

Rysunek DXF to profil na półfabrykacie jednego zamocowania, a nie model bryłowy. Najpierw utwórz półfabrykat. Na stronie **Stock** otwórz **DXF profiles** i wybierz **Add DXF profile…**. W aplikacji desktopowej możesz też upuścić jeden plik `.dxf` na okno, aby zaimportować go na półfabrykat aktywnego zamocowania. Upuszczenie pliku bez półfabrykatu zostaje odrzucone: "make a stock first (Setup > Stock)" (najpierw utwórz półfabrykat). Upuszczanie plików w przeglądarce jest odrzucane; do tego sposobu pracy użyj aplikacji desktopowej.

Polecenia automatyzacji `import_dxf` (MCP) i `cam.importDxf(path, { setup, units, join_tol, name })` (skrypt) umieszczają go na górze półfabrykatu w początku półfabrykatu. Dla półfabrykatu prostopadłościennego i walcowego początek ten znajduje się w środku XY. Przesunięty lub przeskalowany półfabrykat przenosi swój profil ze sobą.

Każdy wiersz profilu zawiera **Profile X**, **Profile Y** i **Profile angle (deg)**. Wybierz **Place profile**, aby zastosować położenie, **Hide profile** lub **Show profile**, aby zmienić widoczność, albo **Delete profile**, aby usunąć profil. Na przykład X 10 mm, Y 5 mm i kąt 90 umieszczają rysunek 10 mm w poprzek i 5 mm wzdłuż powierzchni półfabrykatu, obrócony o ćwierć obrotu. Odpowiednikiem w automatyzacji jest `move_dxf_profile`. Profil pozostaje na tej powierzchni; nie ma niezależnego ruchu w Z. Import, umieszczenie i usunięcie można cofnąć; ukrycie to tylko stan widoku.

Rysunek bez jednostek czeka na etapie **DXF units**, który pokazuje jego szerokość i wysokość w obu interpretacjach. Wybierz **Millimeters** lub **Inches** zgodnie z jednostkami, w jakich rysunek miał być wykonany. **Cancel** niczego nie umieszcza; CamCraft nigdy nie zgaduje jednostek. Automatyzacja odmawia importu, dopóki jednostki nie zostaną podane. Przeczytaj podsumowanie importu, aby sprawdzić pominięte elementy DXF.

Dwie wady rysunku nie powodują już utraty całego konturu. Powtórzony wierzchołek polilinii (odcinek o zerowej długości) jest pomijany i liczony w podsumowaniu importu jako "zero-length polyline segment" (odcinek polilinii o zerowej długości), a wcześniej powodował odrzucenie rysunku. Linia lub łuk, których końce leżą w granicach tolerancji łączenia, są odrzucane pojedynczo, a komunikat wymienia je z nazwy; ich sąsiedzi łączą się tylko tam, gdzie ich własne końce mieszczą się w tolerancji, więc pozostała część zamkniętego konturu zachowuje pętlę, a większa przerwa pozostaje otwarta.

**Edycja łańcuchów profilu.** Każdy wiersz profilu DXF lub SVG na stronie Stock ma dwie akcje, będące tymi samymi poleceniami z możliwością cofnięcia co narzędzia MCP. Zaznacz łańcuchy, wpisz warstwę docelową i wybierz **Move chains to layer**: nowa nazwa warstwy tworzy warstwę. **Split into parts** dzieli profil na osobne profile, po jednym dla każdej części. Odmowa ("DXF profile chains not moved: ..." lub "DXF profile not split: ...") pojawia się na stronie i niczego nie zmienia: na przykład przy pustej nazwie warstwy, braku zaznaczonego łańcucha lub profilu złożonym z jednej części.

Import DXF rozwija bloki. Każdy INSERT umieszcza linie, łuki, okręgi, splajny i elipsy swojego bloku. Przy umieszczaniu blok można przesunąć, obrócić, przeskalować i odbić lustrzanie, a także powtórzyć w wierszach i kolumnach. Bloki zagnieżdżone są odczytywane do 8 poziomów. Geometria o nierównych skalach, a także splajny i elipsy w każdym umieszczonym rozmiarze, są zamieniane na styczne łuki z dokładnością do 1 µm. Blok zawierający samego siebie, brakujący blok i zbyt wiele kopii są odrzucane, a komunikat wymienia je z nazwy. Uszkodzony plik, który ukrywa MPOLYGON lub rekord powierzchni 3D w sekcji bez geometrii, zostaje odrzucony, a nie odczytany bez tego rekordu.

**Obsługiwane operacje:** 2D Contour, 2D Chamfer, Trace i Engrave mogą generować z całego profilu albo z wybranych łańcuchów lub warstw. Chamfer wymaga zamkniętych łańcuchów. 2D Pocket, 2D Adaptive i 2D Offset wymagają wskazanych zamkniętych łańcuchów lub warstw i nie przyjmują całego profilu jako źródła. Slot i Trochoidal slot wymagają jednego wskazanego łańcucha; Wire Contour wymaga jednego wskazanego zamkniętego łańcucha. Każdy rodzaj zachowuje własne kontrole narzędzia, półfabrykatu i geometrii. Pozostałe rodzaje odmawiają generowania z profilu, a komunikat wymienia je z nazwy. Pozostałe ograniczenia frezowania opisano na stronie [Profile DXF](@/guide/operations/operations-2d.md#dxf-profiles). Operacja 3D wymaga modelu bryłowego. Wysokości odniesione do góry i dołu modelu nie mają wartości dla profilu; użyj odniesień do półfabrykatu lub stałych.

**Zmiana formatu pliku łamiąca zgodność:** profile wymagają formatu projektu w wersji 71 lub nowszej. Kompilacja, która odczytuje tylko wersję 70 lub starsze, odrzuca nowszy plik, zamiast otwierać zamocowanie bez jego profili. Zachowaj starszą kopię na wypadek, gdyby trzeba było wrócić do starszej kompilacji.

## Wpisany tekst jako kształty konturowe

Tekst konturowy tworzy zamknięte kształty liter w czcionce **TrueType**. Różni się od jednokreskowych linii używanych do grawerowania tekstu. Wewnętrzna pętla litery, taka jak otwór w O, pozostaje otworem. Kształty są zapisywane w projekcie jako profil na górze półfabrykatu zamocowania; do ponownego otwarcia tego profilu czcionka nie jest potrzebna.

Nie ma jeszcze w aplikacji desktopowej okna dialogowego czcionki konturowej ani selektora czcionek. Najpierw utwórz półfabrykat, a następnie użyj [agenta MCP](@/guide/automate/mcp.md) połączonego z aplikacją, aby wywołać `insert_outline_text`. Na przykład poniższe argumenty narzędzia umieszczają lewy koniec linii bazowej 10 mm w poprzek i 5 mm wzdłuż górnej powierzchni półfabrykatu, licząc od jego początku. Zastąp ścieżkę czcionki plikiem znajdującym się na komputerze, na którym działa CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` to wysokość wielkich liter czcionki w mm, od 0.5 do 1000. `angle` obraca linię bazową w stopniach przeciwnie do ruchu wskazówek zegara, patrząc z góry. `letter_spacing` dodaje odstęp w mm między literami. Użyj pliku `.ttf` lub pliku `.otf` z konturami TrueType. Kontury CFF, kolekcje czcionek, brakujące znaki, przecinające się lub stykające się kontury oraz pusty tekst są odrzucane, a komunikat wskazuje je z nazwy. Zamocowanie musi mieć półfabrykat.

Wynik pojawia się wraz z innymi **DXF profiles** na stronie półfabrykatu (Stock). Użyj **Profile X**, **Profile Y**, **Profile angle (deg)** i **Place profile**, aby go przesunąć w sposób opisany powyżej. Wstawienie to jeden krok cofania. Zapisanie projektu zachowuje zamknięte kształty. Obsługiwane operacje na profilach i ich ograniczenia opisane powyżej dotyczą także tekstu konturowego, w tym reguła nakładania się próbkowanych obszarów dla 2D Chamfer. Na przykład 2D Contour może prowadzić po konturze litery, a 2D Chamfer może sfazować jej zamknięte obrzeże; żadna z tych operacji nie traktuje konturu jako części bryłowej ani nie daje zgody na skrawanie części, która ma zostać zachowana. 2D Pocket, Adaptive lub Offset usuwa materiał z wybranych zamkniętych łańcuchów liter. Wewnętrzna pętla litery (na przykład w "O") jest wyspą tylko wtedy, gdy również została wybrana.

## Wpisywany tekst do grawerowania

Wpisz tekst na stronie operacji Engrave: patrz [Engrave: wpisywany tekst](../../operations/operations-2d/#typed-text). Na stronie **Stock**, w grupie profili, **Add text…** otwiera ten sam formularz. **Insert text** tworzy profil, którego wstawienie można cofnąć; wybierz go jako **Source** operacji Engrave. Ten element interfejsu jest wyłączony, dopóki zamocowanie nie ma półfabrykatu, a odrzucony tekst pozostaje w formularzu, aby można go było poprawić. Otwarcie lub rozpoczęcie innego projektu czyści wersję roboczą tekstu.

## Połączone modele

Import modelu z pliku w aplikacji desktopowej zapisuje łącze do tego pliku źródłowego. Gdy ten plik się zmieni, CamCraft importuje go ponownie zwykłym poleceniem importu. Zachowuje to tożsamość modelu i sprawia, że zależne od niego tory narzędzia stają się nieaktualne. Po zmianie źródła wygeneruj ponownie i zweryfikuj zadanie. Domyślnie nic nie jest automatycznie generowane ani przetwarzane przez postprocesor. Import to jeden krok cofania. Cofnięcie zachowuje stary model, dopóki plik nie zmieni się ponownie. Brakujący lub nieczytelny plik nie powoduje utraty modelu, a problem jest zgłaszany w wierszu stanu.

Aby tory narzędzia aktualizowały się bez klikania, włącz **Regenerate toolpaths when a linked model changes** na stronie **Tools and import** w **Settings**. Domyślnie ta opcja jest wyłączona. Gdy jest włączona, CamCraft czeka, aż plik nie będzie się zmieniał przez około sekundę, importuje go ponownie, a następnie ponownie generuje operacje, które w wyniku tej zmiany otrzymały stan Stale, tak jak robi to **Regenerate all stale**. Operacja, która miała stan Stale już przed zmianą, pozostaje do obsłużenia przez Ciebie. Operacja, której nie można ponownie wygenerować, zachowuje stary tor narzędzia, pozostaje w stanie Stale i jest wymieniona z nazwy w wierszu stanu. Nic nie jest przetwarzane przez postprocesor ani zapisywane. Ponowne generowanie to osobny krok cofania, następujący po imporcie. Jeśli plik zmieni się w trakcie ponownego generowania, CamCraft pozwala mu się zakończyć, a następnie importuje plik i generuje ponownie.

Model z pliku SolidCraft `.sc` zachowuje po takim ponownym imporcie swoje wybrane elementy tam, gdzie to możliwe. Wybór ściany lub płata podąża za ścianą o tej samej nazwie w SolidCraft, a wybór łańcucha krawędzi podąża za łańcuchem biegnącym między ścianami o tych samych nazwach po każdej stronie. Wybór jest przenoszony tylko wtedy, gdy nazwy nie pozostawiają wątpliwości. Wybór, którego nie można przenieść, pozostaje bez zmian, raport ponownego importu wymienia go z nazwy (krawędź na przykład jako `edge 'F2:bottom | F2:side:a'`), operacja jest oznaczona jako wymagająca przeglądu, a generowanie nadal odrzuca utracony wybór, podając jego nazwę.

**Save As** do innego folderu sprawia, że każde łącze względne nadal wskazuje ten sam plik co wcześniej. Przed zapisem CamCraft zapisuje od nowa każde łącze względne względem nowego folderu (`parts/x.stl` zapisane z `old/` do `new/` staje się `../old/parts/x.stl`), jako jeden krok cofania, który trafia do historii tylko wtedy, gdy zapis się powiedzie. Nieudany zapis przywraca łącza. Łącza absolutne się nie zmieniają, a zapis do tego samego folderu nie zmienia żadnych łączy, podobnie jak pierwszy zapis projektu, który nigdy nie był zapisany. Łącze, którego nie można zapisać jako względnego (plik na innym dysku lub folder, którego nie można odczytać), staje się ścieżką absolutną. Okno, skrypt `cam.save` i polecenie MCP `save_project` robią to wszystkie, a wiersz stanu informuje, ile łączy zapisano od nowa.

Aby zatrzymać aktualizacje, kliknij model prawym przyciskiem myszy w przeglądarce i wybierz **Unlink from**, po czym następuje nazwa pliku. Cofnięcie przywraca łącze. Polecenie MCP `set_model_link` może połączyć model z inną ścieżką lub usunąć łącze. Przeniesiony plik źródłowy wymaga nowego łącza; w oknie nie ma jeszcze elementu interfejsu Link to file. Patrz [otwieranie pliku z wiersza poleceń](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Przesunięcie punktu zerowego

Każde zamocowanie ma jeden własny układ współrzędnych obrabianego przedmiotu {{ <icon name="tree-wcs" /> }}. G54 do G59 to tylko etykieta, którą postprocesor dla niego zapisuje. Wysokości mierzone od przesunięcia punktu zerowego odczytują przesunięcie punktu zerowego danego zamocowania.

Na stronie układu współrzędnych obrabianego przedmiotu (WCS) **Pick markers in viewport** przyjmuje znaczniki prostopadłościanu, narożniki części i środki okrągłych krawędzi. Gdy punkty się nakładają, pierwszeństwo ma znacznik prostopadłościanu. Kliknięcie narożnika części umieszcza tam początek; okrągła krawędź wyznacza swój środek.

W zamocowaniu frezarskim (frezowanie) strona układu współrzędnych obrabianego przedmiotu (WCS) wyłącza **Tilt about X (roll)**, **Tilt about Y (pitch)** oraz przyciski **Turn X+**, **Turn X-**, **Turn Y+** i **Turn Y-**, ponieważ przy frezowaniu narzędzie skrawa wzdłuż osi Z maszyny, a generowanie odrzuca przesunięcie punktu zerowego wychylone od Z. Wskazówka odsyła do **Part alignment** na stronie zamocowania (Setup), które zamiast tego obraca część. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** i **Level** pozostają aktywne. **Set origin** w stopce strony, obok **Close**, stosuje wpisany początek. Na tokarce pola wychylenia i wszystkie sześć przycisków obrotu pozostają aktywne. Jeśli istniejące przesunięcie punktu zerowego dla frezowania jest już wychylone, strona ostrzega, że generowanie je odrzuci: kliknij **Level**, a następnie obróć część za pomocą Part alignment.

Elementy wyrównywania zamocowania mogą wyrównać część na podstawie ścian, osi, trzech punktów lub ściany walcowej. W przypadku walca wybierz **Pick wall**, zaznacz jego zakrzywioną ścianę, wybierz oś docelową oraz opcjonalny kąt lub odwrócenie, a następnie wybierz **Apply cylinder**. **Place origin** może użyć prostopadłościanu półfabrykatu, prostopadłościanu modelu lub wybranego wierzchołka, zachowując obrót układu współrzędnych obrabianego przedmiotu (WCS). Te zmiany można cofnąć. MCP udostępnia te same polecenia dotyczące walca i początku.

Gdy oś przesunięcia punktu zerowego jest odwrócona, strona układu współrzędnych obrabianego przedmiotu (WCS) pokazuje odmowę postprocesora dla tego odwrócenia, jeśli postprocesor je odrzuca. Strona informuje, że program jest odbity lustrzanie, tylko wtedy, gdy postprocesor pozwala na to odwrócenie. Gdy żadna oś nie jest odwrócona, strona nie pokazuje uwagi o odwróceniu.

Face, Contour, Pocket i 2D Adaptive mogą generować wybrane elementy geometrii w wyrównanym zamocowaniu frezarskim (frezowanie). **3D Pocket**, **3D Adaptive** i **3D Finish** również tam działają, w tym z opcjami obszaru i wybranymi granicami w układzie zamocowania. Dodatkowe opcje obszaru w operacjach 2D, wychylenie połączone z wyborami oraz niezweryfikowane rodzaje operacji nadal otrzymują odmowę, która wskazuje je z nazwy. Zachowaj każdy wybór w zamocowaniu, dla którego był przeznaczony; zmiana wyrównania sprawia, że tory, których dotyczy, stają się nieaktualne.

<a id="carrying-stock-to-the-next-setup"></a>

## Przenoszenie półfabrykatu do następnego zamocowania

**New setup** z zaznaczoną opcją **Carry stock and WCS over** rozpoczyna nowe zamocowanie od kopii półfabrykatu i położenia przesunięcia punktu zerowego z aktywnego zamocowania; ustaw kopię na nowo, aby opisać, jak część jest ponownie mocowana.

Kopia jest tworzona jeden raz. Jeśli półfabrykat pierwszego zamocowania zostanie później powiększony, a nowe zamocowanie nadal używa własnej, niezmienionej kopii, postprocesowanie zostaje wstrzymane: komunikat wymienia oba zamocowania oraz podaje, jak daleko większy półfabrykat wystaje poza kopię. Ustaw ponownie półfabrykat nowego zamocowania albo pozwól mu przejąć to, co pozostawia poprzedzające je zamocowanie. Kopia kopii jest porównywana z pierwszym półfabrykatem, od którego pochodzi. Półfabrykat ustawiony samodzielnie nie jest porównywany.

Na stronie ustawień (Settings) dowolnego zamocowania po pierwszym źródłem półfabrykatu może być zamiast tego to, co pozostawia poprzedzające je zamocowanie. Weryfikacja, obróbka resztek i kontrole uchwytów obróbkowych tego zamocowania widzą wtedy materiał pozostawiony przez wcześniejsze zamocowanie, a nie surowy półfabrykat. CamCraft odrzuca ten wybór, wskazując go z nazwy, gdy nie może zweryfikować przeniesienia, na przykład między zamocowaniami na różnych maszynach.

Zamocowanie boczne może przenieść wcześniejszy półfabrykat przez dowolny obrót wokół X, Y lub Z, nie tylko przez ćwierć obrotu (90 stopni): przenoszone są również wychylenie 30 stopni na stole kołyskowym i obrót skośny. Nadal odrzucane, z komunikatem wymieniającym przyczynę z nazwy, są: przeniesienie między zamocowaniami na różnych maszynach, obrót dający lustrzane odbicie części, przeniesienie na maszynie, która nie jest frezarką, oraz wychylony obrót półfabrykatu przechowywanego przez silnik pola (field engine). Przy przeniesieniu bocznym symulacja kolumnowa zachowuje zachowawczą obwiednię: może zatrzymać nadmiarowy materiał, ale nigdy nie usuwa materiału tylko dlatego, że zamocowanie zostało obrócone. Przeczytaj uwagę o przeniesieniu w raporcie weryfikacji.

Gdy historia przejść jest zbyt duża, aby odczytać ją dokładnie (liczba kolumn razy liczba przejść przekracza dziesięć milionów), na przykład po obróbce zgrubnej całego modelu, zamocowanie boczne jest przenoszone jako obwiednia kolumnowa, a nie odrzucane. Obwiednia nigdy nie jest mniejsza od bryły, a na obróconej powierzchni jest większa najwyżej o jedną komórkę, przy czym przejścia po obrocie są zapisywane w kolumnach. Następne zamocowanie nie jest już oceniane względem surowego bloku, więc jego kontrole oprawki i chwytu nie oznaczają nieobrobionego półfabrykatu jako części. Każda inna odmowa dokładnego odczytu, na przykład z powodu geometrii o wartościach nieskończonych, nadal skutkuje odmową z podaniem nazwy.

Półfabrykat prostopadłościenny, który zachowuje historię przejść, zachowuje przy bocznym obrocie, o ćwierć obrotu lub inny, także obrobione ścianki i gniazda, a nie tylko wysokości kolumn. Przeniesienie zachowuje geometrię zakreśloną przez narzędzie i odczytuje oddzielne przedziały materiału wzdłuż nowych kolumn, a późniejsze przejścia, przycięcia półfabrykatu i kolejne obroty je zachowują. Kontrole uchwytów obróbkowych korzystają z tych przedziałów, więc uchwyt obróbkowy może dotykać wykończonej ścianki lub znajdować się w gnieździe bez fałszywej kolizji. Późniejsze przejście przez część nadal jest wykrywane.

Werdykt zachowuje wcięcie wykonane przed obrotem, nawet jeśli ta obwiednia ukrywa je w nowym widoku. Przed zachowaniem wcięć uwzględnia zadeklarowane fazowania, usuwanie zadziorów i znakowania z opuszczanego zamocowania, także wtedy, gdy następne zamocowanie zaczyna się od nowego bloku. Przejście głębsze niż zadeklarowane wykończenie pozostaje wcięciem; późniejsze zamocowanie nie może go usunąć.

## Tylko surowy półfabrykat

Półfabrykat utworzony z modelu może być odlewem lub półwyrobem, który już w stanie wyjściowym miejscami leży poniżej części. Zaznacz **The source model is raw stock only (not judged as the part)** na stronie Stock, gdy model źródłowy jest tym półwyrobem, a gotowa część ma własny model. Kontrola wcięć postprocesora nie ocenia wtedy modelu źródłowego jako części. Operacja, która obrabia model źródłowy, ponownie go ocenia. CamCraft informuje, podając nazwę, gdy oznaczenie nie pasuje już do swojego modelu.

Przy włączonym oznaczeniu półfabrykat, który już na wysokościach wejściowych leży poniżej części, nadal wstrzymuje postprocesor jako wcięcie. Aby zaakceptować ten półfabrykat na czas sesji, potwierdź odziedziczone niedobory: postprocesor porównuje wtedy otrzymany półfabrykat z półfabrykatem, który pozostawia program, na tej samej siatce symulacji i podaje w uwadze liczbę komórek pozostających na wysokościach wejściowych, największą głębokość i jej położenie. Nowy lub głębszy niedobór nadal wstrzymuje postprocesor. Potwierdzenie jest dostępne przez MCP: `set_raw_stock_only` z `report_inherited_deficits`. Obowiązuje tylko na czas sesji; otwarcie projektu usuwa je i zachowuje oznaczenie.

Potwierdzenie ma wąski zakres. Zgłasza niezmienione niedobory tylko dla jednego zamocowania w pozycji pionowej na kolumnowym silniku półfabrykatu. Nie usuwa ich w następujących przypadkach:

- analiza stanu półfabrykatu obejmuje więcej niż jedno zamocowanie;
- zaplanowana operacja używa frezu do podcięć;
- program używa palnika: palnik usuwa materiał, którego kolumnowy półfabrykat nigdy nie widzi;
- sonda impulsowa pracuje w innym zamocowaniu.

Program cięcia drutowego nigdy nie odczytuje tej uwagi. Symulacja półfabrykatu w każdym przypadku odrzuca przejście drutem i wymienia reguły dla drutu, ponieważ to te reguły je weryfikują.

Program zawierający wyłącznie sondy impulsowe lub palniki nie wykonuje żadnego przejścia, więc jego operacje nie oceniają żadnego półfabrykatu. Ten program ocenia analiza stanu półfabrykatu, a postprocesor odrzuca go, podając nazwę, gdy analiza nie może przenieść jego półfabrykatu między zamocowaniami.

Poza tym zakresem nadal obowiązuje pełna kontrola wcięć.

## Zamocowanie z przewodnikiem: nowe zamocowanie

Na stronie **Setups** (**Setup > Setups**) kliknij **Guided setup…**, aby otworzyć okno **Zamocowanie z przewodnikiem: nowe zamocowanie**. Prowadzi ono przez cztery kroki (lub dwa, gdy opcja **Set stock and WCS now** jest wyłączona) oraz tworzy i aktywuje nowe zamocowanie w jednym kroku cofania:

1. **Machine**: wybierz **Machine** i **Post processor** dla tego zamocowania bez zmiany maszyny dokumentu ani żadnego innego zamocowania. Lista **Post processor** zawiera postprocesory obsługujące wybraną maszynę i zaczyna się od własnego postprocesora z pliku maszyny (gdy jest to wbudowany postprocesor, który obsługuje maszynę i różni się od postprocesora dokumentu). Wyłącz **Set stock and WCS now** (domyślnie włączone), aby pominąć strony Stock (półfabrykat) i Work origin: zamocowanie używa wtedy wartości domyślnych, a wpisany wcześniej blok lub początek układu nie jest stosowany.
2. **Stock**: zaznacz **Replace stock with a block** (pierwsze zamocowanie) lub **Define a block** (późniejsze zamocowanie), aby umieścić blok wyrównany do osi za pomocą pól **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** i **Bottom Z**.
3. **Work origin**: zaznacz **Place the origin at XYZ**, aby ustawić **Origin X**, **Origin Y** i **Origin Z** z zachowaniem dotychczasowej orientacji (do wskazywania w oknie widoku lub zmiany orientacji użyj zwykłego edytora).
4. **Review**: sprawdza podsumowanie zamocowania przed **Finish**. Gdy tworzysz pierwsze zamocowanie, a istnieją nieprzypisane operacje, zaznacz **I understand these changes affect unassigned operations**, aby kontynuować.

Okno przewodnika zachowuje stałą wysokość części głównej i obszaru stanu, dzięki czemu **Back**, **Next**, **Finish** i **Cancel** pozostają w jednym wierszu. Każdy powód, dla którego nie można kontynuować, pojawia się jako zwykła wskazówka, a nie jako błąd, a **Next** i **Finish** są przyciskami głównymi. Przewodnik narzędzia MCP pozostawia postprocesor nieustawiony.

<a id="machines"></a>

## Maszyny

Przycisk obszaru roboczego w grupie Setup montuje wbudowaną maszynę dla zastosowań: frezowanie, toczenie, frezotoczenie, cięcie plazmowe, elektrodrążenie drutowe, elektrodrążenie wgłębne lub cięcie laserowe, a wstążka pokazuje tylko operacje, które ta maszyna może wykonać. Frezotoczenie to praca na tokarce z narzędziami napędzanymi, a nie toczenie na frezarce: zobacz [Frezotoczenie](@/guide/check-and-post/machines.md#mill-turn). CamCraft dostarcza także pliki maszyn dla kilku frezarek Tormach. Okno **Machines**, które otwiera się z węzła Machine zamocowania w Browser, służy do wybierania i edycji maszyny. Jego strona **Library** umożliwia przeglądanie, sprawdzanie poprawności i edycję plików maszyn `.mch`. Zobacz [Typy maszyn](@/guide/check-and-post/machines.md), aby dowiedzieć się, na co pozwala każdy rodzaj.

Okno **Machines** ma dwie strony: **This setup** i **Library**. Otwiera się na **This setup**. Strona Library ma pole wyszukiwania oraz przyciski źródeł **All**, **Shipped**, **My machines**, **In project** i **Favourites**. Tabela pod nimi ma po jednej grupie dla każdego rodzaju maszyny: Mill, Lathe, Mill-turn, Plasma, Waterjet, Laser, Wire EDM i Sinker EDM. **My machines** zawiera pliki maszyn dodane przez Ciebie. Dodany plik maszyny (nowy, skopiowany, zaimportowany) otrzymuje gwiazdkę, którą można usunąć. **Favourites** zawiera maszyny oznaczone gwiazdką; strona otwiera się na tej liście, gdy jakaś maszyna ma gwiazdkę, a w przeciwnym razie na **All**. Maszyna używana przez zamocowanie pozostaje na liście pod każdym przyciskiem. Wyszukiwanie lub przycisk źródła rozwija każdą grupę, w której są trafienia. Karta szczegółów pokazuje właściwości wybranej maszyny. **New...** w stopce wyświetla listę rodzajów i tworzy nowy plik maszyny wybranego rodzaju. Stopka pozostaje widoczna podczas przewijania tabeli lub karty.

Pojedyncze kliknięcie wybiera maszynę do przejrzenia i nie zmienia zamocowania. Lista **Use for** u góry strony wskazuje nazwę aktywnego zamocowania, a przycisk w stopce ma napis **Use for <setup>** z tą nazwą. Kliknij przycisk lub kliknij dwukrotnie prawidłowy, niezamontowany wiersz tabeli, aby przypisać wybraną maszynę do aktywnego zamocowania w jednym kroku cofania (Ctrl+Z lub Cmd+Z przywraca poprzednią maszynę). Okno może pokazywać zamocowanie, które nie jest aktywne. Wtedy strona Library wyświetla `<setup> is not the active setup`, a przycisk i dwukrotne kliknięcie nadal zapisują maszynę aktywnego zamocowania. Jeśli wybrana maszyna jest już zamontowana, przycisk jest wyłączony, a `Cannot assign:` to informuje. Maszyna, która nie przejdzie sprawdzenia poprawności, pokazuje `Cannot assign - fails validation`; powody jej odrzucenia to wiersze Issues.

Lista maszyn, lista opraw narzędziowych w oknie biblioteki narzędzi, listy materiałów w wierszach parametrów skrawania oraz listy źródłowych narzędzi i opraw w przewodniku narzędzia mają pole tekstowe u góry otwartej listy. Wpisywanie filtruje pozycje (bez rozróżniania wielkości liter, dowolny fragment nazwy); klawisze strzałek służą do poruszania się, Enter wybiera, a Escape zamyka listę i zachowuje poprzednią wartość.

Plik maszyny określa takie dane jak przesuw osi, zakres prędkości obrotowej wrzeciona i obsługę gwintowania sztywnego. Przed postprocesingiem CamCraft sprawdza program względem danych określonych przez zamontowaną maszynę. Plik maszyny nie gwarantuje, że rzeczywistą maszynę można bezpiecznie uruchomić: porównaj jego wartości z instrukcją swojej maszyny.

## Zamocowania na różnych maszynach

Zamocowania mogą być przypisane do różnych maszyn lub postprocesorów. Każda taka grupa jest generowana na własnej maszynie, a Post zapisuje jeden plik NC dla każdej maszyny i postprocesora, przy czym każdy jest sprawdzany względem własnej maszyny.

<a id="setup-sheets"></a>

## Karty zamocowań

Strona Setups zawiera listę narzędzi każdego zamocowania w kolejności wymiany, wraz z długościami przejść i szybkich ruchów oraz szacowanym czasem. **Export setup sheets…** zapisuje jedną stronę tekstu dla każdego zamocowania. Postprocesing ich nie zapisuje.

Każda wygenerowana operacja pokazuje też własny szacowany czas: w swoim wierszu w Browser ("est 2:06"), na pasku stanu swojej strony Properties oraz w swoim wierszu pod narzędziem na liście Tool list, z osobno podanym czasem przejść i czasem szybkich ruchów (czas przejść obejmuje przerwy czasowe w cyklach). Operacja nieaktualna, zakończona błędem, zablokowana lub nigdy niegenerowana nie pokazuje czasu ("stale" lub "-"), nigdy 0. Każdy wiersz narzędzia na liście Tool list to suma czasów jego operacji plus 20 s na każde załadowanie narzędzia, pokazane jako osobny wiersz "tool change" (zmiana narzędzia). Dopóki operacja jest nieaktualna, jej stary tor nadal liczy się w wierszu narzędzia, więc wiersze operacji nie sumują się do wartości tego wiersza, dopóki nie wygenerujesz jej ponownie. Przez MCP `get_job` podaje dla każdej aktualnej operacji `est_s`, `est_cut_s` i `est_rapid_s` w sekundach.

Pod wierszem operacji z włączoną opcją **Entry positions (pre-drilled)** arkusz nakazuje operatorowi najpierw wywiercić otwory wejściowe. Jeśli tor narzędzia jest aktualny i schodzi w wywierconych otworach, arkusz wymienia każde wejście: jego położenie, najniższą współrzędną Z zagłębiania w tym miejscu, średnicę wiertła oraz nazwę i narzędzie operacji Drill. Jeśli tor nie schodzi w żadnym wywierconym otworze (na przykład wiertło jest zbyt wąskie), arkusz to stwierdza i informuje, że obowiązuje wejście ustawione w operacji. Jeśli tor narzędzia nie jest aktualny, arkusz informuje, że położenia wejść nie są znane: wygeneruj operację. Położenia to miejsca, w których prostoliniowe zejście operacji z posuwem spotyka się z takim zejściem wcześniejszej operacji Drill w tym samym zamocowaniu, z dokładnością do 0.001 mm. Operacja bez tego przełącznika niczego nie drukuje.

Informacje o tym, jakiej jednostki i jakiego punktu zerowego używa każda liczba, zawiera strona [Jednostki i współrzędne](@/guide/reference/units-and-coordinates.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).
