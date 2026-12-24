+++
title = "Fixação da peça e dispositivos de fixação da peça"
description = "Morsas, placas, acessórios, placas de torno e dispositivos de fixação da peça importados, e o que as verificações fazem com eles."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Um dispositivo de fixação da peça é aço em que a máquina não pode bater. O CamCraft o mantém nas verificações de colisão: a barreira do pós-processamento lê os dispositivos de fixação da peça em tempo real, de modo que uma ferramenta ou um porta-ferramenta que atingiria um mordente da morsa ou um grampo é recusado, com o nome citado, antes que qualquer coisa seja pós-processada. Modelar a fixação da peça é o que torna uma verificação digna de confiança. Um dispositivo de fixação da peça nunca é usinado; uma operação cuja origem é um dispositivo de fixação da peça é recusada.

Tudo o que vem a seguir é adicionado no nó {{ <icon name="tree-fixture" /> }} **Fixtures** da preparação, no navegador (cada preparação tem os seus), e cada posicionamento ou edição é uma única etapa de desfazer. Cada ação também tem uma ferramenta MCP, citada em cada tipo.

## Morsas integradas

**Add built-in vise…** abre uma caixa de diálogo com uma lista de tamanhos (largura do mordente) e uma lista **5-axis self-centering**. Uma morsa padrão tem um mordente fixo e um mordente móvel; uma morsa autocentrante fecha os dois mordentes em direção ao seu centro, de modo que a matéria-prima fica centralizada. **Place** coloca a morsa na máquina, com ajuste à matéria-prima da preparação: antes de você posicionar, a caixa de diálogo mostra onde a morsa vai ficar e quanto os mordentes se abrem, ou informa que a preparação ainda não tem matéria-prima (e oferece **Open the Stock page**). Com **Fit to the stock** marcado, **Turn about Z (yaw)** aceita quartos de volta (`0`, `90`, `180` ou `270` graus), para que os mordentes apertem ao longo de Y ou de X; se a matéria-prima for larga demais no giro atual e um giro de 90 graus permitir o ajuste, a mensagem de recusa cita esse giro.

Na linha da morsa, **Jaw opening** com **Set opening** edita a abertura, e **Open to stock** fecha o mordente móvel contra a matéria-prima. MCP: `add_builtin_vise` (com `turn_deg` opcional quando `fit_to_stock` é true), `set_vise`.

## Acessórios

**Add accessory…** adiciona calços paralelos, um bloco 1-2-3, um bloco escalonado, um grampo de aperto ou um mordente macio, cada um gerado a partir de algumas dimensões que você pode editar depois. MCP: `add_accessory`, `set_accessory`.

Um mordente mole pode partir de uma de nove predefinições de tamanhos padrão: mordentes de 4 in com 4 x 2 x 1 e 4 x 1.5 x 1, um mordente de 5 in com 5.2 x 2 x 1, mordentes de 6 in com 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 e 6 x 2.5 x 1, e mordentes de 8 in com 8 x 3 x 1 e 8 x 3 x 1.5 (comprimento x altura x espessura, em polegadas). A lista é uma facilidade, não um catálogo de fabricante. Um mordente também registra a distância entre centros dos parafusos, o parafuso (texto simples de no máximo 40 caracteres) e o material, `aluminum` ou `steel`. A distância entre centros dos parafusos deve ser positiva e menor que a largura do mordente. Nada lê o material por enquanto. Na MCP, `add_accessory` aceita `preset`; `add_accessory` e `set_accessory` aceitam `bolt_centres`, `screw` e `material`. Projetos antigos são carregados sem alterações.

![Morsa integrada de seis polegadas prendendo a matéria-prima sobre paralelos, com trajetórias da ferramenta de faceamento e de contorno que passam livres dos mordentes](../../../images/guide/workholding-vise-toolpath.png)

A mesma caixa de diálogo adiciona uma placa de torno: uma placa de 3 castanhas, uma placa de 4 castanhas ou uma placa de pinça. Com **Fit to the stock** marcado, a placa fecha sobre a matéria-prima redonda da preparação, com a face da placa na parte inferior da matéria-prima; a caixa já abre marcada quando a matéria-prima é redonda. Uma placa de castanhas tem mais duas opções:

- **Grip**: **Outside** (as castanhas fecham sobre a peça) ou **Inside (in a bore)** (as castanhas abrem dentro do furo interno da peça; o diâmetro de fixação é o desse furo, e as castanhas se estendem para dentro a partir dele). Uma fixação interna é posicionada por posição, porque a matéria-prima não informa o seu furo interno.
- **Step height** e **Step depth**: castanhas escalonadas. A peça se apoia no degrau, portanto a face de uma placa ajustada fica abaixo da matéria-prima a uma distância igual à altura do degrau. Deixe ambos em 0 para castanhas lisas.

## Placas de fixação e morsas modulares

**Add fixture plate…** adiciona uma placa com grade de furos (placa de ferramental): tamanho, passo dos furos, deslocamento do primeiro furo e rosca. As posições na grade são nomeadas como as células de uma planilha. A linha de uma placa oferece **Add mod vise pair…**: um bloco de mordente fixo e um ajustável, parafusados nos furos da grade escolhidos, com **Place pair**. **Edit jaw block…** tem **Set figures** e **Re-fit to stock**. Em uma placa importada, a grade pode ser detectada. As placas integradas são desenhadas sólidas (furos preenchidos), o que é o lado seguro para as verificações. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Dispositivos de fixação da peça importados e a biblioteca

**Import fixture…** lê um arquivo de malha ou STEP como dispositivo de fixação da peça. As etapas para um modelo de fabricante (verificação de unidades, orientação, posicionamento) estão na [página de dispositivos de fabricantes](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** guarda um dispositivo de fixação da peça (pergunta antes de substituir uma entrada com o mesmo nome) e **Insert from library…** coloca um dispositivo salvo em outra preparação ou documento. MCP: `add_fixture`.

As janelas da biblioteca mostram o arquivo da biblioteca na parte superior e mantêm os botões em um rodapé fixo. **Save fixture to library** tem uma caixa de seleção para cada dispositivo de fixação da peça da preparação, uma opção **Placed by** (**Model origin** ou **Bottom centre**) e um campo **Note** opcional. **Insert from library** lista os dispositivos salvos, com o número de facetas e a nota de cada um, e recebe o ponto zero (X, Y, Z e três rotações) onde o dispositivo de fixação da peça será colocado na preparação. As perguntas **Replace in the library** e **Delete from the library** abrem sobre a janela: uma exclusão altera o arquivo da biblioteca e não pode ser desfeita. Enter não responde a nenhuma das perguntas; clique em **Replace** ou em **Delete**; Cancel ou Escape mantém a janela e descarta somente a pergunta.

Posicione um dispositivo de fixação da peça na linha dele com **Place…** (X, Y, Z e guinada) ou com **Locate part…**, que une por restrição uma face ou um vértice da peça a uma face ou um vértice do dispositivo (de uma a três restrições, como um fundo, um mordente e um batente). Um posicionamento que coloca a peça, ou a matéria-prima, dentro do dispositivo de fixação da peça gera um aviso que nomeia os dois e um ponto próximo à sobreposição. É um aviso, não uma recusa, porque muitas vezes uma morsa é desenhada fechada sobre uma peça nominal.

## Fixação da peça no torneamento

Uma placa de torno é um acessório integrado (acima) ou um dispositivo de fixação da peça importado ou da biblioteca. Deixe **Fixed (does not turn with the part)** desmarcado para uma placa de torno, que gira com a peça. Marque-o para um contraponto ou uma mesa da máquina, que fica parado enquanto um eixo rotativo gira a peça e é verificado no referencial da máquina.

Uma preparação de torno ou de torno-fresadora (com ferramentas acionadas) também tem **Workholding max rpm** na página Setups (**Apply rpm** / **Clear rpm**), o máximo nominal da placa ou da pinça. Ele é respeitado da seguinte forma:

- A velocidade de corte constante (G96) é limitada ao menor dos máximos da máquina, da ferramenta e da fixação da peça.
- Uma operação de rpm constante (G97) acima desse máximo é recusada no pós-processamento, nunca limitada sem aviso: o corte foi planejado com essa rpm, portanto a correção cabe a você.
- A rotação da peça no eixo C (ferramentas acionadas) é avaliada comparando a velocidade do eixo C da máquina com o limite.

MCP: `set_workholding_max_rpm`.

O corpo de um porta-ferramenta de torno também é avaliado em relação à fixação da peça da preparação: as castanhas da placa, que giram com a peça, e o aço que fica parado, como um contraponto ou uma luneta fixa. Quando um 4º eixo que gira a peça em torno de X indexa, o pós-processamento verifica se a peça em rotação passa livre da face à qual o eixo rotativo está parafusado e dos dispositivos de fixação da peça fixos ao longo dele. Uma colisão faz o pós-processamento ser recusado, com o item atingido citado pelo nome, e o aço parado que a verificação de giro não consegue ler é citado pelo nome como não avaliado.

## Router e plasma

O CamCraft não tem modelo de mesa de vácuo nem de mesa de ripas. Para uma chapa plana em um router, [Sheet job](@/guide/check-and-post/machines.md) informa a chapa, onde fica o ponto zero de Z (o topo da chapa ou a placa de sacrifício), o quanto o corte passante pode avançar na placa de sacrifício e a distância de segurança dos grampos. Os dispositivos de fixação da peça são aço a evitar; portanto, um parafuso ou um grampo pode ser modelado como um dispositivo importado ou acessório, e nada segura a chapa por você.

## Segundas preparações

**New setup** com **Carry stock and WCS over** marcado copia a matéria-prima e o deslocamento de ponto zero; reposicione a cópia para descrever a nova fixação. Uma preparação cuja origem de matéria-prima é o que a preparação anterior deixou verifica os seus dispositivos de fixação da peça em relação a esse corpo herdado. Um mordente de morsa ou um grampo que fique dentro do material que a preparação anterior deixou é recusado: o dispositivo de fixação da peça da preparação "stands inside the stock carried from" (está dentro da matéria-prima herdada da) preparação anterior; portanto, mova o dispositivo ou verifique novamente a fixação. Os mordentes moles para a op 2 são um acessório na segunda preparação. Consulte [Setups](@/guide/set-up/setups.md).

## Recusas comuns

| O que você fez | O que aparece | Solução |
|---|---|---|
| Uma ferramenta ou um porta-ferramenta alcança um dispositivo de fixação da peça | a linha de problema da verificação do pós-processamento `<operation>: <hit>`, que nomeia o movimento e o aço atingido | mova o dispositivo de fixação da peça ou altere a trajetória da ferramenta ou a ferramenta |
| Um dispositivo de fixação da peça não pode ser avaliado (uma malha aberta) | o dispositivo de fixação da peça é avaliado pela sua caixa delimitadora, que, em caso de erro, tende a indicar colisão | repare a malha ou aceite a caixa |
| Posicionou um dispositivo de fixação da peça dentro da peça ou da matéria-prima | aviso: a peça "would sit inside the fixture" (ficaria dentro do dispositivo de fixação da peça), ou a matéria-prima "would sink into the fixture" (penetraria no dispositivo de fixação da peça) | reposicione-o ou refaça as restrições |
| Castanha de placa dentro da matéria-prima herdada por uma preparação | o dispositivo de fixação da peça "stands inside the stock carried from" (está dentro da matéria-prima herdada da) preparação anterior | mova o dispositivo de fixação da peça |
| G97 acima do valor nominal da placa | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" | reduza a rpm da ferramenta ou informe o valor nominal real da placa |
| Rotação no eixo C acima do valor nominal, ou velocidade do eixo C não informada | "turns the work on the C axis ... over setup 'NAME''s workholding maximum", ou "the machine states no C rate" | informe o valor nominal real da placa ou a velocidade do eixo C da máquina |
| Editou a abertura de um dispositivo de fixação da peça importado | "is not a built-in vise (an imported fixture has a fixed shape)" | modele a abertura que você vai usar ou use uma morsa integrada |
| Um limite abaixo de 1 rpm ou acima do teto | "a workholding maximum must be at least 1 rpm" | digite um valor nominal real |

## Não incluído

O corte de mordentes moles e as pontas do contraponto não têm modelo próprio no CamCraft. Um balanço menor que a profundidade de uma morsa só aparece como a colisão do porta-ferramenta ou da ferramenta com o mordente, não como uma mensagem própria.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
