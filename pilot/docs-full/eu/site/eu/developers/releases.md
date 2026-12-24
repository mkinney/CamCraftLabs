+++
title = "Argitalpenak"
description = "Bertsioak, gaiak, pull requestak eta argitalpen-mozketa."
weight = 4
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Bertsioak

Bertsioek bertsio semantikoa jarraitzen dute, mozketa-tarteko commit-etatik eratorrita (Conventional Commits: `feat:`, `fix:`, `docs:` eta abar). Tartea aurreko etiketatik banaketa-puntura doa, gehi mozketara kopiatutako konponketak:

| Mozketa-tarteko commit-ak | Argitalpena |
|---|---|
| bateragarritasuna hausten duen aldaketa bat (`feat!:`, `fix!:` edo `BREAKING CHANGE:` oin-oharra) | nagusia (txikia, bertsio nagusia 0 den bitartean) |
| edozein `feat` | txikia |
| `fix`, `perf` edo `refactor` soilik | ez du berezko argitalpenik; hurrengo bertsio txikian argitaratzen da |
| `docs`, `test`, `ci`, `build` edo `chore` soilik | argitalpenik ez |

Bertsio txikiak eta nagusiak soilik mozten dira, `vX.Y.0` etiketa gisa.

## Gaitik main adarrera

Lanaren jarraipena GitHub gaien bidez egiten da; lehentasunaren arabera hautatzen dira, `P1` eta `P9` artean, txikiena lehenik (`P1` irteera ez-segurua edo okerra, kraskadura bat edo datu-galera; `P2` hondatutako `main` adarra edo konponbide alternatiborik gabeko atzerapauso bat; `P3` portaera okerra, konponbide alternatiboa duena; `P4` eta `P9` artean planifikatutako lana, hobekuntzak, akabera-lanak eta geroko ideiak), eta ahaleginaren arabera haztatzen dira (`effort:low` eta `effort:max` artean).

1. **Hartu zure gain** gaia iruzkin baten bidez, kodea idatzi aurretik.
2. **Sortu adarra** `main` adarraren azken egoeratik (`issue/<N>-<short-name>`).
3. **Konpondu** gaia aldaketa finkatzen duen proba batekin, eta erregistratu hartutako edozein erabaki `docs/decisions/<N>-<slug>.md` fitxategian.
4. **Pasatu atea** `cargo xtask gate quick` komandoarekin.
5. **Ireki pull request zirriborro bat**, adierazten duena zer aldatu den, nola probatu den, zer ez den probatu eta `Changelog:` lerro bat, eta amaieran `Fixes #N` duena (edo `Refs #N` lan partzialerako).
6. PRa prest dagoela markatzen da bere ateak gainditzen dituenean, eta ondoren idatzi ez duen berrikusle batek **berrikusten du**. `main` adarra babestuta dago: aldaketa guztiak pull request baten bidez iristen dira hara, merge commit-ekin soilik.

`fix`, `perf`, `refactor` edo `feat` motako PR bat bere berrikuspena garbi dagoenean batzen da, bateragarritasuna hausten duena ere bai. Aldaketa batzuek mantentzailearen zain ere egon behar dute, hala nola agenteen arau bat lasaitzen duen aldaketa batek, eta kanpoko pull request batzuek.

## Argitalpen-mozketa

Mozketa batek urrats hauek ditu: banatu, atea pasatu, etiketatu eta atzera batu. `main` adarrak aldaketak batzen jarraitzen du mozketa egiten den bitartean.

1. **Mozketa-zerrenda.** Mantentzaileak erabakitzen du zein gai eta pull request ireki sartzen diren mozketan. Zerrendako pull requesten artean mozketak itxaroten dituen bakoitza, bateragarritasuna hausten dutenak barne, lehenik `main` adarrera batzen da.
2. **Banaketa-puntua.** `release/vX.Y.0` adarra `main` adarraren commit batean hasten da. Argitalpen-commit-ak eta mozketako konponketen kopiak jasotzen ditu. Argitalpen-commit-ak: `cargo xtask decisions --version X.Y.0` komandoak erabaki-fitxategiak `RECOMMENDED.md` fitxategian biltzen ditu; argitalpen-oharrak, `CHANGELOG.md` fitxategiko errenkadak, laguntzaileen manifestua eta argazkien erreferentziak (golden) idazten dira; ondoren, `cargo xtask release --version X.Y.0 --no-tag --skip-gate` komandoak bertsio-igoeraren commit-a egiten du. Mozketak behar duen konponketa bat lehenik `main` adarrera batzen da eta `git cherry-pick -x` erabiliz kopiatzen da.
3. **Argitalpen-atea.** `cut.yml` lan-fluxuak, `gate` etapan, argitalpen-atearen maila exekutatzen du argitalpen-adarrean, norberak ostatatutako runner batean.
4. **Argitalpen-PRa** `chore(release): X.Y.0`, argitalpen-adarretik `main` adarrera. Etiketa jarri aurretik berrikusten da, eta etiketa sortu arte atxikitzen da.
5. **Etiketa.** `cut.yml` fitxategiak, `tag` fasean, atea gainditu duen argitalpen-adarraren puntari `vX.Y.0` etiketa jartzen dio, eta banatze-puntuari `split/vX.Y.0` etiketa, eta `release.yml` abiarazten du. Lan-fluxu horrek argitalpen-paketeak eraikitzen ditu, GitHub-eko argitalpena bere fitxategi erantsiekin argitaratzen du, eta gune hau etiketatutako zuhaitz beretik eraiki eta argitaratzen du.
6. **Atzera bateratzea.** Etiketa jarri ondoren, argitalpeneko pull request-a `main` adarrean bateratzen da, bateratze-commit batekin.

Argitalpen bakoitzak gunea gainidazten du, beraz, beti azken argitalpena dokumentatzen du; bertsio zaharragoak [argitalpenen orrian](https://github.com/NeoTech/Camcraft/releases) geratzen dira.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
