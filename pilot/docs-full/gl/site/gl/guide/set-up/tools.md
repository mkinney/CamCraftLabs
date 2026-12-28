+++
title = "Ferramentas e bibliotecas de ferramentas"
description = "Crear ferramentas, definir portaferramentas e números de ferramenta e intercambiar bibliotecas de ferramentas de CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

<a id="create-and-edit-a-tool"></a>

## Crear e editar unha ferramenta

Abra {{ <icon name="tools" /> }} **Tools** á esquerda da cinta. Escolla **New...**, despois **New tool…**, dea á ferramenta un nome único e seleccione o seu tipo. Introduza os valores da parte cortante, dos labios, do mango, do portaferramentas, da velocidade e do avance. Escolla **Add tool** para gardala.

**Tools** abre a xanela independente **Tool library**, non un panel ancorado. Pode mantela aberta ao lado da área de visualización mentres Properties mostra outro elemento. A antiga lapela ancorada Tool library xa non existe. **View > Tool library…** tamén abre a xanela. En **Cutting tools**, escolla **Document** para as ferramentas do traballo ou **Catalog** para as ferramentas integradas. Os filtros de tipo e nome de ferramenta aplícanse ás dúas orixes. **My library** mostra os seus propios compoñentes de ferramenta (consulte [Compoñentes e conxuntos de ferramenta](#tool-components-and-stacks)).

A xanela ten unha cabeceira e un pé en cada páxina. A cabeceira contén o camiño de volta, o nome da páxina e as lapelas **Cutting tools** e **Holders**. O pé mostra unha indicación e os botóns da páxina: **Close** nunha lista, ou **Duplicate**, **More**, **Revert** e **Apply** nunha ferramenta aberta. Unha ferramenta nova ten aí **Cancel** e **Add tool**.

**Duplicate** está desactivado mentres o editor contén un borrador que non se aplicou: os campos da ferramenta, unha escolla de portaferramentas ou un contorno de portaferramentas Custom, un corpo importado ou recolocado, ou un conxunto de compoñentes que difire do gardado. O texto que aparece ao pasar o punteiro nomea cada borrador con cambios sen aplicar. **Apply** aplícaos todos. Un clic no botón desactivado non fai nada e conserva o borrador. Despois de aplicar o borrador, Duplicate funciona de novo. **Export…** e **Save to My tools** en **More** agardan pola mesma razón: escriben a ferramenta gardada, non os valores que escribiu.

A lista de ferramentas ten unha fila de cabeceira cunha caixa de busca, **Search tools**. A busca le o nome, o tipo, o diámetro, o portaferramentas, o número de ferramenta, o número de peza e o fabricante. A cabeceira mostra "N of M tools". A barra da esquerda mostra cada categoría de ferramentas. A lista ten unha columna **Recipes** e unha columna **in document**.

Prema na cabeceira dunha columna para ordenar a lista: o primeiro clic ordena de A a Z, o seguinte de Z a A e o terceiro volve á orde en que estaba listada. As cabeceiras desde **T** ata **Recipes** ordenan; as columnas do debuxo e das marcas non. A ordenación só cambia a vista: non cambia ningunha ferramenta nin engade nada a Undo.

Na lista Document, a columna **Holder** indica que portaferramentas ten unha ferramenta:

| Portaferramentas | A ferramenta ten | Lonxitude de referencia |
|---|---|---|
| Un nome, por exemplo "BT40 ER32 x 115" | un portaferramentas da biblioteca | a lonxitude de referencia máis o saínte da ferramenta |
| **Drawn** | un perfil de portaferramentas debuxado | **Unknown** |
| **Body** e un nome de ficheiro | un corpo importado | **Unknown**, ou un guión no caso dun corpo de torno |
| **Assembly** | un conxunto de compoñentes | un guión: abra a ferramenta para ver o seu conxunto de compoñentes |
| **No holder** | ningún portaferramentas | un guión |

Un perfil debuxado e un corpo importado non declaran ningunha lonxitude de referencia, e CamCraft non a deduce do contorno. Sitúe o punteiro sobre a cela Holder para ver que usan as comprobacións de colisión. Para unha ferramenta de fresado con **No holder**, usan o cilindro de portaferramentas obtido das cotas da ferramenta, e o texto indica o seu tamaño.

Para cambiar unha ferramenta do documento nesta xanela, selecciónea na lista Document e escolla **Edit...**. A ferramenta ocupa toda a xanela, co seu debuxo a carón dos campos; **‹ List** volve á lista. Os campos están nas seccións **Tool**, **Geometry**, **Holder**, **Cutting data** e **Details** (o grupo de material e os datos de catálogo). Cambie os campos e escolla **Apply**: os números, o portaferramentas e o nome son un só paso de desfacer. Se se rexeita un deles, non se garda nada e consérvase cada valor escrito. Cando sae da ferramenta con **‹ List**, outra páxina ou **Close**, os cambios tamén se aplican. **Revert** descártaos. A xanela conserva o seu propio borrador; escribir nel non sobrescribe un borrador separado de Properties. Seleccionar unha ferramenta na xanela non cambia o obxectivo de Properties.

Unha ferramenta aberta mostra o nome, o número de ferramenta, os labios, o ángulo de hélice, o material da ferramenta e o corte no centro. Tamén mostra o saínte da ferramenta e a lonxitude de referencia que se obtén del. Unha comprobación do rango de suxeición avisa cando o mango queda fóra do rango de suxeición do portaferramentas. O saínte segue a lonxitude da ferramenta fóra do portaferramentas (labios e mango xuntos) ata que escribe a súa propia medida. Nunca pode ser máis longo que esa lonxitude: a páxina indícao cando unha ferramenta máis curta o reduce. A vista predeterminada é un debuxo lateral da ferramenta a escala.

Cando engade unha ferramenta nunha máquina con posicións reservadas, a xanela mostra o mesmo número de ferramenta seguinte que dá **Add tool**. Unha máquina que ten en uso todas as posicións de palpador recibe un rexeitamento que indica que facer. Se a velocidade da ferramenta está fóra do rango do fuso da máquina montada, a xanela e a ferramenta MCP `add_tool` avisan de inmediato. A comprobación da máquina nomea a solución: edite a velocidade da ferramenta ou aplique os parámetros de corte.

Tamén pode seleccionar unha ferramenta do documento no navegador para editar os seus axustes en Properties. **Edit tool shape** abre a xanela de forma existente; se Properties mostra outra ferramenta, primeiro pasa a esta ferramenta para editar a forma. As edicións e as importacións entran no historial de desfacer. Un cambio de xeometría pode deixar desactualizadas as operacións que usan a ferramenta. Xere de novo esas operacións antes de posprocesar.

A orixe **Catalog** da xanela Tool library ofrece ferramentas incorporadas. Escolla **Add** a carón dunha entrada dispoñible para copiala no documento. Despois, a copia pódese editar. A sección **Details** do editor garda o grupo de material, a referencia de peza, o fornecedor, o revestimento e as notas; o ángulo de hélice está na sección **Geometry**. Acompañan a ferramenta nun proxecto e nunha biblioteca. A importación fai corresponder as ferramentas polo nome, non pola referencia de peza.

Un macho de roscar garda o seu sentido de rosca. O editor do macho ten unha caixa de verificación **Left-hand tap**. A indicación da fila di que un posprocesador que non declare `leftHandTapping` rexeita este macho ao posprocesar. As ferramentas máis antigas son á dereita. O posprocesador de Haas escribe un roscado ríxido á esquerda como G74 con M04. Ningún dos demais posprocesadores incorporados escribe un ciclo de roscado á esquerda, así que CamCraft rexeita neles un macho á esquerda ao posprocesar, antes de que se escriba ningún ficheiro NC. A mensaxe nomea a operación: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. A saída á dereita non cambia. O sentido acompaña a ferramenta nos proxectos, nas bibliotecas de ferramentas e ao desfacer.

Unha fresa tamén garda o seu sentido de corte. Cada tipo de ferramenta que fai xirar un fuso ten unha fila **Left-hand cutter (M4)**. Unha fresa de corte á esquerda posprocésase con `M4`. Un posprocesador que non pode inverter o fuso rexeita unha fresa de corte á esquerda, indicando o seu nome, tanto na creación como ao posprocesar. Un cambio do sentido de corte deixa desactualizadas as operacións que usan a ferramenta. Un proxecto cunha fresa de corte á esquerda necesita a versión 83 ou posterior do ficheiro de proxecto.

Escolla **Edit tool shape** para abrir `Tool shape: <name>`. Primeiro aparece a biblioteca de portaferramentas, seguida das lapelas **Body** e **Profile**. As importacións de corpos e os perfís debuxados edítanse alí; Properties conserva os axustes da ferramenta. **Close** pecha a xanela de forma e conserva a ferramenta.

A vista previa lateral debuxa as bandas do portaferramentas que usa a comprobación de colisión. Para un portaferramentas predeterminado da máquina que non teña cambiado, inclúe o mínimo conservador do cilindro de parámetros que usan as comprobacións. A vista 3D do corpo aparece mentres un botón Pick está activado para escoller unha punta ou un eixe.

A vista previa 3D da xanela Tool library debuxa rañuras helicoidais en cada ferramenta cunha parte cortante: as fresas cilíndricas, esféricas e tóricas, a fresa cónica (de chafrán), as fresas para chaveteiros, para rañuras en T, de cola de milano e tipo lollipop, a fresa de forma, as fresas de roscar, a broca helicoidal e o macho de roscar. O número de labios e o ángulo de hélice proveñen da ferramenta. As ferramentas de torno, o palpador, o eléctrodo e as ferramentas de feixe e de fío conservan un modelo de revolución liso. As rañuras son só unha imaxe: as comprobacións de colisión, de cortes non desexados e de verificar, a simulación e as traxectorias conservan a envolvente de revolución completa da ferramenta. Un tema colorea o portaferramentas, o mango e as rañuras coas claves `tool_model_holder`, `tool_model_shank` e `tool_model_flute`.

Unha **Waterjet nozzle** é un tipo de ferramenta para máquinas de corte por auga (consulte [Tipos de máquinas](@/guide/check-and-post/machines.md)).

**As fresas para rañuras en T, para chaveteiros e de cola de milano** cortan unha zona inaccesible desde arriba (undercut), cunha operación [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut). O diámetro é o da cabeza, a lonxitude de corte é a altura da cabeza, e o diámetro e a lonxitude do mango son os do colo rebaixado. Unha fresa de cola de milano ten tamén un **Flank angle**, o ángulo entre a súa cara inferior e o seu flanco, e un **Corner radius**, o raio da esquina da punta. A cabeza ten a súa maior anchura no ecuador desa esquina, un raio de esquina por riba da punta; un raio de esquina de 0 é unha esquina viva. A xeometría do undercut, as comprobacións de cortes non desexados e a simulación da peza en bruto len o raio de esquina, e o editor de ferramentas móstrao.

Unha **Lollipop cutter** ten unha cabeza esférica sobre un colo máis estreito. O diámetro é o da esfera. A lonxitude de corte indica onde o colo sae da esfera, non a altura da esfera: a esfera continúa ata un diámetro por riba da punta. Unha esfera de 10 mm cun colo de 4 mm admite unha lonxitude de corte desde 5 mm ata uns 9.583 mm; unha lonxitude de corte de 10 mm rexéitase. O diámetro e a lonxitude do mango son os do colo, e a fresa indicada debe conter a esfera enteira. As comprobacións de cortes non desexados e a simulación da peza en bruto avalían a esfera enteira.

**Centre cutting** indica se a fresa pode penetrar no material. Axústeo segundo a especificación da ferramenta real. As ferramentas de torneadura tamén teñen axustes de orientación ou de esquina de referencia. Estes describen o punto que se toca na máquina para tomar a referencia; consulte [Torneadura](@/guide/operations/operations-turning.md).

### Ferramentas de torno do catálogo

As cinco ferramentas de torno do catálogo incorporado (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` e `TD-1732-60`) indican metal duro como material da ferramenta, así que as suxestións de parámetros de corte funcionan con elas. `TN-1600-0R8` comeza a 2500 rpm, que está dentro do límite do fuso do Tormach 15L Slant-PRO, así que unha primeira operación Facing nesa máquina posprocésase.

## Parámetros de corte para madeira e plásticos

Na lapela **Feeds** dunha operación, abra **Cutting data** e seleccione **Workpiece material**. Entre as opcións están **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** e **HDPE**. A lista tamén ten o metal **Copper (C11000)**, coas súas propias filas de parámetros de corte. Indique tamén **Tool material** e **Flutes** da ferramenta. A suxestión mostra a velocidade de corte, o avance por dente, as rpm do fuso e o avance. **Apply suggestion** escribe o fuso e o avance como un único cambio que se pode desfacer; antes, aplique ou reverta calquera outra edición na páxina da operación.

Por exemplo, para un caixeado en contrachapado cunha fresa cilíndrica de metal duro, seleccione Plywood, Carbide e o número real de labios da fresa. Lea as rpm e o avance suxeridos e as notas sobre os límites da máquina antes de aplicar. As táboas de materiais para router usan o diámetro da fresa para escoller o avance por dente. Un límite do fuso cambia as rpm suxeridas e recalcula o avance a esas rpm para manter o avance por dente; a lectura indícao cando o fai. Estas son suxestións de partida: compróbeas coas especificacións da fresa e da máquina.

Se falta o material, o material da ferramenta ou o número de labios, obtense **No suggestion** co motivo. Proporcione o dato nomeado; CamCraft non o adiviña. O grupo **Cutting data** do editor de ferramentas tamén ten **Add material row** para gardar as súas propias rpm e o seu propio avance para cada material. **Apply** garda esas filas. Un material repetido, ou unhas rpm ou un avance non positivos, rexéitanse cun aviso que nomea a ferramenta. As filas e a escolla de material acompañan o proxecto.

## Receitas

Na xanela Tool library, a sección **Cutting data** dunha ferramenta aberta contén unha receita para cada material de traballo. Unha receita é a velocidade de xiro do fuso e o avance da ferramenta para ese material. A sección explícao na parte superior. A fila do material da peza en bruto ten unha estrela. Cada fila mostra tamén a velocidade de corte e o avance por dente que resultan da súa velocidade de xiro e do seu avance.

- **Add material…** engade unha fila para un material para o que a ferramenta non ten ningunha fila.
- **Suggest feeds and speeds** enche unha fila a partir das táboas de parámetros de corte.
- **Copy recipes from tool…** copia as filas doutra ferramenta.

Escolla **Apply** para conservar as filas. Comprobe cada valor suxerido coas especificacións da fresa e da máquina.

<a id="holders-and-profiles"></a>

## Portaferramentas e perfís

Unha ferramenta de fresado sen un corpo personalizado usa o cilindro do portaferramentas definido polo seu diámetro e lonxitude. A lapela **Profile** do editor ofrece **Draw holder** e **Draw cutter**. Un perfil de portaferramentas personalizado é unha táboa de posicións axiais, raios e raios de arco opcionais. Escolla **Apply profile** para gardalo. **Draw cutter** edita o contorno da fresa, do colo e do mango; escolla **Apply cutter** para gardar ese contorno.

A **Holder library**, debaixo do perfil do portaferramentas, ofrece portaferramentas incorporados BT30, BT40, CAT40, Tormach TTS e de mango recto. Seleccione **Library holder**, axuste a lonxitude de referencia e o saínte, e escolla **Apply holder**. A lonxitude de referencia vai desde a liña de referencia do fuso ata o extremo dianteiro do portaferramentas. O saínte vai desde a punta da ferramenta ata o extremo dianteiro do portaferramentas. O selector comproba que o mango da ferramenta encaixe na suxeición seleccionada. A ferramenta garda o portaferramentas aplicado polo seu nome na biblioteca, e Properties mostra o diámetro e a lonxitude do portaferramentas desa entrada. A táboa de perfil mostra o seu contorno. Se edita un punto e escolle **Apply profile**, o portaferramentas convértese nun perfil personalizado.

O portaferramentas da biblioteca é unha referencia: o nome da súa entrada, a lonxitude de referencia e o saínte acompañan a ferramenta. Polo tanto, unha entrada corrixida da biblioteca chega ás ferramentas que a nomean. Unha entrada descoñecida ou un axuste non válido entre a ferramenta e o portaferramentas rexéitanse cun aviso que os nomea; CamCraft non substitúe o portaferramentas por outro. Aplicar un contorno sen cambios conserva a referencia. Ao editar un punto, pasa a ser personalizado.

**Cambio de ficheiro incompatible:** as referencias a portaferramentas requiren a versión 70 ou posterior do formato de proxecto, e a versión 4 ou posterior de `.camtools`. As compilacións máis antigas que só admiten a versión 69 de proxecto ou a versión 3 da biblioteca de ferramentas rexeitan estes ficheiros máis novos. Unha copia debuxada antiga cárgase como un perfil personalizado co mesmo contorno. Un cilindro de portaferramentas antigo conserva as súas propias dimensións; ningún dos dous se converte en silencio nunha referencia á biblioteca.

A biblioteca de portaferramentas ten agora máis conos e portaferramentas:

- Portaferramentas HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 e ISO30 para router, cada un con portapinzas ER e portaferramentas Weldon de fixación lateral. Cada cono HSK é tamén unha montaxe de fuso que un ficheiro de máquina pode nomear.
- Portaferramentas BT50 e CAT50 con extremos ER e Weldon.
- Portaferramentas SK50 (ER16 a ER50, Weldon) e portapinzas ER50 nos conos BT40, CAT40, SK40, BT50, CAT50 e SK50.
- Mandrís de contracción térmica DIN 69882-8 en cada cono agás TTS, HSK-A125 e HSK-E25. O selector agrúpaos como unha soa entrada "<taper> Shrink", por exemplo "HSK-A100 Shrink".
- Mandrís de expansión hidráulica en HSK-A63, para furados de 6 a 32 mm. O selector mostra unha soa fila, "HSK-A63 Hydraulic". O corpo debúxase como un único cilindro recto máis ancho que o mandril real, de modo que a comprobación erra polo lado seguro.
- Pinzas ER integradas de ER11 a ER40. Un portapinzas ER integrado, unha pinza e unha ferramenta sólida integrada forman unha pila de ferramenta.

A lapela **Holders** da xanela da biblioteca de ferramentas abre a páxina **Holders**. A súa caixa de busca, **Search taper, clamp, size or name**, le o cono, o amarre, un tamaño e o nome. Os portaferramentas da biblioteca están nunha sección pregable para cada cono; os seus propios portaferramentas están nunha lista á parte. Prema nun portaferramentas, ou prema Enter ou Space na fila que ten o foco, para ver os seus datos e as ferramentas que o usan. Un portaferramentas integrado non se pode editar. Escolla **Copy as user holder** para crear un portaferramentas que si poida editar. Un portaferramentas de usuario ábrese nun formulario: cono, amarre, intervalo de amarre, lonxitude desde a liña de calibre e diámetros. Un debuxo mostra a punta do fuso e o intervalo de mangos. **Apply** actualiza cada ferramenta que usa o portaferramentas nun único paso de desfacer. CamCraft rexeita unha edición que rompa o axuste dunha ferramenta, e indica o nome da ferramenta.

No formulario, **Body diameter** é a parte de aceiro máis ancha do corpo por debaixo da pestana. Só un portaferramentas de contracción térmica o edita: un corpo ER ou Weldon é tan ancho como a súa punta, polo que nese caso debe editar **Nose diameter**. **Largest diameter** é de só lectura e mostra o valor do debuxo: a pestana ou o corpo, o que sexa máis ancho. Un portaferramentas de contracción térmica cuxo corpo queda cuberto pola pestana non se pode volver ler cun corpo menor que o seu aceiro: o formulario e a ferramenta MCP `edit_user_holder` rexéitano cunha mensaxe que o nomea, ou o portaferramentas ábrese no editor de compoñentes.

**Export…** escribe os portaferramentas de usuario do documento nun ficheiro de portaferramentas (`.camcomponents`). **Import…** le un ficheiro deste tipo e engade os seus portaferramentas como portaferramentas de usuario do documento, nun único paso de desfacer. As ferramentas MCP `export_holders` e `import_holders` fan o mesmo.

O formulario dun portaferramentas de usuario tamén permite editar o contorno punto por punto. **Edit outline…** abre a grella **Outline points**: unha fila para cada punto, co seu **Height** e **Radius** en mm, e unha papeleira para eliminalo. **Add point** engade unha fila, e **Cancel outline** descarta a edición. Cada cela admite unha lonxitude de 0 a 1000 mm; un valor que non sexa unha lonxitude, ou que estea fóra dese intervalo, rexéitase indicando o nome da cela (por exemplo "Point 3 radius must be from 0 to 1000 mm") e non cambia nada. Os dous puntos sobre o eixe, e calquera punto cuxa eliminación deixaría menos de tres, non teñen papeleira. **Apply outline** tamén toma un valor que aínda estea a escribir; é un único paso de desfacer e actualiza cada ferramenta que usa o portaferramentas. **Import model (STEP)…** toma o contorno dun ficheiro `.step` ou `.stp`. Nun portaferramentas que amarra (unha pinza ER, un furado Weldon ou un furado de contracción térmica), o contorno debe cubrir o portaferramentas desde a cara da punta ata a liña de calibre, e en todo ese tramo o seu raio debe ser maior que o raio do mango máis grande que amarra o portaferramentas. Un contorno ou un corpo STEP que quede dentro do furado que amarra rexéitase cunha mensaxe que o nomea, coa altura e o raio, e non se aplica nada. Os dous botóns están desactivados mentres os campos teñan cambios sen aplicar.

Comprobe as cotas fronte á ensamblaxe real. Unha entrada da biblioteca non mide o portaferramentas instalado na súa máquina.

<a id="imported-and-modular-tool-bodies"></a>

## Corpos de ferramenta importados e modulares

Engada a ferramenta antes de importar un corpo. En **Body**, escolla **Import body…** e seleccione un modelo STEP, STL ou OBJ dun portaferramentas ou dunha ensamblaxe. Para unha ferramenta de fuso, defina **Tool axis (model direction, tip to spindle)** e **Tip offset (model origin above the tip)**. **Pick tip** e **Pick axis** poden establecelos a partir da vista previa. Escolla **Apply body** para gardar a colocación. Orbitar, o zoom e as seleccións cambian a vista previa ata que se aplica.

Un portaferramentas de torneadura usa as direccións radial e do fuso e un punto de punta no sistema de referencia de torneadura. Unha barra de mandriñar pode escoller o sistema de referencia do seu corpo. Comprobe a vista previa e calquera axuste da zona da plaquiña antes de aplicar o corpo.

Un corpo importado pode conter varias pezas modulares. A sección **Assembly** lista cada peza e os seus sistemas de coordenadas con nome. Escolla **Attach piece…** para engadir un adaptador ou unha unidade de amarre en STEP, STL ou OBJ. Os campos **Target CSYS** e **Piece CSYS** en branco solicitan unha restrición automática entre un par único `MCS` e `CSW` de ISO 13399. Para resolver unha restrición ambigua, escolla **Target piece** e introduza os nomes dos dous sistemas de coordenadas. A lista de pezas usa índices que comezan en cero. **Remove** elimina unha peza como un cambio que se pode desfacer; non pode eliminar a última peza.

STL e OBJ non conteñen sistemas de coordenadas STEP con nome. Se a ensamblaxe automática non ten sistemas de referencia axeitados, use modelos STEP axeitados con nomes ou as opcións de colocación explícita dispoñibles a través de [MCP](@/guide/automate/mcp.md). CamCraft rexeita as restricións que faltan ou son ambiguas en lugar de adiviñar. O corpo combinado gárdase co proxecto e coa biblioteca de ferramentas.

**Clear body** elimina un corpo aplicado. Unha ferramenta de fresado volve entón ao seu cilindro de portaferramentas. Unha ferramenta de torneadura sen corpo non ten un portaferramentas que se avalíe. Lea os avisos da operación e os [rexeitamentos](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Compoñentes e pilas de ferramenta

Unha ferramenta pódese construír a partir de compoñentes: por exemplo, un portaferramentas, unha pinza e un corpo de fresa, ou un portaferramentas de torno e unha plaquiña. A lista de compoñentes que forman unha ferramenta é a súa pila de compoñentes. O documento contén unha táboa de compoñentes compartidos. Unha edición dun compoñente actualiza cada ferramenta que o usa nun único paso de desfacer, e as operacións desas ferramentas pasan a Stale. CamCraft rexeita, cunha mensaxe que o nomea, a eliminación dun compoñente usado por unha ferramenta, así como unha pila cuxas pezas non encaixan.

CamCraft le os códigos de plaquiña ISO 1832 e os códigos de portaferramentas ISO 5608. Comproba que unha plaquiña encaixe no asento dun portaferramentas e que un mango encaixe nun acoplamento. Cada incompatibilidade ten un motivo indicado.

Na xanela da biblioteca de ferramentas:

- A lapela **Tool** mostra a **Component stack** da ferramenta. **Apply stack** aplícaa como un único paso de desfacer. **Detach to standalone tool** conserva a ferramenta sen as súas ligazóns cos compoñentes.
- A pila mostra a lonxitude desde a liña de calibre, o diámetro de corte e o raio da esquina de toda a pila. **Swap** pon unha peza que encaixe no lugar doutra peza, nun único paso de desfacer.
- A fonte **My library** mostra a súa biblioteca de compoñentes e a táboa de compoñentes do documento. **Show compatible parts** mostra só as pezas que encaixan coa peza seleccionada.
- O editor de compoñentes edita o nome, o código da plaquiña e a lonxitude desde a liña de calibre do portaferramentas. O seu botón **Apply** actualiza cada ferramenta construída a partir da peza, nun único paso de desfacer.

As fresas de planeado e as fresas cilíndricas con mango de plaquiñas indexables con varios asentos toman todo o seu rexistro de ferramenta dos compoñentes do documento: dentes, lonxitude de corte, corte no centro, material da ferramenta e filas de corte. Unha soa edición da plaquiña compartida actualiza cada unha desas ferramentas.

Unha barra de mandriñar nun casquillo VDI cun furado redondo ou Weldon tamén forma unha ferramenta de torneadura. A pila sitúase na estación axial, a orientación derívase da man do asento e da plaquiña, e a barra apóiase no tope do furado que indica o casquillo, ou queda no voo indicado para ela. O voo é o valor **Stick-out** da fila da barra: a distancia desde a cara da punta do furado ata o punto de corte. Tamén funciona nun furado pasante sen tope; un tope indicado só limita entón a profundidade á que pode entrar a barra. Un voo indicado prevalece sobre o tope do furado, e un adaptador nun furado tamén pode indicar un. Os valores da pila mostran o voo e a súa relación co diámetro da barra. As bandas de distancia de seguridade lense nos corpos de toda a pila, casquillo e barra xuntos, coa barra no voo indicado para ela. Un voo que sexa 0 ou menos, un que non deixe mango no furado ou un que empurre o mango máis alá do tope do furado rexéitase cunha mensaxe que o nomea. Un furado que non vai ao longo do eixe do casquillo, un bloque VDI e unha pila na que un compoñente ten un corpo de torno e outro non ten ningún rexéitanse cunha mensaxe que os nomea; consulte [Ler un rexeitamento](@/guide/reference/refusals.md).

CamCraft tamén avisa, sen bloquear nada, cando unha barra ou un adaptador nun furado redondo ou Weldon sobresae máis de 4 x o diámetro do seu mango (D), ou cando hai menos de 3 x D do seu mango suxeitos no furado. Estes son os límites recomendados que CamCraft indica para unha barra para mandrinar de aceiro. O conxunto de compoñentes mostra o aviso (por exemplo, "overhang 4.6 x D exceeds 4 x D"), e a resposta MCP `get_tool_assembly` dá unha lista `warnings` nese asento. Un mango sen diámetro coñecido non recibe ningún aviso. Comprobe os límites que indica o fabricante real da súa barra.

Unha ferramenta de torneadura pode construírse a partir dun portaferramentas de torno ou dunha barra para mandrinar e unha plaquiña. O **Component stack** ofrece os portaferramentas de torno e as plaquiñas que encaixan neles. Mostra o raio da punta, a orientación e o círculo inscrito. O conxunto de compoñentes dá a punta no centro do raio, a orientación (1 to 8), o raio da punta e un só corpo de comprobación de folguras para todo o conxunto. Unha edición da plaquiña actualiza cada ferramenta que a usa.

O proxecto garda a súa táboa de compoñentes e o conxunto de compoñentes de cada ferramenta (versión 84 do ficheiro de proxecto). Os seus propios compoñentes están na biblioteca de compoñentes do usuario, `components.camcomponents`, xunto aos portaferramentas e ás ferramentas iniciais incorporados. **Save to My library** engádelle un compoñente. Un cambio na biblioteca só pasa a un proxecto cando escolle **Sync from library**, que é un único paso de desfacer. Abrir un proxecto nunca aplica por si só un cambio da biblioteca.

A biblioteca de compoñentes tamén garda, como entradas opcionais, os datos de fresa de fresado dun compoñente e os datos de traballo dunha plaquiña. **Sync from library** copia no documento os valores que indica a entrada da biblioteca, mediante a mesma edición de compoñente e nun único paso de desfacer xunto coas ferramentas que dependen del. Unha entrada antiga da biblioteca que omite un campo conserva o valor do documento. A biblioteca segue sen admitir un corpo de torno nin un rexistro de malla.

**My library** di "My library is empty" e indica a ruta onde o primeiro gardado creará o ficheiro, ata que ese ficheiro exista. **Change location…** nesa liña abre un selector de cartafoles e move **My library** ao cartafol que escolla; **Default location** volve á localización predeterminada. A elección consérvase despois de reiniciar. CamCraft comproba primeiro o novo cartafol: unha ruta relativa, un cartafol que non existe ou un ficheiro de biblioteca nel que non se pode ler rexéitanse con "My library location not changed: ..." e mantense o lugar anterior. Un cartafol novo sen ficheiro de biblioteca recibe unha copia das entradas propias de vostede; o ficheiro antigo non se toca.

**Body from file…** no editor de compoñentes define o corpo dun compoñente a partir dun ficheiro STEP, STL ou OBJ, nun único paso de desfacer no que cada ferramenta construída co compoñente se volve derivar. Escolla o criterio para avaliar o corpo: fuso (Spindle) ou torno (Lathe). Un ficheiro STEP trae os seus propios sistemas de referencia ISO 13399; para un ficheiro STL ou OBJ, o grupo **Mesh body** pide un nome, unha orixe, un eixe Z e un eixe X para cada sistema de referencia (**Add frame**, **Remove frame**). O grupo mostra o nome do ficheiro gardado e os sistemas de referencia como texto de só lectura. Un rexeitamento aparece na liña de erro do editor co prefixo "mesh body not set:" (corpo de malla non definido). Unha edición manual do corpo elimina o rexistro do ficheiro. Na versión para navegador, o botón está desactivado, igual que **Attach piece…**.

Os axentes usan os mesmos comandos mediante `list_tool_components` e as outras ferramentas de [MCP](@/guide/automate/mcp.md).

## Receitas de soprete de plasma

Un soprete de plasma pode levar receitas de parámetros de corte para un material e un grosor exacto de placa. Unha receita garda o avance de corte, a largura do corte e datos opcionais de perforación inicial e de altura. Os proxectos, as bibliotecas de ferramentas e as definicións de ferramentas de MCP conservan estas filas. A páxina da ferramenta consérvaas, pero aínda non as mostra como filas de material normais nin ofrece un editor de receitas.

A receita gardada aínda non cambia a operación nin o programa posprocesado. Consulte [Receitas de soprete gardadas](@/guide/operations/operations-plasma.md#stored-torch-recipes) para ver os campos, a validación e os límites actuais.

## Importación e exportación

**Export library…** escribe todas as ferramentas do documento nun ficheiro `.camtools`, nunha táboa de ferramentas `.csv` de Tormach PathPilot ou nunha biblioteca `.TCM` de Hurco WinMax (escóllese co filtro ou a extensión ao gardar). Se o nome de ficheiro escollido non ten extensión, CamCraft engade `.camtools`. O formato nativo é JSON con `format: "camcraft-tools"`, un `version`, `units: "mm"` e unha matriz `tools` de rexistros `{name, definition}`. O programa de escritura selecciona a versión que requiren os datos de ferramentas gardados; unha biblioteca con referencias a portaferramentas require polo menos a versión 4. Unha biblioteca cunha ferramenta de corte a esquerdas require a versión 7. A versión 8 inclúe compoñentes de ferramenta e conxuntos de compoñentes de ferramenta. A importación engade os compoñentes de ferramenta no mesmo paso de desfacer e reutiliza un compoñente co mesmo contido. Rexeita un compoñente diferente co mesmo id. As lonxitudes en `.camtools` seguen en milímetros aínda que a visualización use polgadas. Os números de ferramenta do control numérico pertencen ao documento e non se gardan nas definicións de `.camtools`.

**Import library…** acepta ficheiros `.camtools` ou `.json` neste formato nativo, táboas de ferramentas de fresadora `.csv` de Tormach PathPilot e bibliotecas de ferramentas `.TCM` de Hurco WinMax. Tamén acepta unha matriz JSON simple de rexistros `{name, definition}`, como as ferramentas que lista `get_job` de MCP. A extensión `.json` por si soa non fai compatible unha biblioteca dun fabricante. Os formatos de biblioteca de Fusion e HSMWorks non son compatibles.

Escolla o modo de importación antes de abrir o ficheiro:

| Modo | Efecto |
| --- | --- |
| **Add (rename duplicates)** | Conserva as ferramentas existentes. Omite unha ferramenta idéntica. Cambia o nome dunha ferramenta diferente cun nome xa usado a `Name (2)` e, despois, ao seguinte sufixo libre. |
| **Update same-named** | Actualiza no seu sitio as ferramentas con nomes coincidentes. Conserva os seus números de control numérico e as referencias das operacións. Engade os nomes novos. |
| **Replace library** | Actualiza os nomes coincidentes e engade os nomes novos. Elimina as ferramentas do documento que non están no ficheiro, agás se unha operación as usa. |

**Import tool holders** (en **Settings > Tools and import**; o menú **Import…** ten unha ligazón a esta opción) controla se os corpos importados acompañan as ferramentas. Está marcada por defecto e lémbrase como preferencia do usuario. No modo Add, ao desmarcala engádense rexistros de ferramenta sen corpo. No modo Update ou Replace, ao desmarcala consérvase o portaferramentas existente no documento; un ficheiro sen corpo tamén conserva ese portaferramentas. O portaferramentas conservado debe ser compatible coa ferramenta entrante. Un cambio de corpo importado pode deixar as operacións desactualizadas.

A mesma sección da aplicación de escritorio ten unha fila **cadmpeg program**: a ruta completa do conversor cadmpeg para ficheiros CAD nativos. Déixea baleira para buscar en PATH. A ruta debe ser absoluta; unha ruta rexeitada indícase na liña de estado e non cambia nada. Aínda non se converte ningún formato nativo mediante ela.

Compróbanse o ficheiro enteiro e a importación prevista antes de calquera cambio. Unha importación é un único paso de desfacer. O resultado indica que ferramentas se engadiron, renomearon, omitiron, actualizaron, substituíron ou eliminaron, e que portaferramentas chegaron. Consulte [CLI](@/guide/automate/cli.md) e [MCP](@/guide/automate/mcp.md) para o intercambio sen interface gráfica.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Táboas de ferramentas de máquina (Tormach PathPilot e Hurco WinMax)

CamCraft importa e exporta táboas de ferramentas do control numérico para que os números e os diámetros de ferramenta do seu traballo coincidan cos da súa máquina ou simulador sen ter que volver teclear cada fila.

### Tormach PathPilot (.csv)

**Levar ferramentas de PathPilot a CamCraft:**

1. No control numérico PathPilot (ou en PathPilot Hub), abra a lapela **Offsets** e escolla **Export**.
2. Escriba un nome de ficheiro e garde o ficheiro `.csv`. Nunha máquina, copie o ficheiro a unha memoria USB desde a lapela **File**.
3. En CamCraft, faga coincidir as unidades do documento (**mm** ou **Inches**) coas unidades da súa máquina PathPilot (ou indique `"units"` nas chamadas de MCP/script).
4. Abra **Tool library**, escolla un modo de importación (use **Replace library** se vai substituír un xogo de ferramentas existente que comparte números `T`) e escolla **Import library…** para seleccionar o ficheiro `.csv`.

CamCraft le, de cada fila con datos, o número de ferramenta (1–1000), o diámetro, a descrición e os elementos opcionais (`R:` raio da esquina, `loc:` lonxitude de corte, `<n>FL` número de dentes, material e número `[part]` de Tormach). Conserva o campo `Description` de PathPilot como nome da ferramenta e omite as posicións de ferramenta baleiras. Os valores `Z offset` de PathPilot son valores provisionais da máquina e non se tratan como a lonxitude que a ferramenta sobresae do portaferramentas; os valores `Max RPM` negativos (como `-2.0` nun palpador) son marcadores, non velocidades de rotación do fuso. Complete en CamCraft os campos que falten, como o número de dentes, a lonxitude de corte, as velocidades e os avances e a xeometría do portaferramentas, antes de xerar as traxectorias.

**Enviar ferramentas de CamCraft a PathPilot Hub ou á máquina:**

1. Asigne a cada ferramenta o número de control numérico que quere posprocesar (`1`–`1000`). Ao posprocesar, CamCraft escribe eses números de ferramenta do control como `T<n>` (e os correctores de lonxitude `H<n>`).
2. En **Tool library**, escolla **Export library…** e garde coa extensión `.csv` (usando as unidades de documento que coincidan coas da súa máquina PathPilot ou co perfil do Hub). CamCraft escribe a fila de cabeceira obrigatoria `Mill Tool Table` e as columnas `Tool number,Description,Z offset,Diameter,...` cos correctores a cero.
3. En PathPilot ou PathPilot Hub, abra a lapela **Offsets**, escolla **Import** e seleccione o ficheiro `.csv` exportado para que o simulador ou a máquina teña os mesmos números e diámetros de ferramenta que o seu programa `.nc` posprocesado. Antes de cortar, mida por contacto ou introduza os correctores Z das ferramentas no control numérico.

### Hurco WinMax (.TCM)

**Import library…** tamén le as bibliotecas de ferramentas XML `.TCM` de Hurco WinMax e conserva os números de ferramenta, os nomes, os diámetros, os números de rañuras, as lonxitudes de rañura e de ferramenta, os ángulos, os raios de punta, os pasos de rosca, os nomes dos fabricantes e `AbsoluteGaugeLength` (como lonxitude de referencia do portaferramentas). Os códigos `ToolType` de Hurco asígnanse de maneira estrita aos tipos de ferramenta de CamCraft; calquera tipo de ferramenta de WinMax para o que CamCraft non ten un tipo equivalente (como as fresas de chaveteiro, de cola de milano, de redondeo de esquinas ou de refrentado posterior) rexéitase cunha mensaxe que o nomea, en vez de adiviñalo.

**Export library…** cunha extensión `.TCM` escribe XML UTF-8 con BOM e fins de liña CRLF que contén só os campos de xeometría da ferramenta que son propios de CamCraft. O estado do control (`UsedTime`, `Flags`, `GeometryFlags` e os índices de corrector do palpador) omítese para que a importación en WinMax non restableza a vida das ferramentas nin os datos do palpador. A aceptación de ficheiros `.TCM` parciais exportados nun control WinMax 9.01 aínda require verificación na máquina.

O que o ficheiro declara como `AbsoluteGaugeLength` depende do portaferramentas da ferramenta:

| Portaferramentas | `AbsoluteGaugeLength` |
| --- | --- |
| Sen corpo de portaferramentas | A lonxitude do portaferramentas da ferramenta, tal como se introduciu na ferramenta |
| Portaferramentas da biblioteca (elixido, ou o predeterminado da máquina) | A lonxitude de referencia da biblioteca |
| Corpo de portaferramentas de torno (unha barra para mandrinar) | A lonxitude do portaferramentas da ferramenta, tal como se introduciu na ferramenta |
| Perfil de portaferramentas debuxado, corpo de portaferramentas importado, pila de compoñentes | Ningún ficheiro: a exportación rexeita a ferramenta |

Un portaferramentas debuxado ou importado, ou un conxunto de compoñentes, non indica unha lonxitude de referencia, e non se sabe que fai un control WinMax cunha ferramenta á que lle falta o elemento. A exportación rexeita esa ferramenta nomeándoa e non escribe ningún ficheiro. Expórtea a `.camtools`, que conserva o portaferramentas enteiro.

A exportación tamén rexeita unha ferramenta cuxo diámetro de portaferramentas o ficheiro non pode conservar: a importación dálle a unha ferramenta con lonxitude de referencia un portaferramentas do dobre do diámetro do mango, como mínimo de 20 mm. Un portaferramentas máis ancho, como un da biblioteca, rexéitase cunha mensaxe que o nomea; use `.camtools` para conservalo.

## Numeración das ferramentas

**Tool number** establece o número do control da máquina. Cero significa a posición da ferramenta na lista de ferramentas do documento, comezando por un. Un número explícito debe estar entre 1 e 99999. Unha máquina pode declarar un límite menor do control (`tooling.max_tool_number`, consulte [Máquinas](@/guide/check-and-post/machines.md)); todos os posprocesadores rexeitan un número de ferramenta superior a el. O número de ferramenta proporciona a palabra `T` que se emite no posprocesado e o número de corrector de lonxitude cando ese posprocesador usa un. As ferramentas importadas dunha táboa PathPilot `.csv` ou Hurco `.TCM` conservan os números do control do seu ficheiro (`T<n>`), e a importación é un só paso que se pode desfacer.

Dúas ferramentas distintas non poden usar o mesmo número explícito. Unha comprobación posterior do posprocesador tamén detecta un conflito entre un número explícito e un número automático segundo a posición na lista. A comprobación aplícase ás ferramentas usadas en cada máquina, incluídas as ferramentas usadas por diferentes amarres nesa máquina. Antes do posprocesado, asigne números distintos que coincidan coa táboa de ferramentas da máquina real.

## Rexeitamentos habituais

| Mensaxe ou condición | Acción |
| --- | --- |
| `the document has no tools to export` | Engada unha ferramenta antes de exportar. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versión non admitida ou unidades non admitidas | Use un ficheiro `.camtools`, PathPilot `.csv` ou Hurco `.TCM` válido. Manteña intacta a fila 1 de PathPilot. |
| Unha ferramenta aparece dúas veces, non ten nome ou ten tamaños non válidos | Corrixa o rexistro indicado. Os tamaños deben ser finitos e válidos para o tipo de ferramenta. |
| O tipo de ferramenta de Hurco non ten ningún tipo de ferramenta equivalente en CamCraft | Retire ou converta o tipo de ferramenta de Hurco non admitido que se indica (por exemplo, de chaveteiro, de cola de milano ou de refrentado posterior). |
| `tool number T<n> is already '<other>'s` | Use o modo **Replace library** ou cambie primeiro o número da ferramenta do documento que entra en conflito. |
| `nothing to import` | Todas as ferramentas importadas coinciden xa co documento. Non é necesario ningún cambio. |
| `replace would remove tool` | Manteña esa ferramenta na biblioteca ou asigne outra ferramenta á operación indicada. |
| Un corpo conservado ou importado non encaixa | Corrixa as cotas ou a colocación da ferramenta e do corpo. A importación non aplica nada. |
| Falta unha restrición ou é ambigua | Proporcione os sistemas de referencia necesarios e seleccione os sistemas de coordenadas de destino e de peza indicados. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Use o posprocesador Haas, que escribe un macho á esquerda como G74. En calquera outro posprocesador, use un macho á dereita ou faga a rosca doutra maneira. |
| `would both post as T` | Asigne números do control da máquina distintos ás dúas ferramentas indicadas. |

Estas comprobacións non substitúen a medición, unha táboa de ferramentas da máquina correcta nin [a proba do programa na máquina](@/guide/fundamentals/proving-out.md).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
