> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Posprocesar un traballo para Agie Classic Cut 2S

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

CamCraft escribe directamente o contorno nominal, o manifesto de recursos e o script de peza. O traballo ábrese con cero pasos de erosión. Solicita aceiro para matrices de traballo en frío (material 0001), fío Berco Cut de 0.25 mm e un acabado obxectivo de Ra 0.30 µm. Comprobe a tecnoloxía de traballo efectiva no control numérico instalado antes de asignar calquera paso de corte. O control numérico calcula os desprazamentos e as pasadas de repaso. A vista previa do centro do fío de CamCraft usa unha separación de acabado representativa de 0.005 mm.

## Posprocesar desde o espazo de traballo de electroerosión por fío

1. Monte **AGIECUT Classic 2S (template)** como máquina do amarre. No editor de máquinas, abra **EDM** e engada unha condición con ID **AGIE_QN2**, función **rough** (desbaste), diámetro de fío **0.25 mm** e separación de vista previa **0.005 mm**. Aplique este cambio á máquina montada. Escolla **Agie Wire EDM (AgieVision)** no selector de posprocesador.
2. Defina unha peza en bruto rectangular aliñada cos eixes de 350 × 250 mm como máximo en planta. Escolla un espesor da peza en bruto de 15, 20, 40 ou 80 mm. A peza en bruto e a orixe de traballo, en conxunto, deben caber nese espazo. Verifique en Agie Control a referencia de traballo instalada e o percorrido dispoñible dos eixes. CamCraft rexeita os perfís cun límite de percorrido declarado en X ou Y porque a súa vista previa non pode comprobar a traxectoria residente completa respecto dese límite. Coloque a primeira orixe de traballo, sen rotación, na parte superior da peza en bruto. A súa posición XY determina as coordenadas do traballo.
3. Use unha única peza modelada e cree un **Wire Contour**. Para de dous a nove punzóns na mesma peza en bruto, siga **Agrupar punzóns capturados** máis abaixo. Para unha abertura de matriz, siga **Seleccionar unha abertura de matriz** máis abaixo. Para dúas aberturas nunha placa, siga **Agrupar dúas aberturas de matriz nunha placa** máis abaixo. Para un punzón, seleccione o modelo completo do punzón. Use un punzón con lados rectos, paredes verticais e extremos planos nos planos da peza en bruto. Admítense caras anguladas. Deixe polo menos 0.4 mm de material en bruto arredor do polígono nominal. Os cantos agudos poden precisar máis material en bruto: o posprocesador tamén comproba a intersección das liñas das dúas caras desprazadas e o varrido do fío nese canto. CamCraft comproba cada canto co desprazamento de desbaste medido para o espesor da peza en bruto seleccionado. A marxe de material en bruto inclúe o raio do fío de 0.125 mm. Admítense algúns contornos reentrantes. Un canto interior pechado é rexeitado se o desprazamento de desbaste para o espesor da peza en bruto seleccionado deixa máis de 0.002 mm no vértice nominal. Os segmentos curtos e as caras moi próximas entre si son rexeitados se as traxectorias de desbaste adxacentes puidesen encontrarse. O punzón debe ter unha cara exterior recta que permita que o movemento de entrada quede por completo no lado sobrante. Os corpos adicionais, os subperfís seleccionados, os furos e os chanzos son rexeitados. Seleccione un fío de 0.25 mm e a condición **AGIE_QN2**. Estableza os planos de traballo na parte superior e inferior da peza en bruto, e especifique como se suxeita o punzón. O axuste de suxeición confirma que o punzón ten apoio cando queda solto. Manteña o fío vertical. Non se admiten a conicidade, os catro eixes, a erosión sen núcleo (burnout), as pasadas lixeiras de acabado explícitas, as pontes de suxeición nin os modelos de útiles de suxeición.
4. Coloque o centro dun furo de enfiado pretradeado de 2 mm na parte sobrante. O furo enteiro debe estar dentro da peza en bruto. Permita unha aproximación perpendicular ao interior dunha cara recta con polo menos 3 mm de movemento de entrada e polo menos 3 mm de cara recta a cada lado da entrada. Xere a operación.
5. Abra **Post**, escolla **One program** (un só programa) e manteña os axustes xerais do posprocesador nos seus valores predeterminados. En **Wire EDM technology** (tecnoloxía de electroerosión por fío), estableza **Separation cut length (mm)** (lonxitude do corte de separación) en **1.0**. Nun contorno pechado, o valor cero deixa a separación sen especificar e bloquea o posprocesado. Para un tronzado aberto, consulte **Posprocesar un tronzado aberto recto**. Esta lonxitude aplícase ao segmento de separación que xera Agie Control. Comprobe a súa posición, as pasadas de repaso e a secuencia de liberación na vista previa do traballo do control numérico. Introduza o cartafol superior e un **Job folder name** (nome do cartafol do traballo) novo, como `PUNCH40`. Use ata oito letras maiúsculas ou díxitos, comezando por unha letra. O posprocesador publica o directorio enteiro despois da validación. Para conservar un traballo anterior, dea ao novo un nome diferente.

### Seleccionar unha abertura de matriz

Use unha placa retida de 20 mm de espesor cunha abertura pasante, tapas planas e paredes verticais. Os outros espesores de placa son rexeitados: o control numérico comprobou o ciclo de matriz só a 20 mm. Na lapela **Geometry** de Wire Contour, escolla **Edges** e faga dobre clic nunha aresta do bordo superior da abertura para coller o bordo enteiro, ou prema Ctrl+clic ou Shift+clic nas súas arestas conectadas unha a unha. Estableza o lado do fío en **Die** e active **Freed piece captured** cando o amarre sosteña o retallo solto. CamCraft compara o bordo seleccionado coa abertura da placa en toda a súa altura. Un caixeado cego, unha aresta exterior ou un bordo incompleto son rexeitados.

Os cantos redondos dun sólido (un modelo STEP) escríbense como arcos. CamCraft le cada arco de volta da malla do modelo, como fai o Wire Contour, e o obxecto ISO ten os mesmos bloques `G03` que para un debuxo da abertura. Entón aplícanse as condicións de **Abertura de matriz a partir dunha cadea DXF de liñas e arcos**. Se os arcos non se poden escribir, CamCraft usa as facetas como paredes rectas, e un rexeitamento tamén di por que os arcos non se escribiron.

Unha abertura de paredes rectas debe ser convexa. O control numérico despraza unha matriz cara ao interior da abertura, polo que cada canto da abertura é un canto interior da placa. Cada canto é rexeitado se o desprazamento de desbaste da fila de 20 mm (0.245 mm) deixa máis de 0.002 mm no vértice nominal. Un canto en escuadra é rexeitado. As facetas dunha malla, como as dos extremos facetados do exemplo, superan a comprobación cando son o suficientemente longas para manter separados os seus cantos de desbaste. Deixe polo menos 0.4 mm de placa e material en bruto entre cada parede e o bordo da peza en bruto.

Coloque o furo de enfiado completo de 2 mm dentro da abertura. CamCraft entra na parede recta máis próxima que teña polo menos 3 mm de movemento de entrada desde o furo e polo menos 3 mm de parede recta a cada lado da entrada perpendicular. O punto de entrada queda polo menos a 0.4 mm de cada unha das outras paredes. O obxecto ISO enumera a abertura nominal en sentido antihorario desde a entrada, e o script do amarre indica o lado da matriz (`c_die`).

### Agrupar dúas aberturas de matriz nunha placa

Use unha placa retida con exactamente dúas aberturas pasantes, un só amarre, unha peza en bruto de 20 mm e a mesma condición de fío **AGIE_QN2** para as dúas operacións. A placa debe ser o único modelo, sen ningún debuxo colocado. Cree un **Wire Contour** para cada abertura. Seleccione o bordo superior de cada abertura, introduza o seu propio furo de enfiado dentro desa abertura e confirme a suxeición do seu retallo. Cada abertura debe cumprir as regras de **Seleccionar unha abertura de matriz** máis arriba. Deixe unha franxa libre de placa ao longo de X ou Y entre as dúas zonas de corte. A zona de corte de cada traballo inclúe a abertura, o seu furo de enfiado, o movemento de entrada de 3 mm, o canto de desbaste máis afastado e o raio do fío de 0.125 mm. Xere as dúas operacións e posprocese nun cartafol de traballo novo cun nome de ata sete caracteres. CamCraft rexeita un punzón e unha matriz no mesmo grupo, a mesma abertura seleccionada dúas veces, unha placa con outro número de aberturas e AGIE_BERCO_RA035.

Execute o exemplo orixinal de dúas aberturas desde a raíz do proxecto.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

O cartafol `DUODI20` contén dous ficheiros ISO, un SBR e un SBL. O traballo esquerdo `CUT1` enfía en X−35.5 Y0. O traballo dereito `CUT2` enfía en X24.5 Y0. Os dous traballos indican o lado da matriz (`c_die`) e remiten a unha mesma calidade CCB030. Asigne a fila TECCUT a cada traballo.

Na comprobación no control numérico fóra de liña, cada traballo mostrou **Matrijs** e `CCB030[4]` despois de TECCUT, con desprazamentos de 0.245, 0.155, 0.140 e 0.134 mm cara ao interior da súa abertura. A comprobación formal non informou de erros. No trazado cortouse primeiro a pasada principal das dúas aberturas, despois as dúas separacións de 1 mm, a continuación as tres pasadas de repaso de `CUT1` e as tres pasadas de repaso de `CUT2`. Ningún movemento de corte cruzou a placa entre as aberturas. Sosteña os dous retallos antes de que o control numérico libere cada sección de separación. Comprobe cada desprazamento cara ao interior e a liberación dos dous retallos na vista previa do control numérico antes de executar o traballo.

<a id="qn2-offsets-by-stock-thickness"></a>

### Desprazamentos QN2 segundo o espesor da peza en bruto

Agie Control calculou estes desprazamentos do centro do fío nas caras exteriores rectas dun punzón rectangular sintético. Todas as cotas están en milímetros. O traballo AgieVision envía a xeometría nominal. A tecnoloxía residente aplica cada desprazamento. A revisión do posprocesador indica os desprazamentos do espesor seleccionado. Compróbeos no control numérico antes de GRAFICHECK e FORMALCHECK.

| Espesor da peza en bruto | Desbaste | Repaso 1 | Repaso 2 | Repaso 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

A comprobación de folgura arredonda o desprazamento de desbaste máis o raio do fío á décima de milímetro superior. Para estes catro espesores isto dá 0.4 mm nunha cara recta. Nun canto en punta, o posprocesador comproba por separado a unión en inglete para ese espesor. Os outros espesores son rexeitados. Precisan as súas propias medicións no control numérico.

### Solicitar Ra 0.35 µm para un punzón de 20 mm

Para un punzón de polígono pechado en aceiro para matrices de traballo en frío de 20 mm, pode solicitar a calidade **CCB035** en lugar de CCB030. Engada unha condición de máquina montada co ID **AGIE_BERCO_RA035**, a función **rough** (desbaste), un diámetro de fío de **0.25 mm** e unha folgura de previsualización de **0.005 mm**. Seleccione **AGIE_BERCO_RA035** no campo de condición de Wire Contour. O ficheiro do proxecto conserva a selección. O traballo solicita **Ra 0.35**, **Te 1.50** e **Tkm 1.00**, coa opción de velocidade (**Snelheid** no control) activada e as outras dúas opcións desactivadas. O traballo non activa ningunha tecnoloxía: despois da importación, a tarefa mostra **CCB035[0]**. Todos os demais ficheiros do traballo son iguais que para CCB030.

No control fóra de liña, a cabeceira TECCUT desta solicitude mostra **TYPE:VS**, e TECCUT preselecciona a tecnoloxía Ra 0.35 **`estbca25nsn060b035020`**. Identifique a tecnoloxía por este nome. O número da primeira columna de TECCUT é unha distancia de coincidencia que cambia coa solicitude; non é un número de fila. Con esta tecnoloxía asignada, a tarefa ten **5 pasadas** (o corte principal e catro repasos) con estes desprazamentos: **0.234, 0.189, 0.154, 0.139 e 0.129 mm**. O último repaso vai no sentido do corte principal e remata na cara do contorno. Se a cabeceira, a tecnoloxía preseleccionada, o número de pasadas ou os desprazamentos son distintos, pare e non corte. Ra é o valor solicitado; só un corte físico permite medir a superficie.

CamCraft rexeita AGIE_BERCO_RA035 para outros espesores da peza en bruto, unha abertura de matriz, un tronzado aberto, un grupo de punzóns e un círculo ou unha forma de pista DXF. Non se escribe ningún ficheiro. Use AGIE_QN2 para eses traballos.

Execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` nun directorio `FINE20` novo.

### Solicitar Cobra Cut D 0.25 mm para un punzón de 40 mm

Para un punzón de polígono pechado en aceiro para matrices de traballo en frío de 40 mm, pode usar fío Cobra Cut D 0.25 mm. Engada unha condición de máquina montada coa función **rough** (desbaste), un diámetro de fío de **0.25 mm** e unha folgura de previsualización de **0.005 mm**, e selecciónea no campo de condición de Wire Contour. Cada condición solicita o seu propio nome de calidade:

| Condición | Calidade | Solicitude | Pasadas | Desprazamentos en mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tres opcións desactivadas | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tres opcións desactivadas | 3 | 0.245, 0.165, 0.140 |

Tanto a peza como a tarefa fixan o fío **Cobra Cut D 0.25**. O traballo mantén a separación de 1 mm. CamCraft usa o primeiro desprazamento da calidade para as súas comprobacións da distancia de seguridade no desbaste. Os desprazamentos proceden de dous traballos sintéticos fóra de liña. Son valores de movemento; só unha peza física permite medir a superficie. Antes de asignar TECCUT, comprobe que o control mostra Cobra Cut D 0.25, a calidade solicitada e o número de pasadas. Se algún difire, pare e non corte.

CamCraft rexeita AGIE_COBRA_RA030 e AGIE_COBRA_RA070 para outros espesores da peza en bruto, unha abertura de matriz, un tronzado aberto, un grupo de punzóns e un círculo ou unha forma de pista DXF. Non se escribe ningún ficheiro.

## Probar o punzón sintético

Desde a raíz do proxecto, execute o script fornecido cunha compilación local da CLI de escritorio de CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

O script importa un punzón rectangular orixinal de 40 × 20 × 20 mm, colócao nunha peza en bruto de 80 × 60 × 20 mm e fixa o punto de enfiado en X−30 Y0. A súa chamada ao posprocesador selecciona o corte de separación con `options: {separationLengthMm: 1.0}`. A parte superior da peza en bruto é Z0 no traballo. O directorio `PUNCH40` contén o contorno nominal en `PUNCH40.ISO`, a súa referencia de importación en `PUNCH40.SBR` e a peza, o punto onde comeza a traxectoria e a calidade solicitada en `PUNCH40.SBL`. Rexéitanse os destinos que xa existen. Edite o nome de saída do script para crear outro traballo.

Para unha entrada oblicua, execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` cun destino `POLY20` novo. Este punzón pentagonal ten unha cara de entrada inclinada 3:4. O seu orificio de enfiado en X−20.5 Y6 achégase a X−12.5 Y0 perpendicularmente ao centro desa cara.

Execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` para unha cara de entrada 7:10. O traballo `SLOPE20` mantén o orificio perforado en X−20.5 Y6. A súa entrada perpendicular queda entre coordenadas ISO de cinco decimais. CamCraft pode mover a entrada ata 0.00001 mm cara ao refugo conservando o movemento de entrada, o espazo para a separación e a distancia de seguridade da pasada de desbaste. Os dous traballos ábrense con cero pasos de erosión, igual que o traballo rectangular.

Execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` para unha entalladura reentrante de 20 mm de ancho e 1 mm de profundidade. O traballo `NOTCH20` entra en X−20 Y0 desde o orificio en X−30 Y0. O vértice nominal da entalladura está en X0 Y9. O traballo ábrese con cero pasos de erosión, igual que os demais traballos.

Execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` para unha abertura de matriz. O script selecciona o bordo superior completo dunha placa de 60 × 60 × 20 mm nunha peza en bruto de 70 × 70 × 20 mm. A abertura de 38 lados ten paredes rectas en X±12.5 e extremos semicirculares facetados. O traballo `DIE20` entra na parede en X−12.5 Y0 desde o orificio en X−5.5 Y0. Ábrese con cero pasos de erosión. O seu script de amarre é o do punzón, co lado da matriz.

## Agrupar punzóns capturados

Use un só amarre cunha peza en bruto de 20 mm e de dous a nove punzóns completos modelados. Cree unha operación **Wire Contour** para cada punzón. Seleccione o modelo do punzón, o lado do fío **Punch** e a mesma ferramenta de fío e condición **AGIE_QN2** para todos eles. Dea a cada operación o seu propio orificio de enfiado e confirme a captura por separado para cada punzón. Cada modelo debe ser o punzón dunha operación. Rexéitase outro modelo, un debuxo colocado, unha abertura de matriz, un tronzado aberto ou unha décima operación.

Manteña unha franxa libre ao longo de X ou Y entre as áreas de corte completas de cada par de punzóns, tamén entre dous punzóns que non sexan consecutivos no programa. A área de cada punzón inclúe o sólido, o orificio de enfiado, o movemento de entrada de 3 mm, a esquina de desbaste máis afastada segundo os valores da fila de 20 mm e o raio do fío de 0.125 mm. CamCraft rexeita o traballo cando dúas áreas non están separadas, e a mensaxe indica os nomes das dúas tarefas. Esta comprobación pode rexeitar algunhas disposicións aniñadas ou en diagonal que son seguras.

Escolla un nome de traballo novo de ata sete letras e díxitos. O posprocesador engade un díxito ao nome para cada obxecto ISO, por exemplo `PAIR201.ISO` e `PAIR202.ISO`. O único SBR enumera todos os obxectos ISO, e o único SBL ten un grupo coas tarefas `CUT1`, `CUT2` e así sucesivamente na orde do programa. Todas as tarefas usan a orixe da peza en bruto e a única calidade solicitada. Cada tarefa ábrese con cero pasos de erosión. Asigne TECCUT a cada tarefa. Na previsualización do control, comprobe a secuencia de perfil e separación e o orificio de enfiado de cada tarefa. O control pode completar as pasadas de perfil de todos os punzóns antes de comezar os seus cortes de separación.

Execute o exemplo orixinal desde a raíz do repositorio:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

O punzón rectangular da esquerda comeza en X-30 Y0. O punzón de cinco lados da dereita comeza en X1 Y0. Copie xuntos os catro ficheiros do directorio `PAIR20`.

O exemplo de tres punzóns escribe un traballo `TRIO20` de cinco ficheiros. O exemplo de grella coloca nove punzóns rectangulares cun paso de 32 mm nunha peza en bruto de 120 × 100 × 20 mm e escribe once ficheiros no directorio `NINE20`. Cada punzón comeza 13 mm á esquerda do seu centro.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Posprocesar un tronzado aberto recto

Use aceiro para matrices de traballo en frío de 20 mm, Berco Cut 0.25 mm e AGIE_QN2. Modele o sólido que se conserva como un único prisma de altura completa. Seleccione a aresta de parede recta paralela a X ou Y que chega a caras opostas da peza en bruto rectangular. En **Geometry**, escolla **Left** ou **Right** de modo que a largura do corte quede no lado do refugo segundo se percorre a cadea seleccionada. Desmarque **Start hole stated**. O posprocesador de AgieVision prolonga cada extremo do corte nominal 4 mm fóra do material, no baleiro. Usa unha aproximación perpendicular independente en cada extremo.

Suxeite con bridas as dúas pezas resultantes de forma independente. Manteña as bridas afastadas de toda a traxectoria do fío, das prolongacións de 4 mm e das dúas aproximacións de 3 mm. A pasada de desbaste separa o recorte antes de outros tres repasos. Cun colector como única suxeición, o recorte pode moverse. Centre a peza en bruto nos puntos medios dos cursos X e Y instalados. En **Passes**, confirme **Both pieces clamped through all passes** e **Stock centered in installed XY travel**. O posprocesador comproba as prolongacións no baleiro, os puntos de aproximación, a orixe de traballo e o espazo ocupado polo fío fronte ao percorrido centrado de 350 × 250 mm. Usa o desprazamento de desbaste da fila de 20 mm (0.245 mm) máis o raio do fío de 0.125 mm. Use unha distancia de seguridade de saída de 3.6 mm ou menos.

Escolla **Agie Wire EDM (AgieVision)**, poña **Separation cut length (mm)** a cero e escolla un directorio de saída novo. O control numérico alterna o sentido do percorrido a través da peza en pasadas sucesivas. Despois de TECCUT, as catro pasadas da fila de 20 mm teñen desprazamentos de 0.245, 0.155, 0.140 e 0.134 mm cara ao refugo. Revise a comprobación formal e as catro pasadas de corte representadas antes de mecanizar.

Execute calquera dos dous exemplos orixinais desde a raíz do repositorio:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Os exemplos seleccionan lados opostos dunha peza en bruto sintética de 80 × 60 × 20 mm. Cada un escribe un traballo de AgieVision, chamado `LOWER20` ou `UPPER20`. Cada traballo ábrese con cero pasos de erosión e sen corte de separación. O traballo esquerdo ten o lado `c_left` e o traballo dereito ten `c_right`. O punto de entrada `stp1` e o punto de saída `stp2` están 4 mm máis alá de caras opostas da peza en bruto e 3 mm cara ao lado do refugo respecto da liña. Asigne no control a fila TECCUT correspondente antes da comprobación formal.

## Punzón a partir dun círculo ou dunha forma de pista DXF

Cree unha peza en bruto prismática de 20 mm de espesor, importe un perfil DXF e colóqueo na cara superior da peza en bruto. Cree un punzón **Wire Contour** vertical coa peza liberada retida. En **Geometry**, seleccione a cadea pechada do contorno do punzón. A cadea ten que ser un `CIRCLE` de DXF, ou unha forma de pista composta por dúas liñas rectas e dúas entidades `ARC` semicirculares tanxentes co mesmo raio. Os lados rectos teñen que medir polo menos 6 mm de longo. O resto da xeometría do debuxo ten que quedar fóra do corte.

O xerador e as leis do fío usan un polígono que envolve cada arco verdadeiro cunha marxe de 0.000025 mm como máximo. O obxecto ISO de AgieVision ten os arcos nominais: bloques `G03` cos centros exactos dos arcos como valores incrementais `I` e `J`. O control aplica o seu propio desprazamento do fío. O script de amarre é o do punzón modelado.

O traballo de AgieVision ten estes límites:

- A forma de pista ten lados rectos paralelos a X ou Y. Coloque o burato de enfiado polo menos 3 mm por fóra dun lado recto, con polo menos 3 mm dese lado a cada banda da entrada perpendicular.
- O círculo ten un raio de 6 a 15 mm. Coloque o burato de enfiado sobre un raio horizontal ou vertical, polo menos 3 mm máis alá do círculo. O obxecto ISO comeza nese punto do círculo e ten dous semicírculos. O control aplica a separación de 1 mm ao longo do círculo.
- Os centros, o raio e os extremos dos arcos teñen que estar na grella ISO de cinco decimais.
- A peza en bruto ten que ter polo menos 0.4 mm máis alá de cada punto extremo dos arcos, e o burato completo ten que estar dentro da peza en bruto. O resto do debuxo ten que quedar fóra da mesma área.

Rexéitanse as aberturas de matriz con arcos, outras alturas da peza en bruto e os grupos. Execute os exemplos orixinais desde a raíz do repositorio, cada un cun destino novo:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

O traballo `RACE20` ten unha forma de pista R10, movida e xirada 90 graos, cos centros dos seus extremos semicirculares en X−6 Y1 e X10 Y1. O traballo `CIRCLE20` ten un círculo R10 co burato en X−17 Y0. O traballo `NORTH15` ten un círculo R15 co burato en X0 Y22.

## Punzón a partir dun lazo DXF convexo de liñas e arcos tanxentes

Unha cadea DXF pechada de entidades `LINE` e `ARC` que non sexa un círculo nin unha forma de pista tamén pode ser un punzón. Seleccione a cadea como no caso dunha forma de pista. Aplícanse estas condicións:

- Cada unión ten que ser tanxente, e o lazo ten que ser convexo: cada arco xira en sentido antihorario arredor do punzón, 180 graos como máximo. Os arcos poden ter raios diferentes entre si, de 0.5 a 20 mm.
- O lazo ten polo menos un lado recto e 128 segmentos como máximo.
- Polo menos un lado recto é paralelo a X ou Y. Coloque o burato de enfiado polo menos 3 mm por fóra dese lado, con polo menos 3 mm dese lado a cada banda da entrada perpendicular. Os outros lados poden ser oblicuos.
- Todas as unións e os centros dos arcos teñen que estar na grella ISO de cinco decimais. O posprocesador comproba en unidades da grella o raio exacto ao cadrado nos dous extremos de cada arco e a dirección tanxente en cada unión.
- A peza en bruto ten que ter polo menos 0.4 mm máis alá de cada punto extremo do lazo, e o burato completo ten que estar dentro da peza en bruto. O resto do debuxo ten que quedar fóra da mesma área.

O xerador e as leis do fío usan un polígono de ata 2,048 (dous mil corenta e oito) vértices que envolve cada arco verdadeiro cunha marxe de 0.000025 mm como máximo. O obxecto ISO de AgieVision conserva cada punto final nominal e cada centro de arco. O control aplica o seu propio desprazamento do fío a cada arco e a cada recta.

Execute os exemplos orixinais desde a raíz do repositorio, cada un cun destino novo:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

O traballo `ROUND20` ten catro arcos de esquina con raios alternos de 6 e 4 mm, e o burato en X0 Y−21. O traballo `THREEARC` ten tres arcos de R5 que abranguen uns 143.13, 126.87 e 90 graos, un lado recto oblicuo e o burato en X12 Y−12.

## Abertura de matriz a partir dunha cadea DXF de liñas e arcos

Unha cadea DXF pechada de entidades `LINE` e `ARC` pode ser unha abertura de matriz nunha placa de 20 mm. A abertura pode ser entrante: partes da placa poden sobresaír cara ao seu interior. Defina o lado do fío como **Die**, seleccione a cadea como no caso dun punzón, coloque o burato de enfiado dentro da abertura e active **Freed piece captured**. Aplícanse estas condicións:

- Cada arco únese tanxencialmente cos seus veciños. Só dúas paredes rectas poden atoparse nunha esquina viva.
- Acéptase unha esquina viva onde a placa sobresae cara ao interior da abertura: o control fai xirar o fío arredor dela. Unha esquina interior viva da placa non é válida se o desprazamento de desbaste (0.245 mm) deixa máis de 0.002 mm no vértice. Use alí un arredondamento.
- Un arco que xira en sentido antihorario na abertura percorrida en sentido antihorario (un arredondamento interior da placa) ten que ter un raio maior que o desprazamento de desbaste, 0.245 mm. O control non rexeita un arco menor: omite ese arco en cada pasada cuxo desprazamento sexa maior, e fai o corte cunha esquina viva. CamCraft si o rexeita. Todos os arcos teñen raios de 0.5 a 20 mm.
- As paredes que non son veciñas mantéñense separadas por máis de dous desprazamentos de desbaste máis a esquina de desbaste máis longa, arredor de 1 a 1.2 mm.
- Polo menos unha parede recta é paralela a X ou Y. Coloque o burato dentro da abertura, a polo menos 3 mm desa parede, con polo menos 3 mm da parede a cada banda da entrada perpendicular. O burato completo de 2 mm está a máis de 1 mm de todas as paredes, e o movemento de entrada recto mantense a máis de 0.4 mm de todas as demais paredes. CamCraft fai a entrada na parede máis próxima que cumpra isto.
- Todas as unións e os centros dos arcos teñen que estar na grella ISO de cinco decimais, con raios ao cadrado iguais nos dous extremos de cada arco. O control move o centro dun arco cuxos raios difiren lixeiramente e non debuxa ningunha traxectoria cando difiren máis.
- Deixe polo menos 0.4 mm de placa entre cada parede e punto extremo de arco da abertura e o bordo da peza en bruto. O resto da xeometría do debuxo non pode tocar a abertura nin entrar nela.

O obxecto ISO enumera a abertura nominal en sentido antihorario desde a entrada con bloques `G01`, `G02` e `G03` e centros incrementais `I`/`J`. O script de amarre é o amarre da matriz (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

O traballo `REENT20` ten esquinas R2, un dente con dúas puntas vivas na parede dereita, unha lingüeta cunha punta redonda R4 na parede superior e o burato en X0 Y−7. Nunha copia sen conexión do software do control, o traballo importouse con cero pasos, tomou a fila de TECCUT para 20 mm e superou FORMALCHECK. O gráfico mostrou a pasada de desbaste dentro da abertura, un arco concéntrico para cada arredondamento, un xiro redondo en cada punta do dente e a separación de 1 mm antes da entrada.

## Abrir o traballo en Agie Control

Manteña xuntos todos os ficheiros do directorio do traballo. Un grupo de punzóns ten un obxecto ISO para cada traballo: impórteos todos. No xestor de ficheiros do control, abra **Imp/exp** e importe o obxecto ISO en **ISO Sys**. Despois importe o SBL en **SBL Sys**, mantendo o SBR correspondente a carón do SBL. Na lista de pezas escolla **New workpiece → Script Files**, seleccione o SBL importado e confirme con **OK**.

Seleccione a peza recén creada. Despois dunha importación repetida, unha peza anterior pode conservar os seus pasos de mecanizado. Faga corresponder a xeometría ISO e o burato de enfiado do novo traballo co amarre. Comprobe que o novo traballo mostra **[0]**. Neste punto, **FORMALCHECK** debería indicar que a tecnoloxía está sen definir.

1. Abra **Work Details** no novo traballo. Verifique o aceiro **0001**, o fío **Berco Cut 0.25**, a altura da peza en bruto que seleccionou (**15**, **20**, **40** ou **80 mm** para un punzón, **20 mm** para unha matriz) e a calidade efectiva do traballo. Os valores solicitados para **CCB030** son **Ra 0.30**, **Te 1.50** e **Tkm 1.00**, con tres opcións desactivadas. Para **CCB035**, a Ra solicitada é **0.35** e a opción de velocidade está activada. Comprobe as dúas opcións que mostra o control. Unha calidade residente co mesmo nome pode conter valores distintos.
2. Se algún valor visible é distinto, use **Quality → Define** neste traballo para seleccionar os valores solicitados. Confirme os axustes efectivos antes de continuar.
3. Abra **Technology**, seleccione **TECCUT** e escolla **Assign** na fila correspondente. Inspeccione os pasos xerados. Os desprazamentos de desbaste e de repaso teñen que coincidir coa fila do espesor da peza en bruto seleccionado en [Desprazamentos QN2 segundo o espesor da peza en bruto](#qn2-offsets-by-stock-thickness), nesa orde. A revisión do posprocesador indica os mesmos catro desprazamentos. Para **CCB035**, comprobe no seu lugar o nome da tecnoloxía e os cinco desprazamentos en **Solicitar Ra 0.35 µm para un punzón de 20 mm**. Unha placa de matriz e un tronzado aberto sempre teñen 20 mm de espesor, polo que usan a fila de 20 mm. Para unha peza en bruto de 20 mm, os desprazamentos son **0.245, 0.155, 0.140 e 0.134 mm**.
4. Execute **FORMALCHECK**. Revise os erros e os avisos. Garde a peza e execute **GRAFICHECK**. Comprobe a referencia XY instalada e o percorrido, a aproximación desde o furado e a compensación: por fóra nun punzón, por dentro na abertura dunha matriz. Verifique a sección de separación de 1 mm, a secuencia das pasadas de repaso e o apoio para a liberación do punzón ou do retallo. CamCraft non ordena unha pausa manual antes do corte da sección de separación.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=gl&commit=485ba2026fa8702e87091060be95f53cab10e857) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=gl&commit=485ba2026fa8702e87091060be95f53cab10e857).
