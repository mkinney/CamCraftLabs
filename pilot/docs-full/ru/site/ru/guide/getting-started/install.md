+++
title = "Установка"
description = "Скачайте один файл для своего компьютера и установите программу по шагам."
weight = 1
aliases = ["guide/install/"]
+++

> **Работа не завершена.** Это предварительный вариант перевода, а не официальная документация. Настоящая документация находится по адресу <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Эта страница переведена машинным способом. Носитель языка её пока не проверял. Если она расходится с английской страницей, верна английская.

CamCraft — это программа версии до 1.0, предназначенная для тестирования. Прежде чем резать металл, проверьте каждую программу в собственной симуляции вашего станка и выполните пробный прогон с выключенным шпинделем и поднятой осью Z.

Для скачивания учётная запись GitHub не нужна. Откройте [последний выпуск](https://github.com/NeoTech/Camcraft/releases/latest), прокрутите вниз до списка **Assets** и нажмите на один файл. Два файла с названием **Source code** не трогайте: они для программистов.

## Какой файл скачать?

| Ваш компьютер | Скачайте этот файл | Затем |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, например `camcraft-0.30.0-win-x64-setup.exe` | Запустите его двойным щелчком и следуйте указаниям установщика. |
| Mac с Apple Silicon (M1 или новее) | `camcraft-<version>-macos-arm64.dmg`, например `camcraft-0.30.0-macos-arm64.dmg` | Откройте его и перетащите CamCraft в Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, например `camcraft-0.30.0-linux-x86_64.AppImage`, или `.deb` в Ubuntu или Debian | См. шаги для Linux ниже. |

`<version>` обозначает номер выпуска, например `0.30.0`. В имени вашего файла стоит этот номер.

Mac с процессорами Intel: готовой сборки для скачивания пока нет; спросите в [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Скачайте `camcraft-<version>-win-x64-setup.exe`.
2. Дважды щёлкните по нему. Программа устанавливается только для вашего пользователя и не запрашивает пароль администратора.
3. Windows может показать синее окно **Windows protected your PC** (SmartScreen), потому что установщик новый и его ещё мало скачивали. Нажмите **More info**, затем **Run anyway**. Запускайте его, только если вы скачали его со страницы выпусков CamCraft.
4. Запустите **CamCraft** из меню «Пуск».

Если приложение закрывается при запуске, изображение зависает или вам нужно сообщить о проблеме, см. [устранение неполадок в Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Скачайте `camcraft-<version>-macos-arm64.dmg`. Этот файл предназначен для Mac с Apple Silicon (M1 или новее).
2. Откройте его и перетащите `CamCraft.app` в Applications.
3. Откройте CamCraft из Applications. Если macOS сообщает, что не может проверить приложение, или блокирует его, сначала один раз попробуйте открыть приложение. Если вы доверяете скачанному файлу, перейдите в **System Settings → Privacy & Security**, прокрутите вниз и выберите **Open Anyway**. См. [инструкции Apple по первому запуску](https://support.apple.com/en-us/102445).

Выпуски, собранные с учётными данными Developer ID, подписаны и нотаризованы. В остальных сборках используется подпись ad hoc, поэтому macOS 15 или новее может потребовать выполнить описанный выше шаг.

## Linux

AppImage (любой дистрибутив; ничего не устанавливается):

1. Скачайте файл `.AppImage`.
2. В файловом менеджере щёлкните по нему правой кнопкой, выберите **Properties**, затем **Permissions** и разрешите выполнение файла как программы (формулировка зависит от среды рабочего стола). В терминале команда `chmod +x` для этого файла делает то же самое.
3. Дважды щёлкните по файлу или запустите его из терминала.

Ubuntu или Debian: скачайте `.deb`, откройте его в установщике программ (или установите с помощью инструмента управления пакетами), затем запустите **CamCraft** из меню приложений или выполните `camcraft`.

## Другие форматы

- **Переносимый zip для Windows:** распакуйте его в любое место и запустите `camcraft-ui.exe`.
- **Linux DEB или RPM:** установите пакет и запустите **CamCraft** из меню приложений или выполните `camcraft`.
- **Linux TAR.GZ:** распакуйте архив и запустите `./camcraft-ui` из распакованной папки.
- **Snap:** выполните `sudo snap install --dangerous ./camcraft-*.snap`, затем `camcraft`.
- **Flatpak:** выполните `flatpak install --user ./camcraft-*.flatpak`, затем `flatpak run io.github.NeoTech.Camcraft`. Среда выполнения Freedesktop в первый раз скачивается отдельно.
- **Arch Linux:** установите `pkg.tar.zst` из выпуска или соберите пакет по рецепту из папки `aur/` репозитория командой `makepkg -si`.
- **ZIP для macOS:** распакуйте его вместо использования DMG. Приложение запускается из `CamCraft.app/Contents/MacOS/camcraft-ui`, а инструмент командной строки (`camcraft-cli`) и постпроцессор (`post`) лежат в той же папке `MacOS`. Имя файла: `camcraft-<version>-macos-arm64.zip`.
- В `SHA256SUMS.txt` указана контрольная сумма каждого файла на случай, если вы хотите проверить скачанное.

## Что находится в архивах

Переносимые архивы содержат настольное приложение (`camcraft-ui`), инструмент командной строки (`camcraft-cli`), автономный постпроцессор (`post`) и нужные приложению ресурсы: постпроцессоры, определения станков, значки, шрифты и темы. В файле `TESTING.md` в каждом архиве перечислены проверки для ручного тестирования.

## Сборка из исходного кода

Нужен Rust 1.95 или новее.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Командная строка описана, с примерами, которые можно выполнить, в разделе [Командная строка](@/guide/automate/cli.md).

Далее: ваша первая деталь, в разделе [Первый запуск](@/guide/getting-started/first-run.md).

---

**Предложить изменение:** [исправить перевод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ru%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ru&commit=41717ed7a4a3faea54854d6e4b8d6e8b4a468dc1) или [исправить английский текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ru%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ru&commit=41717ed7a4a3faea54854d6e4b8d6e8b4a468dc1).
