+++
title = "Višeosna obrada"
description = "Indeksirana i simultana višeosna obrada: šta CamCraft radi za svaku vrstu, kako je podesiti i šta se provjerava."
sort_by = "weight"
weight = 5
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Višeosna obrada dodaje obrtne ose trima linearnim. Ovaj dio obuhvata četiri vrste višeosne obrade, šta CamCraft radi za svaku, šta vi podešavate i šta se provjerava prije nego što se program obradi postprocesorom. Opisuje program na grani `main` i otvoreno navodi gdje neka funkcija još ne postoji.

| Vrsta | Obrtne ose | Kako to CamCraft naziva | Stranica |
|---|---|---|---|
| 4-osna indeksirana (3+1) | Jedna obrtna osa zakrene se na fiksni ugao, zatim slijedi 3-osno rezanje | Zakrenuta ravan (3+2) samo s uglom A | [Indeksirana obrada](@/guide/multi-axis/indexed.md) |
| 5-osna indeksirana (3+2) | Dvije obrtne ose drže fiksnu orijentaciju, zatim slijedi 3-osno rezanje | Zakrenuta ravan (3+2) s A i B | [Indeksirana obrada](@/guide/multi-axis/indexed.md) |
| 4-osna kontinuirana | Jedna obrtna osa okreće se tokom rezanja | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md) |
| 5-osna simultana | Sve ose kreću se zajedno | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultana 5-osna obrada](@/guide/multi-axis/simultaneous-5-axis.md) |

Najprije pročitajte [Mašine, kinematika i TCP](@/guide/multi-axis/machines-and-tcp.md): datoteka s opisom mašine koju postavite određuje šta je dozvoljeno, a postprocesor koji izaberete određuje hoće li se zakrenuti pomaci uopće obraditi. Lista [provjera](@/guide/multi-axis/checks.md) navodi šta se odbija, a za šta se samo upozorava.

## Mašine koje se isporučuju s obrtnom osom

Od datoteka s opisom mašine u `assets/machines/`, šest ih navodi obrtnu osu. Svaka druga isporučena mašina je 3-osna (ili strug).

| Datoteka mašine | Obrtne ose | Napomene |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + obrtni sto) | A oko X, hod od -360000 do 360000 stepeni, bez `nose_to_axis` | Sto A. Koristi se u paru s `doosan-dnm.cps`. Katalog ne navodi udaljenost od vrha vretena do ose, pa svaka operacija odbija rad dok stezanje ne navede vlastitu vrijednost (`SetSetupNoseToAxis`). Obična 3-osna mašina je `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A oko X, nije navedeno ograničenje hoda ose A, `nose_to_axis` 10.6 inča | Sto A. Koristi se u paru s `tormach.cps`, postprocesorom koji indeksira A i ispisuje A koja se okreće unutar operacije (`G93`). Datoteka navodi brzinu ose A od 360 stepeni u minuti. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A oko X (`table_rh`), nije navedeno ograničenje hoda ose A, `nose_to_axis` 457.6 mm | Sto A. Koristi se u paru s `haas.cps`, postprocesorom koji indeksira A i ispisuje A koja se okreće unutar operacije (`G93`). Datoteka navodi brzinu ose A od 4500 stepeni u minuti. Obična 3-osna mašina je `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-osna sa zakretanjem glave) | A oko X i B oko Y, svaka od -120 do 120 stepeni, nose glavu | Zakretanje tipa glava-glava. 5-osna mašina u ovom skupu. |
| `ac-trunnion-mach4.mch` (5-osna s AC nagibnim obrtnim stolom oslonjenim na obje strane (Mach4, primjer)) | A oko X, od -120 do 30 stepeni, nosi C oko Z, od -720 do 720 stepeni | Nagibni obrtni sto tipa sto-sto, oslonjen na obje strane, za `mach4.cps`, bez upravljanja vrhom alata. Primjer: svaki broj je izmišljen, zato zamijenite hodove, tačku zakretanja ose A i odmak ose C izmjerenim vrijednostima svoje mašine. |
| `millturn.mch` (5-osna multitasking mašina) | C oko Z, od -360 do 360 stepeni | Glodačko-strugarski centar (pogonjeni rotirajući alati na revolveru); osa C ne izvodi nikakvo zakretanje. |

Da biste dodali obrtnu osu u vlastitu datoteku s opisom mašine, slijedite [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): navedite obrtni dio s njegovim smjerom `axis`, njegovim `travel` u stepenima i (za sto koji okreće obradak) njegovim `nose_to_axis`.

## Povezane stranice

- Kompletan indeksirani posao na mašini Tormach 770MX i microARC 4, od modela do programa obrađenog postprocesorom, nalazi se u [Vaš prvi 4-osni dio](@/guide/getting-started/first-4axis-part.md).
- Kontinuirani posao na istoj mašini, od modela do programa obrađenog postprocesorom i reza u prazno, nalazi se u [Vaš prvi kontinuirani 4-osni program](@/guide/getting-started/first-continuous-4axis-part.md).
- Referenca po operacijama za višeosne operacije nalazi se u [Višeosne operacije](@/guide/multi-axis/operations-multiaxis.md).
- Šta svaki tip mašine znači za stezanja i operacije opisano je u [Tipovi mašina](@/guide/check-and-post/machines.md).
- Ako obrada postprocesorom bude odbijena, pogledajte [Kako čitati odbijanje](@/guide/reference/refusals.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
