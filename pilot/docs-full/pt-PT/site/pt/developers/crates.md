+++
title = "Mapa dos crates"
description = "Os crates do workspace e a forma como dependem uns dos outros."
weight = 1
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

O CamCraft é um workspace do Cargo. Cada crate trata de um único assunto.

| Crate | Pacote | Função |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Grelhas, fatiamento, regiões 2D, reparação de grelhas |
| `crates/cl` | `camcraft-cl` | O fluxo de movimentos de posição da ferramenta (CL) |
| `crates/tools` | `camcraft-tools` | Biblioteca de ferramentas e leis das ferramentas |
| `crates/motion` | `camcraft-motion` | Geradores de trajetórias do utensílio: 2D, 3D, furação, eixos múltiplos, torneamento |
| `crates/sim` | `camcraft-sim` | Simulação da matéria-prima e o verificador |
| `crates/simview` | `camcraft-simview` | O binário autónomo `camcraft-sim`: `cl` executa o corte de um CLFile num bloco de matéria-prima; `check` avalia um ficheiro de código G de 3 eixos pós-processado face a um ficheiro de máquina, um pós-processador e a matéria-prima. A funcionalidade `window` adiciona `camcraft-sim-window`, que mostra essa verificação ao lado do programa |
| `crates/post` | `camcraft-post` | O motor de pós-processadores `.cps` e o binário autónomo `post` |
| `crates/kernel` | `camcraft-kernel` | A camada de abstração do kernel B-rep: um trait `Kernel` reduzido (primitivas, operações booleanas, offset, concordâncias, medição) e a bancada que compara os motores candidatos |
| `crates/gcode` | `camcraft-gcode` | Analisador de código G de fresagem de 3 eixos (RS-274/NGC, ISO 6983) que o converte em trajetórias do utensílio CL |
| `crates/nclint` | `camcraft-nclint` | Verifica o código G pós-processado segundo as regras de dialeto dos comandos CNC (dados JSON que citam os manuais dos comandos CNC); comandos de lint tipados e o binário de linha de comandos `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Os tipos das etapas de um planeador de trajetória 2D (região, curvas guia, controlo de carga, ordenação, ligação, entrada e saída) e as respetivas leis |
| `crates/gpu` | `camcraft-gpu` | A camada de abstração para computação em GPU sem interface gráfica: política de dispositivo, deteção de capacidades, alternativa em CPU |
| `crates/i18n` | `camcraft-i18n` | Idiomas da interface: o catálogo, o respetivo analisador e o ponto de consulta `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | O sistema de design da interface: tokens e ficheiros de tema, verificações de contraste, o binário `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Modelo de documento num mundo ECS do Flecs, comandos com anular/refazer, operações, pós-processamento, o binário `camcraft-cli` e o respetivo servidor MCP |
| `crates/ui` | `camcraft-ui` | A interface de ambiente de trabalho em egui |
| `xtask` | `xtask` | Ferramentas do projeto: os gates de teste, o empacotamento e as etapas de lançamento |

`assets/` contém os pós-processadores (`assets/posts/*.cps`), as definições de máquina (`assets/machines/*.mch`), ícones da interface, tipos de letra e temas. `testdata/` contém os modelos de teste.

## Camadas

A divisão em camadas é rigorosa: **ui → app → flecs**. Os painéis, widgets e caixas de diálogo da interface nunca acedem diretamente ao mundo ECS; colocam comandos em fila, e apenas os comandos e sistemas da camada app fazem chamadas diretas ao Flecs. Os componentes ECS são declarados num único local, `crates/app/src/schema.rs`, e são registados para todos os binários no arranque.

## Forma do código

- Os ficheiros-fonte mantêm-se abaixo de cerca de 400 linhas; um ficheiro que cresce é dividido segundo a fronteira do seu domínio. Os scripts de pós-processador são exceção: um ficheiro `.cps` é um único script que o motor de pós-processamento executa inteiro.
- Todos os módulos começam com um comentário de proveniência de uma linha: o que o módulo implementa e a partir de que fonte pública foi escrito.
- Nenhum pressuposto específico de plataforma no código do núcleo: o mesmo código-fonte compila no Windows, no Linux e no macOS.

## Nunca falhar abruptamente, nunca invadir a peça

A primeira regra do projeto: a saída está correta, ou é recusada com um diagnóstico. `unwrap()`, `expect()` e `panic!()` não são utilizados fora dos testes; os erros são tratados ou propagados. Uma entrada degenerada (triângulos de área zero, ficheiros STEP corrompidos, tolerâncias sem sentido) produz um erro claro, e não uma falha abrupta nem um bloqueio da aplicação. Tudo o que uma verificação de colisão ou uma simulação assinale como inseguro impede o pós-processamento.

## Sala limpa

O CamCraft reimplementa o comportamento visível para o utilizador (tipos de operação, parâmetros, fluxo de trabalho) com base em documentação pública, normas de código G (RS-274, ISO 6983) e manuais de maquinagem. Não é lido nem copiado nenhum código, texto, ícone, biblioteca de ferramentas ou pós-processador de fabricantes, e os novos algoritmos de trajetória do utensílio são escritos a partir de literatura técnica publicada. O protocolo completo encontra-se em `AGENTS.md`.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
