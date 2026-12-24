+++
title = "Testovací brány"
description = "Tři úrovně bran, spouštěné lokálně příkazem cargo xtask gate."
weight = 3
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Testy se spouštějí lokálně, v libovolném OS, jedním příkazem z crate `xtask/` pracovního prostoru: `cargo xtask gate <tier>`. Úrovně jsou tři, takže změnu nikdy nezdržují hodiny nesouvisejících testů. Pro revizi slouží samostatný lehký běh.

| Úroveň | Kdy | Co spouští | Cíl |
|---|---|---|---|
| `quick` | každá změna | jen testovací binární programy a testovací funkce, kterých se dotýká diff, v režimu debug | 5 minut nebo méně |
| `batch` | před dávkou commitů | všechny sady v režimu debug kromě pomalých, sady testů uživatelského rozhraní a clippy | 20 minut nebo méně |
| `release` | při uzávěrce vydání | všechno, včetně přeskakovaných náročných běhů v režimu release | tak dlouho, jak je potřeba |

`cargo xtask gate light` spouští v režimu release lehké obdoby náročných testů (menší testovací data nebo zmenšené sady), a to při revizi a sloučení.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Protokoly se ukládají do `gate-logs/<tier>-<timestamp>/`. Skripty `scripts/gate.ps1` (PowerShell) a `scripts/gate.sh` (bash) jsou tenké obálky, které volání předávají příkazu `cargo xtask gate`. Samotný příkaz `cargo xtask gate` je stejný ve Windows, macOS i Linuxu.

## Testujte změnu, ne všechno

Opravu dokazují testy, které ji zajišťují, spouštěné jeden po druhém. Celá sada se spouští jen tehdy, když se změna dotýká toho, co sada pokrývá; záhlaví každé sady uvádí moduly, které pokrývá (její mapa brány), a `quick` vybírá sady podle těchto map.

## Kde jsou testy

- `crates/app/tests/`: testy aplikace a příkazů se sdílenými testovacími daty v `tests/common/`.
- `crates/ui/tests/`: testy uživatelského rozhraní, které spouštějí skutečnou aplikaci; spouštějte je s pracovním adresářem `crates/ui`.
- Každý další crate má vlastní testy. Referenční výstupy drah nástroje a G-kódu jsou v `tests/golden/`.
- Testy, které v režimu debug trvají déle než přibližně minutu, jsou označeny `#[ignore]` s uvedením svého náročného běhu a spouštějí se v úrovni release.
- Pixelové snímky uživatelského rozhraní se spouštějí jen v úrovni release. Pull request nikdy nemění PNG snímku; strukturální testy ověřují to, co každý snímek hlídá, formou textu, který platí v každém OS.

## GitHub Actions

Minuty Actions jsou omezeny rozpočtem a pull request sám od sebe žádný běh nespustí. Každý push do `main` spustí úroveň batch na vlastním runneru (`post-merge.yml`). `release.yml` sestaví a zveřejní vydání (a tento web) z tagu `vX.Y.0`. Obyčejný běh spuštěný ručně na větvi provede sestavení jako kontrolu a nic nezveřejní; běh spuštěný ručně na tagu `vX.Y.0` zveřejňuje, stejně jako fáze tag v `cut.yml`. Běh `site_only` z větve `site/*` nasadí web bez vydání. Workflow uzávěrky (`cut.yml`) a spouštěč testů pull requestů (`pr-test.yml`) se spouštějí ručně a používají vlastní runnery.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
