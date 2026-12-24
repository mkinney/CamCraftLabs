> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Onde está a origem da peça e como a alterar

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Cada preparação tem uma única origem do sistema de coordenadas da peça (WCS). É o ponto a que o programa chama X0 Y0 Z0 e o ponto que referencia por toque na máquina. Se o ponto zero da máquina e a origem do CamCraft não forem o mesmo ponto, o programa corta no sítio errado, por exemplo, fazendo um corte em vazio acima da peça. Verifique isto antes do primeiro corte.

## Onde o CamCraft indica a localização da origem

- **A página do sistema de coordenadas da peça (WCS)** (clique na linha **WCS** da preparação no navegador). A linha abaixo do título indica por palavras onde está a origem, por exemplo `G54 origin: top of stock, front-left corner - the program's zero point`.
- **A folha de preparação** tem as mesmas palavras na linha `origin:`, abaixo dos números do sistema de coordenadas da peça.
- **A janela de visualização** desenha a origem como a tríade de eixos do sistema de coordenadas da peça.

As palavras descrevem a origem em relação à caixa da matéria-prima ou, quando não há matéria-prima, em relação aos limites do modelo. Esquerda e direita seguem ao longo de X, frente e trás ao longo de Y (o utilizador está à frente, em -Y), e base e topo ao longo de Z. Uma origem que não esteja num canto, no centro de uma aresta ou no centro da caixa é indicada, em vez disso, como distâncias a partir do lado esquerdo, da frente e do topo da caixa.

As palavras referem-se sempre à matéria-prima tal como está assente na mesa da máquina, vista da frente da máquina. Isto aplica-se a uma preparação cuja peça esteja alinhada ou tenha sido novamente apertada (virada ou rodada) e também com uma origem da peça rodada: a caixa da matéria-prima é colocada sobre a mesa da máquina, e rodar a origem altera os eixos do programa, não o canto em que se encontra o ponto zero.

A origem de uma preparação nova fica na origem global até a posicionar.

## Como alterá-la

Na página do sistema de coordenadas da peça (WCS), pode:

- clicar num dos nove pontos **Anchor on** (depois de escolher o respetivo nível Z), o que posiciona a origem de imediato; ou
- introduzir a **X / Y / Z origin** e os ângulos e depois clicar em **Set origin** no rodapé da página, ao lado de **Close**. O botão fica esbatido enquanto não houver nada introduzido à espera de ser aplicado.

Enquanto os valores introduzidos ainda não estiverem aplicados, o rodapé mostra **Origin not applied**. Fechar a página não os aplica. As rotações de um quarto de volta e **Level** são aplicadas de imediato.

A lista pendente de deslocação do zero peça (G54-G59), abaixo da página, apenas escolhe a palavra que o pós-processador escreve. Não move a origem.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
