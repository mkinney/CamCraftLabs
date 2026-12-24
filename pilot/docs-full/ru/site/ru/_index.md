+++
title = "CamCraft"
sort_by = "weight"
template = "index.html"
+++

> **Работа не завершена.** Это предварительный вариант перевода, а не официальная документация. Настоящая документация находится по адресу <https://github.com/NeoTech/Camcraft/blob/main/site/content/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/_index.md>.

> Эта страница переведена машинным способом. Носитель языка её пока не проверял. Если она расходится с английской страницей, верна английская.

CamCraft — это CAM-программа: вы импортируете 3D-модель, описываете заготовку, смещение нуля и инструменты, добавляете операции обработки и выводите через постпроцессор NC-программу (G-код) для своего фрезерного или токарного станка. Она работает в Windows, Linux и macOS и написана на Rust.

Каждая траектория инструмента проверяется относительно детали, заготовки, приспособлений и станка, прежде чем её можно будет вывести через постпроцессор. Если CamCraft не может доказать, что программа безопасна, он отказывается записать её и сообщает причину.

> **Программное обеспечение версии ниже 1.0.** CamCraft быстро меняется. Считайте каждую выведенную постпроцессором программу черновиком: проверьте её в собственной симуляции вашего станка и перед резанием материала выполните пробный прогон с выключенным шпинделем и поднятой осью Z.

---

**Предложить изменение:** [исправить перевод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20_index.md%20%28ru%29&what=translation&page=camcraft%3A%20site%2Fcontent%2F_index.md&language=ru&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) или [исправить английский текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20_index.md%20%28ru%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2F_index.md&language=ru&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
