+++
title = "Поширені запитання"
description = "Короткі відповіді та де знайти допомогу."
weight = 7
+++

> **Робота триває.** Це попередній перегляд перекладу, а не офіційна документація. Справжня документація — за адресою <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Ця сторінка — машинний переклад. Носій мови його ще не перевіряв. Якщо вона відрізняється від англійської сторінки, правильною є англійська.

## CamCraft не запускається у Windows або мій ПК зависає. Що спробувати?

Почніть із розділу [Усунення несправностей у Windows](@/guide/reference/windows-troubleshooting.md). У ньому пояснено варіанти графічного бекенду, перевірки для ПК, що зависає, і що додати до звіту про проблему. Якщо CamCraft показує повідомлення про відмову, знайдіть його в розділі [Усунення несправностей](@/guide/reference/troubleshooting.md).

## Моя програма після постпроцесора виглядає неправильно в онлайн-переглядачі G-коду

Спочатку порівняйте програму з виглядом траєкторії інструмента в CamCraft. Якщо траєкторія виглядає правильно, перевірте налаштування переглядача, перш ніж повідомляти про помилку постпроцесора:

- **Токарний режим або режим діаметрів**: для фрезерних програм вимкніть токарний режим чи режим діаметрів (наприклад, **Diameter Mode (Lathe)** у NC Viewer ділить значення X навпіл і спотворює дуги).
- **Одиниці**: узгодьте одиниці переглядача (`mm` або `inch`) з тим, що виводить ваш постпроцесор.
- **Режим центра дуги**: узгодьте `G90.1` (абсолютний) або `G91.1` (інкрементний) з тим, що видає постпроцесор.

Якщо після перевірки цих налаштувань програма все ще виглядає неправильно, додайте до звіту про помилку назву постпроцесора, файл проєкту та G-код, виведений постпроцесором.

<a id="support-camcraft"></a>

## Підтримайте CamCraft

Підтримайте CamCraft через [GitHub Sponsors](https://github.com/sponsors/NeoTech) або зробіть [пожертву на Ko-fi](https://ko-fi.com/camcraft).

---

**Запропонувати зміну:** [виправити переклад](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28uk%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=uk&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) або [виправити англійський текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28uk%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=uk&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
