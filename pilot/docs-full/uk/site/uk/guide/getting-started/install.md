+++
title = "Встановлення"
description = "Завантажте один файл для свого комп’ютера та встановіть його крок за кроком."
weight = 1
aliases = ["guide/install/"]
+++

> **Робота триває.** Це попередній перегляд перекладу, а не офіційна документація. Справжня документація — за адресою <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Ця сторінка — машинний переклад. Носій мови його ще не перевіряв. Якщо вона відрізняється від англійської сторінки, правильною є англійська.

CamCraft — це програмне забезпечення версії до 1.0, призначене для тестування. Перед різанням металу перевірте кожну програму у власній симуляції свого верстата та виконайте холостий прогін із вимкненим шпинделем і піднятою віссю Z.

Щоб завантажити, обліковий запис GitHub не потрібен. Відкрийте [останній випуск](https://github.com/NeoTech/Camcraft/releases/latest), прокрутіть униз до списку **Assets** і клацніть один файл. Не зважайте на два файли з назвою **Source code**: вони для програмістів.

## Який файл завантажувати?

| Ваш комп’ютер | Завантажте цей файл | Далі |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, наприклад `camcraft-0.30.0-win-x64-setup.exe` | Двічі клацніть його та виконуйте вказівки інсталятора. |
| Mac з Apple Silicon (M1 або новіший) | `camcraft-<version>-macos-arm64.dmg`, наприклад `camcraft-0.30.0-macos-arm64.dmg` | Відкрийте його та перетягніть CamCraft в Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, наприклад `camcraft-0.30.0-linux-x86_64.AppImage`, або `.deb` в Ubuntu чи Debian | Див. кроки для Linux нижче. |

`<version>` означає номер випуску, наприклад `0.30.0`. У назві вашого файлу є цей номер.

Комп’ютери Mac з Intel: готового файлу для завантаження поки немає; запитайте в [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Завантажте `camcraft-<version>-win-x64-setup.exe`.
2. Двічі клацніть його. Програма встановлюється лише для вашого користувача й не запитує пароль адміністратора.
3. Windows може показати синє вікно **Windows protected your PC** (SmartScreen), тому що інсталятор новий і його завантажували небагато разів. Клацніть **More info**, потім **Run anyway**. Запускайте його, лише якщо ви завантажили його зі сторінки випусків CamCraft.
4. Запустіть **CamCraft** з меню «Пуск».

Якщо застосунок закривається під час запуску, зображення на екрані завмирає або вам потрібно повідомити про проблему, див. [усунення несправностей у Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Завантажте `camcraft-<version>-macos-arm64.dmg`. Цей файл призначений для комп’ютерів Mac з Apple Silicon (M1 або новіших).
2. Відкрийте його та перетягніть `CamCraft.app` в Applications.
3. Відкрийте CamCraft із Applications. Якщо macOS повідомляє, що не може перевірити застосунок, або блокує його, спочатку спробуйте один раз відкрити застосунок. Якщо ви довіряєте завантаженому файлу, перейдіть до **System Settings → Privacy & Security**, прокрутіть униз і виберіть **Open Anyway**. Див. [інструкції Apple щодо першого запуску](https://support.apple.com/en-us/102445).

Випуски, зібрані з обліковими даними Developer ID, підписані та нотаризовані. Інші збірки мають спеціальний (ad hoc) підпис, тому macOS 15 або новіша може вимагати крок, описаний вище.

## Linux

AppImage (будь-який дистрибутив; нічого не встановлюється):

1. Завантажте файл `.AppImage`.
2. У файловому менеджері клацніть його правою кнопкою, виберіть **Properties**, потім **Permissions** і дозвольте виконувати файл як програму (формулювання залежить від стільничного середовища). У терміналі команда `chmod +x` для цього файлу робить те саме.
3. Двічі клацніть файл або запустіть його з термінала.

Ubuntu або Debian: завантажте `.deb`, відкрийте його в інсталяторі програм (або встановіть за допомогою інструмента керування пакунками), потім запустіть **CamCraft** з меню застосунків або виконайте `camcraft`.

## Інші формати

- **Портативний zip для Windows:** розпакуйте його будь-куди й запустіть `camcraft-ui.exe`.
- **Linux DEB або RPM:** встановіть пакунок і запустіть **CamCraft** з меню застосунків або виконайте `camcraft`.
- **Linux TAR.GZ:** розпакуйте архів і запустіть `./camcraft-ui` з розпакованої теки.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, потім виконайте `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, потім `flatpak run io.github.NeoTech.Camcraft`. Середовище виконання Freedesktop першого разу завантажується окремо.
- **Arch Linux:** встановіть `pkg.tar.zst` з випуску або зберіть за рецептом у теці `aur/` репозиторію командою `makepkg -si`.
- **macOS ZIP:** розпакуйте його замість використання DMG. Застосунок запускається з `CamCraft.app/Contents/MacOS/camcraft-ui`, а інструмент командного рядка (`camcraft-cli`) і постпроцесор (`post`) лежать у тій самій теці `MacOS`. Файл називається `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` містить контрольну суму кожного файлу, якщо ви хочете перевірити завантажене.

## Що є в архівах

Портативні архіви містять настільний застосунок (`camcraft-ui`), інструмент командного рядка (`camcraft-cli`), окремий постпроцесор (`post`) і потрібні застосунку ресурси: постпроцесори, визначення верстатів, значки, шрифти й теми. `TESTING.md` у кожному архіві містить перелік ручних перевірок.

## Збирання з вихідного коду

Потрібен Rust 1.95 або новіший.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Командний рядок описано, з прикладами, які можна виконати, у розділі [Командний рядок](@/guide/automate/cli.md).

Далі: ваша перша деталь у розділі [Перший запуск](@/guide/getting-started/first-run.md).

---

**Запропонувати зміну:** [виправити переклад](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28uk%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=uk&commit=c39e07785e426121553c175251da5c02a643dd0c) або [виправити англійський текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28uk%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=uk&commit=c39e07785e426121553c175251da5c02a643dd0c).
