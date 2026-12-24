+++
title = "Avances e velocidades"
description = "Velocidade de corte, avance por dente, contacto da fresa e adelgazamento da labra, e onde CamCraft os garda e os limita."
weight = 1
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Os avances e as velocidades son os dous números que deciden se un corte é rápido, limpo e viable: a que velocidade xira a ferramenta e a que velocidade se move.

## Os principios

A **Surface speed** é a velocidade á que o fío de corte se despraza polo material no diámetro exterior da ferramenta. Depende do material da peza e do material da ferramenta, non do tamaño da ferramenta. O **avance por dente** (`fz`) é a cantidade de material que arrinca cada dente por revolución. Se é demasiado pequeno, o fío roza en lugar de cortar e desgástase; se é demasiado grande, sobrecárgase.

As dúas fórmulas que os converten en axustes da máquina:

- velocidade de xiro do fuso: `n = Vc x 1000 / (pi x D)`, con `Vc` en m/min, `D` en mm e `n` en rpm (en unidades imperiais, `n = Vc x 12 / (pi x D)` con `Vc` en pés por minuto e `D` en polgadas);
- velocidade de avance: `vf = fz x z x n`, onde `z` é o número de dentes.

**Contacto da fresa.** O contacto radial (`ae`, a distancia lateral entre pasadas) é a parte do diámetro que está no corte cara ao lado; o contacto axial (`ap`, a profundidade de pasada) é a profundidade. Unha gran profundidade axial cun contacto radial pequeno é a forma habitual de aproveitar toda a lonxitude de corte.

**Adelgazamento da labra.** Cando o contacto radial é menor que a metade do diámetro, cada dente sae do corte antes de ter arrincado unha labra de grosor completo. A labra real é máis fina que `fz`. Nun corte con ombreiro en escuadra, a relación é `2 x sqrt(r - r^2)`, con `r = ae / D`. Para manter o grosor de labra previsto con distancias laterais pequenas entre pasadas, aumente o avance programado segundo a inversa desa relación. A compensación ten un límite: con distancias laterais moi pequenas o factor dispárase, polo que se mantén limitado.

**Avances de penetración e de rampla.** A penetración carga a ferramenta axialmente, que é onde unha fresa cilíndrica con mango é máis débil e de onde as labras non poden escapar, polo que o avance de penetración é moito menor que o avance de corte. Unha entrada en rampla ou en hélice reparte o descenso ao longo dunha traxectoria máis longa.

**Interpretar o corte.** Un son constante e uniforme é o correcto. Un chío ou unha vibración indican que a velocidade ou o contacto da fresa non son axeitados. As labras deben saír como virutas enroladas limpas e de cor uniforme. As labras azuis ou escuras no aceiro, ou as labras fundidas e soldadas no aluminio, indican demasiada calor para o avance empregado. Son indicios para os primeiros cortes, non números.

**Unha máquina menos ríxida** precisa menos contacto da fresa e un avance menor antes que unha velocidade menor. Reducir o contacto radial adoita ser o primeiro cambio.

## Que fai CamCraft

Na lapela **Feeds** dunha operación:

- **Spindle speed** móstrase e pode editarse en rpm, ou como velocidade de corte segundo o diámetro da ferramenta: m/min nun documento en milímetros, pés de superficie por minuto (SFM) nun en polgadas. A velocidade gárdase na ferramenta.
- **Feed** e **Plunge feed** son números independentes na operación.
- **Climb milling** é unha caixa de verificación (consulte [Estratexia de traxectorias](@/guide/fundamentals/toolpath-strategy.md)).
- O grupo **Cutting data** contén o material da peza do documento, o material do fío da ferramenta (HSS ou metal duro) e o número de dentes. Cando os tres están indicados, **Suggested** mostra unhas rpm e un avance iniciais segundo as fórmulas anteriores. Non cambia nada ata que prema **Apply suggestion**, e a aplicación é un único paso que se pode desfacer.
- `camcraft-tools speeds` rexeita un diámetro de ferramenta que sexa cero, negativo, non finito ou superior a 1000 mm, así como un diámetro tan pequeno que a velocidade de xiro do fuso ou o avance provoquen un desbordamento. Nese caso non mostra ningunha cifra. A mensaxe de rexeitamento indica o material da ferramenta e o diámetro. O comando acepta un diámetro maior que 0 e de ata 1000 mm. **Suggest feeds and speeds** da biblioteca de ferramentas tamén rexeita un diámetro que non sexa maior que cero.
- Os números da suxestión proveñen dunha pequena táboa integrada de grupos de materiais de peza, entre eles metais, plásticos e materiais derivados da madeira para router, con valores iniciais conservadores. Son un punto de partida, non un límite. A suxestión respecta o límite do fuso da máquina da configuración. Se non hai ningunha máquina montada, respecta o límite do ficheiro de máquina predeterminado, que é aquel co que o posprocesador comproba a configuración, de modo que as rpm suxeridas se poden posprocesar. As notas indícano entón ("no machine is mounted on this setup: the post checks it against the default machine file" (non hai ningunha máquina montada nesta configuración: o posprocesador compróbaa co ficheiro de máquina predeterminado)). A táboa non abrangue todos os tipos de ferramenta: cando non pode facer unha suxestión, indícao nomeando o tipo.
- A compensación do adelgazamento da labra só se aplica cando a operación declara unha carga de contacto óptima. O desbaste adaptativo fai iso.
- As ferramentas de torno poden declarar unha velocidade de corte constante e un avance por revolución; o posprocesador escribe entón velocidade de corte constante cun límite máximo de rpm.

**Límites que CamCraft fai cumprir.** A suxestión axústase ao intervalo de velocidades do fuso e ao avance máximo declarados pola máquina montada, e cada un destes recortes noméase na suxestión. Ademais, o control previo do programa rexeita posprocesar unha operación cuxa ferramenta xire por riba ou por debaixo das rpm declaradas pola máquina, e unha cuxa potencia estimada no fuso supere a potencia declarada pola máquina (só cando a máquina, o material, os dentes e o contacto da fresa están todos declarados; CamCraft non afirma nada a partir dun número non declarado).

Unha configuración que fai xirar a peza tamén pode declarar un **límite de rpm da suxeición de pezas** (o valor admisible do prato ou da pinza). Con velocidade de corte constante, o máximo de rpm pasa a ser o menor entre o da máquina, o da ferramenta e o da suxeición de pezas. Con rpm constantes, unha operación que supere ese límite rexéitase cunha mensaxe que a nomea, non se recorta ao límite, porque o corte se planificou a esa velocidade. Isto inclúe o torneado nunha fresadora coa peza montada no fuso, que require o valor admisible da pinza. O fresado normal non fai xirar a peza. Consulte [Configuracións](@/guide/set-up/setups.md) e [Suxeición de pezas](@/guide/set-up/workholding.md).

CamCraft non mide o son nin a cor das labras e non modela a rixidez da máquina. No primeiro corte é onde se comproba se os números son axeitados.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
