+++
title = "Unidades e coordenadas"
description = "En que unidade está cada número e desde que sistema de referencia se mide cada coordenada."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

A maioría dos erros de unidades e coordenadas veñen de supoñer que dous números comparten unha unidade ou un cero cando non é así. Esta páxina indica, para cada tipo de número en CamCraft, en que se mide e desde onde.

## Unidade do documento e unidade do programa

Dentro de CamCraft todas as lonxitudes están en milímetros, sempre. A **unidade do documento** (milímetros ou polgadas, escollida co axuste **Units** na páxina Setup > Stock) é só unha lente: cambia como se mostran e se escriben as lonxitudes e os avances, e como os citan as mensaxes. Un valor escrito en polgadas convértese a milímetros ao introducilo, e a xeometría e os parámetros gardados non cambian cando volve cambiar a lente.

A **unidade do programa** é a que escribe o posprocesador, e é a unidade do documento: a cada posprocesador indícaselle esa escolla, nunca a do ficheiro de datos da máquina.

- A maioría dos posprocesadores escriben programas en milímetros ou en polgadas. Poña o documento en polgadas e xere o programa en polgadas.
- Os posprocesadores Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM (electroerosión por fío) e Sodick LN2W só escriben milímetros, e rexeitan un documento en polgadas cunha mensaxe que o nomea.
- A escolla de unidades finais da páxina **Post** ("Program's unit", "Inch (G20)", "mm (G21)") só determina que palabra de unidade escribe antes do final do programa un posprocesador que o admita, para que o control numérico non quede na outra unidade. O valor predeterminado deixa en vigor a propia unidade do programa.

Comprobe a palabra de unidade e algunhas coordenadas do seu primeiro programa antes de executalo.

<a id="imported-models"></a>

## Modelos importados

- **STEP** declara a súa unidade de lonxitude no ficheiro. CamCraft léea antes de construír calquera xeometría: os milímetros, metros e outros prefixos do SI, e as unidades baseadas nunha conversión, como a polgada, escálanse a milímetros ao importar. O resumo da importación na liña de estado nomea a unidade, por exemplo `length unit: in (stated by the file)`. Un ficheiro cuxos contextos non concordan, ou cuxa unidade CamCraft non pode converter, rexéitase cunha mensaxe que o nomea en vez de adiviñar a unidade.
- **Un ficheiro STEP que non declara ningunha unidade de lonxitude** nunca se le cunha unidade adiviñada. A aplicación de escritorio pregunta en que unidade se debuxou o modelo: **Millimeters (mm)** ou **Inches (in)**. Despois importa o ficheiro nesa unidade, e o resumo di `stated at import`. **Cancel** non importa nada. A pregunta volve aparecer na seguinte importación dese ficheiro. Un script ou un cliente MCP declara a unidade con `units` (`"mm"` ou `"in"`); sen ela, a importación rexéitase. Un portaferramentas ou un útil de suxeición procedente dun ficheiro así rexéitase: volva exportar o ficheiro coa súa unidade.
- **STL** e **OBJ** non levan ningunha unidade. Os lectores non aplican ningunha escala, así que os seus números tómanse tal como están, é dicir, como milímetros. Por tanto, un modelo exportado en polgadas chega 25.4 veces máis pequeno do debido.
- **Os perfís DXF e SVG** son debuxos 2D que se sitúan sobre a cara superior da peza en bruto dun amarre (`import_dxf` e `import_svg` mediante MCP, `cam.importDxf` e `cam.importSvg` en scripts). Un DXF indica a súa unidade en `$INSUNITS`. Un SVG indica o seu tamaño nos atributos `width` e `height` do elemento `<svg>`: mm, cm, in, pt, pc ou px (96 px por polgada), co `viewBox` para as unidades do debuxo. Un debuxo que non indica ningunha das dúas cousas rexéitase cunha mensaxe que o nomea ata que vostede indique a unidade dunha unidade de debuxo (mm ou in); nunca se adiviña. O eixe Y de SVG apunta cara abaixo, polo que CamCraft invérteo: o debuxo vese como en Inkscape ou Illustrator. Os arcos circulares seguen sendo arcos; as curvas de Bézier e outras elipses convértense en liñas curtas cunha tolerancia de 0.005 mm. A importación aplica as transformacións de grupo e usa as etiquetas ou os ID dos grupos de nivel superior como capas de bosquexo. O sufixo de unidade dun tamaño como `10MM` lese sen distinguir maiúsculas de minúsculas. Para un SVG sen tamaño físico, pase `units: "mm"` ou `units: "in"` nas opcións de importación. Para un SVG con tamaño, omita `units`. A importación omite texto, imaxes, trazados de recorte, máscaras e marcadores, e cóntaos na resposta. Converta o texto en trazados no editor antes de exportar. O recheo e o trazo non se len: unha forma con trazo impórtase como a súa liña central, non como o contorno do trazo. Para facer o corte do contorno, converta o trazo en trazado no editor. Unha folla de estilos só pode conter regras de pintura e de texto. Un ficheiro cunha regra que oculta, move ou cambia o tamaño dunha forma, cun elemento de animación ou cunha referencia a unha entidade DOCTYPE rexéitase cunha mensaxe que o nomea: a importación nunca leva ao corte dunha forma que o editor mostra cun tamaño distinto ou non mostra.
- **Comprobe o tamaño despois de cada importación.** A páxina Stock informa do tamaño e das dimensións totais dos modelos. Compare unha cota que coñeza, por exemplo unha placa de 2 in que debería medir 50.8 mm (ou 2.0000 in co documento en polgadas). Un resultado desviado 25.4 veces significa que a unidade do ficheiro non era a que se supuña.
- **O orzamento de facetas STEP** é o número máximo de triángulos que unha importación STEP pode producir ao teselar (campo na páxina do modelo; o argumento `facetBudget` de `cam.import` en scripts). É un límite de calidade, non unha unidade, pero un orzamento demasiado baixo dá un modelo groseiro. Un valor fóra do intervalo permitido rexéitase cunha mensaxe que o nomea, e o orzamento só se garda co modelo cando difire do predeterminado.

## Ferramentas, bibliotecas de ferramentas, máquinas e portaferramentas

- Un ficheiro de **biblioteca de ferramentas** (`format: camcraft-tools`) ten un campo opcional `units` no nivel superior. Os lectores só aceptan `mm` (ou a ausencia de `units`) e rexeitan calquera outra cousa ("lengths are mm", é dicir, as lonxitudes van en mm). Todos os números do ficheiro son milímetros, sexa cal sexa a unidade do documento.
- Un **ficheiro de datos da máquina** (`.mch`) indica a súa propia unidade de lonxitude en `kinematics.default.units.length`: `mm`, ou `inch` / `inches`. Cando indica polgadas, o lector multiplica por 25.4 ao cargar todas as distancias e as distancias por minuto, de xeito que os percorridos, a retracción segura e os números similares se indican na unidade do ficheiro e se usan en milímetros. A folla de propiedades da máquina mostra os números tal como os indica o ficheiro. `units.angle` son graos. Unha unidade de lonxitude distinta de mm ou polgada fai que se rexeite o ficheiro.
- **Os portaferramentas e os útiles de suxeición** son mallas, polo que seguen a regra dos modelos: os números da malla son milímetros salvo que un ficheiro STEP declare outra cousa. Alí rexéitase un ficheiro STEP que non declare ningunha unidade. As lonxitudes dadas aos comandos das ferramentas de software e de MCP son milímetros, non a unidade do documento.

## Sistemas de referencia e coordenadas

1. **Sistema do modelo.** As coordenadas da xeometría importada (en milímetros, despois de aplicar a unidade do STEP).
2. **Sistema do amarre.** Cada amarre pode suxeitar a peza de xeito distinto: o seu aliñamento da peza é a transformación ríxida do sistema do modelo ao amarre, para determinar que cara queda sobre a mesa ou que bordo vai ao longo de X. A peza en bruto, o WCS e os útiles de suxeición do amarre colócanse nese sistema.
3. **WCS (sistema de coordenadas da peza).** Cada amarre ten exactamente un: unha orixe e uns eixes. As seleccións que o definen (os papeis de orixe, X, Y e Z a partir de elementos da área de visualización, ou a grella de ancoraxe) poñen todas en cola o mesmo comando, que se pode desfacer. As alturas "from the work offset" (desde o cero peza) len este mesmo WCS.
4. **Palabra de cero peza.** De `G54` a `G59` é só a etiqueta que o posprocesador escribe para o WCS do amarre. Cambiala non move nada; non selecciona ningunha orixe gardada. Un amarre sen etiqueta escribe `G54`. Rexéitase un programa dun só ficheiro no que dous amarres escriben a mesma palabra con colocacións distintas, porque o control ten un só rexistro por palabra.
5. **Sistema da máquina.** As coordenadas propias do control. O programa está en termos do WCS: o posprocesador resta a orixe do WCS das coordenadas globais e, durante a execución, o control volve sumar o valor `G54` que ten gardado. O cero máquina é o que vostede fixe no control ao facer o toque.

O posprocesador aplica a translación e, nos posprocesadores e operacións que o admiten, un cero peza rotado arredor de Z (incorporado en XY, ou mediante a rotación propia do control). Un cero peza inclinado rexéitase cunha mensaxe que o nomea. Unha rotación arredor de Z tamén se rexeita onde non está verificada, por exemplo en palpado, EDM, torneadura, traballos xiratorios, multieixe e 3+2 inclinados; use alí o aliñamento da peza do amarre.

**Por que importa o cero Z.** Cada Z posprocesado é relativo á orixe do WCS. Se a orixe está na parte superior da peza en bruto, unha profundidade de 5 mm escríbese como `Z-5`; se está na mesa, o mesmo corte escríbese como un Z positivo. Faga o toque no control no lugar onde puxo a orixe do WCS, ou o programa quedará desprazado pola diferenza.

## Peza en bruto

A peza en bruto é unha caixa, un cilindro ou un sólido creado a partir do modelo, colocado no sistema do amarre, como o WCS. A orixe do WCS é o cero desde o que se escribe o programa, e a peza en bruto é só o material; ningún dos dous define o outro. Nunha caixa ou un cilindro que estea en escuadra co amarre, ao xirar a peza consérvase a sobremedida da peza en bruto en cada lado, de modo que a parte superior segue sendo a superior. Un segundo amarre pode, no seu lugar, tomar o material que deixa o amarre anterior.

## Eixes xiratorios e tornos

- Os ángulos son graos en todas partes: ficheiros de datos da máquina, percorridos xiratorios e palabras do programa.
- O vector `axis` dun eixe xiratorio dá a súa dirección, e o signo do vector é o seu sentido: `[1, 0, 0]` significa que un A positivo xira a ferramenta arredor de +X segundo a regra da man dereita, con respecto á peza. Unha máquina que xira no sentido contrario indica `[-1, 0, 0]`, e o posprocesador Tormach cambia para ela o signo das súas palabras A.
- Os posprocesadores de torno (Fanuc Lathe, Tormach lathe) usan X en **diámetro**: a palabra X é o dobre do raio desde o eixe do fuso, no plano G18 (ZX).

## Erros habituais

- Un esquema ou script que lle indicase a un axente unha unidade errónea para un desprazamento de portaferramentas colocaría o portaferramentas cun erro de 25.4 veces: os números das ferramentas de software e de MCP son milímetros, mostre o que mostre o documento.
- Un STL ou OBJ en polgadas importado sen comprobar o tamaño (25.4 veces demasiado pequeno).
- Medir o cero Z desde o lugar equivocado, ou etiquetar un amarre como `G55` cando nunca se fixo o toque para o `G55` do control.
- Ler como milímetros os números dun ficheiro de datos da máquina cando o ficheiro indica `inch`.
- Ler unha palabra X de torno como un raio.
- Ler un número dunha mensaxe de rexeitamento na unidade equivocada: comprobe a unidade que indica a mensaxe.

Consulte tamén [Amarres](@/guide/set-up/setups.md) e [Posprocesado](@/guide/check-and-post/posting.md).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
