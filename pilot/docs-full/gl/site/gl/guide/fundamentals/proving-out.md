+++
title = "Validación dun programa"
description = "Simulación, verificar e o que significan os seus rexeitamentos, unha proba en baleiro, a execución bloque a bloque e a comprobación da primeira peza."
weight = 7
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Os principios

Un programa é unha afirmación de que unha traxectoria é segura e retira o material correcto. Demóstreo por etapas, cada unha máis barata ca un choque:

1. Use **Simulate** para simular o corte da peza en bruto e compare o resultado co modelo.
2. **Proba en baleiro** na máquina co fuso parado e a ferramenta ben por riba da peza (por exemplo, co desprazamento (offset) en Z elevado), observando toda a traxectoria por se hai algo inesperado.
3. **Bloque a bloque** nos primeiros cortes: unha liña de cada vez, cos potenciómetros de avance e de avance rápido reducidos, unha man no botón de paro e vixiando a distancia que falta por percorrer.
4. **Primeira peza.** Faga o corte dunha soa peza, mídaa e só despois execute o lote.

O software comproba os datos do modelo, da peza en bruto, da ferramenta e da máquina que se lle deron. Non pode ver unha brida de aperte que se esqueceu de introducir nin unha lonxitude de ferramenta errónea.

## Que fai CamCraft

- **Simulate** reproduce o programa sobre a peza en bruto. **Deviate** colorea as zonas onde queda material ou onde o programa fixo un corte na peza, e **Frame rest** e **Frame gouge** van ao peor punto de cada un destes casos. **Paths** mostra xuntas as traxectorias de ferramenta gardadas na caché.
- **Verificar** execútase en **Post**. Só escribe o programa cando todas as operacións están xeradas e actualizadas, ningunha ten un aviso bloqueante e o programa enteiro supera as comprobacións: ningún corte non desexado na peza, ningún movemento golpea un útil de suxeición, ningún avance rápido atravesa o material en bruto e ningún movemento excede un límite declarado pola máquina montada. Consulte [Posprocesado](@/guide/check-and-post/posting.md).
- **Que significa un rexeitamento.** A mensaxe indica o nome da operación e o problema. Un rexeitamento por corte non desexado significa que a ferramenta simulada retirou material do modelo; un rexeitamento por aviso indica os movementos sinalados, que aparecen marcados na área gráfica. A táboa de mensaxes habituais está en [Ler un rexeitamento](@/guide/reference/refusals.md) e en [Resolución de problemas](@/guide/reference/troubleshooting.md).
- **Por que rexeitar en vez de avisar.** Nun aviso nun cadro de diálogo faise clic para pechalo e o programa posprocésase igualmente. Cando a saída poida levar a ferramenta contra a peza ou contra un útil de suxeición, CamCraft non escribe nada e deixa sen tocar calquera ficheiro existente. As notas informativas móstranse na operación sen bloquear o posprocesado. Algúns exemplos son a calidade das cristas entre pasadas, a distancia de busca do palpador, o alcance das rañuras helicoidais, a elección da entrada e a parte da fresa en contacto co material. Lea estas notas antes de cortar; unha nota non substitúe as comprobacións de colisión.
- **"Not judged" (sen avaliar) non é "fine" (correcto).** Unha análise de material oculto que esgota o seu límite de cálculo notifícase como non avaliada e bloquea o posprocesado. Nunca conta como material restante cero. Se a simulación da peza en bruto para o programa non se pode completar, indica o motivo. O posprocesado só pode continuar cando as comprobacións actuais das operacións abranguen o programa e as demais comprobacións obrigatorias se superan; en caso contrario, rexéitase. No modo Envelope, un corte recto, coa ferramenta sen inclinar, con fresa cilíndrica plana ou fresa tórica compróbase fronte ao sólido do modelo para detectar cortes non desexados; calquera corte en arco ou inclinado con esas ferramentas rexéitase por precaución como corte non desexado. Para un 3D Finish Waterline con esas fresas, Envelope mide despois o material restante: as marcas de chanzos entre niveis móstranse como unha nota de cristas entre pasadas, e o material nun recanto máis pechado ca a fresa indícase (tipo MCP `rest_unformed`) e bloquea o posprocesado. Para calquera outro corte con fresa plana ou tórica, Envelope non mide o material restante. Unha vez completada a comprobación de xeometría coa ferramenta sen inclinar, notifica `flat or bull-nose rest unmeasured from move <n>` (tipo MCP `rest_unjudged`) e bloquea o posprocesado en lugar de considerar que o material restante é cero. Un corte en arco ou inclinado que non se pode avaliar notifica no seu lugar un corte non desexado, sen este aviso de material restante. (3D Finish admite unha fresa cilíndrica plana ou unha fresa tórica só no seu patrón Waterline; as demais operacións de fresado en modo Envelope seguen a requirir fresas esféricas.)
- **Material que unha fresa esférica non pode alcanzar.** Nunha pasada con fresa esférica sen inclinar, o material oculto baixo o propio material da peza (un furado transversal pechado, unha zona inaccesible desde arriba) que ningunha posición da fresa esférica desde arriba pode tocar sen facer un corte na peza situada por riba indícase coa súa profundidade e a súa localización (tipo MCP `beyond_reach`) e non bloquea o posprocesado: debe cortalo outro amarre ou unha fresa para zonas inaccesibles desde arriba. Nunha pasada inclinada, ese material segue contando como material restante da pasada e bloquea o posprocesado; nunha fresa esférica coa parte rebaixada detrás do corte, o alcance remata nesa parte rebaixada, polo que o material baixo un teito por debaixo do cal podería pasar a parte rebaixada tamén bloquea o posprocesado.
- **As follas de procesos** enumeran as ferramentas de cada amarre en orde de cambio, co tempo estimado, para o operario.

Superar o control en verde non é unha garantía. Siga os pasos anteriores de proba en baleiro, execución bloque a bloque e primeira peza con calquera programa novo.

## Simulación da peza en bruto en CamCraft

Estes puntos describen o que fai a simulación da peza en bruto nesta versión:

- Cando a fila Stock do amarre activo está oculta no Browser, a liña situada baixo os botóns de reprodución da simulación di: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (A peza en bruto está oculta, polo que non se mostra a retirada de material. Mostre a fila Stock no Browser para vela.)
- Cando o programa ten máis dun amarre, a simulación mostra a peza en bruto sen cortar. Isto é só para a visualización. A tarxeta de reprodución di "Uncut stock shown (display only)" (móstrase a peza en bruto sen cortar, só visualización), e a liña situada sobre a vista indica a peza en bruto que usan as operacións, por exemplo "the operations of Setup2 use what Setup1 leaves behind" (as operacións do segundo amarre usan o que deixa o primeiro). A páxina de axustes dese amarre tamén o indica.
- O motor de campo fai por anacos o corte das pasadas longas e das penetracións profundas dunha ferramenta ancha. Un movemento curto dunha ferramenta ancha tamén corta. Antes, o motor de campo rexeitaba movementos que o motor de columnas cortaba.
- Un lado da peza en bruto que sexa uns poucos pasos de coma flotante máis longo ca un número enteiro de celas non recibe ningunha columna, capa nin cela de veredicto adicional.
- Un fondo de corte que coincide coa retícula de mostraxe convértese nunha malla que forma un sólido pechado válido mediante tetraedros marchantes (marching tetrahedra), tamén cando as súas mostras dan valores minúsculos de ambos os signos.
- A comprobación de malla pechada rexeita unha aresta compartida por catro ou máis facetas, non só por un número impar delas. Nese caso, a malla pasa a xerarse mediante tetraedros marchantes.
- A exportación da peza en bruto escribe a malla dunha peza en bruto mecanizada como un sólido pechado, tamén cando os seus vértices están máis próximos entre si ca a precisión de coma flotante do ficheiro STL. Une e comproba os vértices que coinciden no ficheiro antes de escribilo.
- Bloquéase un movemento vertical en avance rápido, nunha operación de fresado, que cruce a peza acabada. As cachés de acabado antigas deben xerarse de novo.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
