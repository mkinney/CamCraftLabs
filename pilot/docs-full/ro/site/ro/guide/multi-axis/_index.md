+++
title = "Prelucrare pe mai multe axe"
description = "Prelucrare pe mai multe axe, cu divizare și simultană: ce face CamCraft pentru fiecare tip, cum se configurează și ce se verifică."
sort_by = "weight"
weight = 5
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Prelucrarea pe mai multe axe adaugă axe rotative la cele trei axe liniare. Această secțiune prezintă cele patru tipuri de prelucrare pe mai multe axe, ce face CamCraft pentru fiecare, ce configurați dumneavoastră și ce verifică programul CAM înainte de post-procesarea unui program. Descrie programul de pe `main` și spune clar unde o funcție nu există încă.

| Tip | Axele rotative | Cum îl numește CamCraft | Pagina |
|---|---|---|---|
| 4 axe cu divizare (3+1) | O axă rotativă se rotește la un unghi fix, apoi urmează așchierea în 3 axe | Un plan înclinat (3+2) numai cu unghiul A | [Prelucrare cu divizare](@/guide/multi-axis/indexed.md) |
| 5 axe cu divizare (3+2) | Două axe rotative mențin o orientare fixă, apoi urmează așchierea în 3 axe | Un plan înclinat (3+2) cu A și B | [Prelucrare cu divizare](@/guide/multi-axis/indexed.md) |
| 4 axe continue | O axă rotativă se rotește în timpul așchierii | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 axe continue](@/guide/multi-axis/continuous-4-axis.md) |
| 5 axe simultane | Toate axele se mișcă împreună | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 axe simultane](@/guide/multi-axis/simultaneous-5-axis.md) |

Citiți mai întâi [Mașini, cinematică și TCP](@/guide/multi-axis/machines-and-tcp.md): fișierul de mașină pe care îl montați decide ce este permis, iar post-procesorul pe care îl alegeți decide dacă mișcările înclinate pot fi post-procesate sau nu. Lista de [verificări](@/guide/multi-axis/checks.md) spune ce este refuzat și ce produce doar un avertisment.

## Mașini livrate cu o axă rotativă

Dintre fișierele de mașină din `assets/machines/`, șase declară o axă rotativă. Toate celelalte mașini livrate sunt cu 3 axe (sau sunt strunguri).

| Fișier de mașină | Axe rotative | Observații |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + masă rotativă) | A în jurul lui X, cursă de la -360000 la 360000 degrees, fără `nose_to_axis` | Axa A este pe masa mașinii. Se folosește împreună cu `doosan-dnm.cps`. Catalogul nu dă nicio valoare pentru distanța de la nasul arborelui principal la axă, așa că fiecare operație refuză până când amplasarea își declară propria valoare (`SetSetupNoseToAxis`). Mașina simplă cu 3 axe este `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A în jurul lui X, fără limită de cursă declarată pentru A, `nose_to_axis` 10.6 inches | Axa A este pe masa mașinii. Se folosește împreună cu `tormach.cps`, care face divizarea pe A și post-procesează un A care se rotește în interiorul unei operații (`G93`). Fișierul declară pentru A o viteză de 360 degrees pe minut. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A în jurul lui X (`table_rh`), fără limită de cursă declarată pentru A, `nose_to_axis` 457.6 mm | Axa A este pe masa mașinii. Se folosește împreună cu `haas.cps`, care face divizarea pe A și post-procesează un A care se rotește în interiorul unei operații (`G93`). Fișierul declară pentru A o viteză de 4500 degrees pe minut. Mașina simplă cu 3 axe este `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 axe cu cap înclinabil) | A în jurul lui X și B în jurul lui Y, fiecare de la -120 la 120 degrees, purtând capul | Înclinare de tip cap-cap. Mașina cu 5 axe din set. |
| `ac-trunnion-mach4.mch` (5 axe cu trunnion AC (Mach4, exemplu)) | A în jurul lui X, de la -120 la 30 degrees, purtând C în jurul lui Z, de la -720 la 720 degrees | Trunnion de tip masă-masă pentru `mach4.cps`, fără controlul vârfului sculei. Un exemplu: toate numerele sunt inventate, deci înlocuiți cursele, pivotul A și offsetul C cu valorile măsurate ale mașinii dumneavoastră. |
| `millturn.mch` (Multitasking cu 5 axe) | C în jurul lui Z, de la -360 la 360 degrees | Frezare-strunjire (scule antrenate); o axă C nu înclină nimic. |

Pentru a adăuga o axă rotativă în propriul fișier de mașină, urmați [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): declarați componenta axei rotative cu direcția sa `axis`, cursa sa `travel` în degrees și (pentru o masă a mașinii care rotește piesa) valoarea sa `nose_to_axis`.

## Pagini conexe

- O lucrare completă cu divizare pe Tormach 770MX și microARC 4, de la model până la programul post-procesat, se găsește în [Prima dumneavoastră piesă în 4 axe](@/guide/getting-started/first-4axis-part.md).
- O lucrare continuă pe aceeași mașină, de la model până la programul post-procesat și la o așchiere în gol, se găsește în [Primul dumneavoastră program continuu în 4 axe](@/guide/getting-started/first-continuous-4axis-part.md).
- Referința pentru fiecare operație de prelucrare pe mai multe axe se găsește în [Operații de prelucrare pe mai multe axe](@/guide/multi-axis/operations-multiaxis.md).
- Ce înseamnă fiecare tip de mașină pentru amplasări și operații se găsește în [Tipuri de mașini](@/guide/check-and-post/machines.md).
- Dacă o post-procesare este refuzată, consultați [Cum se citește un refuz](@/guide/reference/refusals.md).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
