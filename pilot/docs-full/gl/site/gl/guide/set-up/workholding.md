+++
title = "Suxeición de pezas e útiles de suxeición"
description = "Mordazas, placas, accesorios, pratos e útiles de suxeición importados, e o que as comprobacións fan con eles."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Un útil de suxeición é aceiro contra o que a máquina non debe bater. CamCraft inclúeo nas comprobacións de colisión: o filtro do posprocesador le os útiles en directo, polo que unha ferramenta ou un portaferramentas que fose bater nunha gadoupa da mordaza ou nunha brida se rexeita, cunha mensaxe que o nomea, antes de que se xere nada no posprocesado. Modelar a suxeición de pezas é o que fai que verificar sexa digno de confianza. Un útil de suxeición nunca se mecaniza; unha operación cuxa orixe é un útil de suxeición rexéitase.

Todo o que segue engádese no nodo {{ <icon name="tree-fixture" /> }} **Fixtures** do amarre no navegador (cada amarre ten os seus), e cada colocación ou edición é un só paso de desfacer. Cada acción ten tamén unha ferramenta MCP, nomeada en cada tipo.

## Mordazas integradas

**Add built-in vise…** abre un diálogo cunha lista de tamaños (ancho de gadoupa) e unha lista **5-axis self-centering**. Unha mordaza estándar ten unha gadoupa fixa e unha gadoupa móbil; unha mordaza autocentrante pecha as dúas gadoupas cara ao seu centro, polo que a peza en bruto queda centrada. **Place** colócaa na máquina, axustada á peza en bruto do amarre: o diálogo mostra onde queda a mordaza e canto se abren as gadoupas antes de que a coloque, ou indica que o amarre aínda non ten peza en bruto (ofrece **Open the Stock page**). Con **Fit to the stock** marcado, **Turn about Z (yaw)** acepta cuartos de volta (`0`, `90`, `180` ou `270` graos) para que as gadoupas aperten en Y ou en X; se a peza en bruto é demasiado ancha co xiro actual e un xiro de 90 graos permitiría que collese, a mensaxe de rexeitamento indica ese xiro.

Na fila da mordaza, **Jaw opening** con **Set opening** edita a abertura, e **Open to stock** pecha a gadoupa móbil contra a peza en bruto. MCP: `add_builtin_vise` (con `turn_deg` opcional cando `fit_to_stock` é verdadeiro), `set_vise`.

## Accesorios

**Add accessory…** engade calzos paralelos, un bloque 1-2-3, un bloque escalonado, unha brida de aperte ou unha gadoupa branda, cada un xerado a partir dunhas poucas cotas que pode editar máis tarde. MCP: `add_accessory`, `set_accessory`.

Unha gadoupa branda pode partir dun de nove tamaños estándar predefinidos: gadoupas de 4 in de 4 x 2 x 1 e 4 x 1.5 x 1, unha gadoupa de 5 in de 5.2 x 2 x 1, gadoupas de 6 in de 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 e 6 x 2.5 x 1, e gadoupas de 8 in de 8 x 3 x 1 e 8 x 3 x 1.5 (lonxitude x altura x grosor, en polgadas). A lista é unha comodidade, non un catálogo de fabricante. Unha gadoupa tamén garda a distancia entre centros dos seus parafusos, o seu parafuso (texto simple de 40 caracteres como máximo) e o seu material, `aluminum` ou `steel`. A distancia entre centros dos parafusos debe ser positiva e menor que o ancho da gadoupa. Aínda nada le o material. MCP `add_accessory` admite `preset`; `add_accessory` e `set_accessory` admiten `bolt_centres`, `screw` e `material`. Os proxectos máis antigos cárganse sen cambios.

![Mordaza integrada de seis polgadas que suxeita a peza en bruto sobre calzos paralelos, con traxectorias de planeado e contorneado que libran as gadoupas](../../../images/guide/workholding-vise-toolpath.png)

O mesmo diálogo engade un prato de torno: un prato de 3 gadoupas, un prato de 4 gadoupas ou un prato de pinza. Con **Fit to the stock** marcado, o prato péchase sobre a peza en bruto redonda do amarre, coa súa cara na parte inferior da peza en bruto; a caixa aparece marcada cando a peza en bruto é redonda. Un prato de gadoupas ten dúas opcións máis:

- **Grip**: **Outside** (as gadoupas péchanse sobre a peza) ou **Inside (in a bore)** (as gadoupas ábrense dentro do furado da peza; o diámetro de agarre é o dese furado e as gadoupas esténdense cara a dentro desde el). Un agarre interior colócase por posición, porque a peza en bruto non declara o seu furado.
- **Step height** e **Step depth**: gadoupas escalonadas. A peza apóiase no chanzo, polo que a cara dun prato axustado queda por debaixo da peza en bruto a unha distancia igual á altura do chanzo. Deixe ambos a 0 para gadoupas lisas.

## Placas de suxeición e mordazas modulares

**Add fixture plate…** engade unha placa con grella (de utilaxe): tamaño, paso entre furados, desprazamento do primeiro furado e rosca. As posicións da grella noméanse como as celas dunha folla de cálculo. A fila dunha placa ofrece **Add mod vise pair…**: un bloque de gadoupa fixa e un axustable aparafusados nos furados da grella elixidos, con **Place pair**. **Edit jaw block…** ten **Set figures** e **Re-fit to stock**. Nunha placa importada pódese detectar a súa grella. As placas integradas debúxanse como sólidos (cos furados recheos), o que é o lado seguro para as comprobacións. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Útiles de suxeición importados e a biblioteca

**Import fixture…** le un ficheiro de malla ou STEP como útil de suxeición. Os pasos para un modelo de fabricante (comprobación das unidades, orientación, colocación) están na [páxina de útiles de suxeición de fabricantes](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** garda un útil de suxeición (pregunta antes de substituír unha entrada co mesmo nome) e **Insert from library…** coloca un gardado noutro amarre ou documento. MCP: `add_fixture`.

As xanelas da biblioteca mostran o ficheiro da biblioteca na parte superior e manteñen os seus botóns nun pé fixo. **Save fixture to library** ten un recadro de verificación para cada útil de suxeición do amarre, unha opción **Placed by** (**Model origin** ou **Bottom centre**) e unha **Note** opcional. **Insert from library** enumera os útiles gardados co seu número de facetas e a súa nota, e pide a referencia (X, Y, Z e tres xiros) onde vai o útil no amarre. As preguntas **Replace in the library** e **Delete from the library** ábrense sobre a xanela: un borrado modifica o ficheiro da biblioteca e non se pode desfacer. A tecla Enter non responde a ningunha das dúas preguntas; faga clic en **Replace** ou en **Delete**, e Cancel ou Escape mantén a xanela e só descarta a pregunta.

Coloque un útil de suxeición desde a súa fila con **Place…** (X, Y, Z e ángulo de guiñada) ou con **Locate part…**, que une unha cara ou un vértice da peza a unha cara ou un vértice do útil (de unha a tres restricións, como un fondo, unha gadoupa e un tope). Unha colocación que mete a peza, ou a peza en bruto, dentro do útil dá un aviso que nomea ambos e un punto próximo ao solapamento. É un aviso, non un rexeitamento, porque unha mordaza adoita debuxarse pechada sobre unha peza nominal.

## Suxeición de pezas en torneadura

Un prato é un accesorio integrado (máis arriba) ou un útil de suxeición importado ou da biblioteca. Deixe **Fixed (does not turn with the part)** sen marcar para un prato, que xira coa peza. Márqueo para un contrapunto ou unha mesa, que permanece quieto mentres un eixe xiratorio xira a peza e que se comproba no sistema de referencia da máquina.

Un amarre de torno ou de fresado-torneado (con ferramentas motorizadas) ten ademais **Workholding max rpm** na páxina Setups (**Apply rpm** / **Clear rpm**), o máximo nominal do prato ou da pinza para a suxeición de pezas. Respéctase deste xeito:

- A velocidade de corte constante (G96) limítase ao menor dos máximos da máquina, da ferramenta e da suxeición de pezas.
- Unha operación a rpm constantes (G97) que supere ese máximo rexéitase no posprocesador, nunca se limita sen avisar: o corte planificouse a esas rpm, así que a corrección correspóndelle a vostede.
- O xiro da peza no eixe C (ferramentas motorizadas) avalíase comparando a velocidade do eixe C da máquina co límite.

MCP: `set_workholding_max_rpm`.

O corpo dun portaferramentas de torno avalíase tamén fronte á suxeición de pezas do amarre: as gadoupas do prato, que xiran coa peza, e o aceiro que permanece quieto, como un contrapunto ou unha luneta. Cando un 4.º eixe que xira a peza arredor de X a posiciona nun ángulo fixo, o posprocesador comproba que a peza ao xirar libra a cara á que está aparafusado o eixe xiratorio e os útiles de suxeición fixos ao longo dela. Un golpe fai que se rexeite o posprocesado cunha mensaxe que o nomea, e o aceiro quieto que a comprobación de volteo non pode ler noméase como non avaliado.

## Fresadora router e plasma

CamCraft non ten ningún modelo de mesa de baleiro nin de lamas. Para unha chapa plana nun router, [Traballo de chapa](@/guide/check-and-post/machines.md) indica a chapa, onde está o cero Z (a cara superior da chapa ou o taboleiro de sacrificio), canto pode entrar o corte pasante no taboleiro de sacrificio e a distancia de seguridade sobre as bridas. Os útiles de suxeición son aceiro que hai que evitar, de modo que un parafuso ou unha brida pódense modelar como útil importado ou accesorio, e nada suxeita a chapa por vostede.

## Cando cambia a peza en bruto

Un útil de suxeición axústase á peza en bruto unha soa vez. Non se move cando cambia despois o tamaño ou o lugar da peza en bruto. Se entón unha mordaza, uns calzos paralelos, unha placa, un bloque ou un mandril quedan separados da peza en bruto ou metidos nela, a tarxeta Issues di cal e canto, e o posprocesado queda bloqueado. Prema **Seat on the stock**, ou **Part hangs here** se nada sostén a peza e as gadoupas a suxeitan. Cando a peza en bruto se moveu por completo fóra da única mordaza ou do único bloque, a fila dá a distancia: axuste de novo o útil á peza en bruto, ou móvao alí. Un mandril que non pode pechar sobre a nova peza en bruto, como sobre un bloque rectangular, tamén bloquea o posprocesado: use un mandril ou unha peza en bruto que encaixen, ou mostre as gadoupas reais cun útil de suxeición importado. O asento dun útil importado ou debuxado non se comproba aquí: compróbeo vostede.

## Útiles de suxeición apoiados uns sobre outros

Na máquina, un bloque ou unha mordaza apóiase no que ten debaixo. Cando o modelo mostra un oco entre un útil de suxeición debaixo da peza e o útil que está debaixo del, o inferior está máis alto na máquina que no modelo, e un corte podería alcanzalo. Entón o posprocesado queda bloqueado: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** mostra a mesma liña. Corrixa as alturas con **Place…**. Se o oco tamén existe na máquina, prema **Gap is right**. Esa resposta vale só para esta distancia: outro oco pregunta de novo. Cando unha malla ten demasiadas caras para lela, a mensaxe nomea cada útil que non se avaliou: compare esas alturas coa máquina antes de confirmar. O útil máis baixo apóiase na mesa e non necesita resposta. Un pasador, un parafuso ou unha porca que só colga na placa non sostén nada: a mensaxe di entón que o útil "rests only on" el, "which is not shown to stand". Só conta un contacto plano e horizontal. Unha barra redonda, un bloque en V ou unha cuña "touches ... on a line or a slope only" ou mostra unha distancia, tamén cando a súa altura é correcta: compáreo coa máquina e prema **Gap is right**. Unha brida de aperte con aire debaixo non se avalía. MCP: `confirm_fixture_gap`.

## Segundos amarres

**New setup** con **Carry stock and WCS over** marcado copia a peza en bruto e o cero peza; volva colocar a copia para describir a nova suxeición. Un amarre cuxa orixe da peza en bruto é o que deixou o amarre anterior comproba os seus útiles de suxeición contra ese corpo trasladado. Unha gadoupa de mordaza ou unha brida situada dentro de material que o amarre anterior deixou sen cortar rexéitase: o útil do amarre "stands inside the stock carried from" (está dentro da peza en bruto trasladada desde) o amarre anterior, así que mova o útil ou revise a suxeición.

**Fit to the stock**, **Open to stock** e os axustes dos calzos paralelos, do prato e da mordaza modular usan tamén ese corpo trasladado. Cando o primeiro amarre fixo o planeado da parte superior e o segundo lle dá a volta á peza, a mordaza queda baixo o lado planeado e as gadoupas péchanse sobre o que hai entre elas. Se unha operación do amarre anterior está desactualizada, o axuste rexéitase cunha mensaxe que a nomea: xérea primeiro, ou coloque a mordaza por posición.

Unha mordaza integrada nun amarre así debe estar colocada nesa peza en bruto. A peza debe apoiar no fondo da mordaza, ou en calzos paralelos que apoien no fondo, e as dúas gadoupas deben tocala. Se non, a tarxeta Issues indica o que está mal e por canto, a comprobación Fixture check non se supera e o posprocesado queda retido. Hai dúas respostas:

- **Seat on the stock** move a mordaza cos seus calzos paralelos e pecha as gadoupas, nun só paso que se pode desfacer. Nada se move antes de que o prema.
- **Part hangs here** indica que nada sostén a peza e que as gadoupas a suxeitan a esta altura, por exemplo porque vostede quitou os calzos paralelos. Só abrangue a altura. Cando cambian a peza en bruto, as gadoupas, os calzos paralelos ou a mordaza, CamCraft volve preguntar.

Unha peza que apoia sobre unha placa, un bloque ou calzos paralelos sen mordaza debe tocar un deles. Unha brida ou un tope sobre a placa non cambia iso. O fondo do aloxamento dunha gadoupa branda tamén conta. CamCraft aínda non comproba sobre que apoian os útiles de suxeición: cando unha mordaza ou un bloque está por riba dunha placa e queda un espazo baleiro entre os dous, o posprocesador indícalle que comprobe esas alturas.

Cando o corte do amarre anterior soltou a peza do seu marco, só se suxeita o anaco que contén a peza. O marco segue na peza en bruto do amarre: déalle ao amarre a súa propia peza en bruto para fixar coas bridas onde estaba o marco. O asento dunha mordaza importada non se comproba, e o posprocesador dío. Compare o modelo coa máquina e prema **I checked the seat**: a liña desaparece ata que cambie a peza en bruto, unha peza ou un útil de suxeición. Unha barra redonda deitada que se cortou nun amarre anterior ten a mesma resposta, porque os seus lados redondos só se coñecen cunha precisión de aproximadamente medio milímetro. O que quede máis lonxe queda retido coa súa distancia. MCP: `seat_fixture`.

As gadoupas brandas para a operación 2 son un accesorio no segundo amarre. Consulte [Amarres](@/guide/set-up/setups.md).

## Rexeitamentos habituais

| Vostede fixo | Vostede ve | Solución |
|---|---|---|
| Unha ferramenta ou un portaferramentas chega a un útil de suxeición | a liña de problema do filtro de comprobación `<operation>: <hit>`, que nomea o movemento e o aceiro golpeado | mova o útil de suxeición, ou cambie a traxectoria ou a ferramenta |
| Un útil de suxeición non se pode avaliar (unha malla aberta) | o útil avalíase pola súa caixa envolvente, que, en caso de erro, tende a indicar un golpe aínda que non o haxa | repare a malla, ou acepte a caixa |
| Colocou un útil de suxeición dentro da peza ou da peza en bruto | aviso: a peza "would sit inside the fixture" (quedaría dentro do útil), ou a peza en bruto "would sink into the fixture" (afundiríase no útil) | volva colocalo ou refaga a unión |
| Posprocesado cun útil de suxeición debuxado dentro da peza ou do material en bruto sen cortar | o útil de suxeición "is drawn inside" (está debuxado dentro de) a peza ou a peza en bruto, cun punto | coloque o útil de suxeición onde está na máquina, ou corrixa o seu tamaño, o modelo ou a peza en bruto |
| Útil de suxeición dun amarre posterior debuxado no material en bruto que un amarre anterior pode ter cortado | "not checked for steel inside the work" (non comprobado se hai aceiro dentro da peza), co útil de suxeición e a peza en bruto | asegúrese de que o útil de suxeición está onde o material en bruto foi retirado polo corte |
| Gadoupa de prato dentro da peza en bruto dun amarre con peza en bruto trasladada | o útil "stands inside the stock carried from" (está dentro da peza en bruto trasladada desde) o amarre anterior | mova o útil de suxeición |
| Un útil de suxeición está modelado sobre un oco | o útil de suxeición "is modelled N mm over fixture ... and stands on nothing" | corrixa as alturas, ou prema **Gap is right** en Issues |
| Mordaza axustada antes de que o amarre anterior fixese o planeado do seu lado de asento | "the stock that 'NAME' leaves starts N mm over its floor" (o material en bruto que deixa 'NAME' comeza N mm por riba do seu fondo) | **Seat on the stock** na súa fila en Issues |
| Cambiou a peza en bruto despois de axustar a mordaza | "the stock starts N mm over the parallels" (a peza en bruto comeza N mm por riba dos calzos), ou "a jaw stands N mm off the stock" (unha gadoupa queda a N mm da peza en bruto) | **Seat on the stock** na súa fila en Issues |
| Axuste nun amarre con operacións anteriores desactualizadas | o material en bruto que deixa o amarre anterior "is not known" (non se coñece) | xere esa operación e despois axuste de novo |
| G97 por riba do máximo nominal do prato | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (xira a peza a N rpm, por riba do máximo de M rpm da suxeición de pezas do amarre 'NAME') | baixe as rpm da ferramenta, ou indique o máximo nominal real do prato |
| Xiro no eixe C por riba do máximo nominal, ou non se indicou a velocidade do eixe C | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (xira a peza no eixe C ... por riba do máximo da suxeición de pezas do amarre 'NAME'), ou "the machine states no C rate" (a máquina non indica a velocidade do eixe C) | indique o máximo nominal real do prato ou a velocidade do eixe C da máquina |
| Editou a abertura dun útil de suxeición importado | "is not a built-in vise (an imported fixture has a fixed shape)" (non é unha mordaza integrada (un útil importado ten unha forma fixa)) | modele a abertura que vai usar, ou use unha mordaza integrada |
| Un límite inferior a 1 rpm ou superior ao tope | "a workholding maximum must be at least 1 rpm" (un máximo de suxeición de pezas debe ser polo menos dunha rpm) | escriba un máximo nominal real |

## Omitido

O corte de gadoupas brandas e os puntos do contrapunto non teñen un modelo propio en CamCraft. Unha lonxitude de ferramenta fóra do portaferramentas menor que a profundidade dunha mordaza só se manifesta como o portaferramentas ou a ferramenta golpeando a gadoupa, non cunha mensaxe propia.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
