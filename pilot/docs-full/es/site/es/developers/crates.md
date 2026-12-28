+++
title = "Mapa de crates"
description = "Los crates del workspace y cómo dependen unos de otros."
weight = 1
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

CamCraft es un workspace de Cargo. Cada crate se ocupa de un solo aspecto.

| Crate | Paquete | Función |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Retículas, corte en capas, regiones 2D, reparación de retículas |
| `crates/cl` | `camcraft-cl` | El flujo de movimientos de posición del cortador (CL) |
| `crates/tools` | `camcraft-tools` | Biblioteca de herramientas y leyes de las herramientas |
| `crates/motion` | `camcraft-motion` | Generadores de trayectorias de la herramienta: 2D, 3D, taladrado, multieje, torneado |
| `crates/sim` | `camcraft-sim` | Simulación de la pieza en bruto y el verificador |
| `crates/simview` | `camcraft-simview` | El binario independiente `camcraft-sim`: `cl` realiza el corte de un CLFile en una caja de pieza en bruto; `check` evalúa un archivo de código G de 3 ejes ya postprocesado frente a un archivo de máquina, un postprocesador y la pieza en bruto. La característica `window` añade `camcraft-sim-window`, que muestra esa comprobación junto al programa |
| `crates/post` | `camcraft-post` | El motor de postprocesado `.cps` y el binario independiente `post` |
| `crates/kernel` | `camcraft-kernel` | La capa de separación del núcleo B-rep: un trait `Kernel` reducido (primitivas, operaciones booleanas, desfase, redondeos y chaflanes, medición) y el banco de pruebas que compara los motores candidatos |
| `crates/gcode` | `camcraft-gcode` | Analizador de código G de fresado de 3 ejes (RS-274/NGC, ISO 6983) que lo convierte en trayectorias de la herramienta CL |
| `crates/nclint` | `camcraft-nclint` | Comprueba el código G postprocesado frente a las reglas del dialecto del control numérico (datos JSON que citan los manuales del control numérico); comandos de lint tipados y el binario de línea de comandos `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Los tipos de las etapas de un planificador de la trayectoria de la herramienta en 2D (región, curvas guía, regulación de la carga, orden, enlace, entrada y salida) y sus leyes |
| `crates/gpu` | `camcraft-gpu` | La capa de separación para el cálculo en GPU sin interfaz gráfica: política de dispositivos, detección de capacidades, alternativa en CPU |
| `crates/i18n` | `camcraft-i18n` | Idiomas de la interfaz: el catálogo, su analizador y la capa de búsqueda `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | El sistema de diseño del entorno de la aplicación: tokens y archivos de temas, comprobaciones de contraste, el binario `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Modelo de documento sobre un mundo ECS de Flecs, comandos con deshacer/rehacer, operaciones de mecanizado, postprocesado, el binario `camcraft-cli` y su servidor MCP |
| `crates/ui` | `camcraft-ui` | La interfaz de escritorio egui |
| `xtask` | `xtask` | Herramientas del proyecto: las puertas de prueba y los pasos de empaquetado y publicación |

`assets/` contiene los archivos de postprocesado (`assets/posts/*.cps`), las definiciones de máquina (`assets/machines/*.mch`), los iconos de la interfaz, las fuentes y los temas. `testdata/` contiene los modelos de prueba.

## Capas

La separación en capas es estricta: **ui → app → flecs**. Los paneles, widgets y cuadros de diálogo de la interfaz nunca acceden directamente al mundo ECS; ponen comandos en cola, y solo los comandos y sistemas de la capa app hacen llamadas directas a Flecs. Los componentes ECS se declaran en un único lugar, `crates/app/src/schema.rs`, y se registran en cada binario al arrancar.

## Forma del código

- Los archivos fuente se mantienen por debajo de unas 400 líneas; un archivo que crece se divide por la frontera natural de su dominio. Los scripts de postprocesado están exentos: un archivo `.cps` es un único script que el motor de postprocesado ejecuta entero.
- Cada módulo empieza con un comentario de procedencia de una línea: qué implementa y a partir de qué fuente pública se escribió.
- Ninguna suposición específica de una plataforma en el código central: el mismo código fuente se compila en Windows, Linux y macOS.

## Nunca un cierre inesperado, nunca un sobrecorte en la pieza

La primera regla del proyecto: la salida es correcta, o se rechaza con un diagnóstico. `unwrap()`, `expect()` y `panic!()` no se usan fuera de las pruebas; los errores se gestionan o se propagan. Una entrada degenerada (triángulos de área nula, archivos STEP dañados, tolerancias sin sentido) produce un error claro, no un cierre inesperado ni un cuelgue. Todo lo que una comprobación de colisión o una simulación marque como inseguro bloquea el postprocesado.

## Sala limpia

CamCraft vuelve a implementar el comportamiento visible para el usuario (tipos de operación de mecanizado, parámetros, flujo de trabajo) a partir de documentación pública, normas de código G (RS-274, ISO 6983) y manuales de mecanizado. No se lee ni se copia ningún código, texto, icono, biblioteca de herramientas ni archivo de postprocesado de ningún fabricante, y los nuevos algoritmos de trayectoria de la herramienta se escriben a partir de literatura técnica publicada. El protocolo completo está en `AGENTS.md`.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
