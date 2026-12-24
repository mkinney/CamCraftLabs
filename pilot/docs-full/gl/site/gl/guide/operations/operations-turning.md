+++
title = "Operacións de torneadura"
description = "Unha sección por cada tipo de torneadura: para que serve, os seus axustes principais e valores predeterminados, a ferramenta que usa e os rexeitamentos que é máis probable que atope."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia dos tipos do grupo **Turning** da cinta de [operacións](@/guide/operations/_index.md): Facing, Profile Rough, Profile Finish, Groove Rough, Groove Finish, Part, Threading, Chamfer, Taper, Multi-Pass, Form e Bore. A cinta móstraos nun documento de torno ou de torno-fresadora (ferramentas motorizadas). Para as propias lapelas, consulte esa páxina; para saber o que significa en xeral un rexeitamento, consulte [Ler un rexeitamento](@/guide/reference/refusals.md).

> **Dous significados de "mill-turn".**
>
> - **Mill-turn (ferramentas motorizadas)**: un torno, ou un centro de torneadura multitarefa, que ademais pode fresar con ferramentas accionadas na súa torreta, normalmente cun eixe C e ás veces cun eixe Y. Este é o tipo de máquina que CamCraft chama **Mill-turn**: a máquina integrada `millturn.mch` (Multitasking 5-axis) e a lapela **Mill-turning** da cinta.
> - **Torneadura nunha fresadora**: unha fresadora usada como torno. A peza xira no fuso da fresadora, as ferramentas de torno están sobre a mesa e cada ferramenta ten o seu propio cero peza. O modo de amarre está dispoñible a través de MCP, a partir da investigación de #2580. Permite a torneadura e un tradeado no centro, pero rexeita o fresado e o tradeado de buratos transversais. O fluxo de traballo completo na interface e no posprocesado aínda non está dispoñible.
>
> Nesta guía, "mill-turn" sempre significa o tipo con ferramentas motorizadas.

As lonxitudes están en mm (polgadas nun documento en polgadas) e os avances en mm/min (in/min). Os valores predeterminados seguintes son os que ten ao comezo unha operación acabada de crear: avance 1200, avance de penetración 300, altura de seguridade 25 por riba da parte superior da peza en bruto, Top of Part Z na parte superior do modelo, a altura baixa (Bottom of Part Z ou Parting Plane Z) na parte inferior do modelo e tolerancia 0.05. O planeado é a excepción: comeza na parte superior da peza en bruto e planea cara abaixo ata a parte superior do modelo. Unha operación á que se lle cambia o tipo conserva os números que xa tiña.

O azul mostra o percorrido da operación; o laranxa descontinuo mostra a aproximación e a retirada; o gris mostra a peza. Estes esquemas non son traxectorias NC xeradas e non teñen escala.

## O que comparten todos os tipos de torneadura

**Puntos de inicio e de saída.** Un tipo de torneadura traballa a partir do modelo torneado arredor do seu eixe: o seu límite é a propia silueta do perfil torneado, lida entre as dúas alturas, e os axustes de Boundary non se aplican. Todos os tipos agás Roscado admiten un **Start point** e un **Exit point** na lapela Geometry, cada un deles un punto no plano (Z, X) do torno (MCP: `picks`, onde cada selección indica o seu `z`, e o raio lese respecto do eixe de torneadura). A primeira pasada comeza no punto de inicio e a última pasada sae no punto de saída. Se non se indica ningún punto, a traxectoria é a mesma que antes. O roscado conserva a súa propia regra de inicio. Un punto que non se pode usar rexéitase cunha mensaxe que o nomea, coa operación e o punto:

- Facing, Profile Rough, Profile Finish, Chamfer, Taper e Multi-Pass (os tipos con plaquiña de punta): o punto debe estar no baleiro, fóra do material, o avance rápido ata el e desde el non debe cruzar a barra, e o movemento en avance entre o punto e o corte debe manter a punta afastada da peza. Un punto imposible rexéitase cunha mensaxe que o nomea.
- Groove Rough e Groove Finish: a regra da lámina comproba a largura da lámina, non un só círculo. Rexéitanse todos estes casos: un punto dentro do raio da barra ou antes do extremo libre da barra por media largura da lámina, un movemento rápido que cruza a barra, un avance cuxa banda toca a peza máis o material en exceso (de modo que un lado da lámina atravesaría unha parede da rañura), un avance que non se move na dirección da lonxitude da lámina e un punto nunha traxectoria de lámina que ten un arco.
- Tronzado conserva o centro da largura do corte, os dous flancos da lámina e o anaco seleccionado; a comprobación final da largura do corte execútase en toda a traxectoria. Torneadura de forma conserva o perfil da coroa e o corte radial en cada val, e un cambio en Z desprázase en baleiro, fóra do material, no raio seleccionado. Mandriñado admite un raio na aproximación ou retirada radial entre a punta centrada e a parede e, no raio da punta centrada, unha Z ao longo do percorrido axial. Mandriñado comproba a punta, a cabeza e o mango contra a peza, a peza en bruto inicial e os cortes completados, e rexeita un percorrido en diagonal que non poida demostrar como válido. A comprobación da plaquiña completa inclúe os útiles de suxeición fixos e as gadoupas xiratorias, e o posprocesamento repítea coa colocación actual do útil de suxeición. Un punto escollido pode rexeitarse a carón dun chanzo local porque o contorno de seguridade dos tipos de exterior é conservador.

**A ferramenta.** Cada tipo comproba o seu tipo de ferramenta: Facing, Profile Rough, Profile Finish, Chamfer, Taper e Multi-Pass levan unha plaquiña de torneadura; Groove Rough, Groove Finish e Part, unha lámina de rañurado; Threading, unha plaquiña de roscado; Form, unha ferramenta de forma; Bore, unha barra de mandriñar. Unha ferramenta incorrecta rexéitase cunha mensaxe que a nomea ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). O raio da punta da plaquiña, a largura da lámina, a largura e o ángulo de forma da plaquiña de rosca, e a largura de banda e o raio da coroa da ferramenta de forma defínense na ferramenta, non na operación.

**O eixe do fuso.** O torno programa todos os diámetros arredor do eixe Z global mediante o cero peza. Unha peza cuxo eixe está inclinado respecto do Z global, ou desprazado da orixe, máis do que o posprocesador pode escribir rexéitase, antes da xeración e de novo no posprocesador: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**Velocidade de corte e avance por revolución.** Unha plaquiña de torneadura, unha lámina de rañurado, unha ferramenta de forma ou unha barra de mandriñar poden indicar datos de torneadura na páxina da ferramenta: **Surface speed** (m/min, ft/min nun documento en polgadas), **Feed per rev** (mm/rev) e o seu propio **Max rpm**. Se se indican, todos os tipos de torneadura agás Roscado saen do posprocesador con velocidade de corte constante (G96); se non, saen coas rpm da ferramenta (G97). Roscado funciona sempre a rpm constantes: unha pasada sincronizada necesítaas. A suxestión da lapela Feeds le o diámetro de volteo da peza en bruto; ao aplicala, define os avances en mm/min que saen do posprocesador como o avance por revolución da táboa.

**O límite de rpm.** Un amarre pode indicar as rpm máximas nominais do seu prato ou pinza (a fila de suxeición de pezas na páxina Setups). A velocidade de corte constante limítase ao menor destes valores: o límite da máquina, o da ferramenta e ese. Unha sección a rpm constantes que o supere rexéitase no posprocesador, nunca se recorta sen avisar: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**O portaferramentas.** O corpo dunha ferramenta montada no torno compróbase en cada movemento contra a peza en bruto tal como está nese instante; só a zona de corte pode tocar o material.

**Non no fuso da peza.** Un posprocesador de torno fai xirar a peza para os tipos de torneadura e para un Tradeado no eixe do fuso. Un tipo de fresado enviado a un posprocesador de torno rexéitase ("a <kind> operation would be posted on the work spindle
- ..."), a menos que a súa traxectoria indique un ángulo C: iso é traballo con ferramenta motorizada, coa ferramenta xirando e a peza suxeita en C.

## Facing (planeado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Vista lateral de pasadas radiais que planean o extremo dunha barra en rotación.](../../../operation-paths.svg#Facing)

**Para:** planear o extremo da barra perpendicular ao eixe, avanzando en profundidade desde a parte superior da peza ata o plano de planeado. Escóllao para limpar o extremo antes de perfilar; un tipo de perfil tornea ao longo da barra, non a través do seu extremo.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z do plano de planeado | 25 sobre a parte superior da peza en bruto / parte superior da peza en bruto / parte superior do modelo |
| Alturas | Profundidade de pasada (penetración axial por chanzo) | 0.5 |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

A profundidade de pasada debe quedar por debaixo do dobre do raio da punta da plaquiña, ou quedaría a crista entre os chanzos.

**Rexeitamentos habituais:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"; "nothing to face - the facing plane stands at or above the top of both the part and its stock"; "the facing ladder would run ... stations - the stepdown is far too fine ...".

## Profile Rough (desbaste de perfil)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Vista lateral de sucesivas pasadas de desbaste por fóra dun perfil torneado.](../../../operation-paths.svg#ProfileRough)

**Para:** desbastar o perfil exterior baixando por unha escaleira de chanzos radiais, deixando unha capa fina para unha pasada de acabado. Escóllao antes de Profile Finish; escolla Multi-Pass para o desbaste e o acabado nunha soa operación.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Alturas | Profundidade de pasada (capa radial por chanzo) | 0.5 |
| Alturas | Material a deixar | 0.25 |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

A ferramenta penetra por un extremo da xanela e sae deslizándose polo outro.

Profile Rough acepta unha peza de revolución cun cono e ombreiros en escuadra. Unha xeración que rexeitaba un modelo así porque as súas normais non compartían ningún eixe de rotación agora volve axustar o punto común das normais das facetas dentro da tolerancia de distancia habitual, e usa o novo axuste só cando todos os contactos orixinais se manteñen dentro desa tolerancia. As comprobacións de apoio e de rexeitamento conservan os seus límites, e unha peza cun vulto grande fóra do eixe segue a rexeitarse cunha mensaxe que a nomea.

**Rexeitamentos habituais:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."; "nothing to turn - the height window holds no length of the bar"; "the roughing ladder holds no rung"; "the roughing ladder would run ... radial rungs - the stepdown is far too ...".

## Profile Finish (acabado de perfil)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Vista lateral dunha pasada de acabado ao longo dun perfil torneado.](../../../operation-paths.svg#ProfileFinish)

**Para:** unha soa pasada da punta da plaquiña ao longo do perfil acabado. Escóllao despois de Profile Rough (ou despois dunha peza en bruto que xa estea próxima á forma final).

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

Non hai profundidade de pasada: o patrón é unha soa pasada.

**Rexeitamentos habituais:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"; "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## Groove Rough (desbaste de rañura)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Vista lateral de sucesivas penetracións da lámina a través dunha rañura.](../../../operation-paths.svg#GrooveRough)

**Para:** abrir unha rañura cunha lámina de rañurado, penetración a penetración, deixando unha capa fina nas paredes e no fondo. Escóllao en lugar de Profile Rough cando o perfil ten un rebaixe (unha rañura á que unha plaquiña de punta non pode chegar); faga o acabado con Groove Finish.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Alturas | Profundidade de pasada | 0.5 |
| Alturas | Material a deixar | 0.25 |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance de penetración | 300 |

A largura da lámina é a largura do corte: a rañura córtase por centros ao longo da xanela.

**Rexeitamentos habituais:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"; "a blade of width ... cuts no band ..."; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"; "grooving needs a positive stepdown"; "the center sweep would run more than ... passes - the blade is far too narrow for the window ...".

## Groove Finish (acabado de rañura)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Vista lateral de penetracións da lámina ata o fondo acabado da rañura.](../../../operation-paths.svg#GrooveFinish)

**Para:** unha penetración por centro ata o fondo da rañura, sen deixar material. Escóllao despois de Groove Rough.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance de penetración | 300 |

**Rexeitamentos habituais:** os rexeitamentos de xanela e de lámina de Groove Rough, e "nothing to groove - the height window holds no length of the bar".

## Part (tronzado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Vista lateral dunha traxectoria de tronzado radial cara ao eixe do fuso.](../../../operation-paths.svg#Part)

**Para:** separar da barra a peza acabada cunha lámina de rañurado, no plano de tronzado. A escaleira baixa a través de toda a altura da barra e o último chanzo leva a punta ata o eixe. Escóllao en último lugar.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z do plano de tronzado | 25 sobre a parte superior da peza en bruto / parte inferior do modelo |
| Alturas | Profundidade de pasada (penetración radial por chanzo) | 0.5 |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | A peza é | Anaco cortado |
| Pasadas | Material traseiro | 0 |
| Avances | Avance de penetración | 300 |
| Alimentador de barra | Cargar a barra antes do corte / Avance da barra | desactivado / Tope do alimentador |
| Alimentador de barra | Descargar a peza despois do corte / Transferir ao subfuso | desactivado / desactivado |
| Alimentador de barra | Marxe de palpado | Desactivado |

**The part is** selecciona cal das pezas é a peza acabada. **Cut-off piece** conserva a peza cortada do extremo libre. **Chuck piece** conserva a peza no prato e corta un anaco curto do extremo libre. Toda a largura do corte queda no lado do refugo do plano de tronzado.

**Back stock** afasta toda a largura do corte do plano de tronzado. A peza conserva esta cantidade de material na súa cara frontal para unha pasada de planeado posterior. Con cero, o flanco da coitela queda sobre o plano.

A lapela do alimentador de barra non dá forma a ningunha traxectoria da ferramenta: indica o que o programa posprocesado sinaliza arredor do corte. **Transfer to sub-spindle** rexéitase no control de acceso do programa nunha máquina que non declara un segundo fuso. Un **Probe budget** inclúe no posprocesado unha medición da peza acabada, e retén o posprocesado cando queda material por riba do modelo máis alá dese valor.

**Rexeitamentos habituais:** "nothing to part - the parting plane stands off the end of the bar" (non hai peza que tronzar: o plano de tronzado está fóra do extremo da barra); "nothing to part - the parting plane stands in the air past the bar's top" (non hai peza que tronzar: o plano de tronzado está no baleiro, máis alá da parte superior da barra); "parting needs a positive stepdown" (o tronzado precisa unha profundidade de pasada positiva).

## Threading (roscado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vista de pasadas de roscado helicoidais sincronizadas sobre unha barra en rotación.](../../../operation-paths.svg#Threading)

**Para:** o roscado con ferramenta dunha soa punta dunha rosca modelada (unha sección en V de revolución) cunha plaquiña de roscar, en pasadas de profundidade crecente. Todas as pasadas avanzan cara ao prato.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | Paso | 2 |
| Pasadas | Profundidade | 1.08 |
| Pasadas | Penetración por pasada | 0.4 |
| Pasadas | Sentido da rosca | Á dereita |
| Avances | Avance / Avance de penetración | 1200 / 300 |

O ángulo da V vén da ferramenta (o seu ángulo de forma), non da operación. A rosca á dereita posprocésase con M03; a rosca á esquerda, con M04, coa plaquiña montada para a rotación inversa. O roscado posprocesa unhas rpm constantes (G97).

**Repeat each depth**, desactivada por defecto en Passes, repite cada pasada de desbaste coa mesma profundidade, o mesmo flanco e a mesma fase da hélice. Non repite as pasadas de acabado nin as pasadas de repaso no fondo. A saída G32/G33 inclúe esas pasadas repetidas; os ciclos G76 de Fanuc e Tormach PathPilot rexeitan a opción porque os seus ciclos fan o corte de cada profundidade de desbaste unha soa vez.

Coa opción de posprocesado **G76** de Fanuc, a sobremedida de acabado e o número de pasadas de repaso describen as pasadas verificadas. A rosca métrica predeterminada agora escribe `R0.4`, en vez de `R0`, para evitar unha pasada adicional a toda a profundidade. G32 segue a ser a saída predeterminada. G76 rexeita a penetración alternada, unha rosca dunha soa pasada ou un ángulo de flanco duplicado distinto de 0, 29, 30, 55, 60 ou 80 graos. Tamén rexeita unha secuencia de palabras redondeadas que non poida coincidir co número de pasadas verificado. Estas son comprobacións de software; o comportamento do G76 de Fanuc co flanco aínda precisa unha proba no control. Lea o programa e confirme o ciclo do control antes de mecanizar.

O núcleo de cálculo de roscas rexeita un paso, unha profundidade ou unha penetración por pasada que non sexan finitos e positivos, e un avance ou un avance de penetración que non sexan finitos, e indica na mensaxe o nome do valor rexeitado. Non escribe movementos para eles.

**Rexeitamentos habituais:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (non hai nada que roscar: non hai ningún val na xanela por debaixo da superficie da barra; o roscado fai o corte dunha rosca MODELADA); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (a plaquiña é demasiado ancha para o paso: a V é máis ancha que a rañura cuxo corte se pediu); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (unha rosca desa profundidade nunha barra dese raio de crista pasa máis alá do eixe); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (a rosca ten unha profundidade dentro da súa propia tolerancia e o val non se distingue da crista: aumente a profundidade da rosca ou reduza a tolerancia); "the bar's axis stands ... degrees off the spindle ..." (o eixe da barra está desviado respecto do fuso); "the thread would run more than ... turns ..." (a rosca tería demasiadas voltas); "threading needs a positive pitch" (o roscado precisa un paso positivo) (ou profundidade, ou penetración por pasada).

## Chamfer (chafrán)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Vista lateral dunha pasada de torneadura ao longo dun chafrán modelado.](../../../operation-paths.svg#Chamfering)

**Para:** percorrer cunha plaquiña de torneadura un chafrán que o modelo xa ten, cun ángulo indicado. Escólleo en lugar de Profile Finish (acabado de perfil) para facer por separado o corte dun só cono modelado, dentro dunha xanela estreita.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | Ángulo respecto do cilindro | 45° |
| Avances | Avance / Avance de penetración | 1200 / 300 |

**Rexeitamentos habituais:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (o modelo non é un chafrán co ángulo indicado nesta xanela: a súa superficie está desviada do cono definido nesa posición; modele a cara ou estreite a xanela ata ela); "a chamfer of ... degrees is a face - facing is its own kind" (un chafrán con ese ángulo é unha cara plana: o planeado é un tipo de operación propio); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (un chafrán con ese ángulo é un cilindro: este tipo de operación só admite un cono).

## Taper (conicidade)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Vista lateral dunha pasada de torneadura ao longo dunha conicidade modelada.](../../../operation-paths.svg#TaperTurning)

**Para:** percorrer cunha plaquiña de torneadura unha conicidade modelada entre dous diámetros indicados.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | Diámetro inferior / Diámetro superior | 20 / 16 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

Os diámetros son un compromiso que o modelo debe cumprir dentro da tolerancia.

**Rexeitamentos habituais:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (o modelo non é o cono definido: a súa superficie está desviada da liña da conicidade nesa posición; faga o desbaste da barra preto dela ou modele o perfil do cono no modelo); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (ese diámetro non é unha medida válida: os extremos da conicidade están no eixe ou ...); "a taper that stands on the axis at both ends is a line, not a part ..." (unha conicidade cos dous extremos no eixe é unha liña, non unha peza).

## Multi-Pass (multipasada)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Vista lateral de pasadas de desbaste e acabado ao longo dun perfil torneado.](../../../operation-paths.svg#MultiPassTurning)

**Para:** o desbaste e o acabado do perfil exterior nunha soa operación: a serie de pasadas de Profile Rough e despois pasadas de acabado que reparten entre si o material deixado. Escólleo en lugar da parella Profile Rough máis Profile Finish cando unha soa ferramenta fai as dúas cousas.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | Profundidade de pasada | 0.5 |
| Pasadas | Material a deixar | 0.25 |
| Pasadas | Pasadas de acabado | 3 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

**Rexeitamentos habituais:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (a torneadura multipasada sen ningunha pasada de acabado deixa o material sen retirar: o acabado é o que define o perfil); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (tantas pasadas de acabado son unha secuencia de puído, non un programa de torneadura: este tipo de operación limita as series de pasadas); os rexeitamentos de profundidade de pasada e de material en exceso de Profile Rough (desbaste de perfil).

## Form (forma)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Vista lateral dunha ferramenta de forma que penetra nunha rañura curva.](../../../operation-paths.svg#FormTurning)

**Para:** penetrar unha forma modelada (unha rañura de revolución con fondo curvo) cunha ferramenta de forma cuxa coroa rectificada coincide con ela. Escólleo en lugar de Groove Rough (desbaste de rañura) cando o fondo é un arco que a ferramenta de forma leva.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

Non hai ningunha profundidade que axustar: indícaa o modelo, e a coroa vén da ferramenta.

**Rexeitamentos habituais:** "nothing to form - no surface stands ... down from the bar in this window ..." (non hai nada que conformar: nesta xanela non hai ningunha superficie por debaixo da barra); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (unha coroa con ese raio non é un arco: un fondo plano corresponde a unha coitela ancha); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (a banda é máis ancha do que alcanza a súa propia coroa: rectifique máis estreito ou cunha coroa menos profunda); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (a xanela contén máis superficies de forma das que este núcleo de cálculo pode programar nunha soa operación; cómpre dividir a xanela); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (a coroa que encaixa no val nesa posición está no eixe ou atravésao: iso é un furado, e os furados son traballo de mandrinado).

## Bore (mandrinado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Vista lateral dunha barra para mandrinar que segue a parede dun furado existente.](../../../operation-paths.svg#BoringTurning)

**Para:** a torneadura da parede interior dun furado que a peza xa ten, cunha barra para mandrinar que percorre a parede coa súa punta. Escólleo para un diámetro interior que o modelo ten; se o modelo é sólido no eixe, a operación rexéitao, porque o mandrinado non fai tradeado.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior da peza / Z inferior da peza | 25 sobre a parte superior da peza en bruto / parte superior do modelo / parte inferior do modelo |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

A medida que mantén o furado mandrinado vén do raio da punta da barra, definido na ferramenta.

**Rexeitamentos habituais:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (non hai nada que mandrinar: na xanela non hai ningún oco de furado aberto; nesa posición o eixe é metal sólido, e o tradeado non é cometido desta operación); "the window's bottom stands within the nose's reach of the hole's floor ..." (a parte inferior da xanela está ao alcance da punta respecto do fondo do furado); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (a parte superior da xanela está ao alcance da punta respecto dun teito: baixe o Z superior ata que non supere o valor indicado); "nothing to bore - the window holds no wall off the axis" (non hai nada que mandrinar: a xanela non contén ningunha parede separada do eixe).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
