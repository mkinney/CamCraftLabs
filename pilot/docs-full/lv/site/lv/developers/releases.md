+++
title = "Laidieni"
description = "Versijas, pieteikumi, izmaiņu pieprasījumi un laidiena izveide."
weight = 4
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Versijas

Versijas atbilst semantiskajai versiju numerācijai, ko nosaka pēc laidiena diapazona komitiem (Conventional Commits: `feat:`, `fix:`, `docs:` un tā tālāk). Diapazons ir no iepriekšējā taga līdz atzarošanas punktam, pieskaitot laidienā iekopētos labojumus:

| Laidiena diapazona komiti | Laidiens |
|---|---|
| saderību laužoša izmaiņa (`feat!:`, `fix!:` vai `BREAKING CHANGE:` kājene) | lielais (mazais, kamēr lielās versijas numurs ir 0) |
| jebkurš `feat` | mazais |
| tikai `fix`, `perf` vai `refactor` | sava laidiena nav; iekļauj nākamajā mazajā laidienā |
| tikai `docs`, `test`, `ci`, `build` vai `chore` | laidiena nav |

Veido tikai mazos un lielos laidienus kā `vX.Y.0` tagus.

## No pieteikuma līdz main

Darbu uzskaita kā GitHub pieteikumus (issues), ko izvēlas pēc prioritātes no `P1` līdz `P9`, vispirms zemākos numurus (`P1` nedroša vai nepareiza izvade, avārija vai datu zudums; `P2` salauzts `main` vai regresija bez apiešanas risinājuma; `P3` nepareiza darbība ar apiešanas risinājumu; `P4` līdz `P9` plānotie darbi, uzlabojumi, pieslīpēšana un vēlākas idejas), un vērtē pēc darbietilpības (`effort:low` līdz `effort:max`).

1. **Piesakieties** uz pieteikumu ar komentāru, pirms rakstāt kodu.
2. **Izveidojiet atzaru** no jaunākā `main` (`issue/<N>-<short-name>`).
3. **Izlabojiet** to kopā ar testu, kas nostiprina izmaiņu, un pierakstiet visus pieņemtos lēmumus failā `docs/decisions/<N>-<slug>.md`.
4. **Pārbaudiet vārtos** ar `cargo xtask gate quick`.
5. **Atveriet izmaiņu pieprasījuma melnrakstu**, kurā pateikts, kas mainīts, kā tas testēts un kas nav izmēģināts, ir `Changelog:` rinda un kura beigās ir `Fixes #N` (vai `Refs #N`, ja darbs veikts daļēji).
6. PR atzīmē kā gatavu, kad tas ir izturējis savus pārbaudes vārtus, un pēc tam to **pārskata** recenzents, kurš to nav rakstījis. `main` ir aizsargāts: katra izmaiņa tajā nonāk caur izmaiņu pieprasījumu un tikai ar sapludināšanas komitiem.

`fix`, `perf`, `refactor` vai `feat` PR sapludina, tiklīdz tā pārskatīšanā vairs nav iebildumu, arī tad, ja tas lauž saderību. Dažas izmaiņas gaida arī uzturētāju, piemēram, tāda, kas atvieglo kādu aģentu noteikumu, un daži ārēju autoru izmaiņu pieprasījumi.

## Laidiena izveide

Laidiena izveides soļi ir atzarošana, pārbaudes vārti, tags un sapludināšana atpakaļ. Kamēr tā notiek, sapludināšana `main` turpinās.

1. **Laidiena saraksts.** Uzturētājs izlemj, kurus atvērtos pieteikumus un izmaiņu pieprasījumus laidiens ietver. Katru sarakstā iekļauto izmaiņu pieprasījumu, ko laidiens gaida, arī saderību laužošos, vispirms sapludina `main`.
2. **Atzarošanas punkts.** Atzars `release/vX.Y.0` sākas no viena `main` komita. Tajā nonāk laidiena komiti un laidienam paredzēto labojumu kopijas. Laidiena komiti: `cargo xtask decisions --version X.Y.0` apkopo lēmumu failus failā `RECOMMENDED.md`; uzraksta laidiena piezīmes, `CHANGELOG.md` rindas, līdzautoru manifestu un momentuzņēmumu etalonus; pēc tam `cargo xtask release --version X.Y.0 --no-tag --skip-gate` iekomitē versijas numura paaugstinājumu. Labojumu, kas laidienam nepieciešams, vispirms sapludina `main` un pēc tam pārkopē ar `git cherry-pick -x`.
3. **Laidiena pārbaudes vārti.** Darbplūsmas `cut.yml` posms `gate` izpilda laidiena pārbaudes vārtu līmeni laidiena atzarā pašu uzturētā izpildītājā.
4. **Laidiena PR** `chore(release): X.Y.0` no laidiena zara uz `main`. To pārskata pirms taga izveides un nesapludina, kamēr tags neeksistē.
5. **Tags.** `cut.yml` posmā `tag` piešķir tagu `vX.Y.0` laidiena zara galam, kas izturējis pārbaudes, un tagu `split/vX.Y.0` atdalīšanas punktam, un palaiž `release.yml`. Šī darbplūsma izveido laidiena pakotnes, publicē GitHub laidienu ar tā pievienotajiem failiem, kā arī no tā paša koka ar tagu uzbūvē un publicē šo vietni.
6. **Sapludināšana atpakaļ.** Pēc taga izveides laidiena izvilkšanas pieprasījums tiek sapludināts zarā `main` ar sapludināšanas komitu.

Katrs laidiens pārraksta vietni, tāpēc tā vienmēr dokumentē jaunāko laidienu; vecākās versijas paliek [laidienu lapā](https://github.com/NeoTech/Camcraft/releases).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
