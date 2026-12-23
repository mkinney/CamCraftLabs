+++
title = "Multi-axis (obróbka wieloosiowa)"
description = "Indeksowana i symultaniczna obróbka wieloosiowa: co CamCraft robi dla każdego rodzaju, jak go skonfigurować i co jest sprawdzane."
sort_by = "weight"
weight = 5
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Obróbka wieloosiowa dodaje osie obrotowe do trzech osi liniowych. Ten rozdział omawia cztery rodzaje obróbki wieloosiowej, to, co CamCraft robi dla każdego z nich, co należy skonfigurować i co program CamCraft sprawdza przed postprocesowaniem programu. Opisuje program z gałęzi `main` i mówi wprost, gdzie jakaś funkcja jeszcze nie istnieje.

| Typ | Osie obrotowe | Jak nazywa to CamCraft | Strona |
|---|---|---|---|
| 4-osiowa indeksowana (3+1) | Jedna oś obrotowa obraca się na stały kąt, a potem następuje skrawanie 3-osiowe | Wychylona płaszczyzna (3+2) tylko z kątem A | [Obróbka indeksowana](@/guide/multi-axis/indexed.md) |
| 5-osiowa indeksowana (3+2) | Dwie osie obrotowe utrzymują stałą orientację, a potem następuje skrawanie 3-osiowe | Wychylona płaszczyzna (3+2) z A i B | [Obróbka indeksowana](@/guide/multi-axis/indexed.md) |
| 4-osiowa ciągła | Jedna oś obrotowa obraca się podczas skrawania | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Ciągła obróbka 4-osiowa](@/guide/multi-axis/continuous-4-axis.md) |
| 5-osiowa symultaniczna | Wszystkie osie poruszają się jednocześnie | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Symultaniczna obróbka 5-osiowa](@/guide/multi-axis/simultaneous-5-axis.md) |

Najpierw przeczytaj [Maszyny, kinematyka i TCP](@/guide/multi-axis/machines-and-tcp.md): to, który plik maszyny zamontujesz, decyduje o tym, co jest dozwolone, a wybrany postprocesor decyduje o tym, czy ruchy z wychyleniem w ogóle zostaną wygenerowane. Lista [kontroli](@/guide/multi-axis/checks.md) mówi, co jest odrzucane, a co wywołuje tylko ostrzeżenie.

## Maszyny dostarczane z osią obrotową

Spośród plików maszyn w `assets/machines/` sześć deklaruje oś obrotową. Każda inna dostarczana maszyna jest 3-osiowa (lub jest tokarką).

| Plik maszyny | Osie obrotowe | Uwagi |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + stół z osią obrotową) | A wokół X, zakres ruchu od -360000 do 360000 stopni, brak `nose_to_axis` | Oś A po stronie stołu. Współpracuje z `doosan-dnm.cps`. Katalog nie podaje wymiaru od czoła wrzeciona do osi, więc każda operacja odmawia działania, dopóki zamocowanie nie poda własnej wartości (`SetSetupNoseToAxis`). Zwykła maszyna 3-osiowa to `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A wokół X, brak podanego limitu ruchu osi A, `nose_to_axis` 10.6 cala | Oś A po stronie stołu. Współpracuje z `tormach.cps`, który indeksuje oś A i generuje ruch osi A obracającej się w trakcie operacji (`G93`). Plik podaje prędkość osi A równą 360 stopni na minutę. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A wokół X (`table_rh`), brak podanego limitu ruchu osi A, `nose_to_axis` 457.6 mm | Oś A po stronie stołu. Współpracuje z `haas.cps`, który indeksuje oś A i generuje ruch osi A obracającej się w trakcie operacji (`G93`). Plik podaje prędkość osi A równą 4500 stopni na minutę. Zwykła maszyna 3-osiowa to `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-osiowa z wychylną głowicą) | A wokół X i B wokół Y, każda od -120 do 120 stopni, przenoszące głowicę | Wychylanie w układzie głowica-głowica. Maszyna 5-osiowa w tym zestawie. |
| `ac-trunnion-mach4.mch` (5-osiowa z kołyską AC (Mach4, przykład)) | A wokół X, od -120 do 30 stopni, przenosząca C wokół Z, od -720 do 720 stopni | Kołyska w układzie stół-stół dla `mach4.cps`, bez sterowania wierzchołkiem narzędzia. To przykład: każda liczba jest zmyślona, więc zastąp zakresy ruchu, punkt obrotu osi A i przesunięcie osi C wartościami zmierzonymi na swojej maszynie. |
| `millturn.mch` (wielozadaniowa 5-osiowa) | C wokół Z, od -360 do 360 stopni | Frezotokarka (narzędzia napędzane); oś C niczego nie wychyla. |

Aby dodać oś obrotową do własnego pliku maszyny, postępuj zgodnie z [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): podaj część opisującą oś obrotową z jej kierunkiem `axis`, jej `travel` w stopniach oraz (dla stołu obracającego przedmiot) jej `nose_to_axis`.

## Powiązane strony

- Kompletne zadanie indeksowane na maszynie Tormach 770MX z microARC 4, od modelu do programu wygenerowanego przez postprocesor, opisano w [Twoja pierwsza część 4-osiowa](@/guide/getting-started/first-4axis-part.md).
- Zadanie ciągłe na tej samej maszynie, od modelu do programu wygenerowanego przez postprocesor i pustego przejścia, opisano w [Twój pierwszy program ciągłej obróbki 4-osiowej](@/guide/getting-started/first-continuous-4axis-part.md).
- Opis poszczególnych operacji obróbki wieloosiowej znajduje się w [Operacje obróbki wieloosiowej](@/guide/multi-axis/operations-multiaxis.md).
- Co każdy typ maszyny oznacza dla zamocowań i operacji, opisano w [Typy maszyn](@/guide/check-and-post/machines.md).
- Jeśli postprocesowanie zostanie odrzucone, zobacz [Jak czytać odmowę](@/guide/reference/refusals.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
