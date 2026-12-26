+++
title = "Инсталација"
description = "Преузмите једну датотеку за свој рачунар и инсталирајте је, корак по корак."
weight = 1
aliases = ["guide/install/"]
+++

> **Рад је у току.** Ово је пробни приказ превода, а не званична документација. Праву документацију потражите на <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Ова страница је машински превод. Још је није проверио ниједан изворни говорник. Ако се разликује од енглеске странице, тачна је енглеска страница. Радионички термини на овом језику мање су поуздани од термина на другим језицима.

CamCraft је софтвер пре верзије 1.0, намењен тестирању. Пре него што почнете да сечете метал, проверите сваки програм у симулацији своје машине и пробно га покрените у празно, са искљученим вретеном и подигнутом Z осом.

За преузимање вам није потребан GitHub налог. Отворите [најновије издање](https://github.com/NeoTech/Camcraft/releases/latest), померите се надоле до листе **Assets** и кликните на једну датотеку. Занемарите две датотеке под називом **Source code**: оне су за програмере.

## Коју датотеку да преузмем?

| Ваш рачунар | Преузмите ову датотеку | Затим |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, на пример `camcraft-0.30.0-win-x64-setup.exe` | Двапут кликните на њу и пратите инсталациони програм. |
| Mac с чипом Apple Silicon (M1 или новији) | `camcraft-<version>-macos-arm64.dmg`, на пример `camcraft-0.30.0-macos-arm64.dmg` | Отворите је и превуците CamCraft у Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, на пример `camcraft-0.30.0-linux-x86_64.AppImage`, или `.deb` на Ubuntu-у или Debian-у | Погледајте кораке за Linux у наставку. |

`<version>` означава број издања, као што је `0.30.0`. Ваша датотека има тај број у називу.

Intel Mac рачунари: још нема готовог преузимања; питајте на [Discord-у](https://discord.gg/bBWjkAgX5).

## Windows

1. Преузмите `camcraft-<version>-win-x64-setup.exe`.
2. Двапут кликните на њу. Инсталира се само за вашег корисника и не тражи администраторску лозинку.
3. Windows може да прикаже плави оквир **Windows protected your PC** (SmartScreen), јер је инсталациони програм нов и није га преузело много људи. Кликните на **More info**, затим на **Run anyway**. Покрените га само ако сте га преузели са странице издања за CamCraft.
4. Покрените **CamCraft** из менија Start.

Ако се апликација затвори при покретању, ако се слика замрзне или ако треба да пријавите проблем, погледајте [Решавање проблема на Windows-у](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Преузмите `camcraft-<version>-macos-arm64.dmg`. Намењена је за Mac рачунаре с чипом Apple Silicon (M1 или новији).
2. Отворите је и превуците `CamCraft.app` у Applications.
3. Отворите CamCraft из Applications. Ако macOS јави да не може да провери апликацију или је блокира, прво једном покушајте да је отворите. Ако имате поверења у преузету датотеку, идите на **System Settings → Privacy & Security**, померите се надоле и изаберите **Open Anyway**. Погледајте [Apple-ова упутства за прво покретање](https://support.apple.com/en-us/102445).

Издања направљена с акредитивима Developer ID потписана су и оверена (notarized). Остале верзије користе ad hoc потписивање, због чега macOS 15 или новији може да захтева горњи корак.

## Linux

AppImage (било која дистрибуција; ништа се не инсталира):

1. Преузмите `.AppImage` датотеку.
2. У менаџеру датотека кликните десним тастером на њу, изаберите **Properties**, затим **Permissions** и дозволите извршавање датотеке као програма (формулација се разликује у зависности од радног окружења). У терминалу, `chmod +x` на датотеци ради исто.
3. Двапут кликните на датотеку или је покрените из терминала.

Ubuntu или Debian: преузмите `.deb`, отворите га помоћу свог инсталатера софтвера (или га инсталирајте алатком за пакете), затим покрените **CamCraft** из менија апликација или извршите `camcraft`.

## Други формати

- **Преносиви zip за Windows:** распакујте га било где и покрените `camcraft-ui.exe`.
- **Linux DEB или RPM:** инсталирајте пакет и покрените **CamCraft** из менија апликација или извршите `camcraft`.
- **Linux TAR.GZ:** распакујте га и покрените `./camcraft-ui` из распакованог фолдера.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, затим покрените `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, затим `flatpak run io.github.NeoTech.Camcraft`. Freedesktop извршно окружење (runtime) први пут се преузима одвојено.
- **Arch Linux:** инсталирајте `pkg.tar.zst` из издања или изградите пакет по рецепту из фолдера `aur/` у репозиторијуму помоћу `makepkg -si`.
- **macOS ZIP:** распакујте га уместо да користите DMG. Апликација се покреће из `CamCraft.app/Contents/MacOS/camcraft-ui`, а алатка командне линије (`camcraft-cli`) и постпроцесор (`post`) налазе се у истом фолдеру `MacOS`. Датотека је `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` садржи контролни збир за сваку датотеку, ако желите да проверите преузету датотеку.

## Шта се налази у архивама

Преносиве архиве садрже десктоп апликацију (`camcraft-ui`), алатку командне линије (`camcraft-cli`), самостални постпроцесор (`post`) и ресурсе који су апликацији потребни: постпроцесоре, дефиниције машина, иконе, фонтове и теме. `TESTING.md` у свакој архиви наводи провере за ручно тестирање.

## Изградња из изворног кода

Потребан вам је Rust 1.95 или новији.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Командна линија је описана, с примерима који се могу покренути, у одељку [Командна линија](@/guide/automate/cli.md).

Следеће: ваш први део, у одељку [Прво покретање](@/guide/getting-started/first-run.md).

---

**Предложите измену:** [исправите превод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28sr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) или [исправите енглески текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28sr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
