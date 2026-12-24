+++
title = "Gates de teste"
description = "Três níveis de gate, executados localmente com cargo xtask gate."
weight = 3
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Os testes são executados localmente, em qualquer sistema operativo, através de um único comando do crate `xtask/` do workspace: `cargo xtask gate <tier>`. Existem três níveis, para que uma alteração nunca fique retida por horas de testes não relacionados. Uma via leve separada serve a revisão.

| Nível | Quando | O que executa | Objetivo |
|---|---|---|---|
| `quick` | a cada alteração | apenas os binários de teste e as funções de teste afetados pelo diff, em modo debug | 5 minutos ou menos |
| `batch` | antes de um lote de commits | todos os conjuntos de testes em modo debug (exceto os lentos), os conjuntos de testes da interface e o clippy | 20 minutos ou menos |
| `release` | num corte de versão | tudo, incluindo as vias pesadas marcadas como ignoradas, em modo release | o tempo que for necessário |

`cargo xtask gate light` executa as versões leves dos testes pesados (fixtures mais pequenas ou conjuntos reduzidos) em modo release, no momento da revisão e do merge.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Os registos vão para `gate-logs/<tier>-<timestamp>/`. Os scripts `scripts/gate.ps1` (PowerShell) e `scripts/gate.sh` (bash) são wrappers simples que reencaminham para `cargo xtask gate`. O próprio comando `cargo xtask gate` é o mesmo no Windows, no macOS e no Linux.

## Teste a alteração, não tudo

Uma correção é comprovada pelos testes que a fixam, executados um a um. Um conjunto de testes inteiro só é executado quando a alteração afeta o que esse conjunto cobre; o cabeçalho de cada conjunto indica os módulos que cobre (o seu mapa de gate), e `quick` escolhe os conjuntos a partir desses mapas.

## Onde estão os testes

- `crates/app/tests/`: testes da aplicação e dos comandos, com fixtures partilhadas em `tests/common/`.
- `crates/ui/tests/`: testes da interface que iniciam a aplicação real; execute-os com o diretório de trabalho `crates/ui`.
- Cada um dos outros crates tem os seus próprios testes. As saídas de referência (golden) de trajetórias do utensílio e de código G estão em `tests/golden/`.
- Os testes que demoram mais de cerca de um minuto em modo debug são marcados com `#[ignore]`, com a respetiva via pesada indicada, e são executados no nível release.
- Os snapshots de píxeis da interface são executados apenas no nível release. Um pull request nunca altera um PNG de snapshot; os testes estruturais verificam o que cada snapshot protege, sob a forma de texto válido em todos os sistemas operativos.

## GitHub Actions

Os minutos do Actions têm um orçamento limitado, e um pull request não inicia por si só nenhuma execução. Cada push para o `main` executa o nível batch num runner auto-alojado (`post-merge.yml`). `release.yml` compila e publica uma versão (e este site) a partir de uma tag `vX.Y.0`. Uma execução simples iniciada manualmente num ramo compila como verificação e não publica nada; uma execução iniciada manualmente numa tag `vX.Y.0` publica, tal como faz a etapa tag de `cut.yml`. Uma execução `site_only` a partir de um ramo `site/*` disponibiliza o site sem uma versão. O workflow de corte (`cut.yml`) e o executor de testes de pull request (`pr-test.yml`) são iniciados manualmente e utilizam runners auto-alojados.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
