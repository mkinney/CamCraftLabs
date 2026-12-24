+++
title = "Jakość powierzchni i tolerancja"
description = "Szerokość frezowania i wysokość grzbietów, naddatek na wykańczanie, ustawienia tolerancji i utrzymanie wymiaru między zamocowaniami."
weight = 6
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Zasady

**Wysokość grzbietu.** Frez kulowy lub narzędzie z zaokrąglonym czołem, przesuwające się krokami w poprzek zakrzywionej powierzchni, pozostawia grzbiet między przejściami. Dla kuli o promieniu `R` i szerokości frezowania `s` wysokość grzbietu wynosi `h = R - sqrt(R^2 - (s/2)^2)`, czyli około `s^2 / (8R)`. Aby uzyskać zadaną wysokość, szerokość frezowania powinna wynosić około `sqrt(8 R h)`. Zmniejszenie szerokości frezowania o połowę zmniejsza grzbiet do jednej czwartej przy dwukrotnie dłuższym czasie skrawania. Na płaskim dnie obrabianym płaskim frezem trzpieniowym szerokość frezowania nie pozostawia grzbietu, ale przejścia nadal muszą na siebie zachodzić.

**Naddatek na wykańczanie.** Pozostaw cienką, równomierną warstwę na przejście wykańczające i zbierz ją przy lekkim, stałym obciążeniu. Jeśli warstwa jest zbyt mała, narzędzie wykańczające trze po nierównościach po obróbce zgrubnej; jeśli warstwa jest zbyt duża, narzędzie się ugina.

**Tolerancja modelu a tolerancja ścieżki narzędzia.** Model ma tolerancje wymiarowe (to, na co pozwala rysunek). Ścieżka narzędzia ma własną tolerancję: największy błąd wynikający z przybliżania krzywych krótkimi ruchami. Tolerancję ścieżki utrzymuj z dużym zapasem w granicach tolerancji części, na przykład jako jej ułamek. Ciaśniejsza wartość oznacza większe programy i wolniejszy ruch na maszynie.

**Utrzymanie tolerancji między zamocowaniami.** Każde ponowne zamocowanie dodaje błąd położenia. Elementy, które muszą zachować ścisłą zależność między sobą, najlepiej obrabiać w tym samym zamocowaniu albo ustalać od wspólnej bazy, takiej jak wytoczony otwór lub obrobiona powierzchnia.

## Co robi CamCraft

- **Cusp height** (wysokość grzbietu) to ustawienie w operacjach frezowania. W rodzajach 3D finish jest to budżet wykańczania: linie i poziomy są rozmieszczane na jego podstawie, więc grzbiet ma wysokość w przybliżeniu równą tej wartości (nieco większą przy dużej zadanej wysokości grzbietu). Gdy szerokość frezowania to **Auto**, CamCraft oblicza ją z wysokości grzbietu i narzędzia według zależności dla grzbietu; podana szerokość frezowania ma pierwszeństwo.
- **Chord tolerance** (tolerancja cięciwy) jest dostępna we wzorach 3D finish, które oferują dopasowane linie i łuki. Ogranicza błąd cięciwy, gdy te ruchy podążają za modelem. **Auto** przyjmuje jedną czwartą wysokości grzbietu. Steruje to przybliżaniem krzywych, niezależnie od wysokości grzbietu między przejściami.
- **Kontrola grzbietów** w wykańczaniu 3D zgłasza grzbiet, który wykracza poza tolerancję. Jest on pokazywany i wymieniany z nazwy przy operacji, ale to tylko uwaga dotycząca jakości i nigdy nie blokuje postprocesowania (nie jest ani wcięciem w część, ani kolizją).
- **Stock to leave** to naddatek na obróbkę wykańczającą.
- **Setups** przenoszą półfabrykat i przesunięcie punktu zerowego między zamocowaniami (**Carry stock and WCS over**), a późniejsze zamocowanie może widzieć materiał pozostawiony przez wcześniejsze. Zobacz [Zamocowania](@/guide/set-up/setups.md).

CamCraft nie odczytuje tolerancji z modelu i nie sprawdza zaprogramowanego wymiaru z rysunkiem. Program to tor prowadzący do geometrii modelu; o tym, czy część jest zgodna z rysunkiem, rozstrzyga jej pomiar. Dokładność ustawienia po kolejnych ponownych zamocowaniach zależy od Twojego mocowania przedmiotu i wyznaczania punktu zerowego przez dotknięcie; CamCraft nie może tego zweryfikować.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
