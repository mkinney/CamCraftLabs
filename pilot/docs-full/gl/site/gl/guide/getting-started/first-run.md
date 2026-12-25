+++
title = "Primeiro uso"
description = "A xanela, a cinta e unha primeira traxectoria da ferramenta."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Probalo primeiro no navegador

Cando a versión publicada deste sitio ten unha versión para navegador, [CamCraft no navegador](@/app.md) ábrea sen necesidade de instalar nada (precisa un navegador con WebGL2: un Chrome, Firefox, Edge ou Safari actual), para que poida explorar a xanela descrita a continuación; se non a ten, esa páxina indícao, e a páxina principal di cal dos dous casos é. A versión para navegador abre un modelo ou un proxecto co selector de ficheiros do navegador. Save e Save As descargan o proxecto. Post descarga o programa cando Output está configurado como un único programa combinado; a opción dun ficheiro para cada operación é rexeitada. A folla de procesos, a lista de ferramentas, o STL da peza en bruto mecanizada e a exportación da biblioteca de ferramentas tamén se descargan como ficheiros. Os comandos de ficheiro que precisan un cartafol ou un selector que o navegador aínda non ten (ficheiros recentes, ficheiros de temas, ficheiros de útiles de suxeición e a biblioteca de útiles de suxeición, e algunhas exportacións como o ficheiro de inspección de Agie, o DXF de perfil e os ficheiros de portaferramentas) aparecen en gris, ou son rexeitados co motivo indicado na liña de estado. Para traballo real, instale unha [compilación de escritorio](@/guide/getting-started/install.md).

## A xanela

Os atallos desta páxina escríbense con Ctrl. En macOS, prema Cmd no seu lugar (Cmd+N, Cmd+O, etcétera): alí CamCraft asócialles a tecla de comando.

- **A barra de aplicación** é a franxa escura na parte máis alta. Á esquerda ten o nome CamCraft e os menús **File**, **Edit**, **View**, **Operations**, **Window** e **Help**; despois, as accións rápidas **Save**, **Undo** e **Redo**, o botón **Home** (a páxina de inicio, máis abaixo) e unha lapela para o documento aberto cun botón de peche. Á dereita están **Donate**, **Feedback**, **Help** e **Settings**. Cada menú constrúese a partir da mesma táboa de comandos que a cinta, polo que un comando está só nun menú, e unha fila que abre un diálogo remata en "…". **Operations** contén Setups, Stock e Origin, un submenú para cada sección de operacións, Generate, e Simulate, Paths e Deviate. **View** ten o submenú **Panels** (mostrar ou agochar os paneis do navegador, de propiedades, de máquinas e de AI Chat, disposicións de paneis, restablecer a disposición) e o submenú **Theme** (os temas, **Browse…** e os modos de visión da cor). Cando a xanela é demasiado estreita, os menús que non caben pasan a un menú **More**.
- **A cinta** é unha tarxeta situada baixo a barra de aplicación. As súas lapelas seguen a orde do traballo: **Setup**, unha lapela para cada sección de operacións que a máquina pode executar, **Simulate** e **Post**. Unha máquina de fresado ten Setup, 2D, 3D, Drill, Multi-axis, Simulate e Post; un torno ten Setup, Drill, Turn, Simulate e Post. Ao abrir unha operación selecciónase a lapela da súa sección. Cada grupo ten o seu nome debaixo dos botóns (na lapela Setup, File, Setup, Edit e View; nunha lapela de sección, Create, Toolpath, Inspect e Output; en Simulate, Playback, Stock e View; en Post, Output e File). Prema o nome dun grupo para abrir un menú con todos os comandos do grupo. Nunha xanela de polo menos 800 puntos de altura, os botóns levan etiquetas; nunha xanela máis baixa, a fila mostra só iconas, e a indicación emerxente de cada botón di cal é o seu comando. Nunha xanela estreita, os botóns fanse máis estreitos, despois un grupo prégase nun só botón e logo pasa ao menú **»** ao final da fila; non se elimina ningún comando. As teclas Left e Right desprázanse entre as lapelas.
  - **Setup:** o grupo File ten {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importar un modelo, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (un proxecto, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) e **Save As** (Ctrl+Shift+S). O grupo Setup ten {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (o cero peza) e {{ <icon name="tools" /> }} **Tools**. O grupo Edit ten **Undo** (Ctrl+Z) e **Redo** (Ctrl+Y). O grupo View ten **Panels** e **Theme**. **Panels** mostra ou agocha Browser, Properties, Machines e AI Chat. **Panel setups...** garda as disposicións de paneis; **Reset layout** restaura a disposición predeterminada.
  - **O modo de máquina** (fresado, torneadura, fresado-torneadura) é un botón situado á esquerda da fila de lapelas. Prémao e despois prema unha fila para cambiar de espazo de traballo.
  - **As lapelas de operacións** dependen do modo de máquina. O fresado ten **2D**, **3D**, **Drill** e **Multi-axis**; un torno ten **Turn**. O grupo Create enumera as operacións. Prema co botón dereito nunha operación para fixala (ata catro fixadas). O grupo Toolpath ten {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) e **Delete**. Inspect ten {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) e {{ <icon name="act-frame-all" /> }} **Frame** (F). Output ten **Post** (Ctrl+P).
  - Unha lapela de sección mostra as súas operacións nunha fila. Se a lapela é demasiado estreita, as últimas préganse detrás dunha entrada **More** que as enumera todas. Unha operación en gris explica o motivo na súa indicación emerxente.
  - **Simulate:** reproduza a traxectoria da ferramenta con **Simulate**, compare a peza en bruto mecanizada con **Deviate**, mostre **Paths** ou use **Frame** para encadrar a escena.
  - **Post:** {{ <icon name="act-post" /> }} **Post** escribe o programa; **Save** e **Save As** gardan o proxecto.
  - **Search commands** é o campo situado no extremo dereito da fila de lapelas. Prema **S** (cando ningún campo de texto teña o teclado) ou prema no campo, escriba parte dun nome, dunha lapela, dun grupo ou dunha ruta de menú, e prema Enter ou prema nunha fila para executar o comando, estea na lapela que estea. Un comando que non se pode executar neste momento aparece en gris.
  - **Fold** prega a cinta ata a súa fila de lapelas, de xeito que a vista gaña a fila de comandos; **Open** recupéraa. CamCraft conserva a elección para o seguinte inicio.
- **O navegador** enumera o documento: os modelos {{ <icon name="tree-part" /> }}, os amarres {{ <icon name="tree-setup" /> }} coa súa peza en bruto {{ <icon name="tree-stock" /> }}, a máquina {{ <icon name="tree-machine" /> }}, o posprocesador {{ <icon name="act-post" /> }}, os útiles de suxeición {{ <icon name="tree-fixture" /> }} e as ferramentas {{ <icon name="tools" /> }}, e as operacións {{ <icon name="tree-op-group" /> }}.
  - Cada fila de operación ten unha palabra de estado: **current**, **never** (aínda non xerada), **stale**, **review**, **refused** (o posprocesador rexéitaa) ou **blocked**. Unha fila sen incidencias ou con avisos mostra a súa palabra ao final da fila; unha fila stale ou review, ou unha con avisos, leva ademais unha marca de aviso. Unha fila refused ou blocked, ou unha cuxa xeración fallou, leva unha marca de erro e un botón "Show ... in Issues" (co nome da operación) no lugar da palabra. O botón abre a tarxeta Issues na súa fila, onde se indica o motivo. O texto emerxente comeza coa palabra de estado e o tipo de operación, e contén os avisos da fila.
  - As filas préganse coas súas frechas, e o ollo dunha fila ocúltaa ou amósaa. O botón de opción dunha fila de amarre convérteo no amarre activo. Arrastre unha operación para cambiar a orde do programa: se a solta no 30 por cento superior dunha fila, colócase antes desa fila, e se a solta no resto, colócase despois.
  - O teclado funciona na árbore: as teclas de frecha percorren as filas, Left e Right pregan e despregan, Enter abre unha fila como o fai un clic, e F2 cambia o nome dun grupo de modelos.
  - As ferramentas do documento corresponden á xanela **Tool library** (a cela Tools da cinta ou o menú View deste navegador): esta lista todas as ferramentas e permite abrir, editar e eliminar cada unha. Debaixo dun amarre, **Tools in this setup** lista as ferramentas que usan as operacións do amarre, cos seus números de ferramenta.
  - A fila Machine indica **not set** cun signo de aviso cando o amarre non ten máquina; un clic abre a páxina da máquina.
  - Mentres o programa non ten ningunha operación, unha indicación ao pé do navegador di "Setup first: machine, stock and work zero, then the operations in program order." (primeiro o amarre: máquina, peza en bruto e cero peza; despois as operacións na orde do programa).
  - O mesmo estado, o número de avisos e o número de rexeitamentos do posprocesador amósanse na banda Properties, nas pílulas, na fila do navegador e na liña de estado. Unha operación que o posprocesador rexeita nunca indica "OK" nin "up to date" (ao día).
- **O panel de propiedades** amosa a páxina do que teña seleccionado. Para unha ferramenta, amosa os axustes desa ferramenta; a exploración da biblioteca de ferramentas faise na xanela separada **Tool library** (consulte [Ferramentas](@/guide/set-up/tools.md)).
- **A área de visualización** amosa o modelo, a peza en bruto, as traxectorias da ferramenta e a simulación. É o espazo que as tarxetas do navegador e das propiedades deixan libre, e debúxase por debaixo delas. Non ten barra de lapelas.
- **As mensaxes** amósanse como pequenos avisos na parte inferior dereita da área de visualización. Unha mensaxe ordinaria desaparece aos poucos segundos; un rexeitamento ou un aviso permanece ata que o peche. Un posprocesado rexeitado e unha importación fallada tamén permanecen na tarxeta **Issues**.
- **A franxa de estado** da parte inferior amosa tres etiquetas á dereita: as **unidades**, o **traslado de orixe** que usa o posprocesador do amarre (por exemplo G54, ou `preset 1` nun posprocesador Heidenhain) e o **posprocesador**. Pase o punteiro sobre unha etiqueta para ler o que é. A franxa non amosa o número de operacións. **Regenerate all stale** execútase en segundo plano cunha tarxeta de progreso e **Cancel**, e a xanela pódese seguir usando.

### Tarxetas, pregado e pílulas

O navegador, o panel de propiedades e os demais paneis son tarxetas con esquinas redondeadas, un pequeno espazo entre elas e unha sombra suave. O espazo de traballo funciona sobre o sistema de paneis de SolidCraft: pode abrir, pechar, pregar, redimensionar, apilar e deixar flotante unha tarxeta, e gardar a disposición como unha configuración de paneis (**View > Panels**). As configuracións de paneis gardadas por unha versión anterior convértense ao cargalas. Unha configuración que non se pode converter rexéitase indicando o seu nome e mantense a disposición predeterminada; a carga nunca reescribe o ficheiro gardado, polo que unha versión anterior aínda pode lelo.

Pregue unha tarxeta lateral e permanece no seu sitio como a súa franxa de cabeceira: a asa de arrastre, o título co seu estado en forma de texto e unha frecha para despregar, na parte superior da súa columna e co ancho da tarxeta aberta. O resto da columna pasa á vista. Un clic na frecha volve abrir a tarxeta no mesmo sitio e co mesmo tamaño. Un clic ou un arrastre sobre unha franxa pregada non selecciona nin orbita na vista. O pregado é un estado da vista: non é un comando e non engade nada a Undo.

### Na área de visualización

- **A pílula Display** na parte inferior central é a barra de ferramentas da área de visualización. Contén **Display** e, de xeito predeterminado, os controis de vista: as vistas frontal, superior, dereita e isométrica, orbitar, desprazar, zoom e axustar todo. As traxectorias da ferramenta e o conmutador do modo de arames non están na barra predeterminada. Amose as traxectorias da ferramenta con **Paths** no grupo Inspect da cinta, e escolla o aspecto de arames no menú Display, en **Display mode**. Pode volver poñer os dous botóns na barra. Faga clic dereito na barra de ferramentas, ou abra **Settings > Viewport toolbar**, para engadir un botón (outras vistas, proxección, traxectorias da ferramenta, arames, Generate, Simulate, Post), quitar un, mover un á esquerda ou á dereita, ou restaurar os botóns predeterminados. A barra admite ata 12 botóns. A elección gárdase para o usuario, non no proxecto. As outras ferramentas (Move, Rotate, selección a través, Orbit, Pan, Zoom, eixes globais, proxección) están no menú Display, no grupo **Tools** na parte superior. Nunha vista estreita a pílula redúcese só ao botón Display, e o seu menú lista os botóns da barra de ferramentas como filas. Permanece visible ata unha vista de 128 puntos de ancho e 260 puntos de alto; por debaixo diso a vista non amosa nin a pílula nin o compás de vista.
- **Measure features** (unha fila do grupo **Look at** no menú Display, a tecla **I**, ou **Measure** en Search commands) abre o panel **Measure**. A fila está marcada mentres a ferramenta está activa; escóllaa ou prema **I** de novo para pechar a ferramenta. Faga clic nunha cara, unha aresta ou un punto dunha peza, dun útil de suxeición ou da peza en bruto: unha selección le a súa característica (a altura, a área e a normal dunha cara, o diámetro e a profundidade dun burato, a lonxitude dunha aresta, as coordenadas X Y Z dun punto), e unha segunda selección engade dX, dY, dZ, a distancia en liña recta e, para dúas caras planas paralelas, a separación entre elas. As lecturas dánse no WCS do amarre activo (o predeterminado) ou en World, e indican o grao de exactitude da malla do modelo. Medir non cambia nada e non engade ningún paso para desfacer. A través de MCP, `measure` dá as mesmas lecturas.
- **A liña de indicacións** debaixo da pílula nomea a entrada activa. En repouso lista as accións do rato. Un xesto en pantalla táctil amosa o toque, a órbita cun dedo, o desprazamento con dous dedos e o zoom de beliscar. Un xesto en panel táctil de precisión amosa o desprazamento e o zoom de beliscar. A liña tamén nomea o modo de cámara mentres dura un arrastre.
- **A lenda de alturas** na parte superior esquerda lista as alturas da operación aberta, cada unha coa súa cor e o seu valor. Unha altura en Z amósase na vista como un plano. Nunha operación rotativa, unha altura que é un raio amósase como un cilindro transparente arredor do eixe de rotación, e o seu valor comeza por "R".
- **A lenda Move types** na parte superior esquerda lista os tipos de movemento das traxectorias da ferramenta que amosa a vista (avance, penetración, avance rápido), cada un coa cor da súa traxectoria. Aparece cando se amosan as traxectorias e na lapela Simulate. Cédelle o sitio á lenda de alturas mentres o grupo Heights dunha operación está aberto, de modo que as dúas tarxetas nunca aparecen xuntas.
- **As frechas de dirección** sobre unha traxectoria son pequenas frechas recheas nunha segunda cor (verde azulado na área de visualización escura). O seu tamaño mantense aproximadamente igual en calquera nivel de zoom, e unha traxectoria longa ten unha soa frecha para un tramo longo de avance.
- **O compás de vista** na parte superior dereita da vista ten seis puntas de eixe. Faga clic nunha punta para mirar ao longo dese eixe; faga clic nela de novo para mirar desde o lado oposto. **Home** encadra toda a escena, e un arrastre sobre o compás orbita a vista. A vista isométrica é o botón **Iso** da barra de ferramentas. Un rótulo debaixo do compás nomea o traslado de orixe activo e a vista.
- **A vista predeterminada** mira desde o lado do operador, desde diante e desde arriba (+X, -Y, +Z).
- A **WCS page** indica, no texto emerxente dun botón de xiro de cuarto de volta atenuado, por que está atenuado. As filas Flip X, Flip Y e Flip Z teñen aspecto de botóns.

### Aspecto e contraste

A interface usa a paleta de SolidCraft, os tipos de letra IBM Plex e a súa regra de contraste: nos temas integrados, o texto principal ten un contraste de polo menos 4.5:1 e as etiquetas secundarias de polo menos 3:1. A lapela da operación aberta e os botóns principais activados usan un recheo de realce máis escuro para que as súas etiquetas cumpran esa regra. A pílula **Donate** é un control normal da barra da aplicación, no ton da propia barra, para que **Generate** siga sendo a única acción principal. Os avisos, os erros e as confirmacións de éxito conservan as súas propias cores. As xanelas, os diálogos e os menús teñen un bordo fino, esquinas máis redondeadas e unha sombra, e os controis de formulario (caixas de verificación, botóns, listas despregables, campos numéricos) son os do kit; un campo numérico que abandone sen escribir nel conserva o seu valor exacto.

Pase o punteiro sobre calquera botón da cinta para ler o que fai. Unha operación atenuada indica o motivo no seu texto emerxente, por exemplo "No tool yet - add one (Setup > Tools)" (aínda non hai ferramenta: engada unha) ou "No stock yet - set up stock first (Setup > Stock)" (aínda non hai peza en bruto: configure primeiro a peza en bruto).

Todos os atallos de teclado e xestos do rato, para Windows, Linux e macOS, están na páxina [Teclado e rato](@/guide/getting-started/keyboard-and-mouse.md).

### A páxina de inicio

Cando inicia CamCraft sen indicar ningún ficheiro, volve abrir o proxecto que estaba aberto no último peche correcto se **Reopen the last project at start** está activado (Settings > Appearance). En caso contrario, mostra a páxina de inicio no lugar dos paneis. A páxina lista os seus proxectos recentes, os máis novos primeiro. Prema nun proxecto para abrilo. Un ficheiro de proxecto que xa non está no seu sitio aparece en gris e marcado como **(missing)**; pase o punteiro por riba para ver onde estaba. A páxina tamén ten **Open project…**, **New project** e **Back to the project**.

O botón **Home** da barra da aplicación mostra de novo a páxina en calquera momento. Prémao outra vez, ou escolla **Back to the project**, para volver ao seu documento. A páxina péchase soa cando cambia o documento, por exemplo cando se abre un proxecto. Ao abrir un proxecto desde a páxina, primeiro pregúntaselle se ten cambios sen gardar, como en calquera apertura de proxecto. A cinta mostra o número de versión cando hai sitio.

### Abrir un proxecto de exemplo

Un paquete de distribución inclúe proxectos de exemplo nun cartafol `examples` xunto ao programa. Escolla {{ <icon name="file-import" /> }} **Open** no grupo File da lapela **Setup**, despois **Open example**, e seleccione un proxecto. A lista mostra os ficheiros de proxecto (`.cc` e `.camproj`) dese cartafol por orde de nome. Se o cartafol non contén ningún, a entrada di **No example projects**. A entrada non aparece cando falta o cartafol nin na versión para navegador. Ao abrir un exemplo, primeiro pregúntaselle se ten cambios sen gardar, como en calquera apertura de proxecto.

### Abrir un ficheiro desde a liña de ordes

O executable de escritorio acepta un ficheiro na liña de ordes:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Un ficheiro de modelo impórtase; un ficheiro de proxecto ábrese. A ruta pode ir acompañada de opcións. Un ficheiro ilexible, unha extensión descoñecida ou varias rutas de ficheiro producen unha mensaxe de estado `open refused` e deixan un proxecto baleiro. Consulte [Liña de ordes](@/guide/automate/cli.md#open-a-file-in-the-window) para ver as extensións admitidas e a diferenza coa ferramenta sen interface gráfica. Unha apertura sen interface gráfica dun proxecto cuxo ficheiro de modelo ligado cambiou desde a última vez que se gardou abre igualmente o proxecto: o ficheiro modificado impórtase de novo, e a apertura non conta como fallada.

### O que ve despois de abrir un documento

Ao abrir un documento, a cámara encádrase sobre a peza e a peza en bruto abertas, de xeito que ao orbitar xírase arredor da peza e non arredor do punto de mira da vista anterior. Prema F para volver encadrar en calquera momento. Nun torno, a área de visualización coloca o eixe do fuso de esquerda a dereita co carro transversal cara arriba (unha máquina que fresa e tornea, é dicir, un torno con ferramentas rotativas con motor, conserva a vista de fresado). Isto só cambia a vista, non o cero peza nin o programa posprocesado.

### Avisos de actualización

A aplicación de escritorio comproba GitHub Releases ao iniciarse, como máximo unha vez cada 24 horas. Cando atopa unha versión máis nova, aparece **Update available: vX.Y.Z** na cinta. Selecciónea para abrir as notas da versión no seu navegador. Para desactivar as comprobacións ao inicio, desmarque **Check for updates** en **Settings**.

### Acerca de

**Settings** ten unha sección **Acerca de**: que é CamCraft, as ligazóns do responsable do mantemento e do repositorio, **Version**, **Build time** e **Source commit** da compilación, ligazóns aos avisos de terceiros e á licenza de CamCraft, e unha lista **Contributors** de nomes de usuario públicos de GitHub. A lista gárdase na compilación e móstrase sen conexión; unha compilación que non a ten indícao. Non se listan os bots, o responsable do mantemento nin os nomes de usuario da lista de exclusión voluntaria. CamCraft é independente de Autodesk, propietaria da marca rexistrada HSMWorks.

### Temas e lectores de pantalla

A cinta, os títulos dos seus grupos, as lapelas das operacións e a árbore do navegador toman os seus tamaños e cores do tema, de modo que o texto e os símbolos se len con claridade tanto en Horizon Day como en Teal Night. As filas do navegador, os seus botóns de ollo e as filas do menú contextual teñen etiquetas de accesibilidade, para que un lector de pantalla ou unha proba automatizada poidan nomealos.

A lista de temas da páxina **Appearance** de **Settings** ten primeiro **Dark** e **Light**, e despois os temas incorporados co aspecto de SolidCraft, como Nord, Gruvbox, Tokyo Night e SolidCraft 95. As listas curtas de temas (**View > Theme** e o botón de tema da cinta) rematan en **More themes…**, que abre esa páxina. Un tema cambia as xanelas, os menús e os paneis; a vista 3D conserva o fondo de Dark ou Light, polo que as traxectorias da ferramenta, os movementos e os avisos se len igual en todos os temas. **Browse…** carga un ficheiro de tema no formato propio de CamCraft ou no formato de temas de SolidCraft. Un tema que o modo de visión da cor activo non pode ler rexéitase ao escollelo, cunha mensaxe que o nomea ("theme not selected: ..."), e non cambia nada.

### Ancho de liña e suavizado de bordos

Abra **Settings** na barra da aplicación e despois seleccione **Graphics** para axustar como debuxa a área de visualización:

- **Line width** (1, 1.5, 2 ou 3 pt; 1.5 é o predeterminado) fixa o ancho das traxectorias da ferramenta, os planos de altura, os contornos e os eixos. Estas liñas teñen sempre os bordos suaves.
- **Anti-aliasing** (Off, 2x ou 4x; 4x é o predeterminado) suaviza os bordos dos modelos e da peza en bruto. 4x é o que máis memoria gráfica usa; redúzao nun chip gráfico integrado lento. Un valor que o dispositivo gráfico non ofrece móstrase, pero non se pode escoller.

As dúas opcións consérvanse para o seguinte inicio.

A xanela **Settings** ten unha lista de páxinas á esquerda e un campo de busca que atopa un axuste en calquera páxina. Unha escolla vese de inmediato, pero só se garda cando preme **Apply** ou **OK**. **Cancel**, ou Esc, desfai todos os cambios. **Restore page defaults** devolve a páxina aberta aos seus valores predeterminados. Os axustes non están no historial de desfacer.

## A tarxeta Issues

A **Issues card** é a xanela de información e erros que está debaixo da vista. É unha tarxeta do contedor de paneis como as demais, polo que pode ancorala, pregala e deixala flotante. Nunha disposición nova comeza pechada, e unha tarxeta pechada móstrase como unha pílula. A súa fila de lapelas ten tres lapelas: **Issues**, co número de incidencias abertas; **Jobs**, co número de xeracións en curso e en espera; e **Comprobacións (Checks)**. A tarxeta ábrese en Issues.

### Issues

A lapela Issues ten unha fila por cada incidencia aberta. Cada fila é unha ficha de informe: o seu título é a causa nunha frase, o subtítulo é a palabra do seu nivel (failed, stale, review ou note), e ten un botón de corrección. Despregue unha fila para ver os detalles; **Copy details** copia a causa completa, e a causa tamén está no texto emerxente da fila. O botón **Report** da tarxeta abre a xanela para informar dun problema. O seu botón **Delete** non elimina nada: unha incidencia desaparece cando se corrixe a súa causa, e así o di a liña de estado. As filas falladas van primeiro, e o número da lapela conta todas as filas.

| A causa | O botón | Que fai |
|---|---|---|
| A ferramenta non é axeitada para a operación | **Choose tool** | Abre a páxina da operación na súa fila Tool (ferramenta) |
| O posprocesador rexeita a operación | **Show warnings** | Abre a páxina da operación |
| A última xeración da operación fallou (un estado Failed gardado, consulte [Como ler un rexeitamento](@/guide/reference/refusals.md)) | **Regenerate** | Xera de novo a operación, como fai o seu botón Generate |
| Hai unha xanela **Post refused** aberta | **Show refusal** | Trae esa xanela ao primeiro plano |
| A traxectoria da ferramenta está desactualizada | **Regenerate** | Xera de novo a operación, como fai o seu botón Generate |
| A operación ten avisos que ler | **Show warnings** | Abre a páxina da operación |
| A operación só ten notas de entrada | **Show warnings** | Abre a páxina da operación |
| Un amarre non ten máquina | **Choose machine** | Abre a páxina Machine dese amarre |

Unha operación que nunca se xerou non ten fila; o navegador móstraa como **never**. As filas len o mesmo estado das operacións que o navegador, a banda Properties e a liña de estado, polo que os catro nunca se contradín. A tarxeta é o único lugar que di o motivo dun fallo: unha xeración fallada abre a tarxeta na súa fila, e a banda e a fila do navegador remiten a ela. Unha fila de rexeitamento permanece despois de que edite o documento, e engade "The document has changed since." A fila desaparece cando un posprocesado remata con éxito, cando pecha a xanela **Post refused**, ou cando abre ou comeza outro documento.

### Jobs

A lapela Jobs ten unha fila para a xeración en curso: a operación, o tempo que leva executándose, canto avanzou (unha porcentaxe, ou un paso cando o xerador non dá ningún total), unha barra e **Cancel**. Cada traballo en espera ten tamén unha fila con **Cancel**. O Cancel dunha fila detén só ese traballo, e a cola continúa; **Cancel generation** na capa superposta á vista segue detendo o traballo en curso e descartando a cola. Debaixo deles, a lapela lista as operacións falladas e rexeitadas (cada unha di "see Issues"), un fallo que ningún estado de operación rexistra, coa súa causa completa, e os últimos finais por xeración completada ou cancelada. A etiqueta da lapela conta por separado as falladas e as rexeitadas, por exemplo "Jobs 0 · 1 failed". Un posprocesado en curso ocupa a primeira fila.

### Comprobacións (Checks)

A lapela Checks ten tres filas: **Collision**, **Machine travel** e **Fixture**. Cada unha indica que a comprobación se superou, fallou ou non se executou. Unha comprobación só se supera cando cada operación ten unha traxectoria de ferramenta actualizada e non se atopou nada; se non, non se executou, e di cantas. Sen máquina, as comprobacións de percorrido e de útil de suxeición non se executaron. A fila Fixture conta os seus corpos. Se non atopa ningunha colisión e omite un corpo, mostra **partly checked** e "Not checked: ghost (no geometry to read)." (sen comprobar: non hai xeometría que ler). Unha comprobación fallada móstrase na etiqueta da lapela ("Checks · 1 failed"). O bloqueo do posprocesador segue aplicándose.

### A píldora Issues

Pregue ou peche a tarxeta e convértese na **Issues pill**, abaixo á esquerda da vista. A píldora di "Issues" e despois un glifo e as contas como texto, por exemplo "1 failed · 1 note". Unha xanela **Post refused** que estea aberta cóntase á parte como "refused", polo que a conta de "failed" é igual ás operacións falladas e rexeitadas da píldora do navegador. Un clic na píldora abre de novo a tarxeta. O botón de pechar da píldora non a borra ("Issues cannot be cleared", os problemas non se poden borrar): os problemas desaparecen cando se corrixen as súas causas.

<a id="a-first-toolpath"></a>

## Unha primeira traxectoria de ferramenta

1. **Importe un modelo.** Prema {{ <icon name="folder-open" /> }} **Model** e escolla un ficheiro STL, OBJ ou STEP. Se unha malla importada ten buratos, a páxina do modelo ten **Repair mesh**, que une os vértices, enche os buratos e informa do que cambiou. As cascas STL e OBJ pechadas coas normais orientadas cara a dentro vólvense cara a fóra ao importalas, para que as súas comprobacións de sólido usen o exterior da peza. Unha casca pechada STEP que ao mallarse queda con paredes que faltan pode cargarse como **Incomplete** para visualizala e preparala. A súa páxina indica o burato; o posprocesador rexeita todas as operacións sobre ela. Volva exportar un modelo correcto ou importe un STL; aumentar o límite de facetas non repara as paredes que faltan.
2. **Defina a peza en bruto.** Prema {{ <icon name="tree-stock" /> }} **Stock**. A peza en bruto é unha caixa, un cilindro ou unha copia dun modelo.
3. **Coloque o cero peza.** Prema {{ <icon name="tree-wcs" /> }} **Origin** para definir o sistema de coordenadas da peza (WCS) no que se escribe o programa.
4. **Engada unha ferramenta.** Prema {{ <icon name="tools" /> }} **Tools** e despois **New tool…**. Encha o tipo e o tamaño da ferramenta de corte e logo escolla **Add tool**. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md) para os portaferramentas, os números de ferramenta e a importación e exportación de bibliotecas `.camtools`.
5. **Engada unha operación.** Escolla unha dun grupo de operacións, por exemplo {{ <icon name="op-face" /> }} **Face** na lapela **2D**. A súa páxina ábrese con lapelas: Geometry, Heights, Passes (pasadas), Lead in / Lead out, Feeds (avances) (e Machine nalgúns tipos). Cada tipo só mostra as lapelas para as que ten axustes.
6. **Xere.** Prema {{ <icon name="act-generate" /> }} **Generate** na parte inferior da páxina. **Apply** aplica os axustes editados sen xerar; **Clear toolpath** elimina a traxectoria pero conserva a operación.
7. **Compróbeo.** Use {{ <icon name="act-simulate" /> }} **Simulate** para reproducir o programa sobre a peza en bruto, e {{ <icon name="tree-stock" /> }} **Deviate** para comparar a peza en bruto mecanizada co modelo.
8. Con {{ <icon name="device-floppy" /> }} **Save** garde o proxecto (`.cc`) e con {{ <icon name="act-post" /> }} [posprocéseo](@/guide/check-and-post/posting.md).

Máis tarefas: [Fluxos de traballo habituais](@/guide/getting-started/workflows.md).

Primeiras pezas completas, cada unha nunha máquina: [A súa primeira peza en router](@/guide/getting-started/first-router-part.md) (un traballo de router con material en taboleiro) e [A súa primeira peza de 4 eixes](@/guide/getting-started/first-4axis-part.md) (traballo 3+1 indexado nunha Tormach 770MX cun microARC 4). Na mesma máquina, [O seu primeiro programa continuo de 4 eixes](@/guide/getting-started/first-continuous-4axis-part.md) posprocesa e executa en baleiro un programa que xira A durante os movementos de avance.

## Desfacer

Cada cambio no documento é unha orde, polo que Ctrl+Z e Ctrl+Y (Cmd+Z e Cmd+Y en macOS) percorren as importacións, a peza en bruto, as ferramentas, os axustes das operacións e os amarres. Os cambios de tema, o movemento da vista, o paso do punteiro por riba e a posición de reprodución da simulación non forman parte do historial.

Antes de importar un modelo, lea [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md): un ficheiro STL ou OBJ non ten unidade, e un erro de 25.4 veces é doado de pasar por alto.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
