+++
title = "Lansări"
description = "Versiuni, issue-uri, pull request-uri și pregătirea lansării."
weight = 4
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Versiuni

Numerele de versiune respectă versionarea semantică și sunt derivate din commit-urile din intervalul lansării (Conventional Commits: `feat:`, `fix:`, `docs:` și așa mai departe). Intervalul se întinde de la eticheta anterioară până la punctul de separare, plus corecțiile copiate în lansare:

| Commit-urile din intervalul lansării | Lansare |
|---|---|
| o modificare incompatibilă (`feat!:`, `fix!:` sau un subsol `BREAKING CHANGE:`) | majoră (minoră cât timp numărul major este 0) |
| orice `feat` | minoră |
| numai `fix`, `perf` sau `refactor` | fără lansare proprie; este inclusă în următoarea versiune minoră |
| numai `docs`, `test`, `ci`, `build` sau `chore` | nicio lansare |

Se pregătesc numai lansări minore și majore, sub formă de etichete `vX.Y.0`.

## De la issue la main

Activitatea este urmărită prin issue-uri GitHub, alese după prioritate de la `P1` la `P9`, cele cu număr mai mic având întâietate (`P1` rezultat nesigur sau greșit, o cădere a programului sau pierdere de date; `P2` un `main` defect sau o regresie fără soluție de ocolire; `P3` comportament greșit cu soluție de ocolire; de la `P4` la `P9` lucrări planificate, îmbunătățiri, finisări și idei pentru mai târziu), și ponderate după efort (de la `effort:low` la `effort:max`).

1. **Revendicați** issue-ul printr-un comentariu înainte de a scrie cod.
2. **Creați o ramură** din cel mai recent `main` (`issue/<N>-<short-name>`).
3. **Corectați** problema, cu un test care fixează modificarea, și consemnați orice decizie luată în `docs/decisions/<N>-<slug>.md`.
4. **Verificați** prin poartă, cu `cargo xtask gate quick`.
5. **Deschideți un pull request în stadiu de ciornă** care spune ce s-a modificat, cum a fost testat, ce nu a fost exersat, conține un rând `Changelog:` și se încheie cu `Fixes #N` (sau `Refs #N` pentru o lucrare parțială).
6. PR-ul este marcat ca pregătit după ce trece porțile, apoi este **revizuit** de un revizor care nu l-a scris. `main` este protejat: orice modificare ajunge în el printr-un pull request, numai cu commit-uri de tip merge.

Un PR `fix`, `perf`, `refactor` sau `feat` se integrează după ce revizuirea sa nu mai are observații, chiar și unul cu modificări incompatibile. Unele modificări așteaptă în plus aprobarea responsabilului proiectului, de exemplu una care relaxează o regulă a agenților, precum și unele pull request-uri din exterior.

## Pregătirea lansării

Pregătirea unei lansări parcurge etapele: separare, poartă, etichetare, integrare înapoi. `main` continuă să primească integrări în timpul acesta.

1. **Lista lansării.** Responsabilul proiectului decide ce issue-uri și pull request-uri deschise include lansarea. Fiecare pull request din listă pe care lansarea îl așteaptă, inclusiv cele cu modificări incompatibile, se integrează mai întâi în `main`.
2. **Punctul de separare.** Ramura `release/vX.Y.0` pornește de la un commit din `main`. Ea primește commit-urile de lansare și copiile corecțiilor incluse în lansare. Commit-urile de lansare: `cargo xtask decisions --version X.Y.0` adună fișierele de decizii în `RECOMMENDED.md`; se scriu notele de lansare, rândurile din `CHANGELOG.md`, manifestul contribuitorilor și instantaneele de referință; apoi `cargo xtask release --version X.Y.0 --no-tag --skip-gate` face commit cu incrementarea versiunii. O corecție de care lansarea are nevoie se integrează mai întâi în `main` și se copiază cu `git cherry-pick -x`.
3. **Poarta de lansare.** Fluxul `cut.yml`, etapa `gate`, rulează nivelul de poartă release pe ramura de lansare, pe un runner găzduit local.
4. **PR-ul de lansare** `chore(release): X.Y.0`, din ramura de lansare în `main`. Este revizuit înainte de etichetare și reținut până când eticheta există.
5. **Etichetare.** `cut.yml`, etapa `tag`, pune eticheta `vX.Y.0` pe vârful verificat al ramurii de lansare și eticheta `split/vX.Y.0` pe punctul de separare, apoi pornește `release.yml`. Acest flux compilează pachetele de lansare, publică lansarea GitHub cu fișierele sale și compilează și publică acest site din același arbore etichetat.
6. **Integrarea înapoi.** După crearea tagului, pull request-ul de lansare se integrează în `main` cu un commit de merge.

Fiecare lansare suprascrie site-ul, astfel încât acesta documentează întotdeauna cea mai recentă versiune; versiunile mai vechi rămân pe [pagina de lansări](https://github.com/NeoTech/Camcraft/releases).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
