> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Como criar um tema

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

`assets/themes/theme.json.example` lista todas as configurações que um arquivo de tema pode definir. Cada configuração tem o seu valor padrão (o tema escuro).

1. Copie `theme.json.example` com um novo nome que termine em `.json`, na mesma pasta. O aplicativo lista somente arquivos `.json`, por isso nunca lista o exemplo.
2. Altere `descriptor.name`. Defina `base` como `dark` ou `light`.
3. Altere os valores que quiser. Exclua as configurações que não quiser alterar: uma configuração que o arquivo omite mantém o valor de `base`. Há uma exceção: as cores do cubo de vista, do marcador, dos eixos e de destaque sob o ponteiro (`cube_edge` a `viewport_hover`) seguem `viewport`. Se `viewport` tornar a vista 3D clara em uma base escura, ou escura em uma base clara, cada uma dessas cores que o arquivo omitir assume o valor do outro tema integrado.
4. Selecione o tema no seletor de temas.

O carregador recusa um arquivo, informando o nome dele, quando uma cor não é `#rrggbb` nem `#rrggbbaa`, quando um nome de configuração não é conhecido ou quando o texto não é legível contra o seu fundo. Um valor de geometria fora do seu intervalo é limitado ao intervalo.

## Cores (`colors`)

| Configuração | O que altera |
|---|---|
| `ink` | Fundo de janelas e painéis |
| `ink_alt` | Fundo da faixa de opções, do navegador e dos cabeçalhos |
| `well` | Campos de entrada e rebaixos vazios |
| `text` | Texto principal |
| `text_dim` | Texto secundário |
| `text_faint` | Texto desativado e texto de dica |
| `border` | Linhas entre áreas |
| `accent` | Cor de realce da seleção e da passagem do ponteiro |
| `accent_hover` | Cor de realce quando o ponteiro está sobre o item |
| `field_bg` | Fundo dos campos de entrada |
| `field_hover` | Fundo do campo de entrada sob o ponteiro |
| `field_active` | Fundo do campo de entrada enquanto ele é editado |
| `selection_bg` | Seleção de texto e destaque em listas abertas |
| `selection_stroke` | Contorno de uma seleção |
| `viewport` | Fundo da vista 3D |
| `ribbon_ink` | Cor do traço de um ícone simples da faixa de opções |
| `handle_shade` | Sombra sob uma alça de mover ou girar, sua leitura de valor e as tríades da origem |
| `handle_text` | Texto da leitura de valor de uma alça de mover ou girar na vista 3D |
| `pick_rim` | Borda de um ponto selecionado na vista 3D |
| `cube_edge` | Contorno de uma face do cubo de vista e de um botão de navegação |
| `cube_label` | Rótulo de uma face do cubo de vista |
| `cube_glyph_on` | Ícone de um botão de navegação ativado |
| `cube_glyph_off` | Ícone de um botão de navegação desativado |
| `viewport_hint` | Dica de controles no canto da vista 3D |
| `marker_stem` | Haste do marcador da ferramenta durante a reprodução |
| `marker_ring` | Anel do marcador da ferramenta durante a reprodução |
| `marker_dot` | Ponto central do marcador da ferramenta durante a reprodução |
| `axis_x` | Eixo X do botão Axes e de uma alça |
| `axis_y` | Eixo Y do botão Axes e de uma alça |
| `axis_z` | Eixo Z do botão Axes e de uma alça |
| `viewport_hover` | Ponto sob o ponteiro no cubo de vista e faceta da peça usinada sob o ponteiro |
| `overlay_panel` | Fundo do painel de progresso da geração sobre a vista 3D |
| `overlay_edge` | Contorno do painel de progresso da geração |
| `overlay_text` | Texto do painel de progresso da geração, e a moldura e o texto da dica de soltar arquivo |
| `overlay_track` | Trilho da barra de progresso da geração |
| `drop_veil` | Véu sobre a vista 3D enquanto um arquivo é arrastado sobre a janela |
| `empty_hint` | Texto da vista 3D vazia |
| `pick_halo` | Halo escuro sob uma aresta selecionada e sob a linha apontada pelo ponteiro na lista Geometry |
| `plate_hole` | Cruzes dos furos e nomes de linhas e colunas de uma placa de fixação |
| `plate_dowel` | Losangos dos pinos-guia de uma placa de fixação |
| `gcode_line` | O movimento da linha de código G selecionada, na vista 3D |
| `tool_ground` | Fundo das pré-visualizações de ferramenta, porta-ferramenta e perfil |
| `tool_axis` | Linha de centro da pré-visualização de uma ferramenta |
| `tool_grid` | Linhas de nível da pré-visualização do perfil da ferramenta |
| `tool_flute` | Faixa de corte da pré-visualização de uma ferramenta |
| `tool_shank` | Haste na pré-visualização de uma ferramenta e na miniatura da biblioteca |
| `tool_body` | Corpo do porta-ferramenta na pré-visualização de uma ferramenta ou de um porta-ferramenta |
| `tool_edge` | Contorno da pré-visualização de uma ferramenta ou de um porta-ferramenta |
| `tool_holder` | Contorno do porta-ferramenta no perfil da ferramenta e na pré-visualização da ferramenta; o preenchimento usa esta cor, parcialmente transparente |
| `tool_note` | Notas e rótulos nas pré-visualizações de ferramenta e porta-ferramenta |
| `tool_dim` | Linhas de cota das vistas do porta-ferramenta e das vistas laterais |
| `thumb_flute` | Parte cortante na miniatura de uma ferramenta da biblioteca |
| `tool_model_flute` | Parte cortante (canais) da pré-visualização 3D da ferramenta, sombreada pela luz |
| `tool_model_shank` | Haste na pré-visualização 3D da ferramenta, sombreada pela luz |
| `tool_model_holder` | Porta-ferramenta da pré-visualização 3D da ferramenta, sombreado pela luz |
| `bad_ink` | Um valor recusado ou uma ferramenta de corte que não pode funcionar: texto e contorno |
| `warn_ink` | Um aviso do conjunto da ferramenta |
| `mount_axis` | Linha de eixo do eixo-árvore na página do corpo da ferramenta e a seta longitudinal do torno |
| `mount_radial` | Seta radial do torno na página do corpo da ferramenta |
| `mount_tip` | Ponto da ponta da ferramenta na página do corpo da ferramenta |
| `mount_origin` | Anel da origem do modelo na página do corpo da ferramenta |
| `mount_hint` | Texto da dica de seleção na página do corpo da ferramenta |
| `close_hover` | Preenchimento do botão de fechar de uma janela flutuante sob o cursor |
| `close_ink` | A cruz em um botão de fechar sob o cursor |

Um tema não define as cores que têm um significado: as cores de resultado de uma simulação (limpo, material restante, sobrecorte, não avaliado), os tipos de movimento (avanço, avanço rápido, mergulho), a seleção, as funções dos limites e o texto de aviso, de erro e de item ausente das páginas. Cada modo de visão de cores (View preferences) tem o seu próprio conjunto fixo, e cada conjunto é testado para que essas cores continuem distinguíveis para aquele tipo de visão. Um arquivo de tema com uma chave dessas é recusado com "unknown token" (token desconhecido).

## Geometria (`geometry`, em pontos)

Para deixar toda a interface maior ou menor, não altere esses tamanhos. Use **Settings > Appearance > UI scale** (75 % a 250 %) ou Ctrl+Plus, Ctrl+Minus e Ctrl+0. A escala da interface altera o texto, os ícones e o espaçamento em conjunto, e o aplicativo a mantém para a próxima inicialização.

| Configuração | O que altera | Faixa de valores |
|---|---|---|
| `radius_widget` | Raio dos cantos dos controles e das células da faixa de opções | 0 a 12 |
| `radius_window` | Raio dos cantos das janelas | 0 a 24 |
| `radius_menu` | Raio dos cantos dos menus e das listas | 0 a 24 |
| `item_spacing_x`, `item_spacing_y` | Espaço entre os itens | 0 a 32 |
| `button_padding_x`, `button_padding_y` | Preenchimento interno dos botões | 0 a 32 |
| `control_height` | Altura mínima de um campo de entrada | 12 a 64 |
| `row_height` | Altura de uma linha da árvore do navegador | 12 a 64 |
| `cell_h` | Altura de uma célula da faixa de opções | 24 a 96 |
| `cell_w` | Largura máxima de uma célula da faixa de opções | 24 a 96 |
| `glyph_px` | Lado de um ícone da faixa de opções | 8 a 64 |
| `font_label` | Legenda abaixo de um ícone da faixa de opções | 6 a 32 |
| `font_label_min` | Menor tamanho de uma legenda da faixa de opções que é longa demais para a sua célula. Nunca é maior que `font_label` | 6 a 32 |
| `font_caption` | Legenda de grupo da faixa de opções | 6 a 32 |
| `font_row` | Rótulo de uma linha do navegador | 6 a 32 |
| `font_row_suffix` | Sufixo de uma linha do navegador | 6 a 32 |
| `ribbon_tab_h` | Altura da linha de guias da faixa de opções | 12 a 48 |
| `ribbon_cell_top_gap` | Espaço entre a linha de guias e as células | 0 a 24 |
| `ribbon_caption_gap` | Espaço entre a caixa da célula e a linha da legenda | 0 a 24 |
| `ribbon_caption_row_h` | Altura da linha da legenda | 12 a 48 |
| `ribbon_bottom_gap` | Espaço abaixo da linha da legenda | 0 a 24 |
| `tree_glyph_px` | Lado de um ícone da árvore do navegador | 8 a 64 |
| `tree_inset_x` | Recuo esquerdo da raiz da árvore do navegador | 0 a 32 |
| `tree_indent` | Recuo de cada nível da árvore do navegador | 0 a 32 |
| `tree_eye_reserve` | Largura reservada para o olho de visibilidade de uma linha do navegador | 12 a 64 |
| `tree_pad_x`, `tree_pad_y` | Preenchimento interno de um cabeçalho e de uma linha do navegador | 0 a 32 |
| `tree_suffix_gap` | Espaço entre o rótulo de uma linha do navegador e o seu sufixo | 0 a 32 |
| `tree_header_boost` | Tamanho adicional da fonte de um cabeçalho do navegador | 0 a 12 |
| `highlight_stroke_px` | Espessura do traço de uma linha indicadora ativa, de um destaque de linha e de um destino de soltura | 0.5 a 8 |
| `window_margin` | Espaço entre a borda de uma janela flutuante e o seu conteúdo | 0 a 24 |
| `status_h` | Altura da barra de status inferior | 16 a 64 |
| `ribbon_tab_pad_x` | Espaço de cada lado do nome de uma guia da faixa de opções | 2 a 32 |
| `ribbon_tab_gap` | Espaço entre duas guias da faixa de opções | 0 a 24 |
| `ribbon_tab_stroke` | Espessura do sublinhado da guia ativa da faixa de opções | 1 a 8 |

Os botões e os rótulos de grupo da faixa de opções usam os tamanhos da faixa de opções do kit SolidCraft (#5889). As configurações `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` e `ribbon_bottom_gap` ainda são carregadas de um arquivo de tema, mas a faixa de opções não as usa.

As configurações das guias de operação `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` e `font_op_tab` não existem mais (#5962). Um arquivo de tema que as contém ainda é carregado. O CamCraft as ignora e registra cada uma delas.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
