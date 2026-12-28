+++
title = "Operacións"
description = "Os tipos de operación, os seus separadores de axustes e a xeración de traxectorias da ferramenta."
sort_by = "weight"
weight = 3
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Unha operación é un paso de mecanizado: unha ferramenta, unha zona que cortar e o xeito de cortala. A cinta mostra os grupos de operacións que pode executar a máquina montada, así que un documento de fresadora non ten operacións de torneadura e un documento de torno non ten fresado 3D. Unha máquina que fresa e tornea (un torno con ferramentas rotativas motorizadas) mostra ambos.

## Tipos de operación

| Grupo | Operacións |
|---|---|
| Fresado 2D | Face (planeado), Contour (contorneado), Pocket (caixeado), Slot (rañura), Trochoidal slot (rañura trocoidal), Slot Undercut (socavado de rañura), Trace (seguimento de curva), Adaptive (adaptativo), Offset (desprazamento), Engrave (gravado), V-Carve (gravado en V), Chamfer (chafrán), Circular (circular), Thread (rosca) |
| Fresado 3D | 3D Pocket (caixeado), 3D Finish (acabado), Deburr (desbarbado) |
| Tradeado | Drill (tradeado), Bore (mandrinado), Probe (palpado) |
| Multieixe | 5-Axis Contour (contorneado de cinco eixes), 5-Axis Parallel (paralelo de cinco eixes), Swarf, Adv. Swarf (Swarf avanzado), Rotary Contour (contorneado rotativo), Rotary Parallel (paralelo rotativo), Rotary Offset (desprazamento rotativo), Rotary Flow (fluxo rotativo), Rotary Guided (guiado rotativo), Multi-Axis Rough (desbaste multieixe), 5-Axis Flow (fluxo de cinco eixes), Multi-Axis Contour (contorneado multieixe), Multi-Axis Deburr (desbarbado multieixe) |
| Torneadura | Facing (planeado), Profile Rough (desbaste de perfil), Profile Finish (acabado de perfil), Groove Rough (desbaste de rañura), Groove Finish (acabado de rañura), Part (tronzado), Threading (roscado), Chamfer (chafrán), Taper (conicidade), Multi-Pass (multipasada), Form (forma), Bore (mandrinado) |
| Plasma | Plasma Profile (perfil de plasma), Center Punch (marcado de centros) |
| Electroerosión por fío | Wire Contour (contorneado con fío) |
| Electroerosión por penetración | Sinker Burn (erosión por penetración), Side Burn (erosión lateral) |
| Chorro de auga | Waterjet Profile (perfil por chorro de auga) |
| Láser | Laser Profile (perfil con láser) |

Cada tipo de fresado 3D ten a súa propia sección, cos seus axustes, valores predeterminados e rexeitamentos habituais, en [Operacións de fresado 3D](@/guide/operations/operations-3d.md).

Algúns tipos inclúen varias estratexias. Os tipos 3D abranguen o desbaste adaptativo por niveis e o acabado por contornos a Z constante, paralelo, por cristas, radial, en espiral, morph, de fluxo, de esquinas interiores e para zonas empinadas ou pouco inclinadas. O tradeado abrangue os ciclos de punteado, tradeado, tradeado por pasos, tradeado profundo, roscado con macho e mandrinado, e **Detect holes** atopa por vostede os furados do modelo. As operacións de fresado tamén se poden indexar (3+2) a un plano inclinado nunha máquina que poida inclinar.

Cada tipo de fresado 2D e de furados ten a súa propia sección, cos seus axustes, valores predeterminados e rexeitamentos habituais, en [Operacións de fresado 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Os separadores de axustes

A páxina dunha operación agrupa os seus axustes en separadores. Cada tipo mostra só os separadores para os que ten axustes. 2D Contour é a excepción: a súa páxina é unha única columna de grupos despregables cunha banda de estado na parte superior (véxase [2D Contour](@/guide/operations/operations-2d.md#2d-contour)).

Os separadores son:

- **Geometry:** a ferramenta e o que se vai cortar. Seleccione caras, arestas ou lazos na vista e, a seguir, axuste a contención, o desprazamento, a extensión e os límites adicionais ou abertos cando o tipo teña unha área. Con **Source** en Selection, o botón **Align WCS (3-2-1)** só aparece nos tipos que admiten seleccións de referencia (unha cara plana, unha cadea de arestas rectas e un vértice ou furado). Rotary Flow, Rotary Guided, Multi-Axis Contour, Wire Contour, Sinker Burn e Sinker Side Burn non admiten esas seleccións, así que non mostran ningún botón.
- **Heights:** alturas de seguridade, de retracción, superior e inferior, e desde onde se mide cada unha.
- **Passes:** distancia lateral entre pasadas, profundidade de pasada, material en exceso e os axustes de estratexia propios do tipo.
- **Lead in / Lead out:** como entra a ferramenta, como se move entre niveis e como sae do corte, e as unións entre cortes.
- **Feeds:** velocidade do fuso e velocidades de avance.
- **Machine:** só nos poucos tipos que accionan unha función de máquina propia.

Os cambios feitos nunha páxina quedan pendentes ata que preme **Apply** ou {{ <icon name="act-generate" /> }} **Generate**. **Close** e o cambio a outra páxina tamén os aplican; **Discard edits** no menú de máis opcións da páxina descártaos. Os cambios aplicados pódense desfacer con Ctrl+Z (Cmd+Z en macOS).

Cada tipo de torneadura ten a súa propia sección, cos seus axustes, valores predeterminados e rexeitamentos habituais, en [Operacións de torneadura](@/guide/operations/operations-turning.md).

## Que selecciona un clic

Os botóns **Pick** teñen un leve matiz da cor de selección cando están inactivos. Un botón activado usa a cor de selección completa e un contorno. Isto marca o destino de selección activo. Pase o punteiro sobre unha cara, aresta ou esquina seleccionada na vista para resaltar a súa fila no separador Geometry.

Todas as páxinas que toman unha selección da vista (xeometría de operación, límites, aliñamento do amarre, restricións de útiles de suxeición, orixe da peza) seguen a mesma regra:

- **Unha cara é a cara enteira.** Ao facer clic en calquera punto dunha cara plana, ou dunha parede curva lisa, selecciónase toda ela, nunca un dos triángulos cos que se debuxa o modelo.
- **Un clic toma unha cara; un dobre clic toma as caras tanxentes.** Un clic simple selecciona a única cara que está baixo o cursor. Un dobre clic engade as caras que continúan desde ela sen formar aresta viva (un arredondamento e as paredes que enlaza), no mesmo paso de desfacer que o primeiro clic. A indicación do modo Face dio así: "Click: one face · Double-click: tangent faces" (clic: unha cara · dobre clic: caras tanxentes). Unha selección por recadro toma un elemento por cada cara plana ou curva. **Do not touch** segue a mesma regra: un clic protexe unha cara, e un dobre clic protexe a banda tanxente.
- **Unha aresta é unha aresta real do modelo:** onde dúas caras se atopan formando unha aresta viva, ou o bordo aberto dunha superficie laminar. As liñas entre os triángulos dentro dunha cara, ou arredor dunha parede lisa, nunca se poden seleccionar.
- **Un punto é un vértice** onde se xuntan arestas do modelo, ou o extremo dunha aresta aberta. Un vértice do mallado dentro dunha cara ou ao longo dunha aresta redonda non é un punto.
- **Só o que pode ver.** Un clic toma a superficie que está diante, e unha aresta ou un vértice só cando está visible nese lugar. Non se selecciona nada que estea detrás da peza a través dela; xire a vista para chegar a iso.
- **Só o que pide a páxina.** Preto dunha característica, un vértice ten prioridade sobre unha aresta e unha aresta sobre unha cara, pero só entre os tipos que admite a páxina: un plano selecciónase mediante unha cara, polo que nunca se axusta a unha aresta.

O modo de arestas selecciona a cara que está entre as arestas cando non hai ningunha aresta baixo o cursor; Alt+clic (Option+clic en macOS) selecciona un só segmento de aresta en vez da cadea enteira. A mesma regra vale para as seleccións que un axente de IA fai a través de MCP mediante o identificador de característica: un identificador que un clic non podería ter seleccionado rexéitase cunha mensaxe que o nomea.

## Orde

As operacións pasan polo posprocesador na orde na que as lista o navegador. Que orde escoller, e por que, explícase en [Orde das operacións](@/guide/check-and-post/order-of-operations.md).

## Receitas de corte

Unha receita de corte conserva os axustes dunha operación que cortou ben, para que poida usalos de novo noutra xeometría. Contén o tipo da operación, a súa ferramenta, todos os parámetros (profundidades, profundidade de pasada, avances, pontes de suxeición, movementos de entrada e de saída, ramplas) e o material da peza que está vixente. As receitas gárdanse na súa propia biblioteca de receitas, non no documento.

- **Gardar:** faga clic co botón dereito nunha operación no navegador e escolla **Save as Cut Recipe**. Escriba un **Recipe name** e faga clic en **Save**. Se o nome xa está na biblioteca, pídese confirmación antes de substituír esa receita.
- **Aplicar:** faga clic co botón dereito na fila **Operations** e escolla **Apply Cut Recipe…**. Escolla unha receita e despois faga clic en **Apply to Current Pick** para engadir a operación no modelo ou na xeometría que seleccionou antes de abrir a lista, ou en **Apply to Stock**. A nova operación é un só paso de desfacer e non se xera ata que vostede a xere.

Unha receita rexéitase, cunha mensaxe que a nomea, cando a súa ferramenta xa non está no documento ou cando o seu material non é o material vixente; tamén se aplican todas as comprobacións dunha operación nova. A través de MCP, `save_cut_recipe`, `list_cut_recipes` e `apply_cut_recipe` fan o mesmo. Na xanela aberta, `save_cut_recipe`, `rename_cut_recipe` ou `delete_cut_recipe` dun axente agarda a que vostede permita a escritura do ficheiro.

Esta receita non é o mesmo que os datos de corte dunha ferramenta de chorro de auga ou de láser (por material e grosor) da páxina [Máquinas](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Xeración

{{ <icon name="act-generate" /> }} **Generate** calcula a traxectoria da ferramenta e compróbaa. Unha operación pode estar nun de tres estados (indicado pola súa icona no navegador):

- {{ <icon name="badge-never" /> }} **Never generated:** nunca se xerou.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** algo do que depende (o modelo, a peza en bruto, a ferramenta, o cero peza ou os seus propios axustes) cambiou desde que se xerou. Xérea de novo.
- {{ <icon name="badge-ok" /> }} **Up to date:** a traxectoria da ferramenta gardada na caché corresponde ás súas entradas.

Na aplicación de escritorio, a traxectoria da ferramenta xérase en segundo plano. Mentres se executa, unha tarxeta na parte superior central da área de visualización mostra **Xeración** co nome da operación, "(2 of 5)" cando hai máis operacións agardando a súa quenda, os segundos que leva en execución, unha barra de progreso e un botón **Cancel generation**. A tarxeta desaparece cando a traxectoria da ferramenta está lista, cando se rexeita a xeración (o motivo queda na tarxeta **Issues**) ou cando vostede cancela. Cancel conserva a traxectoria da ferramenta antiga e descarta as operacións que están agardando.

Mentres tanto, a xanela segue a poder usarse: pode xirar a vista, seleccionar e editar. Se edita, desfai ou elimina a operación mentres se xera, o seu resultado descártase e unha mensaxe pídelle que a xere de novo, de xeito que un resultado antigo nunca sobrescribe axustes máis novos. **Regenerate all stale** usa o mesmo proceso en segundo plano e a mesma tarxeta de progreso. O lote aplícase como un só paso que se pode desfacer. **Cancel generation** detén o lote sen substituír as traxectorias antigas. Un Generate individual que vostede inicie mentres tanto agarda ata que remate o lote.

Cando CamCraft non pode calcular unha traxectoria segura para algunha parte dunha operación {{ <icon name="badge-warning" /> }}, non lle entrega unha parcial nin unha adiviñada: a xeración detense cunha mensaxe que nomea o axuste ou a xeometría que causa o problema. Os movementos que as comprobacións marcan como non seguros sinálanse na área de visualización, e pode facer clic nunha mensaxe que nomee un lugar para encadralo.

### Estado Failed, progreso e Cancel

Unha xeración rexeitada dá un cuarto estado, **Failed**: a operación garda o motivo e o lugar, mostra o motivo onde mostra o estado da operación e nunca pasa polo posprocesador. Consulte [Como ler un rexeitamento](@/guide/reference/refusals.md) para saber que o elimina.

Mentres se executa un traballo, a páxina da operación e a tarxeta de progreso mostran canto avanzou. Unha operación 3D mostra unha porcentaxe, ou "step 7" cando só se contan pasos. Unha operación 2D non mostra ningunha porcentaxe: a tarxeta na parte superior da vista mostra a operación, os segundos que leva en execución e unha barra baleira, e a liña de estado da páxina da operación só di "Generating". A barra énchese, e móstrase unha porcentaxe, só cando o xerador coñece o total. A porcentaxe nunca retrocede, e só marca 100 % cando a traxectoria da ferramenta está lista.

**Cancel generation** na capa superposta detén o proceso na súa seguinte comprobación. Un traballo cancelado non escribe ningunha traxectoria da ferramenta nin ningunha entrada no historial, polo que unha operación que nunca se xerou segue así, e unha traxectoria antiga conserva o seu propio estado, actual ou obsoleta. Cancel tamén elimina os traballos que agardan na cola e unha rolda de Regenerate All. Un xerador 2D só se detén nas súas dúas comprobacións: unha cancelación despois da segunda descarta o resultado, pero o cálculo pode rematar en segundo plano. As incidencias abertas dunha operación, incluída unha que fallou, tamén se mostran en [A tarxeta Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Comprobación

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} cando están ocultas) mostra á vez todas as traxectorias da ferramenta gardadas na caché.
- {{ <icon name="act-simulate" /> }} **Simulate** reproduce o programa sobre a peza en bruto. A tarxeta de reprodución na parte inferior da vista ten os controis para retroceder, reproducir ou pausar e avanzar, unha liña de tempo cun segmento con nome para cada operación, o tempo, a velocidade e **Stop**, que sae da simulación. Faga clic ou arrastre na liña de tempo para mover o cursor de reprodución; faga clic no nome dunha operación para ir ao seu comezo. Manteña o rato sobre o anaco da liña de tempo que corresponde a unha operación para ler o seu nome, o seu tempo e o seu comezo e fin. Os tempos de todas as operacións suman o tempo total. A liña de tempo non conta os cambios de ferramenta, as pausas nin os cambios de amarre. Estes son tempos de simulación: usan as velocidades da máquina, e o avance rápido ata unha operación cóntase nesa operación. Difiren das estimacións da lista de ferramentas, da páxina da operación, da folla de procesos e de MCP, que contan a traxectoria propia de cada operación cun avance rápido de 100 mm/s e engaden 20 s por cada cambio de ferramenta. Nunha xanela demasiado baixa para a tarxeta, Pause e Stop quedan nunha pequena franxa abaixo á dereita da vista. **Next op** (Page Down) e **Previous op** (Page Up) pausan a reprodución no comezo dunha operación, co material en bruto que deixan as operacións anteriores. O indicador nomea a operación e a ferramenta que corta, co seu número T. Unha marca fina na liña de tempo mostra cada cambio de ferramenta, e a axuda emerxente de cada segmento indica o número T da súa operación. Cando a xanela é demasiado baixa para os controis de reprodución, unha pequena franxa abaixo á dereita da vista conserva **Pause** (ou **Play**) e **Stop**, de xeito que sempre pode deter a reprodución.
- {{ <icon name="tree-stock" /> }} **Deviate** compara a peza en bruto mecanizada co modelo e colorea os lugares onde queda material ou onde o programa cortou dentro da peza. **Frame rest** e **Frame gouge** levan a vista ao peor lugar de cada caso.

Os tipos multieixe, Probe, Plasma Profile, Waterjet Profile, Laser Profile e os tipos de electroerosión (EDM) (Wire Contour, Sinker Burn, Sinker Side Burn) teñen cada un a súa propia referencia, con axustes, valores predeterminados e rexeitamentos habituais: [Operacións multieixe](@/guide/multi-axis/operations-multiaxis.md), [Palpado](@/guide/operations/operations-probing.md), [Corte por plasma](@/guide/operations/operations-plasma.md), [Corte por chorro de auga](@/guide/operations/operations-waterjet.md), [Corte por láser](@/guide/operations/operations-laser.md) e [Electroerosión por fío e por penetración](@/guide/operations/operations-edm.md).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
