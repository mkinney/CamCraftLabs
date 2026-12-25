+++
title = "Fleraksebearbejdning"
description = "Indekseret og simultan fleraksebearbejdning: hvad CamCraft gør for hver slags, hvordan du sætter den op, og hvad der kontrolleres."
sort_by = "weight"
weight = 5
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Fleraksebearbejdning føjer drejeakser til de tre lineære akser. Dette afsnit dækker de fire slags fleraksebearbejdning, hvad CamCraft gør for hver af dem, hvad du sætter op, og hvad programmet kontrollerer, før et program postprocesseres. Det beskriver programmet på `main` og siger ligeud, hvor en funktion endnu ikke findes.

| Type | Drejeakserne | Hvad CamCraft kalder det | Side |
|---|---|---|---|
| 4-akset indekseret (3+1) | Én drejeakse drejer til en fast vinkel, derefter 3-akset bearbejdning | Et vippet plan (3+2) med kun A-vinklen | [Indekseret bearbejdning](@/guide/multi-axis/indexed.md) |
| 5-akset indekseret (3+2) | To drejeakser holder en fast orientering, derefter 3-akset bearbejdning | Et vippet plan (3+2) med A og B | [Indekseret bearbejdning](@/guide/multi-axis/indexed.md) |
| 4-akset kontinuerlig | Én drejeakse drejer under bearbejdningen | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Kontinuerlig 4-akset](@/guide/multi-axis/continuous-4-axis.md) |
| 5-akset simultan | Alle akser bevæger sig samtidig | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultan 5-akset](@/guide/multi-axis/simultaneous-5-axis.md) |

Læs først [Maskiner, kinematik og TCP](@/guide/multi-axis/machines-and-tcp.md): den maskinfil, du monterer, afgør, hvad der er tilladt, og den postprocessor, du vælger, afgør, om bevægelser med vipning overhovedet kan postprocesseres. Listen over [kontroller](@/guide/multi-axis/checks.md) angiver, hvad der afvises, og hvad der kun giver en advarsel.

## Maskiner, der leveres med en drejeakse

Af maskinfilerne i `assets/machines/` angiver seks en drejeakse. Alle andre medfølgende maskiner er 3-aksede (eller en drejebænk).

| Maskinfil | Drejeakser | Bemærkninger |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + drejeaksebord) | A om X, vandring fra -360000 til 360000 grader, ingen `nose_to_axis` | Et bord. Parres med `doosan-dnm.cps`. Kataloget angiver intet tal for afstanden fra næse til akse, så alle operationer afviser, indtil opspændingen angiver sit eget (`SetSetupNoseToAxis`). Den almindelige 3-aksede maskine er `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A om X, ingen angivet vandringsgrænse for A, `nose_to_axis` 10.6 tommer | Et bord. Parres med `tormach.cps`, som indekserer A og postprocesserer et A, der drejer inde i en operation (`G93`). Filen angiver en A-hastighed på 360 grader pr. minut. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A om X (`table_rh`), ingen angivet vandringsgrænse for A, `nose_to_axis` 457.6 mm | Et bord. Parres med `haas.cps`, som indekserer A og postprocesserer et A, der drejer inde i en operation (`G93`). Filen angiver en A-hastighed på 4500 grader pr. minut. Den almindelige 3-aksede maskine er `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-akset med vippehoved) | A om X og B om Y, hver -120 til 120 grader, og de bærer hovedet | Vipning med begge akser i hovedet (head-head). Den 5-aksede maskine i sættet. |
| `ac-trunnion-mach4.mch` (5-akset AC-trunnion (Mach4, eksempel)) | A om X, -120 til 30 grader, som bærer C om Z, -720 til 720 grader | Bord-bord-trunnion til `mach4.cps`, uden styring af værktøjsspidsen. Et eksempel: alle tal er opdigtede, så erstat vandringerne, A-pivotpunktet og C-forskydningen med de målte værdier for din maskine. |
| `millturn.mch` (5-akset multitaskingmaskine) | C om Z, -360 til 360 grader | Fræse-drejemaskine (drevne værktøjer); en C-akse vipper intet. |

Vil du føje en drejeakse til din egen maskinfil, så følg [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): angiv drejeaksens maskindel med dens `axis`-retning, dens `travel` i grader og (for et bord, der drejer emnet) dens `nose_to_axis`.

## Relaterede sider

- Et komplet indekseret job på Tormach 770MX og microARC 4, fra modellen til det postprocesserede program, findes i [Din første 4-aksede maskindel](@/guide/getting-started/first-4axis-part.md).
- Et kontinuerligt job på samme maskine, fra modellen til det postprocesserede program og et luftsnit, findes i [Dit første kontinuerlige 4-aksede program](@/guide/getting-started/first-continuous-4axis-part.md).
- Referencen for hver enkelt operation til fleraksebearbejdning findes i [Operationer til fleraksebearbejdning](@/guide/multi-axis/operations-multiaxis.md).
- Hvad hver maskintype betyder for opspændinger og operationer, står i [Maskintyper](@/guide/check-and-post/machines.md).
- Hvis en postprocessering afvises, så se [Sådan læser du en afvisning](@/guide/reference/refusals.md).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
