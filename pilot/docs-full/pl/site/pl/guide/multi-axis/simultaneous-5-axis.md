+++
title = "5-osiowa symultaniczna"
description = "Swarf, flow, zarys i obróbka zgrubna z ruchomą osią narzędzia: wyprzedzenie, wychylenie boczne i limit wychylenia."
weight = 4
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

W symultanicznej obróbce 5-osiowej **oś narzędzia porusza się względem części**, a osie liniowe za nią nadążają. Maszyna może obracać głowicę, przedmiot obrabiany lub jedno i drugie. CamCraft ma do tego osiem operacji: Zarys 5-osiowy, Równoległa 5-osiowa, Flow 5-osiowy, Swarf, Zaawansowany Swarf, Obróbka zgrubna wieloosiowa, Zarys w obróbce wieloosiowej i Gratowanie w obróbce wieloosiowej, wszystkie w grupie **Multi-axis**. Ustawienia każdej operacji, wartości domyślne, wyprzedzenie, wychylenie boczne, maksymalne wychylenie, omijanie kolizji chwytu i odmowy opisuje dokumentacja [Operacje wieloosiowe](@/guide/multi-axis/operations-multiaxis.md). Ta strona omawia to, co tamta dokumentacja pomija: co muszą zapewniać maszyna i postprocesor, kontrole oraz przepis.

## Co jest potrzebne

- Maszyna z wychylaniem w dwóch kierunkach: `tilthead.mch` to jedyny dostarczany plik z dwiema wychylnymi osiami obrotowymi. Przykładowa maszyna z kołyską `ac-trunnion-mach4.mch` wychyla się w osi A i obraca część w osi C, ale jej postprocesor `mach4.cps` odrzuca ruch symultaniczny. Pliki Doosan i microARC 4 mają jeden stół A, który może osiągnąć orientację tylko w płaszczyźnie poprzecznej do A; kontrola maszyny odrzuca orientację, której maszyna nie może osiągnąć.
- Postprocesor zapisujący TCP: `fanuc.cps` lub `doosan-dnm.cps`. Żaden inny dostarczany postprocesor nie ma tego symultanicznego trybu 5-osiowego. Postprocesory Tormach i Haas obsługują ciągłą obróbkę z osią A wokół X, która jest innym trybem. Postprocesor Mach4 obsługuje tylko indeksowaną obróbkę AC. Postprocesor Haas zapisuje też fragment symultaniczny na kołysce A B bez TCP: sam wyznacza położenia osi maszyny i zapisuje je w trybie czasu odwrotnego G93 (zobacz [Postprocesowanie](@/guide/check-and-post/posting.md)).

## Checks

Zobacz [Kontrole](@/guide/multi-axis/checks.md). W skrócie: kontrola maszyny ocenia ruchy z zadaną orientacją względem przesuwu osi obrotowych, reguły zasięgu pochylonego narzędzia oceniają chwyt i oprawkę względem części i uchwytów obróbkowych, a symulacja półfabrykatu nie ocenia programów z zadaną orientacją.

## Przepis: obróbka wykańczająca ścianki prostokreślnej operacją Swarf

1. Zamontuj `tilthead.mch` z `fanuc.cps` lub `doosan-dnm.cps`.
2. Zaimportuj część ze ścianką prostokreślną (łopatkową lub zbieżną ścianką boczną).
3. Dodaj **Swarf** z narzędziem typu frez kulkowy. Pozostaw wyprzedzenie i wychylenie boczne równe zero, ustaw Max tilt na 90 i pozostaw **Stepover** puste, aby wartość ustaliło pole Cusp height.
4. Uruchom operację. Jeśli model jest zakrzywiony w dwóch kierunkach, komunikat odmowy go wymienia; użyj wtedy **5-Axis Parallel**.
5. Wykonaj postprocesowanie, a następnie przed obróbką przeczytaj wynik kontroli maszyny i wszystkie ostrzeżenia.

## Niezaimplementowane

- Ogólne omijanie osobliwości dla dowolnych konfiguracji maszyn. Obsługiwany solver par obrotowych A/B zachowuje swój poprzedni stan i odrzuca przeskoki między gałęziami rozwiązań podczas skrawania, ale nie modeluje dynamiki osi obrotowych każdego sterowania.
- Pełna symulacja kolizji korpusu maszyny. Zadeklarowana bryła wrzeciona uczestniczy w kontrolach uchwytów obróbkowych; nie dowodzi to zachowania odstępu bezpieczeństwa dla każdej głowicy maszyny, stołu, przewodu lub innej części składowej.
- Ocena programu z zadaną orientacją w symulacji półfabrykatu.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
