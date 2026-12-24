+++
title = "Traballo indexado: 3+1 e 3+2"
description = "Xire o eixe xiratorio a un ángulo fixo e despois faga o corte con operacións de 3 eixes comúns."
weight = 2
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

O traballo indexado mantén quietos os eixes xiratorios mentres a ferramenta corta. A ferramenta ou a peza mantéñense nunha mesma orientación durante toda a operación, de modo que o propio corte é un traballo común de 3 eixes. Úseo para varias caras dunha peza nun só amarre, para chegar a unha cara en ángulo e para usar ferramentas máis curtas en elementos profundos da peza.

CamCraft ten un só control para os dous tipos: o grupo **Tilted plane (3+2)** nunha operación plana. Non é un modo de máquina á parte.

## Como configuralo

1. Monte un ficheiro de datos da máquina co eixe xiratorio que precise (consulte a [lista dos incluídos](@/guide/multi-axis/_index.md)).
2. Engada unha operación plana. Admiten a inclinación estas: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer e Circular. O trade, as operacións 3D e multieixe, a torneadura, Trochoidal Slot, Probe e Plasma non a admiten.
3. Nas súas propiedades, marque **Tilted plane (3+2)**. Estableza **Tool axis A** e **Tool axis B** (graos) e a **Plane origin** X, Y e Z (o punto no que se ancora o plano de corte, en mm do sistema global). A está limitado a -90..90 e B a -180..180 ao crear o comando; calquera outro valor rexéitase. C queda a cargo da máquina.
4. Todos os movementos da operación manteñen esa única orientación. As seleccións, os desprazamentos e os límites da operación lense no plano inclinado, cos eixes X e Y propios do plano.

Cada operación leva a súa propia inclinación, polo que un só amarre pode conter varias posicións indexadas: estableza unha inclinación distinta en cada operación. Cambiar a inclinación é unha edición de parámetro normal que se pode desfacer.

**3+1** é unha inclinación con A establecido e B a cero nunha máquina cunha mesa A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** establece tanto A como B nunha máquina con dous eixes xiratorios (`tilthead.mch`).

## O cero peza en cada posición indexada

Nunha máquina cun eixe xiratorio de mesa, o cero peza colócase no sistema de referencia do amarre, e o posprocesador indexado xira a mesa arredor da liña central do eixe xiratorio. `tormach.cps` e `haas.cps` escriben a súa traxectoria inclinada no sistema de referencia indexado, polo que Y0 e Z0 do cero peza deben estar sobre a liña central de A; cada un indícao nunha nota na primeira posición indexada. A comprobación do xiro ao indexar parte da mesma suposición: a orixe do WCS está sobre a liña do eixe xiratorio. Un amarre cuxa orixe do WCS está noutro lugar (un primeiro lado co cero peza na parte superior da peza en bruto) indica a que distancia do pivote está a orixe, e a comprobación mide desde alí ([Xiro ao indexar](@/guide/multi-axis/checks.md#index-swing)).

A forma en que se posprocesa unha posición indexada depende do posprocesador:

- `tormach.cps` escribe A só, como `G0 A..` despois dunha retirada á Z segura da máquina, ao comezo dunha sección. Nunha cara indexada non escribe ningunha palabra A nun movemento de corte. Rexeita unha inclinación en B ou C, un A que supere o percorrido indicado, un arco baixo unha inclinación (unha traxectoria inclinada componse de cordas), un movemento que xire A e non sexa un `G0` / `G1` recto, e unha inclinación nunha máquina sen un eixe A arredor de X. Un A que xira dentro dunha operación escríbese en `G93` (consulte [4 eixes en continuo](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` escribe A do mesmo xeito, como `G53 G0 Z` á Z segura da máquina e despois `G0 A..` só, ao comezo dunha sección, con `M11` antes e `M10` despois cando a opción **Use rotary brake codes** está activada. Devolve A a 0 ao final do programa. Rexeita unha inclinación en B ou C, un A que supere o percorrido indicado, un arco, un ciclo fixo ou un movemento de palpado cun A indexado ou que xire A, un A que xira dentro dunha operación nunha máquina que non indica ningunha velocidade para A, e unha inclinación nunha máquina sen un eixe A arredor de X. Un A que xira dentro dunha operación escríbese en `G93` (consulte [4 eixes en continuo](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` e `doosan-dnm.cps` con `machine.rtcp` en true activan `G43.4` e escriben os ángulos (consulte [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` admite traballo indexado AC de mesa-mesa con datos de pivote medidos. Rexeita o movemento xiratorio simultáneo. Use a mesa basculante de exemplo só despois de substituír as súas cotas inventadas por valores medidos.
- Os demais posprocesadores rexeitan a inclinación.

## Un DXF nun amarre 3+2

Cando un segundo amarre toma a peza en bruto do modelo e a xira cun aliñamento da peza (por exemplo A -90), a antiga cara superior da peza en bruto queda de lado. `import_dxf` nese amarre coloca o perfil sobre o plano superior propio do amarre: a altura é a Z máis alta da peza en bruto xirada no sistema de referencia do amarre, que é a parte superior da peza en bruto que mostra `get_job`. O plano debe estar horizontal no sistema de referencia do amarre, de modo que o xiro é só arredor de Z. A orixe XY e o xiro arredor de Z son os da peza en bruto antes do aliñamento, polo que o aliñamento non move o perfil. Unha peza en bruto de modelo que está inclinada sen un aliñamento que explique a inclinación, e unha peza en bruto sen unha parte superior finita, rexéitanse cunha mensaxe que as nomea. `import_svg`, `insert_text` e `insert_outline_text` indican o mesmo motivo cando a peza en bruto non ten a parte superior plana. Unha peza en bruto en posición vertical e todos os amarres simples de 3 eixes conservan a súa colocación.

## Que se comproba

- A comprobación da máquina ao posprocesar: unha inclinación nunha máquina que non indica ningún eixe xiratorio de inclinación, un ángulo fóra do percorrido dun eixe xiratorio e unha orientación á que o único eixe xiratorio da máquina non pode chegar indícanse cada un polo seu nome e bloquean o posprocesado.
- A compensación de ferramenta no control non funciona cunha operación 2D Contour inclinada: escolla **In computer**.
- O mango da ferramenta e o portaferramentas contra a peza e os útiles de suxeición ao longo dos movementos inclinados.
- O xiro ao indexar: consulte [Comprobacións](@/guide/multi-axis/checks.md).

![Exemplo non seguro de planeado indexado en CamCraft con avisos de corte non desexado na peza sobre unha peza rectangular](../../../images/guide/op-indexed-3plus2.png)

**Exemplo non seguro. Non o posprocese nin o mecanice.** A captura de pantalla mostra unha traxectoria anterior de `Indexed Face1` en `examples/guide-multiaxis.camproj`. Mostra **30 avisos de corte non desexado na peza** onde a ferramenta invade a superficie de acabado protexida e **1 aviso de primeiro desprazamento rápido baixo**. Despois dun cambio de ferramenta, o primeiro desprazamento rápido pode cruzar calquera parte da peza en bruto. Na captura de pantalla, a esquina máis alta está a 11.114 mm da orixe do plano ao longo do eixe inclinado da ferramenta, e a altura de seguridade é de só 10 mm ao longo dese eixe.

A operación gardada establece agora a altura de seguridade en 34 mm e Top Z en 30 mm, cunha profundidade de pasada de 1.5 mm. Na referencia de alturas da operación, a esquina máis alta da peza en bruto está a 31.114 mm. O primeiro corte elimina como máximo 1.114 mm de material en bruto, e a altura de seguridade está por riba desa esquina. A traxectoria rexenerada aínda ten **51 avisos de corte non desexado na peza** onde cruza a superficie de acabado protexida. O posprocesador rexeita o proxecto mentres estes avisos se manteñan.

Nun amarre para mecanizar, estableza a altura de seguridade por riba da peza en bruto e de todos os útiles de suxeición. Aliñe o plano inclinado e a súa orixe coa cara prevista, despois corrixa a profundidade de corte e o límite de corte para que a ferramenta non toque o modelo acabado protexido. Rexenere a traxectoria da ferramenta e verifique que non haxa avisos de corte non desexado na peza nin de colisión antes de posprocesar ou mecanizar. Un programa con orientación inclinada que a simulación da peza en bruto marca como "not judged" (non avaliado) non superou unha comprobación de seguridade. Consulte [Comprobacións](@/guide/multi-axis/checks.md).

## Receita: un bloque de tres lados, 3+1

Nunha máquina cunha mesa A (por exemplo, o ficheiro da Tormach microARC 4).

1. Suxeite o bloque no eixe xiratorio e coloque o cero peza na súa liña central.
2. Op 1: 2D Pocket ou Face (planeado) na cara superior, sen inclinación (A0).
3. Op 2: cópiea, marque **Tilted plane (3+2)**, A = 90, B = 0, e estableza a orixe do plano (Plane origin) no punto desa cara.
4. Op 3: o mesmo con A = -90.
5. Execute cada operación e despois posprocese.

Nunha mesa cun só eixe A, este control de plano inclinado alcanza ángulos A de -90 a 90 graos. Para chegar á cara oposta, use un segundo amarre co aliñamento de peza **Flip over X**. Nese amarre aliñado, use operacións planas sen plano inclinado; a combinación do aliñamento do amarre cun plano inclinado rexéitase.

## Receita: un burato inclinado, 3+2

A operación Drill (tradeado) de CamCraft non admite inclinación, polo que un burato que non é vertical córtase como un círculo: nunha máquina cun cabezal de inclinación, engada unha operación **Circular** (un caixeado circular arredor dun centro e cun raio indicados), marque **Tilted plane (3+2)**, axuste A e B de modo que o eixe da ferramenta vaia ao longo do burato, coloque a orixe do plano (Plane origin) no punto de entrada do burato e axuste a profundidade. Un ciclo de tradeado en ángulo non está implementado.

## Sen implementar

- Ciclos de tradeado inclinados.
- A avaliación dun programa inclinado na simulación da peza en bruto: dun programa con orientación inclinada infórmase, indicando o seu nome, como "not judged" (non avaliado), en vez de avalialo coma se a ferramenta estivese vertical. As comprobacións de alcance e de mango anteriores seguen a executarse.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
