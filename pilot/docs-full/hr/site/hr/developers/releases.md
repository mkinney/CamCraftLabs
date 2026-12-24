+++
title = "Izdanja"
description = "Verzije, issuei, pull requestovi i izrada izdanja."
weight = 4
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Verzije

Verzije slijede semantičko verzioniranje, izvedeno iz commitova u rasponu izdanja (Conventional Commits: `feat:`, `fix:`, `docs:` i tako dalje). Raspon se proteže od prethodnog taga do točke odvajanja, uz ispravke kopirane u izdanje:

| Commitovi u rasponu izdanja | Izdanje |
|---|---|
| prijelomna promjena (`feat!:`, `fix!:` ili podnožje `BREAKING CHANGE:`) | major (minor dok je major 0) |
| bilo koji `feat` | minor |
| samo `fix`, `perf` ili `refactor` | nema vlastito izdanje; isporučuje se u sljedećem minor izdanju |
| samo `docs`, `test`, `ci`, `build` ili `chore` | nema izdanja |

Izrađuju se samo minor i major izdanja, kao tagovi `vX.Y.0`.

## Od issuea do grane main

Rad se prati kroz GitHub issueje, koji se biraju prema prioritetu od `P1` do `P9`, pri čemu niži ide prvi (`P1` nesiguran ili pogrešan izlaz, rušenje programa ili gubitak podataka; `P2` neispravan `main` ili regresija bez zaobilaznog rješenja; `P3` pogrešno ponašanje sa zaobilaznim rješenjem; `P4` do `P9` planirani rad, poboljšanja, dotjerivanje i ideje za kasnije), a ponderiraju se prema potrebnom trudu (`effort:low` do `effort:max`).

1. **Preuzmite** issue komentarom prije pisanja koda.
2. **Napravite granu** iz najnovije grane `main` (`issue/<N>-<short-name>`).
3. **Ispravite** problem uz test koji učvršćuje promjenu i svaku donesenu odluku zabilježite u `docs/decisions/<N>-<slug>.md`.
4. **Provjerite** promjenu naredbom `cargo xtask gate quick`.
5. **Otvorite nacrt pull requesta** koji navodi što je promijenjeno, kako je testirano, što nije isprobano, sadrži redak `Changelog:` i završava s `Fixes #N` (ili `Refs #N` za djelomičan rad).
6. PR se označava spremnim kada njegove provjere prođu, a zatim ga **pregledava** recenzent koji ga nije napisao. Grana `main` je zaštićena: svaka promjena dolazi do nje preko pull requesta, i to samo uz merge commitove.

PR vrste `fix`, `perf`, `refactor` ili `feat` spaja se čim njegov pregled prođe bez primjedbi, pa i onaj s prijelomnom promjenom. Neke promjene čekaju i održavatelja, na primjer promjena koja ublažava neko pravilo za agente, kao i neki pull requestovi izvana.

## Izrada izdanja

Izrada izdanja ide ovim redom: odvajanje, provjera, tag, spajanje natrag. U granu `main` i dalje se spaja dok ona traje.

1. **Popis za izdanje.** Održavatelj odlučuje koje otvorene issueje i pull requestove izdanje obuhvaća. Svaki navedeni pull request na koji izdanje čeka, uključujući one s prijelomnim promjenama, najprije se spaja u `main`.
2. **Točka odvajanja.** Grana `release/vX.Y.0` počinje na jednom commitu grane `main`. Ona dobiva commitove izdanja i kopije ispravaka za izdanje. Commitovi izdanja: `cargo xtask decisions --version X.Y.0` skuplja datoteke s odlukama u `RECOMMENDED.md`; pišu se napomene o izdanju, reci u `CHANGELOG.md`, manifest suradnika i referentne (golden) snimke; zatim `cargo xtask release --version X.Y.0 --no-tag --skip-gate` commita povećanje verzije. Ispravak koji je potreban izdanju najprije se spaja u `main` i kopira naredbom `git cherry-pick -x`.
3. **Provjera izdanja.** Tijek rada `cut.yml`, faza `gate`, pokreće razinu provjere release na grani izdanja na vlastitom runneru.
4. **PR izdanja** `chore(release): X.Y.0`, iz grane izdanja u `main`. Pregledava se prije označavanja i zadržava dok oznaka ne postoji.
5. **Označavanje.** `cut.yml`, faza `tag`, oznakom `vX.Y.0` označava vrh grane izdanja koji je prošao provjeru, a oznakom `split/vX.Y.0` točku odvajanja te pokreće `release.yml`. Taj tijek rada izrađuje pakete izdanja, objavljuje izdanje na GitHubu s pripadajućim datotekama te izrađuje i objavljuje ovo web-mjesto iz istog označenog stabla.
6. **Spajanje natrag.** Nakon označavanja, zahtjev za povlačenje (pull request) izdanja spaja se u `main` commitom spajanja.

Svako izdanje prepisuje web-mjesto, tako da ono uvijek dokumentira najnovije izdanje; starije verzije ostaju na [stranici izdanja](https://github.com/NeoTech/Camcraft/releases).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
