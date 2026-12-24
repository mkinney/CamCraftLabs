+++
title = "FAQ"
description = "Szybkie odpowiedzi i informacje, gdzie szukać pomocy."
weight = 7
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## CamCraft nie uruchamia się w systemie Windows albo mój komputer się zawiesza. Co zrobić?

Zacznij od strony [Rozwiązywanie problemów w systemie Windows](@/guide/reference/windows-troubleshooting.md). Wyjaśnia ona opcje backendu graficznego, sprawdzenia przy zawieszającym się komputerze i to, co dołączyć do zgłoszenia problemu. Jeżeli CamCraft wyświetla komunikat odmowy, wyszukaj go na stronie [Rozwiązywanie problemów](@/guide/reference/troubleshooting.md).

## Mój program z postprocesora wygląda źle w internetowej przeglądarce G-code

Najpierw porównaj program z widokiem ścieżki narzędzia w CamCraft. Jeżeli ten widok wygląda poprawnie, sprawdź ustawienia swojej przeglądarki, zanim zgłosisz błąd postprocesora:

- **Tryb tokarki lub średnicowy**: wyłącz tryb tokarki/średnicowy dla programów frezowania (na przykład **Diameter Mode (Lathe)** w NC Viewer dzieli wartości X na pół i zniekształca łuki).
- **Jednostki**: dopasuj jednostki przeglądarki (`mm` lub `inch`) do danych wyjściowych postprocesora.
- **Tryb środka łuku**: dopasuj `G90.1` (absolutny) lub `G91.1` (przyrostowy) do tego, co generuje postprocesor.

Jeżeli po sprawdzeniu tych ustawień program nadal wygląda źle, dołącz do zgłoszenia błędu nazwę postprocesora, plik projektu i wygenerowany G-code.

<a id="support-camcraft"></a>

## Wesprzyj CamCraft

Wesprzyj CamCraft przez [GitHub Sponsors](https://github.com/sponsors/NeoTech) lub przekaż [darowiznę przez Ko-fi](https://ko-fi.com/camcraft).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
