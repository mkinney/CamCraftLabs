+++
title = "Orde das operacións"
description = "Como secuenciar as operacións dun traballo e como CamCraft lle axuda a comprobar a orde."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

A orde dun programa é unha decisión de mecanizado, e é unha das principais habilidades en CAM. As mesmas operacións nunha orde distinta poden facer o corte máis rápido, suxeitar mellor, deixar un acabado máis fino ou romper unha ferramenta. CamCraft posprocesa as operacións na orde en que as mostra o navegador, así que a orde que vostede escolla é a orde que executa a máquina.

## Principios e os seus motivos

- **O planeado primeiro.** O planeado crea unha superficie de referencia plana e unha Z coñecida. Todas as profundidades posteriores mídense desde unha superficie cortada por vostede, non desde un corte basto de serra.
- **O desbaste antes do acabado.** O desbaste retira a maior parte do material e deixa unha sobremedida uniforme. Despois, a pasada de acabado fai o corte cunha carga lixeira e constante, o que mantén estables a flexión e o desgaste da ferramenta e uniforme a superficie.
- **Cortes fortes mentres a peza é ríxida.** Retire o groso do material mentres a peza en bruto aínda é un bloque sólido. As paredes delgadas, os nervios altos e os saíntes pequenos van ao final, porque unha vez que quedan illados flexionan, vibran e poden moverse durante o corte.
- **Primeiro as ferramentas grandes, despois as pequenas para o que aquelas deixaron.** Unha fresa grande baleira rápido, pero non pode entrar nas esquinas pechadas. Despois, unha máis pequena limpa só o que queda, polo que pasa pouco tempo cortando e desgástase menos.
- **Buratos por fases.** Faga primeiro un punteado ou un centrado para que a broca comece ben centrada, despois o tradeado e despois o escariado, o mandrinado, o roscado con macho ou o fresado da rosca. Que se deba tradear antes ou despois dun caixeado no mesmo lugar depende da evacuación da labra e da saída da broca ao atravesar: se se fai primeiro o tradeado, a fresa do caixeado dispón dun burato de entrada; se se fai despois, a broca atopa un fondo plano en vez dun interrompido.
- **Os chafráns e o rebarbado ao final.** Mate unha aresta só cando as caras que a forman estean acabadas; se non, a seguinte pasada deixa unha rebarba nova ou elimina o chafrán.
- **Cambios de ferramenta fronte a agrupación por características.** Facer xuntas todas as operacións dunha mesma ferramenta aforra cambios de ferramenta. Facer xuntas todas as operacións dunha mesma característica pode aforrar reposicionamentos e mantén próximos no tempo o desbaste e o acabado desa característica. Ningunha das dúas opcións gaña sempre: prefira menos cambios, agás que a peza se mova ou arrefríe entre as pasadas que teñen que coincidir.
- **Agrupe por amarre.** Faga no primeiro amarre todo o que o segundo necesite para suxeitar e posicionar a peza: unha superficie de referencia limpa, unha aresta escuadrada, un mandrinado de posicionamento. Consulte [Amarres](@/guide/set-up/setups.md).
- **Torneadura.** Faga o planeado do extremo, o desbaste do exterior, o acabado do exterior, a rañura, a rosca e despois o tronzado. Faga o traballo interior (tradeado e mandrinado) antes de que a peza quede debilitada por rañuras profundas ou por un voo longo.
- **Multieixe.** Agrupe as pasadas que comparten unha inclinación ou un ángulo de indexación, e ordene as indexacións de modo que o percorrido do eixe rotativo sexa o menor posible.

Son costumes, non leis. Nunha peza delgada e longa pode ser mellor facer o acabado a metade do programa para que se manteña ríxida, e un material brando pode non necesitar ningún acabado á parte. Escolla segundo a peza que ten diante.

## Como CamCraft axuda coa orde

### Reordenación

Arrastre unha operación no navegador para movela, ou chame á ferramenta MCP `reorder_operation` para mover unha antes ou despois doutra operación do mesmo amarre. Ambas as accións executan o mesmo comando reversible, así que un só desfacer reverte o movemento. Mover unha operación a un amarre distinto rexéitase: a operación pertence a un só amarre, así que, no canto diso, créea alí.

A orde gárdase co proxecto e é a única orde do programa. O posprocesamento léea, e tamén a len a simulación e o material restante, así que o que ve no navegador é o que se posprocesa e se simula. Consulte [Posprocesamento](@/guide/check-and-post/posting.md).

### As operacións posteriores ven as anteriores

Para os propios tipos de operación, consulte [Operacións](@/guide/operations/_index.md).

CamCraft fai avanzar o corte da peza en bruto na orde do programa, así que unha operación ve o material que deixaron as anteriores:

- **3D Pocket** ten unha opción **Rest roughing**: unha serie final de niveis que corta o que as pasadas por niveis deixaron sen cortar, coa metade do paso.
- As comprobacións de alcance e de portaferramentas de **Drill** len a superficie que deixan as operacións anteriores do amarre. Un tradeado posterior a un caixeado avalíase fronte ao fondo do caixeado, non fronte á parte superior orixinal da peza en bruto.
- Un amarre novo pode tomar a súa peza en bruto do que deixa o amarre anterior, de modo que a verificación, o mecanizado do material restante e as comprobacións do útil de suxeición dese amarre ven a peza mecanizada. Consulte [Pasar a peza en bruto ao seguinte amarre](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Por iso, mover unha operación pode cambiar o que fai outra. Despois de reordenar, rexenere as operacións posteriores á movida e comprobe o resultado.

### Rexeitamentos que dependen da orde

CamCraft prefire rexeitar antes que facer o corte cun programa defectuoso (consulte [Como ler un rexeitamento](@/guide/reference/refusals.md)). Algúns rexeitamentos derivan da orde, porque avalían a ferramenta fronte ao material que hai nese punto:

- Unha broca cuxa canle helicoidal non chega ao fondo do furado rexéitase cunha mensaxe como "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (a canle da ferramenta chega ata certa medida; máis alá, o mango avanza contra material sen cortar: unha colisión). Como a comprobación le o material en bruto que deixan as operacións anteriores, mover o tradeado despois dun caixeado que baixou a superficie pode eliminar o rexeitamento, e movelo antes do caixeado pode facelo volver.
- Un mango ou portaferramentas que queda no aire, porque unha operación anterior do amarre retirou o material nese lugar, non se dá por colisión. CamCraft volve cotexar cada dictame de colisión dun mango ou portaferramentas co que deixaron en pé as operacións anteriores, igual que fai cos avances rápidos e as penetracións. O dictame mantense para un avance rápido, un movemento inclinado e o primeiro movemento dun ciclo, e sempre que non se poida ler o material anterior. Un portaferramentas sobre material que segue en pé continúa a rexeitarse.
- Un macho avalíase no núcleo da súa rosca. Un macho cuxo paso é demasiado groso para deixar núcleo rexéitase cunha mensaxe que o nomea ("tap leaves no thread core", o macho non deixa núcleo de rosca).

A orde tamén se avalía. Un macho ou unha fresa de roscar cotéxanse co material en bruto que deixa a parte do programa que vai antes: un furado que ningunha operación anterior do amarre abriu a suficiente profundidade rexéitase cunha mensaxe que o nomea ("the hole at (x, y) is not drilled yet", o furado aínda non está tradeado). Ordene primeiro o punteado, despois o tradeado e logo a rosca (coa fresa de roscar ou co macho), e use a simulación para confirmalo.

Un furado pasante pode saír ao aire libre por debaixo da peza. Cando a broca atravesou unha orella e chegou a un oco, como o oco entre as dúas orellas dunha forquita ou o aire baixo un voladizo, o macho ou a fresa de roscar poden baixar e entrar nese oco. A comprobación le o material que as operacións anteriores deixaron realmente sobre o furado, non só a superficie superior. O material en bruto que ningunha broca abriu segue a rexeitarse.

### A simulación como comprobación

Antes de posprocesar, avance paso a paso en **Simulate** seguindo a orde do programa, e use **Deviate** para ver onde queda material ou onde o programa cortou dentro da peza. Unha orde errónea adoita notarse primeiro aí: unha ferramenta cortando aire, unha pasada de acabado que atopa un resalte groso, unha broca que entra en material sen cortar.

## Un exemplo resolto

Unha placa pequena, de 80 x 50 x 20 mm, cun caixeado, catro furados pasantes e un bordo exterior con chafrán. Un primeiro borrador, na orde en que se crearon as operacións:

| # | Operación | Ferramenta |
|---|---|---|
| 1 | Chafrán do bordo exterior | Fresa de chafranar de 90 graos |
| 2 | Caixeado (acabado, profundidade completa) | Fresa de mango de 6 mm |
| 3 | Tradeado de catro furados | Broca de 8 mm |
| 4 | Planeado da cara superior | Fresa de planeado de 50 mm |
| 5 | Caixeado (desbaste) | Fresa de mango de 12 mm |

Despois de reordenar co navegador (ou con `reorder_operation`):

| # | Operación | Ferramenta |
|---|---|---|
| 1 | Planeado da cara superior | Fresa de planeado de 50 mm |
| 2 | Caixeado (desbaste) | Fresa de mango de 12 mm |
| 3 | Caixeado (acabado) | Fresa de mango de 6 mm |
| 4 | Tradeado de catro furados | Broca de 8 mm |
| 5 | Chafrán do bordo exterior | Fresa de chafranar de 90 graos |

Por que a segunda orde é mellor:

- O planeado pasa ao principio, de modo que todas as profundidades posteriores se miden desde a cara superior xa cortada.
- O caixeado divídese en desbaste e logo acabado. A ferramenta grande retira a maior parte do material e a pequena só limpa e fai o acabado, en lugar de que a pequena o faga todo.
- Os furados van despois do caixeado, de modo que unha parede de desbaste do caixeado non interrompe a broca, e o seu alcance compróbase contra a superficie que agora existe.
- O chafrán vai ao final, despois de que estean acabados a cara superior e os bordos do caixeado que achafrana, para que ningunha pasada posterior lle deixe rebarba.
- As ferramentas grandes traballan primeiro, e o acabado delicado faise ao final.

Para pasar da primeira lista á segunda, mova «Planeado da cara superior» e o caixeado de desbaste ao principio, despois o caixeado de acabado e o tradeado, e «Chafrán do bordo exterior» ao final. Logo simule e comprobe o resultado antes de posprocesar.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
