+++
title = "Mapa dos crates"
description = "Os crates do workspace e como eles dependem uns dos outros."
weight = 1
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

O CamCraft é um workspace do Cargo. Cada crate trata de um único assunto.

| Crate | Pacote | Função |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Malhas, fatiamento, regiões 2D, reparo de malhas |
| `crates/cl` | `camcraft-cl` | O fluxo de movimentos de posição da ferramenta (CL) |
| `crates/tools` | `camcraft-tools` | Biblioteca de ferramentas e leis das ferramentas |
| `crates/motion` | `camcraft-motion` | Geradores de trajetória da ferramenta: 2D, 3D, furação, eixos múltiplos, torneamento |
| `crates/sim` | `camcraft-sim` | Simulação da matéria-prima e o verificador |
| `crates/simview` | `camcraft-simview` | O binário independente `camcraft-sim`: `cl` executa o corte de um CLFile em um bloco de matéria-prima; `check` avalia um arquivo de código G de 3 eixos pós-processado em relação a um arquivo de máquina, um pós-processador e a matéria-prima. O recurso `window` adiciona `camcraft-sim-window`, que mostra essa verificação ao lado do programa |
| `crates/post` | `camcraft-post` | O motor de pós-processadores `.cps` e o binário independente `post` |
| `crates/kernel` | `camcraft-kernel` | A camada de abstração do kernel B-rep: um trait `Kernel` enxuto (primitivas, operações booleanas, offset, concordâncias, medição) e a bancada que compara os motores candidatos |
| `crates/gcode` | `camcraft-gcode` | Analisador de código G de fresamento de 3 eixos (RS-274/NGC, ISO 6983) que o converte em trajetórias da ferramenta CL |
| `crates/nclint` | `camcraft-nclint` | Verifica o código G pós-processado segundo as regras de dialeto dos comandos CNC (dados JSON que citam os manuais dos comandos CNC); comandos de lint tipados e o binário de linha de comando `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Os tipos das etapas de um planejador de trajetória 2D (região, curvas guia, controle de carga, ordenação, ligação, entrada e saída) e suas leis |
| `crates/gpu` | `camcraft-gpu` | A camada de abstração para computação em GPU sem interface gráfica: política de dispositivo, detecção de recursos, alternativa em CPU |
| `crates/i18n` | `camcraft-i18n` | Idiomas da interface: o catálogo, seu analisador e o ponto de consulta `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | O sistema de design da interface: tokens e arquivos de tema, verificações de contraste, o binário `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Modelo de documento em um mundo ECS do Flecs, comandos com desfazer/refazer, operações, pós-processamento, o binário `camcraft-cli` e seu servidor MCP |
| `crates/ui` | `camcraft-ui` | A interface de desktop em egui |
| `xtask` | `xtask` | Ferramentas do projeto: os gates de teste, o empacotamento e as etapas de lançamento |

`assets/` contém os pós-processadores (`assets/posts/*.cps`), as definições de máquina (`assets/machines/*.mch`), ícones da interface, fontes e temas. `testdata/` contém os modelos de teste.

## Camadas

A divisão em camadas é rigorosa: **ui → app → flecs**. Painéis, widgets e caixas de diálogo da interface nunca acessam o mundo ECS diretamente; eles enfileiram comandos, e somente comandos e sistemas da camada app fazem chamadas diretas ao Flecs. Os componentes ECS são declarados em um único lugar, `crates/app/src/schema.rs`, e são registrados para todos os binários na inicialização.

## Forma do código

- Os arquivos-fonte ficam abaixo de cerca de 400 linhas; um arquivo que cresce é dividido seguindo a fronteira do seu domínio. Os scripts de pós-processador são exceção: um arquivo `.cps` é um único script que o motor de pós-processamento executa inteiro.
- Todo módulo começa com um comentário de procedência de uma linha: o que ele implementa e a partir de qual fonte pública foi escrito.
- Nenhuma suposição específica de plataforma no código do núcleo: o mesmo código-fonte compila no Windows, no Linux e no macOS.

## Nunca travar, nunca invadir a peça

A primeira regra do projeto: a saída está correta, ou é recusada com um diagnóstico. `unwrap()`, `expect()` e `panic!()` não são usados fora dos testes; os erros são tratados ou propagados. Uma entrada degenerada (triângulos de área zero, arquivos STEP corrompidos, tolerâncias sem sentido) resulta em um erro claro, e não em uma falha ou um travamento. Tudo o que uma verificação de colisão ou uma simulação sinalizar como inseguro bloqueia o pós-processamento.

## Sala limpa

O CamCraft reimplementa o comportamento visível ao usuário (tipos de operação, parâmetros, fluxo de trabalho) com base em documentação pública, normas de código G (RS-274, ISO 6983) e manuais de usinagem. Nenhum código, texto, ícone, biblioteca de ferramentas ou pós-processador de fabricantes é lido ou copiado, e os novos algoritmos de trajetória da ferramenta são escritos a partir de literatura técnica publicada. O protocolo completo está em `AGENTS.md`.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
