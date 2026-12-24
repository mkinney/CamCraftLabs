+++
title = "API do posprocesador"
description = "O manifesto .cps, os hooks, os rexistros, as funcións auxiliares e o fluxo de depuración."
weight = 8
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Un posprocesador de CamCraft é un ficheiro JavaScript simple coa extensión `.cps`. O motor avalíao unha vez e despois chama aos seus hooks para cada rexistro de entrada. Non hai importacións, chamadas ao sistema de ficheiros nin conexións co control. Use esta referencia para examinar un posprocesador cargado mediante **Load post (.cps)**.

Esta páxina describe o formato propio de CamCraft. As súas fontes son `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` e `crates/post/src/post/`. O código define o comportamento actual.

## Manifesto

Defina os valores do manifesto no nivel superior, antes dos hooks. Os indicadores booleanos de capacidade deben ser `true`. Actíveo só despois de que o posprocesador implemente e probe ese comportamento. Unha declaración non implementa a compatibilidade co control.

| Propiedade | Valor e finalidade |
|---|---|
| `description` | Nome lexible do posprocesador, usado tamén nos rexeitamentos. |
| `vendor` | Texto do autor ou provedor. Os posprocesadores novos do proxecto usan `"Camcraft"`. |
| `legal` | Texto legal ou de procedencia. |
| `certificationLevel` | Metadatos descritivos de compatibilidade; non certifican a seguridade da máquina. |
| `minimumRevision` | Metadatos descritivos de revisión; non seleccionan a semántica do motor. |
| `extension` | Sufixo de saída, como `"nc"`, para os nomes de ficheiro que xera a aplicación. A CLI independente usa a súa ruta de saída explícita. |
| `setCodePage` | Asignación de metadatos de compatibilidade usada por posprocesadores existentes; non configura un codificador de saída. |
| `capabilities` | Máscara numérica: 1 para fresado, 2 para torneado. A aplicación úsaa para determinar que fuso acciona o posprocesador. |
| `serves` | Cadea de texto ou matriz co tipo de máquina: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Os integrados tamén teñen unha identidade no rexistro. |
| `programUnits` | Unidades de programa admitidas, normalmente `"mm inch"` ou `"mm"`. Unha petición en polgadas require `inch`. |
| `endUnits` | Palabras de unidades, como `"G20 G21"` ou `"G700 G710"`; `"note"` permite unha nota no seu lugar. Obrigatorio para a opción EndUnits. |
| `coolantModes` | Le `Coolant` e escribe o código de refrixerante seleccionado da máquina. Sen isto, rexéitanse as peticións que non sexan de refrixerante por inundación. |
| `afterModes` | Implementa `AfterOperation`, incluídas as paradas ou os movementos á referencia da máquina solicitados e as paradas por cambio de amarre. |
| `liveTooling` | Implementa o traballo radial con ferramentas motorizadas con ángulos C do fuso. |
| `partInSpindle` | Escribe nunha fresadora unha sección con peza no fuso: o `G43 H` do bruto, o cero peza da estación da mesa e `M3` ou `M4`, sen cambio de ferramenta e con X como radio. |
| `axisInversion` | Implementa o fluxo X/Y en espello do motor, incluídos os cambios de arco e de compensación. Tamén é necesario para os volteos do WCS. |
| `probeAxisInversion` | Implementa o palpado verificado en eixes de máquina en espello. |
| `threadHands` | Le `SpindleDirection` e escribe o sentido de xiro do fuso necesario para a man da rosca. |
| `workOffsetIndex` | Recibe `WorkOffset` como un número que comeza en 1. Sen isto, os desprazamentos de cero peza 1–6 chegan como `G54`–`G59`. |
| `workOffsetMax` | Número de desprazamento de cero peza máis alto admitido; de forma predeterminada, 6. Unha declaración válida é un número enteiro de 1 a 1000. |
| `failOnWarning` | `true` rexeita o programa completo se o motor ou o script notifican un aviso. |
| `continuousThreading` | Implementa as entradas de rotura de labra como unha soa cadea sincronizada. O manual do control debe admitir a sincronización entre bloques consecutivos. |
| `taperThreading` | Le `TaperThread` e o `Taper` da rosca (variación do diámetro por lonxitude ao longo da rosca) e escribe unha rosca cónica coas palabras de conicidade do control (pasadas `G32 X Z F`, ou a palabra `R` de `G76`, no posprocesador de torno Fanuc). Sen isto, unha rosca cónica rexéitase; nunca se posprocesa como rosca cilíndrica. |
| `rotariesBeforeTraverse` | `true` indica que o script xira os eixes rotativos ata a orientación de cada sección na Z segura antes do primeiro desprazamento en X/Y. A comprobación do primeiro desprazamento le entón a peza na orientación propia da operación. Sen isto, a comprobación le todas as orientacións que o programa anterior pode deixar. O script propio dun usuario que o declare recibe unha nota na traxectoria. |
| `uprightReturn` | `true` indica que o script retrae ata unha altura segura e xira os eixes rotativos a cero ao comezo de cada sección que segue a unha sección inclinada, antes do seu primeiro desprazamento en X/Y. Sen isto, o motor rexeita, nomeándoa na mensaxe, unha sección que comeza sen ningún ángulo indicado despois dunha sección que deixou un eixe rotativo fóra de cero. |
| `uprightReturnModel` | O nome do modelo de máquina para o que é válido `uprightReturn`, para un script que escribe un eixe rotativo só nun modelo de máquina, por exemplo `"FluidNC 4-axis"`. En calquera outra máquina, o motor le o script como un que non declara `uprightReturn`. Sen isto, a declaración é válida en todas as máquinas. |
| `traverseAtAxisTop` | `true` indica que o script, en cada sección, retrae o eixe da ferramenta ata o alto do seu percorrido, detense para que o operario comprobe a altura da punta e a traxectoria X/Y, fai o primeiro desprazamento en X/Y a esa altura máxima e despois descende ata o inicio programado na vertical do punto inicial. No momento de posprocesar, a comprobación do primeiro desprazamento le entón a altura de seguridade fronte á parte superior do bruto e fronte aos útiles de suxeición só nesa vertical. Sen isto, a comprobación le a altura de seguridade fronte a cada útil de suxeición do amarre. Esta declaración só se acepta nun posprocesador incluído con CamCraft: o script propio dun usuario lese sen ela. O posprocesador Heidenhain Klartext actívaa. |
| `manualToolChange` | Unha lista dos modos de cambio manual de ferramenta para os que o script escribe unha parada, de xeito que o operario poida comprobar cada cambio de ferramenta, por exemplo `["manual-retract-top"]`. Os modos son os de `tooling.tool_change` da máquina: `manual` e `manual-retract-top`. Se a máquina indica un modo manual que o script non inclúe na lista, o motor rexéitao antes de que se execute ningún hook, cunha mensaxe que nomea o modo, o posprocesador e a máquina. Un script que inclúe un modo na lista tamén pode rexeitar cada máquina na que non se comprobou a súa secuencia de parada, porque a retracción e a parada dependen de parámetros da máquina. |
| `trunnionInverseKinematics` | `true` indica que o script posprocesa unha sección simultánea de 5 eixes nunha máquina AC mesa-mesa sen RTCP (`controller.rtcp: false`). O motor resolve cada bloque en `X Y Z A C` de máquina (B é 0) e dá a cada bloque con avance o seu avance en tempo inverso como `InverseTimeFeed` (min^-1, para G93; nulo nun movemento rápido e no primeiro bloque de posicionamento). `FeedRate` mantense en mm/min. O motor rexeita, nomeándoo na mensaxe, un arco, un ciclo fixo, a compensación de radio da ferramenta, un rexistro de palpado, roscado, soprete ou chorro, unha xeometría incompleta da mesa basculante e unha solución de orientación fóra do percorrido lineal declarado. Sen isto, o script recibe o fluxo sen cambios. |
| `trunnionDatum` | `true` indica que o script le a montaxe da mesa basculante (trunnion) do amarre (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, cada un `X Y Z` en mm) e escribe cada bloque da sección a partir dese punto de referencia de traballo. Un PARAM ausente conserva o seu valor predeterminado: o `A.pivot` do ficheiro de máquina, un desprazamento de peza cero, o punto de referencia no centro do prato C. Sen el, o motor rexeita unha sección que declare algún dos tres, e noméaa. A excepción é unha sección simultánea que posprocesa a pasada `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (o predeterminado) ou `"crlf"`: o final de cada liña do programa. O motor leo despois de `onClose`, polo que `onOpen` pode establecelo a partir dunha opción declarada. Os demais valores rexéitanse cunha mensaxe que os nomea. |
| `linearizeArcs` | `true` escribe cada rexistro de arco como cordas rectas mediante `onLinear`, para un control sen G2/G3. A frecha da corda é `chordTolerance` (mm, 0.01 se non se indica). O motor le ambos despois de `onOpen`; un `chordTolerance` que non sexa un número positivo rexéitase cunha mensaxe que o nomea. |
| `explains` | `"paren"` ou `"semi"`. O posprocesador debe engadir `explain(...)` aos seus bloques. |
| `commentMax` | Lonxitude máxima do comentario explicativo, delimitadores incluídos; o predeterminado é 60. Debe ser un número enteiro de 8 a 255 cando Explain está activado. |
| `explainWords` | Significados opcionais do dialecto: texto, `""` para omitir un significado, ou `{said: "...", takes: "S"}` para incluír unha palabra de valor. |
| `explainTool` | `"station-offset"` para palabras de ferramenta de torno como T0101; en caso contrario, use a interpretación común de ferramenta. |
| `declaredOptions` | Opcións con tipo que mostra a aplicación anfitrioa e que se aceptan mediante a CLI, MCP e scripts. Vexa máis abaixo. |
| `wireEdm` | Implementa as seccións de fío, incluída a súa condición de EDM. |
| `floatingTapping` | Implementa o roscado con macho en portamachos flotante solicitado explicitamente. Non converte o roscado ríxido en roscado flotante. |
| `tapChipBreak` | Escribe o paso (peck) dun roscado con macho con rotura de labra (un ciclo de roscado con macho con `Q` maior que cero) nun ciclo que mantén sincronizados o fuso e o avance, ou o rexeita e noméao. Sen el, o roscado con macho con rotura de labra rexéitase. Só o establece o posprocesador Fanuc: `Q` en `G84` despois de `M29 S`, coa súa opción **Rigid tap M29 before G84** activada. |
| `fineBoring` | Implementa un ciclo de mandrinado fino co seu desprazamento lateral medido. |
| `millSpindleReverse` | Implementa M04 para unha ferramenta de fresado de corte á esquerda. |
| `leftHandTapping` | Le `TapHand left` e escribe un ciclo de roscado con macho á esquerda (G74 con M04 no posprocesador Haas). Sen el, un macho á esquerda rexéitase. |
| `wcsRotation` | Implementa a rotación do WCS no control. A máquina tamén debe declarar que admite a rotación de coordenadas. |
| `toolChangeMacros` | Cadeas de CN opcionais `{before: "...", after: "..."}` arredor do primeiro cambio de ferramenta e de cada número de ferramenta distinto. Os números de ferramenta repetidos seguen chamando o hook. |

Defina `workOffsetName(n)` para mostrar na interface de usuario o nome que usa o control para o desprazamento indexado `n`. É unha función auxiliar de visualización, non un hook de movemento. Un amarre coa peza no fuso posprocesa cada sección no desprazamento de orixe da estación da mesa da súa ferramenta, non na rañura de desprazamento de orixe do amarre. O rexeitamento dun desprazamento de orixe xirado nomea esa palabra de estación. A simulación CN fai o mesmo nun amarre activo coa peza no fuso: un programa que declare unha palabra de estación rexéitase cunha mensaxe que a nomea (a palabra, a ferramenta da mesa e o amarre, e unha orixe proporcionada por quen fai a chamada non anula o rexeitamento), e unha palabra que ningunha estación en uso declare rexéitase como unha discrepancia que nomea as palabras de estación. O posprocesador sitúa tal sección no meridiano XZ e reflicte en espello unha estación `+X`, o que o sistema de referencia da simulación non pode inverter. O código G posprocesado non cambia. Un desprazamento de orixe xirado nun amarre coa peza no fuso rexéitase indicando o motivo: a sección da estación da mesa é a posición da peza vista desde a ferramenta na mesa, e non leva rotación do WCS. A simulación CN tamén rexeita un WCS xirado, porque só transforma un WCS perpendicular (unha orixe e un signo de eixe, sen rotación).

Un `serves` non declarado non admite traballos de plasma nin de EDM. Noutras máquinas, a aplicación tamén comproba se o posprocesador usa un dialecto de fresado ou de torneado.

Cada entrada de `declaredOptions` ten un `type` e un `default` correspondente. Os tipos son `boolean`, `integer`, `number`, `string` e `enum`. Os campos opcionais son `title`, `description`, `group`, `min` e `max`. Un enum necesita `choices` non baleiro: cadeas de texto ou obxectos `{id, title}`. Por exemplo: `declaredOptions = { pauses: {type: "boolean", default: false} };`. O posprocesador le o valor resolto como `postOptions.pauses`. Os nomes de opcións da aplicación anfitrioa, incluídos `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` e `BetweenSetups`, están reservados.

## Orde e argumentos dos hooks

A inicialización carga o script, valida as opcións e as transformacións de coordenadas admitidas, e despois publica `machine`, `program`, `programTools` e `postOptions`. Chama `onOpen()` unha vez. A continuación, os rexistros execútanse na orde do fluxo. A táboa describe eventos, non unha obriga de chamar todas as filas. `onClose()` execútase unha vez despois do último rexistro.

| Evento | Hooks e argumentos |
|---|---|
| Inicio do programa | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Un parámetro `SpindleSpeed` chama despois `onSpindleSpeed()` sen argumentos. |
| `TOOL` | `onToolChange(number, name)`, dentro das macros de cambio de ferramenta que haxa. |
| Límites de sección | `onSection()` e `onSectionEnd()`. A etiqueta non é un argumento. |
| Movemento | Primeiro `onCommand(name)`: `Rapid`, `Linear` ou `Circular`; despois `onRapid()`, `onLinear()` ou `onCircular()`. Unha penetración usa `onPlunge()` se está definido; en caso contrario, `onLinear()`. |
| Ciclo | `onCommand("Drilling")`, despois `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` para unha pausa positiva, e `onCycleEnd()`. |
| Aviso | `onComment(text)`. Segue sendo un aviso contado aínda que o hook non emita nada. |
| Compensación | `onRadiusCompensation(side)` onde side é `left`, `right` ou `off`. |
| Límites do ciclo de rosca | `onThreadCycle()` e `onThreadCycleEnd()`. As pasadas de movemento explícitas seguen vindo despois; un posprocesador de ciclo nativo debe filtrar el mesmo esas pasadas. |
| Manipulación da peza | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Solicitude de medición | `onProbe()`. Isto é independente do movemento de palpado. |
| Movemento e resultado do palpado | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Cabeceira de plasma e soprete | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marca | `onMark()`: unha marca no punto onde rematou o último rexistro de movemento, baixo unha cabeceira `PLASMA` que declara `MARK<ms>`. `properties.MarkDwell` é o tempo en segundos. `properties.MarkHead` é `torch` ou `marker`; para `marker`, `machine.markingHead` dá `dx`, `dy` (mm), `on` e `off`, ou é `null` cando o ficheiro de máquina non declara ningún cabezal de marcado. O motor rexeita un `MARK` cando o script non ten `onMark`, cando ningunha cabeceira declara a pausa, ou cando o soprete está aceso. |
| Bloqueo do THC de plasma | `onThcOff()` inicia o bloqueo do control de altura antes do seu primeiro movemento. `onThcOn()` remata o bloqueo despois do seu último movemento. Ningún dos dous hooks recibe argumentos. |
| Pausa do soprete de plasma | `onTorchDwell(seconds)`: o soprete aceso permanece quieto durante `seconds` (de 0.001 a 60) no punto onde rematou o último rexistro de movemento: a pausa da regra de esquinas nunha esquina viva. O motor rexeita un `DWELL` cando o script non ten `onTorchDwell` ou cando non hai ningún soprete aceso. |
| Sinal de plasma con nome | `onSignalOn()` inicia o sinal antes do seu primeiro movemento. `onSignalOff()` remátao despois do seu último movemento. Ningún dos dous hooks recibe argumentos; o nome está en `properties.Signal`. |
| Chorro do corte por auga | `onJetOn()` e `onJetOff()`: o chorro ábrese antes do seguinte rexistro de movemento e péchase despois do anterior, baixo a cabeceira `WATERJET` da sección. |
| Fin do programa | `onClose()` |

Só un `false` literal devolto por `onCommand` filtra ese movemento ou ciclo. O motor conta os rexistros filtrados e móstraos na traza. Un movemento filtrado non move a posición do motor: o seguinte rexistro comeza no último punto que escribiu o programa. Un ciclo filtrado aínda inicia a seguinte cadea no burato (X, Y, R). Un programa cun rexistro filtrado está incompleto. A aplicación rexéitao e non escribe ningún ficheiro; o rexeitamento indica o reconto e cada `message()` do posprocesador. A ferramenta `post` tamén o rexeita, a menos que indique `--allow-swallowed`. Os hooks do ciclo de vida, incluídos os eventos de palpado e de soprete, non pasan por `onCommand`. A maioría dos hooks poden faltar, pero o motor rexeita a falta de hooks de compensación, de palpado protexido ou de control do soprete cando aparecen eses rexistros. Os bloqueos do THC e os sinais con nome requiren os dous hooks da súa parella e un soprete aceso. Calquera outro comportamento non admitido debe chamar `message()` cunha causa clara.

## Rexistros de entrada

O fluxo `.cnc` comeza con `; HSMW-CNC v1`. Sen esta cabeceira, o analizador acepta o formato antigo `.cl`. A xeometría usa micrómetros enteiros; os avances usan mm/min multiplicados por 1000; as palabras dos eixes rotativos usan miligraos. Os hooks reciben milímetros, mm/min, graos e segundos. O analizador normaliza os marcadores de ciclo antigos á orde do programa antes de asignar os índices dos rexistros para a traza.

| Rexistro | Contido |
|---|---|
| `PARAM name value` | Valor con nome; as cadeas de texto poden conter espazos. O xerador escribe os valores reais con seis decimais. |
| `WARN text` | Aviso de verificación, que se conta e se pasa a `onComment`. |
| `TOOL number name` | Número de ferramenta da biblioteca, numerado desde 1, e o seu nome. |
| `SECTION label` / `ENDSECTION` | Límites da operación. |
| `Rapid X i Y i Z i` | Punto final absoluto do avance rápido. |
| `Feed X i Y i Z i F i` | Punto final absoluto do movemento de avance e avance. |
| `Plunge X i Y i Z i F i` | Punto final absoluto da penetración e avance. |
| `Arc CW` ou `Arc CCW`, seguido de XYZ/F e dúas palabras de centro | `I J` selecciona XY, `I K` selecciona XZ, `J K` selecciona YZ. Os centros son absolutos, a pesar do nome da propiedade `IJKIncrement`. |
| Sufixo de movemento `A i B i C i` | Ángulos de ferramenta ordenados. Estes sitúan a punta; non implican compensación do pivote. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Ciclo fixo. R é a altura de retracción, ENTRY a altura de entrada, Q o paso (peck), P a pausa en milisegundos, AT o punto de ancoraxe da cadea. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Activa ou cancela a compensación no seguinte movemento. Sen WEAR, a traxectoria seguinte é o contorno da peza; con WEAR, é a traxectoria do centro da fresa. |
| `THREAD …` / `THREAD END` | Descrición dun ciclo de roscado nativo arredor de pasadas explícitas. As palabras obrigatorias indícanse máis abaixo. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Manipulación da peza; as estacións de transferencia numéranse desde 1. |
| `PROBE i` | Solicitude de tolerancia de medición. |
| `GUARD x y z F feed` | Posicionamento protexido do palpador con parada ao contacto. |
| `TOUCH x y z EXPECT x y z F feed M index` | Destino do palpador, punto de disparo esperado, avance e índice de medición. Use `-` se non hai medición. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Retroceso incremental desde un disparo do palpador, punto final esperado e avance. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Resultado do palpado: establecer o desprazamento n (0–5) ou só confirmar. Repita os grupos AXIS para os eixes medidos. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Largura do corte (kerf) da sección, alturas, retardo, compensación e modo de avance. As alturas e o retardo non indicados corresponden á automatización do control. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opcionalmente `PARENTid SMALLfactor` | Inicia un contorno; SMALL é un factor de avance multiplicado por 1000. |
| `TORCH OFF Cid` | Remata o mesmo contorno. Non se permite ningún avance rápido mentres o soprete está aceso. |
| `MARK` | Unha marca (un punto de granete) no final do rexistro de movemento anterior. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Bloqueo da altura do soprete de plasma e sinais con nome. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Cabeceira dunha sección de corte por chorro de auga, antes do seu `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Abre ou pecha o chorro para un contorno. |
| `START X i Y i Z i` / `END` | Marcadores de posición antigos, que se consomen sen chamar ningún hook. |

Os tipos de ciclo son `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` e `FINEBORE`. O analizador tamén acepta palabras con clave escritas xuntas ou separadas, como `X1000`, `X 1000`, `X:1000` ou `X=1000`. Os rexistros de rosca requiren `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; os indicadores opcionais son `ALT 1`, `REP 1`, `DIP 1` e `AIR 1` (a penetración en avance rápido do ciclo transcorre por unha zona libre de material). LEAD é un valor decimal en milímetros; ANGLE está en graos. As demais palabras de xeometría están en micrómetros. HAND é `right` ou `left`.

## Propiedades dispoñibles para os hooks

`properties` (tamén `W`) contén os parámetros acumulados e os valores do rexistro actual. Comprobe os valores opcionais antes de usalos. As palabras dos eixes xiratorios que faltan están ausentes, non valen cero. Reste `OriginX/Y/Z` das posicións absolutas para a saída relativa ao cero peza. Non reste a orixe dos incrementos. O motor aplica as transformacións declaradas do WCS e dos eixes da máquina antes dos hooks.

| Propiedades | Significado |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punto anterior ao rexistro e o seu punto final, en mm. XYZ dun ciclo é o centro en XY e o fondo en Z. |
| `A`, `B`, `C` | Ángulos programados opcionais, en graos. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Obxecto do centro en cotas absolutas `{I,J}`, `{I,K}` ou `{J,K}`; plano `XY`, `XZ`, `YZ`; sentido `CW` ou `CCW`. |
| `FeedRate` | Avance en mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identidade e xeometría da ferramenta. O raio da esquina inclúese só cando é positivo. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; solicitudes opcionais `reverse` do fuso; traballo opcional `radial` con ferramenta motorizada. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Índice do desprazamento de orixe ou palabra G antiga, e orixe da configuración en mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Límites do bruto e raio de varrido no torneado, en mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Letras X/Y invertidas; guiñada do WCS en graos; modo de rotación `bake` ou `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Solicitude de refrixerante, acción ao final da sección e nome da seguinte configuración nun cambio de configuración. Se non se indica o refrixerante, é inundación; se non se indica a acción, é continuar. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Alturas da sección en mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identidade e comentarios; a orientación de torno 1–9 tamén define o punto de control da punta nas seccións de torneado ás que se aplica. |
| `command` | Nome do evento de movemento ou do ciclo de vida. |
| `Advance`; `From`, `To`; `Tolerance` | Avance de carga en mm, estacións de transferencia, tolerancia de medición en mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Lado, raio en mm e `control` ou `wear`. |
| `CycleType`, `TappingMode` | Intención do ciclo; FLOATINGTAP convértese en `TAP` con `floating`, mentres que TAP usa `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Alturas de retracción e de entrada do ciclo, paso de tradeado en mm, pausa en segundos, avance; o avance dun ciclo antigo pode ser null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Avance da cadea expandida e Z máis baixa; desprazamento lateral do mandrinado fino. Poden ser null cando non están dispoñibles. |
| `LinearMovementIncludeOpts` | `{L:[1]}` para as penetracións. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Punto final e cotas do ciclo de rosca. Os ángulos están en graos e as lonxitudes en mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Valores booleanos do ciclo de rosca. Un PARAM anterior tamén pode nomear ChipBreakDips. |
| `SetWorkOffset` | Destino do resultado do palpado: **con base 0**, 0–5 para G54–G59; -1 non fixa ningún. Isto é distinto de WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Punto de disparo nominal do toque do palpador en mm, avance de palpado en mm/min e índice de medición (-1 se non hai ningunha). A garda do palpador tamén usa Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Retroceso incremental da retirada do palpador, en mm. O seu punto EXPECT actualiza a posición do motor. |
| `Axes` | Matriz de resultados do palpador de `{Axis, Expected, Measures}`: letra do eixe, coordenada esperada en mm e índices de medición. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Largura do corte en mm; `control`/`computer`; alturas opcionais en mm e atraso en segundos; `auto`/`stated`; sentido invertido. Bórrase en ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id do contorno do soprete, `outer`/`inner`/`open`, contorno pai opcional e factor de avance. |
| `EdmCondition`, `WireSide` | Id das condicións de corte do fío e comentarios `die`/`punch`. Os movementos de fío describen a traxectoria do centro do fío. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Condicións de corte de penetración por electroerosión, toma de referencia do eléctrodo (pickup) en mm, tipo de órbita e raio. O posprocesador actual de electroerosión por penetración rexeita as órbitas. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Conicidade en graos, desprazamentos da guía superior en mm ou descrición do emparellamento de 4 eixes. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Conicidade por palabra de ángulo: `angle`, `mitre`/`cone`, Z do plano programado, ángulo con signo. Substitúen U/V cando corresponde. |

## Variables globais e funcións auxiliares do preludio

`currentPosition` é a posición `{X,Y,Z}` anterior ao rexistro de movemento actual. `program` contén `{number, numbered, comment}`; `programNumber` é o mesmo número. O número predeterminado é 1; o comentario predeterminado está baleiro. `programTools` é unha matriz de `{number, name, diameter, kind}` para as cabeceiras. `postOptions` contén as eleccións da aplicación anfitrioa e as opcións declaradas xa resoltas. Use `postOptions.Units` (`mm` de forma predeterminada) para a unidade do programa. Para a saída en polgadas, divida as lonxitudes e os avances entre 25.4 e escriba o modo de unidades antes do movemento. `machine.units` describe as unidades propias do ficheiro de datos da máquina.

`machine` fornece o nome/modelo, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` e `safeRetractZ`. O tipo de máquina e os datos de electroerosión inclúense cando corresponde. Unha altura de retracción descoñecida é null. Nunca supoña que Z0 da máquina é segura. A saída RTCP require que a xeometría da máquina a admita.

| Función auxiliar | Comportamento |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Engade a unha liña pendente. writeWord ignora null, undefined e as cadeas baleiras. |
| `writeln(s)` | Engade á liña pendente non baleira e envíaa á saída. |
| `writeBlock(...parts)` | Envía á saída a liña pendente, une con espazos as partes non baleiras e emite un bloque. |
| `writeAddress(letter, value, dp)` | Engade unha letra e un número formatado; ignora os valores null/undefined. Non engade un espazo. |
| `writeComment(s)` | Emite parénteses; substitúe por espazos as parénteses interiores e os caracteres de control. |
| `writeBlankLine()`; `linesWritten()` | Emite unha liña baleira; envía a liña pendente á saída e devolve o número de liñas de saída. |
| `getProperty(k)`; `setProperty(k,v)` | Le ou cambia o obxecto de propiedades actual. |
| `message(s)` | Engade un aviso. Non emite texto NC e bloquea a escritura da aplicación. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Decimais fixos sen os ceros finais; 3 decimais de forma predeterminada. Os números non válidos convértense en `"0"`; valídeos antes. Estas funcións non converten unidades. |
| `formatFeed(v)` | Arredonda a un enteiro un avance finito positivo; os valores non válidos ou non positivos convértense en `"0"`. |
| `setLanguageVersion(v)` | Acéptase e ignórase. |
| `explain(...words)` | Comentario explicativo, ou texto baleiro cando Explain está desactivado. Tamén acepta unha matriz. O posprocesador debe engadilo. |
| `rotaryRate(letter)` | Límite de avance dos eixes xiratorios da máquina, ou, na súa falta, o límite de avance rápido, en graos/min; 0 cando non se indica. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Limita o avance a partir da lonxitude lineal en mm e de pares `[degrees, degrees/min]`. O modo é `composite` ou `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Devolve `{feed,capped}` ou `{refuse:text}` para a xeometría emitida polo posprocesador. prev contén os ángulos anteriores; step e a orixe describen o arredondamento da saída. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Le de volta o avance arredondado en mm/min; produce unha palabra F limitada e arredondada de forma conservadora, ou texto baleiro por debaixo do mínimo utilizable. |

O motor é o propietario do búfer de saída `OUT`, da liña pendente `LINE` e da matriz de avisos `MESSAGES`. Use as funcións auxiliares en vez de cambiar eses búferes directamente. O `onComment` predeterminado repite o texto. Os hooks de peza predeterminados escriben comentarios; o `onProbe` predeterminado escribe a tolerancia como comentario. Estes comportamentos predeterminados non implementan un alimentador, unha transferencia entre estacións nin un protocolo de medición.

Non dependa da hora nin da aleatoriedade. A mesma entrada debe producir a mesma saída. Os hooks teñen orzamentos limitados de bucles, recursión, pila e saída. Superar un límite é un erro, non un permiso para publicar un programa parcial.

## Rexeitamentos: causa e corrección

A aplicación comproba o documento antes de executar un posprocesador. Tamén rexeita calquera aviso do motor. En caso de rexeitamento, deixa sen cambios o ficheiro de saída existente. A ferramenta independente trata os avisos doutro xeito, que se describe máis abaixo. As mensaxes poden incluír o nome da operación, da configuración, da máquina ou do posprocesador antes do texto desta táboa. Lea eses nomes para localizar o axuste afectado.

| Texto da mensaxe ou palabras distintivas | Causa e corrección |
|---|---|
| `no operations to post` / `every operation is suppressed` | Cree unha operación ou inclúa unha no programa. |
| `fix the tool before posting` | Falta a ferramenta ou non é axeitada. Seleccione unha ferramenta válida antes da xeración. |
| `no toolpath yet - generate it first` | Xere a operación nomeada. |
| `inputs moved since generation - regenerate before posting` | Cambiou unha entrada. Volva xerar e verificar a operación. |
| `post blocked -` seguido de problemas de verificación | Arranxe o problema nomeado de corte non desexado na peza, colisión, límite, suxeición de pezas, revisión ou configuración. Consulte [Como ler un rexeitamento](@/guide/reference/refusals.md). |
| O tipo de máquina e o posprocesador non coinciden; `serves` | Seleccione un posprocesador para o tipo real de máquina. Un posprocesador personalizado debe declarar os tipos que implementa. |
| Unidade do programa / `programUnits` | Seleccione unha unidade de programa admitida ou un posprocesador probado para esa unidade. |
| `EndUnits` / `endUnits` | Retire o cambio de unidade final solicitado ou use un posprocesador que o implemente. |
| `Explain G-code is on` | Desactive Explain ou implemente unha forma de comentario admitida. Corrixa un commentMax ou unha táboa de explicacións non válidos. |
| `does not declare coolantModes` | Use Flood ou un posprocesador que lea o refrixerante solicitado. Tamén hai que corrixir a falta dun código de refrixerante da máquina. |
| `does not declare afterModes` | Use Continue, seleccione un modo Between setups axeitado ou use un posprocesador que escriba a parada ou o retorno á referencia da máquina requiridos. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` ou `millSpindleReverse` | O posprocesador non pode expresar o comportamento de fuso/rosca solicitado. Seleccione un posprocesador probado que o admita; non engada só un indicador. |
| `floatingTapping is not declared` / desprazamento ou capacidade de mandrinado fino | Use un posprocesador que implemente ese ciclo. No mandrinado fino, verifique o desprazamento lateral xerado. O posprocesador Fanuc escribe `G76` con `Q` só cando o ficheiro de datos da máquina declara `spindle.orientation: true` e `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` ou `-Y`, segundo o fixe o parámetro No. 5101 do control) e o desprazamento da operación vai nesa dirección. |
| `does not declare tapChipBreak` | Use o posprocesador Fanuc coa súa opción **Rigid tap M29 before G84** activada, ou escolla o ciclo simple de roscado con macho. Non engada só o indicador: o control debe manter sincronizados o fuso e o avance mentres o macho sae. |
| `work offset … is not a work offset number` | Defina un desprazamento de orixe enteiro de 1 a 1000, suxeito ao límite do posprocesador. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Seleccione un desprazamento de orixe que o control/posprocesador admita ou use un posprocesador que o admita. |
| `axisInversion` / `probeAxisInversion` / rexeitamento por eixe invertido | Use un posprocesador probado para a configuración real dos eixes. Corrixa unha definición de eixe da máquina non admitida. |
| `WcsRotation Control` / `wcsRotation` | Use Bake into XY, ou ben un control e un posprocesador que admitan a rotación no control. A rotación no control non se pode combinar con eixes invertidos. |
| `on a rotated work offset is not supported` | Use unha configuración sen rotación para o comportamento nomeado de palpado, electroerosión, roscado, ferramenta motorizada, eixe xiratorio ou arco fóra do plano XY. |
| `does not define onRadiusCompensation` | Use a compensación por computador ou implemente os hooks de compensación do control e os movementos de entrada e de saída seguros. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` ou `onProbeResult` | Use un posprocesador co protocolo de palpado protexido requirido. Un simple movemento en avance non é un substituto seguro. |
| `wireEdm` / `does not serve a sinker EDM` | Seleccione o posprocesador de electroerosión correcto e forneza os datos de condicións de corte/códigos da súa máquina. |
| Aviso de soprete/cabeceira/contorno | Corrixa o fluxo de rexistros: unha soa cabeceira, ids de ON/OFF coincidentes, ningún avance rápido co soprete aceso e ningún soprete aceso ao final da sección ou do programa. Implemente os dous hooks do soprete. |
| `post blocked - … warning(s)` | Revise todos os avisos, incluídos os WARN do fluxo de rexistros e as chamadas a message do script. Corrixa a causa e volva executar o posprocesador. |
| `post engine:` / erro de script / erro de análise | Corrixa a liña do código fonte, o rexistro de entrada, a opción ou o dato da máquina que se nomea. |
| `post output line limit exceeded` / límite de bucle ou de recursión | Elimine a expansión ou a recursión descontrolada. Non use unha saída parcial. |

Os posprocesadores tamén poden rexeitar por límites propios do control: velocidade do fuso, retracción segura, altura de seguridade, avance de ciclo fixo, compatibilidade co roscado con macho ou condicións de corte de electroerosión. Use o dato nomeado para corrixir a máquina ou a operación. Manteña o rexeitamento mentres o comportamento do control siga sen confirmarse.

## Executar un posprocesador por separado

Desde unha copia do código fonte, compile só a ferramenta independente:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

As versións instaladas poden invocar `post` directamente (`post.exe` en Windows). Engada `--machine path/to/machine.mch` para fornecer os datos da máquina. Engada `--option key=value`, que se pode repetir, para as opcións declaradas; a ferramenta valida a clave, o tipo e o intervalo. `--units` só acepta `mm` ou `inch`. `--program <n>` establece o número de programa da palabra O (de 1 a 99999), e `--comment <text>` o comentario do programa na liña da palabra O. Por exemplo, `--option airTest=true` dá un programa Haas de proba en baleiro. As tres rutas posicionais son sempre o script, o fluxo de entrada e o programa de saída.

Lea `example.nc`, a lista de avisos e `trace.txt`. Un bloque da traza nomea o rexistro de entrada e as liñas que este produciu. Un rexistro filtrado di `(no output)`; os bloques de cabeceira e de final non teñen índice de rexistro. Os diagnósticos de JavaScript identifican `user.cps` con posicións no código fonte que comezan en 1.

**Esta ferramenta non executa a barreira de verificación do documento.** Escribe a saída e indica éxito mesmo cando o motor informa de avisos. Hai unha excepción: cando `onCommand` filtrou un rexistro, a ferramenta non escribe ningún programa e indica fallo. `--allow-swallowed` escribe o programa incompleto; un movemento suprimido segue quedando no último punto escrito, e un ciclo suprimido segue comezando no burato. Os avisos van a stderr, ou a `--log` cando se indica, tamén nese fallo, e a traza escríbese tamén. O rexistro de avisos só se escribe cando hai avisos, polo que un rexistro antigo pode estar desactualizado; use rutas novas en cada execución. Os erros de análise, de script, de opcións e de ficheiros indican fallo. A ferramenta escribe o programa, o rexistro de avisos e a traza nun ficheiro temporal a carón do destino e despois cámbialle o nome para substituír o destino. Se unha escritura falla, o erro nomea o ficheiro, e un programa que xa estaba nesa ruta queda como estaba: non queda ningún programa escrito a medias co seu nome. Non envíe esta saída de depuración a unha máquina como se fose un programa verificado.

## Pequeno exemplo completo

Este posprocesador produce unha traza de texto, non código G executable. Rexeita a propósito os outros tipos de movemento para que un rexistro non admitido quede visible. Gárdeo como `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Garde isto como `example.cnc` e execute o comando anterior:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

A saída é exactamente estas catro liñas, cada unha rematada cun salto de liña:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
