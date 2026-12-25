> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# Contorno 2D em um modelo inteiro

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Um **2D Contour** sem faces nem arestas selecionadas faz o corte do contorno em volta de toda a peça. Quando a peça se alarga para fora abaixo de Top Z (um ressalto, um degrau, um chanfro), o contorno segue cada perfil mais baixo e mais largo até Bottom Z.

## Um novo perfil é usinado em descida a partir de Top Z

O contorno não conhece o perfil da matéria-prima. Ele considera que o material fora da peça se estende para cima até Top Z, ou até o topo da matéria-prima quando ela fica acima de Top Z. Um perfil que avança para fora de todos os passes de corte feitos antes dele é cortado de Top Z para baixo, uma profundidade de corte por vez. O primeiro passe do novo perfil nunca fica enterrado no material no nível em que esse perfil aparece.

## A tira fina de um chanfro quase vertical

Um perfil que avança menos de 0.05 mm para fora dos passes cortados antes dele não é usinado em descida a partir de Top Z. O corte é feito somente no próprio nível dele. Esse passe também corta a tira fina que fica fora dos passes anteriores, em toda a altura de Top Z até o passe, em um único corte.

Isso acontece em um chanfro quase vertical ou em um leve ângulo de saída: cada faixa de profundidade cresce então menos de 0.05 mm. Um caso medido: um chanfro circular que cresce 0.02 mm a cada mm de profundidade, com uma profundidade de corte de 2 mm, deixa tiras de 0.04 mm de largura. A última faixa faz o corte da sua tira com 20 mm de altura, de Top Z até Bottom Z.

O engajamento radial de um corte desse tipo é inferior a 0.05 mm, como em um passe de acabamento leve, mas ao longo de todo o comprimento da ranhura da ferramenta que está no corte. Se a sua ferramenta ou o material não suportarem isso, use uma profundidade de corte menor ou faça o corte do chanfro com uma operação própria.

## Notas que o contorno emite

- "the outline changes between Z a and Z b but has no floor level there" (o perfil muda entre Z a e Z b, mas não há nível de fundo ali): uma parede entre duas faixas de profundidade não tem um nível em que a ferramenta possa ficar livre da peça. Essa parede não é cortada: não há corte nela. Use uma profundidade de corte menor.
- "the ring at (x, y) has no floor level between Z a and Z b" (o anel em (x, y) não tem nível de fundo entre Z a e Z b): o mesmo, para um perfil de uma faixa que faz o corte de outros perfis.
- "stock stays near (x, y) between the sweeps of two outlines" (sobra material perto de (x, y) entre as varreduras de dois perfis): o contorno não remove a matéria-prima entre os passes em volta de dois perfis.
- "levels below skipped" (níveis abaixo ignorados): um perfil termina sobre material maciço da peça, e nenhuma faixa posterior faz o corte dos níveis abaixo dele. Onde não é possível seccionar a peça, o contorno, em vez disso, para ali com uma mensagem que identifica esse problema. Um furo que se estreita mais abaixo não gera essa nota: o furo mais estreito é cortado na faixa seguinte.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
