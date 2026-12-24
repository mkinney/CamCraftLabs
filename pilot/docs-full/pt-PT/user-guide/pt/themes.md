> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Criar um tema

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

`assets/themes/theme.json.example` apresenta todas as definições que um ficheiro de tema pode estabelecer. Cada definição tem o seu valor predefinido (o tema escuro).

1. Copie `theme.json.example` com um novo nome terminado em `.json`, na mesma pasta. A aplicação lista apenas ficheiros `.json`, pelo que nunca lista o exemplo.
2. Altere `descriptor.name`. Defina `base` como `dark` ou `light`.
3. Altere os valores que quiser. Elimine as definições que não quiser alterar: uma definição que o ficheiro omite mantém o valor de `base`. Há uma exceção: as cores do cubo de vista, do marcador, dos eixos e de realce à passagem do ponteiro (`cube_edge` a `viewport_hover`) seguem `viewport`. Se `viewport` tornar a vista 3D clara numa base escura, ou escura numa base clara, cada uma destas cores que o ficheiro omitir assume o valor do outro tema integrado.
4. Selecione o tema no seletor de temas.

O carregador recusa um ficheiro, indicando o respetivo nome, quando uma cor não é `#rrggbb` nem `#rrggbbaa`, quando um nome de definição não é conhecido ou quando o texto não é legível sobre o seu fundo. Um valor de geometria fora do respetivo intervalo é limitado a esse intervalo.

## Cores (`colors`)

| Definição | O que altera |
|---|---|
| `ink` | Fundo de janelas e painéis |
| `ink_alt` | Fundo do friso, do navegador e dos cabeçalhos |
| `well` | Campos de introdução e reentrâncias vazias |
| `text` | Texto principal |
| `text_dim` | Texto secundário |
| `text_faint` | Texto desativado e texto de sugestão |
| `border` | Linhas entre áreas |
| `accent` | Cor de realce da seleção e da passagem do ponteiro |
| `accent_hover` | Cor de realce quando o ponteiro está sobre ela |
| `field_bg` | Fundo dos campos de introdução |
| `field_hover` | Fundo do campo de introdução sob o ponteiro |
| `field_active` | Fundo do campo de introdução enquanto está a ser editado |
| `selection_bg` | Seleção de texto e realce em listas abertas |
| `selection_stroke` | Contorno de uma seleção |
| `viewport` | Fundo da vista 3D |
| `ribbon_ink` | Cor do traço de um ícone simples do friso |
| `handle_shade` | Sombra sob uma pega de mover ou rodar, a sua leitura de valor e as tríades da origem |
| `handle_text` | Texto da leitura de valor de uma pega de mover ou rodar na vista 3D |
| `pick_rim` | Rebordo de um ponto selecionado na vista 3D |
| `cube_edge` | Contorno de uma face do cubo de vista e de um botão de navegação |
| `cube_label` | Rótulo de uma face do cubo de vista |
| `cube_glyph_on` | Ícone de um botão de navegação ativado |
| `cube_glyph_off` | Ícone de um botão de navegação desativado |
| `viewport_hint` | Sugestão sobre os controlos no canto da vista 3D |
| `marker_stem` | Haste do marcador da ferramenta durante a reprodução |
| `marker_ring` | Anel do marcador da ferramenta durante a reprodução |
| `marker_dot` | Ponto central do marcador da ferramenta durante a reprodução |
| `axis_x` | Eixo X do botão Axes e de uma pega |
| `axis_y` | Eixo Y do botão Axes e de uma pega |
| `axis_z` | Eixo Z do botão Axes e de uma pega |
| `viewport_hover` | Ponto sob o ponteiro no cubo de vista e faceta da peça maquinada sob o ponteiro |
| `overlay_panel` | Fundo do painel de progresso da geração sobre a vista 3D |
| `overlay_edge` | Contorno do painel de progresso da geração |
| `overlay_text` | Texto do painel de progresso da geração, e a moldura e o texto da indicação para largar ficheiros |
| `overlay_track` | Calha da barra de progresso da geração |
| `drop_veil` | Véu sobre a vista 3D enquanto um ficheiro é arrastado sobre a janela |
| `empty_hint` | Texto da vista 3D vazia |
| `pick_halo` | Halo escuro sob uma aresta selecionada e sob a linha da lista Geometry por cima da qual está o ponteiro |
| `plate_hole` | Cruzes dos furos e nomes de linhas e colunas de uma placa de fixação |
| `plate_dowel` | Losangos das cavilhas de escarva de uma placa de fixação |
| `gcode_line` | O movimento da linha de código G selecionada, na vista 3D |
| `tool_ground` | Fundo das pré-visualizações de ferramenta, porta-ferramenta e perfil |
| `tool_axis` | Linha de centro da pré-visualização de uma ferramenta |
| `tool_grid` | Linhas de nível da pré-visualização do perfil da ferramenta |
| `tool_flute` | Faixa de corte da pré-visualização de uma ferramenta |
| `tool_shank` | Encabadouro na pré-visualização de uma ferramenta e na miniatura da biblioteca |
| `tool_body` | Corpo do porta-ferramenta na pré-visualização de uma ferramenta ou de um porta-ferramenta |
| `tool_edge` | Contorno da pré-visualização de uma ferramenta ou de um porta-ferramenta |
| `tool_holder` | Contorno do porta-ferramenta no perfil da ferramenta e na pré-visualização da ferramenta; o preenchimento usa esta cor, parcialmente transparente |
| `tool_note` | Notas e etiquetas nas pré-visualizações de ferramenta e porta-ferramenta |
| `tool_dim` | Linhas de cota das vistas do porta-ferramenta e das vistas laterais |
| `thumb_flute` | Parte cortante na miniatura de uma ferramenta da biblioteca |
| `tool_model_flute` | Parte cortante (canelados) da pré-visualização 3D da ferramenta, sombreada pela luz |
| `tool_model_shank` | Encabadouro na pré-visualização 3D da ferramenta, sombreado pela luz |
| `tool_model_holder` | Porta-ferramenta da pré-visualização 3D da ferramenta, sombreado pela luz |
| `bad_ink` | Um valor recusado ou uma ferramenta de corte que não pode funcionar: texto e contorno |
| `warn_ink` | Um aviso do conjunto da ferramenta |
| `mount_axis` | Linha do eixo do fuso na página do corpo da ferramenta e a seta longitudinal do torno |
| `mount_radial` | Seta radial do torno na página do corpo da ferramenta |
| `mount_tip` | Ponto da ponta da ferramenta na página do corpo da ferramenta |
| `mount_origin` | Anel da origem do modelo na página do corpo da ferramenta |
| `mount_hint` | Texto da indicação de seleção na página do corpo da ferramenta |
| `close_hover` | Preenchimento do botão de fechar de uma janela flutuante sob o ponteiro |
| `close_ink` | A cruz num botão de fechar sob o ponteiro |

Um tema não define as cores que têm um significado: as cores de resultado de uma simulação (limpo, material restante, invasão, não avaliado), os tipos de movimento (avanço, avanço rápido, afundamento), a seleção, as funções dos limites e o texto de aviso, de erro e de item em falta das páginas. Cada modo de visão das cores (View preferences) tem o seu próprio conjunto fixo, e cada conjunto é testado para que estas cores continuem distinguíveis para esse tipo de visão. Um ficheiro de tema com uma chave destas é recusado com "unknown token" (token desconhecido).

## Geometria (`geometry`, em pontos)

Para tornar toda a interface maior ou menor, não altere estes tamanhos. Utilize **Settings > Appearance > UI scale** (75 % a 250 %) ou Ctrl+Plus, Ctrl+Minus e Ctrl+0. A escala da interface altera o texto, os ícones e o espaçamento em conjunto, e a aplicação mantém-na para o próximo arranque.

| Definição | O que altera | Intervalo de valores |
|---|---|---|
| `radius_widget` | Raio dos cantos dos controlos e das células do friso | 0 a 12 |
| `radius_window` | Raio dos cantos das janelas | 0 a 24 |
| `radius_menu` | Raio dos cantos dos menus e das listas | 0 a 24 |
| `item_spacing_x`, `item_spacing_y` | Espaço entre os itens | 0 a 32 |
| `button_padding_x`, `button_padding_y` | Espaçamento interior dos botões | 0 a 32 |
| `control_height` | Altura mínima de um campo de introdução | 12 a 64 |
| `row_height` | Altura de uma linha da árvore do navegador | 12 a 64 |
| `cell_h` | Altura de uma célula do friso | 24 a 96 |
| `cell_w` | Largura máxima de uma célula do friso | 24 a 96 |
| `glyph_px` | Lado de um ícone do friso | 8 a 64 |
| `font_label` | Legenda por baixo de um ícone do friso | 6 a 32 |
| `font_label_min` | Menor tamanho de uma legenda do friso que é demasiado longa para a sua célula. Nunca é maior do que `font_label` | 6 a 32 |
| `font_caption` | Legenda de grupo do friso | 6 a 32 |
| `font_row` | Etiqueta de uma linha do navegador | 6 a 32 |
| `font_row_suffix` | Sufixo de uma linha do navegador | 6 a 32 |
| `ribbon_tab_h` | Altura da linha de separadores do friso | 12 a 48 |
| `ribbon_cell_top_gap` | Espaço entre a linha de separadores e as células | 0 a 24 |
| `ribbon_caption_gap` | Espaço entre a caixa da célula e a linha da legenda | 0 a 24 |
| `ribbon_caption_row_h` | Altura da linha da legenda | 12 a 48 |
| `ribbon_bottom_gap` | Espaço por baixo da linha da legenda | 0 a 24 |
| `tree_glyph_px` | Lado de um ícone da árvore do navegador | 8 a 64 |
| `tree_inset_x` | Margem esquerda da raiz da árvore do navegador | 0 a 32 |
| `tree_indent` | Indentação de cada nível da árvore do navegador | 0 a 32 |
| `tree_eye_reserve` | Largura reservada para o olho de visibilidade de uma linha do navegador | 12 a 64 |
| `tree_pad_x`, `tree_pad_y` | Espaçamento interior de um cabeçalho e de uma linha do navegador | 0 a 32 |
| `tree_suffix_gap` | Espaço entre a etiqueta de uma linha do navegador e o respetivo sufixo | 0 a 32 |
| `tree_header_boost` | Tamanho adicional do tipo de letra de um cabeçalho do navegador | 0 a 12 |
| `highlight_stroke_px` | Espessura do traço de uma linha indicadora ativa, do realce de uma linha e de um destino de largada | 0.5 a 8 |
| `window_margin` | Espaço entre a margem de uma janela flutuante e o respetivo conteúdo | 0 a 24 |
| `status_h` | Altura da barra de estado inferior | 16 a 64 |
| `ribbon_tab_pad_x` | Espaço de cada lado do nome de um separador do friso | 2 a 32 |
| `ribbon_tab_gap` | Espaço entre dois separadores do friso | 0 a 24 |
| `ribbon_tab_stroke` | Espessura do sublinhado do separador ativo do friso | 1 a 8 |

Os botões e as etiquetas de grupo do friso utilizam os tamanhos do friso do kit SolidCraft (#5889). As definições `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` e `ribbon_bottom_gap` continuam a ser carregadas a partir de um ficheiro de tema, mas o friso não as utiliza.

As definições dos separadores de operação `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` e `font_op_tab` já não existem (#5962). Um ficheiro de tema que as contenha continua a ser carregado. O CamCraft ignora-as e regista cada uma delas.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
