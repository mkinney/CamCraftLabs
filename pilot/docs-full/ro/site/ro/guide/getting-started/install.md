+++
title = "Instalare"
description = "Descărcați singurul fișier necesar pentru calculatorul dumneavoastră și instalați-l, pas cu pas."
weight = 1
aliases = ["guide/install/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

CamCraft este un software pre-1.0, destinat testării. Înainte de așchierea metalului, verificați fiecare program în simularea proprie a mașinii și faceți o rulare de probă cu arborele principal oprit și cu Z ridicat.

Nu aveți nevoie de un cont GitHub pentru descărcare. Deschideți [cea mai recentă versiune](https://github.com/NeoTech/Camcraft/releases/latest), derulați în jos până la lista **Assets** și faceți clic pe un singur fișier. Ignorați cele două fișiere numite **Source code**: sunt destinate programatorilor.

## Ce fișier descarc?

| Calculatorul dumneavoastră | Descărcați acest fișier | Apoi |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, de exemplu `camcraft-0.30.0-win-x64-setup.exe` | Faceți dublu clic pe el și urmați programul de instalare. |
| Mac cu Apple Silicon (M1 sau mai nou) | `camcraft-<version>-macos-arm64.dmg`, de exemplu `camcraft-0.30.0-macos-arm64.dmg` | Deschideți-l și trageți CamCraft în Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, de exemplu `camcraft-0.30.0-linux-x86_64.AppImage`, sau `.deb` pe Ubuntu ori Debian | Vedeți pașii pentru Linux de mai jos. |

`<version>` reprezintă numărul versiunii, de exemplu `0.30.0`. Fișierul dumneavoastră are acest număr în nume.

Mac-uri cu Intel: nu există încă o descărcare gata pregătită; întrebați pe [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Descărcați `camcraft-<version>-win-x64-setup.exe`.
2. Faceți dublu clic pe el. Se instalează numai pentru utilizatorul dumneavoastră și nu cere o parolă de administrator.
3. Windows poate afișa o casetă albastră **Windows protected your PC** (SmartScreen), deoarece programul de instalare este nou și nu a fost descărcat de multe ori. Faceți clic pe **More info**, apoi pe **Run anyway**. Rulați-l numai dacă l-ați descărcat de pe pagina de versiuni CamCraft.
4. Porniți **CamCraft** din meniul Start.

Dacă aplicația se închide la pornire, afișajul îngheață sau trebuie să raportați o problemă, vedeți [Depanare în Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Descărcați `camcraft-<version>-macos-arm64.dmg`. Este destinat Mac-urilor cu Apple Silicon (M1 sau mai nou).
2. Deschideți-l și trageți `CamCraft.app` în Applications.
3. Deschideți CamCraft din Applications. Dacă macOS spune că nu poate verifica aplicația sau o blochează, încercați mai întâi să deschideți aplicația o dată. Dacă aveți încredere în fișierul descărcat, mergeți la **System Settings → Privacy & Security**, derulați în jos și alegeți **Open Anyway**. Vedeți [instrucțiunile Apple pentru prima lansare](https://support.apple.com/en-us/102445).

Versiunile construite cu datele de autentificare Developer ID sunt semnate și notarizate. Celelalte versiuni folosesc semnare ad hoc, motiv pentru care macOS 15 sau mai nou poate cere pasul de mai sus.

## Linux

AppImage (orice distribuție; nu se instalează nimic):

1. Descărcați fișierul `.AppImage`.
2. În managerul de fișiere, faceți clic dreapta pe el, alegeți **Properties**, apoi **Permissions** și permiteți executarea fișierului ca program (formularea diferă în funcție de mediul desktop). Într-un terminal, `chmod +x` aplicat fișierului face același lucru.
3. Faceți dublu clic pe fișier sau rulați-l din terminal.

Ubuntu sau Debian: descărcați `.deb`, deschideți-l cu programul de instalare a aplicațiilor (sau instalați-l cu instrumentul de gestionare a pachetelor), apoi porniți **CamCraft** din meniul de aplicații sau rulați `camcraft`.

## Alte formate

- **Arhivă zip portabilă pentru Windows:** dezarhivați-o oriunde și rulați `camcraft-ui.exe`.
- **Linux DEB sau RPM:** instalați pachetul și porniți **CamCraft** din meniul de aplicații sau rulați `camcraft`.
- **Linux TAR.GZ:** extrageți arhiva și rulați `./camcraft-ui` din folderul extras.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, apoi rulați `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, apoi `flatpak run io.github.NeoTech.Camcraft`. Mediul de rulare Freedesktop se descarcă separat prima dată.
- **Arch Linux:** instalați `pkg.tar.zst` din versiunea publicată sau construiți rețeta din folderul `aur/` al depozitului cu `makepkg -si`.
- **macOS ZIP:** extrageți arhiva în loc să folosiți fișierul DMG. Aplicația rulează din `CamCraft.app/Contents/MacOS/camcraft-ui`, iar instrumentul în linie de comandă (`camcraft-cli`) și post-procesorul (`post`) se află în același folder `MacOS`. Fișierul este `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` conține o sumă de control pentru fiecare fișier, dacă doriți să verificați o descărcare.

## Ce conțin arhivele

Arhivele portabile conțin aplicația desktop (`camcraft-ui`), instrumentul în linie de comandă (`camcraft-cli`), post-procesorul independent (`post`) și resursele de care are nevoie aplicația: post-procesoare, definiții de mașini, pictograme, fonturi și teme. `TESTING.md` din fiecare arhivă conține lista verificărilor pentru testare manuală.

## Construirea din codul sursă

Aveți nevoie de Rust 1.95 sau mai nou.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Linia de comandă este descrisă, cu exemple care pot fi rulate, în [Linia de comandă](@/guide/automate/cli.md).

Urmează: prima dumneavoastră piesă, în [Prima rulare](@/guide/getting-started/first-run.md).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
