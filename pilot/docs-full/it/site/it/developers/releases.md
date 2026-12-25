+++
title = "Release"
description = "Versioni, issue, pull request e il taglio della release."
weight = 4
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## Versioni

Le versioni seguono il versionamento semantico, ricavato dai commit dell'intervallo di taglio (Conventional Commits: `feat:`, `fix:`, `docs:` e così via). L'intervallo va dal tag precedente al punto di separazione, più le correzioni copiate nel taglio:

| Commit dell'intervallo di taglio | Release |
|---|---|
| una modifica incompatibile (`feat!:`, `fix!:` o un footer `BREAKING CHANGE:`) | major (minor finché il numero major è 0) |
| qualsiasi `feat` | minor |
| solo `fix`, `perf` o `refactor` | nessuna release propria; esce con la minor successiva |
| solo `docs`, `test`, `ci`, `build` o `chore` | nessuna release |

Il taglio si esegue solo per le release minor e major, come tag `vX.Y.0`.

## Dalla issue a main

Il lavoro è tracciato con le issue di GitHub, scelte per priorità da `P1` a `P9`, a partire dal numero più basso (`P1` output non sicuro o errato, un crash o una perdita di dati; `P2` un `main` non funzionante o una regressione senza soluzione alternativa; `P3` comportamento errato con una soluzione alternativa; da `P4` a `P9` lavoro pianificato, miglioramenti, rifiniture e idee per il futuro), e pesate in base all'impegno richiesto (da `effort:low` a `effort:max`).

1. **Prendere in carico** la issue con un commento prima di scrivere il codice.
2. **Creare un branch** dall'ultimo `main` (`issue/<N>-<short-name>`).
3. **Correggere** il problema con un test che fissa la modifica e registrare in `docs/decisions/<N>-<slug>.md` ogni decisione presa.
4. **Superare il gate** con `cargo xtask gate quick`.
5. **Aprire una pull request in bozza** che dica che cosa è cambiato, come è stato testato, che cosa non è stato provato, che contenga una riga `Changelog:` e termini con `Fixes #N` (o `Refs #N` per un lavoro parziale).
6. La PR viene contrassegnata come pronta una volta superati i suoi gate, poi viene **revisionata** da un revisore che non l'ha scritta. `main` è protetto: ogni modifica vi arriva tramite una pull request, solo con merge commit.

Una PR `fix`, `perf`, `refactor` o `feat` viene unita con il merge quando la sua revisione non ha più rilievi, anche se è incompatibile. Alcune modifiche attendono inoltre il maintainer, per esempio una che allenta una regola degli agenti, e così anche alcune pull request esterne.

## Il taglio della release

Un taglio procede così: separazione del branch, gate, tag, merge di ritorno. `main` continua a ricevere merge mentre il taglio è in corso.

1. **Elenco del taglio.** Il maintainer decide quali issue e pull request aperte sono incluse nel taglio. Ogni pull request elencata che il taglio attende, comprese quelle con modifiche incompatibili, viene prima unita con il merge in `main`.
2. **Punto di separazione.** Il branch `release/vX.Y.0` parte da un commit di `main`. Riceve i commit di release e le copie delle correzioni del taglio. I commit di release: `cargo xtask decisions --version X.Y.0` raccoglie i file delle decisioni in `RECOMMENDED.md`; vengono scritti le note di release, le righe di `CHANGELOG.md`, il manifest dei contributori e gli snapshot di riferimento (golden); poi `cargo xtask release --version X.Y.0 --no-tag --skip-gate` esegue il commit dell'incremento di versione. Una correzione necessaria al taglio viene prima unita con il merge in `main` e poi copiata con `git cherry-pick -x`.
3. **Gate di release.** Il workflow `cut.yml`, fase `gate`, esegue il livello release del gate sul branch di release su un runner self-hosted.
4. **PR di release** `chore(release): X.Y.0`, dal branch di release verso `main`. Viene revisionata prima del tag e tenuta in attesa finché il tag non esiste.
5. **Tag.** `cut.yml`, fase `tag`, assegna il tag `vX.Y.0` alla punta del branch di release che ha superato il gate e il tag `split/vX.Y.0` al punto di separazione, quindi avvia `release.yml`. Quel workflow compila i pacchetti di release, pubblica la release su GitHub con i suoi asset, e compila e pubblica questo sito dallo stesso albero con tag.
6. **Merge di ritorno.** Dopo il tag, la pull request di rilascio viene unita in `main` con un commit di merge.

Ogni rilascio sovrascrive il sito, che quindi documenta sempre l'ultima versione; le versioni precedenti restano nella [pagina dei rilasci](https://github.com/NeoTech/Camcraft/releases).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
