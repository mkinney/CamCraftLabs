+++
title = "Ohiko galderak"
description = "Erantzun azkarrak eta laguntza non aurkitu."
weight = 7
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## CamCraft ez da Windows-en abiarazten, edo ordenagailua izozten zait. Zer probatu behar dut?

Hasi [Windows-eko arazoak konpontzea](@/guide/reference/windows-troubleshooting.md) orritik. Grafikoen backend-aren aukerak, izozten den ordenagailu baterako egiaztapenak eta arazo-txosten batean zer sartu azaltzen ditu. CamCraft-ek uko-mezu bat erakusten badu, bilatu [Arazoak konpontzea](@/guide/reference/troubleshooting.md) orrian.

## Post-prozesatutako nire programa gaizki ikusten da lineako G kode ikustaile batean

Lehenik, alderatu programa CamCraft-eko erremintaren ibilbidearen bistarekin. Erremintaren ibilbidearen bista zuzena bada, egiaztatu zure ikustailearen ezarpenak postprozesatzailearen akats baten berri eman aurretik:

- **Torno- edo diametro-modua**: desaktibatu torno/diametro-modua fresaketa-programetarako (adibidez, NC Viewer-eko **Diameter Mode (Lathe)** aukerak X balioak erdira murrizten ditu eta arkuak desitxuratzen ditu).
- **Unitateak**: egokitu ikustailearen unitateak (`mm` edo `inch`) zure postprozesatzailearen irteerara.
- **Arku-zentroaren modua**: egokitu `G90.1` (absolutua) edo `G91.1` (inkrementala) postprozesatzaileak igortzen duenera.

Ezarpen horiek egiaztatu ondoren programak oraindik gaizki badirudi, sartu akats-txostenean postprozesatzailearen izena, proiektu-fitxategia eta post-prozesatutako G kodea.

<a id="support-camcraft"></a>

## Lagundu CamCraft-i

Lagundu CamCraft-i [GitHub Sponsors](https://github.com/sponsors/NeoTech) bidez edo egin [dohaintza bat Ko-fi-n](https://ko-fi.com/camcraft).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
