+++
title = "4 eixes continuo: operacións rotativas"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided: traballos de acabado e desbaste nun eixe xiratorio."
weight = 3
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

No traballo continuo con 4 eixes, o eixe xiratorio xira mentres a ferramenta realiza o corte. En CamCraft isto inclúe cinco operacións **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided. As tres primeiras mecanizan unha forma de revolución, como unha árbore ou un material en bruto para unha leva. Rotary Flow mecaniza a banda entre as cadeas guía seleccionadas; Rotary Guided executa pasadas ao longo da peza, dirixidas por cadeas guía seleccionadas. Os seus axustes, valores predeterminados e rexeitamentos están na referencia de [Operacións multieixe](@/guide/multi-axis/operations-multiaxis.md); esta páxina trata o que a referencia non trata: como se corresponde o eixe coa máquina, o avance, os posprocesadores e un exemplo desenvolvido.

## Como se determina o eixe

Na lapela Passes, **Rotation axis** declara a dirección do eixe da operación. Sen un eixe de operación, CamCraft usa a liña do eixe xiratorio da máquina montada a través do cero peza. Se non se declara ningún dos dous, axusta o eixe a partir da malla. O modelo debe concordar co eixe resolto. Unha discrepancia rexéitase cunha mensaxe que a nomea.

Coloque o cero peza na liña central do eixe xiratorio. Nunha mesa A arredor de X, o eixe vai ao longo de X. A letra posprocesada vén da máquina montada: A na Doosan DNM, microARC 4 ou HRT210, e C en `millturn.mch`. A comprobación da máquina no posprocesado segue avaliando o alcance e o percorrido.

## Avance nun movemento rotativo

`tormach.cps` usa avance de tempo inverso (`G93`) para os movementos simultáneos de A arredor de X. O seu tempo é o maior de dous: o tempo que tarda a ferramenta en percorrer a traxectoria posprocesada ao avance da operación, e o tempo que tarda A en xirar á velocidade que declara o ficheiro de datos da máquina. Un movemento que só xira A permanece en `G94` con F en graos por minuto. `G94` volve antes de cada movemento que non sexa un avance `G93` e ao final da sección. O ficheiro de datos da máquina debe declarar a velocidade de A (`max_normal_speed`), ou o posprocesador rexeita o programa. [O seu primeiro programa continuo de 4 eixes](@/guide/getting-started/first-continuous-4axis-part.md) le un programa deste tipo liña por liña.

`haas.cps` usa a mesma regra de tempo para un A arredor de X, con tres diferenzas que proveñen dos manuais de Haas. Un movemento que só xira A tamén é un movemento `G93`: en `G94` o control numérico converte F nunha velocidade de A mediante Setting 34 (o diámetro da peza), que o posprocesador non pode ver. Un avance rápido que xira A é un `G93 G1` ao avance lineal máis rápido declarado para a máquina, non un `G0`: en rápido, os eixes Haas chegan en momentos distintos. A palabra F é como máximo 45000, o maior F de `G93` que permite o manual de Haas NGC. Coa opción **Use rotary brake codes**, M11 vai antes do primeiro movemento `G93` e M10 despois do `G94`.

Os demais posprocesadores incluídos escriben unha palabra F simple, sen conversión a tempo inverso nin a graos por minuto para un movemento de xiro. Onde o ficheiro de datos da máquina indica a velocidade dun eixe xiratorio, a comprobación da máquina avalía o movemento con respecto a ela, e `fanuc-lathe.cps` rexeita un movemento rápido do eixe C cando a máquina non indica ningunha velocidade de C. Con eses posprocesadores, un control que requira avance en tempo inverso para os movementos simultáneos non pode usar o programa posprocesado tal como está.

## Posprocesadores para movementos xiratorios continuos

Os posprocesadores con saída TCP escriben un eixe xiratorio que cambia durante o corte: `fanuc.cps` e `doosan-dnm.cps`. `tormach.cps` escribe sen TCP un A arredor de X que cambia dentro dunha operación: el mesmo converte cada punto ao sistema de referencia da mesa, mantén A contando máis alá de 360 (PathPilot non reinicia a conta de A) e escribe os movementos que xiran A en tempo inverso (`G93`), limitados polo avance e pola velocidade de A que indica a máquina. `haas.cps` tamén posprocesa movementos continuos de A arredor de X sen TCP, coas regras de avance anteriores. Os posprocesadores que non admiten ese modo rexéitano. Consulte [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md).

## Comprobacións (Checks)

As operacións xiratorias executan unha comprobación de campo radial: a banda da fresa contra a superficie axustada, a peza en bruto e a peza, para detectar cortes non desexados da ferramenta. Unha malla importada máis grosa do prometido ten o seu exceso descontado da marxe permitida e, se o exceso vai máis alá dela, a operación rexéitase. A peza en bruto é o sólido da peza en bruto do amarre.

## Caras dos extremos e o prato

Rotary Parallel fai o acabado de todo o modelo, e iso inclúe as caras dos seus dous extremos, ata o eixe. Unha barra nun eixe xiratorio está suxeita por un extremo. Se o modelo remata onde a barra continúa dentro do prato, unha pasada nesa cara do extremo é un corte a través da barra. Por iso Rotary Parallel le a peza en bruto. Onde a peza en bruto continúa máis alá dun extremo do modelo en máis dun diámetro de ferramenta, o centro da bóla non pasa dese extremo: a cara do extremo déixase sen mecanizar, e unha nota na operación indica o extremo. Onde a peza en bruto remata co modelo, ou continúa nun diámetro de ferramenta ou menos, a cara do extremo córtase ata o eixe. Faga a peza en bruto tan longa como a barra real, para que CamCraft vexa o material que hai, e probe o programa cun corte en baleiro. Ningún axuste cambia esta regra.

Rotary Offset precisa dúas voltas do eixe xiratorio por cada nivel no que hai corte. O ficheiro microARC 4 incluído non indica ningún límite de percorrido de A e permite contas continuas de A. O anterior rexeitamento por percorrido de -360..360 xa non se aplica. Un ficheiro de máquina personalizado pode indicar o percorrido de A; o posprocesador rexeita unha conta que supere ese límite. Isto non permite verificar os axustes do control, os cables nin os útiles de suxeición dunha máquina real.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Un eixe xiratorio no lado dereito da mesa

As guías paso a paso ([indexada](@/guide/getting-started/first-4axis-part.md) e [continua](@/guide/getting-started/first-continuous-4axis-part.md)) colocan o prato no extremo -X: X0 está na cara do extremo libre da barra e a barra esténdese cara a -X. Un microARC 4 tamén pode ir no lado dereito da mesa. Entón o prato está no extremo +X e a barra esténdese cara a +X desde X0. O que cambia:

1. **Ficheiro de datos da máquina.** O signo do vector `axis` do eixe xiratorio é o sentido de A (`assets/machines/AGENTS.md`). No lado dereito, a unidade está virada cos extremos invertidos, así que un A positivo xira a peza no sentido contrario arredor do +X da máquina. Monte **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). É o ficheiro do lado esquerdo `tormach-770mx-microarc4.mch` con `"axis": [-1.0, 0.0, 0.0]` na peza `arc4`. O posprocesador Tormach cambia o signo das súas palabras A para este ficheiro: unha inclinación de 90 graos posprocésase como `G0 A-90` (fixado por `a_reversed_a_vector_posts_the_angle_negated` en `crates/app/tests/tormach_fourth_axis.rs`). Non decida só polo lado da mesa: decida coa comprobación en MDI que aparece máis abaixo.
2. **Orientación da peza.** Poña a cara do extremo libre da barra en G54 X0 e o extremo do lado do prato cara a +X. Y0 e Z0 seguen na liña central de A, como antes. Coloque o modelo e a peza en bruto de xeito que a barra se estenda cara a +X desde X0, tal como está na máquina. Rotary Parallel deixa sen mecanizar a cara do extremo do modelo do lado do prato, agora o extremo +X, cando a peza en bruto continúa máis alá dela en máis dun diámetro de ferramenta; a nota na operación indica o extremo. Faga a peza en bruto tan longa como a barra real.
3. **Comprobe o sentido de A na máquina.** En MDI, coa ferramenta ben afastada, execute `G0 A90` desde A0. Se o lado que mira cara á parte dianteira da máquina (-Y) pasa arriba, use `tormach-770mx-microarc4.mch`. Se é a parte traseira (+Y) a que sobe, use o ficheiro do lado dereito. Volva posprocesar despois dun cambio. Non execute o programa antes de que se supere esta comprobación.

**O que dá o posprocesador.** A peza da [guía paso a paso indexada](@/guide/getting-started/first-4axis-part.md), virada cos extremos invertidos ao lado dereito e co ficheiro do lado dereito, dá o programa do lado esquerdo co signo cambiado en cada palabra X, Y, I e J. As palabras Z non cambian. As palabras A do lado esquerdo son `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. No lado dereito son as mesmas, pero a cara que queda debaixo da barra posprocésase como `G0 A-180`. É a mesma posición que A180, pero desde A90 o eixe xiratorio xira 270 graos no outro sentido, non 90 graos. Z está en `G53 G0 Z0` antes de cada xiro indexado. A proba `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) fixa este comportamento.

Esta páxina aínda non ten ningunha lectura de simulador para un programa do lado dereito, nin ningunha para un axuste de PathPilot que tamén inverta A. Se activa un axuste así no control, A invértese dúas veces (unha no posprocesador e outra no control), así que use só un dos dous, e próbeo coa comprobación en MDI anterior e cun corte en baleiro.

## Receita: acabado dunha árbore nunha mesa A

1. Monte a máquina Doosan DNM ou microARC 4 e o seu posprocesador.
2. Importe a árbore co seu eixe ao longo de X e coloque o cero peza na liña central do eixe xiratorio.
3. Engada **Rotary Offset** para o desbaste: estableza o **Stepdown** radial e as posicións superior e inferior.
4. Engada **Rotary Parallel** coa ferramenta de bóla, Cusp height 0.05, e coa inclinación de avance e a inclinación lateral a cero.
5. Execute as dúas e lea os rexeitamentos, se os hai. Posprocese co posprocesador Doosan.

Para facer o desbaste coas mesmas pasadas que dan o acabado á peza, estableza un **Stepdown (radial)** na lapela Passes dun Rotary Parallel en lugar de Rotary Offset, cun **Stock to leave** para o acabado. Entón fai o corte das súas pasadas por niveis, desde o raio exterior da peza en bruto ata o material en exceso que se deixa, e omite os movementos que só farían un corte no baleiro. Remate cun segundo Rotary Parallel sen profundidade de pasada. Consulte [Profundidade de pasada en Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Escolla **Rotary Flow** no grupo **Multi-axis** da aplicación de escritorio, ou cree unha operación `rotary_flow` a través de MCP. Use unha ferramenta de punta esférica e seleccione cadeas guía no modelo. Dúas cadeas delimitan unha banda; con tres ou máis mecanízanse bandas sucesivas. Unha soa cadea helicoidal pode definir unha volta completa. A operación comproba o varrido da bóla contra a peza. Os seus controis de eixe, axustes e rexeitamentos están na [referencia de Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Para facer o desbaste dunha peza que non é redonda (un óvalo, unha peza con lóbulos, un álabe) a partir de barra, estableza un **Stepdown (radial)** na lapela Passes. A operación fai entón o corte do mesmo patrón por niveis, cada un mantido a unha profundidade de pasada por dentro do nivel superior, desde o raio exterior da peza en bruto ata o material en exceso que se deixa, e omite os movementos que só farían un corte no baleiro. Unha banda que non cobre toda a peza en bruto deixa unha parede ao seu carón, contra a que pode bater o mango nun nivel profundo: ao verificar, bloquéase entón o posprocesado. Despois remate cun segundo Rotary Flow sen profundidade de pasada, para o acabado. Consulte [Profundidade de pasada en Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Escolla **Rotary Guided** no grupo **Multi-axis** da aplicación de escritorio, a carón de Rotary Flow, ou cree unha operación `rotary_guided` a través de MCP. Use unha ferramenta de punta esférica e seleccione unha ou máis cadeas guía no modelo, como a aresta dunha rañura dunha barra torsionada. Cada pasada percorre a lonxitude da peza nun só sentido, curvada como as guías: as guías dirixen as pasadas e non delimitan a zona. As pasadas cobren a peza en todo o seu contorno; unha **Axial window** na lapela Passes limítaas ao longo do eixe.

Unha receita desenvolvida para unha barra cuxa torsión cambia de sentido:

1. Monte a barra no eixe A como para Rotary Parallel, cunha peza en bruto redonda que a envolva.
2. Engada **Rotary Guided** cunha ferramenta de bóla (por exemplo, unha bóla de 6 mm).
3. Na lapela Geometry, seleccione as cadeas de arestas dunha rañura: arestas que van ao longo da barra na dirección das pasadas, non os contornos pechados dos extremos (deses ocúpase Rotary Flow). Ctrl+clic engade cada treito da aresta da rañura, e as etiquetas mostran **Guide 1**. Seleccione unha segunda cadea para **Guide 2** onde a primeira non chegue ao longo do eixe; as guías que se solapan ao longo do eixe deben ter a mesma torsión, ou a operación rexéitaas indicando os seus nomes.
4. Estableza **Cusp height** (ou un **Stepover** indicado) e, para mecanizar parte da lonxitude, a **Axial window**.
5. Xere a traxectoria. As notas indican onde a torsión cambia de sentido; o eixe A inverte o xiro alí. Posprocese co posprocesador Tormach PathPilot: é o posprocesador ao que están fixados o programa de referencia deste tipo de operación e o caso do catálogo.

Para facer o desbaste da barra coas mesmas pasadas antes do acabado, estableza un valor de **Stepdown (radial)** na lapela Passes dunha primeira operación Rotary Guided, con **Stock to leave** para o acabado. A operación fai as pasadas de corte por niveis, cada un situado unha profundidade de pasada por dentro do nivel superior, desde o raio exterior da peza en bruto cara abaixo, e omite os movementos no baleiro. Necesita a peza en bruto do amarre e unha ferramenta de punta esférica con corte no centro. Despois faga o acabado cunha segunda Rotary Guided sen profundidade de pasada. Consulte [Profundidade de pasada en Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Un bucle de extremo ou outra guía que retrocede ao longo do eixe, dúas guías que non coinciden nunha mesma posición, unha ferramenta plana e unha inclinación de avance ou lateral indicada rexéitanse cunha mensaxe que os nomea. Os axustes e a lista completa están na [referencia de Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Sen implementar

- Envolver un debuxo 2D (texto para gravar ou un patrón) arredor dun cilindro. Engrave (gravado) e Trace fan o corte en planos; ningunha operación desenrola un debuxo sobre un eixe xiratorio.
- Avance en tempo inverso para configuracións xiratorias arbitrarias. Os modos continuos de Tormach e Haas abranguen unha mesa A arredor de X.
- Un axuste para un límite axial de Rotary Parallel. É unicamente a peza en bruto a que decide que cara do extremo queda.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
