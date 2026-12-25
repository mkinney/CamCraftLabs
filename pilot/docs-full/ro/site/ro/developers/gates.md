+++
title = "Porți de testare"
description = "Trei niveluri de porți, rulate local cu cargo xtask gate."
weight = 3
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Testele se rulează local, pe orice sistem de operare, printr-o singură comandă din crate-ul `xtask/` al workspace-ului: `cargo xtask gate <tier>`. Există trei niveluri, astfel încât o modificare nu este niciodată întârziată de ore întregi de teste fără legătură cu ea. O suită ușoară separată servește la revizuire.

| Nivel | Când | Ce rulează | Țintă |
|---|---|---|---|
| `quick` | la fiecare modificare | numai executabilele de test și funcțiile de test atinse de diff, în modul debug | 5 minute sau mai puțin |
| `batch` | înaintea unui lot de commit-uri | toate suitele în modul debug, cu excepția celor lente, suitele de interfață și clippy | 20 minute sau mai puțin |
| `release` | la pregătirea unei lansări | totul, inclusiv suitele grele ignorate, în modul release | cât este necesar |

`cargo xtask gate light` rulează variantele ușoare ale testelor grele (cu date de test mai mici sau seturi reduse) în modul release, la revizuire și la integrare.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Jurnalele se scriu în `gate-logs/<tier>-<timestamp>/`. Scripturile `scripts/gate.ps1` (PowerShell) și `scripts/gate.sh` (bash) sunt învelișuri subțiri care transmit apelul către `cargo xtask gate`. Comanda `cargo xtask gate` în sine este aceeași pe Windows, macOS și Linux.

## Testați modificarea, nu totul

O corecție este dovedită de testele care o fixează, rulate unul câte unul. O suită întreagă se rulează numai atunci când modificarea atinge ceea ce acoperă suita respectivă; antetul fiecărei suite numește modulele pe care le acoperă (harta porții sale), iar `quick` alege suitele pe baza acestor hărți.

## Unde se află testele

- `crates/app/tests/`: testele pentru app și pentru comenzi, cu datele de test comune în `tests/common/`.
- `crates/ui/tests/`: teste de interfață care pornesc aplicația reală; rulați-le cu directorul de lucru `crates/ui`.
- Fiecare dintre celelalte crate-uri își conține propriile teste. Rezultatele de referință pentru traseele de sculă și G-code se află în `tests/golden/`.
- Testele care durează mai mult de aproximativ un minut în modul debug sunt marcate cu `#[ignore]`, cu numele suitei grele indicat, și se rulează în nivelul release.
- Instantaneele de pixeli ale interfeței se rulează numai în nivelul release. Un pull request nu modifică niciodată un PNG de instantaneu; testele structurale verifică ceea ce protejează fiecare instantaneu, sub formă de text valabil pe orice sistem de operare.

## GitHub Actions

Minutele Actions sunt limitate de un buget, iar un pull request nu pornește singur nicio execuție. Fiecare push pe `main` rulează nivelul batch pe un runner găzduit local (`post-merge.yml`). `release.yml` compilează și publică o lansare (și acest site) dintr-o etichetă `vX.Y.0`. O execuție simplă pornită manual pe o ramură compilează doar ca verificare și nu publică nimic; o execuție pornită manual pe o etichetă `vX.Y.0` publică, la fel ca etapa tag din `cut.yml`. O execuție `site_only` dintr-o ramură `site/*` publică site-ul fără o lansare. Fluxul de pregătire a lansării (`cut.yml`) și executorul de teste pentru pull request-uri (`pr-test.yml`) sunt pornite manual și folosesc runnere găzduite local.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
