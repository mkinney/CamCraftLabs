+++
title = "Instalacja"
description = "Pobierz jeden plik przeznaczony dla Twojego komputera i zainstaluj go krok po kroku."
weight = 1
aliases = ["guide/install/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

CamCraft to oprogramowanie w wersji wcześniejszej niż 1.0, przeznaczone do testów. Zanim zaczniesz skrawać metal, sprawdź każdy program w symulacji dostępnej w samej maszynie i wykonaj przebieg próbny z wyłączonym wrzecionem i podniesioną osią Z.

Do pobrania nie jest potrzebne konto GitHub. Otwórz [najnowsze wydanie](https://github.com/NeoTech/Camcraft/releases/latest), przewiń w dół do listy **Assets** i kliknij jeden plik. Pomiń dwa pliki o nazwie **Source code**: są przeznaczone dla programistów.

## Który plik pobrać?

| Twój komputer | Pobierz ten plik | Następnie |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, na przykład `camcraft-0.30.0-win-x64-setup.exe` | Kliknij go dwukrotnie i postępuj zgodnie ze wskazówkami instalatora. |
| Mac z układem Apple Silicon (M1 lub nowszy) | `camcraft-<version>-macos-arm64.dmg`, na przykład `camcraft-0.30.0-macos-arm64.dmg` | Otwórz go i przeciągnij CamCraft do folderu Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, na przykład `camcraft-0.30.0-linux-x86_64.AppImage`, albo `.deb` w systemie Ubuntu lub Debian | Zobacz poniżej instrukcje dla systemu Linux. |

`<version>` oznacza numer wydania, na przykład `0.30.0`. Twój plik ma ten numer w nazwie.

Komputery Mac z procesorem Intel: nie ma jeszcze gotowego pliku do pobrania; zapytaj na [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Pobierz `camcraft-<version>-win-x64-setup.exe`.
2. Kliknij go dwukrotnie. Instaluje się tylko dla Twojego użytkownika i nie prosi o hasło administratora.
3. System Windows może pokazać niebieskie okno **Windows protected your PC** (SmartScreen), ponieważ instalator jest nowy i rzadko pobierany. Kliknij **More info**, a potem **Run anyway**. Uruchom go tylko wtedy, gdy został pobrany ze strony wydań CamCraft.
4. Uruchom **CamCraft** z menu Start.

Jeśli aplikacja zamyka się przy uruchamianiu, obraz się zawiesza lub chcesz zgłosić problem, zobacz [Rozwiązywanie problemów w systemie Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Pobierz `camcraft-<version>-macos-arm64.dmg`. Ten plik jest przeznaczony dla komputerów Mac z układem Apple Silicon (M1 lub nowszy).
2. Otwórz go i przeciągnij `CamCraft.app` do folderu Applications.
3. Otwórz CamCraft z folderu Applications. Jeśli macOS informuje, że nie może sprawdzić aplikacji, lub ją blokuje, najpierw spróbuj raz ją otworzyć. Jeśli ufasz pobranemu plikowi, przejdź do **System Settings → Privacy & Security**, przewiń w dół i wybierz **Open Anyway**. Zobacz [instrukcje Apple dotyczące pierwszego uruchomienia](https://support.apple.com/en-us/102445).

Wydania zbudowane z poświadczeniami Developer ID są podpisane i notaryzowane. Pozostałe kompilacje mają podpis ad hoc, dlatego macOS 15 lub nowszy może wymagać powyższego kroku.

## Linux

AppImage (dowolna dystrybucja; nic nie jest instalowane):

1. Pobierz plik `.AppImage`.
2. W menedżerze plików kliknij go prawym przyciskiem, wybierz **Properties**, potem **Permissions** i zezwól na wykonywanie pliku jako programu (nazwy opcji różnią się zależnie od środowiska graficznego). W terminalu to samo zrobi polecenie `chmod +x` wykonane na tym pliku.
3. Kliknij plik dwukrotnie albo uruchom go z terminala.

Ubuntu lub Debian: pobierz `.deb`, otwórz go w instalatorze oprogramowania (albo zainstaluj swoim narzędziem do obsługi pakietów), a potem uruchom **CamCraft** z menu aplikacji lub wpisz `camcraft`.

## Inne formaty

- **Przenośne archiwum ZIP dla Windows:** rozpakuj je w dowolnym miejscu i uruchom `camcraft-ui.exe`.
- **Linux, DEB lub RPM:** zainstaluj pakiet i uruchom **CamCraft** z menu aplikacji lub wpisz `camcraft`.
- **Linux TAR.GZ:** rozpakuj archiwum i uruchom `./camcraft-ui` z rozpakowanego folderu.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, a potem uruchom `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, a potem `flatpak run io.github.NeoTech.Camcraft`. Środowisko uruchomieniowe Freedesktop jest za pierwszym razem pobierane osobno.
- **Arch Linux:** zainstaluj `pkg.tar.zst` z wydania albo zbuduj przepis z folderu `aur/` w repozytorium poleceniem `makepkg -si`.
- **ZIP dla macOS:** rozpakuj to archiwum, zamiast korzystać z pliku DMG. Aplikacja uruchamia się z `CamCraft.app/Contents/MacOS/camcraft-ui`, a narzędzie wiersza poleceń (`camcraft-cli`) i postprocesor (`post`) znajdują się w tym samym folderze `MacOS`. Ten plik to `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` zawiera sumę kontrolną każdego pliku, jeśli chcesz zweryfikować pobrany plik.

## Co zawierają archiwa

Archiwa przenośne zawierają aplikację desktopową (`camcraft-ui`), narzędzie wiersza poleceń (`camcraft-cli`), samodzielny postprocesor (`post`) oraz zasoby potrzebne aplikacji: postprocesory, definicje maszyn, ikony, czcionki i motywy. Plik `TESTING.md` w każdym archiwum zawiera listę testów do wykonania ręcznie.

## Budowanie ze źródeł

Potrzebny jest Rust 1.95 lub nowszy.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Wiersz poleceń jest opisany, wraz z przykładami gotowymi do uruchomienia, w rozdziale [Wiersz poleceń](@/guide/automate/cli.md).

Dalej: Twoja pierwsza część, w rozdziale [Pierwsze uruchomienie](@/guide/getting-started/first-run.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
