+++
title = "Selección de ferramentas e alcance"
description = "Como escoller a ferramenta máis curta que chegue, e como CamCraft comproba o alcance e os portaferramentas."
weight = 2
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Os principios

**A ferramenta máis curta que chegue.** A rixidez dunha ferramenta diminúe co cubo da súa lonxitude sen apoio. Use a ferramenta máis curta e o menor voladizo (a lonxitude desde a cara do portaferramentas ata a punta) que cheguen ao elemento máis fondo con folgo para o portaferramentas. Consulte [Rixidez](@/guide/fundamentals/rigidity.md).

**Diámetro en relación coa peza.** Unha ferramenta non pode cortar unha esquina interior máis viva que o seu propio raio, así que o menor raio de esquina interior limita a maior ferramenta que pode facer o acabado desa esquina. O desbaste pode usar unha ferramenta maior; unha máis pequena limpa despois o que queda (mecanizado do material restante, consulte [Estratexia de traxectoria](@/guide/fundamentals/toolpath-strategy.md)). Nun caixeado estreito, a ferramenta tamén debe caber na largura máis estreita con espazo para moverse.

**Labios e material.** Menos labios deixan máis espazo para as labras, o que convén a materiais brandos e pegañentos e a rañuras fondas. Máis labios permiten un avance maior co mesmo avance por dente e dan un acabado máis fino en materiais máis duros. O metal duro traballa máis rápido e é máis ríxido que o HSS, pero descantíllase con máis facilidade ante golpes.

**Folgo do portaferramentas.** O portaferramentas é máis ancho que a ferramenta de corte. Ao baixar xunto a unha parede ou dentro dun caixeado, o portaferramentas ou o mango poden bater contra a peza ou contra unha brida antes que a punta.

## Que fai CamCraft

Unha ferramenta garda o seu diámetro, a lonxitude de corte, o diámetro e a lonxitude do mango, o diámetro e a lonxitude do portaferramentas, o número de labios, o material do fío e se ten corte no centro. Un portaferramentas tamén pode ser un corpo modelado, unha malla ou un perfil debuxado, e entón as comprobacións len o corpo en lugar dun cilindro simple.

- **No tradeado, o alcance compróbase ao xerar.** Unha broca non pode entrar no material máis do que permite a súa lonxitude útil de corte, e o seu portaferramentas debe quedar libre da peza en bruto en todos os movementos. As dúas comprobacións rexeitan o caso indicando o nome na mensaxe, antes de que a traxectoria poida chegar ao posprocesador.
- **As notas de alcance no fresado** identifican un caixeado, Adaptive, Offset ou 2D contour que corta a máis profundidade que a lonxitude de corte da ferramenta. A nota por si soa non bloquea o posprocesado; iso decídeno as comprobacións de colisión do mango e do portaferramentas.
- **As colisións compróbanse no programa simulado.** A simulación marca os movementos nos que o mango ou o portaferramentas atravesan material, nos que un movemento fai pasar a ferramenta a través dun útil de suxeición e nos que un avance rápido atravesa o material en bruto. Os movementos marcados sinálanse na área de visualización, e un programa con marcas non se posprocesa. Un movemento lese á altura de cada un dos seus puntos, incluídos os arcos e as hélices: unha retirada helicoidal ou unha fresa para tallar roscas que sobe desde o fondo dun burato indícase polo nome cando o seu mango ou portaferramentas pasa por unha parede por debaixo do alto desta, e un arco que só baixa máis alá dunha parede despois de tela superado non se indica.
- **Os límites de ferramenta da máquina** (lonxitude e diámetro de ferramenta que admite o almacén) compróbanse contra a máquina montada cando esta os declara.

O que CamCraft non ten é un informe separado sobre "the smallest inside radius in this part against your tool" (o menor raio interior desta peza fronte á súa ferramenta). Unha ferramenta demasiado grande para unha esquina simplemente deixa material nela; **Deviate** mostra o material que queda, e o mecanizado do material restante cunha ferramenta máis pequena pode retiralo.

Consulte [Operacións](@/guide/operations/_index.md) e o [glosario](@/guide/reference/glossary.md) para os termos sobre portaferramentas e voladizo.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
