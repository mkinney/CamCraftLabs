+++
title = "Fixação da peça e dispositivos de fixação da peça"
description = "Tornos para máquinas, placas, acessórios, buchas e dispositivos de fixação da peça importados, e o que as verificações fazem com eles."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Um dispositivo de fixação da peça é aço em que a máquina não pode bater. O CamCraft mantém-no nas verificações de colisão: a barreira do pós-processamento lê os dispositivos de fixação da peça em tempo real, pelo que uma ferramenta ou um porta-ferramenta que atingiria um mordente do torno para máquinas ou um grampo é recusado, com indicação do nome, antes de qualquer pós-processamento. Modelar a fixação da peça é o que torna uma verificação digna de confiança. Um dispositivo de fixação da peça nunca é maquinado; uma operação cuja origem é um dispositivo de fixação da peça é recusada.

Tudo o que se segue é adicionado no nó {{ <icon name="tree-fixture" /> }} **Fixtures** da preparação, no navegador (cada preparação tem os seus), e cada posicionamento ou edição é um único passo de anulação. Cada ação tem também uma ferramenta MCP, indicada em cada tipo.

## Tornos para máquinas integrados

**Add built-in vise…** abre uma caixa de diálogo com uma lista de tamanhos (largura do mordente) e uma lista **5-axis self-centering**. Um torno para máquinas padrão tem um mordente fixo e um mordente móvel; um torno para máquinas autocentrante fecha os dois mordentes em direção ao seu centro, de modo que a matéria-prima fica centrada. **Place** coloca-o na máquina, ajustado à matéria-prima da preparação: antes de posicionar, a caixa de diálogo mostra onde o torno para máquinas vai ficar e quanto os mordentes se abrem, ou informa que a preparação ainda não tem matéria-prima (e disponibiliza **Open the Stock page**). Com **Fit to the stock** assinalado, **Turn about Z (yaw)** aceita quartos de volta (`0`, `90`, `180` ou `270` graus), para que os mordentes apertem segundo Y ou X; se a matéria-prima for demasiado larga na rotação atual e uma rotação de 90 graus permitir o ajuste, a mensagem de recusa indica essa rotação.

Na linha do torno para máquinas, **Jaw opening** com **Set opening** edita a abertura, e **Open to stock** fecha o mordente móvel contra a matéria-prima. MCP: `add_builtin_vise` (com `turn_deg` opcional quando `fit_to_stock` é true), `set_vise`.

## Acessórios

**Add accessory…** adiciona calços paralelos, um bloco 1-2-3, um bloco escalonado, um grampo de aperto ou um mordente macio, cada um gerado a partir de algumas dimensões que pode editar mais tarde. MCP: `add_accessory`, `set_accessory`.

Um mordente macio pode partir de uma de nove predefinições de tamanhos padrão: mordentes de 4 in com 4 x 2 x 1 e 4 x 1.5 x 1, um mordente de 5 in com 5.2 x 2 x 1, mordentes de 6 in com 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 e 6 x 2.5 x 1, e mordentes de 8 in com 8 x 3 x 1 e 8 x 3 x 1.5 (comprimento x altura x espessura, em polegadas). A lista é uma facilidade, não um catálogo de fabricante. Um mordente regista também a distância entre centros dos parafusos, o parafuso (texto simples com 40 caracteres no máximo) e o material, `aluminum` ou `steel`. A distância entre centros dos parafusos tem de ser positiva e menor do que a largura do mordente. Ainda nada lê o material. No MCP, `add_accessory` aceita `preset`; `add_accessory` e `set_accessory` aceitam `bolt_centres`, `screw` e `material`. Os projetos mais antigos são carregados sem alterações.

![Torno para máquinas integrado de seis polegadas a prender a matéria-prima sobre calços paralelos, com trajetórias do utensílio de faceamento e de contorno que passam livres dos mordentes](../../../images/guide/workholding-vise-toolpath.png)

A mesma caixa de diálogo adiciona uma bucha de torno: uma bucha de 3 mordentes, uma bucha de 4 mordentes ou uma bucha de pinça. Com **Fit to the stock** assinalado, a bucha fecha sobre a matéria-prima redonda da preparação, com a sua face na parte inferior da matéria-prima; a caixa abre já assinalada quando a matéria-prima é redonda. Uma bucha de mordentes tem mais duas opções:

- **Grip**: **Outside** (os mordentes fecham sobre a peça) ou **Inside (in a bore)** (os mordentes abrem dentro do furo interno da peça; o diâmetro de aperto é o desse furo, e os mordentes estendem-se para dentro a partir dele). Um aperto interior é posicionado por posição, porque a matéria-prima não indica o seu furo interno.
- **Step height** e **Step depth**: mordentes escalonados. A peça apoia-se no degrau, pelo que a face de uma bucha ajustada fica abaixo da matéria-prima a uma distância igual à altura do degrau. Deixe ambos em 0 para mordentes lisos.

## Placas de fixação e tornos para máquinas modulares

**Add fixture plate…** adiciona uma placa com grelha de furos (placa de ferramental): tamanho, passo dos furos, desvio do primeiro furo e rosca. As posições na grelha são designadas como as células de uma folha de cálculo. A linha de uma placa disponibiliza **Add mod vise pair…**: um bloco de mordente fixo e um ajustável, aparafusados nos furos escolhidos da grelha, com **Place pair**. **Edit jaw block…** tem **Set figures** e **Re-fit to stock**. Numa placa importada, a grelha pode ser detetada. As placas integradas são desenhadas maciças (furos preenchidos), o que é o lado seguro para as verificações. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Dispositivos de fixação da peça importados e a biblioteca

**Import fixture…** lê um ficheiro de malha ou STEP como dispositivo de fixação da peça. Os passos para um modelo de fabricante (verificação das unidades, orientação, posicionamento) estão na [página de dispositivos de fabricantes](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** guarda um dispositivo de fixação da peça (pergunta antes de substituir uma entrada com o mesmo nome) e **Insert from library…** coloca um dispositivo guardado noutra preparação ou documento. MCP: `add_fixture`.

As janelas da biblioteca mostram o ficheiro da biblioteca na parte superior e mantêm os botões num rodapé fixo. **Save fixture to library** tem uma caixa de verificação para cada dispositivo de fixação da peça da preparação, uma opção **Placed by** (**Model origin** ou **Bottom centre**) e um campo **Note** opcional. **Insert from library** apresenta a lista dos dispositivos de fixação da peça guardados, com o número de facetas e a nota de cada um, e recebe o ponto zero (X, Y, Z e três rotações) onde o dispositivo de fixação da peça será colocado na preparação. As perguntas **Replace in the library** e **Delete from the library** abrem sobre a janela: uma eliminação altera o ficheiro da biblioteca e não pode ser anulada. Enter não responde a nenhuma das perguntas; clique em **Replace** ou em **Delete**; Cancel ou Escape mantém a janela e descarta apenas a pergunta.

Posicione um dispositivo de fixação da peça na respetiva linha com **Place…** (X, Y, Z e guinada) ou com **Locate part…**, que une por restrição uma face ou um vértice da peça a uma face ou um vértice do dispositivo de fixação da peça (de uma a três restrições, como um fundo, um mordente e um batente). Um posicionamento que coloque a peça, ou a matéria-prima, dentro do dispositivo de fixação da peça gera um aviso que indica o nome de ambos e um ponto próximo da sobreposição. É um aviso, não uma recusa, porque muitas vezes um torno para máquinas é desenhado fechado sobre uma peça nominal.

## Fixação da peça no torneamento

Uma bucha é um acessório integrado (acima) ou um dispositivo de fixação da peça importado ou da biblioteca. Deixe **Fixed (does not turn with the part)** desmarcado para uma bucha, que roda com a peça. Marque-o para um contraponto ou uma mesa da máquina, que fica imóvel enquanto um eixo rotativo roda a peça e é verificado no referencial da máquina.

Uma preparação de torno ou de torno-fresadora (com ferramentas motorizadas) também tem **Workholding max rpm** na página Setups (**Apply rpm** / **Clear rpm**), o máximo nominal da bucha ou da pinça. Este máximo é respeitado da seguinte forma:

- A velocidade de corte constante (G96) é limitada ao menor dos máximos da máquina, da ferramenta e da fixação da peça.
- Uma operação de rpm constantes (G97) acima desse máximo é recusada no pós-processamento, nunca limitada sem aviso: o corte foi planeado com essas rpm, por isso a correção cabe-lhe a si.
- A rotação da peça no eixo C (ferramentas motorizadas) é avaliada comparando a velocidade do eixo C da máquina com o limite.

MCP: `set_workholding_max_rpm`.

O corpo de um porta-ferramenta de torno também é avaliado em relação à fixação da peça da preparação: os mordentes da bucha, que rodam com a peça, e o aço que fica imóvel, como um contraponto ou uma luneta fixa. Quando um 4.º eixo que roda a peça em torno de X indexa, o pós-processamento verifica se a peça em rotação passa livre da face à qual o eixo rotativo está aparafusado e dos dispositivos de fixação da peça fixos ao longo dele. Uma colisão faz com que o pós-processamento seja recusado, com o nome do item atingido indicado, e o aço imóvel que a verificação de rotação não consegue ler é indicado pelo nome como não avaliado.

## Router e plasma

O CamCraft não tem modelo de mesa de vácuo nem de ripas. Para uma chapa plana num router, [Sheet job](@/guide/check-and-post/machines.md) indica a chapa, onde fica o ponto zero de Z (o topo da chapa ou a placa de sacrifício), quanto o corte passante pode avançar na placa de sacrifício e a distância de segurança dos grampos. Os dispositivos de fixação da peça são aço a evitar; por isso, um parafuso ou um grampo pode ser modelado como um dispositivo de fixação da peça importado ou acessório, e nada segura a chapa por si.

## Quando a matéria-prima muda

Um dispositivo de fixação da peça é ajustado à matéria-prima uma única vez. Não se move quando mais tarde altera o tamanho ou o lugar da matéria-prima. Se um torno para máquinas, calços paralelos, uma chapa grossa, um bloco ou uma bucha de aperto ficar então afastado da matéria-prima ou sobreposto a ela, o cartão Issues indica qual e em quanto, e o pós-processamento fica bloqueado. Prima **Seat on the stock**, ou **Part hangs here** se nada suporta a peça e são os mordentes que a seguram. Quando a matéria-prima saiu por completo do único torno para máquinas ou de cima do único bloco, a linha indica a distância: volte a ajustar o dispositivo de fixação à matéria-prima, ou mova-o para lá. Uma bucha de aperto que não consegue fechar sobre a nova matéria-prima, como sobre um bloco retangular, também bloqueia o pós-processamento: utilize uma bucha ou uma matéria-prima que sirva, ou mostre os mordentes reais com um dispositivo de fixação da peça importado. O assento de um dispositivo de fixação da peça importado ou desenhado não é verificado aqui: verifique-o por si.

## Dispositivos de fixação da peça apoiados uns nos outros

Na máquina, um bloco ou um torno para máquinas assenta sobre o que está por baixo dele. Quando o modelo mostra uma folga entre um dispositivo de fixação da peça sob a peça e o dispositivo de fixação por baixo dele, o inferior está mais alto na máquina do que no modelo, e um corte poderia atingi-lo. O pós-processamento fica então bloqueado: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** mostra a mesma linha. Corrija as alturas com **Place…**. Se a folga também existir na máquina, prima **Gap is right**. Essa resposta é válida apenas para esta distância: outra folga volta a perguntar. Quando uma grelha tem demasiadas faces para ler, a mensagem indica o nome de cada dispositivo de fixação da peça que não foi avaliado: compare essas alturas com a máquina antes de confirmar. O dispositivo de fixação mais baixo assenta na mesa da máquina e não precisa de resposta. Um pino, um parafuso ou uma porca que apenas está pendurado na chapa grossa não suporta nada: a mensagem indica então que o dispositivo de fixação "rests only on" ele, "which is not shown to stand". Só conta um contacto plano e horizontal. Uma barra redonda, um bloco em V ou uma cunha "touches ... on a line or a slope only" ou apresenta uma distância, mesmo quando a sua altura está correta: compare-o com a máquina e prima **Gap is right**. Um grampo com ar por baixo não é avaliado. MCP: `confirm_fixture_gap`.

## Segundas preparações

**New setup** com **Carry stock and WCS over** marcado copia a matéria-prima e a deslocação do zero peça; reposicione a cópia para descrever o novo aperto. Uma preparação cuja origem da matéria-prima é o que a preparação anterior deixou avalia os seus dispositivos de fixação da peça em relação a esse corpo herdado. Um mordente de torno para máquinas ou um grampo que fique dentro de material que a preparação anterior deixou por cortar é recusado: o dispositivo de fixação da peça da preparação "stands inside the stock carried from" (está dentro da matéria-prima herdada da) preparação anterior, por isso mova o dispositivo de fixação da peça ou volte a verificar a fixação.

**Fit to the stock**, **Open to stock** e os ajustes dos calços paralelos, da bucha e do torno para máquinas modular também usam esse corpo herdado. Quando a primeira preparação fez o faceamento do topo e a segunda vira a peça, o torno para máquinas fica por baixo do lado faceado e os mordentes fecham sobre o que está entre eles. Se uma operação da preparação anterior estiver desatualizada, o ajuste é recusado, com o nome da operação indicado: gere-a primeiro ou coloque o torno para máquinas por posição.

Um torno para máquinas integrado numa preparação deste tipo tem de estar colocado de acordo com essa matéria-prima. A peça tem de assentar no fundo do torno para máquinas, ou em calços paralelos apoiados no fundo, e os dois mordentes têm de lhe tocar. Caso contrário, o cartão Issues indica o que está errado e em quanto, a verificação dos dispositivos de fixação da peça não é aprovada e o pós-processamento fica retido. Há duas respostas:

- **Seat on the stock** move o torno para máquinas com os respetivos calços paralelos e fecha os mordentes, num único passo de anulação. Nada se move antes de o premir.
- **Part hangs here** declara que nada suporta a peça e que os mordentes a seguram a esta altura, por exemplo, porque retirou os calços paralelos. Abrange apenas a altura. Quando a matéria-prima, os mordentes, os calços paralelos ou o torno para máquinas mudam, o CamCraft volta a perguntar.

Uma peça que assente numa placa de fixação, num bloco ou em calços paralelos sem um torno para máquinas tem de tocar num deles. Um grampo ou um batente na placa de fixação não altera isso. O fundo do alojamento de um mordente mole também conta. O CamCraft ainda não verifica sobre o que assentam os dispositivos de fixação da peça: quando um torno para máquinas ou um bloco está sobre uma placa de fixação com uma folga, o pós-processamento indica-lhe que verifique essas alturas.

Quando a preparação anterior separou por corte a peça da respetiva moldura, só o pedaço que contém a peça fica preso. A moldura continua na matéria-prima da preparação: atribua à preparação a sua própria matéria-prima para colocar um grampo onde estava a moldura. O assento de um torno para máquinas importado não é verificado, e o pós-processamento indica-o. Compare o modelo com a máquina e prima **I checked the seat**: a linha desaparece até que a matéria-prima, uma peça ou um dispositivo de fixação da peça mude. Uma barra redonda deitada que foi cortada numa preparação anterior tem a mesma resposta, porque os seus lados redondos só são conhecidos com uma precisão de cerca de meio milímetro. O que estiver mais afastado fica retido, com a indicação da distância. MCP: `seat_fixture`.

Os mordentes moles para a op 2 são um acessório na segunda preparação. Consulte [Preparações](@/guide/set-up/setups.md).

## Recusas comuns

| O que fez | O que aparece | Solução |
|---|---|---|
| Uma ferramenta ou um porta-ferramenta alcança um dispositivo de fixação da peça | a linha de problema da verificação do pós-processamento `<operation>: <hit>`, que indica o movimento e o aço atingido | mova o dispositivo de fixação da peça ou altere a trajetória do utensílio ou a ferramenta |
| Um dispositivo de fixação da peça não pode ser avaliado (uma malha aberta) | o dispositivo de fixação da peça é avaliado pela sua caixa delimitadora, que, em caso de erro, tende a indicar colisão | repare a malha ou aceite a caixa |
| Colocou um dispositivo de fixação da peça dentro da peça ou da matéria-prima | aviso: a peça "would sit inside the fixture" (ficaria dentro do dispositivo de fixação da peça), ou a matéria-prima "would sink into the fixture" (penetraria no dispositivo de fixação da peça) | volte a posicioná-lo ou refaça as restrições |
| Pós-processado com um dispositivo de fixação da peça desenhado dentro da peça ou da matéria-prima não cortada | o dispositivo de fixação da peça "is drawn inside" (está desenhado dentro de) a peça ou a matéria-prima, com um ponto | coloque o dispositivo de fixação da peça onde ele está na máquina, ou corrija o tamanho dele, o modelo ou a matéria-prima |
| Dispositivo de fixação da peça de uma preparação posterior desenhado em matéria-prima que uma preparação anterior pode ter cortado | "not checked for steel inside the work" (não verificado quanto a aço dentro da peça), com o dispositivo de fixação da peça e a matéria-prima | certifique-se de que o dispositivo de fixação da peça está onde a matéria-prima foi removida por corte |
| Mordente de bucha dentro da matéria-prima herdada por uma preparação | o dispositivo de fixação da peça "stands inside the stock carried from" (está dentro da matéria-prima herdada da) preparação anterior | mova o dispositivo de fixação da peça |
| Um dispositivo de fixação da peça está modelado sobre uma folga | o dispositivo de fixação da peça "is modelled N mm over fixture ... and stands on nothing" | corrija as alturas, ou prima **Gap is right** em Issues |
| Torno para máquinas ajustado antes de a preparação anterior ter feito o faceamento do lado de assento | "the stock that 'NAME' leaves starts N mm over its floor" | **Seat on the stock** na respetiva linha em Issues |
| Alterou a matéria-prima depois de ajustar o torno para máquinas | "the stock starts N mm over the parallels", ou "a jaw stands N mm off the stock" | **Seat on the stock** na respetiva linha em Issues |
| Ajuste numa preparação cujas operações anteriores estão desatualizadas | a matéria-prima que a preparação anterior deixa "is not known" (não é conhecida) | gere essa operação e depois faça novamente o ajuste |
| G97 acima do valor nominal da bucha | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" | reduza as rpm da ferramenta ou indique o valor nominal real da bucha |
| Rotação no eixo C acima do valor nominal, ou velocidade do eixo C não indicada | "turns the work on the C axis ... over setup 'NAME''s workholding maximum", ou "the machine states no C rate" | indique o valor nominal real da bucha ou a velocidade do eixo C da máquina |
| Editou a abertura de um dispositivo de fixação da peça importado | "is not a built-in vise (an imported fixture has a fixed shape)" | modele a abertura que vai usar ou use um torno para máquinas integrado |
| Um limite abaixo de 1 rpm ou acima do máximo permitido | "a workholding maximum must be at least 1 rpm" | introduza um valor nominal real |

## Não incluído

O corte de mordentes moles e as pontas do contraponto não têm um modelo próprio no CamCraft. Uma saliência menor do que a profundidade de um torno para máquinas só se manifesta como a colisão do porta-ferramenta ou da ferramenta com o mordente, e não como uma mensagem própria.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
