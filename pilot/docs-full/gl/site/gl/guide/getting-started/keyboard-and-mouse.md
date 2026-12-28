+++
title = "Teclado e rato"
description = "Todos os atallos de teclado e xestos do punteiro, para Windows, Linux e macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina enumera as teclas e os xestos do punteiro que CamCraft ten asignados hoxe. Cada fila comprobouse co código. As teclas usan a tecla de ordes da plataforma: Ctrl en Windows e Linux, Cmd en macOS. Onde unha fila di **Control**, a tecla é a tecla Control física en todas as plataformas, non Cmd. Todo o que non está nunha táboa está en [Aínda sen asignar](#not-bound-yet).

## Ficheiro e edición

| Acción | Windows/Linux | macOS |
|---|---|---|
| Novo documento | Ctrl+N | Cmd+N |
| Abrir un modelo | Ctrl+I | Cmd+I |
| Abrir un proxecto | Ctrl+O | Cmd+O |
| Gardar | Ctrl+S | Cmd+S |
| Gardar como | Ctrl+Shift+S | Cmd+Shift+S |
| Posprocesar o programa | Ctrl+P | Cmd+P |
| Saír | Ctrl+Q | Cmd+Q (o Quit do menú da aplicación fai o mesmo) |
| Desfacer | Ctrl+Z | Cmd+Z |
| Refacer | Ctrl+Y ou Ctrl+Shift+Y | Cmd+Y ou Cmd+Shift+Y |
| Copiar a operación seleccionada | Ctrl+C | Cmd+C |
| Pegar a operación copiada | Ctrl+V | Cmd+V |
| Eliminar o elemento seleccionado | Delete | Fn+Delete (a tecla de suprimir cara adiante; non comprobado no hardware) |
| Confirmar un valor escrito (campos de parámetros e de límite de facetas STEP) | Enter | Enter (Return) |

Novo, abrir, gardar, posprocesar, saír, copiar, pegar e eliminar non fan nada mentres un campo de texto ten o teclado, de modo que unha letra escrita nunca abre un diálogo. Desfacer e refacer funcionan en todas partes.

As teclas que cambian o documento detrás dunha xanela (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P e I) tampouco fan nada mentres está aberta unha xanela de biblioteca, de editor, de axustes ou de solicitude, como a biblioteca de ferramentas, e a liña de estado di que xanela retén a tecla; as teclas de File (New, Open, Save, Post, Quit) seguen funcionando.

## Xanelas e preguntas

Escape pecha a xanela superior dunha pila: **Tips**, **Keyboard shortcuts**, **Panel setups**, a entrada **Set API key** e xanelas similares. Unha pulsación pecha unha xanela, nunca a que está debaixo, e Escape agarda mentres hai unha pregunta aberta. Pechar a entrada **Set API key** non garda nada.

Enter nunca responde a unha pregunta que pide unha decisión. En **Unsaved changes**, prema **Save**, **Don't Save** ou **Cancel**; na pregunta de sobrescritura, prema **Save As**, **Overwrite** ou **Cancel**. Escape e o botón de pechar son **Cancel**.

## Operacións

| Acción | Windows/Linux | macOS |
|---|---|---|
| Xerar a operación seleccionada | Ctrl+G | Cmd+G |
| Simular | Ctrl+M | Cmd+M |
| Buscar ordes (fóra dun campo de texto) | S | S |

## Vista

| Acción | Windows/Linux | macOS |
|---|---|---|
| Encadrar toda a escena | F | F |
| Cambiar entre perspectiva e ortográfica | P | P |
| Xirar a vista 15 graos | Teclas de frecha: Esquerda, Dereita, Arriba ou Abaixo | Igual |
| Xirar a vista 90 graos | Shift cunha tecla de frecha | Igual |
| Achegar ou afastar cun factor de 1.25, arredor do centro da vista | PageUp ou PageDown | Igual |
| Medir elementos: activar ou pechar (fóra dun campo de texto) | I | I |
| Aumentar a escala da interface | Ctrl+Plus ou Ctrl+Equals | Cmd+Plus ou Cmd+Equals |
| Reducir a escala da interface | Ctrl+Minus | Cmd+Minus |
| Restablecer a escala da interface | Ctrl+0 | Cmd+0 |

## Rato na área de visualización

| Acción | Windows/Linux | macOS |
|---|---|---|
| Orbitar | Arrastrar co botón esquerdo (tras superar un percorrido de 4 px), ou arrastrar co botón central | Igual. Para arrastrar co botón central cómpre ter un botón central |
| Desprazar | Arrastrar co botón dereito | Igual |
| Zoom | Roda do rato por liñas ou por páxinas, cara ao cursor (vexa máis abaixo os axustes da roda) | Igual |
| Seleccionar (escoller un modelo, ou unha cara, aresta ou vértice neses modos) | Clic esquerdo sen arrastrar | Clic esquerdo sen arrastrar |
| Saltar a unha vista estándar desde o compás de vistas | Clic esquerdo no extremo dun eixe (faga clic nel outra vez para o lado oposto) | Igual |
| Encadrar todo desde o compás de vistas | Clic esquerdo en **Home** | Igual |
| Orbitar desde o compás de vistas | Arrastrar sobre o compás | Igual |

Os axustes da roda están en **Settings > Navigation**, debaixo da asignación do rato:

- **Reverse zoom direction**: desactivado de forma predeterminada. Inverte o zoom coa roda, co xesto de beliscar e ao arrastrar. **SolidWorks** actívao cando escolle esa asignación.
- **Zoom to the cursor**: activado de forma predeterminada. Desactivado, o zoom faise arredor do centro da vista.
- **Mouse wheel zoom speed**: 1.00x de forma predeterminada, de 0.25x a 4.00x. Aplica esta escala a cada paso da roda.
- **Smooth wheel zoom**: activado de forma predeterminada. Desactivado, cada paso da roda aplícase nun só fotograma.

As teclas de frecha e as teclas PageUp e PageDown só actúan cando o punteiro está sobre a vista, ningún campo nin control ten o foco do teclado e non hai ningún menú nin xanela emerxente aberta. Unha simulación en reprodución reserva para si as teclas de frecha. Unha simulación aberta reserva para si PageUp e PageDown.

As filas Orbitar e Desprazar son a asignación do rato propia de CamCraft, a predeterminada. Para cambiar o que fan os botóns central e dereito, abra **Settings > Navigation** e escolla un **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD ou HFSS. A lista é a mesma que a de SolidCraft, de modo que os dous programas poden usar a mesma asignación. A liña de debaixo da lista indica o que fai o rato, e a liña de axuda da vista segue a asignación. Arrastrar co botón esquerdo orbita en todas as asignacións, a non ser que a asignación lle dea a ese arrastre outra acción con Shift ou Alt premidas. A elección gárdase para vostede, non no proxecto.

Os botóns Orbit, Pan e Zoom deixan activada unha ferramenta para un **rato físico**. A ferramenta apodérase do arrastre do rato con calquera dos seus botóns. Os xestos de toque directo e de panel táctil de precisión non usan esta ferramenta de rato activada.

Un clic simple nun espazo baleiro no modo de modelo anula a selección. Un clic dereito na área de visualización non abre ningún menú; inicia o arrastre dereito da asignación do rato (de forma predeterminada, un desprazamento da vista), polo que un clic dereito sen movemento non fai nada.

## Pantalla táctil e panel táctil

Nunha pantalla táctil, un toque selecciona e arrastrar cun dedo orbita, como fai o botón esquerdo. Dous dedos desprazan a vista, e o xesto de beliscar fai zoom arredor do centro do xesto. Un xesto táctil conserva a vista ata que se levanta o último dedo, polo que levantar un dedo nunca inicia por erro unha órbita nin unha selección.

Nun panel táctil de precisión de Windows, un movemento con dous dedos despraza a vista, e o xesto de beliscar fai zoom cara ao punteiro. A roda do rato segue facendo zoom, como antes.

Mentres un xesto está en curso, a liña de axuda da vista mostra os controis de pantalla táctil ou de panel táctil en lugar dos do rato ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom" (táctil: tocar para seleccionar · un dedo para orbitar · dous dedos para desprazar · beliscar para o zoom)). Estes movementos só cambian a vista: non son pasos que se poidan desfacer.

Unha ferramenta de rato activada non cambia estas accións de pantalla táctil e panel táctil. Unha roda de rato que chega como desprazamento por liñas ou por páxinas conserva a acción de zoom do rato. O toque directo controla a entrada mentres haxa dedos na pantalla, polo que un desprazamento sintetizado non pode engadir un segundo desprazamento da vista nin un segundo zoom.

## Mover e rotar na barra da área de visualización

Cos tiradores de Move ou Rotate activos, manteña premida **Shift** mentres arrastra un tirador para axustalo ao paso **Snap** da barra. O paso inicial de movemento é de 1 mm; o paso inicial de rotación é de 90 graos. Cambie Snap segundo o traballo. As distancias de movemento usan as unidades que mostra o documento; os ángulos usan graos.

Para un valor escrito, escolla X, Y ou Z na barra da área de visualización, introduza unha distancia ou un ángulo con signo e despois prema **Enter** ou escolla **Set**. Se están visibles os dous xogos de tiradores, escolla primeiro **Move value** ou **Rotate value**. O valor é un movemento ou un xiro relativo, non unha coordenada absoluta. Unha entrada válida usa o mesmo comando, que se pode desfacer, que o arrastre dun tirador. Unha entrada non válida ou non finita rexéitase sen mover a peza.

## Teclas modificadoras de selección

As seleccións na área de visualización engádense á xeometría da operación aberta nos modos de caras, arestas e vértices. Un clic simple substitúe as seleccións.

| Acción | Windows/Linux | macOS |
|---|---|---|
| Substituír as seleccións por esta | Clic | Clic |
| Engadir unha cara, un vértice ou unha aresta ás seleccións | Ctrl+clic ou Shift+clic | Cmd+clic ou Shift+clic |
| Engadir unha aresta, ou quitala se xa está seleccionada (modo de arestas) | Ctrl+clic ou Shift+clic | Cmd+clic ou Shift+clic |
| Seleccionar todo o bucle de cara sobre o que está a aresta (modo de arestas) | Dobre clic na aresta | Dobre clic na aresta |
| Seleccionar un só segmento de malla en lugar de toda a cadea (modo de arestas, límites) | Alt+clic | Option+clic |
| Quitar unha aresta das seleccións | Ctrl+clic ou Shift+clic na aresta seleccionada | Cmd+clic ou Shift+clic na aresta seleccionada |

Estes son os xestos de selección de SolidCraft.

Nun límite, Ctrl ou Shift (Cmd ou Shift en macOS) activa ou desactiva unha selección, un dobre clic nunha aresta pecha as seleccións arredor do seu bucle de cara, e Alt toma un só segmento, coas mesmas teclas que arriba. Un dobre clic nunha cara toma as caras tanxentes. Facer clic con Ctrl, Cmd ou Shift nunha cara ou nun vértice que xa está seleccionado quítao da selección, igual que cunha aresta.

En macOS, a tecla modificadora de selección é Cmd (a tecla de comando da plataforma), de modo que Control queda libre para a súa función de clic secundario.

## Seleccionar caras ou arestas cun recadro

Abra unha operación e escolla o modo de selección de caras ou de arestas. Manteña premida Ctrl ou Shift (Cmd ou Shift en macOS) e arrastre co botón esquerdo para engadir elementos á súa xeometría. Nunha asignación do rato compartida con SolidCraft (todas agás a propia de CamCraft e OpenSCAD), un arrastre esquerdo simple sobre un espazo baleiro tamén debuxa o recadro, e o botón esquerdo non move ningunha cámara, como en SolidCraft. Na asignación propia de CamCraft, un arrastre esquerdo simple orbita. Este xesto non está dispoñible mentres estea activo outro selector de xeometría: mentres a selección dun punto Start/Exit ou calquera outro selector estea recollendo datos, un arrastre non debuxa un recadro e nunca substitúe a xeometría de mecanizado da operación.

Arrastre cara á dereita para seleccionar os elementos que estean por completo dentro do recadro. Arrastre cara á esquerda para seleccionar os elementos que estean dentro del ou que o toquen. Os elementos ocultos quedan excluídos a non ser que **Pick through** estea activado. A selección engade un paso que se pode desfacer.

## Menús do clic dereito

| Acción | Windows/Linux | macOS |
|---|---|---|
| Operación no navegador: o seu menú (accións e a lista para cambiar o tipo) | Clic dereito na fila | Control+clic ou clic con dous dedos |
| Modelo no navegador: usalo ou deixar de usalo como útil de suxeición | Clic dereito na fila | Igual |
| A fila de operacións (Operations) dun amarre: Paste | Clic dereito na fila | Igual |
| Un botón de operación da cinta: fixalo ou soltalo | Clic dereito no botón | Igual |
| Unha liña de mensaxe de erro nunha páxina ou nun diálogo: Copy message | Clic dereito na liña | Igual |

## Lectores de pantalla e orde dos campos

Cada campo de entrada das páxinas de operación ten un nome accesible para os lectores de pantalla: a etiqueta da súa fila. Os campos dunha páxina de operación seguen a orde de campos das teclas Tab e Enter. Isto inclúe o número de pontes de suxeición e o ángulo de conicidade no corte con fío, os vectores e as voltas de orbitado da electroerosión por penetración, as condicións de EDM, o número de pasadas ao rebarbar e a carga óptima.

Nun panel Properties estreito, por exemplo a 1280 x 720, o botón **Set** do límite de facetas STEP e o botón **Edit** da lista de ferramentas do amarre seguen ao alcance.

<a id="not-bound-yet"></a>

## Aínda sen asignar

Hoxe, o seguinte non ten asignada ningunha tecla nin acción do rato na aplicación:

- Ctrl coas teclas de frecha para desprazar a vista.
- Un atallo para Paths e Deviate, ou para os comandos do grupo Setup (Setup, Stock, Origin, Tools: amarre, peza en bruto, orixe e ferramentas).
- Seleccionar todo (Cmd+A ou Ctrl+A) fóra dun campo de texto.
- Na asignación do rato predeterminada: desprazar a vista arrastrando con Ctrl, Shift ou Alt, ou só co botón central. Outras asignacións teñen estas accións.
- Escape ou Enter no editor de máquinas e no editor de forma de ferramenta. Ambos conteñen un borrador que vostede escribe, polo que ningunha tecla o aplica nin o descarta: use **Apply**, **Revert to mounted** ou o botón de pechar.
- Un clic central sen arrastrar (non fai nada).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
