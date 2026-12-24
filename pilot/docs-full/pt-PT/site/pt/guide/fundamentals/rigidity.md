+++
title = "Rigidez, trepidação e deflexão"
description = "Porque é que ferramentas compridas, paredes finas e uma fixação da peça com folga prejudicam o corte, e o que mudar."
weight = 4
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Os princípios

**Relação entre comprimento e diâmetro da ferramenta.** Uma ferramenta flete como uma viga em consola: a deflexão cresce com o cubo do comprimento em balanço e diminui com a quarta potência do diâmetro. Com um balanço acima de aproximadamente quatro vezes o diâmetro, a ferramenta precisa de cortes mais ligeiros, e acima de cerca de seis vezes precisa de cortes muito mais ligeiros. Uma ferramenta fletida corta uma parede inclinada, deixando a peça mais larga em baixo do que em cima.

**Paredes e fundos finos.** Uma parede fina cede e afasta-se da ferramenta, volta à posição e depois é cortada novamente, o que provoca trepidação, erros de cota e um mau acabamento. Um fundo fino faz o mesmo sob carga axial.

**Deixe material para dar rigidez e faça o acabamento dele em último lugar.** Faça o desbaste enquanto a peça ainda é um bloco espesso e rígido. Deixe um sobre-metal para o acabamento e corte os elementos finos à cota num passe final ligeiro, de preferência em vários passes pouco profundos, para que a parede fique apoiada no material ainda não cortado abaixo da ferramenta.

**Movimentação da peça.** O corte liberta tensões no material, e o aperto pode deformar uma peça fina. Fazer o desbaste dos dois lados antes do acabamento de qualquer um deles, e desapertar e voltar a apertar ligeiramente a peça antes de um passe de acabamento, são formas comuns de a deixar assentar.

**Quando houver trepidação.** A trepidação é uma vibração autoexcitada: um som de tom regular e uma superfície ondulada. Mude uma coisa de cada vez: reduza o envolvimento radial, encurte o balanço, verifique a fixação da peça e depois aumente ou diminua um pouco a velocidade de rotação (a velocidade que evita uma ressonância encontra-se por tentativas). Reduzir o avanço mantendo a mesma velocidade geralmente agrava o problema, porque a apara fica demasiado fina.

## O que o CamCraft faz

- **Stock to leave** no separador Passes é o sobre-metal para o acabamento: o desbaste para antes de chegar ao modelo, a essa distância dele, e uma operação posterior faz o acabamento. Coloque o acabamento em último lugar na ordem; consulte [Ordem das operações](@/guide/check-and-post/order-of-operations.md).
- **Pontes de fixação no contorno** (quantidade, largura e altura das pontes) mantêm uma peça perfilada presa à matéria-prima enquanto o seu perímetro exterior é cortado.
- **Passo lateral, profundidade de corte e envolvimento da fresa** são definidos por operação; assim, um passe de acabamento ligeiro numa parede fina é uma operação separada, com as suas próprias definições.
- **Os porta-ferramentas e o balanço** são guardados na ferramenta, e as colisões com eles são verificadas ([Seleção de ferramentas](@/guide/fundamentals/tool-selection.md)).
- **Workholding** e os dispositivos de fixação da peça pertencem à preparação, e as colisões com os dispositivos de fixação da peça são verificadas; consulte [Fixação da peça](@/guide/set-up/workholding.md).

O CamCraft não modela a deflexão da ferramenta, a flexão da peça nem a trepidação. Não o pode avisar de que uma parede é demasiado fina ou de que uma ferramenta é demasiado comprida para um corte. Essa avaliação, e a verificação do primeiro corte, são da sua responsabilidade.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
