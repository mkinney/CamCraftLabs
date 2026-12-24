+++
title = "Lançamentos"
description = "Versões, issues, pull requests e o corte de versão."
weight = 4
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Versões

As versões seguem o versionamento semântico, derivado dos commits do intervalo do corte (Conventional Commits: `feat:`, `fix:`, `docs:` e assim por diante). O intervalo vai da tag anterior até ao ponto de divisão, mais as correções copiadas para o corte:

| Commits do intervalo do corte | Versão |
|---|---|
| uma alteração incompatível (`feat!:`, `fix!:` ou um rodapé `BREAKING CHANGE:`) | principal (secundária enquanto o número principal for 0) |
| qualquer `feat` | secundária |
| apenas `fix`, `perf` ou `refactor` | nenhuma versão própria; é incluído na próxima versão secundária |
| apenas `docs`, `test`, `ci`, `build` ou `chore` | nenhuma versão |

Apenas as versões secundárias e principais passam por um corte, como tags `vX.Y.0`.

## Da issue até ao main

O trabalho é acompanhado em issues do GitHub, escolhidas por prioridade de `P1` a `P9`, as de número mais baixo primeiro (`P1` saída insegura ou errada, uma falha abrupta ou perda de dados; `P2` um `main` com defeito ou uma regressão sem solução alternativa; `P3` comportamento errado com solução alternativa; `P4` a `P9` trabalho planeado, melhorias, acabamentos e ideias para mais tarde), e ponderadas pelo esforço (`effort:low` a `effort:max`).

1. **Reserve** a issue com um comentário antes de escrever código.
2. **Crie o ramo** a partir do `main` mais recente (`issue/<N>-<short-name>`).
3. **Corrija** a issue com um teste que fixe a alteração e registe qualquer decisão tomada em `docs/decisions/<N>-<slug>.md`.
4. **Valide** com `cargo xtask gate quick`.
5. **Abra um pull request em rascunho** que indique o que mudou, como foi testado, o que não foi exercitado, uma linha `Changelog:`, e que termine com `Fixes #N` (ou `Refs #N` para trabalho parcial).
6. O PR é marcado como pronto quando os seus gates passam e é depois **revisto** por um revisor que não o escreveu. O `main` está protegido: todas as alterações chegam a ele através de um pull request, apenas com commits de merge.

Um PR `fix`, `perf`, `refactor` ou `feat` recebe merge assim que a sua revisão não tenha pendências, mesmo que seja incompatível. Algumas alterações também aguardam o responsável pela manutenção, como uma que torne menos rígida uma regra dos agentes, assim como alguns pull requests externos.

## O corte de versão

Um corte passa por divisão, gate, tag e merge de volta. O `main` continua a receber merges enquanto o corte decorre.

1. **Lista do corte.** O responsável pela manutenção decide que issues e pull requests abertos o corte inclui. Cada pull request da lista pelo qual o corte espera, incluindo os incompatíveis, recebe primeiro merge no `main`.
2. **Ponto de divisão.** O ramo `release/vX.Y.0` começa num commit do `main`. Recebe os commits de versão e as cópias das correções do corte. Os commits de versão: `cargo xtask decisions --version X.Y.0` reúne os ficheiros de decisão em `RECOMMENDED.md`; são escritos as notas da versão, as linhas do `CHANGELOG.md`, o manifesto de colaboradores e os snapshots de referência (golden); depois `cargo xtask release --version X.Y.0 --no-tag --skip-gate` faz o commit do incremento de versão. Uma correção de que o corte precise recebe primeiro merge no `main` e é copiada com `git cherry-pick -x`.
3. **Gate de versão.** O workflow `cut.yml`, etapa `gate`, executa o nível de gate release no ramo de versão num runner auto-alojado.
4. **PR de versão** `chore(release): X.Y.0`, do branch de versão para a `main`. É revisto antes da tag e fica retido até que a tag exista.
5. **Tag.** `cut.yml`, fase `tag`, cria a tag `vX.Y.0` na ponta do branch de versão que passou pelo gate e a tag `split/vX.Y.0` no ponto de divisão, e inicia `release.yml`. Esse workflow compila os pacotes da versão, publica a versão no GitHub com os respetivos artefactos, e compila e publica este site a partir da mesma árvore com a tag.
6. **Fusão de volta.** Depois da tag, o pull request de versão é integrado em `main` com um commit de merge.

Cada versão substitui o site, pelo que este documenta sempre a versão mais recente; as versões anteriores continuam na [página de versões](https://github.com/NeoTech/Camcraft/releases).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
