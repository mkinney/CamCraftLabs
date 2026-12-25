> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Onde está a origem da peça e como alterá-la

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Cada preparação tem uma única origem do sistema de coordenadas da peça (WCS). É o ponto que o programa chama de X0 Y0 Z0 e o ponto que você referencia por toque na máquina. Se o ponto zero da máquina e a origem do CamCraft não forem o mesmo ponto, o programa corta no lugar errado, por exemplo no ar, acima da peça. Verifique isso antes do primeiro corte.

## Onde o CamCraft informa onde está a origem

- **A página WCS** (clique na linha **WCS** da preparação no navegador). A linha abaixo do título diz em palavras onde está a origem, por exemplo `G54 origin: top of stock, front-left corner - the program's zero point`.
- **A folha de preparação** tem as mesmas palavras na linha `origin:`, abaixo dos números do sistema de coordenadas da peça.
- **A janela de visualização** desenha a origem como a tríade de eixos do sistema de coordenadas da peça.

As palavras descrevem a origem em relação à caixa da matéria-prima ou, quando não há matéria-prima, em relação aos limites do modelo. Esquerda e direita seguem ao longo de X, frente e trás ao longo de Y (você fica na frente, em -Y), e base e topo ao longo de Z. Uma origem que não está em um canto, no centro de uma aresta ou no centro da caixa é informada, em vez disso, como distâncias a partir do lado esquerdo, da frente e do topo da caixa.

As palavras sempre se referem à matéria-prima na posição em que ela está sobre a mesa da máquina, vista da frente da máquina. Isso vale para uma preparação cuja peça está alinhada ou foi fixada novamente (virada ou girada) e também quando a própria origem da peça está girada: a caixa da matéria-prima é colocada sobre a mesa da máquina, e girar a origem altera os eixos do programa, não o canto em que está o ponto zero.

A origem de uma preparação nova fica na origem global até que você a posicione.

## Como alterá-la

Na página do sistema de coordenadas da peça (WCS), você pode:

- clicar em um dos nove pontos **Anchor on** (depois de escolher o nível Z dele), o que posiciona a origem imediatamente; ou
- digitar a **X / Y / Z origin** e os ângulos e depois clicar em **Set origin** no rodapé da página, ao lado de **Close**. O botão fica esmaecido enquanto não houver nada digitado aguardando para ser aplicado.

Enquanto os valores digitados ainda não estiverem aplicados, o rodapé mostra **Origin not applied**. Fechar a página não os aplica. Os giros de um quarto de volta e **Level** são aplicados imediatamente.

A lista suspensa de deslocamento de ponto zero (G54-G59), abaixo da página, apenas escolhe a palavra que o pós-processador grava. Ela não move a origem.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
