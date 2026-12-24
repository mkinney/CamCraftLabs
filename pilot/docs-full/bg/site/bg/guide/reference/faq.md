+++
title = "Често задавани въпроси"
description = "Бързи отговори и къде да намерите помощ."
weight = 7
+++

> **Работата продължава.** Това е предварителна версия на превода, а не официалната документация. За истинската документация отидете на <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Тази страница е машинен превод. Все още не е проверена от носител на езика. Ако се различава от английската страница, вярна е английската.

## CamCraft не се стартира на Windows или компютърът ми замръзва. Какво да опитам?

Започнете с [Отстраняване на проблеми в Windows](@/guide/reference/windows-troubleshooting.md). Там са обяснени опциите за графичния бекенд, проверките при замръзващ компютър и какво да включите в доклада за проблем. Ако CamCraft покаже съобщение за отказ, потърсете го в [Отстраняване на проблеми](@/guide/reference/troubleshooting.md).

## Постпроцесираната ми програма изглежда грешно в онлайн визуализатор на G-код

Първо сравнете програмата с изгледа на траекторията в CamCraft. Ако изгледът на траекторията изглежда правилно, проверете настройките на програмата си за преглед, преди да съобщите за грешка в постпроцесора:

- **Режим за струг или по диаметър**: за фрезови програми изключете режима за струг/диаметър (например **Diameter Mode (Lathe)** в NC Viewer намалява наполовина стойностите по X и изкривява дъгите).
- **Мерни единици**: задайте в програмата за преглед мерни единици (`mm` или `inch`), съответстващи на изхода от постпроцесора.
- **Режим за центъра на дъгите**: задайте `G90.1` (абсолютен) или `G91.1` (инкрементален) според това, което извежда постпроцесорът.

Ако програмата все още изглежда грешно след проверката на тези настройки, включете в доклада за грешка името на постпроцесора, файла на проекта и генерирания от постпроцесора G-код.

<a id="support-camcraft"></a>

## Подкрепете CamCraft

Подкрепете CamCraft чрез [GitHub Sponsors](https://github.com/sponsors/NeoTech) или направете [дарение в Ko-fi](https://ko-fi.com/camcraft).

---

**Предложете промяна:** [поправете превода](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28bg%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) или [поправете английския текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28bg%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
