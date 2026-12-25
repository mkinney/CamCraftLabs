+++
title = "Руководство пользователя"
description = "Установите CamCraft, настройте задание, добавьте операции и выведите G-код через постпроцессор."
sort_by = "weight"
weight = 1
+++

> **Работа не завершена.** Это предварительный вариант перевода, а не официальная документация. Настоящая документация находится по адресу <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>.

> Эта страница переведена машинным способом. Носитель языка её пока не проверял. Если она расходится с английской страницей, верна английская.

Начните здесь: [Установка программы](@/guide/getting-started/install.md) → [Первый запуск](@/guide/getting-started/first-run.md) → [Установы](@/guide/set-up/setups.md) → [Операции](@/guide/operations/_index.md) → [Проверка](@/guide/check-and-post/_index.md) → [Постпроцессор](@/guide/check-and-post/posting.md).

Вы новичок в ЧПУ или не знаете, какой файл или постпроцессор вам нужен? Сначала прочитайте раздел [От модели к станку](@/guide/model-to-machine.md). В нём показаны пять шагов от CAD до станка и объясняется, чем файл станка отличается от постпроцессора.

Разделы ниже проходят весь путь задания от первой модели до управляющей программы. Чтобы найти нужный этап задания или справочную страницу, пользуйтесь навигацией руководства.

Раздел [Основы CAM](@/guide/fundamentals/_index.md) объясняет принципы обработки, лежащие в основе этих шагов: подачи и скорости резания, инструмент, стратегию, жёсткость, стружку, качество поверхности, отладку на станке и постпроцессоры.

Готовые порядки действий для типовых задач (фрезерование плоскости, обработка в прямой угол за два установа, карманы, отверстия, токарная обработка, повторный вывод через постпроцессор) см. в разделе [Типовые рабочие процессы](@/guide/getting-started/workflows.md).

Раздел [Инструмент и библиотеки инструмента](@/guide/set-up/tools.md) описывает создание инструмента, держатели инструмента, модульные корпуса, номера в системе ЧПУ, а также импорт и экспорт библиотек.

Раздел [Использование ИИ с CamCraft](@/guide/automate/ai.md) объясняет настройку провайдера, работу внешних агентов, разобранные примеры задач CAM, отмену хода ИИ и подтверждение вывода через постпроцессор.

[Глоссарий](@/guide/reference/glossary.md) определяет термины, которые использует CamCraft, например установ, смещение нуля, устаревшие данные, зарез и отказ, и даёт для каждого ссылку на его страницу.

Раздел [Многоосевая обработка](@/guide/multi-axis/_index.md) охватывает индексную обработку 3+1 и 3+2, непрерывную 4-осевую, одновременную 5-осевую, TCP и соответствующие проверки.

Не можете разобраться с сообщением? См. раздел [Устранение неполадок](@/guide/reference/troubleshooting.md).

Хотите поддержать проект? См. [раздел о поддержке CamCraft](@/guide/reference/faq.md#support-camcraft) в FAQ.

---

**Предложить изменение:** [исправить перевод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2F_index.md%20%28ru%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=ru&commit=41717ed7a4a3faea54854d6e4b8d6e8b4a468dc1) или [исправить английский текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2F_index.md%20%28ru%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=ru&commit=41717ed7a4a3faea54854d6e4b8d6e8b4a468dc1).
