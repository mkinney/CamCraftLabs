+++
title = "Do modelo á máquina"
description = "Como pasa unha peza dun modelo 3D a unha máquina en movemento: CAD, CAM, posprocesador, control e máquina, e onde encaixan o ficheiro de máquina (.mch) e o posprocesador (.cps)."
weight = 0
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina responde as preguntas que os usuarios novos fan primeiro. Que é un posprocesador? En que se diferencia do ficheiro de máquina? Que posprocesador serve para o meu control? Que ficheiro traio do meu programa de CAD? Onde encaixa a impresión 3D? Cada sección ten unha ligazón á páxina cos detalles.

<a id="the-five-steps"></a>

## Os cinco pasos

Unha peza pasa por cinco pasos. Cada paso entrégalle unha cousa ao seguinte.

| Paso | Que fai | Exemplos | Entrega |
|---|---|---|---|
| 1. **CAD** | Debuxa a forma. Non sabe nada de ferramentas nin de máquinas. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Define a peza en bruto, o amarre de pezas, as ferramentas e as operacións. Xera a traxectoria da ferramenta e despois comproba que non haxa cortes non desexados na peza nin colisións. | CamCraft | Datos CL (dentro do proxecto), gardados como `.cc` |
| 3. **Post** | Converte a traxectoria neutra da ferramenta no dialecto de código G dun control: palabras, formato dos números, cabeceira, cambio de ferramenta, refrixerante. | Os posprocesadores `.cps` que CamCraft inclúe | Código G (`.nc` e outras extensións) |
| 4. **Control** | Le o código G liña a liña e acciona os motores. Cada marca fala o seu propio dialecto e rexeita o que non coñece. | PathPilot, Mach3 e Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | O programa en execución, co cero peza e os correctores do operario |
| 5. **Machine** | Eixes, fuso ou fío, cambiador de ferramentas, mesa xiratoria. O seu tamaño e os seus límites deciden o que é posible. | Tormach, Sienci AltMill, Haas | Labras (ou faíscas) |

CamCraft abrangue os pasos 2 e 3. Un programa CAD abrangue o paso 1. Os pasos 4 e 5 corresponden ao taller: o control vén coa máquina.

O posprocesador é un tradutor e nada máis. Se a traxectoria da ferramenta está mal, o posprocesador escribe fielmente código erróneo. Por iso CamCraft comproba o programa antes de posprocesalo. Consulte [Posprocesamento](@/guide/check-and-post/posting.md) e [Particularidades do posprocesador e da máquina](@/guide/fundamentals/post-and-machine.md).

## Programación conversacional: o atallo na máquina

A **programación conversacional** omite os pasos 1 a 3. No control, o operario enche un formulario para un traballo sinxelo (facer o planeado dun bloque, baleirar un rectángulo, facer o tradeado dun círculo de furados, facer o corte dunha rosca) e o propio control escribe o código G. Non hai modelo CAD, nin CAM, nin posprocesador.

- **Axeitada para:** traballos soltos rápidos e formas sinxelas. É rápida na máquina e non fai falta ningún ordenador.
- **Use CAD e CAM no seu lugar para:** formas 3D reais, moitas operacións, pezas repetidas e todo o que queira simular e revisar en busca de cortes non desexados da ferramenta na peza antes de facer o corte.

Exemplos de controis conversacionais son PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS e a parte conversacional dun control de fío de Sodick. Moitos talleres usan as dúas formas: a conversacional para os traballos rápidos e CAM para o resto. CamCraft non substitúe un control conversacional.

## Tipos de máquinas CNC

Os cinco pasos son os mesmos para todo tipo de máquina. O que cambia é a forma en que a máquina elimina material e, polo tanto, que operacións, ficheiro de máquina e posprocesador se necesitan. [Tipos de máquina](@/guide/check-and-post/machines.md) enumera o que permite cada tipo.

| Tipo | Elimina material mediante | Máquinas de exemplo | En CamCraft |
|---|---|---|---|
| Fresadora (3 eixes) | unha fresa que xira, coa peza fixa | Tormach 770MX e 1100MX, Haas VF-2, Makera Carvera, fresadoras con LinuxCNC | Si |
| Fresadora cun 4.º ou 5.º eixe | unha fresa máis unha mesa xiratoria ou un cabezal basculante | Tormach cun microARC 4 | Si: 3+1, 4 eixes e 5 eixes (consulte [Mecanizado multieixe](@/guide/multi-axis/_index.md)) |
| Router | un fuso rápido sobre unha mesa plana grande | Sienci AltMill, Tormach 24R | Si |
| Torno | unha ferramenta fixa, coa peza xirando | Tormach 8L, 15L, 15LX | Si: torneadura (consulte [Torneadura](@/guide/operations/operations-turning.md)) |
| Plasma | un arco eléctrico a través de chapa | Tormach 1300PL | Si (consulte [Plasma](@/guide/operations/operations-plasma.md)) |
| Chorro de auga | un chorro de auga e abrasivo a alta presión | Ficheiros de máquina de chorro de auga que escribe vostede | A operación de perfil por chorro de auga (Waterjet Profile) e o posprocesador `waterjet-iso.cps`. Non se inclúe ningún ficheiro de máquina de chorro de auga. Consulte [Chorro de auga](@/guide/operations/operations-waterjet.md). |
| Electroerosión por fío | faíscas dun fío fino, coa peza en auga | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Si: Wire Contour. Os posprocesadores de fío aparecen en [Posprocesamento](@/guide/check-and-post/posting.md#post-processors). Consulte [Electroerosión](@/guide/operations/operations-edm.md). |
| Electroerosión por penetración | faíscas dun eléctrodo con forma | Calquera máquina de penetración con palabras de estilo ISO | Un modelo xenérico `sinker-edm.mch` e o posprocesador `sinker-iso.cps`. Os seus códigos de electroerosión complétaos vostede. |

## A impresión 3D é un camiño distinto

Para **imprimir** unha peza en lugar de obtela por corte, a cadea é **CAD, despois STL (ou 3MF), despois un laminador e despois a impresora**. O laminador divide o modelo en capas e escribe o código G da impresora. Isto está **fóra do alcance de CamCraft**. CamCraft crea traxectorias de ferramenta para o corte, non capas para a impresión.

- **Laminadores de código aberto:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Laminadores comerciais:** Simplify3D. Para impresoras de resina: Lychee Slicer e Chitubox.

A maioría dos fabricantes de impresoras remítenno a un destes. Use o que teña un perfil para a súa impresora.

<a id="design-files-native-and-neutral"></a>

## Ficheiros de deseño: nativos e neutros

Cada programa CAD garda o seu propio ficheiro **nativo**. Este contén o historial completo de operacións (bosquexos, extrusións e arredondamentos que aínda se poden editar). Un ficheiro **neutro**, como STEP, contén só a forma final, de modo que calquera programa o pode ler.

| Ficheiro | Orixe | Tipo | Ábrese en CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Nativo | Si, directamente |
| `.step`, `.stp` | Calquera programa CAD (exportación) | Neutro, só a forma | Si, directamente |
| `.f3d` | Fusion | Nativo | Non. CamCraft rexéitao cunha mensaxe que o nomea. Exporte a STEP ou convértao con Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Nativo | Non. Exporte a STEP ou convértao con Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Nativo | Non. Exporte a STEP ou convértao con Dutchman. |
| `.stl`, `.obj` | Impresión 3D, escaneados | Só triángulos | Si, pero non hai curvas nin caras verdadeiras. Consulte [Primeira execución](@/guide/getting-started/first-run.md). |
| `.dxf` | Debuxos 2D | Perfís 2D | Si, como un perfil sobre a peza en bruto. Consulte [Colocar un perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotipos, rótulos | Gráficos vectoriais 2D | Si, como un perfil sobre a peza en bruto, mediante os comandos `import_svg` de MCP e de script. A xanela de escritorio aínda non ten un elemento de menú para SVG. |

Hai dúas vías desde o programa CAD doutra persoa:

- **Exportar a STEP.** Só conserva a forma e funciona en todas partes.
- **Converter con Dutchman.** Conserva un historial editable en SolidCraft.

**Dutchman** é un conversor independente de ficheiros CAD nativos a deseños de SolidCraft. Le ficheiros nativos de varios programas CAD e escribe un deseño de SolidCraft (`.sc`). Conserva as operacións editables onde teñen equivalencia e conserva a forma final onde non a teñen. Despois SolidCraft edita o deseño e CamCraft mecanízao. Dutchman está nunha fase temperá de desenvolvemento: comprobe no seu resultado o que se trasladou. Non é parte de CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Quen abrangue cada paso

| Conxunto | CAD | CAM | Posprocesar | Control | Máquina | Nota |
|---|---|---|---|---|---|---|
| SolidCraft e CamCraft | Si | Si | Si | | | Dúas aplicacións. CamCraft abre `.sc` e STEP directamente e inclúe os seus propios posprocesadores. |
| Fusion | Si | Si | Si | | | Unha aplicación para deseño, CAM e posprocesadores. |
| SolidWorks e un complemento CAM | Si | Si | Si | | | CAD de SolidWorks. CAM e posprocesadores do complemento. |
| Tormach e PathPilot | | | | Si | Si | O fabricante da máquina subministra o control. PathPilot está baseado en LinuxCNC. |
| Mach3 ou Mach4 | | | | Si | | Un programa de control para PC para moitas máquinas de afeccionado e máquinas reconvertidas. Necesita unha tarxeta de control de movemento. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Ficheiro de máquina e posprocesador: a que responde cada un

Os dous ficheiros describen o lado da máquina, pero para lectores distintos. O **ficheiro de máquina** é para CamCraft. O **posprocesador** é para o control.

**Ficheiro de máquina (`.mch`): "Que pode facer fisicamente esta máquina?"**

- Percorridos e límites dos eixes (X, Y, Z, eixes xiratorios A e B, U e V do fío).
- Cinemática: onde está situado un eixe xiratorio e en que sentido xira.
- Intervalo de velocidade de xiro e potencia do fuso, e límites de avance.
- Tamaño do cambiador de ferramentas.
- Para a electroerosión por fío: os seus códigos de electroerosión e os datos do fío.
- Que posprocesador ofrece CamCraft para ela, cando o ficheiro o indica.

CamCraft úsao para planificar e comprobar. Rexeita unha traxectoria que a máquina non pode alcanzar. **Show work envelope** debuxa o percorrido da máquina como un contorno na vista. Un exemplo é `assets/machines/tormach-770mx-microarc4.mch`. Consulte [Tipos de máquina](@/guide/check-and-post/machines.md).

**Posprocesador (`.cps`): "Como quere este control que se escriba?"**

- Palabras G, M e T, e cales acepta o control.
- Formato dos números (punto decimal, díxitos, polgadas ou mm).
- Cabeceira do programa, cambio de ferramenta, refrixerante e fin de programa.
- Arcos (I/J ou R), ciclos fixos e ceros peza.
- Detalles do dialecto, como Heidenhain Klartext fronte a DIN/ISO.

Un exemplo é `assets/posts/tormach.cps`. Consulte [Posprocesamento](@/guide/check-and-post/posting.md#post-processors).

Un posprocesador pode servir para moitas máquinas. Varios ficheiros de máquina comparten o posprocesador de Tormach PathPilot, por exemplo. Unha máquina necesita o posprocesador que fala o seu control. Un ficheiro de máquina por si só non significa que exista un posprocesador correspondente.

## Ferramentas: o terceiro que necesita o posprocesador

Ademais da peza e da máquina, CAM necesita as súas **ferramentas de corte**: diámetro, dentes, raio da esquina, lonxitude e portaferramentas. O control ten a súa propia **táboa de ferramentas**: números de aloxamento e as lonxitudes e os diámetros que mediu. O **número** de ferramenta relaciona ambas as cousas. O posprocesador escribe `T5 M6` e o control busca a ferramenta 5.

| En CamCraft | Importación e exportación |
|---|---|
| Un **catálogo** integrado de ferramentas habituais entre as que escoller | `.camtools`: a biblioteca propia de CamCraft, con portaferramentas |
| A súa **biblioteca**: garde ferramentas e reutilíceas en distintos proxectos | `.csv`: a táboa de ferramentas de Tormach PathPilot |
| **Portaferramentas**: escolla na biblioteca de portaferramentas ou debuxe o perfil dun portaferramentas | `.TCM`: a biblioteca de ferramentas de Hurco WinMax |
| **Números de ferramenta** que vostede define para que coincidan cos aloxamentos da súa máquina | |

Ao importar unha táboa do control, tráense tamén os seus números de ferramenta, de modo que os programas posprocesados chaman ás ferramentas correctas. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md) para ver os pasos, os modos de importación e os límites.

## Que entra e que sae de CamCraft

| | Importa | Exporta |
|---|---|---|
| **Modelo da peza** | STEP, `.sc`, STL, OBJ | Permanece no proxecto |
| **Perfís** | DXF, SVG | Permanece no proxecto |
| **Tools** | `.camtools`, `.csv` de PathPilot, `.TCM` de Hurco, modelos do corpo de ferramentas | `.camtools`, `.csv` de PathPilot, `.TCM` de Hurco |
| **Machine** | Ficheiros de máquina `.mch` | Edítase e gárdase no proxecto |
| **Fixtures** | Modelos de mordazas e utillaxes. Consulte [Suxeición de pezas](@/guide/set-up/workholding.md). | |
| **Program** | | Código G a través do posprocesador escollido e follas de procesos |
| **Proxecto** | `.cc` (ficheiros antigos: `.camproj`) | `.cc` (todo o anterior nun só ficheiro; un ficheiro `.camproj` aínda se abre) |

## Parellas de máquina e posprocesador

Estes ficheiros de máquina e posprocesadores inclúense con CamCraft. Un ficheiro de máquina é un punto de partida: comprobe o seu percorrido, as ferramentas e a distancia de seguridade cos da súa máquina. [Posprocesamento](@/guide/check-and-post/posting.md#post-processors) ten a lista completa.

| Máquina | Control | Ficheiro de máquina | Posprocesar | Estado |
|---|---|---|---|---|
| Tormach 770MX con microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Inclúese |
| Plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Inclúese |
| Sienci AltMill 2x4, 4x4 e 4x8 | grblHAL | `sienci-altmill-4x4.mch` e os outros dous tamaños | `grblhal.cps` | Inclúese |
| Fresadoras Haas | Haas | `haas-vf2.mch` e outros | `haas.cps` | Inclúese |
| Fresadora cun control Heidenhain | Heidenhain TNC (DIN/ISO) | Ningún específico | `heidenhain.cps` | Inclúese |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Inclúese |
| Fresadora con LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Inclúese |
| Fresadora con Mach3 | Mach3 | Modelos da época de Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Inclúese. Seleccione o posprocesador manualmente e comprobe o control instalado. |
| Fresadora con Mach4 | Mach4 | Ningún específico | `mach4.cps` | Inclúese |
| Sodick ALC400G de electroerosión por fío | **Sen confirmar.** O posprocesador está escrito para Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Inclúese. Seleccione o posprocesador manualmente. Non se confirmou que o control do ALC400G coincida co posprocesador Mark 21. |
| Sodick LN2W de electroerosión por fío (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Inclúese. Só milímetros. Substitúa os valores tecnolóxicos de exemplo (condicións de corte, alturas das guías) polos valores do seu control antes de facer o corte. |
| Brother HS-70A de electroerosión por fío | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Redactado, sen verificar nun control. Introduza os percorridos e substitúa as condicións de exemplo. Lea `docs/user-guide/brother-hs70a-first-test.md` antes do primeiro corte. |

## Que posprocesador escollo?

1. **Identifique o seu control.** Mire a pantalla de inicio do control ou a placa de características para ver a marca e o modelo: por exemplo Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL ou Sodick LN2W. A marca da máquina non abonda: un mesmo modelo de fresadora CNC (router) pode saír con controis distintos.
2. **Use unha coincidencia exacta.** Se CamCraft ten un posprocesador para ese control, úseo. Use o ficheiro de datos da máquina correspondente cando o haxa.
3. **Se non, escolla o dialecto máis próximo.** A maioría das fresadoras de estilo Fanuc len o posprocesador Fanuc. LinuxCNC e PathPilot son parentes próximos. Siemens e Heidenhain teñen os seus propios posprocesadores.
4. **Primeiro, un corte en baleiro.** A primeira vez que probe un posprocesador, faga un corte en baleiro (fuso parado, Z subido). Anote cada liña que o control rexeite ou sobre a que avise.
5. **Aínda non hai ningún que sirva?** Pregunte no [Discord de CamCraft](https://discord.gg/bBWjkAgX5) ou abra unha incidencia. Indique o modelo de control e as súas mensaxes. Describa o que quere o control. Non envíe programas feitos con outro software CAM.

<a id="at-the-machine"></a>

## Na máquina

O programa está escrito. Ocorren tres cousas no control antes do corte do metal.

1. **Cargue o programa.** Use unha memoria USB, un recurso compartido de rede ou DNC. Algunhas máquinas admiten unha tarxeta SD. PathPilot, Mach4 e LinuxCNC abren o ficheiro directamente. Os controis industriais poden precisar un número de programa ou un nome de ficheiro determinado.
2. **Axuste o traslado de orixe e as lonxitudes das ferramentas.**
   - O **traslado de orixe** (`G54` e os demais) indica onde está o cero peza. Búsqueo cun buscador de arestas ou cun palpador.
   - As **lonxitudes das ferramentas** tómanse por contacto ou mídense cun medidor de ferramentas, e gárdanse na táboa de ferramentas do control, baixo cada número de ferramenta.
   - A folla de procesos de CamCraft indica que cero e que ferramentas espera o programa. Vexa [Follas de procesos](@/guide/set-up/setups.md#setup-sheets).
3. **Verifíqueo.** Faga un **corte en baleiro** por riba da peza (un ensaio en seco). Despois execute en modo **single block** (bloque a bloque) co **feed override** (corrector de avance) reducido nos primeiros movementos, e manteña unha man preto da parada de avance (feed hold). Comprobe a primeira penetración e cada cambio de ferramenta antes de deixar que o programa se execute. Vexa [Posta a punto](@/guide/fundamentals/proving-out.md).

## Como pode axudar a que CamCraft admita a súa máquina

A maioría das máquinas e posprocesadores novos veñen de propietarios que nos contan o que fai o seu control. As comprobacións en máquinas reais son a mellor proba que podemos obter.

**Por favor, comparta:**

- **A súa máquina e o seu control:** marca, modelo, modelo de control e versión do software, tomados da pantalla de inicio ou da placa de características.
- **Os manuais do fabricante:** manuais de programación ou de operación e listas de códigos G, M e T do fabricante da máquina ou do control, en PDF ou como ligazón.
- **O que acepta o seu control**, coas súas propias palabras. Por exemplo: "dá alarma con G21", "quere Z0 antes do roscado", "os arcos precisan R, non I/J".
- **Mensaxes de alarma exactas**, e a liña que causou cada unha.
- **Resultados de cortes en baleiro e de ensaios en seco** dos programas de CamCraft que lle enviemos.
- **Os datos numéricos da súa máquina:** percorridos, rango do fuso, capacidade do cambiador de ferramentas, disposición dos eixes xiratorios, alturas das guías.

**Por favor, non comparta:**

- Programas feitos con outro software CAM.
- Ficheiros de posprocesador doutros produtos CAM.
- Capturas de pantalla ou documentos doutro software CAM.
- Nada que estea suxeito a un NDA, nin ficheiros que non teña permiso para transmitir a outros.

CamCraft constrúese en sala limpa (clean-room). Pode aprender dos documentos do fabricante da máquina e de como se comporta a súa máquina. Nunca aprende do código nin da saída doutro produto CAM.

Envíeo ao [Discord de CamCraft](https://discord.gg/bBWjkAgX5), ou abra unha incidencia en [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Palabras que vai oír

Estes termos tamén están no [glosario](@/guide/reference/glossary.md).

| Termo | Significado |
|---|---|
| **STEP** (`.step`, `.stp`) | O formato neutro de modelos 3D que len a maioría dos programas CAD e CAM. |
| **Ficheiro nativo** (`.f3d`, `.sldprt`) | O ficheiro propio dun programa CAD, co seu historial de operacións de modelado editable. |
| **Dutchman** | Un conversor de ficheiros CAD nativos a deseños de SolidCraft. |
| **`.sc`** | Un ficheiro de deseño de SolidCraft. CamCraft ábreo directamente. |
| **Datos CL** | Localización do cortador (cutter location): a lista neutra de posicións da ferramenta que o CAM xera antes de calquera posprocesador. |
| **Código G** | O programa de texto que executa o control, un movemento ou comando por liña. |
| **Dialecto** | A variante de código G propia dun control. Dous controis poden discrepar sobre a mesma palabra. |
| **Work offset** (`G54` e outros) | Onde está o cero peza sobre a mesa, axustado polo operario na máquina. |
| **Corrector de ferramenta** (`H`, `D`) | A lonxitude e o raio medidos dunha ferramenta, gardados no control baixo o seu número de ferramenta. |
| **Número de aloxamento ou de ferramenta** | O número `T` que chama o programa. Debe coincidir coa ferramenta cargada nese lugar da máquina. |
| **Single block** (bloque a bloque) | O control executa unha liña e despois agarda. É a forma segura de avanzar paso a paso por un programa novo. |
| **Ensaio en seco ou corte en baleiro** | Executar o programa sen cortar, para atopar alarmas e movementos erróneos con seguridade. |

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
