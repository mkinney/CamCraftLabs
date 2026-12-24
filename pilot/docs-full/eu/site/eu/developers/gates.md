+++
title = "Proba-ateak"
description = "Hiru ate-maila, lokalean exekutatzen direnak cargo xtask gate erabiliz."
weight = 3
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Probak lokalean exekutatzen dira, edozein sistema eragiletan, lan-eremuko `xtask/` crate-aren komando bakar baten bidez: `cargo xtask gate <tier>`. Hiru maila daude; beraz, aldaketa bat ez da inoiz geldirik geratzen zerikusirik ez duten orduetako proben zain. Aparteko errei arin bat dago berrikuspenerako.

| Maila | Noiz | Zer exekutatzen duen | Helburua |
|---|---|---|---|
| `quick` | aldaketa bakoitzean | diff-ak ukitzen dituen proba-bitarrak eta proba-funtzioak soilik, debug moduan | 5 minutu edo gutxiago |
| `batch` | commit sorta baten aurretik | debug moduko proba-multzo guztiak motelak izan ezik, interfazearen proba-multzoak eta clippy | 20 minutu edo gutxiago |
| `release` | argitalpen-mozketa batean | dena, alde batera utzitako errei astunak barne, release moduan | behar adina denbora |

`cargo xtask gate light` komandoak proba astunen biki arinak (datu-multzo txikiagoak edo murriztuak) exekutatzen ditu release moduan, berrikuspenean eta batzean.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Erregistroak `gate-logs/<tier>-<timestamp>/` karpetara doaz. `scripts/gate.ps1` (PowerShell) eta `scripts/gate.sh` (bash) scriptak `cargo xtask gate` komandora birbidaltzen duten bilgarri meheak dira. `cargo xtask gate` komandoa bera berdina da Windows, macOS eta Linux sistemetan.

## Probatu aldaketa, ez dena

Konponketa bat hura finkatzen duten probek frogatzen dute, banan-banan exekutatuta. Proba-multzo oso bat aldaketak multzo horrek estaltzen duena ukitzen duenean soilik exekutatzen da; multzo bakoitzaren goiburuak estaltzen dituen moduluak izendatzen ditu (bere ate-mapa), eta `quick` mailak mapa horietatik hautatzen ditu multzoak.

## Non dauden probak

- `crates/app/tests/`: aplikazioaren eta komandoen probak, `tests/common/` karpetako fixture partekatuekin.
- `crates/ui/tests/`: benetako aplikazioa abiarazten duten interfaze-probak; exekutatu `crates/ui` lan-direktorio gisa dutela.
- Gainerako crate bakoitzak bere probak ditu. Erreferentziazko (golden) erremintaren ibilbide eta G kode irteerak `tests/golden/` karpetan daude.
- Debug moduan minutu bat inguru baino gehiago behar duten probak `#[ignore]` atributuarekin markatzen dira, dagokien errei astuna izendatuta, eta release mailan exekutatzen dira.
- Interfazearen pixel-argazkiak release mailan soilik exekutatzen dira. Pull request batek ez du inoiz argazki baten PNG fitxategia aldatzen; egitura-probek argazki bakoitzak zaintzen duena egiaztatzen dute, sistema eragile guztietan balio duen testu gisa.

## GitHub Actions

Actions-en minutuak aurrekontupean daude, eta pull request batek ez du berez exekuziorik abiarazten. `main` adarrera egiten den push bakoitzak batch maila exekutatzen du norberak ostatatutako runner batean (`post-merge.yml`). `release.yml` fitxategiak argitalpen bat (eta gune hau) konpilatu eta argitaratzen du `vX.Y.0` etiketa batetik. Adar batean eskuz abiarazitako exekuzio arrunt batek egiaztapen gisa konpilatzen du eta ez du ezer argitaratzen; `vX.Y.0` etiketa batean eskuz abiarazitako exekuzio batek argitaratu egiten du, `cut.yml` fitxategiaren etiketa-etapak egiten duen bezala. `site/*` adar batetik egindako `site_only` exekuzio batek gunea zabaltzen du argitalpenik gabe. Mozketaren lan-fluxua (`cut.yml`) eta pull requesten proba-exekutatzailea (`pr-test.yml`) eskuz abiarazten dira eta norberak ostatatutako runnerrak erabiltzen dituzte.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
