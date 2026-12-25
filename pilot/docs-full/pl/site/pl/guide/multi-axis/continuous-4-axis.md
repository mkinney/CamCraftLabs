+++
title = "Ciągła obróbka 4-osiowa: operacje na osi obrotowej"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided: obróbka wykańczająca i obróbka zgrubna na osi obrotowej."
weight = 3
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

W ciągłej obróbce 4-osiowej oś obrotowa obraca się, gdy narzędzie skrawa. W CamCraft należy do niej pięć operacji **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided. Pierwsze trzy obrabiają bryłę obrotową, taką jak wał lub półwyrób krzywki. Rotary Flow obrabia pas między wskazanymi łańcuchami prowadzącymi; Rotary Guided wykonuje przejścia wzdłuż części, sterowane wskazanymi łańcuchami prowadzącymi. Ich ustawienia, wartości domyślne i odmowy opisano w dokumentacji [Operacje obróbki wieloosiowej](@/guide/multi-axis/operations-multiaxis.md); ta strona omawia to, czego tam nie ma: jak oś wiąże się z maszyną, posuw, postprocesory i przykład krok po kroku.

## Jak wyznaczana jest oś

Na karcie Passes pole **Rotation axis** określa kierunek osi operacji. Bez osi operacji CamCraft używa linii osi obrotowej zamontowanej maszyny, przechodzącej przez przesunięcie punktu zerowego. Gdy nie podano żadnej z nich, dopasowuje oś na podstawie siatki. Model musi być zgodny z wyznaczoną osią. Niezgodność jest odrzucana z komunikatem, który ją wymienia.

Umieść przesunięcie punktu zerowego na linii środkowej osi obrotowej. Przy stole A obracającym się wokół X oś biegnie wzdłuż X. Litera w programie z postprocesora wynika z zamontowanej maszyny: A na Doosan DNM, microARC 4 lub HRT210, a C w `millturn.mch`. Kontrola maszyny przy postprocesowaniu nadal ocenia zasięg i przesuw osi.

## Posuw przy ruchu osi obrotowej

`tormach.cps` używa posuwu w trybie odwrotności czasu (`G93`) dla symultanicznych ruchów A wokół X. Czas takiego ruchu to dłuższy z dwóch: czas przejścia narzędzia po wyprowadzonej trajektorii z posuwem operacji oraz czas obrotu A z prędkością podaną w pliku maszyny. Ruch, który tylko obraca A, pozostaje w `G94` z F w stopniach na minutę. `G94` wraca przed każdym ruchem, który nie jest posuwem `G93`, oraz na końcu sekcji. Plik maszyny musi podawać prędkość A (`max_normal_speed`), w przeciwnym razie postprocesor odmawia. [Twój pierwszy ciągły program 4-osiowy](@/guide/getting-started/first-continuous-4axis-part.md) omawia taki program wiersz po wierszu.

`haas.cps` stosuje tę samą zasadę obliczania czasu dla A wokół X, z trzema różnicami wynikającymi z instrukcji Haas. Ruch, który tylko obraca A, również jest ruchem `G93`: w `G94` sterowanie przelicza F na prędkość A przez Setting 34 (średnicę części), której postprocesor nie widzi. Szybki ruch obracający A to `G93 G1` z największym podanym posuwem liniowym maszyny, a nie `G0`: przy szybkim ruchu osie Haas dochodzą do celu w różnym czasie. Słowo F wynosi najwyżej 45000, czyli tyle, ile największe F dla `G93` dopuszczane przez instrukcję Haas NGC. Z opcją **Use rotary brake codes** M11 występuje przed pierwszym ruchem `G93`, a M10 po `G94`.

Pozostałe dostarczane postprocesory zapisują zwykłe słowo F, bez przeliczania na tryb odwrotności czasu ani na stopnie na minutę dla ruchu obrotowego. Gdy plik maszyny podaje prędkość osi obrotowej, kontrola maszyny ocenia ruch względem niej, a `fanuc-lathe.cps` odrzuca szybki ruch osi C, gdy maszyna nie podaje prędkości C. W przypadku tych postprocesorów sterowanie, które wymaga posuwu w trybie odwrotności czasu dla ruchów symultanicznych, nie może użyć wyprowadzonego programu w obecnej postaci.

## Postprocesory dla ciągłych ruchów osi obrotowej

Postprocesory z wyjściem TCP zapisują oś obrotową, która zmienia położenie podczas skrawania: `fanuc.cps` i `doosan-dnm.cps`. `tormach.cps` zapisuje A wokół X zmieniające się w obrębie operacji bez TCP: sam przelicza każdy punkt do układu stołu, nadal zlicza A powyżej 360 (PathPilot nie zawija wartości A) i zapisuje ruchy obracające A w trybie odwrotności czasu (`G93`), ograniczone posuwem i prędkością A podaną dla maszyny. `haas.cps` również wyprowadza ciągłe ruchy A wokół X bez TCP, z opisanymi wyżej zasadami posuwu. Postprocesory, które nie obsługują tego trybu, odmawiają. Zobacz [Maszyny, kinematyka i TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Operacje na osi obrotowej wykonują radialną kontrolę pola: pas roboczy frezu względem dopasowanej powłoki, półfabrykatu i części, pod kątem wcięć w część. W przypadku siatki zaimportowanej mniej dokładnie, niż zapewniano, nadwyżka jest odejmowana od odchyłki dopuszczalnej w tej kontroli, a gdy ją przekracza, operacja jest odrzucana. Półfabrykat to bryła półfabrykatu z zamocowania.

## Powierzchnie czołowe i uchwyt tokarski

Rotary Parallel obrabia wykańczająco cały model, łącznie z obiema powierzchniami czołowymi, aż do osi. Pręt na osi obrotowej jest trzymany z jednego końca. Jeśli model kończy się tam, gdzie pręt biegnie dalej w uchwyt tokarski, to przejście po tej powierzchni czołowej jest przejściem przecinającym pręt. Dlatego Rotary Parallel odczytuje półfabrykat. Gdy półfabrykat wystaje poza koniec modelu o więcej niż jedną średnicę narzędzia, środek kuli nie wychodzi poza ten koniec: powierzchnia czołowa pozostaje nieobrobiona, a uwaga przy operacji wymienia ten koniec. Gdy półfabrykat kończy się razem z modelem lub wystaje o jedną średnicę narzędzia albo mniej, powierzchnia czołowa jest obrabiana aż do osi. Zrób półfabrykat tak długi jak rzeczywisty pręt, aby CamCraft widział materiał, który tam jest, i sprawdź program pustym przejściem. Żadne ustawienie nie zmienia tej zasady.

Rotary Offset wykonuje dwa obroty osi obrotowej na każdy poziom, na którym skrawa. Dostarczany plik microARC 4 nie podaje limitu przesuwu A i dopuszcza ciągłe zliczanie A. Dawna odmowa związana z zakresem przesuwu -360..360 już nie obowiązuje. Własny plik maszyny może podawać przesuw A; postprocesor odrzuca wartość licznika poza tym limitem. Nie weryfikuje to ustawień sterowania, przewodów ani uchwytów obróbkowych rzeczywistej maszyny.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Oś obrotowa po prawej stronie stołu

W przykładach krok po kroku ([indeksowanym](@/guide/getting-started/first-4axis-part.md) i [ciągłym](@/guide/getting-started/first-continuous-4axis-part.md)) uchwyt tokarski znajduje się na końcu -X: X0 leży na swobodnej powierzchni czołowej pręta, a pręt biegnie w stronę -X. microARC 4 może też stać po prawej stronie stołu. Wtedy uchwyt tokarski jest na końcu +X, a pręt biegnie od X0 w stronę +X. Co się zmienia:

1. **Plik maszyny.** Znak wektora `axis` osi obrotowej określa zwrot A (`assets/machines/AGENTS.md`). Po prawej stronie zespół jest odwrócony końcami, więc dodatnie A obraca część w przeciwną stronę wokół +X maszyny. Zamontuj **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Jest to plik dla lewej strony `tormach-770mx-microarc4.mch` z `"axis": [-1.0, 0.0, 0.0]` na elemencie `arc4`. Postprocesor Tormach neguje słowa A dla tego pliku: wychylenie o 90 stopni jest wyprowadzane jako `G0 A-90` (ustalone testem `a_reversed_a_vector_posts_the_angle_negated` w `crates/app/tests/tormach_fourth_axis.rs`). Nie decyduj wyłącznie na podstawie strony stołu: zdecyduj na podstawie poniższego sprawdzenia w MDI.
2. **Orientacja części.** Ustaw swobodny koniec pręta (jego powierzchnię czołową) w G54 X0, a koniec od strony uchwytu po stronie +X. Y0 i Z0 pozostają na linii środkowej osi A, jak poprzednio. Umieść model i półfabrykat tak, aby pręt biegł od X0 w kierunku +X, tak jak leży na maszynie. Rotary Parallel pozostawia powierzchnię czołową modelu od strony uchwytu, teraz koniec +X, gdy półfabrykat wystaje poza nią o więcej niż jedną średnicę narzędzia; uwaga przy operacji wskazuje ten koniec. Zdefiniuj półfabrykat o takiej długości, jaką ma rzeczywisty pręt.
3. **Sprawdź na maszynie kierunek obrotu osi A.** W trybie MDI, z narzędziem odsuniętym na bezpieczną odległość, wykonaj `G0 A90` z pozycji A0. Jeśli na górę przejdzie strona zwrócona ku przodowi maszyny (-Y), użyj `tormach-770mx-microarc4.mch`. Jeśli na górę przejdzie tył (+Y), użyj pliku dla prawej strony. Po zmianie ponownie wygeneruj kod postprocesorem. Nie uruchamiaj programu, dopóki ta kontrola nie da prawidłowego wyniku.

**Co daje postprocesor.** Część z [przykładu indeksowanego](@/guide/getting-started/first-4axis-part.md), obrócona końcami na prawą stronę i z plikiem dla prawej strony, daje program dla lewej strony ze zmienionym znakiem każdego słowa X, Y, I oraz J. Słowa Z się nie zmieniają. Słowa A dla lewej strony to `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Po prawej stronie są takie same, ale dla powierzchni pod prętem postprocesor zapisuje `G0 A-180`. To ta sama pozycja co A180, ale z A90 oś obrotowa obraca się o 270 stopni w przeciwną stronę, a nie o 90 stopni. Przed każdym indeksowaniem Z jest w `G53 G0 Z0`. Potwierdza to test `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`).

Ta strona nie zawiera jeszcze odczytu z symulatora dla programu dla prawej strony ani dla ustawienia PathPilot, które również odwraca A. Jeśli włączysz takie ustawienie w sterowaniu, A zostanie odwrócona dwa razy (raz w postprocesorze, raz w sterowaniu), więc używaj tylko jednego z tych dwóch sposobów i sprawdź go opisaną wyżej kontrolą w MDI oraz pustym przejściem.

## Przepis: obróbka wykańczająca wału na stole A

1. Zamontuj maszynę Doosan DNM lub microARC 4 wraz z jej postprocesorem.
2. Zaimportuj wał z jego osią wzdłuż X i umieść przesunięcie punktu zerowego na linii środkowej osi obrotowej.
3. Dodaj **Rotary Offset** do obróbki zgrubnej: ustaw radialną **Stepdown** oraz górną i dolną stację.
4. Dodaj **Rotary Parallel** z narzędziem kulistym, Cusp height 0.05, kąt wyprzedzenia i pochylenie boczne równe zeru.
5. Uruchom obie operacje i przeczytaj odmowy, jeśli się pojawią. Wygeneruj program postprocesorem Doosan.

Aby wykonać obróbkę zgrubną tymi samymi przejściami, którymi wykańcza się część, ustaw **Stepdown (radial)** na karcie Passes operacji Rotary Parallel używanej zamiast Rotary Offset, z **Stock to leave** na obróbkę wykańczającą. Operacja wykonuje wtedy swoje przejścia poziomami, od zewnętrznego promienia półfabrykatu w dół do naddatku do pozostawienia, i pomija ruchy, które byłyby tylko pustym przejściem. Zakończ drugą operacją Rotary Parallel bez ustawionej głębokości skrawania. Zobacz [Głębokość skrawania w Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Wybierz **Rotary Flow** w grupie **Multi-axis** aplikacji desktopowej albo utwórz operację `rotary_flow` przez MCP. Użyj narzędzia kulkowego i wskaż na modelu łańcuchy prowadzące. Dwa łańcuchy ograniczają jedno pasmo; przy trzech lub większej liczbie obrabiane są kolejne pasma. Jeden łańcuch śrubowy może wyznaczać pełny obrót. Operacja sprawdza, czy bryła zakreślana przez kulkę nie narusza części. Sposoby prowadzenia osi, ustawienia i odmowy tej operacji opisano w [opisie Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Aby wykonać z pręta obróbkę zgrubną części, która nie jest okrągła (owal, część z występami krzywkowymi, łopatka), ustaw **Stepdown (radial)** na karcie Passes. Operacja wykonuje wtedy ten sam wzór poziomami, każdy odsunięty o jedną głębokość skrawania do wewnątrz względem poziomu powyżej, od zewnętrznego promienia półfabrykatu w dół do naddatku do pozostawienia, i pomija ruchy, które byłyby tylko pustym przejściem. Pasmo, które nie obejmuje całego półfabrykatu, pozostawia obok siebie ściankę, w którą może uderzyć chwyt na głębokim poziomie: weryfikacja blokuje wtedy postprocesor. Następnie zakończ drugą operacją Rotary Flow bez ustawionej głębokości skrawania. Zobacz [Głębokość skrawania w Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Wybierz **Rotary Guided** w grupie **Multi-axis** aplikacji desktopowej, obok Rotary Flow, albo utwórz operację `rotary_guided` przez MCP. Użyj narzędzia kulkowego i wskaż na modelu jeden lub więcej łańcuchów prowadzących, na przykład krawędź żłobka skręconego pręta. Każde przejście biegnie przez długość części w jedną stronę, wygięte tak jak prowadnice: prowadnice kierują przejściami i nie ograniczają obszaru. Przejścia obejmują część dookoła; **Axial window** na karcie Passes ogranicza je wzdłuż osi.

Przykładowy przepis dla pręta, którego skręt zmienia kierunek:

1. Zamontuj pręt na osi A tak jak dla Rotary Parallel, z okrągłym półfabrykatem obejmującym go.
2. Dodaj **Rotary Guided** z narzędziem kulistym (na przykład z kulką 6 mm).
3. Na karcie Geometry wskaż łańcuchy krawędzi jednego żłobka: krawędzie biegnące wzdłuż pręta w kierunku przejść, a nie pętle na końcach (te obsługuje Rotary Flow). Ctrl+kliknięcie dodaje każdy odcinek krawędzi żłobka, a etykiety pokazują **Guide 1**. Wskaż drugi łańcuch dla **Guide 2** tam, gdzie pierwszy nie sięga wzdłuż osi; prowadnice, które nakładają się wzdłuż osi, muszą mieć jednakowy skręt, w przeciwnym razie operacja je odrzuca i wymienia je z nazwy.
4. Ustaw **Cusp height** (lub podaną wartość **Stepover**), a aby obrobić tylko część długości, także **Axial window**.
5. Wygeneruj tor. Uwagi wskazują, gdzie skręt zmienia kierunek; w tym miejscu oś A zmienia kierunek obrotu. Wygeneruj kod postprocesorem Tormach PathPilot: to ten postprocesor jest ustalony we wzorcowym programie i przypadku z katalogu dla tego rodzaju operacji.

Aby przed obróbką wykańczającą wykonać obróbkę zgrubną pręta tymi samymi przejściami, ustaw **Stepdown (radial)** na karcie Passes pierwszej operacji Rotary Guided, z **Stock to leave** na obróbkę wykańczającą. Operacja wykonuje przejścia poziomami, każdy odsunięty o jedną głębokość skrawania do wewnątrz względem poziomu powyżej, od zewnętrznego promienia półfabrykatu w dół, i pomija puste przejścia. Wymaga półfabrykatu zdefiniowanego w zamocowaniu oraz frezu kulkowego skrawającego przez środek. Następnie zakończ drugą operacją Rotary Guided bez ustawionej głębokości skrawania. Zobacz [Głębokość skrawania w Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Pętla na końcu lub inna prowadnica, która zawraca wzdłuż osi, dwie prowadnice niezgodne ze sobą na jednej stacji, narzędzie płaskie oraz podany kąt wyprzedzenia lub pochylenie boczne są odrzucane, a komunikat wymienia je z nazwy. Ustawienia i pełną listę zawiera [opis Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Niezaimplementowane

- Owijanie rysunku 2D (grawerowanego tekstu lub wzoru) wokół walca. Engrave i Trace skrawają w płaskich płaszczyznach; żadna operacja nie rozwija rysunku na osi obrotowej.
- Posuw w trybie odwrotności czasu dla dowolnych konfiguracji osi obrotowych. Tryby ciągłe Tormach i Haas obejmują stół A obracający się wokół X.
- Ustawienie osiowego limitu dla Rotary Parallel. O tym, która powierzchnia czołowa zostaje pozostawiona, decyduje wyłącznie półfabrykat.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
