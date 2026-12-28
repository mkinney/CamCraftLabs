+++
title = "Mapa de crates"
description = "Os crates do espazo de traballo e como dependen uns dos outros."
weight = 1
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

CamCraft é un espazo de traballo de Cargo. Cada crate encárgase dun só asunto.

| Crate | Paquete | Función |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Mallas, seccionado, rexións 2D, reparación de mallas |
| `crates/cl` | `camcraft-cl` | O fluxo de movementos de posición da fresa (CL) |
| `crates/tools` | `camcraft-tools` | Biblioteca de ferramentas e leis das ferramentas |
| `crates/motion` | `camcraft-motion` | Xeradores de traxectorias da ferramenta: 2D, 3D, trade, mecanizado con máis de tres eixes, torneadura |
| `crates/sim` | `camcraft-sim` | Simulación da peza en bruto e o verificador |
| `crates/simview` | `camcraft-simview` | O binario independente `camcraft-sim`: `cl` fai o corte dun CLFile nun bloque de material en bruto; `check` avalía un ficheiro de código G de 3 eixes xerado polo posprocesador fronte a un ficheiro de datos da máquina, un posprocesador e a peza en bruto. A característica `window` engade `camcraft-sim-window`, que mostra esa comprobación a carón do programa |
| `crates/post` | `camcraft-post` | O motor de posprocesadores `.cps` e o binario independente `post` |
| `crates/kernel` | `camcraft-kernel` | A interface do núcleo B-rep: un trait `Kernel` reducido (primitivas, operacións booleanas, desprazamento, redondeos e chafráns, medición) e o banco de probas que compara os motores candidatos |
| `crates/gcode` | `camcraft-gcode` | Analizador de código G de fresado de 3 eixes (RS-274/NGC, ISO 6983) que o converte en traxectorias CL |
| `crates/nclint` | `camcraft-nclint` | Comproba o código G xerado polo posprocesador fronte ás regras dos dialectos dos controis numéricos (datos JSON que citan os manuais dos controis); comandos de análise tipados e o binario de liña de comandos `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Os tipos das etapas dun planificador de traxectorias 2D (rexión, curvas guía, control de carga, orde, movemento de unión entre pasadas, entrada e saída) e as súas leis |
| `crates/gpu` | `camcraft-gpu` | A interface de cálculo na GPU sen pantalla: política de dispositivos, detección de capacidades, alternativa na CPU |
| `crates/i18n` | `camcraft-i18n` | Idiomas da interface: o catálogo, o seu analizador e a interface de busca `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | O sistema de deseño da contorna gráfica: variables e ficheiros de temas, comprobacións de contraste, o binario `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Modelo do documento sobre un mundo ECS de Flecs, comandos con desfacer/refacer, operacións, posprocesamento, o binario `camcraft-cli` e o seu servidor MCP |
| `crates/ui` | `camcraft-ui` | A interface de escritorio feita con egui |
| `xtask` | `xtask` | Utilidades do proxecto: os controis de probas, o empaquetado e os pasos de publicación |

`assets/` contén os posprocesadores (`assets/posts/*.cps`), as definicións de máquinas (`assets/machines/*.mch`), as iconas da interface, os tipos de letra e os temas. `testdata/` contén os modelos de proba.

## Organización en capas

A organización en capas é estrita: **ui → app → flecs**. Os paneis, controis gráficos e diálogos da interface nunca acceden directamente ao mundo ECS; poñen comandos en cola, e só os comandos e sistemas da capa app fan chamadas directas a Flecs. Os compoñentes ECS decláranse nun único lugar, `crates/app/src/schema.rs`, e rexístranse no arranque de cada binario.

## Estrutura do código

- Os ficheiros fonte mantéñense por debaixo dunhas 400 liñas; un ficheiro que medra divídese seguindo as fronteiras do seu dominio. Os scripts de posprocesador están exentos: un ficheiro `.cps` é un único script que o motor de posprocesadores executa enteiro.
- Cada módulo comeza cun comentario de procedencia dunha liña: que implementa e a partir de que fonte pública se escribiu.
- Ningunha suposición específica dunha plataforma no código central: o mesmo código fonte compílase en Windows, Linux e macOS.

## Nunca bloquearse, nunca cortar na peza onde non se debe

A primeira regra do proxecto: a saída é correcta ou rexéitase cun diagnóstico. `unwrap()`, `expect()` e `panic!()` non se usan fóra das probas; os erros xestiónanse ou propáganse. Unha entrada dexenerada (triángulos de área cero, ficheiros STEP danados, tolerancias sen sentido) dá un erro claro, non un peche inesperado nin un bloqueo. Todo o que unha comprobación de colisión ou unha simulación marque como non seguro bloquea o posprocesamento.

## Desenvolvemento en sala limpa

CamCraft volve implementar o comportamento visible para o usuario (tipos de operación, parámetros, fluxo de traballo) a partir de documentación pública, das normas de código G (RS-274, ISO 6983) e de manuais de mecanizado. Non se le nin se copia ningún código, texto, icona, biblioteca de ferramentas nin posprocesador de fabricantes, e os novos algoritmos de traxectorias escríbense a partir de literatura técnica publicada. O protocolo completo está en `AGENTS.md`.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
