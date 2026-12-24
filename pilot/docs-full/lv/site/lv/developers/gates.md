+++
title = "Testu pārbaudes vārti"
description = "Trīs pārbaudes vārtu līmeņi, ko palaiž lokāli ar cargo xtask gate."
weight = 3
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Testus palaiž lokāli jebkurā operētājsistēmā ar vienu komandu no darbvietas `xtask/` crate pakotnes: `cargo xtask gate <tier>`. Ir trīs līmeņi, tāpēc izmaiņu nekad neaizkavē stundām ilgi ar to nesaistīti testi. Atsevišķa vieglo testu grupa paredzēta pārskatīšanai.

| Līmenis | Kad | Ko palaiž | Mērķa laiks |
|---|---|---|---|
| `quick` | katrai izmaiņai | tikai testu programmas un testu funkcijas, ko skar izmaiņas (diff), atkļūdošanas režīmā | Minūtes: 5 vai mazāk |
| `batch` | pirms komitu paketes | visas atkļūdošanas režīma testu kopas (izņemot lēnās), kā arī UI testu kopas un clippy | Minūtes: 20 vai mazāk |
| `release` | veidojot laidienu | viss, ieskaitot ignorētās smago testu grupas laidiena režīmā | tik ilgi, cik nepieciešams |

`cargo xtask gate light` palaiž smago testu vieglos dvīņus (ar mazākiem testa datiem vai samazinātām kopām) laidiena režīmā pārskatīšanas un sapludināšanas laikā.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Žurnāli tiek saglabāti mapē `gate-logs/<tier>-<timestamp>/`. Skripti `scripts/gate.ps1` (PowerShell) un `scripts/gate.sh` (bash) ir plāni ietinēji, kas pāradresē izsaukumu uz `cargo xtask gate`. Pati komanda `cargo xtask gate` ir vienāda operētājsistēmās Windows, macOS un Linux.

## Testējiet izmaiņu, nevis visu

Labojumu pierāda testi, kas to nostiprina un ko palaiž pa vienam. Visu testu kopu palaiž tikai tad, ja izmaiņa skar to, ko šī kopa pārklāj; katras kopas galvenē nosaukti moduļi, ko tā pārklāj (tās vārtu karte), un `quick` izvēlas testu kopas pēc šīm kartēm.

## Kur atrodas testi

- `crates/app/tests/`: lietotnes un komandu testi ar kopīgiem testa datiem mapē `tests/common/`.
- `crates/ui/tests/`: UI testi, kas palaiž īsto lietotni; palaidiet tos ar darba direktoriju `crates/ui`.
- Katrai no pārējām crate pakotnēm ir savi testi. Instrumenta trajektorijas un G koda etalonizvades atrodas mapē `tests/golden/`.
- Testi, kas atkļūdošanas režīmā ilgst vairāk par aptuveni minūti, ir atzīmēti ar `#[ignore]`, norādot to smago testu grupu, un tiek palaisti laidiena līmenī.
- UI pikseļu momentuzņēmumus palaiž tikai laidiena līmenī. Izmaiņu pieprasījums (pull request) nekad nemaina momentuzņēmuma PNG failu; strukturālie testi pārbauda to, ko sargā katrs momentuzņēmums, teksta veidā, kas ir spēkā visās operētājsistēmās.

## GitHub Actions

Actions minūtēm ir noteikts budžets, un izmaiņu pieprasījums pats nesāk nevienu izpildi. Katra nosūtīšana (push) uz `main` izpilda paketes līmeni pašu uzturētā izpildītājā (`post-merge.yml`). `release.yml` uzbūvē un publicē laidienu (un šo vietni) no `vX.Y.0` taga. Parasta, ar roku sākta izpilde atzarā veic būvēšanu kā pārbaudi un neko nepublicē; izpilde, kas ar roku sākta `vX.Y.0` tagam, publicē, tāpat kā to dara `cut.yml` taga posms. `site_only` izpilde no `site/*` atzara izvieto vietni bez laidiena. Laidiena darbplūsmu (`cut.yml`) un izmaiņu pieprasījumu testu izpildītāju (`pr-test.yml`) sāk ar roku, un tie izmanto pašu uzturētus izpildītājus.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
