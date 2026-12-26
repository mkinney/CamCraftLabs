+++
title = "Често постављана питања"
description = "Брзи одговори и где пронаћи помоћ."
weight = 7
+++

> **Рад је у току.** Ово је пробни приказ превода, а не званична документација. Праву документацију потражите на <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Ова страница је машински превод. Још је није проверио ниједан изворни говорник. Ако се разликује од енглеске странице, тачна је енглеска страница. Радионички термини на овом језику мање су поуздани од термина на другим језицима.

## CamCraft неће да се покрене на Windows-у или се мој рачунар замрзава. Шта да пробам?

Почните од странице [Решавање проблема на Windows-у](@/guide/reference/windows-troubleshooting.md). Она објашњава опције графичког позадинског система, провере за рачунар који се замрзава и шта треба навести у пријави проблема. Ако CamCraft прикаже поруку о одбијању, потражите је на страници [Решавање проблема](@/guide/reference/troubleshooting.md).

## Мој постпроцесирани програм изгледа погрешно у онлајн прегледачу G-кода

Прво упоредите програм с приказом путање алата у програму CamCraft. Ако приказ путање алата изгледа исправно, проверите подешавања свог прегледача пре него што пријавите грешку постпроцесора:

- **Режим струга или пречника**: искључите режим струга/пречника за програме за глодање (на пример, **Diameter Mode (Lathe)** у програму NC Viewer преполовљује X вредности и изобличује лукове).
- **Јединице**: ускладите јединице прегледача (`mm` или `inch`) с излазом свог постпроцесора.
- **Режим центра лука**: ускладите `G90.1` (апсолутно) или `G91.1` (инкрементално) с оним што постпроцесор исписује.

Ако програм и после провере тих подешавања изгледа погрешно, у пријаву грешке уврстите назив постпроцесора, датотеку пројекта и постпроцесирани G-код.

<a id="support-camcraft"></a>

## Подржите CamCraft

Подржите CamCraft преко услуге [GitHub Sponsors](https://github.com/sponsors/NeoTech) или дајте [донацију на Ko-fi](https://ko-fi.com/camcraft).

---

**Предложите измену:** [исправите превод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28sr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) или [исправите енглески текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28sr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
