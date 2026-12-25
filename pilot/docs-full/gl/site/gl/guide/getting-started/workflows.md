+++
title = "Fluxos de traballo habituais"
description = "Receitas de tarefas, desde o planeado dun bloque ata volver posprocesar para outra máquina."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Receitas breves de como facer as cousas, unha por tarefa. Non son unha referencia: cada unha ten unha ligazón á páxina que explica a pantalla a fondo. Todas as receitas rematan igual: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** e despois {{ <icon name="act-post" /> }} **Post**, que, se algo non é seguro, se nega a continuar e indica o nome do elemento en cuestión (vexa [Como ler un rexeitamento](@/guide/reference/refusals.md)). Que o posprocesamento remate sen erros non é unha garantía; lea o programa e faga unha proba en baleiro ([Posprocesamento](@/guide/check-and-post/posting.md)).

As receitas usan unha peza de exemplo: `testdata/models/Milling-test.step` no repositorio, un pequeno modelo STEP. Calquera peza STEP súa funciona igual.

Todas as receitas comezan do mesmo xeito: {{ <icon name="folder-open" /> }} **Model** para importar a peza, {{ <icon name="tree-stock" /> }} **Stock** para describir o bloque, {{ <icon name="tree-wcs" /> }} **Origin** para situar o cero peza, {{ <icon name="tools" /> }} **Tools** > **New tool…** para crear as ferramentas de corte ([Primeira execución](@/guide/getting-started/first-run.md)).

## Planeado da parte superior da peza en bruto

1. Na páxina **Stock** escolla Box e use **Fit to Models** para que o bloque cubra a peza. Fit to Models aplica primeiro o eixe, a forma, a posición e o xiro da peza en bruto que deixou en borrador na páxina, así que non precisa premer en Apply antes. Cada cara da caixa ten a súa propia sobremedida: dea á parte superior o material adicional que queira eliminar co planeado.
2. Cree unha fresa plana ou de planeado en **Tools** > **New tool…**, máis grande que o ancho de pasada que queira.
3. Engada **Face** na lapela **2D**. Fai o corte desde a parte superior da peza en bruto ata a parte superior da peza, en pasos de 0.5 mm. Para cambiar isto, use **Cut Z** e, en **Levels**, **Stepdown** en **Heights**. En **Passes**, estableza **Stepover (Y spacing)**.
4. Prema en **Generate** e despois en **Simulate**: a ferramenta debe limpar toda a parte superior da peza en bruto. **Deviate** mostra o material que quede.

Máis información: [Operacións](@/guide/operations/_index.md).

## Poñer un bloque en escuadra en dous amarres

1. Prepare o primeiro lado como se indica arriba: **Face**, despois **Contour** arredor do exterior, deixando o material que queira conservar para a pasada final.
2. Setup > **Setups** > **New setup**, con **Carry stock and WCS over** marcado. O novo amarre parte dunha copia da peza en bruto e do cero peza do primeiro.
3. Volva situar a peza en bruto e o cero peza para describir o bloque envorcado (a páxina Settings do amarre ten o aliñamento, incluídos envorcados como **Flip over X**).
4. Na páxina Settings do novo amarre, estableza como orixe da peza en bruto o que deixa o primeiro amarre, para que a verificación vexa o bloque xa planeado e perfilado.
5. Engada **Face** ata o espesor final. **Generate**, **Simulate**.
6. **Post** escribe o programa de cada amarre. CamCraft rexeita unha peza en bruto trasladada que non pode verificar, por exemplo entre amarres en máquinas distintas.

Máis información: [Amarres](@/guide/set-up/setups.md).

## Caixeado e contorneado dunha peza 2D

1. Importe o modelo STEP e defina a peza en bruto como se indica arriba.
2. Engada **Pocket** na lapela **2D**. En **Geometry**, escolla a cara do fondo do caixeado ou o seu bucle na xanela gráfica (un clic selecciona a cara enteira).
3. En **Heights** estableza **Bottom Z** no fondo do caixeado e estableza **Stepdown** en **Levels**. En **Passes** estableza **Stepover** e **Stock to leave** para que o desbaste deixe material para unha pasada de acabado.
4. Prema en **Generate**. Engada un segundo **Pocket** ou un **Contour** sobre a mesma xeometría con **Stock to leave** a cero para a pasada de acabado, e **Contour** arredor do exterior do mesmo xeito. Para un acabado de parede cunha soa ferramenta, tamén pode activar **Finish in this operation** en **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** e **Spring passes**) en lugar de engadir unha segunda operación; manteña unha operación de desbaste e outra de acabado separadas sempre que precise unha ferramenta diferente, unha estratexia de entrada diferente ou unha pasada de acabado de **Pocket** separada.
5. **Simulate** e **Deviate**; os botóns **Frame gouge** e **Frame rest** levan a vista aos peores puntos.

## Tradeado e roscado con macho dun patrón de furados

1. Engada **Drill** na lapela **Drill**. Prema en **Detect holes** para atopar os furados do modelo, ou escolla os furados vostede: prema en **Pick holes** na lapela Geometry, despois prema na parede ou na aresta redonda dun furado na vista para engadilo, e prema nun furado da lista para quitalo. Cada selección é un paso de desfacer. Os clics funcionan no modo de selección predeterminado, Models, e o segundo clic dun dobre clic non volve quitar o furado. Prema en **Stop picking holes** cando remate. As operacións Bore (mandrinado) e Thread (rosca) teñen o mesmo botón; a través de MCP, `add_picked_hole` e `remove_picked_hole` fan o mesmo.
2. Escolla o ciclo (**Cycle**): punteado, tradeado, tradeado por pasos con retroceso, tradeado profundo ou roscado con macho. Para o tradeado por pasos con retroceso, estableza **Peck depth**.
3. Engada unha operación por ferramenta: primeiro unha broca de puntear, despois a broca e despois un macho (ou unha operación **Thread** na lapela **2D** para fresar a rosca).
4. **Generate** en cada unha, **Simulate** e **Post**. O roscado ríxido require unha máquina que declare que o admite; unha máquina sen el é rexeitada e a mensaxe indica o seu nome.

## Chafrán e rebarbado de arestas

1. Engada **Chamfer** na lapela **2D** para as arestas que escolla, ou **Deburr** na lapela **3D** para matar todas as arestas.
2. Use unha ferramenta de chafrán ou unha fresa esférica pequena; defina o seu tamaño en **Tools**.
3. **Generate** e despois **Deviate** para comprobar o matado das arestas respecto do modelo.

## Desbaste e acabado 3D dunha superficie

1. Engada **Adaptive** na lapela **2D** ou unha estratexia de desbaste 3D en **3D Pocket**, con **Stock to leave** en **Passes** para o acabado.
2. Engada **3D Finish** e escolla unha estratexia (pasadas paralelas, crista entre pasadas, contornos a altura Z constante, pasada de acabado en esquinas interiores e outras). Use unha fresa esférica.
3. Para o mecanizado do material restante, use o axuste **Rest roughing** na operación de desbaste para que traballe sobre o que deixou a operación anterior.
4. **Generate** en cada unha, **Simulate**, **Deviate**: busque primeiro cortes non desexados na peza e, en segundo lugar, material restante.

## Tornear unha peza sinxela nun torno

1. Prema no botón do modo de máquina ao lado das lapelas da cinta e escolla **Turning**. A cinta inclúe agora a lapela **Turn**.
2. Defina a peza en bruto como un cilindro e o cero peza no prato ou na cara.
3. Engada **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** e **Part**, nesa orde, cada unha coa súa propia ferramenta.
4. **Generate** en cada unha por orde, **Simulate** e despois **Post** co posprocesador Fanuc Lathe.

## Corte dunha peza de chapa

Nun router: siga a guía completa en [A súa primeira peza en router](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, esquina `G54`, `Drill`, `2D Pocket` e `2D Contour` con pontes de suxeición — **Tab count**, **Tab width** e **Tab height** en **Passes** — ademais de notas para routers de taller con control RichAuto DSP A11).

Nunha mesa de plasma: prema no botón do modo de máquina e escolla **Plasma cutting**, engada un **Plasma Profile** e estableza **Compensation** e **Direction** na súa páxina. Cree a ferramenta de soprete con **Kerf width**; **Pierce height** está na páxina da operación.

**Simulate** e **Post** como de costume.

## Volver posprocesar un traballo para outra máquina

1. Abra a páxina **Machine** do amarre e **Load machine (.mch)**, ou escolla outra máquina, e despois escolla o seu posprocesador na páxina **Post**.
2. Rexenere as operacións desactualizadas (**Regenerate all stale**, ou **Generate** en cada unha).
3. **Post**. Lea o que se rexeita: un rexeitamento por un límite da máquina indica o nome do eixe ou do axuste e o límite. Corrixa o amarre, non o límite.

## Usar a biblioteca de ferramentas

**Tools** pode exportar unha biblioteca (**Export library…**) e **Import library…** volve lela, de xeito que as ferramentas se reutilizan entre traballos.

## Gardar unha disposición de paneis

Abra **View > Panels > Panel setups...** despois de dispoñer os paneis. Introduza un nome e escolla **Save current setup**. Escolla **Load** ao lado dunha disposición gardada para restaurala, ou **Delete** para eliminala. **Reset layout** volve á disposición predeterminada.

A disposición gardada conserva os paneis abertos, os tamaños dos paneis divididos, a orde das lapelas, as lapelas activas, os paneis contraídos e as posicións das xanelas flotantes.

Non precisa unha configuración gardada para que os paneis queden onde os puxo. Cando CamCraft se pecha, conserva a disposición dese momento, e o seguinte inicio ábrese con ela: un panel Properties que moveu á esquerda, debaixo do Browser, segue alí. **Open with the panels as they were at the last close** está activado de forma predeterminada. Desactíveo para comezar coa disposición predeterminada. Un restablecemento (**Reset layout**, ou **Reset to default** nesta xanela) antes de pechar dá a disposición predeterminada no seguinte inicio. Se non se pode ler a disposición do último peche, úsase a última configuración que gardou ou cargou, ou en caso contrario a disposición predeterminada, e a liña de estado di por que.

As configuracións de paneis son axustes da aplicación gardados en `panel-setups.json`, separados do proxecto. Cargar unha disposición cambia o estado da vista e non entra no historial de desfacer.

## Aínda non

A importación dunha biblioteca de ferramentas doutro sistema e un modo de máquina para router (as pontes de suxeición funcionan hoxe nun Contour de fresadora) non se describen aquí porque aínda non están en `main`.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
