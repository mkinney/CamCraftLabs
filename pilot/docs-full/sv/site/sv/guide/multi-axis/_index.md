+++
title = "Fleraxlig bearbetning"
description = "Indexerad och simultan fleraxlig bearbetning: vad CamCraft gör för varje typ, hur du ställer in den och vad som kontrolleras."
sort_by = "weight"
weight = 5
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Fleraxlig bearbetning lägger till rotationsaxlar till de tre linjära. Det här avsnittet tar upp de fyra typerna av fleraxligt arbete, vad CamCraft gör för var och en, vad du ställer in och vad det kontrollerar innan ett program postas. Det beskriver programmet på `main` och säger tydligt var en funktion ännu inte finns.

| Typ | Rotationsaxlarna | Vad CamCraft kallar det | Sida |
|---|---|---|---|
| 4-axlig indexerad (3+1) | En rotationsaxel vrids till en fast vinkel, därefter 3-axlig skärning | Ett lutat plan (3+2) med enbart A-vinkeln | [Indexerat arbete](@/guide/multi-axis/indexed.md) |
| 5-axlig indexerad (3+2) | Två rotationsaxlar håller en fast orientering, därefter 3-axlig skärning | Ett lutat plan (3+2) med A och B | [Indexerat arbete](@/guide/multi-axis/indexed.md) |
| 4-axlig kontinuerlig | En rotationsaxel vrids under skärningen | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Kontinuerlig 4-axlig](@/guide/multi-axis/continuous-4-axis.md) |
| 5-axlig simultan | Alla axlar rör sig samtidigt | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultan 5-axlig](@/guide/multi-axis/simultaneous-5-axis.md) |

Läs först [Maskiner, kinematik och TCP](@/guide/multi-axis/machines-and-tcp.md): vilken maskinfil du monterar avgör vad som är tillåtet, och den postprocessor du väljer avgör om lutade rörelser över huvud taget postas. Listan över [kontroller](@/guide/multi-axis/checks.md) säger vad som nekas och vad som bara ger en varning.

## Maskiner som levereras med en rotationsaxel

Av maskinfilerna i `assets/machines/` anger sex en rotationsaxel. Alla andra medföljande maskiner är 3-axliga (eller en svarv).

| Maskinfil | Rotationsaxlar | Anmärkningar |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + rundmatningsbord) | A kring X, rörelseområde från -360000 till 360000 grader, ingen `nose_to_axis` | Ett bord. Används tillsammans med `doosan-dnm.cps`. Katalogen anger inget mått från nos till axel, så varje operation nekas tills uppställningen anger ett eget (`SetSetupNoseToAxis`). Den vanliga 3-axliga maskinen är `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A kring X, ingen angiven gräns för A-axelns rörelseområde, `nose_to_axis` 10.6 tum | Ett bord. Används tillsammans med `tormach.cps`, som kan indexera A och postar en A som vrids inom en operation (`G93`). Filen anger en A-hastighet på 360 grader per minut. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A kring X (`table_rh`), ingen angiven gräns för A-axelns rörelseområde, `nose_to_axis` 457.6 mm | Ett bord. Används tillsammans med `haas.cps`, som kan indexera A och postar en A som vrids inom en operation (`G93`). Filen anger en A-hastighet på 4500 grader per minut. Den vanliga 3-axliga maskinen är `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-axlig med lutningsbart huvud) | A kring X och B kring Y, vardera -120 till 120 grader, som bär huvudet | Lutningsbar i två led i huvudet (huvud–huvud). Den 5-axliga maskinen i uppsättningen. |
| `ac-trunnion-mach4.mch` (5-axlig med AC-vagga (Mach4, exempel)) | A kring X, -120 till 30 grader, som bär C kring Z, -720 till 720 grader | Vagga av typen bord–bord för `mach4.cps`, utan styrning av verktygsspetsen. Ett exempel: alla tal är påhittade, så ersätt rörelseområdena, A-axelns vridpunkt och C-offset med uppmätta värden från din maskin. |
| `millturn.mch` (5-axlig multitaskingmaskin) | C kring Z, -360 till 360 grader | Fräs-svarv (drivna verktyg); en C-axel gör ingenting lutningsbart. |

Om du vill lägga till en rotationsaxel i din egen maskinfil följer du [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): ange rotationsaxelns komponent med dess riktning `axis`, dess `travel` i grader och (för ett bord som vrider arbetsstycket) dess `nose_to_axis`.

## Relaterade sidor

- Ett komplett indexerat jobb på Tormach 770MX och microARC 4, från modellen till det postade programmet, finns i [Din första 4-axliga detalj](@/guide/getting-started/first-4axis-part.md).
- Ett kontinuerligt jobb på samma maskin, från modellen till det postade programmet och en tomskärning, finns i [Ditt första kontinuerliga 4-axliga program](@/guide/getting-started/first-continuous-4axis-part.md).
- Referensen per operation för de fleraxliga operationerna finns i [Fleraxliga operationer](@/guide/multi-axis/operations-multiaxis.md).
- Vad varje maskintyp innebär för uppställningar och operationer finns i [Maskintyper](@/guide/check-and-post/machines.md).
- Om en postning nekas, se [Läsa ett nekande](@/guide/reference/refusals.md).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
