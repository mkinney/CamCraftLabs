+++
title = "Gates de teste"
description = "Três níveis de gate, executados localmente com cargo xtask gate."
weight = 3
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Os testes são executados localmente, em qualquer sistema operacional, por meio de um único comando do crate `xtask/` do workspace: `cargo xtask gate <tier>`. Há três níveis, para que uma alteração nunca fique retida por horas de testes não relacionados. Uma trilha leve separada serve à revisão.

| Nível | Quando | O que executa | Meta |
|---|---|---|---|
| `quick` | a cada alteração | somente os binários de teste e as funções de teste afetados pelo diff, em modo debug | 5 minutos ou menos |
| `batch` | antes de um lote de commits | todas as suítes em modo debug (exceto as lentas), as suítes de interface e o clippy | 20 minutos ou menos |
| `release` | em um corte de versão | tudo, inclusive as trilhas pesadas marcadas como ignoradas, que são executadas em modo release | o tempo que for necessário |

`cargo xtask gate light` executa as versões leves dos testes pesados (fixtures menores ou conjuntos reduzidos) em modo release, no momento da revisão e do merge.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Os logs vão para `gate-logs/<tier>-<timestamp>/`. Os scripts `scripts/gate.ps1` (PowerShell) e `scripts/gate.sh` (bash) são wrappers simples que repassam para `cargo xtask gate`. O próprio comando `cargo xtask gate` é o mesmo no Windows, no macOS e no Linux.

## Teste a alteração, não tudo

Uma correção é comprovada pelos testes que a fixam, executados um a um. Uma suíte inteira só é executada quando a alteração afeta o que essa suíte cobre; o cabeçalho de cada suíte indica os módulos que ela cobre (seu mapa de gate), e `quick` escolhe as suítes a partir desses mapas.

## Onde ficam os testes

- `crates/app/tests/`: testes do app e dos comandos, com fixtures compartilhadas em `tests/common/`.
- `crates/ui/tests/`: testes de interface que iniciam o app real; execute-os com o diretório de trabalho `crates/ui`.
- Cada um dos outros crates tem seus próprios testes. As saídas de referência (golden) de trajetórias da ferramenta e de código G ficam em `tests/golden/`.
- Os testes que levam mais de cerca de um minuto em modo debug são marcados com `#[ignore]`, com a respectiva trilha pesada indicada, e são executados no nível release.
- Os snapshots de pixels da interface são executados somente no nível release. Um pull request nunca altera um PNG de snapshot; testes estruturais verificam o que cada snapshot protege, na forma de texto válido em todos os sistemas operacionais.

## GitHub Actions

Os minutos do Actions têm um orçamento limitado, e um pull request não inicia nenhuma execução por si só. Cada push para `main` executa o nível batch em um runner auto-hospedado (`post-merge.yml`). `release.yml` compila e publica uma versão (e este site) a partir de uma tag `vX.Y.0`. Uma execução simples iniciada manualmente em uma branch compila como verificação e não publica nada; uma execução iniciada manualmente em uma tag `vX.Y.0` publica, como faz a etapa tag de `cut.yml`. Uma execução `site_only` a partir de uma branch `site/*` implanta o site sem uma versão. O workflow de corte (`cut.yml`) e o executor de testes de pull request (`pr-test.yml`) são iniciados manualmente e usam runners auto-hospedados.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
