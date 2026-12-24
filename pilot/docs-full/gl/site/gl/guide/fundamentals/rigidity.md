+++
title = "Rixidez, vibracións e flexión"
description = "Por que as ferramentas longas, as paredes delgadas e os amarres pouco firmes dan un mal corte, e que cambiar."
weight = 4
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Os principios

**Relación entre lonxitude e diámetro da ferramenta.** Unha ferramenta dóbrase como unha viga en voladizo: a flexión medra co cubo do seu voo e diminúe coa cuarta potencia do seu diámetro. Cun voo superior a aproximadamente catro veces o seu diámetro, unha ferramenta necesita cortes máis lixeiros, e por riba de seis, máis ou menos, necesita cortes moito máis lixeiros. Unha ferramenta flexionada corta unha parede cónica e deixa a peza máis ancha abaixo ca arriba.

**Paredes e fondos delgados.** Unha parede delgada flexiona afastándose da ferramenta, recupera a súa posición e entón sofre outro corte, o que produce vibracións, medidas deficientes e un acabado basto. Un fondo delgado fai o mesmo baixo carga axial.

**Deixe material para dar rixidez e faga o seu acabado ao final.** Faga o desbaste mentres a peza aínda é un bloque groso e ríxido. Deixe unha sobremedida para o acabado e faga o corte dos elementos delgados á medida nunha pasada final lixeira, preferiblemente en varias pasadas pouco profundas, para que a parede estea apoiada no material sen cortar que hai por debaixo da ferramenta.

**Movemento da peza.** O corte libera tensións no material, e o aperte pode deformar unha peza delgada. Desbastar os dous lados antes de facer o acabado de calquera deles, e afrouxar e volver apertar lixeiramente antes dunha pasada de acabado, son formas habituais de deixar que se asente.

**Cando aparece vibración (chatter).** A vibración é autoexcitada: un ton regular e unha superficie ondulada. Cambie unha soa cousa de cada vez: reduza o contacto radial da ferramenta co material, acurte o voladizo, comprobe a suxeición de pezas e despois suba ou baixe un pouco a velocidade de xiro do fuso (a velocidade que evita unha resonancia atópase probando). Reducir o avance coa mesma velocidade adoita empeoralo, porque a labra queda demasiado fina.

## Que fai CamCraft

- **Stock to leave** na pestana Passes é a sobremedida para o acabado: o desbaste detense a esa distancia antes de chegar ao modelo, e unha operación posterior remátaa. Programe o acabado en último lugar; consulte [Orde das operacións](@/guide/check-and-post/order-of-operations.md).
- **Pontes de suxeición no contorneado** (número de pontes, largura e altura) manteñen unida á peza en bruto unha peza perfilada mentres se corta o seu contorno.
- **A distancia lateral entre pasadas, a profundidade de pasada e o contacto da fresa co material** defínense en cada operación, así que unha pasada de acabado lixeira nunha parede delgada é unha operación separada cos seus propios axustes.
- **Os portaferramentas e o voladizo** gárdanse na ferramenta, e compróbanse as colisións con eles ([Selección de ferramentas](@/guide/fundamentals/tool-selection.md)).
- **Workholding** e os útiles de suxeición pertencen ao amarre, e compróbanse as colisións cos útiles; consulte [Suxeición de pezas](@/guide/set-up/workholding.md).

CamCraft non modela a flexión da ferramenta, a flexión da peza nin a vibración. Non pode advertilo de que unha parede é demasiado delgada ou unha ferramenta demasiado longa para un corte. Ese criterio, e a comprobación do primeiro corte, corresponden a vostede.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
