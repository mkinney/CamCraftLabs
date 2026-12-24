+++
title = "Vydání"
description = "Verze, issues, pull requesty a uzávěrka vydání."
weight = 4
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Verze

Verze se řídí sémantickým verzováním a odvozují se z commitů v rozsahu uzávěrky (Conventional Commits: `feat:`, `fix:`, `docs:` a tak dále). Rozsah vede od předchozího tagu k bodu rozdělení a přidávají se k němu opravy zkopírované do uzávěrky:

| Commity v rozsahu uzávěrky | Vydání |
|---|---|
| nekompatibilní změna (`feat!:`, `fix!:` nebo patička `BREAKING CHANGE:`) | major (minor, dokud je číslo major 0) |
| jakýkoli `feat` | minor |
| jen `fix`, `perf` nebo `refactor` | žádné vlastní vydání; vyjde v příští verzi minor |
| jen `docs`, `test`, `ci`, `build` nebo `chore` | žádné vydání |

Vydávají se jen verze minor a major, jako tagy `vX.Y.0`.

## Od issue do main

Práce se sleduje jako issues na GitHubu, které se vybírají podle priority od `P1` do `P9`, nižší číslo dříve (`P1` nebezpečný nebo chybný výstup, pád nebo ztráta dat; `P2` nefunkční `main` nebo regrese bez náhradního postupu; `P3` chybné chování s náhradním postupem; `P4` až `P9` plánovaná práce, vylepšení, doladění a pozdější nápady), a váží se podle pracnosti (`effort:low` až `effort:max`).

1. **Přihlaste se** k issue komentářem dříve, než začnete psát kód.
2. **Vytvořte větev** z nejnovější `main` (`issue/<N>-<short-name>`).
3. **Opravte** issue s testem, který změnu zajistí, a každé přijaté rozhodnutí zaznamenejte do `docs/decisions/<N>-<slug>.md`.
4. **Ověřte bránou** pomocí `cargo xtask gate quick`.
5. **Otevřete koncept pull requestu**, který uvádí, co se změnilo, jak to bylo otestováno a co vyzkoušeno nebylo, obsahuje řádek `Changelog:` a končí `Fixes #N` (nebo `Refs #N` u částečné práce).
6. PR se označí jako připravený, jakmile projde svými branami, a potom jej **zreviduje** revizor, který jej nenapsal. `main` je chráněná: každá změna se do ní dostane přes pull request, a to jen pomocí slučovacích commitů.

PR typu `fix`, `perf`, `refactor` nebo `feat` se sloučí, jakmile je jeho revize bez výhrad, a to i nekompatibilní. Některé změny čekají také na správce, například ta, která uvolňuje některé pravidlo pro agenty, a stejně tak některé pull requesty zvenčí.

## Uzávěrka vydání

Uzávěrka probíhá v krocích: rozdělení, brána, tag, sloučení zpět. Do `main` se během ní dál slučuje.

1. **Seznam pro uzávěrku.** Správce rozhodne, které otevřené issues a pull requesty uzávěrka zahrne. Každý uvedený pull request, na který uzávěrka čeká, včetně nekompatibilních, se nejprve sloučí do `main`.
2. **Bod rozdělení.** Větev `release/vX.Y.0` začíná na jednom commitu větve `main`. Dostane commity vydání a kopie oprav pro uzávěrku. Commity vydání: `cargo xtask decisions --version X.Y.0` shromáždí soubory s rozhodnutími do `RECOMMENDED.md`; napíší se poznámky k vydání, řádky `CHANGELOG.md`, manifest přispěvatelů a referenční snímky; potom `cargo xtask release --version X.Y.0 --no-tag --skip-gate` zapíše commit se zvýšením verze. Oprava, kterou uzávěrka potřebuje, se nejprve sloučí do `main` a zkopíruje se pomocí `git cherry-pick -x`.
3. **Brána vydání.** Workflow `cut.yml` ve fázi `gate` spustí na větvi vydání úroveň release testovací brány na vlastním runneru.
4. **Pull request vydání** `chore(release): X.Y.0`, z release větve do `main`. Před vytvořením tagu projde revizí a se sloučením se čeká, dokud tag neexistuje.
5. **Tag.** `cut.yml`, fáze `tag`, označí tagem `vX.Y.0` vrchol release větve, který prošel kontrolní bránou, a tagem `split/vX.Y.0` bod oddělení a spustí `release.yml`. Tento workflow sestaví balíčky vydání, zveřejní na GitHubu vydání s jeho soubory a ze stejného otagovaného stromu sestaví a zveřejní tento web.
6. **Zpětné sloučení.** Po vytvoření tagu se pull request vydání sloučí do `main` pomocí slučovacího commitu.

Každé vydání přepíše web, takže web vždy dokumentuje nejnovější vydání; starší verze zůstávají na [stránce vydání](https://github.com/NeoTech/Camcraft/releases).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
