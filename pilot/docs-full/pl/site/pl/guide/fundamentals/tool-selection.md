+++
title = "Dobór narzędzia i zasięg"
description = "Wybór najkrótszego narzędzia, które sięga wystarczająco daleko, oraz sposób, w jaki CamCraft sprawdza zasięg i oprawki."
weight = 2
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Zasady

**Najkrótsze narzędzie, które sięga.** Sztywność narzędzia maleje z sześcianem jego niepodpartej długości. Użyj najkrótszego narzędzia i najmniejszego wysięgu (długości od czoła oprawki do wierzchołka), który sięga do najgłębszego elementu części z odstępem bezpieczeństwa dla oprawki. Zobacz [Sztywność](@/guide/fundamentals/rigidity.md).

**Średnica a część.** Narzędzie nie może wykonać naroża wewnętrznego ostrzejszego niż jego własny promień, dlatego najmniejszy promień naroża wewnętrznego ogranicza największe narzędzie do obróbki wykańczającej tego naroża. Do obróbki zgrubnej można użyć większego narzędzia; mniejsze usuwa potem to, co pozostało (obróbka resztkowa, zobacz [Strategia toru narzędzia](@/guide/fundamentals/toolpath-strategy.md)). W wąskiej kieszeni narzędzie musi także mieścić się w najwęższym miejscu z zapasem na ruch.

**Ostrza a materiał.** Mniejsza liczba ostrzy zostawia więcej miejsca na wióry, co sprawdza się w miękkich, ciągliwych materiałach i głębokich rowkach. Większa liczba ostrzy pozwala na większy posuw przy tym samym posuwie na ostrze i daje gładszą powierzchnię w twardszym materiale. Węglik pracuje z większą prędkością i jest sztywniejszy niż HSS, ale łatwiej się wykrusza pod wpływem uderzeń.

**Odstęp bezpieczeństwa oprawki.** Oprawka jest szersza niż narzędzie skrawające. Przy sięganiu wzdłuż ścianki lub w głąb kieszeni oprawka lub chwyt może uderzyć w część lub docisk, zanim dotrze tam wierzchołek.

## Co robi CamCraft

Narzędzie przechowuje swoją średnicę, długość ostrzy, średnicę i długość chwytu, średnicę i długość oprawki, liczbę ostrzy, materiał ostrza oraz informację, czy skrawa w osi. Oprawka może być też zamodelowaną bryłą, siatką lub narysowanym profilem, a kontrole odczytują wtedy tę bryłę zamiast zwykłego walca.

- **Przy wierceniu zasięg jest sprawdzany podczas generowania.** Wiertło nie może wejść w materiał głębiej niż na użyteczną długość ostrzy, a jego oprawka musi przy każdym ruchu pozostawać poza półfabrykatem. W obu przypadkach następuje odmowa z komunikatem wskazującym z nazwy, czego dotyczy, zanim tor może trafić do postprocesora.
- **Uwagi o zasięgu przy frezowaniu** wskazują kieszeń, operację Adaptive, Offset lub zarys 2D, które skrawają głębiej niż długość ostrzy narzędzia. Sama uwaga nie wstrzymuje postprocesowania; decydują o tym kontrole kolizji chwytu i oprawki.
- **Kolizje są sprawdzane na symulowanym programie.** Symulacja oznacza ruchy, w których chwyt lub oprawka przechodzi przez materiał, w których ruch prowadzi narzędzie przez uchwyt obróbkowy oraz w których szybki ruch przechodzi przez półfabrykat. Oznaczone ruchy są zaznaczane w oknie widoku, a oznaczony program nie przechodzi przez postprocesor. Ruch jest odczytywany na wysokości każdego z jego punktów, łącznie z łukami i helisami: powrót po helisie lub frez do gwintów, który wznosi się z dna otworu, jest wymieniany z nazwy tam, gdzie jego chwyt lub oprawka mija ściankę poniżej jej wierzchu, a łuk, który schodzi obok ścianki dopiero po jej minięciu, nie jest wymieniany.
- **Limity narzędzi obrabiarki** (długość i średnica narzędzia przyjmowane przez magazyn) są sprawdzane względem zamontowanej obrabiarki, jeśli je ona określa.

CamCraft nie ma natomiast osobnego raportu typu „najmniejszy promień wewnętrzny w tej części w porównaniu z Twoim narzędziem”. Narzędzie zbyt duże dla naroża po prostu zostawia tam materiał; **Deviate** pokazuje pozostały materiał, a obróbka resztkowa mniejszym narzędziem może go usunąć.

Terminy dotyczące oprawek i wysięgu opisują strony [Operacje](@/guide/operations/_index.md) i [słowniczek](@/guide/reference/glossary.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
