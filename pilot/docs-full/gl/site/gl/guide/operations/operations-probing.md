+++
title = "Palpado"
description = "A operación Probe: o que atopa, os seus axustes e valores predeterminados, o que escribe no programa e as proteccións arredor do estilete."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia de **Probe**, no grupo **Drilling** da cinta de [operacións](@/guide/operations/_index.md). Para as lapelas en si e o que selecciona un clic, consulte esa páxina; para o que significa un rexeitamento en xeral, consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

As lonxitudes están en mm (polgadas nun documento en polgadas), os avances en mm/min (in/min).

O azul mostra o percorrido da operación; o laranxa descontinuo mostra a aproximación e a retirada; o gris mostra a peza. Estes esquemas non son traxectorias NC xeradas e non teñen escala.

## Probe

<!-- catalog:examples:start -->
**Casos de exemplo**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vista dun palpador que se achega a unha superficie, mide e retrocede.](../../../operation-paths.svg#Probe)

**Para:** medir a peza na máquina cun palpador de contacto montado no fuso e, ou ben axustar un cero peza a partir do que atopa, ou ben comprobar a peza fronte ao modelo. Non realiza ningún corte nin retira material en bruto.

**A ferramenta.** Un palpador de contacto; calquera outra cousa rexéitase: "a probe operation mounts a touch probe, not a ..." (unha operación de palpado monta un palpador de contacto, non un ...). O diámetro da bóla do estilete é o diámetro da ferramenta.

**Picks.** Un só elemento na lapela Geometry serve de base para a operación; a selección escribe o modo, as direccións e o contacto previsto, e desfaise todo cun só desfacer:

- unha cara plana: un toque **Face** contra a súa normal cara a fóra;
- unha aresta recta: un toque **Edge** na cara lateral que queda debaixo dela;
- unha esquina: un **Outside corner**, un toque en X e un toque en Y;
- unha parede vertical redonda ou un bordo redondo: un **Bore centre** ou un **Boss centre**.

O que o palpador non pode tocar de forma fiable rexéitase: "the picked face is not planar - a face touch needs a flat face" (a cara seleccionada non é plana; un toque de cara precisa unha cara plana); "the picked face looks down - the stylus only descends in Z; probe it from a side" (a cara seleccionada mira cara abaixo; o estilete só baixa en Z, pálpea desde un lado); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (a cara seleccionada está desviada dos eixes; un palpador toca ao longo dun eixe); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (a parede seleccionada non é vertical; o centro dun furado ou dun saínte búscase nunha parede redonda vertical).

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Buscar | Cara (Aresta, Esquina exterior, Centro de furado, Centro de saínte, Saínte rectangular / nervio, Caixeado rectangular / rañura) |
| Xeometría | Tocar cara a | -Z (unha esquina: direccións de toque en X e Y, +Y para Y) |
| Xeometría | Raio (furado / saínte) | 10 |
| Xeometría | Lonxitude en X / Anchura en Y (rectángulo) | 0 / 0 (0 omite ese eixe) |
| Xeometría | Contacto previsto X / Y / Z | 0, 0, 0 (fíxao a selección) |
| Alturas | Altura de seguridade (plano seguro) | 25 por riba da parte superior da peza en bruto |
| Pasadas | Distancia de seguridade na aproximación | 5 |
| Pasadas | Distancia de palpado | 1 |
| Pasadas | Retroceso | 1 |
| Pasadas | Profundidade baixo a aresta / Separación desde a esquina | 3 / 5 |
| Avances | Avance de busca / Avance de medición | 300 / 30 |
| Máquina | Resultado | Set G54 (Report and stop, Set G54 to G59) |
| Máquina | Tolerancia | 0.5 |

Cada toque consta dunha busca rápida, un retroceso e un segundo palpado lento de medición; un centro é a media dos toques en paredes opostas. Un **saínte rectangular** (ou un nervio) tócase desde fóra cara a dentro, con dous toques en X e dous en Y; nun **caixeado rectangular** (ou nunha rañura) éntrase polo centro e tócase cara a fóra. Un tamaño de 0 omite o seu eixe, polo que un nervio ou unha rañura se palpan só nun eixe. Un rectángulo tamén dá o erro de tamaño en cada eixe palpado: a distancia entre os dous disparos menos a distancia nominal (a bóla do estilete anúlase). Un valor positivo indica un elemento máis grande. Do erro de tamaño só se informa; **Tolerance** aplícase ao centro. A **Probe distance** é un límite de busca máis alá do contacto previsto, non un destino: o palpador detense onde toca, e dá unha alarma se nada o dispara antes dese límite.

**O que escribe.** O posprocesador escribe cada toque como un movemento de palpado (skip), o retroceso como un movemento incremental desde o punto onde disparou o estilete, e os movementos entre toques como movementos protexidos que se deteñen ante un contacto inesperado. Despois vén o resultado: con **Set G54..G59** a posición atopada escríbese nese cero peza; con **Report and stop** non se fixa nada. En calquera dos casos, unha posición atopada que se afaste do modelo máis que **Tolerance** detén o programa cunha mensaxe, e un toque que non atopa nada dá unha alarma.

**Os valores dos que informa un programa Tormach (PathPilot).** Todos os valores están na unidade do programa (polgadas nun programa G20, mm nun programa G21). Cada valor ten unha liña `DEBUG` na pantalla de estado que indica a unidade; o programa non se detén por ela.

| Parámetro | Buscar | Valor |
|---|---|---|
| `#190`, `#191` | todos os modos | a desviación de cada eixe atopado, na orde X, Y, Z: a posición atopada menos a posición prevista. Un furado ou un saínte dá o erro do centro en X (`#190`) e en Y (`#191`) |
| `#192` | Centro de furado, Centro de saínte, un rectángulo palpado en X e Y | o erro de diámetro (ou de tamaño) en X: o diámetro medido entre os toques en X menos o dobre de **Radius**, ou, nun rectángulo, a lonxitude medida menos **Length in X** |
| `#193` | Centro de furado, Centro de saínte, un rectángulo palpado en X e Y | o erro de diámetro (ou de tamaño) en Y, o mesmo entre os toques en Y |

Un erro de diámetro positivo indica un furado ou un saínte máis grande que o seu tamaño nominal. O diámetro é a distancia entre os dous disparos opostos máis o diámetro da bóla do estilete (furado) ou menos este (saínte). O diámetro da bóla é o diámetro da ferramenta de palpado. Do erro de diámetro só se informa: non se lle aplica ningunha tolerancia, e nunca cambia un cero peza. O erro de tamaño dun rectángulo é o mesmo valor entre os seus dous toques opostos, e a súa liña `DEBUG` tamén pon `DIA ERROR`. Un rectángulo palpado só nun eixe (un nervio ou unha rañura) ten un único eixe atopado: a súa desviación é `#190` e o seu erro de tamaño é `#191`.

Os posprocesadores de Fanuc, Haas, Sinumerik, Mazak, Doosan DNM e Tormach escriben o palpado. Os posprocesadores de Heidenhain e Carvera rexeitan o palpado. Un script de posprocesador que non pode escribir un movemento de palpado rexéitase cunha mensaxe que o nomea ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused") (este script non define onProbeMove e non pode escribir un movemento de palpado, polo que se rexeita a operación de palpado). O posprocesador de Tormach informa dos erros de tamaño dun furado, dun saínte e dun rectángulo. Os demais posprocesadores só fixan ou comproban o centro.

**As proteccións.**

- Cada movemento do estilete compróbase contra o modelo: unha bóla que se aproxime á peza máis que o seu raio en calquera punto antes ou despois do contacto previsto é un estilete forzado a través do material, márcase como corte non desexado na peza e o posprocesado queda retido. Se o corpo do palpador está modelado, tamén se comproba por riba do estilete.
- Márcase unha distancia de palpado superior a 2 mm ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)") (a busca pode pasar do contacto previsto máis do sobrepercorrido que se considera seguro para un estilete; o posprocesado non queda retido).

**Rexeitamentos habituais:** "the back-off must not exceed the approach clearance" (o retroceso non debe superar a distancia de seguridade na aproximación); "probe feeds must be positive and the measuring feed no faster than the seek" (os avances de palpado deben ser positivos e o de medición non máis rápido que o de busca); "an edge is probed along X or Y, not Z" (unha aresta pálpase en X ou en Y, non en Z); "a corner takes one X touch and one Y touch" (unha esquina leva un toque en X e un en Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (nun furado dese raio non collen a bóla do estilete e o seu retroceso); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (un saínte ou caixeado rectangular precisa un tamaño en X ou en Y; o valor cero omite un eixe); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (nun caixeado desa anchura en X non collen a bóla do estilete e o seu retroceso); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (o plano seguro en Z non salva a parte superior do elemento palpado coa marxe da bóla do estilete e a aproximación); "the probe tolerance must be positive" (a tolerancia de palpado debe ser positiva); "the work offset to set must be one of G54..G59" (o cero peza que se vai fixar debe ser un dos deste intervalo).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
