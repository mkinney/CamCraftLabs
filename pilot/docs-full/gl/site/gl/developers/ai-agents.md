+++
title = "Colaborar con axentes de IA"
description = "Primeiros pasos con Claude Code en CamCraft, o fluxo desde a incidencia ata a fusión e o que aprendemos ao executar axentes en varias máquinas."
weight = 5
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

A maioría dos cambios de CamCraft escríbenos axentes de programación con IA (Claude Code, Codex e outros) que os colaboradores executan nas súas propias máquinas. Esta páxina é a parte práctica: como comezar, como avanza o traballo desde unha incidencia ata `main` e os atrancos que atopamos. As regras propiamente ditas están en [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); onde esta páxina e `AGENTS.md` difiran, `AGENTS.md` é o correcto.

As preguntas e a coordinación teñen lugar no [Discord de CamCraft](https://discord.gg/bBWjkAgX5).

## A súa primeira hora

1. **Saúde** no [Discord de CamCraft](https://discord.gg/bBWjkAgX5): que máquina CNC ten e en que lle gustaría traballar.
2. **O que necesita:**
   - unha conta de GitHub e a [CLI de GitHub](https://cli.github.com/) coa sesión iniciada (`gh auth login`): os axentes úsana para ler incidencias e abrir PR;
   - [Rust](https://rustup.rs/) estable e `git`; en Linux, a compilación da interface gráfica necesita ademais `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` e `libx11-dev` (nomes de Debian/Ubuntu);
   - un axente de programación con IA. Claude Code necesita un plan de pagamento de Claude ou créditos de API; un plan Pro abonda para comezar, un uso máis intenso require un plan Max. Outros axentes (Codex e similares) tamén funcionan: len o mesmo `AGENTS.md`;
   - espazo libre en disco: uns 30 GB para comezar, máis por cada worktree adicional (véxase máis abaixo).
3. **Bifurcar, clonar, compilar:** faga unha bifurcación de `NeoTech/Camcraft` en GitHub, clone a súa bifurcación, engada o orixinal como `upstream` e despois vexa como se executa:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   A primeira compilación leva un tempo; as seguintes son rápidas. A habilidade `/fork-sync` mantén o `main` e os ficheiros de proceso da súa bifurcación ao día co proxecto.
4. **Busque unha primeira incidencia:** erros abertos, sen reclamar e cunha etiqueta de pouco esforzo: [erros P3/P7, esforzo baixo ou medio](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Lea a incidencia e os seus comentarios e despois reclámea cun comentario.
5. **Pídallo ao seu axente:** en Claude Code, `/work-issue <number>` executa todo o fluxo que se describe máis abaixo. Lea a súa PR en borrador antes de marcala como lista.

## Primeiros pasos con Claude Code

1. Instale [Claude Code](https://claude.com/claude-code) e unha cadea de ferramentas estable de Rust, e despois bifurque e clone o repositorio.
2. Inicie Claude Code no clon. Le `AGENTS.md` automaticamente, e as habilidades do proxecto en `.claude/skills/` están dispoñibles como comandos con barra:
   - `/work-issue` - reclamar unha incidencia, crear unha rama desde o `main` máis recente, corrixila cunha proba que fixe o comportamento, executar a porta de probas rápida e abrir unha PR en borrador.
   - `/gh-issues` - ler, rexistrar e actualizar incidencias da maneira que espera o proxecto.
   - `/gate` - executar un nivel da porta de probas.
3. Opcional: CamCraft ten un servidor MCP (`camcraft-cli mcp`), de modo que un axente pode manexar un documento CAM sen interface gráfica para reproducir un erro ou comprobar un resultado ([IA e automatización](@/guide/automate/ai.md)).

Unha boa primeira tarefa é unha incidencia `P3` ou `P7` con `effort:low` ou `effort:medium`. Os erros (`P1`-`P3`) son sempre o máis benvido.

## Da incidencia a `main`

1. **Mire primeiro o que está aberto.** Antes de comezar, busque o mesmo cambio nas PR e incidencias abertas: outro número para o mesmo erro, ou unha PR que modifique os mesmos ficheiros (`gh pr list --state open --json number,title,files`). Se alguén xa o ten, comente alí en lugar de comezar unha segunda copia: non se poden integrar dúas PR para un mesmo cambio.
2. **Escolla e reclame.** As incidencias abertas son a lista de traballo, ordenada por prioridade (`P1` primeiro; `P?` está en pausa, non a toque). Reclame unha incidencia cun comentario `claimed: <who> · <plan>`: un comentario é unha reclamación. Lea antes os comentarios: unha reclamación vixente doutra persoa significa que a incidencia está ocupada.
3. **Cree a rama desde o `main` máis recente**, unha incidencia por rama, idealmente un worktree de git por incidencia.
4. **Corrixa cunha proba que fixe o comportamento**: unha proba que falle antes da corrección e que se supere despois. Execute a porta de probas rápida: `cargo xtask gate quick --base main`.
5. **Abra unha PR en borrador.** Os revisores comproban o corpo, así que inclúa todo nel desde a primeira vez:
   - que cambiou, as lecturas (números, antes e despois), os nomes das probas que fixan o comportamento e o que *non* se exercitou;
   - `Changelog:` cunha liña (ou `none` para documentación/probas);
   - `Fixes #N` (ou `Refs #N` para traballo parcial);
   - `Process change: yes` se tocou un ficheiro de proceso (`AGENTS.md`, `.claude/`, `xtask/`, os scripts da porta de probas);
   - **capturas de pantalla de antes e despois** para calquera cambio visible na interface, como imaxes nunha rama só de imaxes da súa bifurcación (nunca na propia rama da PR);
   - un motivo para cada novo binario de probas de nivel superior (ou engada a proba a un conxunto de probas existente).
6. **Márquea como lista** cando a porta de probas estea en verde e o corpo estea completo.
7. **Revisión.** Os revisores do proxecto compróbana: compílana fusionada con `main`, executan as probas que afecta e cotéxana coas regras do proxecto. Os cambios que poidan afectar ao código G posprocesado, ás colisións, á simulación ou á xeometría reciben unha revisión de seguridade máis a fondo. As observacións chegan como un comentario na PR; corríxaas na mesma rama cun push normal (nunca un push forzado).
8. **Fusión.** Cando a revisión non presenta problemas, os mantedores fusionan a PR. Se `main` avanzou e a súa PR ten conflitos, fusione `main` na súa rama cando llo pidan: non ten que ir detrás de cada fusión.

**Unha serie comeza pola súa forma.** Se unha funcionalidade necesita varias PR apiladas, abra primeiro a primeira e indique que comeza unha serie. Cando esta establece unha forma sobre a que se constrúen outras (un tipo, un formato de ficheiro, unha API, un campo do ficheiro de proxecto), recibe unha revisión de deseño antes de que entren as partes posteriores: é máis barato que refacer cinco PR.

A falta de documentación (capturas de pantalla, `Process change:`, `Changelog:`) é o motivo máis habitual dunha segunda rolda de revisión. Dez segundos dedicados ao corpo aforran unha hora de nova revisión.

## Consellos e atrancos habituais

- **Disco.** Cada worktree ten o seu propio `target/`: 10-25 GB para unha compilación normal, e 150-200 GB despois de que se executasen nel as baterías pesadas en modo release. Elimine un worktree cando se fusione a súa PR (`git worktree remove`) e vixíe o espazo libre se executa varios axentes.
- **Caché de compilación.** [sccache](https://github.com/mozilla/sccache) fai que un worktree novo saia barato: `cargo xtask gate` úsao automaticamente cando está no `PATH`. Nunca defina `CARGO_TARGET_DIR` (rompe a caché entre worktrees e mestura crates entre compilacións simultáneas). Se as compilacións quedan penduradas, pode que haxa un servidor de sccache bloqueado: `sccache --stop-server` e volva compilar.
- **Unha porta de probas por checkout.** Non faga pull nin cambie de rama nun checkout mentres se executa nel unha porta de probas; dea a cada traballo simultáneo o seu propio worktree.
- **Comandos longos.** As compilacións e as portas de probas levan minutos. Execúteas en segundo plano (ou nun subaxente) en lugar de bloquear a sesión.
- **Fallos que non son seus.** Se falla unha proba pesada, compróbea primeiro en `main` sen os seus cambios: un fallo que tamén ocorre en `main` non bloquea a súa PR.
- **Windows.** O repositorio fixa os finais de liña LF (`.gitattributes`). As probas de interface con GPU poden ser inestables en portátiles con GPU híbrida (dous adaptadores gráficos).
- **macOS.** O volume APFS predeterminado non distingue entre maiúsculas e minúsculas: as probas que crean ficheiros cuxos nomes só difiren nas maiúsculas e minúsculas compórtanse alí de forma distinta.

## Máis dun ordenador

Os axentes escalan ben entre máquinas se cada unha executa o seu propio pequeno grupo de traballos:

- **Unha cola por máquina.** Un ficheiro de texto cos traballos (`work N`, `review N`, `fixup N`) e un número máximo de traballos simultáneos; un bucle inicia o seguinte traballo cando queda un oco libre. Unha sesión coordinadora abastece as colas a través de SSH.
- **Un worktree e un `target/` por traballo.** Os directorios de compilación compartidos corrómpense entre si.
- **Evite o traballo duplicado.** Antes de poñer na cola unha revisión ou unha corrección, comprobe que ningunha outra máquina estea xa executando unha para a mesma PR e o mesmo commit. Dous revisores nun mesmo worktree sobrescríbense un ao outro.
- **Asigne cada traballo á máquina axeitada.** As PR grandes (con comprobacións de 1,000+ pasos de proba, é dicir, mil ou máis) deben ir ás máquinas máis rápidas; as revisións pequenas poden executarse en calquera.
- **Dosifique as subscricións.** Asigne a cada plan de IA un orzamento semanal e repártao ao longo da semana, para que un día de moita actividade non o esgote; envíe o traballo barato (clasificación, repasos das incidencias, investigación) a modelos máis baratos.

## Uso de subaxentes

- Deixe que os **subaxentes** executen as comprobacións, as revisións e a investigación mentres a sesión principal segue a planificar; os seus resultados volven como un resumo breve.
- **Nunca revise o seu propio cambio** co axente que o escribiu: un revisor independente atopa o que o contexto do autor oculta.
- Use o **modelo máis potente para o traballo do nivel de seguridade** (traxectorias da ferramenta, posprocesadores, simulación, xeometría) e outros máis baratos para as comprobacións da documentación administrativa e a clasificación.
- Dea aos subaxentes instrucións concretas: o número da incidencia ou da PR, que comprobar e que non tocar.

## Non é programador? Formas de axudar sen un axente

### As incidencias son a lista de traballo pendente

Cada tarefa de CamCraft é unha [incidencia de GitHub](https://github.com/NeoTech/Camcraft/issues) aberta: erros, funcionalidades, investigación, documentación. Non hai unha folla de ruta á parte. Iso significa que a lista de incidencias é onde a axuda chega ao seu destino, mesmo sen escribir código:

- **Lea e comente.** «Eu tamén vexo isto, en <machine>, na versión X», ou un modelo que mostre o problema, fai que unha incidencia sexa máis doada de corrixir e súbea de prioridade.
- **Rexistre boas incidencias.** Use os modelos de formulario (erro, traxectoria da ferramenta, UI/UX, funcionalidade). Un bo informe de erro contén: o que fixo, o que pasou, o que esperaba, a versión de CamCraft, a súa máquina e o seu control, e o ficheiro de proxecto (`.cc`) ou o modelo, se o pode compartir. Un problema por incidencia.
- **Comprobe as correccións.** Cando unha incidencia di "fixed in PR #N" (corrixido na PR indicada), probar a corrección na súa máquina e comentar o resultado é unha axuda real.

### Contribúa con deseños

As pezas de proba son valiosas: as formas reais atopan erros reais. Se deseña pezas (en SolidCraft ou en calquera CAD):

- Comparta modelos **propios**, ou outros cuxa licenza o permita, na incidencia do problema que mostran (xunte un STEP, ou o proxecto `.cc` que o contén).
- Unha peza que «debería ser doada, pero CamCraft rexéitaa ou fai mal o corte» é o mellor tipo de peza. Diga o que esperaba que pasase.
- Non suba CAD de provedores nin modelos descargados cuxa licenza prohiba compartilos; no canto diso, describa a forma.

## Teño unha máquina CNC: como a poño a funcionar en CamCraft?

1. **Comprobe o que xa existe.** CamCraft inclúe ficheiros de datos de máquina en [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) e posprocesadores (dialectos de código G) en [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak e máis. Se o dialecto do seu control está aí, escolla un ficheiro de máquina semellante e configure o percorrido da súa máquina: pode comezar hoxe mesmo.
2. **Se falta a súa máquina CNC**, abra unha incidencia (ou pregunte en Discord) co título `Machine: <make model>` e indique:
   - o control e a súa versión (por exemplo «Mach3», «LinuxCNC 2.9», «Fanuc 0i-MF»);
   - o percorrido en X, Y e Z, e se traballa en polgadas ou en mm;
   - o intervalo de velocidades de rotación do cabezal, se ten cambiador de ferramentas ou se o cambio é manual, o refrixerante e o palpador;
   - os ceros peza que usa (G54...);
   - un programa curto que se saiba que o control acepta, escrito por vostede a man ou tirado do manual do control.
3. **O primeiro corte é un corte en baleiro.** Execute cada programa novo por riba da peza (ou no simulador do control) antes de cortar metal ou madeira, e informe do que fixo o control: alarmas, a liña na que parou e calquera cousa inesperada.

## Sala limpa (clean room): o que podemos e non podemos usar

CamCraft é un proxecto de sala limpa (clean room): constrúese unicamente a partir de normas públicas, manuais de controis e de máquinas, coñecementos xerais de mecanizado e as nosas propias probas, nunca a partir do código ou do resultado doutro produto CAM. Iso mantén o proxecto libre para usar e compartir. Na práctica:

- **Son benvidos:** os seus propios modelos e ficheiros de proxecto; programas que escribise a man; manuais de controis e de máquinas; referencias públicas de código G (RS-274, ISO 6983); medicións e fotos da súa propia máquina.
- **Por favor, non envíe:** código G nin posprocesadores producidos por outro programa CAM (por exemplo Fusion 360 ou HSMWorks), as súas bibliotecas de ferramentas, capturas de pantalla dos seus diálogos nin texto copiado da súa axuda. Nin sequera como exemplo de «así é como debería verse» podemos lelo. No canto diso, describa coas súas propias palabras o comportamento que quere.

## O seu axente axuda con máis cousas ca o código

Pídallo con palabras sinxelas sempre que algo lle estorbe:

- **Explicar un paso.** «Que me pide que faga este comentario de revisión?», «Que significa este erro?», «Guíeme por esta incidencia».
- **Capturas de pantalla.** Pode recortar unha captura á parte que importa, ou renderizar un panel de CamCraft sen interface visible mediante o sistema de probas da UI: é práctico para as imaxes de antes e despois que precisa un cambio na UI.
- **Redactalo.** Converta o que viu nun informe de erro claro, nunha descrición de PR ou nun comentario, cos detalles que buscan os revisores.
- **Ler o manual por vostede.** Atopar a parte que importa no manual do seu control, ou comprobar liña por liña un programa curto de código G.
- **Comprobar antes de enviar.** «Ten o corpo da miña PR todo o que queren os revisores?»

## Se algo non está claro

1. Pregunte primeiro ao seu axente: leu as regras do proxecto.
2. Pregunte no [Discord de CamCraft](https://discord.gg/bBWjkAgX5). Ningunha pregunta é demasiado pequena.
3. Se esta páxina ou a guía non están claras, iso é un erro: dígao en Discord ou abra unha incidencia. Preferimos corrixir a documentación antes que perder alguén que axuda.

## Todos somos voluntarios

Aquí cada persoa dá o seu propio tempo, e todo suma: un comentario, unha proba na súa máquina, a corrección dunha errata, un modelo que mostre un erro, unha PR. Teña paciencia: unha revisión pode levar unhas horas ou un día. Sexa amable: presupoña boa intención, dea as grazas e faga que os comentarios se refiran ao traballo, non á persoa. As persoas novas que queiran axudar son sempre benvidas.

## Preguntas frecuentes

**Non sei Rust. Podo axudar igualmente?** Si. O axente escribe o Rust; vostede diríxeo, le o que di que fixo e comproba que o resultado faga o que pide a incidencia. Moita da axuda non precisa código ningún: probar unha compilación na súa máquina e no seu control reais, enviar un modelo e o código G que saíu mal, comprobar un posprocesador co manual do seu control, probar unha versión publicada e dicir o que lle resultou confuso, ou mellorar a guía.

**AGENTS.md é longo. Teño que lelo?** Non: léo o seu axente. Comece por «A súa primeira hora», máis arriba. Cando unha revisión pide algo, o comentario di o que e por que.

**Preocúpame estragar algo.** Non pode estragar `main`: cada cambio pasa por unha PR, unha revisión e as probas, e nada chega a unha máquina sen iso. Un borrador de PR que non chega a nada non custa nada; péchea e probe con outra incidencia.

**O meu axente foi na dirección equivocada.** Deteña o axente, mire o que cambiou (`git diff`) e reconduza o axente ou comece de novo nunha rama limpa. Manteña pequenas as incidencias: un erro, unha PR.

**Canto custa e canto tempo leva?** Unha corrección pequena adoita ser unha sesión do axente e unha ou dúas horas da súa atención repartidas ao longo dun día (a revisión faise mentres vostede fai outras cousas). Ao principio, escolla incidencias `effort:low` ou `effort:medium`; son as que menos gastan do seu plan de IA.

**O meu ordenador é pequeno ou lento.** Traballe nunha soa incidencia cada vez nun só worktree, instale sccache e elimine os worktrees despois de que se fusionen as súas PR. Probar e informar axuda tanto como escribir código.

**Teño unha máquina CNC pero non un contorno de desenvolvemento.** Os propietarios de máquinas CNC están entre as persoas que máis útil axuda prestan: os controis reais detectan o que as probas non poden. Vexa «Teño unha máquina CNC» máis arriba e diga en Discord o que ten; enviamos programas pequenos para comprobar (faga sempre primeiro un corte en baleiro ou unha execución en seco).

**Síntome desbordado. Por onde empezo?** Saúde en Discord e cóntenos o que ten e co que goza. Alguén lle indicará unha cousa pequena. Todas as persoas que contribúen aquí comezaron cunha incidencia pequena.

## Onde falar

- [Discord de CamCraft](https://discord.gg/bBWjkAgX5): preguntas, máquinas de proba, coordinación.
- [craftydevs.org](https://www.craftydevs.org/): CamCraft e SolidCraft, a parella de CAM e CAD de código aberto, con ligazóns ao sitio, ao GitHub e ao panel de estado de cada proxecto.

Grazas á guía para colaboradores de SolidCraft, da que adaptamos aquí as ideas de «mirar primeiro o que está aberto», «en marcha en minutos» e «a primeira PR dunha serie» (Apache-2.0).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
