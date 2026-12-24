+++
title = "Gate di test"
description = "Tre livelli di gate, eseguiti in locale con cargo xtask gate."
weight = 3
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

I test si eseguono in locale, su qualsiasi sistema operativo, con un unico comando del crate `xtask/` del workspace: `cargo xtask gate <tier>`. I livelli sono tre, così una modifica non resta mai ferma per ore di test non correlati. Una corsia leggera separata serve per la revisione.

| Livello | Quando | Che cosa esegue | Obiettivo |
|---|---|---|---|
| `quick` | a ogni modifica | solo i binari di test e le funzioni di test toccati dal diff, in debug | 5 minuti o meno |
| `batch` | prima di un gruppo di commit | tutte le suite in debug tranne quelle lente, le suite dell'interfaccia e clippy | 20 minuti o meno |
| `release` | al taglio di una release | tutto, comprese le corsie pesanti ignorate che si eseguono in modalità release | tutto il tempo necessario |

`cargo xtask gate light` esegue le versioni leggere dei test pesanti (fixture più piccole o insiemi ridotti) in modalità release, al momento della revisione e del merge.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

I log vengono scritti in `gate-logs/<tier>-<timestamp>/`. Gli script `scripts/gate.ps1` (PowerShell) e `scripts/gate.sh` (bash) sono sottili wrapper che inoltrano a `cargo xtask gate`. Il comando `cargo xtask gate` in sé è lo stesso su Windows, macOS e Linux.

## Testare la modifica, non tutto

Una correzione è dimostrata dai test che la fissano, eseguiti uno per uno. Una suite completa si esegue solo quando la modifica tocca ciò che la suite copre; l'intestazione di ogni suite elenca i moduli che copre (la sua mappa dei gate) e `quick` sceglie le suite in base a queste mappe.

## Dove si trovano i test

- `crates/app/tests/`: test dell'app e dei comandi, con le fixture condivise in `tests/common/`.
- `crates/ui/tests/`: test dell'interfaccia che avviano l'app reale; vanno eseguiti con la directory di lavoro `crates/ui`.
- Ciascuno degli altri crate contiene i propri test. Gli output di riferimento (golden) del percorso dell'utensile e del G-code si trovano in `tests/golden/`.
- I test che in debug richiedono più di circa un minuto sono contrassegnati con `#[ignore]`, con l'indicazione della loro corsia pesante, e si eseguono nel livello release.
- Gli snapshot dei pixel dell'interfaccia si eseguono solo nel livello release. Una pull request non modifica mai il PNG di uno snapshot; i test strutturali verificano ciò che ogni snapshot protegge, sotto forma di testo valido su qualsiasi sistema operativo.

## GitHub Actions

I minuti di Actions sono contingentati e una pull request non avvia da sola alcuna esecuzione. Ogni push su `main` esegue il livello batch su un runner self-hosted (`post-merge.yml`). `release.yml` compila e pubblica una release (e questo sito) a partire da un tag `vX.Y.0`. Un'esecuzione semplice avviata a mano su un branch compila come verifica e non pubblica nulla; un'esecuzione avviata a mano su un tag `vX.Y.0` pubblica, come fa la fase tag di `cut.yml`. Un'esecuzione `site_only` da un branch `site/*` distribuisce il sito senza una release. Il workflow di taglio (`cut.yml`) e l'esecutore dei test delle pull request (`pr-test.yml`) si avviano a mano e usano runner self-hosted.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
