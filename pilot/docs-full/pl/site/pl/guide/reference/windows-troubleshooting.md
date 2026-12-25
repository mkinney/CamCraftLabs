+++
title = "Rozwiązywanie problemów w systemie Windows"
description = "Wypróbuj inny backend graficzny, sprawdź zawieszający się komputer i przygotuj przydatne zgłoszenie problemu."
weight = 6
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Aplikacja nie uruchamia się lub od razu się zamyka

Wypróbuj inny backend graficzny, czyli inny sposób, w jaki CamCraft rysuje swoje okno. Zamknij CamCraft, kliknij prawym przyciskiem myszy jego skrót w systemie Windows, wybierz **Properties** i edytuj pole **Target**. Pozostaw ścieżkę pliku wykonywalnego w cudzysłowie i dodaj opcję po cudzysłowie zamykającym. Na przykład, zastępując ścieżkę ścieżką swojej instalacji:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Kliknij **Apply** i uruchom ten skrót. Wypróbowuj po jednym backendzie naraz:

- `--gpu-backend vulkan` używa Vulkan. Na zintegrowanej karcie graficznej AMD CamCraft i tak próbuje Vulkan przed Direct3D 12. Jeśli przy wyborze automatycznym ekran robi się czarny, zacznij od tej opcji.
- `--gpu-backend dx12` używa Direct3D 12, natywnego interfejsu graficznego systemu Windows. Karta dedykowana oraz laptop z grafiką hybrydową nadal próbują najpierw tego backendu.
- `--gpu-backend gl` używa OpenGL, jeszcze innego interfejsu graficznego, który może pomóc, gdy sterownik ma kłopoty z pozostałymi backendami.

Te opcje nie naprawiają sterownika ani nie gwarantują, że dany backend będzie działać na Twoim komputerze. Zanotuj, które z nich pozwalają pomyślnie uruchomić aplikację. Usuń opcję, aby wrócić do wyboru automatycznego. W przypadku komunikatu o błędzie z nazwą zobacz [Rozwiązywanie problemów](@/guide/reference/troubleshooting.md).

## Cały komputer się zawiesza lub na ekranie pojawia się „śnieg”

Zamrożony pulpit lub zniekształcony obraz może wskazywać na zawieszenie sterownika graficznego lub sprzętu, wywołane podczas rysowania widoku 3D przez CamCraft. To co innego niż zamknięcie się samego okna CamCraft. Na podstawie samego objawu nie da się ustalić, która część składowa jest wadliwa. Jedno zgłoszenie dotyczyło komputera stacjonarnego z procesorem Ryzen 5 i zintegrowaną grafiką Radeon; nie dowodzi ono, że każdy podobny komputer ma ten sam problem.

Przed testami zapisz swoją pracę. Wykonuj poniższe kroki po kolei, zmieniając tylko jedną rzecz naraz:

1. Zainstaluj najnowszy odpowiedni sterownik graficzny od [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) lub [NVIDIA](https://www.nvidia.com/en-us/drivers/), zgodny z Twoim sprzętem graficznym i wersją systemu Windows. Uruchom komputer ponownie i spróbuj jeszcze raz.
2. Grafika zintegrowana korzysta z głównej pamięci RAM komputera. Jeśli w BIOS-ie włączony jest profil pamięci **XMP** lub **EXPO**, spróbuj go wyłączyć, aby przeprowadzić test przy standardowych ustawieniach RAM. Zanotuj pierwotne ustawienie, aby można je było przywrócić. Jeśli płyta główna udostępnia opcję **UMA Frame Buffer Size**, punktem wyjścia jest jej zwykłe ustawienie **Auto**. Ręcznego przydziału 2–4 GB spróbuj tylko wtedy, gdy producent płyty to obsługuje i masz wystarczająco dużo pamięci RAM; dostępne opcje i odpowiednie wielkości zależą od ilości zainstalowanej pamięci RAM. To próba diagnostyczna, a nie sprawdzony sposób na zawieszanie się. Rezerwuje ona pamięć RAM dla grafiki i pozostawia mniej dla systemu Windows. Zobacz [wskazówki AMD dotyczące UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Sprawdź na stronie pomocy technicznej producenta komputera lub płyty głównej, czy jest dostępna aktualizacja BIOS-u. Postępuj zgodnie z instrukcjami tego producenta dla Twojego konkretnego modelu i nie przerywaj zasilania przez cały czas aktualizacji.
4. Porównaj temperatury procesora i układu graficznego z wartościami granicznymi producenta sprzętu. Przerwij testy, jeśli temperatury przekroczą te wartości. Sprawdź chłodzenie i skorzystaj z pomocy serwisu sprzętowego, jeśli komputer nadal działa niestabilnie.

## Testowanie samego komputera

Najpierw zapisz pracę i zamknij inne aplikacje. Testy obciążeniowe mogą zawiesić lub zrestartować niestabilny komputer. Te narzędzia programowe mają darmowe wersje do użytku osobistego; są wymienione jako możliwości diagnostyczne, a CamCraft ich nie poleca ani nie firmuje:

| Narzędzie | Co sprawdza |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testuje pamięć RAM po uruchomieniu komputera z dysku USB. Postępuj zgodnie z instrukcją przygotowania dysku USB; zapisanie obrazu testowego kasuje zawartość wybranego dysku USB. |
| [OCCT](https://www.ocbase.com/occt) | Testuje stabilność procesora, pamięci RAM i grafiki, monitorując temperatury. Uruchamiaj po jednym teście naraz. |
| [HWiNFO64](https://www.hwinfo.com/) | Pokazuje odczyty czujników sprzętowych, w tym temperatury procesora i układu graficznego; sam nie poddaje ich testom obciążeniowym. |

Zaliczony test nie dowodzi, że każda część składowa i każdy sterownik są sprawne. Zapisuj błędy i temperatury, zamiast wielokrotnie zmuszać zawieszający się komputer do przechodzenia tego samego testu.

## Co nam przesłać

Podaj **wersję** CamCraft, wersję systemu Windows, wypróbowany backend i dokładny krok, na którym wystąpił błąd. Napisz, czy zamknął się tylko CamCraft, czy cały komputer przestał reagować. Dołącz treść błędu i mały projekt, który pozwala go odtworzyć, jeśli możesz taki udostępnić.

Naciśnij **Windows+R**, wpisz `dxdiag`, naciśnij **Enter**, a następnie wybierz **Save All Information**. Raport opisuje Twój sprzęt graficzny i sterowniki. Zawiera też **PC name**. Przed udostępnieniem przeczytaj raport i usuń dane osobowe, których nie chcesz publikować.

CamCraft prowadzi plik dziennika `%APPDATA%\camcraft\camcraft.log` i wypisuje te same dane diagnostyczne w terminalu, z którego został uruchomiony. Każde uruchomienie dopisuje dane do pliku. Aby go znaleźć, naciśnij **Windows+R**, wpisz `%APPDATA%\camcraft` i naciśnij **Enter**.

Aby wypróbować inny backend graficzny, otwórz **Command Prompt** (`cmd.exe`) i uruchom poniższe polecenie, używając ścieżki do swojego pliku wykonywalnego:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Odtwórz problem i zamknij CamCraft. Przed udostępnieniem dziennika sprawdź, czy nie zawiera danych osobowych. Zawieszenie całego komputera może uniemożliwić zapisanie ostatnich komunikatów.

Wyślij raport i dostępny dziennik w [zgłoszeniu na GitHub](https://github.com/NeoTech/Camcraft/issues) lub na [Discordzie CamCraft](https://discord.gg/bBWjkAgX5). Zgłoszenia w tych miejscach mogą być publiczne.

## Windows na ARM i maszyny wirtualne

Wydanie dla systemu Windows to kompilacja x64. Windows 11 na ARM uruchamia ją przez emulację x64, co powoduje dodatkowy narzut. Maszyny wirtualne zależą też od kart graficznych i sterowników, które udostępniają systemowi Windows.

Według jednego zgłoszenia maszyna wirtualna Parallels ARM uruchomiła CamCraft z programowym rendererem, który rysuje na procesorze i działał wolniej. To zgłoszony wynik z tej konkretnej konfiguracji, a nie gwarancja zgodności z innymi maszynami wirtualnymi czy komputerami ARM. W zgłoszeniu podaj produkt do wirtualizacji, wersję systemu Windows i kartę graficzną.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).
