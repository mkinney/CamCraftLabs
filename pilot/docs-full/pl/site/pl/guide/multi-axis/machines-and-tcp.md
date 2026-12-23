+++
title = "Maszyny, kinematyka i TCP"
description = "Maszyny stół–stół, głowica–głowica i z głowicą wychylną, obowiązujące limity osi oraz to, co każdy postprocesor robi z wychylonymi ruchami."
weight = 1
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Co plik maszyny przekazuje do CamCraft

Drzewo `parts` w pliku maszyny podaje każdą oś w kolejności, w jakiej się porusza. Część będąca osią obrotową ma kierunek `axis` (linię, wokół której się obraca), `travel` w stopniach oraz części poniżej niej. Wynikają z tego trzy rzeczy:

- **Czy maszyna wychyla narzędzie?** CamCraft odpowiada na to geometrycznie. Maszyna może wychylać, jeśli któraś oś obrotowa podaje kierunek, który nie jest kolumną Z. Stół C (oś wzdłuż Z) niczego nie wychyla. Oś obrotowa bez podanego kierunku jest traktowana jako niewychylająca niczego: możliwość musi być zadeklarowana, nigdy nie jest zakładana.
- **Czy oś obrotowa obraca przedmiot obrabiany, czy narzędzie?** Oś obrotowa, pod którą w drzewie znajduje się głowica, obraca narzędzie; oś bez głowicy obraca przedmiot obrabiany. [Kontrola przestrzeni obrotu przy indeksowaniu](@/guide/multi-axis/checks.md) dotyczy tylko osi obrotowych obracających przedmiot obrabiany.
- **Które limity obowiązują?** Zakres przesuwu każdej osi obrotowej jest oceniany dla każdego ruchu, a osie liniowe są oceniane względem własnych skoków.

## Maszyny ze stołem, z głowicą i z głowicą wychylną

- **Stół–stół lub tylko stół (stół kołyskowy albo stół 4. osi).** Oś obrotowa obraca przedmiot obrabiany. Każdy z dostarczonych plików `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` i `haas-vf2-hrt210.mch` ma jeden stół A wokół X. Przykładowy stół kołyskowy `ac-trunnion-mach4.mch` ma oś A wokół X, która niesie talerz C; jego liczby są wymyślone. Część spoczywa na osi obrotowej, więc przesunięcie punktu zerowego musi leżeć na linii środkowej osi obrotowej (zobacz [Obróbka indeksowana](@/guide/multi-axis/indexed.md)).
- **Głowica–głowica lub głowica wychylna.** Osie obrotowe niosą wrzeciono, więc część pozostaje nieruchoma. Tak jest w `tilthead.mch`: A wokół X, potem B wokół Y, potem głowica, każda z limitem -120..120 stopni.
- **Frezotokarka (narzędzia napędzane).** `millturn.mch` ma oś C wokół Z. Jest to oś obrotowa wrzeciona do obróbki narzędziami napędzanymi i obróbki z użyciem osi obrotowej, a nie wychylenie.

Dlaczego to ważne:

- **Zasięg.** Kontrola maszyny ocenia wyznaczone kąty osi obrotowych względem ich zakresów przesuwu, a ruchy liniowe względem ich skoków.
- **Które limity obowiązują.** Maszyna, której jedyna oś obrotowa biegnie wokół X, jest oceniana na podstawie osi narzędzia: podana orientacja, taka jak A0 B180, jest odczytywana jako jej A180. Dla obsługiwanego łańcucha z A wokół X i B wokół Y CamCraft wyznacza kąty par obrotowych w kolejności podanej w pliku maszyny. Postprocesor, kontrola zakresu przesuwu i odtwarzanie korzystają z tego samego rozwiązania.
- **Osobliwości i zmiany gałęzi rozwiązania.** Obsługiwany solver A/B zachowuje poprzedni stan par obrotowych i odrzuca ruch roboczy, który wymaga przeskoku na inną gałąź. Nie jest to model dynamiki osi obrotowych każdego sterowania. Zweryfikuj program w symulacji sterowania i sprawdź rzeczywiste limity maszyny.

## TCP, RTCP i brak TCP

TCP (nazywane też RTCP lub TCPM) to tryb sterowania, w którym programowanym punktem jest wierzchołek narzędzia, a sterowanie porusza osiami liniowymi tak, aby utrzymać wierzchołek na torze, gdy obracają się osie obrotowe. Bez tego trybu program musi zawierać kompensujące ruchy liniowe. `tormach.cps` i `haas.cps` obliczają je dla stołu A wokół X. `mach4.cps` obsługuje indeksowaną obróbkę AC na stole kołyskowym; odrzuca jednoczesny ruch osi obrotowych.

Postprocesor odczytuje `machine.rtcp` z pliku maszyny (wartość true, gdy oś obrotowa deklaruje kierunek inny niż Z) i działa następująco:

| Postprocesor | Ruchy z wychyleniem |
|---|---|
| `fanuc.cps` | Gdy `machine.rtcp` ma wartość true, włącza `G43.4 H<tool>` raz dla każdego narzędzia i modalnie zapisuje słowa osi obrotowych. Odrzuca (zliczane ostrzeżenie, postprocesor zablokowany) wychylenie na maszynie bez wychylnej osi obrotowej, literę, dla której maszyna nie deklaruje żadnej osi obrotowej, wychylenie wewnątrz grupy cyklu stałego oraz jedyną oś obrotową zadeklarowaną wzdłuż -X. |
| `doosan-dnm.cps` | Ten sam wariant `G43.4`, gdy `machine.rtcp` ma wartość true. Gdy ma wartość false, wariant bez TCP indeksuje tylko stół A: wymaga kodów zacisku i zwolnienia osi obrotowej zadeklarowanych przez maszynę lub w opcjach postprocesora i odrzuca słowa B oraz C. |
| `tormach.cps` | Bez TCP. Stół A wokół osi X jest indeksowany między operacjami; oś A, która obraca się w trakcie operacji, jest zapisywana w `G93` z ruchami X Y Z obliczanymi przez postprocesor. Zobacz [Obróbka indeksowana](@/guide/multi-axis/indexed.md) i [Ciągła obróbka 4-osiowa](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Bez TCP. Stół A wokół osi X jest indeksowany między operacjami; oś A, która obraca się w trakcie operacji, jest zapisywana w `G93` z ruchami X Y Z obliczanymi przez postprocesor; każde inne wychylenie jest odrzucane. Zobacz [Obróbka indeksowana](@/guide/multi-axis/indexed.md) i [Ciągła obróbka 4-osiowa](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Bez TCP. Indeksuje uchylno-obrotowy stół AC (table-table) z użyciem zmierzonych danych punktów obrotu. Odrzuca jednoczesny ruch osi obrotowych. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Odrzucają każdy ruch z wychyleniem: te postprocesory nie mają wyjścia RTCP. |
| `carvera.cps` | Odrzuca każdy ruch z wychyleniem: postprocesor jest 3-osiowy. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprocesory tokarskie; `fanuc-lathe.cps` obsługuje sekcje z narzędziami napędzanymi w osi C i odrzuca słowa A/B. |

Odrzucone wychylenie to zliczane ostrzeżenie, które blokuje postprocesor, więc nie może ono po cichu trafić do pliku.

### Gdy sterowanie nie ma TCP

Użyj postprocesora, który obsługuje rzeczywistą konfigurację maszyny. Bez TCP `tormach.cps` i `haas.cps` obsługują ciągłą obróbkę z osią A wokół X, natomiast `mach4.cps` obsługuje tylko indeksowaną obróbkę AC. Nie rozszerzaj tych trybów na inny układ osi obrotowych.

W wariancie bez TCP postprocesora `doosan-dnm.cps` pierwsze indeksowanie jest zapisywane jawnie nawet wtedy, gdy jest to A0, także po zmianie narzędzia. Postprocesor wymaga zadeklarowanych kodów zacisku i zwolnienia osi obrotowej. Przed użyciem wyniku wybranego postprocesora sprawdź jego wymagania.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
