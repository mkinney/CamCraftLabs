+++
title = "Višeosna obrada"
description = "Indeksirana i simultana višeosna obrada: što CamCraft radi za svaku vrstu, kako je postaviti i što se provjerava."
sort_by = "weight"
weight = 5
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Višeosna obrada dodaje rotacijske osi trima linearnima. Ovaj odjeljak obuhvaća četiri vrste višeosne obrade, što CamCraft radi za svaku, što vi postavljate i što se provjerava prije postprocesiranja programa. Opisuje program na grani `main` i jasno navodi gdje neka značajka još ne postoji.

| Vrsta | Rotacijske osi | Kako to CamCraft naziva | Stranica |
|---|---|---|---|
| 4-osna indeksirana (3+1) | Jedna rotacijska os zakrene se na zadani kut, zatim slijedi 3-osno rezanje | Nagnuta ravnina (3+2) samo s kutom A | [Indeksirana obrada](@/guide/multi-axis/indexed.md) |
| 5-osna indeksirana (3+2) | Dvije rotacijske osi drže zadanu orijentaciju, zatim slijedi 3-osno rezanje | Nagnuta ravnina (3+2) s A i B | [Indeksirana obrada](@/guide/multi-axis/indexed.md) |
| 4-osna kontinuirana | Jedna rotacijska os okreće se tijekom rezanja | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md) |
| 5-osna simultana | Sve se osi gibaju zajedno | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultana 5-osna obrada](@/guide/multi-axis/simultaneous-5-axis.md) |

Najprije pročitajte [Strojevi, kinematika i TCP](@/guide/multi-axis/machines-and-tcp.md): o datoteci s opisom stroja koju postavite ovisi što je dopušteno, a o postprocesoru koji odaberete ovisi hoće li se nagnuti pomaci uopće postprocesirati. Popis [provjera](@/guide/multi-axis/checks.md) navodi što se odbija, a za što se samo upozorava.

## Strojevi koji se isporučuju s rotacijskom osi

Od datoteka s opisom stroja u `assets/machines/` njih šest navodi rotacijsku os. Svaki drugi isporučeni stroj je 3-osni (ili tokarilica).

| Datoteka s opisom stroja | Rotacijske osi | Napomene |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + okretni stol) | A oko X, hod od -360000 do 360000 stupnjeva, bez `nose_to_axis` | Stol s osi A. Koristi se uz `doosan-dnm.cps`. Katalog ne navodi udaljenost od čela vretena do osi, pa se svaka operacija odbija dok stezanje ne navede vlastitu vrijednost (`SetSetupNoseToAxis`). Obični 3-osni stroj je `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A oko X, bez navedene granice hoda osi A, `nose_to_axis` 10.6 inches | Stol s osi A. Koristi se uz `tormach.cps`, koji indeksira os A i ispisuje os A koja se okreće unutar operacije (`G93`). Datoteka navodi brzinu osi A od 360 stupnjeva u minuti. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A oko X (`table_rh`), bez navedene granice hoda osi A, `nose_to_axis` 457.6 mm | Stol s osi A. Koristi se uz `haas.cps`, koji indeksira os A i ispisuje os A koja se okreće unutar operacije (`G93`). Datoteka navodi brzinu osi A od 4500 stupnjeva u minuti. Obični 3-osni stroj je `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-osni stroj s nagibnom glavom) | A oko X i B oko Y, svaka od -120 do 120 stupnjeva, a nose glavu | Nagib tipa glava-glava. To je 5-osni stroj u ovom skupu. |
| `ac-trunnion-mach4.mch` (5-osni stroj s AC nagibnim okretnim stolom (Mach4, primjer)) | A oko X, od -120 do 30 stupnjeva, nosi C oko Z, od -720 do 720 stupnjeva | Nagibni okretni stol tipa stol-stol za `mach4.cps`, bez upravljanja vrhom alata. Primjer: svaki je broj izmišljen, stoga hodove, točku zakretanja osi A i odmak osi C zamijenite izmjerenim vrijednostima svojeg stroja. |
| `millturn.mch` (višenamjenski 5-osni stroj) | C oko Z, od -360 do 360 stupnjeva | Tokarsko-glodački centar (pogonjeni alati); os C ništa ne naginje. |

Za dodavanje rotacijske osi u vlastitu datoteku s opisom stroja slijedite [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): navedite rotacijski dio s njegovim smjerom `axis`, njegov `travel` u stupnjevima i (za stol koji okreće obradak) njegov `nose_to_axis`.

## Povezane stranice

- Cjelovit indeksirani posao na stroju Tormach 770MX s microARC 4, od modela do postprocesiranog programa, opisan je na stranici [Vaš prvi 4-osni izradak](@/guide/getting-started/first-4axis-part.md).
- Kontinuirani posao na istom stroju, od modela do postprocesiranog programa i hoda u zraku, opisan je na stranici [Vaš prvi kontinuirani 4-osni program](@/guide/getting-started/first-continuous-4axis-part.md).
- Referentni opis svake pojedine operacije višeosne obrade nalazi se na stranici [Operacije višeosne obrade](@/guide/multi-axis/operations-multiaxis.md).
- Što svaka vrsta stroja znači za stezanja i operacije opisano je na stranici [Vrste strojeva](@/guide/check-and-post/machines.md).
- Ako je postprocesiranje odbijeno, pogledajte [Kako čitati odbijanje](@/guide/reference/refusals.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
