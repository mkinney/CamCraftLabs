> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# Contorno 2D num modelo inteiro

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Um **2D Contour** sem faces nem arestas selecionadas faz o corte do contorno em volta de toda a peça. Quando a peça se alarga para fora abaixo de Top Z (um ressalto, um degrau, um chanfro), o contorno segue cada perfil mais baixo e mais largo até Bottom Z.

## Um novo perfil é maquinado em descida a partir de Top Z

O contorno não conhece o perfil da matéria-prima. Considera que o material fora da peça se estende para cima até Top Z, ou até ao topo da matéria-prima quando esta fica acima de Top Z. Um perfil que avança para fora de todos os passes de corte feitos antes dele é cortado de Top Z para baixo, uma profundidade de corte de cada vez. O primeiro passe do novo perfil nunca fica enterrado no material no nível em que esse perfil aparece.

## A tira fina de um chanfro quase vertical

Um perfil que avança menos de 0.05 mm para fora dos passes cortados antes dele não é maquinado em descida a partir de Top Z. O corte é feito apenas no próprio nível dele. Esse passe também corta a tira fina que fica fora dos passes anteriores, em toda a altura desde Top Z até ao passe, num único corte.

Isto acontece num chanfro quase vertical ou num ligeiro ângulo de saída: cada faixa de profundidade cresce então menos de 0.05 mm. Um caso medido: um chanfro circular que cresce 0.02 mm por cada mm de profundidade, com uma profundidade de corte de 2 mm, deixa tiras com 0.04 mm de largura. A última faixa faz o corte da sua tira com 20 mm de altura, de Top Z até Bottom Z.

O empenhamento radial de um corte deste tipo é inferior a 0.05 mm, como num passe de acabamento leve, mas ao longo de todo o comprimento da ranhura da ferramenta que está em corte. Se a sua ferramenta ou o material não suportarem isso, use uma profundidade de corte menor ou faça o corte do chanfro com uma operação própria.

## Notas que o contorno emite

- "the outline changes between Z a and Z b but has no floor level there" (o perfil muda entre Z a e Z b, mas não há aí nível de fundo): uma parede entre duas faixas de profundidade não tem um nível em que a ferramenta possa ficar afastada da peça. Não é feito o corte dessa parede. Use uma profundidade de corte menor.
- "the ring at (x, y) has no floor level between Z a and Z b" (o anel em (x, y) não tem nível de fundo entre Z a e Z b): o mesmo, para um perfil de uma faixa que faz o corte de outros perfis.
- "stock stays near (x, y) between the sweeps of two outlines" (fica matéria-prima perto de (x, y) entre os varrimentos de dois perfis): o contorno não remove a matéria-prima entre os passes em volta de dois perfis.
- "levels below skipped" (níveis abaixo ignorados): um perfil termina sobre material maciço da peça, e nenhuma faixa posterior faz o corte dos níveis abaixo dele. Onde não é possível seccionar a peça, o contorno, em vez disso, para aí com uma mensagem que identifica o problema pelo nome. Um furo que se estreita mais abaixo não gera essa nota: o furo mais estreito é cortado na faixa seguinte.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
