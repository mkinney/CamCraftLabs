+++
title = "Izdanja"
description = "Verzije, issuei, pull requestovi i izrada izdanja."
weight = 4
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Verzije

Verzije slijede semantičko verzioniranje, izvedeno iz commitova u rasponu izrade izdanja (Conventional Commits: `feat:`, `fix:`, `docs:` i tako dalje). Raspon ide od prethodnog taga do tačke odvajanja, uz ispravke kopirane u izdanje:

| Commitovi u rasponu izrade izdanja | Izdanje |
|---|---|
| izmjena koja narušava kompatibilnost (`feat!:`, `fix!:` ili podnožje `BREAKING CHANGE:`) | glavno (major) (sporedno (minor) dok je glavni broj verzije 0) |
| bilo koji `feat` | sporedno (minor) |
| samo `fix`, `perf` ili `refactor` | nema vlastito izdanje; isporučuje se u sljedećem sporednom (minor) izdanju |
| samo `docs`, `test`, `ci`, `build` ili `chore` | nema izdanja |

Izrađuju se samo sporedna (minor) i glavna (major) izdanja, kao `vX.Y.0` tagovi.

## Od issuea do grane main

Rad se prati kroz GitHub issuee, koji se biraju po prioritetu od `P1` do `P9`, pri čemu niži ide prvi (`P1` nesiguran ili pogrešan izlaz, rušenje programa ili gubitak podataka; `P2` neispravan `main` ili regresija bez zaobilaznog rješenja; `P3` pogrešno ponašanje sa zaobilaznim rješenjem; `P4` do `P9` planirani rad, poboljšanja, dorade i kasnije ideje), a ponderišu se prema uloženom trudu (`effort:low` do `effort:max`).

1. **Preuzmite** issue komentarom prije pisanja koda.
2. **Napravite granu** od najnovije grane `main` (`issue/<N>-<short-name>`).
3. **Ispravite** problem uz test koji potvrđuje izmjenu i zabilježite svaku donesenu odluku u `docs/decisions/<N>-<slug>.md`.
4. **Provjerite** izmjenu kroz kapiju pomoću `cargo xtask gate quick`.
5. **Otvorite nacrt pull requesta** koji navodi šta je izmijenjeno, kako je testirano, šta nije isprobano, sadrži liniju `Changelog:` i završava s `Fixes #N` (ili `Refs #N` za djelimičan rad).
6. PR se označava kao spreman kada prođe svoje kapije, a zatim ga **pregleda** recenzent koji ga nije napisao. Grana `main` je zaštićena: svaka izmjena dolazi u nju kroz pull request, isključivo merge commitovima.

PR tipa `fix`, `perf`, `refactor` ili `feat` spaja se čim njegov pregled prođe bez primjedbi, pa i onaj koji narušava kompatibilnost. Neke izmjene čekaju i održavaoca, na primjer ona koja ublažava neko pravilo za agente, kao i neki pull requestovi izvana.

## Izrada izdanja

Izrada izdanja ide redom: odvajanje, kapija, tag, spajanje nazad. Dok ona traje, spajanje u `main` se nastavlja.

1. **Spisak za izdanje.** Održavalac odlučuje koje otvorene issuee i pull requestove izdanje uključuje. Svaki navedeni pull request na koji izdanje čeka, uključujući one koji narušavaju kompatibilnost, najprije se spaja u `main`.
2. **Tačka odvajanja.** Grana `release/vX.Y.0` počinje od jednog commita grane `main`. Ona dobija commitove izdanja i kopije ispravki za izdanje. Commitovi izdanja: `cargo xtask decisions --version X.Y.0` sakuplja datoteke odluka u `RECOMMENDED.md`; pišu se napomene o izdanju, redovi u `CHANGELOG.md`, manifest saradnika i referentne snimke (snapshot goldens); zatim `cargo xtask release --version X.Y.0 --no-tag --skip-gate` upisuje commit s povećanjem verzije. Ispravka koja je potrebna izdanju najprije se spaja u `main` i kopira se pomoću `git cherry-pick -x`.
3. **Kapija izdanja.** Workflow `cut.yml`, faza `gate`, izvršava release nivo kapije na grani izdanja na vlastitom (self-hosted) runneru.
4. **PR za izdanje** `chore(release): X.Y.0`, iz grane izdanja u `main`. Pregledava se prije postavljanja oznake (tag) i zadržava se dok oznaka ne postoji.
5. **Oznaka (tag).** `cut.yml`, faza `tag`, postavlja oznaku `vX.Y.0` na vrh grane izdanja koji je prošao provjere i oznaku `split/vX.Y.0` na tačku odvajanja, te pokreće `release.yml`. Taj tok rada izgrađuje pakete izdanja, objavljuje GitHub izdanje s njegovim priloženim datotekama, te izgrađuje i objavljuje ovu web stranicu iz istog označenog stabla.
6. **Spajanje nazad.** Nakon postavljanja oznake, pull request izdanja spaja se u `main` pomoću merge commita.

Svako izdanje prepisuje web stranicu, tako da ona uvijek dokumentira najnovije izdanje; starije verzije ostaju na [stranici s izdanjima](https://github.com/NeoTech/Camcraft/releases).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
