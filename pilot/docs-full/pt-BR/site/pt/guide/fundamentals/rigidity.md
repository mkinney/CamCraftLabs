+++
title = "Rigidez, trepidação e deflexão"
description = "Por que ferramentas longas, paredes finas e uma fixação da peça frouxa prejudicam o corte, e o que mudar."
weight = 4
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Os princípios

**Relação entre comprimento e diâmetro da ferramenta.** Uma ferramenta flexiona como uma viga em balanço: a deflexão cresce com o cubo do comprimento em balanço e diminui com a quarta potência do diâmetro. Com um balanço acima de aproximadamente quatro vezes o diâmetro, a ferramenta precisa de cortes mais leves, e acima de cerca de seis vezes precisa de cortes muito mais leves. Uma ferramenta defletida corta uma parede inclinada, deixando a peça mais larga embaixo do que em cima.

**Paredes e fundos finos.** Uma parede fina cede e se afasta da ferramenta, volta à posição e então sofre um novo corte, o que causa trepidação, erro de medida e um acabamento ruim. Um fundo fino faz o mesmo sob carga axial.

**Deixe material para dar rigidez e faça o acabamento dele por último.** Faça o desbaste enquanto a peça ainda é um bloco espesso e rígido. Deixe um sobremetal para o acabamento e corte os elementos finos na medida em um passe final leve, de preferência em vários passes rasos, para que a parede fique apoiada no material ainda não cortado abaixo da ferramenta.

**Movimentação da peça.** O corte libera tensões no material, e a fixação pode deformar uma peça fina. Fazer o desbaste dos dois lados antes do acabamento de qualquer um deles, e afrouxar e reapertar levemente a peça antes de um passe de acabamento, são formas comuns de deixá-la assentar.

**Quando houver trepidação.** A trepidação é uma vibração autoexcitada: um som de tom regular e uma superfície ondulada. Mude uma coisa de cada vez: reduza o engajamento radial, encurte o balanço, verifique a fixação da peça e depois aumente ou diminua um pouco a velocidade de rotação (a velocidade que evita uma ressonância é encontrada por tentativa). Reduzir o avanço mantendo a mesma velocidade geralmente piora o problema, porque o cavaco fica fino demais.

## O que o CamCraft faz

- **Stock to leave** na aba Passes é o sobremetal para o acabamento: o desbaste para antes de chegar ao modelo, a essa distância dele, e uma operação posterior faz o acabamento. Coloque o acabamento por último na ordem; consulte [Ordem das operações](@/guide/check-and-post/order-of-operations.md).
- **Pontes de fixação no contorno** (quantidade, largura e altura das pontes) mantêm uma peça perfilada presa à matéria-prima durante o corte do seu perímetro externo.
- **Passo lateral, profundidade de corte e engajamento** são definidos por operação; portanto, um passe de acabamento leve em uma parede fina é uma operação separada, com configurações próprias.
- **Porta-ferramentas e balanço** são armazenados na ferramenta, e as colisões com eles são verificadas ([Seleção de ferramentas](@/guide/fundamentals/tool-selection.md)).
- **Workholding** e os dispositivos de fixação da peça pertencem à preparação, e as colisões com os dispositivos de fixação da peça são verificadas; consulte [Fixação da peça](@/guide/set-up/workholding.md).

O CamCraft não modela a deflexão da ferramenta, a flexão da peça nem a trepidação. Ele não pode avisar que uma parede é fina demais ou que uma ferramenta é longa demais para um corte. Essa avaliação, e a verificação do primeiro corte, são suas.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
