+++
title = "Инсталиране"
description = "Изтеглете единствения файл за вашия компютър и го инсталирайте стъпка по стъпка."
weight = 1
aliases = ["guide/install/"]
+++

> **Работата продължава.** Това е предварителна версия на превода, а не официалната документация. За истинската документация отидете на <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Тази страница е машинен превод. Все още не е проверена от носител на езика. Ако се различава от английската страница, вярна е английската.

CamCraft е софтуер във версия преди 1.0, предназначен за тестване. Преди да режете метал, проверете всяка програма в собствената симулация на вашата машина и я изпълнете пробно на празен ход (dry run) с изключен шпиндел и повдигната ос Z.

За изтеглянето не е нужен акаунт в GitHub. Отворете [последното издание](https://github.com/NeoTech/Camcraft/releases/latest), превъртете надолу до списъка **Assets** и щракнете върху един файл. Пренебрегнете двата файла с име **Source code**: те са за програмисти.

## Кой файл да изтегля?

| Вашият компютър | Изтеглете този файл | След това |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, например `camcraft-0.30.0-win-x64-setup.exe` | Щракнете двукратно върху него и следвайте инсталатора. |
| Mac с Apple Silicon (M1 или по-нов) | `camcraft-<version>-macos-arm64.dmg`, например `camcraft-0.30.0-macos-arm64.dmg` | Отворете го и плъзнете CamCraft в Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, например `camcraft-0.30.0-linux-x86_64.AppImage`, или `.deb` за Ubuntu или Debian | Вижте стъпките за Linux по-долу. |

`<version>` означава номера на изданието, например `0.30.0`. В името на вашия файл стои самият номер.

Mac с Intel: все още няма готов файл за изтегляне; попитайте в [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Изтеглете `camcraft-<version>-win-x64-setup.exe`.
2. Щракнете двукратно върху него. Инсталира се само за вашия потребител и не иска администраторска парола.
3. Windows може да покаже син прозорец **Windows protected your PC** (SmartScreen), защото инсталаторът е нов и не е изтеглян масово. Щракнете върху **More info**, после върху **Run anyway**. Стартирайте го само ако сте го изтеглили от страницата с изданията на CamCraft.
4. Стартирайте **CamCraft** от менюто „Старт“.

Ако приложението се затваря при стартиране, екранът замръзва или трябва да съобщите за проблем, вижте [Отстраняване на проблеми в Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Изтеглете `camcraft-<version>-macos-arm64.dmg`. Той е за Mac с Apple Silicon (M1 или по-нов).
2. Отворете го и плъзнете `CamCraft.app` в Applications.
3. Отворете CamCraft от Applications. Ако macOS съобщи, че не може да провери приложението, или го блокира, първо опитайте веднъж да го отворите. Ако имате доверие на изтегления файл, отидете в **System Settings → Privacy & Security**, превъртете надолу и изберете **Open Anyway**. Вижте [указанията на Apple за първо стартиране](https://support.apple.com/en-us/102445).

Изданията, компилирани с идентификационни данни Developer ID, са подписани и нотаризирани. Другите компилации използват ad hoc подписване и затова macOS 15 или по-нова версия може да поиска горната стъпка.

## Linux

AppImage (за всяка дистрибуция; нищо не се инсталира):

1. Изтеглете файла `.AppImage`.
2. Във файловия мениджър щракнете с десния бутон върху него, изберете **Properties**, после **Permissions** и разрешете изпълнението на файла като програма (формулировката е различна в различните работни среди). В терминал командата `chmod +x`, приложена към файла, прави същото.
3. Щракнете двукратно върху файла или го стартирайте от терминала.

Ubuntu или Debian: изтеглете `.deb`, отворете го с инсталатора на софтуер (или го инсталирайте с инструмента си за пакети), после стартирайте **CamCraft** от менюто с приложения или изпълнете `camcraft`.

## Други формати

- **Преносим zip за Windows:** разархивирайте го където и да е и стартирайте `camcraft-ui.exe`.
- **DEB или RPM за Linux:** инсталирайте пакета и стартирайте **CamCraft** от менюто с приложения или изпълнете `camcraft`.
- **TAR.GZ за Linux:** разархивирайте го и изпълнете `./camcraft-ui` от разархивираната папка.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, после изпълнете `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, после `flatpak run io.github.NeoTech.Camcraft`. Средата за изпълнение Freedesktop се изтегля отделно първия път.
- **Arch Linux:** инсталирайте `pkg.tar.zst` от изданието или компилирайте рецептата в папката `aur/` на хранилището с `makepkg -si`.
- **ZIP за macOS:** разархивирайте го, вместо да използвате DMG. Приложението се стартира от `CamCraft.app/Contents/MacOS/camcraft-ui`, а инструментът за команден ред (`camcraft-cli`) и постпроцесорът (`post`) се намират в същата папка `MacOS`. Файлът е `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` съдържа контролна сума за всеки файл, ако искате да проверите изтегленото.

## Какво има в архивите

Преносимите архиви съдържат настолното приложение (`camcraft-ui`), инструмента за команден ред (`camcraft-cli`), самостоятелния постпроцесор (`post`) и ресурсите, нужни на приложението: постпроцесори, дефиниции на машини, икони, шрифтове и теми. `TESTING.md` във всеки архив изброява проверките за ръчно тестване.

## Компилиране от изходния код

Нужен ви е Rust 1.95 или по-нов.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Командният ред е описан, с изпълними примери, в [Команден ред](@/guide/automate/cli.md).

Следва: вашият първи детайл, в [Първо стартиране](@/guide/getting-started/first-run.md).

---

**Предложете промяна:** [поправете превода](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28bg%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) или [поправете английския текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28bg%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
