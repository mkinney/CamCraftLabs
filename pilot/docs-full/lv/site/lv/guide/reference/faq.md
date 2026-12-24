+++
title = "Bieži uzdotie jautājumi"
description = "Ātras atbildes un kur meklēt palīdzību."
weight = 7
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## CamCraft nestartējas sistēmā Windows, vai mans dators sasalst. Ko man mēģināt?

Sāciet ar [Windows problēmu novēršana](@/guide/reference/windows-troubleshooting.md). Tur izskaidrotas grafikas aizmugursistēmas opcijas, pārbaudes, ja dators sasalst, un tas, kas jāiekļauj problēmas ziņojumā. Ja CamCraft parāda atteikuma ziņojumu, meklējiet to sadaļā [Problēmu novēršana](@/guide/reference/troubleshooting.md).

## Mana ar postprocesoru izvadītā programma tiešsaistes G koda skatītājā izskatās nepareizi

Vispirms salīdziniet programmu ar instrumenta trajektorijas skatu programmā CamCraft. Ja instrumenta trajektorijas skats izskatās pareizi, pirms ziņojat par postprocesora kļūdu, pārbaudiet sava skatītāja iestatījumus:

- **Virpas jeb diametra režīms**: frēzēšanas programmām izslēdziet virpas/diametra režīmu (piemēram, **Diameter Mode (Lathe)** skatītājā NC Viewer samazina X vērtības uz pusi un izkropļo lokus).
- **Mērvienības**: skatītāja mērvienībām (`mm` vai `inch`) jāatbilst jūsu postprocesora izvadei.
- **Loka centra režīms**: iestatiet `G90.1` (absolūts) vai `G91.1` (inkrementāls) atbilstoši tam, ko izvada postprocesors.

Ja pēc šo iestatījumu pārbaudes programma joprojām izskatās nepareizi, kļūdas ziņojumā iekļaujiet postprocesora nosaukumu, projekta failu un ar postprocesoru izvadīto G kodu.

<a id="support-camcraft"></a>

## Atbalstiet CamCraft

Atbalstiet CamCraft, izmantojot [GitHub Sponsors](https://github.com/sponsors/NeoTech), vai veiciet [ziedojumu vietnē Ko-fi](https://ko-fi.com/camcraft).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
