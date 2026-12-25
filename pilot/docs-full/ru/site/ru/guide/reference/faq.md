+++
title = "Частые вопросы"
description = "Краткие ответы и где найти помощь."
weight = 7
+++

> **Работа не завершена.** Это предварительный вариант перевода, а не официальная документация. Настоящая документация находится по адресу <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Эта страница переведена машинным способом. Носитель языка её пока не проверял. Если она расходится с английской страницей, верна английская.

## CamCraft не запускается в Windows или мой компьютер зависает. Что попробовать?

Начните со страницы [Устранение неполадок в Windows](@/guide/reference/windows-troubleshooting.md). На ней описаны варианты графического бэкенда, проверки для зависающего компьютера и то, что следует включить в отчёт о проблеме. Если CamCraft показывает сообщение об отказе, найдите его на странице [Устранение неполадок](@/guide/reference/troubleshooting.md).

## Моя программа после постпроцессора выглядит неправильно в онлайн-просмотрщике G-code

Сначала сравните программу с отображением траектории в CamCraft. Если траектория выглядит правильно, проверьте настройки просмотрщика, прежде чем сообщать об ошибке постпроцессора:

- **Токарный режим или режим диаметра**: для программ фрезерования отключите токарный режим и режим диаметра (например, **Diameter Mode (Lathe)** в NC Viewer уменьшает значения X вдвое и искажает дуги).
- **Единицы измерения**: единицы в просмотрщике (`mm` или `inch`) должны соответствовать выходным данным вашего постпроцессора.
- **Режим центра дуги**: задайте `G90.1` (абсолютный) или `G91.1` (инкрементный) в соответствии с тем, что выдаёт постпроцессор.

Если после проверки этих настроек программа всё ещё выглядит неправильно, приложите к отчёту об ошибке название постпроцессора, файл проекта и G-code, выданный постпроцессором.

<a id="support-camcraft"></a>

## Поддержите CamCraft

Поддержите CamCraft через [GitHub Sponsors](https://github.com/sponsors/NeoTech) или сделайте [пожертвование на Ko-fi](https://ko-fi.com/camcraft).

---

**Предложить изменение:** [исправить перевод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ru%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ru&commit=41717ed7a4a3faea54854d6e4b8d6e8b4a468dc1) или [исправить английский текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ru%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ru&commit=41717ed7a4a3faea54854d6e4b8d6e8b4a468dc1).
