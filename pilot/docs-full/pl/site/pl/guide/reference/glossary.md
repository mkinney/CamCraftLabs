+++
title = "Słownik pojęć"
description = "Co oznaczają terminy CamCraft, wyrażone słowami, których używa aplikacja, wraz ze stroną przewodnika opisującą każdy z nich."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Każde hasło mówi, jak CamCraft używa danego terminu, i zawiera link do strony przewodnika, która omawia go szczegółowo. Terminy są ułożone alfabetycznie.

**Adaptive.** Rodzaj operacji Milling 2D (frezowanie), który obrabia zgrubnie obszar przejściami adaptacyjnymi, a także jedna ze strategii operacji 3D Pocket (kieszeń). Zobacz [Operacje](@/guide/operations/_index.md).

**Możliwości.** Maska, którą postprocesor `.cps` deklaruje w swoim manifeście: 1 oznacza frezowanie, a 2 toczenie. Postprocesor, który nie deklaruje maski, jest traktowany jako nieobsługujący toczenia, więc CamCraft nigdy nie zgaduje, co obsługuje dany dialekt. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md#post-processors).

**Przeniesiony półfabrykat.** Materiał pozostawiony po zamocowaniu. Późniejsze zamocowanie może przyjąć go jako źródło półfabrykatu zamiast surowego półfabrykatu, dzięki czemu weryfikacja i obróbka resztek widzą już usunięty materiał. Nowe zamocowania mogą też przejąć półfabrykat i przesunięcie punktu zerowego z aktywnego zamocowania. Zobacz [Zamocowania](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Kolizja.** Ruch, który uderza w uchwyt obróbkowy. Postprocesor sprawdza cały program pod kątem kolizji i odmawia jego zapisania, gdy któryś ruch w taki uchwyt uderza. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Dane CL.** Dane położenia frezu (Cutter Location): neutralna lista położeń narzędzia, którą CAM tworzy, zanim którykolwiek postprocesor zamieni ją na G-kod. Zobacz [Od modelu do maszyny](@/guide/model-to-machine.md#the-five-steps).

**Dialekt.** Odmiana G-kodu właściwa dla danego sterowania, którą zapisuje skrypt postprocesora. Strona Post udostępnia dialekty do wyboru według nazwy. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md#post-processors).

**Przebieg na sucho.** Uruchomienie programu bez skrawania (puste przejście), aby bezpiecznie wykryć alarmy i błędne ruchy. Zobacz [Od modelu do maszyny](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Osobny konwerter z natywnych plików CAD do projektów SolidCraft (`.sc`). Nie jest częścią programu CamCraft. Zobacz [Od modelu do maszyny](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Oblicza tor narzędzia dla operacji i sprawdza go. Generowanie, które nie może utworzyć bezpiecznego toru, zatrzymuje się z komunikatem wskazującym wadliwe ustawienie lub wadliwą geometrię i nigdy nie pozostawia częściowego toru. Zobacz [Operacje](@/guide/operations/_index.md#generating).

**Wcięcie.** Materiał usunięty z części w miejscu, w którym program wcina się w model. Postprocesor odmawia przyjęcia programu z wcięciem, a Deviate pokazuje, gdzie ono jest. Zobacz [Jak czytać odmowę](@/guide/reference/refusals.md#common-post-refusals).

**Oprawka.** Oprawka narzędziowa, która mocuje frez. Profil oprawki rysuje się w edytorze narzędzi lub pobiera z biblioteki oprawek, a oprawka, która uderza w część, jest oznaczana ostrzeżeniem przy operacji. Szczegóły opisano w przewodniku w rozdziale [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md#holders-and-profiles).

**Korpus oprawki.** Korpus oprawki to odcinek powyżej jej nosa, który rysuje się na karcie Body w edytorze narzędzi. Jest sprawdzany względem części tak samo jak reszta oprawki. Zobacz [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Narzędzia napędzane.** Narzędzie z napędem w głowicy rewolwerowej tokarki lub maszyny tokarsko-frezarskiej. Gdy tor podaje kąty C wrzeciona, jest to praca narzędziem napędzanym: słowo S napędza narzędzie napędzane, a przedmiot obraca się tylko w osi C. Zobacz [Zamocowania](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` udostępnia CamCraft jako serwer MCP, dzięki czemu agent AI może nim sterować bez interfejsu graficznego za pomocą tych samych poleceń z możliwością cofnięcia, których używa okno programu. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** W programie CamCraft jest to tokarka (wielozadaniowe centrum tokarskie), która także frezuje narzędziami napędzanymi, zwykle w osi C, dzięki czemu frezuje i toczy w jednym zamocowaniu. Mill-turning w grupie Setup pokazuje zarówno grupy operacji frezowania, jak i toczenia. Wbudowana maszyna to `millturn.mch` (Multitasking 5-axis). Tego samego określenia używa się czasem dla toczenia na frezarce, które jest innym układem obróbki: zobacz to hasło. Zobacz [Zamocowania](@/guide/set-up/setups.md#machines).

**Model.** Zaimportowana siatka 3D, plik STEP lub projekt SolidCraft (STL, OBJ, STEP, `.sc` lub `.solidcraft`), który opisuje część. Zaimportuj go przyciskiem **Model** w grupie File. Zobacz [Pierwsze uruchomienie](@/guide/getting-started/first-run.md#a-first-toolpath).

**Plik natywny.** Własny plik programu CAD (`.f3d`, `.sldprt`) z edytowalną historią operacji modelowania. CamCraft go nie otwiera: wyeksportuj plik STEP lub przekonwertuj go programem Dutchman. Zobacz [Od modelu do maszyny](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operacja.** Jeden etap obróbki: narzędzie, obszar do obrobienia i sposób jego obróbki, ustawiane na kartach Geometry, Heights, Passes, Lead in / Lead out, Feeds oraz (w przypadku kilku rodzajów) Machine. Zobacz [Operacje](@/guide/operations/_index.md).

**Część.** Fizyczny przedmiot poddawany obróbce. Modele go opisują, półfabrykat jest skrawany do jego kształtu, a Deviate porównuje z nim obrobiony półfabrykat. Zobacz [Pierwsze uruchomienie](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprocesor.** Skrypt `.cps`, który zamienia operacje na program NC dla jednego sterowania. Zamocowanie wybiera swój postprocesor na stronie Post lub wczytuje własny za pomocą **Load post (.cps)**. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md#post-processors).

**Obniżona wierność.** Model STEP zaimportowany z rzadszą siatką, niż obiecuje importer. Strona modelu to sygnalizuje, a bramka programu odmawia uruchomienia postprocesora na podstawie werdyktów, za które nie może ręczyć, dopóki model nie zostanie ponownie zaimportowany z większym limitem kroków. Zobacz [Pierwsze uruchomienie](@/guide/getting-started/first-run.md#a-first-toolpath).

**Odmowa.** CamCraft nie wykonuje działania, którego nie może wykonać bezpiecznie. Odrzucone postprocesowanie, zmiana lub generowanie niczego nie zapisuje i podaje przyczynę; nie jest to awaria programu. Zobacz [Jak czytać odmowę](@/guide/reference/refusals.md).

**Materiał resztkowy.** Materiał, który pozostał nieobrobiony po wcześniejszych operacjach i na którym pracują późniejsze operacje oraz obróbka resztek. **Frame rest** ustawia widok na najgorsze nieobrobione miejsce. Zobacz [Operacje](@/guide/operations/_index.md#checking).

**Zamocowanie.** Jeden sposób zamocowania części na jednej maszynie: jej półfabrykat, przesunięcie punktu zerowego, maszyna, postprocesor, uchwyty obróbkowe, narzędzia i operacje. Zobacz [Zamocowania](@/guide/set-up/setups.md).

**Karta zamocowania.** Strona tekstowa dla jednego zamocowania z listą jego narzędzi w kolejności wymiany, z długościami przejść roboczych i szybkich ruchów oraz szacowanym czasem. Zapisuje je **Export setup sheets…**; postprocesowanie ich nie zapisuje. Zobacz [Zamocowania](@/guide/set-up/setups.md#setup-sheets).

**Pojedynczy blok.** Tryb sterowania, który wykonuje jedną linię, a potem czeka. To bezpieczny sposób na przejście przez nowy program krok po kroku. Zobacz [Weryfikacja programu na maszynie](@/guide/fundamentals/proving-out.md).

**Nieaktualna.** Operacja, której tor narzędzia nie odpowiada już danym wejściowym: model, półfabrykat, narzędzie, przesunięcie punktu zerowego lub jej własne ustawienia zmieniły się po jego wygenerowaniu. Nieaktualna operacja blokuje postprocesowanie, dopóki nie zostanie ponownie wygenerowana. Zobacz [Operacje](@/guide/operations/_index.md#generating).

**Głębokość skrawania.** Głębokość skrawania na jedno przejście wzdłuż osi narzędzia, ustawiana na karcie Passes. Zobacz [Operacje](@/guide/operations/_index.md#the-settings-tabs).

**Szerokość frezowania.** Boczna odległość między sąsiednimi przejściami, ustawiana na karcie Passes. Auto stosuje zależność na wysokość grzbietu tam, gdzie dany rodzaj operacji to oferuje. Zobacz [Operacje](@/guide/operations/_index.md#the-settings-tabs).

**Wysięg.** Długość od wierzchołka narzędzia do powierzchni czołowej nosa oprawki: część z rowkami wiórowymi plus chwyt, pokazane na profilu oprawki narzędzia. Zobacz [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md#holders-and-profiles).

**Półfabrykat.** Surowy blok, z którego powstaje część: prostopadłościan, walec lub kopia modelu, ustawiany przyciskiem **Stock** w grupie Setup. Weryfikacja i symulacja skrawają w nim materiał. Zobacz [Zamocowania](@/guide/set-up/setups.md).

**Naddatek.** Materiał pozostawiony na części do usunięcia przez późniejszą operację, ustawiany jako **Stock to leave** na karcie Passes. Zobacz [Operacje](@/guide/operations/_index.md#the-settings-tabs).

**Numer narzędzia.** Numer `T` wywoływany przez program (nazywany też numerem kieszeni). Musi być zgodny z narzędziem załadowanym w tym miejscu na maszynie i z wierszem tego narzędzia w tabeli narzędzi sterowania. Zobacz [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md).

**Korekcja narzędzia.** Zmierzona długość (`H`) i promień (`D`) narzędzia, zapisane w sterowaniu pod jego numerem narzędzia. Zobacz [Od modelu do maszyny](@/guide/model-to-machine.md#at-the-machine).

**Wrzeciono narzędziowe.** Wrzeciono obracające frez, w odróżnieniu od wrzeciona przedmiotowego, na którym jest uchwyt tokarski. Napędza je słowo S postprocesora frezarskiego (frezowanie). Zobacz [Zamocowania](@/guide/set-up/setups.md#machines).

**Tor narzędzia.** Ruchy frezu, które operacja generuje i przechowuje w pamięci podręcznej przy operacji. **Paths** pokazuje jednocześnie wszystkie przechowywane tory narzędzia. Zobacz [Operacje](@/guide/operations/_index.md#generating).

**Toczenie na frezarce.** Frezarka używana jako tokarka: część obraca się we wrzecionie frezarki, narzędzia tokarskie stoją na stole, a każde narzędzie ma własne przesunięcie punktu zerowego. Niektóre warsztaty też nazywają to "mill-turn", ale nie jest to rodzaj Mill-turn w programie CamCraft (narzędzia napędzane na tokarce). CamCraft ma do tego tryb z częścią we wrzecionie w zamocowaniu na frezarce, ustawiany wyłącznie przez MCP. Nos tulei zaciskowej i sąsiednie narzędzia na stole nie są jeszcze sprawdzane pod kątem kolizji: sam sprawdź te odstępy bezpieczeństwa.

**Verify.** Sprawdzenie całego programu przed jego zapisaniem: w symulowanym półfabrykacie nie ma wcięć, żaden ruch nie uderza w uchwyt obróbkowy i żaden ruch nie przekracza limitu określonego przez zamontowaną maszynę. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Układ współrzędnych obrabianego przedmiotu, w którym zapisany jest program. Każde zamocowanie ma własny, a postprocesor oznacza go od G54 do G59. Zobacz [Zamocowania](@/guide/set-up/setups.md#work-offset).

**Przesunięcie punktu zerowego.** Położenie układu współrzędnych obrabianego przedmiotu na półfabrykacie, ustawiane przyciskiem **Origin** w grupie Setup. Wysokości mierzone od przesunięcia punktu zerowego odczytują przesunięcie danego zamocowania. Zobacz [Zamocowania](@/guide/set-up/setups.md#work-offset).

**Wrzeciono przedmiotowe.** Wrzeciono, na którym jest uchwyt tokarski na tokarce lub maszynie tokarsko-frezarskiej. Sekcja toczenia rozpoczyna się na nim, a stała prędkość obrotowa (G97) przekraczająca wartość dopuszczalną dla uchwytu w danym zamocowaniu jest odrzucana, a nie ograniczana. Zobacz [Zamocowania](@/guide/set-up/setups.md#machines).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
