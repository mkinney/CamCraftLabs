+++
title = "Resolución de problemas"
description = "Busque a mensaxe que ve e descubra o que significa e como solucionalo."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Esta páxina está organizada segundo o que vostede ve. Busque a mensaxe (ou o seu comezo; as partes entre parénteses angulares énchense coa súa operación, ferramenta ou números), lea o que significa e despois siga a solución. Para coñecer as regras en que se basean os rexeitamentos, consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

## A aplicación non abre ningunha xanela

### `no GPU adapter could render to this window`

**Significado.** CamCraft debuxa coa tarxeta gráfica, e ningún dos adaptadores que probou puido presentar imaxe na xanela. A mensaxe continúa cunha lista do que se probou e do que se omitiu.

**Causas.** Un controlador gráfico antigo ou ausente; un escritorio remoto ou unha máquina virtual sen GPU; un controlador que só funciona cun dos motores gráficos.

**Solución.**
1. Actualice o controlador gráfico e inicie de novo a aplicación.
2. Escolla un motor gráfico: inicie CamCraft con `--gpu-backend dx12`, `metal`, `vulkan` ou `gl`, ou asigne un deles á variable de contorno `CAMCRAFT_GPU_BACKEND`. A opción da liña de ordes ten prioridade sobre a variable.
3. Se a tarxeta usada non é a correcta, indique a que quere con `--gpu <part of its name>` (ou `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Significado.** O motor gráfico que pediu non é ningún dos catro. CamCraft rexéitao indicando o seu nome, en lugar de escoller outro sen avisar.

**Solución.** Corrixa a ortografía en `--gpu-backend` ou `CAMCRAFT_GPU_BACKEND`. Unha opción sen valor (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) rexéitase do mesmo xeito: indíquelle un.

## O escritorio conxélase ou reiníciase cando se abre CamCraft (Linux, dúas GPU)

**Significado.** Ten máis dunha tarxeta gráfica, e CamCraft debuxou a súa xanela nunha tarxeta dedicada que non ten ningún monitor conectado, mentres que os seus monitores están na outra tarxeta (a miúdo a integrada no procesador). Algúns escritorios Wayland non conseguen recoller a imaxe dunha tarxeta que non controla ningún monitor. Observouse con KDE Plasma 6.8 e unha tarxeta Intel Arc nun ordenador de sobremesa: o escritorio rexistra `Vulkan device lost` e pode fallar, o que pecha todas as xanelas abertas. Outros programas na mesma tarxeta provocan o mesmo, por exemplo `vkcube`, polo que a causa é o escritorio e o controlador gráfico, non CamCraft.

O rexistro (`camcraft.log`) indica que tarxeta se usou. Cando había unha segunda tarxeta dispoñible, contén ademais unha liña que comeza por `gpu: drawing on the discrete`.

**Solución.** Escolla a tarxeta á que están conectados os seus monitores:
1. Inicie CamCraft con `--gpu <part of its name>`, por exemplo `--gpu "UHD Graphics 630"`, ou asigne o mesmo texto a `CAMCRAFT_GPU`. Os nomes están nas liñas `gpu: seen` do rexistro.
2. Ou execúteo a través de X11 en lugar de Wayland, o que mantén a tarxeta dedicada: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## O cálculo na GPU pasa á CPU

O rexistro pode informar de `uncaptured GPU error` ou `GPU compute device lost`. O dispositivo de cálculo compartido queda entón desactivado durante o resto do proceso. CamCraft conserva o motivo do primeiro fallo, rexístrao unha vez e usa a vía da CPU para os cálculos posteriores de corte da peza en bruto. Non volve crear unha e outra vez o dispositivo de cálculo que fallou.

Para iniciar co cálculo na GPU desactivado, defina `CAMCRAFT_GPU_COMPUTE=off` antes de iniciar CamCraft. Isto non selecciona o adaptador que debuxa a xanela. Pasar o cálculo á CPU non permite recuperarse de todos os fallos do controlador gráfico: se a xanela non pode debuxarse, siga os pasos anteriores para a resolución de problemas da xanela. O recurso á CPU non omite a verificación nin garante a seguridade da máquina.

## Posprocesado

Todas estas mensaxes aparecen na xanela **Post refused**; non se escribiu nada no ficheiro.

### `no operations to post`

**Significado.** O documento non ten ningunha operación que escribir.

**Solución.** Engada unha operación, despois xérea e posprocese de novo.

### `no operations to post: every operation is suppressed`

**Significado.** Hai operacións, pero todas están desactivadas, polo que o programa quedaría baleiro.

**Solución.** Reactive as operacións que deban estar no programa.

### `<operation>: no toolpath yet - generate it first`

**Significado.** A operación nunca se xerou, polo que non hai nada que posprocesar.

**Solución.** Seleccione a operación, prema **Generate** e despois posprocese de novo.

### `<operation>: inputs moved since generation - regenerate before posting`

**Significado.** A traxectoria da ferramenta da operación está desactualizada. O modelo, a peza en bruto, a ferramenta, o cero peza ou os axustes propios da operación cambiaron despois de que se xerase. A páxina da operación mostra o mesmo estado como `Stale`, co seu motivo.

**Solución.** Seleccione a operación e prema **Generate**. Para atopar todas as operacións desactualizadas, busque `Stale` nas páxinas das operacións. Unha ferramenta co mesmo nome cargada desde un ficheiro de lista de ferramentas tamén fai que queden desactualizadas as operacións que a usan: rexenéreas.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Significado.** A ferramenta coa que se creou a operación eliminouse, xa non é unha ferramenta ou non pode facer o corte deste tipo de operación (a mensaxe indica o que precisa a operación). Rexenerar non serviría de nada, polo que o posprocesamento se bloquea cunha mensaxe que indica o nome.

**Solución.** Abra a operación, escolla unha ferramenta axeitada na súa lapela Geometry (ou volva engadir a ferramenta) e prema **Generate** de novo.

### `<operation>: tool <n> is not in the library`

**Significado.** O número de ferramenta da operación non está na lista de ferramentas do documento.

**Solución.** Engada a ferramenta, ou escolla outra para a operación, e despois rexenere.

### `post blocked - <operation>: <n> warning(s): ...`

**Significado.** As comprobacións propias da operación atoparon algo inseguro na súa traxectoria da ferramenta. Os movementos sinalados aparecen marcados na vista. As filas seguintes explican os avisos habituais.

**Solución.** Lea os avisos, corrixa o axuste ou a xeometría que indique cada un e rexenere.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Significado.** Ao simular o programa completo detectouse material eliminado da peza, nun número de celas da grella, coa maior profundidade e o lugar onde se produce.

**Causas.** Un material en exceso demasiado pequeno ou negativo; unha ferramenta demasiado grande para unha esquina; a peza en bruto ou o modelo mal colocados un con respecto ao outro; a traxectoria da ferramenta dunha operación anterior que fai un corte na superficie de acabado.

**Solución.**
1. Execute **Simulate** e **Deviate** para ver onde.
2. Corrixa a operación que fai o corte nese lugar (comprobe o seu material en exceso, a ferramenta e as profundidades) e rexenérea.
3. Posprocese de novo.

### `stock sim did not judge this program: ...`

**Significado.** A simulación da peza en bruto non puido comprobar o programa, polo que CamCraft non pode afirmar que sexa seguro. Cando ademais ningunha outra comprobación cobre as operacións, o posprocesamento rexéitase en lugar de aceptarse sen avaliar.

**Solución.** Lea o motivo que aparece despois dos dous puntos. Os motivos típicos son a falta da peza en bruto (consulte máis abaixo a entrada `no stock yet`) ou unha operación sen un resultado actualizado: defina a peza en bruto, rexenere as operacións indicadas e posprocese de novo.

### `<operation> carries no generator-time verify verdict`

**Significado.** A traxectoria da ferramenta da operación xerouse sen a comprobación de seguridade que se executa durante a xeración, polo que nada a avaliou.

**Solución.** Rexenere a operación.

## As operacións quedan desactualizadas despois dunha actualización

Unha versión nova pode corrixir un defecto nun xerador de traxectorias da ferramenta. Cando unha corrección así cambia a traxectoria, cada traxectoria en caché que un proxecto gardou antes da corrección aparece como desactualizada unha vez. Xere de novo esas operacións antes de posprocesar. Así, un movemento antigo erróneo nunca pode posprocesarse sen aviso.

## Avisos de verificar (colisións)

Estes aparecen na páxina da operación e na vista gráfica, e bloquean o posprocesado.

### `shank/holder at move <n> collides with the uncut stock` (ou `... the part or an island`)

**Significado.** O mango da ferramenta ou o portaferramentas entra no material nese movemento: a ferramenta é curta de máis para a profundidade, ou o portaferramentas é ancho de máis para o espazo.

**Solución.** Use unha ferramenta máis longa ou con máis lonxitude saínte (**Tools**, o portaferramentas e a lonxitude da ferramenta), un portaferramentas máis delgado ou unha profundidade de pasada menor, e rexenere.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Significado.** O portaferramentas achégase á peza ou ao material sen cortar a menos da súa distancia de seguridade.

**Solución.** A mesma que arriba: máis lonxitude saínte ou un portaferramentas máis pequeno.

A simulación NC dun programa externo (un programa que CamCraft non xerou) tamén le a ferramenta tal como está montada: a súa lonxitude saínte, o seu rebaixe debuxado e o corpo do seu portaferramentas, avaliados fronte á peza, e non un simple cilindro. Polo tanto, un colar do portaferramentas que golpea a peza nun programa así notifícase como un achado de corpo da simulación, e non se dá por bo en silencio.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Significado.** Un movemento rápido pasaría a través da peza en bruto en vez de por riba dela. O movemento está por debaixo do plano de seguridade, ou está no plano de seguridade e o propio plano está dentro da peza en bruto. No segundo caso, a operación tamén leva a nota `Clearance in stock: ...` coas alturas.

**Solución.** Suba a altura de seguridade na lapela Heights da operación ata a parte superior da peza en bruto ou por riba, e rexenere. Planear a peza en bruto cara abaixo nunha operación anterior non corrixe un plano de seguridade que está dentro da peza en bruto: o primeiro movemento da operación aínda ten que librar a peza en bruto tal como estaba ao comezo (vexa abaixo a entrada sobre o primeiro movemento rápido).

A simulación NC dun programa posprocesado ou externo corta a peza en bruto na orde do programa e avalía cada movemento rápido fronte ao material en bruto que deixan os movementos anteriores, polo que tamén se detecta alí un movemento rápido contra material que aínda non se cortou. Un movemento rápido que a comprobación non puido alcanzar dentro do seu orzamento aparece como "rapid move <n> was not judged (station budget spent)". Iso non é un aprobado.

### `tool meets the part on rapid move <n>`

**Significado.** A ferramenta, o seu mango ou o seu portaferramentas toca a peza acabada nun movemento rápido. O movemento pode ser unha subida ou unha baixada, non só un desprazamento transversal. Esta non é a mensaxe do material en bruto de arriba: o plano de seguridade pode ser correcto. Os diagnósticos mostran os movementos rápidos contra a peza no seu propio grupo, separados dos movementos rápidos contra o material en bruto, cada un co seu número de movemento. MCP `verify` notifica o tipo `rapid_in_part`. Este achado bloquea o posprocesado.

**Solución.** Seleccione na vista gráfica o movemento indicado. Afaste da peza a entrada ou o movemento de unión, suba a altura de retracción ou de seguridade, ou use un conxunto de ferramenta máis curto ou máis delgado. Despois rexenere.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Significado.** Despois dun cambio de ferramenta, a máquina non sabe onde está a ferramenta sobre a mesa. Primeiro sobe ou baixa ata a altura de seguridade, e despois desprázase a esa altura ata o inicio da operación. Ese movemento pode pasar por riba de calquera parte da peza en bruto ou de calquera útil de suxeición. (O posprocesador Haas, en cambio, sobe ata a altura segura da máquina cando o ficheiro de datos da máquina a indica, e baixa no inicio da operación. A comprobación é a mesma.) Aquí a altura de seguridade `Z<h>` é inferior á parte superior da peza en bruto ou dun útil de suxeición (`Z<t>`), polo que o movemento podería chocar contra el. A comprobación le toda a peza en bruto tal como estaba ao comezo e todos os útiles de suxeición do amarre, estean onde estean, porque non se coñece o lugar do que vén a ferramenta. Nunha operación inclinada (3+2), as alturas mídense ao longo da ferramenta inclinada, desde a orixe do plano inclinado.

**Solución.** Suba a altura de seguridade na lapela Heights da operación por riba de `Z<t>`, e rexenere. Isto tamén se aplica a unha operación nun caixeado que unha operación anterior xa cortou: a súa altura de seguridade aínda debe librar a parte superior da peza en bruto tal como estaba ao comezo, e a parte superior de cada útil de suxeición.

O posprocesado e **Verify** volven ler esta comprobación fronte aos útiles de suxeición e á peza en bruto tal como están agora, sen rexenerar. Un útil de suxeición que engada ou suba despois de Generate detéctase ao posprocesar, e un útil de suxeición que afaste do primeiro movemento xa non o retén. Cando esa nova lectura non pode completarse, ou non pode avaliar a mesa da máquina, mantéñense os veredictos do último Generate, e a liña do posprocesado indícao. A páxina da operación mostra o veredicto do último Generate ata que a operación se xere de novo.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Significado.** A mesma comprobación que a da entrada anterior, nunha operación inclinada (3+2). As alturas mídense ao longo da ferramenta inclinada. `<h>` é a altura de seguridade tal como a define a operación, e `<t>` é a esquina máis alta da peza en bruto ou dun útil de suxeición, medida da mesma maneira. A esquina máis alta está no lado que a inclinación eleva, polo que pode estar máis alta que a parte superior da peza en bruto cando a peza en bruto está sen inclinar.

**Solución.** Suba a altura de seguridade na lapela Heights da operación polo menos `<d>` mm, e rexenere.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Significado.** A ferramenta, o portaferramentas ou un movemento rápido golpea unha mordaza, unha brida ou outro útil de suxeición do amarre. A comprobación usa a ferramenta tal como está montada: a lonxitude saínte, o rebaixe debuxado e o corpo do portaferramentas. A simulación NC dun programa posprocesado avalía a mesma forma montada fronte aos útiles de suxeición.

**Solución.** Mova ou redimensione o útil de suxeición na páxina Fixtures do amarre, ou cambie a operación para que se manteña afastada (unha ferramenta máis longa, unha aproximación distinta), e rexenere.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Significado.** O amarre ten suxeición de pezas, e a comprobación dos útiles de suxeición executouse sen a carcasa do fuso, porque o ficheiro de datos da máquina non indica ningún tamaño para ela (ou non hai ningunha máquina montada: a liña di entón "no machine is mounted" (non hai ningunha máquina montada)). Comprobáronse a ferramenta, o mango e o portaferramentas. CamCraft nunca supón un tamaño de carcasa. O informe de verificación e a simulación NC dan ambos esta liña. É unha liña de "non avaliado", non un aprobado.

**Solución.** Indique o diámetro e a lonxitude do corpo do fuso no cabezal da máquina (`body_diameter` e `body_length` no ficheiro `.mch`), ou monte unha máquina que os indique, e volva verificar. Ata entón, comprobe na máquina a distancia de seguridade entre a carcasa do fuso e a suxeición de pezas.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Significado.** O amarre ten suxeición de pezas, e o ficheiro de datos da máquina indica só o nariz do fuso (`body_nose_only: true`). A comprobación dos útiles de suxeición avaliou a ferramenta, o mango, o portaferramentas e o nariz, pero non o cabezal do fuso, máis ancho, que está por riba do nariz. Os ficheiros das Tormach PCNC 770 e PCNC 1100 dan esta liña: Tormach publica o tamaño do nariz, pero non a forma completa do cabezal. É unha liña de "non avaliado", non un aprobado.

**Solución.** Comprobe na máquina a distancia de seguridade entre o cabezal do fuso e os elementos altos de suxeición de pezas. Se coñece a forma do seu cabezal, indique un corpo que o conteña na súa propia copia do ficheiro de datos da máquina e elimine `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Significado.** O verificador Envelope comprobou fronte ao sólido do modelo os movementos de corte en liña recta, coa ferramenta sen inclinar, das fresas cilíndricas planas ou tóricas para detectar cortes non desexados (os movementos en arco ou coa ferramenta inclinada, por precaución, trátanse como cortes non desexados), pero non mediu o material restante para esas fresas. Mídeo para un 3D Finish Waterline coa Stepdown indicada; aínda así, verá alí este aviso cando o modelo teña máis caras das que mostrea a comprobación, ou unha cara orientada cara abaixo dentro dos niveis. MCP `verify` notifica isto como tipo `rest_unjudged`.

**Solución.** Como o material restante sen medir nunca se trata como cero, este aviso retén o posprocesado. Use unha fresa de punta esférica para as operacións de acabado Envelope, ou comprobe o modo da operación e o tipo de ferramenta antes de posprocesar.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Significado.** Un 3D Finish Waterline cunha fresa cilíndrica plana ou tórica deixa material que a fresa non pode alcanzar: colocada para tocar alí o modelo, cortaría nunha cara veciña. A causa habitual é unha esquina interior cun raio menor que o da ferramenta. O número é o maior material restante, medido a partir dos cortes desta operación. MCP `verify` notifica isto como tipo `rest_unformed`.

**Solución.** O aviso retén o posprocesado, mesmo cando unha operación posterior fose mecanizar a esquina. Use unha ferramenta cun raio que non sexa maior que o da esquina.

## Límites da máquina

### `machine <name>: <n> limit problem(s): ...`

**Significado.** O programa pide máis do que a máquina montada indica que pode facer. Cada problema nómbrase. Dous que verá a miúdo:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (ou `below`): a velocidade de xiro do fuso está fóra do intervalo da máquina.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: un movemento pasa do final dun eixe.

**Causas.** O programa está realmente fóra do intervalo da máquina, ou o número do ficheiro de datos da máquina é erróneo.

**Solución.**
1. Para as rpm, cambie a velocidade de xiro do fuso da operación (ou a da ferramenta).
2. Para un percorrido, mova o cero peza ou a peza para que o movemento quede dentro do percorrido, ou escolla outra máquina.
3. Se o número do ficheiro de datos da máquina é incorrecto, corríxao no editor de máquinas consultando o manual da máquina.

## Peza en bruto, amarres e útiles de suxeición

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Significado.** A operación necesita unha peza en bruto para facer os cálculos e o amarre non ten ningunha.

**Solución.** Vaia a Setup > Stock e defina a peza en bruto (consulte [Amarres](@/guide/set-up/setups.md)); despois xere de novo. O diálogo da mordaza di o mesmo con outras palabras: a mordaza suxeita a peza en bruto, non o modelo importado.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Significado.** A mordaza e a peza en bruto solápanse, polo que non se pode colocar a mordaza.

**Solución.** Aparte a mordaza da peza en bruto (ou corrixa o tamaño ou a posición da peza en bruto na páxina Stock) e colóquea de novo.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Significado.** Unha operación 2D Pocket, 2D Adaptive ou 2D Offset con orixe na peza en bruto, arredor de material da peza que se conserva, non pode colocar a fresa en ningún punto da franxa de material en bruto despois de aplicar os axustes de área e o material en exceso. Nunha franxa rectangular entre a peza en bruto e a peza, a mensaxe inclúe `(minimum side width <w>)`; as franxas curvas, cóncavas ou con varias illas omiten ese ancho. Todas as lonxitudes están en unidades do documento.

**Solución.** Use unha ferramenta máis pequena, aumente a marxe da peza en bruto en Setup > Stock, reduza o material en exceso ou, no seu lugar, faga o corte do exterior da peza cun **2D Contour**.

## Ferramentas

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Significado.** Unha ferramenta de torno non ten orientación da plaquiña, polo que CamCraft non pode saber que esquina se toma como referencia ao medir a ferramenta.

**Solución.** Abra a ferramenta no editor de ferramentas e asigne á súa orientación de torno o número de 1 a 9 que corresponda á plaquiña.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Significado.** Non se aceptou o portaferramentas que debuxou, importou ou escolleu na biblioteca. A continuación indícase o motivo. Para un portaferramentas da biblioteca pode ser `a Ø<d> mm shank does not fit - the holder takes <sizes>` ou `there is no holder '<name>' in the holder library`; para un corpo de ferramenta, `the tool body reaches into the flutes`.

**Solución.** Escolla un portaferramentas que admita o mango da ferramenta, ou corrixa o perfil para que comece no extremo do mango, e aplíqueo de novo. A ferramenta conserva o seu cilindro de portaferramentas ata que se acepte un perfil.

## Non se escribe o programa

### `cannot write <path>: <reason>`

**Significado.** Non se puido gardar o programa NC no lugar que escolleu. Non se posprocesou nada.

**Causas.** O cartafol non existe ou é de só lectura, o ficheiro está aberto noutro programa ou o disco está cheo.

**Solución.** Peche o ficheiro no outro sitio onde estea aberto, escolla un cartafol no que poida escribir e posprocese de novo.

### `<operation>: no post resolved for its setup`

**Significado.** O amarre da operación non ten posprocesador.

**Solución.** Abra a páxina Post do amarre e escolla un posprocesador integrado, ou cargue un script de posprocesador `.cps` con **Load post (.cps)**.

## Importación dun modelo

### `file is empty`

**Significado.** O ficheiro que escolleu non ten contido.

**Solución.** Exporte de novo o modelo desde o seu programa CAD e importe o novo ficheiro.

### `corrupt STL: <reason>` (tamén `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Significado.** Non se puido ler o ficheiro no formato que indica a súa extensión. O motivo que vai despois dos dous puntos di onde fallou. Non se importou nada.

**Causas.** Un ficheiro truncado por unha copia ou descarga fallida; un ficheiro ao que se lle cambiou o nome para poñerlle outra extensión; unha exportación que escribiu algo que non é un modelo.

**Solución.** Exporte de novo desde o programa CAD e comprobe que o ficheiro se abre nel.

### `STEP model not meshed: <reason>`

**Significado.** Leuse o ficheiro STEP, pero CamCraft non puido crear unha malla dun corpo que se manteña dentro da tolerancia de importación. O motivo nomea o corpo e o que impediu crear a malla. Non se importou nada: unha malla que está fóra da súa tolerancia nunca se usa para unha traxectoria da ferramenta.

**Causas.** A maioría das veces trátase dun límite do xerador de mallas, non dun defecto do ficheiro. Por exemplo, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` indica que o xerador de mallas deixou de refinar a cara 0 cando os seus triángulos aínda estaban a 0.27 mm da superficie, e a importación necesita 0.005 mm. Outros motivos nomean un corpo que é demasiado grande para a tolerancia, ou unha malla que non pecha.

**Solución.** No caso dunha cara ou unha aresta que quedou `capped`, exporte de novo esa superficie ou curva nunha forma máis simple (por exemplo, como B-spline de grao 3), ou importe un STL da peza. Para os outros motivos, exporte de novo o modelo ou importe un STL.

### Rexeitada a subdivisión dunha curva STEP

**Significado.** Unha aresta ou unha curva de varrido é descontinua, produce puntos non finitos ou supera o límite fixado de avaliacións. A mensaxe nomea a aresta e a casca, ou a cara de varrido. CamCraft detén esa importación en lugar de gastar un tempo sen límite en subdividila.

**Solución.** Repare ou exporte de novo a xeometría de orixe. Un nó de B-spline unido pode ser válido; un salto real non se pode facer seguro cunha tolerancia ampla.

Unha casca que inclúe a mesma cara máis dunha vez rexéitase ao ler a casca, antes de crear a malla de ningunha cara. A mensaxe nomea a cara, por exemplo "face #53 is used twice". Corrixa o modelo de orixe; non amplíe a tolerancia para evitar o erro.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Significado.** É un aviso, non un rexeitamento. Un modelo de superficie (unha folla, non un sólido pechado) ten dúas caras cuxas arestas abertas van unha a carón da outra pero non están unidas: unha fenda dentro da folla. O aviso nomea cada parella de caras unha vez (as oito primeiras e despois "and N more") e a separación máis ancha. A folla impórtase como antes. Nunha folla moi grande aparece no seu lugar "the free edges of the sheet were not checked for gaps between its faces".

**Solución.** Se a fenda é importante para a traxectoria da ferramenta, cosa ou una esas caras no programa CAD e importe de novo o ficheiro.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Significado.** Non se puido crear unha malla pechada dun sólido e CamCraft non puido nomear as caras que quedan abertas. Rexeita a importación en lugar de entregar un modelo cun oco que ningunha mensaxe sinala.

**Solución.** Repare ou exporte de novo o sólido no programa CAD.

### Importación STEP rexeitada por un vértice separado das súas arestas

**Significado.** Despois da reparación, o sólido aínda ten unha separación entre puntos finais maior que o límite de importación. O límite é de 0.001 mm cando o ficheiro non declara ningunha tolerancia; un ficheiro que declara unha recibe esa tolerancia, dentro de 0.001 a 0.01 mm. A mensaxe de rexeitamento indica o límite usado e dá a separación e as coordenadas, en milímetros, do vértice coa maior separación, por exemplo `vertex (40.000000, 40.000000, 60.500000) mm`, para que poida atopalo no programa CAD.

**Solución.** Repare ou exporte de novo o modelo nese vértice.

Algúns ficheiros lense con menos problemas que antes. Un sólido xa non se rexeita cando o núcleo remata unha curva construída sobre unha cara quedando, por un erro de redondeo, curta respecto da súa aresta (unha aresta elíptica de Fusion nun raio de esquina). Para un ficheiro cuxas arestas curvas quedan fóra das súas superficies e que declara unha tolerancia pódese crear a malla unha vez máis cunha tolerancia máis ampla que a solicitada, ata onde o permitan as separacións das súas arestas. Ese modelo ten fidelidade reducida e as comprobacións trátano como tal; un ficheiro do que nin sequera así se pode crear a malla rexéitase, e a mensaxe nomea a tolerancia solicitada. Agora, ao cancelar a lectura dun STEP, esta tamén se detén durante a construción das curvas dunha cara con moitas arestas.

### o modelo '<model>' foi `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Significado.** O modelo cargouse para a súa inspección, pero a unha casca STEP pechada fáltanlle paredes despois de crear a malla. A páxina do modelo e o estado da importación nomean o oco. Todas as operacións sobre o modelo rexéitanse ao posprocesar porque non se pode confiar en ningunha comprobación de cortes non desexados contra el.

**Solución.** Exporte de novo o modelo ou importe un STL sen defectos. Un orzamento de facetas maior corrixe as superficies bastas, non estas paredes que faltan. As importacións de corpos de ferramenta e de útiles de suxeición seguen rexeitando esas cascas en lugar de cargalas incompletas.

### `unsupported file type: <ext>`

**Significado.** CamCraft le ficheiros STEP, STL e OBJ; esta extensión non é ningunha delas.

**Solución.** Exporte o modelo como STEP (é o mellor, porque conserva as superficies exactas), STL ou OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Significado.** Os ficheiros IGES (`.iges`, `.igs`) e os ficheiros CAD nativos (por exemplo `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) rexéitanse cunha mensaxe que os nomea: CamCraft non ten lector para eles. A aplicación de escritorio ten unha fila **cadmpeg program** en **Settings > Tools and import** para un conversor de ficheiros nativos a STEP, pero aínda non se converte ningún formato nativo mediante el. Na versión para navegador, os mesmos ficheiros rexéitanse antes de que comece a importación.

**Solución.** Exporte de novo o modelo desde o seu programa CAD como STEP.

### `model exceeds the import limit`

**Significado.** O modelo ten máis facetas das que pode conter unha importación.

**Solución.** Exporte unha malla máis basta, ou un ficheiro STEP (ao importalo, teselado axústase a un orzamento).

### `imported mesh contains non-finite coordinates`

**Significado.** O ficheiro contén unha coordenada que non é un número, polo que non se pode confiar no modelo.

**Solución.** Repare ou exporte de novo o modelo no programa CAD.

### `the STEP file states no length unit`

**Significado.** O ficheiro STEP non ten unidade de lonxitude nos seus contextos de unidades. CamCraft non le o modelo cunha unidade suposta, porque unha suposición errónea fai a peza 25.4 veces demasiado grande ou demasiado pequena.

**Solución.** Na aplicación de escritorio, escolla a unidade na pregunta **Length unit** que mostra a importación. Un script ou un cliente MCP importa o ficheiro de novo con `units` definido como `"mm"` ou `"in"`. Para un portaferramentas ou un útil de suxeición, exporte de novo o ficheiro coa súa unidade declarada. CamCraft non garda a resposta: a seguinte importación do ficheiro, incluída a que se fai despois dun cambio nun ficheiro vinculado, pregunta de novo.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Significado.** Un ficheiro STEP declara máis dunha unidade de lonxitude e non coinciden. CamCraft rexéitao en lugar de adiviñar a escala da súa peza.

**Solución.** Volva exportar o ficheiro STEP cunha soa unidade de lonxitude. Un ficheiro en polgadas que chega 25.4 veces máis pequeno ou máis grande do debido exportouse sen unha unidade declarada: comprobe o tamaño na páxina do modelo e volva exportalo en milímetros.

### Unha malla de mecanizado rexéitase ou téntase de novo

Unha malla de mecanizado é a superficie que len as comprobacións de cortes non desexados da ferramenta na peza. Se a súa desviación medida respecto do modelo supera a tolerancia solicitada, CamCraft téntao de novo unha vez coa metade da corda, mantendo todas as comprobacións de aceptación, e rexistra a corda máis fina no informe da malla. A desviación nas caras spline e de revolución mídese por proxección ortogonal, e a cota abrangue a superficie entre os puntos de mostra, non só os puntos de mostra. Unha malla cuxa cota aínda supera a tolerancia rexéitase cunha mensaxe que a nomea. Volva exportar un modelo con caras máis simples, ou acepte unha tolerancia máis ampla só se a peza o permite.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Significado.** O modelo STEP teselouse de xeito máis groseiro que o tope habitual para non superar o límite de facetas, e a páxina do modelo indícao.

**Solución.** Se precisa comprobacións máis estritas, aumente o **STEP facet budget** na páxina do modelo e volva importar. Cando unha cara alcanzou o tope de avaliacións do refinamento, ou non se puido medir unha cara curva, un límite maior non axuda: volva exportar o modelo, ou importe un STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Significado.** As comprobacións de seguridade da operación precisan un modelo máis fino que o importado, así que o posprocesado se bloquea en vez de darse por bo sen avaliar. Unha forma relacionada remata en `imported too coarsely to verify; re-import with a larger STEP facet budget`. Outras dúas formas nomean a súa causa: `imported too coarsely to verify because a face hit the refinement evaluation cap` e `imported too coarsely to verify because a curved face could not be measured`. A causa consérvase co modelo a través das edicións, do desfacer e do ficheiro de proxecto.

**Solución.** Faga o que di a mensaxe. Para a forma xeral, volva importar o modelo cun **STEP facet budget** maior e despois rexenere. Para o tope de avaliacións ou unha cara curva sen medir, un límite maior non axuda: volva exportar o modelo desde o seu programa CAD, ou importe un STL, e despois rexenere.

## Torneadura

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Significado.** A unha operación de torneadura déuselle unha ferramenta que non é unha plaquiña de torneadura. O mesmo texto aparece ao comezo para Profile Rough (desbaste de perfil), Profile Finish (acabado de perfil), Chamfering, Taper Turning (torneadura de conicidade) e Multi-Pass Turning.

**Solución.** Escolla unha plaquiña de torneadura na lapela Geometry da operación.

### `the part's axis of revolution is not the lathe spindle: ...`

**Significado.** A peza está inclinada, ou fóra da liña central do fuso, así que, se se tornea tal como sae do posprocesador, o corte produciría un cono ou unha excéntrica. A mensaxe indica a inclinación e o desprazamento.

**Solución.** Aliñe o eixe da peza co Z global e leve o cero peza sobre o fuso, como di a mensaxe, e despois rexenere.

### `a Plasma Profile operation cannot be posted through a lathe post` (tamén Probe)

**Significado.** Un posprocesador de torno fai xirar a peza á velocidade da ferramenta; unha operación que non é de torneado escribiríase mal. Unha mensaxe que comeza por `a <kind> operation would be posted on the work spindle` é o mesmo rexeitamento para unha operación de fresado.

**Solución.** Posprocésea co posprocesador da súa propia máquina, faga o corte como ferramentas rotativas con motor no torno con eixe C cando a máquina as teña, ou suprima a operación.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Significado.** A ferramenta da operación non é un soprete.

**Solución.** Escolla unha ferramenta de tipo soprete; o seu diámetro é a largura do corte.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Significado.** Unha operación de plasma non ten traxectoria da ferramenta, así que as comprobacións da orde de corte e da largura do corte non tiñan nada que avaliar.

**Solución.** Seleccione a operación, prema **Generate** e despois volva posprocesar.

### `the 3D stock sim does not run for plasma`

**Significado.** Non é un fallo: o informe di que un soprete se avalía coas regras do plasma (orde de corte, cruzamento da largura do corte e similares) e non coa simulación 3D da peza en bruto.

**Solución.** Ningunha; se as regras do plasma rexeitan o programa, o posprocesador nomea o problema.

## Informar dun problema ou solicitar unha función

Abra **Report an issue** na barra de estado, a carón de **Debug info**. Introduza un título curto e despois escolla **Report a bug** ou **Request a feature**. CamCraft abre no seu navegador unha incidencia de GitHub xa cuberta en parte. O título, a información de diagnóstico e a etiqueta de erro ou de mellora xa están cubertos. Engada o que ocorreu e os pasos para reproducilo, e despois envíe a incidencia en GitHub. Abrir o navegador non a envía por vostede.

O mesmo botón solicita unha captura de pantalla de toda a xanela da aplicación e cópiaa no portapapeis. Pegue a imaxe na descrición da incidencia de GitHub. A liña de estado confirma a copia ou informa de que non chegou ningunha captura. Revise antes as incidencias abertas para evitar un duplicado. Se CamCraft non pode ler de volta a imaxe da xanela, a liña de estado indícao e non queda en estado de copia. O informe de texto completo consérvase.

## Axustes de conexión de AI Chat

Abra **AI Chat** desde **View > Panels**. Escolla un **Provider** e un **Model**. As versións de escritorio admiten Anthropic, OpenAI (modelos ChatGPT), Gemini e Ollama. Todas as preconfiguracións locais do panel usan Ollama. O panel non ten ningún campo de enderezo do servizo (endpoint). Para outros contornos de execución e axentes externos, consulte a [guía de IA](../../automate/ai/). As claves da nube tómanse primeiro de `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` ou `GEMINI_API_KEY`, e despois do chaveiro do sistema operativo. Use **Set API key...** no panel para gardar unha clave no chaveiro do sistema operativo; as claves non se gardan no proxecto nin nas preferencias.

**Offline only** (en **Settings > AI**) lémbrase entre execucións e só permite enderezos de bucle local (loopback) neste computador. Desactíveo para usar un provedor na nube. Un enderezo HTTP sen cifrar que non sexa local rexéitase. Esta é unha breve indicación sobre a conexión; consulte a [guía de IA](../../automate/ai/) para ver os pasos completos de configuración.

## Aínda sen cubrir

Os rexeitamentos da electroerosión por fío e por penetración aínda non están nesta páxina. Se atopa unha mensaxe que non está aquí, [informe dela](https://github.com/NeoTech/Camcraft/issues) achegando o texto e, se pode, o ficheiro de proxecto.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
