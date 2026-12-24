+++
title = "Versions publicades"
description = "Números de versió, incidències, pull requests i el tall de versió."
weight = 4
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Números de versió

Els números de versió segueixen el versionat semàntic, derivat dels commits de l'interval del tall (Conventional Commits: `feat:`, `fix:`, `docs:`, etc.). L'interval va de l'etiqueta anterior al punt de separació, més les correccions copiades al tall:

| Commits de l'interval del tall | Versió publicada |
|---|---|
| un canvi que trenca la compatibilitat (`feat!:`, `fix!:` o un peu `BREAKING CHANGE:`) | major (menor mentre el número major sigui 0) |
| qualsevol `feat` | menor |
| només `fix`, `perf` o `refactor` | cap versió pròpia; s'inclou a la següent versió menor |
| només `docs`, `test`, `ci`, `build` o `chore` | cap versió |

Només es fa el tall de les versions menors i majors, com a etiquetes `vX.Y.0`.

## De la incidència a main

La feina es gestiona com a incidències de GitHub, triades per prioritat de `P1` a `P9`, primer les del número més baix (`P1` sortida insegura o errònia, una fallada del programa o pèrdua de dades; `P2` una `main` trencada o una regressió sense cap solució alternativa; `P3` comportament erroni amb una solució alternativa; de `P4` a `P9` feina planificada, millores, acabats de detall i idees per a més endavant), i ponderades per l'esforç (de `effort:low` a `effort:max`).

1. **Assigneu-vos** la incidència amb un comentari abans d'escriure codi.
2. **Creeu una branca** a partir de l'última `main` (`issue/<N>-<short-name>`).
3. **Corregiu**-la amb una prova que fixi el canvi, i registreu qualsevol decisió presa a `docs/decisions/<N>-<slug>.md`.
4. **Passeu-la per la porta** amb `cargo xtask gate quick`.
5. **Obriu una pull request en esborrany** que digui què ha canviat, com s'ha provat, què no s'ha exercitat, una línia `Changelog:`, i que acabi amb `Fixes #N` (o `Refs #N` per a una feina parcial).
6. La PR es marca com a preparada quan supera les seves portes, i després la **revisa** un revisor que no l'ha escrita. `main` està protegida: tots els canvis hi arriben mitjançant una pull request, només amb commits de fusió.

Una PR `fix`, `perf`, `refactor` o `feat` es fusiona quan la seva revisió no té objeccions, també si trenca la compatibilitat. Alguns canvis també esperen el responsable del manteniment, com ara un que relaxi una regla dels agents, i també algunes pull requests externes.

## El tall de versió

Un tall segueix aquests passos: separació, porta, etiqueta i fusió de tornada. `main` continua rebent fusions mentre es fa.

1. **Llista del tall.** El responsable del manteniment decideix quines incidències i pull requests obertes inclou el tall. Cada pull request de la llista que el tall espera, incloses les que trenquen la compatibilitat, es fusiona primer a `main`.
2. **Punt de separació.** La branca `release/vX.Y.0` comença en un commit de `main`. Rep els commits de la versió i les còpies de les correccions del tall. Els commits de la versió: `cargo xtask decisions --version X.Y.0` recull els fitxers de decisions a `RECOMMENDED.md`; s'escriuen les notes de la versió, les files de `CHANGELOG.md`, el manifest de col·laboradors i les captures de referència; després `cargo xtask release --version X.Y.0 --no-tag --skip-gate` fa el commit de l'increment de versió. Una correcció que el tall necessita es fusiona primer a `main` i es copia amb `git cherry-pick -x`.
3. **Porta de la versió.** El flux de treball `cut.yml`, etapa `gate`, executa el nivell de porta release a la branca de la versió en un executor autoallotjat.
4. **PR de versió** `chore(release): X.Y.0`, de la branca de versió cap a `main`. Es revisa abans de l'etiqueta i es reté fins que l'etiqueta existeix.
5. **Etiqueta.** `cut.yml`, etapa `tag`, etiqueta com a `vX.Y.0` l'extrem de la branca de versió que ha superat els controls i com a `split/vX.Y.0` el punt de separació, i inicia `release.yml`. Aquest flux de treball construeix els paquets de la versió, publica la versió a GitHub amb els seus fitxers adjunts, i construeix i publica aquest lloc web a partir del mateix arbre etiquetat.
6. **Fusió de tornada.** Després de l'etiqueta, el pull request de la versió es fusiona a `main` amb un commit de fusió.

Cada versió sobreescriu el lloc web, de manera que aquest sempre documenta la versió més recent; les versions anteriors es mantenen a la [pàgina de versions](https://github.com/NeoTech/Camcraft/releases).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
