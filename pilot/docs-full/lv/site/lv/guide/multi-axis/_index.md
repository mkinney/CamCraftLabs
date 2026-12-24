+++
title = "Daudzasu apstrāde"
description = "Indeksētā un vienlaicīgā daudzasu apstrāde: ko CamCraft dara katrā veidā, kā to iestatīt un kas tiek pārbaudīts."
sort_by = "weight"
weight = 5
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Daudzasu apstrādē trim lineārajām asīm pievienojas rotācijas asis. Šajā sadaļā aplūkoti četri daudzasu apstrādes veidi, ko CamCraft dara katrā no tiem, ko iestatāt jūs un ko tas pārbauda, pirms postprocesors izvada programmu. Tajā aprakstīta programma zarā `main` un skaidri pateikts, kur kādas funkcijas vēl nav.

| Veids | Rotācijas asis | Kā to sauc CamCraft | Lapa |
|---|---|---|---|
| 4 asu indeksētā (3+1) | Viena rotācijas ass pagriežas fiksētā leņķī, pēc tam 3 asu griešana | Sagāzta plakne (3+2 apstrāde) tikai ar A leņķi | [Indeksētā apstrāde](@/guide/multi-axis/indexed.md) |
| 5 asu indeksētā (3+2 apstrāde) | Divas rotācijas asis notur fiksētu orientāciju, pēc tam 3 asu griešana | Sagāzta plakne (3+2 apstrāde) ar A un B | [Indeksētā apstrāde](@/guide/multi-axis/indexed.md) |
| 4 asu nepārtrauktā | Viena rotācijas ass griežas griešanas laikā | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Nepārtrauktā 4 asu apstrāde](@/guide/multi-axis/continuous-4-axis.md) |
| 5 asu vienlaicīgā | Visas asis kustas vienlaikus | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Vienlaicīgā 5 asu apstrāde](@/guide/multi-axis/simultaneous-5-axis.md) |

Vispirms izlasiet [Darbgaldi, kinemātika un TCP](@/guide/multi-axis/machines-and-tcp.md): tas, kuru darbgalda failu pievienojat, nosaka, kas ir atļauts, un izvēlētais postprocesors nosaka, vai sagāztās kustības vispār tiek izvadītas. [Pārbaužu](@/guide/multi-axis/checks.md) sarakstā norādīts, kas tiek atteikts un par ko tikai brīdina.

## Darbgaldi, ko piegādā ar rotācijas asi

No darbgaldu failiem mapē `assets/machines/` seši norāda rotācijas asi. Visi pārējie piegādātie darbgaldi ir 3 asu (vai virpas).

| Darbgalda fails | Rotācijas asis | Piezīmes |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + rotary table) | A ap X, gājiens no -360000 līdz 360000 grādiem, bez `nose_to_axis` | A galds. Lieto kopā ar `doosan-dnm.cps`. Katalogā nav dots attāluma no vārpstas gala līdz asij lielums, tāpēc katra operācija tiek atteikta, kamēr uzstādījumā nav norādīta sava vērtība (`SetSetupNoseToAxis`). Parastais 3 asu darbgalds ir `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A ap X, A ass gājiena robeža nav norādīta, `nose_to_axis` 10.6 collas | A galds. Lieto kopā ar postprocesoru `tormach.cps`, kas indeksē A un izvada arī A griešanos operācijas laikā (`G93`). Failā norādīts A ātrums 360 grādi minūtē. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A ap X (`table_rh`), A ass gājiena robeža nav norādīta, `nose_to_axis` 457.6 mm | A galds. Lieto kopā ar postprocesoru `haas.cps`, kas indeksē A un izvada arī A griešanos operācijas laikā (`G93`). Failā norādīts A ātrums 4500 grādi minūtē. Parastais 3 asu darbgalds ir `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (Tilt-head 5-axis) | A ap X un B ap Y, katra no -120 līdz 120 grādiem, nes galvu | Sagāšana galva–galva. 5 asu darbgalds šajā komplektā. |
| `ac-trunnion-mach4.mch` (AC trunnion 5-axis (Mach4, example)) | A ap X, no -120 līdz 30 grādiem, nes C ap Z, no -720 līdz 720 grādiem | Galds–galds tipa abās pusēs balstīts sasverams rotācijas galds postprocesoram `mach4.cps`, bez instrumenta gala vadības. Piemērs: visi skaitļi ir izdomāti, tāpēc aizstājiet asu gājienus, A pagrieziena centru un C nobīdi ar sava darbgalda izmērītajām vērtībām. |
| `millturn.mch` (Multitasking 5-axis) | C ap Z, no -360 līdz 360 grādiem | Virpošana-frēzēšana (piedziņas instrumenti); C ass neko nesagāž. |

Lai pievienotu rotācijas asi savam darbgalda failam, sekojiet [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): norādiet rotācijas mezglu ar tā `axis` virzienu, tā `travel` grādos un (galdam, kas griež sagatavi) tā `nose_to_axis`.

## Saistītās lapas

- Pilns indeksētās apstrādes uzdevums darbgaldā Tormach 770MX ar microARC 4, no modeļa līdz postprocesora izvadītajai programmai, aprakstīts lapā [Jūsu pirmā 4 asu detaļa](@/guide/getting-started/first-4axis-part.md).
- Nepārtrauktās apstrādes uzdevums tajā pašā darbgaldā, no modeļa līdz izvadītajai programmai un izpildei gaisā, aprakstīts lapā [Jūsu pirmā nepārtrauktā 4 asu programma](@/guide/getting-started/first-continuous-4axis-part.md).
- Daudzasu operāciju uzziņas par katru operāciju atrodamas lapā [Daudzasu operācijas](@/guide/multi-axis/operations-multiaxis.md).
- Ko katrs darbgalda tips nozīmē uzstādījumiem un operācijām, aprakstīts lapā [Darbgaldu tipi](@/guide/check-and-post/machines.md).
- Ja postprocesora izvade tiek atteikta, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
