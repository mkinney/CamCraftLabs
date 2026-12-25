+++
title = "Lançamentos"
description = "Versões, issues, pull requests e o corte de versão."
weight = 4
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Versões

As versões seguem o versionamento semântico, derivado dos commits do intervalo do corte (Conventional Commits: `feat:`, `fix:`, `docs:` e assim por diante). O intervalo vai da tag anterior até o ponto de divisão, mais as correções copiadas para o corte:

| Commits do intervalo do corte | Versão |
|---|---|
| uma alteração incompatível (`feat!:`, `fix!:` ou um rodapé `BREAKING CHANGE:`) | principal (secundária enquanto o número principal for 0) |
| qualquer `feat` | secundária |
| somente `fix`, `perf` ou `refactor` | nenhuma versão própria; sai na próxima versão secundária |
| somente `docs`, `test`, `ci`, `build` ou `chore` | nenhuma versão |

Somente versões secundárias e principais passam por um corte, como tags `vX.Y.0`.

## Da issue até a main

O trabalho é acompanhado em issues do GitHub, escolhidas por prioridade de `P1` a `P9`, as de número menor primeiro (`P1` saída insegura ou errada, uma falha ou perda de dados; `P2` uma `main` quebrada ou uma regressão sem solução de contorno; `P3` comportamento errado com solução de contorno; `P4` a `P9` trabalho planejado, melhorias, acabamento e ideias para depois), e ponderadas pelo esforço (`effort:low` a `effort:max`).

1. **Assuma** a issue com um comentário antes de escrever código.
2. **Crie a branch** a partir da `main` mais recente (`issue/<N>-<short-name>`).
3. **Corrija** com um teste que fixe a alteração e registre qualquer decisão tomada em `docs/decisions/<N>-<slug>.md`.
4. **Valide** com `cargo xtask gate quick`.
5. **Abra um pull request em rascunho** que informe o que mudou, como foi testado, o que não foi exercitado, uma linha `Changelog:`, e que termine com `Fixes #N` (ou `Refs #N` para trabalho parcial).
6. O PR é marcado como pronto quando passa nos seus gates e depois é **revisado** por um revisor que não o escreveu. A `main` é protegida: toda alteração chega a ela por meio de um pull request, somente com commits de merge.

Um PR `fix`, `perf`, `refactor` ou `feat` recebe merge assim que sua revisão não tiver pendências, mesmo que seja incompatível. Algumas alterações também aguardam o mantenedor, como uma que afrouxe uma regra dos agentes, assim como alguns pull requests externos.

## O corte de versão

Um corte passa por divisão, gate, tag e merge de volta. A `main` continua recebendo merges enquanto ele está em andamento.

1. **Lista do corte.** O mantenedor decide quais issues e pull requests abertos o corte inclui. Cada pull request listado pelo qual o corte espera, inclusive os incompatíveis, recebe merge na `main` primeiro.
2. **Ponto de divisão.** A branch `release/vX.Y.0` começa em um commit da `main`. Ela recebe os commits de versão e as cópias das correções do corte. Os commits de versão: `cargo xtask decisions --version X.Y.0` reúne os arquivos de decisão em `RECOMMENDED.md`; as notas da versão, as linhas do `CHANGELOG.md`, o manifesto de colaboradores e os snapshots de referência (golden) são escritos; depois `cargo xtask release --version X.Y.0 --no-tag --skip-gate` faz o commit do incremento de versão. Uma correção de que o corte precisa recebe merge primeiro na `main` e é copiada com `git cherry-pick -x`.
3. **Gate de versão.** O workflow `cut.yml`, etapa `gate`, executa o nível de gate release na branch de versão em um runner auto-hospedado.
4. **PR de versão** `chore(release): X.Y.0`, da branch de versão para a `main`. Ele é revisado antes da tag e fica retido até que a tag exista.
5. **Tag.** `cut.yml`, etapa `tag`, cria a tag `vX.Y.0` na ponta da branch de versão que passou pelo gate e a tag `split/vX.Y.0` no ponto de divisão, e inicia `release.yml`. Esse workflow compila os pacotes da versão, publica a versão no GitHub com seus artefatos, e compila e publica este site a partir da mesma árvore com a tag.
6. **Mesclagem de volta.** Depois da tag, o pull request de release é mesclado em `main` com um commit de merge.

Cada release sobrescreve o site, portanto ele sempre documenta a release mais recente; as versões anteriores continuam na [página de releases](https://github.com/NeoTech/Camcraft/releases).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
