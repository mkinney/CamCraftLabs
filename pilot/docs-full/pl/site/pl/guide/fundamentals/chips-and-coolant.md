+++
title = "Usuwanie wiórów i chłodziwo"
description = "Usuwanie wiórów z głębokich przejść oraz ustawienia chłodziwa, które zapisuje CamCraft."
weight = 5
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Zasady

**Wióry muszą opuszczać strefę skrawania.** Wiór, który zostaje w głębokiej kieszeni lub rowku, jest skrawany ponownie. To nagrzewa krawędź, rysuje powierzchnię i może zakleszczyć narzędzie. Ryzyko rośnie wraz z głębokością, przy wąskich rowkach (gdzie wióry nie mają dokąd uciec) oraz przy materiałach klejących się.

**Głębokie kieszenie i rowki.** Skrawaj stopniowo, z ograniczoną głębokością, a nie na pełną długość ostrzy. W rowku jedyną drogą ucieczki wiórów jest rowek wiórowy, dlatego zastosuj lżejsze przejście, mniejszą głębokość skrawania lub narzędzie z mniejszą liczbą ostrzy.

**Wiercenie z dziobaniem.** W głębokim otworze wiertło między kolejnymi zagłębieniami wykonuje częściowy lub pełny powrót, aby usunąć wióry i umożliwić chłodziwu dotarcie do wierzchołka. Otwór głębszy niż kilka średnic zwykle tego wymaga.

**Powietrze, mgła lub zalewanie.** Chłodziwo zalewowe chłodzi i wypłukuje wióry, nadaje się do stali i głębokich przejść. Mgła działa słabiej. Nadmuch powietrza usuwa wióry i pozwala uniknąć szoku termicznego, jaki przerywane podawanie chłodziwa wywołuje w węgliku; to częsty wybór przy aluminium i tworzywach sztucznych. Chłodziwo podawane przez narzędzie dostarcza ciecz do wierzchołka w głębokim otworze.

## Co robi CamCraft

- **Wiercenie z dziobaniem.** Pole **Cycle** w operacji wiercenia oferuje **Peck** do łamania wióra i **Deep peck (full retract)** do pełnego powrotu narzędzia między zagłębieniami, obok cykli wiercenia, gwintowania i wytaczania. **Peck depth** określa przyrost głębokości. **Dwell at bottom** dotyczy cykli, które to obsługują.
- **Stepdown** ogranicza głębokość na każdym poziomie w kieszeniach i rowkach.
- **Coolant** to wybór dokonywany dla każdej operacji: **Off**, **Flood**, **Mist**, **Air** lub **Through tool**. Postprocesor włącza dla operacji właściwy kod danej maszyny. **Air** to nadmuch powietrza, który usuwa wióry bez użycia cieczy. Wybór, dla którego maszyna nie podaje kodu, na przykład powietrze na maszynie bez wpisu dla powietrza lub chłodziwo przez narzędzie na maszynie bez takiej funkcji, blokuje postprocesowanie z komunikatem, który wymienia ten wybór z nazwy, zamiast zapisywać kod na zasadzie domysłu. Tryby chłodzenia są zadeklarowane w pliku maszyny; zobacz [Typy maszyn](@/guide/check-and-post/machines.md). Na maszynie, której jedynym chłodziwem jest powietrze, nowe operacje rozpoczynają się z ustawieniem **Air**.
- **Ustawienie domyślne pochodzi z maszyny.** Nowa operacja rozpoczyna się z chłodziwem, które jej plik maszyny podaje jako domyślne. Dla frezarek Grbl, grblHAL, TinyG i Sienci AltMill nowe operacje rozpoczynają się z ustawieniem **Off**: większość frezarek hobbystycznych nie ma chłodzenia zalewowego, a ich wyjście M8 często nie jest podłączone lub steruje czymś innym. Flood i Mist pozostają dostępne dla frezarki, która je ma. Jeśli plik maszyny nie podaje ustawienia domyślnego, nowe operacje rozpoczynają się z ustawieniem **Flood** lub z pierwszym dostępnym chłodziwem, gdy plik nie przewiduje zalewania. Operacja zachowuje zapisane w niej chłodziwo, więc istniejący dokument jest postprocesowany tak jak dotychczas.
- **Dokument przechowuje własną kopię maszyny.** Dokument zapisany, zanim pojawiło się to ustawienie domyślne, nadal rozpoczyna nowe operacje z ustawieniem **Flood**. Aby uzyskać ustawienie domyślne maszyny, wybierz ją ponownie w selektorze maszyn.

CamCraft nie modeluje wiórów, więc nie może ostrzec, że rowek się zapcha. Obserwuj pierwsze przejście.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
