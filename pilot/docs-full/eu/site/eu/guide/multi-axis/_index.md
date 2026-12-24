+++
title = "Ardatz anitzekoa"
description = "Ardatz anitzeko lan indexatuak eta aldiberekoak: CamCraft-ek mota bakoitzerako zer egiten duen, nola konfiguratu eta zer egiaztatzen den."
sort_by = "weight"
weight = 5
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Ardatz anitzeko mekanizazioak ardatz birakariak gehitzen dizkie hiru ardatz linealei. Atal honek ardatz anitzeko lanaren lau motak azaltzen ditu: CamCraft-ek bakoitzerako zer egiten duen, zuk zer konfiguratzen duzun eta programa postprozesatu aurretik zer egiaztatzen duen. `main` adarreko programa deskribatzen du, eta argi esaten du non ez dagoen oraindik funtzio bat.

| Mota | Ardatz birakariak | CamCraft-ek nola deitzen dion | Orria |
|---|---|---|---|
| 4 ardatzeko indexatua (3+1) | Ardatz birakari bat angelu finko batera biratzen da, eta gero 3 ardatzeko ebaketa egiten da | Plano inklinatu bat (3+2), A angeluarekin soilik | [Lan indexatua](@/guide/multi-axis/indexed.md) |
| 5 ardatzeko indexatua (3+2) | Bi ardatz birakarik orientazio finko bati eusten diote, eta gero 3 ardatzeko ebaketa egiten da | Plano inklinatu bat (3+2), A eta B angeluekin | [Lan indexatua](@/guide/multi-axis/indexed.md) |
| 4 ardatzeko jarraitua | Ardatz birakari bat biratzen da ebaketa egin bitartean | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 ardatzeko jarraitua](@/guide/multi-axis/continuous-4-axis.md) |
| 5 ardatzeko aldiberekoa | Ardatz guztiak batera mugitzen dira | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 ardatzeko aldiberekoa](@/guide/multi-axis/simultaneous-5-axis.md) |

Irakurri lehenik [Makinak, zinematika eta TCP](@/guide/multi-axis/machines-and-tcp.md): muntatzen duzun makina-fitxategiak erabakitzen du zer onartzen den, eta aukeratzen duzun postprozesadoreak erabakitzen du mugimendu inklinatuak postprozesatzen diren ala ez. [Egiaztapenen](@/guide/multi-axis/checks.md) zerrendak esaten du zer ukatzen den eta zerk ematen duen abisua soilik.

## Ardatz birakari batekin datozen makinak

`assets/machines/` karpetako makina-fitxategietatik, seik ardatz birakari bat adierazten dute. Gainerako makina guztiak 3 ardatzekoak dira (edo tornuak).

| Makina-fitxategia | Ardatz birakariak | Oharrak |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + ardatz birakariko mahaia) | A X-ren inguruan, ibiltartea -360000 gradutik 360000 gradura, `nose_to_axis` gabe | Mahai bat. `doosan-dnm.cps` postprozesadorearekin doa. Katalogoak ez du nose-to-axis neurririk ematen, beraz eragiketa guztiek uko egiten dute konfigurazioak berea adierazi arte (`SetSetupNoseToAxis`). 3 ardatzeko makina soila `doosan-dnm-3axis.mch` da (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A X-ren inguruan, A ardatzaren ibiltarte-mugarik adierazi gabe, `nose_to_axis` 10.6 inches | Mahai bat. `tormach.cps` postprozesadorearekin doa; horrek A indexatzen du, eta eragiketa baten barruan biratzen den A ardatza ere postprozesatzen du (`G93`). Fitxategiak A ardatzerako minutuko 360 graduko abiadura adierazten du. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A X-ren inguruan (`table_rh`), A ardatzaren ibiltarte-mugarik adierazi gabe, `nose_to_axis` 457.6 mm | Mahai bat. `haas.cps` postprozesadorearekin doa; horrek A indexatzen du, eta eragiketa baten barruan biratzen den A ardatza ere postprozesatzen du (`G93`). Fitxategiak A ardatzerako minutuko 4500 graduko abiadura adierazten du. 3 ardatzeko makina soila `haas-vf2.mch` da (Haas VF-2). |
| `tilthead.mch` (5 ardatzekoa, inklinazio-buruduna) | A X-ren inguruan eta B Y-ren inguruan, bakoitza -120 gradutik 120 gradura, burua daramatela | Buru-buru motako inklinazioa. Multzoko 5 ardatzeko makina. |
| `ac-trunnion-mach4.mch` (AC trunnion, 5 ardatzekoa (Mach4, adibidea)) | A X-ren inguruan, -120 gradutik 30 gradura, eta haren gainean C Z-ren inguruan, -720 gradutik 720 gradura | Mahai-mahai motako trunnion-a `mach4.cps` postprozesadorerako, erreminta-puntaren kontrolik gabe. Adibide bat da: zenbaki guztiak asmatuak dira, beraz ordeztu ibiltarteak, A biraketa-puntua eta C desplazamendua zure makinan neurtutako balioekin. |
| `millturn.mch` (ataza anitzeko makina, 5 ardatzekoa) | C Z-ren inguruan, -360 gradutik 360 gradura | Fresaketa-torneaketa zentroa (erreminta motordunak); C ardatz batek ez du ezeri inklinaziorik ematen. |

Zure makina-fitxategiari ardatz birakari bat gehitzeko, jarraitu [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) gidari: adierazi makinaren osagai birakaria bere `axis` norabidearekin, bere `travel` balioa gradutan, eta (pieza biratzen duen mahai baten kasuan) bere `nose_to_axis` balioa.

## Erlazionatutako orriak

- Tormach 770MX makinan eta microARC 4 gailuan egindako lan indexatu oso bat, modelotik postprozesatutako programaraino, [Zure lehen 4 ardatzeko pieza](@/guide/getting-started/first-4axis-part.md) orrian dago.
- Makina bereko lan jarraitu bat, modelotik postprozesatutako programaraino eta aireko ebaketa bateraino, [Zure lehen 4 ardatzeko programa jarraitua](@/guide/getting-started/first-continuous-4axis-part.md) orrian dago.
- Ardatz anitzeko eragiketen banakako erreferentzia [Ardatz anitzeko eragiketak](@/guide/multi-axis/operations-multiaxis.md) orrian dago.
- Makina mota bakoitzak konfigurazioetarako eta eragiketetarako zer esan nahi duen [Makina motak](@/guide/check-and-post/machines.md) orrian dago.
- Postprozesatzea ukatzen bada, ikus [Ukapen bat irakurtzea](@/guide/reference/refusals.md).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
