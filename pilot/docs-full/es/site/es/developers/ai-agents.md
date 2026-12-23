+++
title = "Colaborar con agentes de IA"
description = "Primeros pasos con Claude Code en CamCraft, el recorrido desde la issue hasta la fusión y lo que hemos aprendido al ejecutar agentes en varias máquinas."
weight = 5
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

La mayoría de los cambios de CamCraft los escriben agentes de programación con IA (Claude Code, Codex y otros) que los colaboradores ejecutan en sus propias máquinas. Esta página es la parte práctica: cómo empezar, cómo avanza el trabajo desde una issue hasta `main` y las trampas con las que hemos tropezado. Las reglas en sí están en [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); cuando esta página y `AGENTS.md` difieran, `AGENTS.md` es lo correcto.

Las preguntas y la coordinación se tratan en el [Discord de CamCraft](https://discord.gg/bBWjkAgX5).

## Su primera hora

1. **Salude** en el [Discord de CamCraft](https://discord.gg/bBWjkAgX5): qué máquina CNC tiene y en qué le gustaría trabajar.
2. **Lo que necesita:**
   - una cuenta de GitHub y la [CLI de GitHub](https://cli.github.com/) con la sesión iniciada (`gh auth login`): los agentes la usan para leer issues y abrir PR;
   - [Rust](https://rustup.rs/) estable y `git`; en Linux, la compilación de la interfaz gráfica necesita además `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` y `libx11-dev` (nombres de Debian/Ubuntu);
   - un agente de programación con IA. Claude Code necesita un plan de pago de Claude o créditos de API; un plan Pro basta para empezar, y un uso más intensivo requiere un plan Max. Otros agentes (Codex y similares) también sirven: leen el mismo `AGENTS.md`;
   - espacio libre en disco: unos 30 GB para empezar y más por cada worktree adicional (vea más abajo).
3. **Fork, clonar, compilar:** haga un fork de `NeoTech/Camcraft` en GitHub, clone su fork, añada el original como `upstream` y después véalo funcionar:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   La primera compilación tarda un rato; las siguientes son rápidas. La skill `/fork-sync` mantiene la rama `main` y los archivos de proceso de su fork al día con el proyecto.
4. **Busque una primera issue:** errores abiertos, que nadie haya reservado y con una etiqueta de poco esfuerzo: [errores P3/P7, esfuerzo bajo o medio](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Lea la issue y sus comentarios y después resérvela con un comentario.
5. **Pídaselo a su agente:** en Claude Code, `/work-issue <number>` ejecuta todo el recorrido que se describe más abajo. Lea su PR en borrador antes de marcarlo como listo.

## Primeros pasos con Claude Code

1. Instale [Claude Code](https://claude.com/claude-code) y una cadena de herramientas estable de Rust; después haga un fork del repositorio y clónelo.
2. Inicie Claude Code en el clon. Lee `AGENTS.md` automáticamente, y las skills del proyecto que están en `.claude/skills/` están disponibles como comandos de barra:
   - `/work-issue`: reserva una issue, crea una rama a partir de la última `main`, la corrige con una prueba que fije la corrección, ejecuta el filtro de pruebas rápido y abre un PR en borrador.
   - `/gh-issues`: lee, registra y actualiza issues como espera el proyecto.
   - `/gate`: ejecuta un nivel del filtro de pruebas.
3. Opcional: CamCraft tiene un servidor MCP (`camcraft-cli mcp`), de modo que un agente puede manejar un documento CAM sin interfaz gráfica para reproducir un error o comprobar un resultado ([IA y automatización](@/guide/automate/ai.md)).

Una buena primera tarea es una issue `P3` o `P7` con `effort:low` o `effort:medium`. Las correcciones de errores (`P1`-`P3`) son siempre las más bienvenidas.

## Desde la issue hasta `main`

1. **Mire primero lo que está abierto.** Antes de empezar, busque entre los PR y las issues abiertos el mismo cambio: otro número para el mismo error, o un PR que modifique los mismos archivos (`gh pr list --state open --json number,title,files`). Si alguien ya lo tiene, comente allí en lugar de empezar una segunda copia: dos PR para un mismo cambio no pueden integrarse los dos.
2. **Elija y reserve.** Las issues abiertas son la lista de trabajo, ordenada por prioridad (`P1` primero; `P?` está en pausa, no la toque). Reserve una issue con el comentario `claimed: <who> · <plan>`: un comentario es una reserva. Lea antes los comentarios: una reserva vigente de otra persona significa que la issue está ocupada.
3. **Cree la rama a partir de la última `main`**, una issue por rama e, idealmente, un worktree de git por issue.
4. **Corrija con una prueba que fije la corrección**: una prueba que falle antes de la corrección y se supere después. Ejecute el filtro de pruebas rápido: `cargo xtask gate quick --base main`.
5. **Abra un PR en borrador.** Los revisores comprueban la descripción, así que inclúyalo todo la primera vez:
   - qué ha cambiado, las lecturas (cifras, antes y después), los nombres de las pruebas que fijan la corrección y lo que *no* se ha ejercitado;
   - `Changelog:` con una línea (o `none` para documentación o pruebas);
   - `Fixes #N` (o `Refs #N` para un trabajo parcial);
   - `Process change: yes` si ha tocado un archivo de proceso (`AGENTS.md`, `.claude/`, `xtask/`, los scripts del filtro de pruebas);
   - **capturas de pantalla de antes y después** para cualquier cambio visible en la interfaz de usuario, como imágenes en una rama de su fork que contenga solo imágenes (nunca en la propia rama del PR);
   - una razón para cualquier nuevo binario de prueba de nivel superior (o añada la prueba a un conjunto de pruebas existente).
6. **Márquelo como listo** cuando el filtro de pruebas esté en verde y la descripción esté completa.
7. **Revisión.** Los revisores del proyecto lo comprueban: lo compilan fusionado con `main`, ejecutan las pruebas que afectan a lo que toca y lo leen conforme a las reglas del proyecto. Los cambios que pueden afectar al código G postprocesado, a las colisiones, a la simulación o a la geometría reciben una revisión de seguridad más a fondo. Las observaciones llegan como un comentario en el PR; corríjalas en la misma rama con un push normal (nunca un force-push).
8. **Fusión.** Cuando la revisión no tiene observaciones, los responsables del mantenimiento lo fusionan. Si `main` ha avanzado y su PR tiene conflictos, fusione `main` en su rama cuando se lo pidan; no tiene que ir detrás de cada fusión.

**Una serie empieza por su estructura.** Si una función necesita varios PR apilados, abra primero el primero e indique que inicia una serie. Cuando establece una estructura sobre la que otros se apoyan (un tipo, un formato de archivo, una API, un campo del archivo de proyecto), recibe una revisión de diseño antes de que se incorporen las partes posteriores: es más barato que rehacer cinco PR.

La falta de documentación (capturas de pantalla, `Process change:`, `Changelog:`) es la causa más habitual de una segunda ronda de revisión. Diez segundos dedicados a la descripción ahorran una hora de nueva revisión.

## Consejos y trampas habituales

- **Disco.** Cada worktree tiene su propio `target/`: 10-25 GB para una compilación normal y 150-200 GB una vez que se han ejecutado en él las series de pruebas pesadas en modo release. Elimine cada worktree cuando se fusione su PR (`git worktree remove`) y vigile el espacio libre si ejecuta varios agentes.
- **Caché de compilación.** [sccache](https://github.com/mozilla/sccache) hace que un worktree nuevo salga barato: `cargo xtask gate` lo usa automáticamente cuando está en `PATH`. No defina nunca `CARGO_TARGET_DIR` (rompe la caché entre worktrees y mezcla crates entre compilaciones simultáneas). Si las compilaciones se quedan colgadas, puede que un servidor de sccache esté atascado: `sccache --stop-server` y vuelva a compilar.
- **Un filtro de pruebas por copia de trabajo.** No haga pull ni cambie de rama en una copia de trabajo mientras se ejecuta en ella un filtro de pruebas; dé a cada trabajo simultáneo su propio worktree.
- **Comandos largos.** Las compilaciones y los filtros de pruebas tardan minutos. Ejecútelos en segundo plano (o en un subagente) en lugar de bloquear la sesión.
- **Fallos que no son suyos.** Si falla una prueba pesada, compruébela primero en `main` sin cambios: un fallo que también se produce en `main` no bloquea su PR.
- **Windows.** El repositorio fija los finales de línea LF (`.gitattributes`). Las pruebas de interfaz con GPU pueden ser inestables en portátiles con GPU híbrida (dos adaptadores gráficos).
- **macOS.** El volumen APFS predeterminado no distingue entre mayúsculas y minúsculas: las pruebas que crean archivos cuyos nombres solo se diferencian en eso se comportan allí de otra manera.

## Más de un ordenador

Los agentes se amplían bien a varias máquinas si cada una ejecuta su propio grupo pequeño de trabajos:

- **Una cola por máquina.** Un archivo de texto con los trabajos (`work N`, `review N`, `fixup N`) y un número máximo de trabajos simultáneos; un bucle inicia el siguiente trabajo cuando queda un hueco libre. Una sesión coordinadora alimenta las colas por SSH.
- **Un worktree y un `target/` por trabajo.** Los directorios de compilación compartidos se corrompen entre sí.
- **Evite el trabajo duplicado.** Antes de poner en cola una revisión o una corrección, compruebe que ninguna otra máquina esté ejecutando ya una para el mismo PR y commit. Dos revisores en un mismo worktree se sobrescriben el uno al otro.
- **Asigne cada trabajo al equipo adecuado.** Los PR grandes (con gates de 1,000+ pasos de prueba, es decir, mil o más) deben ir a los equipos más rápidos; las revisiones pequeñas se pueden ejecutar en cualquiera.
- **Dosifique las suscripciones.** Asigne a cada plan de IA un presupuesto semanal y repártalo a lo largo de la semana, para que un día de mucha actividad no lo agote; envíe el trabajo barato (clasificación de incidencias, barridos de incidencias, investigación) a modelos más baratos.

## Uso de subagentes

- Deje que los **subagentes** ejecuten los gates, las revisiones y la investigación mientras la sesión principal sigue planificando; sus resultados vuelven como un breve resumen.
- **Nunca revise su propio cambio** con el agente que lo escribió: un revisor independiente encuentra lo que el contexto del autor oculta.
- Use el **modelo más potente para el trabajo de nivel crítico para la seguridad** (trayectorias de la herramienta, postprocesados, simulación, geometría) y modelos más baratos para las comprobaciones de la documentación del PR y la clasificación de incidencias.
- Dé instrucciones concretas a los subagentes: el número de la incidencia o del PR, qué comprobar y qué no tocar.

## ¿No sabe programar? Formas de ayudar sin un agente

### Las incidencias son el trabajo pendiente

Cada tarea de CamCraft es una [incidencia de GitHub](https://github.com/NeoTech/Camcraft/issues) abierta: errores, funciones, investigación, documentación. No hay una hoja de ruta aparte. Eso significa que la lista de incidencias es donde llega la ayuda, incluso sin escribir código:

- **Lea y comente.** Un comentario como "yo también veo esto, en <machine>, en la versión X" o un modelo que muestre el problema hace que una incidencia sea más fácil de corregir y le da más prioridad.
- **Abra buenas incidencias.** Use las plantillas (error, trayectoria de la herramienta, UI/UX, función). Un buen informe de error contiene: qué hizo, qué ocurrió, qué esperaba, la versión de CamCraft, su máquina y su controlador, y el archivo de proyecto (`.cc`) o el modelo, si puede compartirlo. Un problema por incidencia.
- **Compruebe las correcciones.** Cuando una incidencia diga "fixed in PR #N" (corregido en ese PR), probarlo en su máquina y comentar el resultado es una ayuda real.

### Contribuir con diseños

Las piezas de prueba son valiosas: las formas reales encuentran errores reales. Si diseña piezas (en SolidCraft o en cualquier CAD):

- Comparta **sus propios** modelos, o modelos cuya licencia lo permita, en la incidencia cuyo problema muestran (adjunte un STEP, o el proyecto `.cc` que lo contiene).
- Una pieza que "debería ser fácil, pero CamCraft la rechaza o hace mal el corte" es la mejor clase de pieza. Diga qué esperaba que ocurriera.
- No suba CAD de proveedores ni modelos descargados cuya licencia prohíba compartirlos; describa la forma en su lugar.

## Tengo una máquina CNC: ¿cómo la pongo a funcionar en CamCraft?

1. **Compruebe lo que ya existe.** CamCraft incluye archivos de máquina en [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) y postprocesados (dialectos de código G) en [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak y más. Si el dialecto de su controlador está ahí, elija un archivo de máquina similar y configure su recorrido: puede empezar hoy mismo.
2. **Si falta su máquina CNC**, abra una incidencia (o pregunte en Discord) con el título `Machine: <make model>` e incluya:
   - el controlador y su versión (por ejemplo "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - el recorrido en X, Y y Z, y si usa pulgadas o mm;
   - el rango de velocidad del husillo, si tiene cambiador de herramientas o cambios manuales, el refrigerante, el palpador;
   - qué decalajes de origen usa (G54...);
   - un programa corto que se sepa que el controlador acepta, escrito a mano por usted o tomado del manual del controlador.
3. **El primer corte es un corte en vacío.** Ejecute cada programa nuevo por encima de la pieza (o en el simulador del controlador) antes de hacer un corte en metal o madera, e informe de lo que hizo el controlador: alarmas, la línea en la que se detuvo, cualquier cosa inesperada.

## Sala limpia: qué podemos usar y qué no

CamCraft es un proyecto de sala limpia (clean room): se construye solo a partir de normas públicas, manuales de controladores y máquinas, conocimientos generales de mecanizado y nuestras propias pruebas; nunca a partir del código o de la salida de otro producto CAM. Así el proyecto se puede usar y compartir libremente. En la práctica:

- **Son bienvenidos:** sus propios modelos y archivos de proyecto; programas escritos a mano por usted; manuales de controladores y máquinas; referencias públicas de código G (RS-274, ISO 6983); mediciones y fotos de su propia máquina.
- **Por favor, no envíe:** código G ni postprocesados producidos por otro programa CAM (por ejemplo Fusion 360 o HSMWorks), sus bibliotecas de herramientas, capturas de pantalla de sus cuadros de diálogo ni texto copiado de su ayuda. No podemos leerlo, ni siquiera como ejemplo de "así es como debería verse". En su lugar, describa con sus propias palabras el comportamiento que desea.

## Su agente ayuda con más cosas que el código

Pregúntele, con palabras sencillas, siempre que algo le estorbe:

- **Explicar un paso.** "¿Qué me pide que haga este comentario de revisión?", "¿Qué significa este error?", "Guíame paso a paso por esta incidencia."
- **Capturas de pantalla.** Puede recortar una captura de pantalla a la zona que importa, o renderizar un panel de CamCraft sin interfaz gráfica (headless) mediante el entorno de pruebas de la UI: resulta útil para las imágenes de antes y después que necesita un cambio de la UI.
- **Redactarlo.** Puede convertir lo que usted ha visto en un informe de error claro, una descripción de PR o un comentario, con los detalles que buscan los revisores.
- **Leer el manual por usted.** Puede encontrar el apartado del manual de su controlador que importa, o comprobar línea por línea un programa corto de código G.
- **Comprobar antes de enviar.** "¿El cuerpo de mi PR tiene todo lo que quieren los revisores?"

## Si algo no está claro

1. Pregunte primero a su agente: ha leído las reglas del proyecto.
2. Pregunte en el [Discord de CamCraft](https://discord.gg/bBWjkAgX5). Ninguna pregunta es demasiado pequeña.
3. Si esta página o la guía no son claras, eso es un error: dígalo en Discord o abra una incidencia. Preferimos corregir la documentación antes que perder a alguien que ayuda.

## Todos somos voluntarios

Aquí todos aportan su propio tiempo, y cada granito de arena ayuda: un comentario, una prueba en su máquina, la corrección de una errata, un modelo que muestre un error, un PR. Tenga paciencia: una revisión puede tardar unas horas o un día. Sea amable: presuponga buena intención, dé las gracias y centre los comentarios en el trabajo, no en la persona. Quienes quieran empezar a ayudar son siempre bienvenidos.

## Preguntas frecuentes

**No sé Rust. ¿Puedo ayudar de todos modos?** Sí. El agente escribe el código Rust; usted lo dirige, lee lo que dice que ha hecho y comprueba que el resultado haga lo que pide la incidencia. Mucha de la ayuda no necesita nada de código: probar una compilación en su máquina y su controlador reales, enviar un modelo y el código G que salió mal, comprobar un postprocesado con el manual de su controlador, probar una versión publicada y decir qué le confundió, o mejorar la guía.

**AGENTS.md es largo. ¿Tengo que leerlo?** No: lo lee su agente. Empiece por "Su primera hora", más arriba. Cuando una revisión pide algo, el comentario dice qué y por qué.

**Me preocupa romper algo.** No puede romper `main`: cada cambio pasa por un PR, una revisión y las pruebas, y nada llega a una máquina sin eso. Un PR en borrador que no llega a nada no cuesta nada; ciérrelo y pruebe con otra incidencia.

**Mi agente se fue en la dirección equivocada.** Deténgalo, mire lo que ha cambiado (`git diff`) y reconduzca al agente o empiece de nuevo en una rama nueva. Mantenga las incidencias pequeñas: un error, un PR.

**¿Cuánto cuesta y cuánto tiempo lleva?** Una corrección pequeña suele ser una sesión del agente y una o dos horas de su atención repartidas a lo largo de un día (la revisión se hace mientras usted hace otras cosas). Al principio elija incidencias `effort:low` o `effort:medium`; son las que menos consumen de su plan de IA.

**Mi ordenador es pequeño o lento.** Trabaje en una sola incidencia cada vez en un solo worktree, instale sccache y elimine los worktrees cuando sus PR se hayan fusionado. Probar e informar ayuda tanto como el código.

**Tengo una máquina CNC, pero no un entorno de desarrollo.** Los propietarios de máquinas CNC están entre las personas que más útil ayuda prestan: los controladores reales detectan lo que las pruebas no pueden. Consulte "Tengo una máquina CNC" más arriba y cuente en Discord lo que tiene; enviamos programas pequeños para comprobar (siempre primero con un corte en vacío o una ejecución de prueba en seco).

**Me siento abrumado. ¿Por dónde empiezo?** Salude en Discord y cuéntenos qué tiene y qué le gusta hacer. Alguien le indicará una cosa pequeña. Todos los colaboradores de aquí empezaron con una incidencia pequeña.

## Dónde hablar

- [Discord de CamCraft](https://discord.gg/bBWjkAgX5): preguntas, máquinas de prueba, coordinación.
- [craftydevs.org](https://www.craftydevs.org/): CamCraft y SolidCraft, la pareja de CAM y CAD de código abierto, con enlaces al sitio, al GitHub y al panel de estado de cada proyecto.

Gracias a la guía para colaboradores de SolidCraft, cuyas ideas de "mire primero lo que está abierto", "en marcha en minutos" y "primer PR de una serie" hemos adaptado aquí (Apache-2.0).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
