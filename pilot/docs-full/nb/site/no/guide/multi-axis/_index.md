+++
title = "Fleraksebearbeiding"
description = "Indeksert og simultan fleraksebearbeiding: hva CamCraft gjør for hver type, hvordan du setter det opp, og hva som kontrolleres."
sort_by = "weight"
weight = 5
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Fleraksebearbeiding legger roteringsakser til de tre lineære aksene. Denne delen tar for seg de fire typene fleraksebearbeiding, hva CamCraft gjør for hver av dem, hva du setter opp, og hva programvaren kontrollerer før et program postes. Den beskriver programmet på `main` og sier tydelig fra der en funksjon ikke finnes ennå.

| Type | Roteringsaksene | Hva CamCraft kaller det | Side |
|---|---|---|---|
| 4-akset indeksert (3+1) | Én roteringsakse dreier til en fast vinkel, deretter 3-akset fresing | Et vippet plan (3+2) med kun A-vinkelen | [Indeksert bearbeiding](@/guide/multi-axis/indexed.md) |
| 5-akset indeksert (3+2) | To roteringsakser holder en fast orientering, deretter 3-akset fresing | Et vippet plan (3+2) med A og B | [Indeksert bearbeiding](@/guide/multi-axis/indexed.md) |
| 4-akset kontinuerlig | Én roteringsakse roterer under fresingen | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Kontinuerlig 4-akset](@/guide/multi-axis/continuous-4-axis.md) |
| 5-akset simultan | Alle aksene beveger seg samtidig | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultan 5-akset](@/guide/multi-axis/simultaneous-5-axis.md) |

Les først [Maskiner, kinematikk og TCP](@/guide/multi-axis/machines-and-tcp.md): maskinfilen du monterer, avgjør hva som er tillatt, og postprosessoren du velger, avgjør om tiltede bevegelser i det hele tatt postes. Listen over [kontroller](@/guide/multi-axis/checks.md) sier hva som avvises, og hva som bare gir en advarsel.

## Maskiner som leveres med en roteringsakse

Av maskinfilene i `assets/machines/` oppgir seks en roteringsakse. Alle andre medfølgende maskiner er 3-aksede (eller en dreiebenk).

| Maskinfil | Roteringsakser | Merknader |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + roteringsakse med bord) | A om X, vandring fra -360000 til 360000 grader, ingen `nose_to_axis` | A-bord. Brukes sammen med `doosan-dnm.cps`. Katalogen oppgir ikke noe mål fra spindelnese til akse, så hver bearbeiding avvises til oppspenningen oppgir sitt eget (`SetSetupNoseToAxis`). Den vanlige 3-aksede maskinen er `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A om X, ingen oppgitt vandringsgrense for A, `nose_to_axis` 10.6 tommer | A-bord. Brukes sammen med `tormach.cps`, som indekserer A og poster en A som roterer inne i en bearbeiding (`G93`). Filen oppgir en A-hastighet på 360 grader per minutt. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A om X (`table_rh`), ingen oppgitt vandringsgrense for A, `nose_to_axis` 457.6 mm | A-bord. Brukes sammen med `haas.cps`, som indekserer A og poster en A som roterer inne i en bearbeiding (`G93`). Filen oppgir en A-hastighet på 4500 grader per minutt. Den vanlige 3-aksede maskinen er `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-akset med tiltehode) | A om X og B om Y, hver -120 til 120 grader, som bærer hodet | Hode-hode-tilt. Den 5-aksede maskinen i settet. |
| `ac-trunnion-mach4.mch` (5-akset med AC-trunnion (Mach4, eksempel)) | A om X, -120 til 30 grader, som bærer C om Z, -720 til 720 grader | Bord-bord-trunnion for `mach4.cps`, uten styring av verktøyspissen. Et eksempel: alle tall er oppdiktet, så bytt ut vandringene, A-dreiepunktet og C-forskyvningen med målte verdier fra din maskin. |
| `millturn.mch` (5-akset multitaskingmaskin) | C om Z, -360 til 360 grader | Fres-dreie (drevne verktøy); en C-akse tilter ingenting. |

Når du vil legge til en roteringsakse i din egen maskinfil, følg [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): oppgi roteringsaksedelen med retningen `axis`, vandringen `travel` i grader og (for et bord som roterer arbeidsstykket) målet `nose_to_axis`.

## Relaterte sider

- En komplett indeksert jobb på Tormach 770MX og microARC 4, fra modellen til det postede programmet, finner du i [Din første 4-aksede del](@/guide/getting-started/first-4axis-part.md).
- En kontinuerlig jobb på den samme maskinen, fra modellen til det postede programmet og en prøvekjøring i luft, finner du i [Ditt første kontinuerlige 4-aksede program](@/guide/getting-started/first-continuous-4axis-part.md).
- Referansen for hver enkelt fleraksebearbeiding finner du i [Fleraksebearbeidinger](@/guide/multi-axis/operations-multiaxis.md).
- Hva hver maskintype betyr for oppspenninger og bearbeidinger, finner du i [Maskintyper](@/guide/check-and-post/machines.md).
- Hvis en post avvises, se [Lese en avvisning](@/guide/reference/refusals.md).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
