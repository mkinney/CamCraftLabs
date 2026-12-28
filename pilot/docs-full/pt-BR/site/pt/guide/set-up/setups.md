+++
title = "Preparações"
description = "Matéria-prima, deslocamentos de ponto zero, máquinas, pós-processadores e dispositivos de fixação da peça, por preparação."
weight = 1
aliases = ["guide/setups/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Uma preparação contém a matéria-prima, o deslocamento de ponto zero, a máquina, o pós-processador, os dispositivos de fixação da peça e as ferramentas de uma fixação. **Create first setup** (Setup > Setups) transforma a matéria-prima e o deslocamento de ponto zero do documento em uma preparação explícita. **New setup** adiciona outra. Uma preparação vazia sem máquina herdada usa a máquina marcada com **Set as default** na Machines Library. As operações com falha e as suprimidas contam. **Issues** explica os padrões ignorados ou recusados enquanto a preparação está no projeto aberto e não tem máquina.

## A preparação no navegador

Cada preparação aparece no navegador. Clique na linha da própria preparação {{ <icon name="tree-setup" /> }} para abrir a página **Settings** dela: se ela é a preparação ativa, de onde vem a sua matéria-prima, como a peça está alinhada e o rótulo do sistema de coordenadas da peça que o pós-processador grava. Abaixo dela estão as linhas da preparação:

- {{ <icon name="tree-wcs" /> }} **WCS:** o deslocamento de ponto zero da preparação.
- {{ <icon name="tree-stock" /> }} **Stock:** a matéria-prima da preparação.
- {{ <icon name="tree-op-group" /> }} **Operations:** as operações da preparação.
- {{ <icon name="tree-machine" /> }} **Machine:** a máquina da preparação. Ela pode seguir a máquina do documento ou ter a sua própria. **Load machine (.mch)** carrega um arquivo de máquina. No navegador, um arquivo de máquina ou de pós-processador que você carrega dura enquanto durar a sessão e é marcado com **(this session)** nas listas. O carregamento de um arquivo cujo nome de máquina já está em uso, com texto diferente, é recusado, e o original continua disponível. Um único arquivo de máquina ou de pós-processador com mais de 32 MiB é recusado antes que o navegador o leia. Em uma máquina que gira a peça em um eixo rotativo, esta página também informa a origem do sistema de coordenadas da peça da preparação a partir do pivô rotativo, da qual o pós-processador precisa: consulte [Giro de indexação](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** o pós-processador com o qual a preparação grava o programa: um pós integrado, ou **Load post (.cps)** para um script próprio.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** morsas, grampos e outros meios de fixação da peça, importados ou posicionados a partir da biblioteca de dispositivos de fixação da peça. Consulte [Fixação da peça e dispositivos](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** as ferramentas usadas pelas operações desta preparação, na ordem de troca.

![Visão geral de uma preparação no CamCraft, mostrando a árvore do navegador, a peça, o contorno da matéria-prima, o deslocamento de ponto zero e as trajetórias de ferramenta 2D geradas](../../../images/guide/setup-overview.png)

## Grupos no navegador

Os modelos podem ser organizados no navegador em **grupos de modelos** persistentes. Um grupo tem uma chave estável (`ModelGroup1`, `ModelGroup2`, ...), que nunca muda, e um rótulo de exibição que você pode renomear. Um modelo pertence a no máximo um grupo, e um grupo não contém geometria: ele nunca é origem de uma operação e não altera a matéria-prima, a simulação nem a saída pós-processada.

Clique com o botão direito em um modelo e, em **Group**, escolha **Add to group…** (que oferece **New model group…** e os grupos existentes), **Move to group…** ou **Remove from group**. Clique com o botão direito na linha de um grupo para usar **Rename**, **Add models…**, **Hide group** ou **Show group**, e **Delete group (keep models)**. A linha de um grupo abre a página Model Group; ela seleciona o grupo, e não os seus membros. Um botão de expandir na linha mostra ou oculta os membros. **Hide group** oculta os membros na vista, além do estado de visibilidade definido pelo ícone de olho de cada modelo, de modo que um modelo que você tinha ocultado continua oculto quando o grupo é mostrado novamente. Excluir um grupo mantém os seus modelos, e desfazer a exclusão de um modelo o devolve ao seu lugar no grupo.

Os grupos são salvos no arquivo de projeto, e um arquivo sem grupos permanece inalterado. As ferramentas MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` e `remove_model_from_group` fazem o mesmo que o navegador, cada uma como um único passo de desfazer. Transformações, cópias e matrizes de grupos, bem como grupos aninhados, não fazem parte desta versão.

<a id="place-a-dxf-profile"></a>

## Posicionar um perfil DXF

Um desenho DXF é um perfil sobre a matéria-prima de uma preparação, não um modelo sólido. Crie primeiro a matéria-prima. Na página **Stock**, abra **DXF profiles** e escolha **Add DXF profile…**. No aplicativo para desktop, você também pode soltar um arquivo `.dxf` na janela para importá-lo sobre a matéria-prima da preparação ativa. Soltar um arquivo sem matéria-prima é recusado: "make a stock first (Setup > Stock)" (crie primeiro uma matéria-prima). Soltar arquivos no navegador é recusado; use o aplicativo para desktop neste fluxo de trabalho.

Os comandos de automação `import_dxf` (MCP) e `cam.importDxf(path, { setup, units, join_tol, name })` (script) o posicionam no topo da matéria-prima, na origem da matéria-prima. Em matéria-prima em forma de caixa ou cilindro, essa origem é o centro em XY. Uma matéria-prima movida ou redimensionada leva consigo o seu perfil.

Cada linha de perfil tem **Profile X**, **Profile Y** e **Profile angle (deg)**. Escolha **Place profile** para aplicar o posicionamento, **Hide profile** ou **Show profile** para alterar a visibilidade, ou **Delete profile** para removê-lo. Por exemplo, X 10 mm, Y 5 mm e ângulo 90 posicionam o desenho 10 mm na largura e 5 mm no comprimento da face da matéria-prima, girado um quarto de volta. O equivalente na automação é `move_dxf_profile`. O perfil permanece nessa face; ele não tem movimento independente em Z. A importação, o posicionamento e a exclusão podem ser desfeitos; a ocultação é um estado de exibição.

Um desenho sem unidades fica aguardando em **DXF units**, que mostra a largura e a altura dele nas duas interpretações. Escolha **Millimeters** ou **Inches** conforme as unidades pretendidas no desenho. **Cancel** não posiciona nada; o CamCraft nunca tenta adivinhar as unidades. A automação recusa a importação até que as unidades sejam informadas. Leia o resumo da importação para ver os itens DXF ignorados.

Duas falhas de desenho já não fazem perder o contorno inteiro. Um vértice de polilinha repetido (um segmento de comprimento zero) é ignorado e contado no resumo da importação como "zero-length polyline segment" (segmento de polilinha de comprimento zero), quando antes fazia o desenho ser recusado. Uma linha ou um arco cujas extremidades estejam dentro da tolerância de junção é recusado individualmente, e a mensagem o identifica pelo nome; os elementos vizinhos só se unem onde as próprias extremidades estejam dentro da tolerância, de modo que o restante de um contorno fechado mantém o seu laço e uma folga maior permanece aberta.

**Editar as cadeias de um perfil.** Cada linha de perfil DXF ou SVG na página Stock tem duas ações, os mesmos comandos das ferramentas MCP, que podem ser desfeitos. Marque cadeias, digite uma camada de destino e escolha **Move chains to layer**: um nome de camada novo cria a camada. **Split into parts** transforma o perfil em um perfil para cada peça. Uma recusa ("DXF profile chains not moved: ..." ou "DXF profile not split: ...") aparece na página e não altera nada: por exemplo, um nome de camada em branco, nenhuma cadeia marcada ou um perfil de uma só peça.

A importação DXF expande os blocos. Cada INSERT posiciona as linhas, os arcos, os círculos, as splines e as elipses do seu bloco. O posicionamento pode mover, girar, redimensionar e espelhar o bloco, e pode repeti-lo em linhas e colunas. Blocos aninhados são lidos até 8 níveis. Escalas desiguais, assim como splines e elipses em cada tamanho posicionado, tornam-se arcos tangentes com desvio máximo de 1 µm. Um bloco que contém a si mesmo, um bloco ausente e um excesso de cópias são recusados, e a mensagem os identifica pelo nome. Um arquivo danificado que esconde um registro MPOLYGON ou de superfície 3D em uma seção sem geometria é recusado, e não lido sem esse registro.

**Operações compatíveis:** Contorno 2D, Chanfro 2D, Traçado e Gravação podem gerar a partir de um perfil inteiro ou de cadeias ou camadas selecionadas. O chanfro exige cadeias fechadas. Bolsão 2D, Adaptativo 2D e Deslocamento 2D exigem a seleção de cadeias ou camadas fechadas e recusam um perfil inteiro como origem. Ranhura e Ranhura trocoidal exigem uma cadeia selecionada; Contorno a fio exige uma cadeia fechada selecionada. Cada tipo mantém as suas próprias verificações de ferramenta, matéria-prima e geometria. Os outros tipos recusam a geração a partir de perfis, e a mensagem os identifica pelo nome. Consulte [Perfis DXF](@/guide/operations/operations-2d.md#dxf-profiles) para ver as demais limitações de fresagem. Uma operação 3D precisa de um modelo sólido. As alturas de topo do modelo e de fundo do modelo não têm valor para um perfil; use referências da matéria-prima ou fixas.

**Mudança de arquivo incompatível:** os perfis exigem o formato de projeto versão 71 ou posterior. Uma compilação que leia somente a versão 70 ou anteriores recusa um arquivo mais novo, em vez de abrir a preparação sem os seus perfis. Guarde uma cópia mais antiga para quando precisar voltar a uma compilação mais antiga.

## Texto digitado como formas de contorno

O texto de contorno cria formas de letras fechadas em uma fonte **TrueType**. Ele é diferente dos traços de linha única usados para gravar texto. O laço interno de uma letra, como o furo do O, continua sendo um furo. As formas são armazenadas no projeto como um perfil no topo da matéria-prima da preparação; a fonte não é necessária para reabrir esse perfil.

Ainda não há no aplicativo para desktop uma caixa de diálogo de fontes de contorno nem um seletor de fontes. Crie primeiro a matéria-prima e depois use um [agente MCP](@/guide/automate/mcp.md) conectado ao aplicativo para chamar `insert_outline_text`. Por exemplo, os argumentos da ferramenta abaixo colocam a extremidade esquerda da linha de base a 10 mm na largura e 5 mm no comprimento do topo da matéria-prima, a partir da origem dele. Substitua o caminho da fonte por um arquivo no computador que executa o CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` é a altura das maiúsculas da fonte em mm, de 0.5 a 1000. `angle` gira a linha de base no sentido anti-horário, em graus, vista de cima. `letter_spacing` acrescenta um espaço em mm entre as letras. Use um arquivo `.ttf` ou um arquivo `.otf` com contornos TrueType. Contornos CFF, coleções de fontes, caracteres ausentes, contornos que se cruzam ou se tocam e texto vazio são recusados, e a mensagem os identifica pelo nome. A preparação precisa ter matéria-prima.

O resultado aparece junto com os outros **DXF profiles** na página Stock. Use **Profile X**, **Profile Y**, **Profile angle (deg)** e **Place profile** para movê-lo conforme descrito acima. A inserção é um único passo de desfazer. Salvar o projeto conserva as formas fechadas. As operações de perfil compatíveis e as respectivas limitações descritas acima também se aplicam ao texto de contorno, incluindo a regra de sobreposição por regiões amostradas do Chanfro 2D. Por exemplo, o Contorno 2D pode seguir o contorno de uma letra, ou o Chanfro 2D pode chanfrar a sua borda fechada; nenhuma das duas operações trata o contorno como uma peça sólida nem concede permissão para o corte de uma peça a ser mantida. Um Bolsão 2D, Adaptativo ou Deslocamento usina as cadeias fechadas selecionadas das letras. O laço interno de uma letra (por exemplo, no "O") só é uma ilha quando também é selecionado.

## Texto digitado para gravação

Digite o texto na página da operação de gravação: consulte [Gravação: texto digitado](../../operations/operations-2d/#typed-text). Na página **Stock**, no grupo de perfis, **Add text…** abre o mesmo formulário. **Insert text** cria um perfil que pode ser desfeito; escolha-o como **Source** de uma operação de gravação. O controle fica desativado enquanto a preparação não tem matéria-prima, e um texto recusado permanece no formulário para que você o corrija. Abrir ou iniciar outro projeto apaga o rascunho do texto.

## Modelos vinculados

A importação de um modelo a partir de um arquivo no aplicativo para desktop registra um vínculo com esse arquivo de origem. Quando o arquivo muda, o CamCraft o importa novamente por meio do comando de importação normal. Isso mantém a identidade do modelo e torna desatualizadas as trajetórias de ferramenta que dependem dele. Gere novamente e verifique o trabalho após uma alteração na origem. Por padrão, nada é gerado nem pós-processado automaticamente. A importação é um único passo de desfazer. Desfazer mantém o modelo antigo até que o arquivo mude novamente. Um arquivo ausente ou ilegível mantém o modelo e informa o problema na linha de status.

Para que as trajetórias da ferramenta acompanhem o modelo sem nenhum clique, ative **Regenerate toolpaths when a linked model changes** na página **Tools and import** de **Settings**. A opção vem desativada por padrão. Quando está ativada, o CamCraft espera até que o arquivo fique cerca de um segundo sem mudar, importa-o novamente e então regenera as operações que a alteração deixou com o estado Stale, como faz **Regenerate all stale**. Uma operação que já estava Stale antes da alteração fica por sua conta. Uma operação que não pode ser regenerada mantém a trajetória antiga, continua Stale e é citada pelo nome na linha de status. Nada é pós-processado nem salvo. A regeneração é um passo de desfazer próprio, posterior à importação. Se o arquivo mudar durante uma regeneração, o CamCraft deixa que ela termine e depois importa o arquivo e regenera novamente.

Um modelo vindo de um arquivo `.sc` do SolidCraft mantém suas seleções nessa reimportação sempre que possível. Uma seleção de face ou de região acompanha a face com o mesmo nome no SolidCraft, e uma seleção de cadeia de arestas acompanha a cadeia que passa entre as faces de mesmo nome de cada lado. Uma seleção só é transferida quando os nomes não deixam dúvida. Uma seleção que não pode ser transferida permanece como estava, o relatório de reimportação a cita pelo nome (uma aresta, por exemplo, como `edge 'F2:bottom | F2:side:a'`), a operação passa a indicar que precisa de revisão, e a geração continua recusando a seleção perdida, citando-a pelo nome.

**Save As** para outra pasta mantém cada vínculo relativo apontando para o mesmo arquivo. Antes de salvar, o CamCraft reescreve cada vínculo relativo em relação à nova pasta (`parts/x.stl` salvo de `old/` para `new/` torna-se `../old/parts/x.stl`), como um único passo de desfazer que só entra no histórico se o salvamento for bem-sucedido. Se o salvamento falhar, os vínculos são restaurados. Os vínculos absolutos e um salvamento na mesma pasta não mudam, nem o primeiro salvamento de um projeto que nunca foi salvo. Um vínculo que não pode ser escrito como relativo (um arquivo em outra unidade ou uma pasta que não pode ser lida) torna-se o caminho absoluto. A janela, o script `cam.save` e o `save_project` do MCP fazem isso, e a linha de status informa quantos vínculos foram reescritos.

Para interromper as atualizações, clique com o botão direito no modelo no navegador e escolha **Unlink from** seguido do nome do arquivo. Desfazer restaura o vínculo. O `set_model_link` do MCP pode vincular a outro caminho ou remover o vínculo. Um arquivo de origem que foi movido precisa de um novo vínculo; ainda não há na janela um controle Link to file. Consulte [como abrir um arquivo pela linha de comando](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Deslocamento de ponto zero

Cada preparação tem o seu próprio sistema de coordenadas da peça {{ <icon name="tree-wcs" /> }}. G54 a G59 é apenas o rótulo que o pós-processador escreve para ele. As alturas medidas a partir do deslocamento de ponto zero usam o deslocamento de ponto zero da preparação.

Na página WCS, **Pick markers in viewport** aceita os marcadores da caixa, os cantos da peça e os centros das arestas circulares. Um marcador da caixa tem prioridade quando há pontos sobrepostos. Um clique em um canto da peça coloca a origem nesse ponto; uma aresta circular fornece o seu centro.

Em uma preparação de fresagem, a página WCS desativa **Tilt about X (roll)**, **Tilt about Y (pitch)** e os botões **Turn X+**, **Turn X-**, **Turn Y+** e **Turn Y-**, porque a fresagem corta ao longo do Z da máquina e a geração recusa um deslocamento de ponto zero inclinado em relação a Z. Uma dica indica **Part alignment** na página Setup, que em vez disso gira a peça. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** e **Level** continuam ativos. Um valor digitado é aplicado quando você sai do respectivo campo, como um único passo de desfazer. Em um torno, os campos de inclinação e todos os seis botões de giro continuam ativos. Se um deslocamento de ponto zero de fresagem já existente estiver inclinado, a página avisa que a geração o recusará: clique em **Level** e depois gire a peça com Part alignment.

Os controles de alinhamento da preparação podem alinhar uma peça a partir de faces, eixos, três pontos ou uma parede cilíndrica. Para um cilindro, escolha **Pick wall**, selecione a sua parede curva, escolha o eixo de destino e, opcionalmente, um ângulo ou uma inversão, e depois escolha **Apply cylinder**. **Place origin** pode usar uma caixa do material bruto, uma caixa do modelo ou um vértice selecionado, mantendo a rotação do sistema de coordenadas da peça. Essas alterações podem ser desfeitas. O MCP oferece os mesmos comandos de cilindro e de origem.

Quando um eixo do deslocamento de ponto zero está invertido, a página WCS mostra a recusa do pós-processador para essa inversão, caso o pós-processador a recuse. A página informa que o programa está espelhado somente quando o pós-processador permite a inversão. Sem nenhum eixo invertido, a página não mostra nenhuma nota de inversão.

As operações de faceamento, contorno, bolsão e 2D Adaptive podem gerar trajetórias para recursos selecionados em uma preparação de fresagem alinhada. **3D Pocket**, **3D Adaptive** e **3D Finish** também funcionam nesse caso, incluindo os controles de área e os limites selecionados no referencial da preparação. Os controles de área adicionais nos tipos 2D, a inclinação combinada com seleções e os tipos de operação não verificados continuam sendo recusados com mensagens que os identificam pelo nome. Mantenha cada seleção na preparação para a qual foi feita; mudar o alinhamento torna desatualizadas as trajetórias afetadas.

<a id="carrying-stock-to-the-next-setup"></a>

## Transferência do material bruto para a próxima preparação

**New setup** com **Carry stock and WCS over** marcado inicia a nova preparação a partir de uma cópia do material bruto e do posicionamento do deslocamento de ponto zero da preparação ativa; reposicione a cópia para descrever como a peça é fixada novamente.

A cópia é feita uma única vez. Se o material bruto da primeira preparação for aumentado mais tarde e a nova preparação ainda usar a sua própria cópia, não editada, o pós-processamento é retido: a mensagem cita as duas preparações e informa quanto o material bruto maior ultrapassa a cópia. Defina novamente o material bruto da nova preparação ou deixe que ela receba o que a preparação anterior deixa. Uma cópia de uma cópia é comparada com o primeiro material bruto do qual se originou. Um material bruto que você mesmo definiu não é comparado.

Na página Settings de qualquer preparação posterior à primeira, a origem do material bruto pode ser, em vez disso, o que a preparação anterior deixa. A verificação, a usinagem de sobras e as verificações do dispositivo de fixação da peça dessa preparação passam então a considerar o material deixado pela preparação anterior, não o material bruto original. O CamCraft recusa essa escolha, com uma mensagem que a identifica pelo nome, quando não consegue verificar a transferência, por exemplo entre preparações em máquinas diferentes.

Uma preparação lateral pode transferir a matéria-prima anterior por qualquer giro em torno de X, Y ou Z, não apenas por um quarto de volta (90 graus): uma inclinação de 30 graus em um trunnion e um giro oblíquo também permitem a transferência. O que continua sendo recusado, com uma mensagem que cita o caso pelo nome, é uma transferência entre preparações em máquinas diferentes, um giro que espelha a peça, uma transferência em uma máquina que não é uma fresadora e um giro inclinado em uma matéria-prima mantida pelo motor de campo. Em uma transferência lateral, a simulação por colunas mantém um envoltório conservador: ela pode reter material a mais, mas nunca remove material apenas porque a preparação girou. Leia a nota de transferência no relatório de verificação.

Quando o histórico de cortes é grande demais para ser lido com exatidão (o número de colunas multiplicado pelo número de cortes ultrapassa dez milhões), como após um desbaste do modelo inteiro, uma preparação lateral é transferida como a envoltória das colunas, e não é recusada. A envoltória nunca é menor que o corpo e é no máximo uma célula maior em uma face girada, e os cortes posteriores ao giro são registrados nas colunas. A próxima preparação deixa de ser avaliada em relação ao bloco bruto, de modo que suas verificações de porta-ferramenta e de haste não apontam material bruto não cortado como se fosse a peça. Qualquer outra recusa da leitura exata, como geometria não finita, continua sendo uma recusa com mensagem que identifica o item pelo nome.

Uma matéria-prima em forma de caixa que mantém o seu histórico de cortes também mantém as paredes e cavidades usinadas após um giro lateral, seja de um quarto de volta ou não, e não apenas as alturas das colunas. A transferência mantém a geometria varrida pela ferramenta e lê intervalos de material separados ao longo das novas colunas, e os cortes posteriores, os recortes da matéria-prima e os giros seguintes os mantêm. As verificações do dispositivo de fixação da peça usam esses intervalos, de modo que um dispositivo de fixação da peça pode encostar em uma parede acabada ou ficar dentro de uma cavidade sem gerar uma falsa colisão. Um corte posterior que atravesse a peça continua sendo detectado.

O veredito mantém uma invasão cortada antes do giro, mesmo que essa envoltória a oculte na nova vista. Antes de manter as invasões, ele desconta os chanfros, as rebarbações e as marcações declarados pela preparação que está sendo deixada, inclusive quando a próxima preparação começa a partir de um novo bloco. Um corte mais profundo que o acabamento declarado continua sendo uma invasão; uma preparação posterior não pode apagá-la.

## Somente material bruto

Um material bruto criado a partir de um modelo pode ser uma peça fundida ou uma peça em bruto que, onde entra na preparação, já está abaixo da peça. Marque **The source model is raw stock only (not judged as the part)** na página Stock quando o modelo de origem for essa peça em bruto e a peça acabada for um modelo próprio. Nesse caso, a verificação de invasão do pós-processador não avalia o modelo de origem como a peça. Uma operação que usina o modelo de origem volta a avaliá-lo. O CamCraft informa, citando o nome, quando uma marca deixa de corresponder ao seu modelo.

Com a marca ativada, um material bruto que já está abaixo da peça nas alturas de entrada continua retendo o pós-processamento, como uma invasão. Para aceitar esse material bruto durante a sessão, reconheça os déficits herdados: o pós-processador passa então a comparar o material bruto que recebe com o material bruto que o programa deixa, na mesma grade de simulação, e informa em uma nota o número de células que permanecem nas alturas de entrada, a maior profundidade e a sua localização. Um déficit novo ou mais profundo continua retendo o pós-processamento. O reconhecimento está disponível pelo MCP: `set_raw_stock_only` com `report_inherited_deficits`. Ele vale somente durante a sessão; abrir o projeto o apaga e mantém a marca.

O reconhecimento tem um escopo restrito. Ele informa os déficits inalterados somente para uma única preparação vertical no motor de matéria-prima em colunas. Ele não os libera nestes casos:

- o percurso da matéria-prima abrange mais de uma preparação;
- uma operação planejada usa uma fresa para contradesmolde;
- o programa tem uma tocha: a tocha remove material que a matéria-prima em colunas nunca enxerga;
- um apalpador é executado em outra preparação.

Um programa de fio nunca lê a nota. A simulação da matéria-prima recusa um corte a fio em todos os casos e cita as leis do fio, porque são as leis do fio que o verificam.

Um programa somente de apalpadores ou de tochas não faz nenhum corte, portanto suas operações não avaliam nenhuma matéria-prima. O percurso da matéria-prima avalia esse programa, e o pós-processador o recusa, citando-o pelo nome, quando o percurso não consegue levar a matéria-prima dele de uma preparação para outra.

Fora desse escopo, a verificação completa de invasão da peça continua em vigor.

## Preparação guiada: nova preparação

Na página **Setups** (**Setup > Setups**), clique em **Guided setup…** para abrir a janela **Preparação guiada: nova preparação**. Ela percorre quatro etapas (ou duas quando **Set stock and WCS now** está desativado) e cria e ativa a nova preparação em uma única etapa de desfazer:

1. **Machine**: escolha a **Machine** e o **Post processor** para esta preparação sem alterar a máquina do documento nem qualquer outra preparação. A lista **Post processor** contém os pós-processadores que atendem à máquina escolhida e começa com o pós-processador do próprio arquivo de máquina (quando ele é um pós-processador integrado que atende à máquina e é diferente do pós-processador do documento). Desmarque **Set stock and WCS now** (ativado por padrão) para pular as páginas Stock e Work origin: a preparação então usa os valores padrão, e um bloco ou uma origem digitados anteriormente não são aplicados.
2. **Stock**: marque **Replace stock with a block** (primeira preparação) ou **Define a block** (preparação posterior) para posicionar um bloco alinhado aos eixos por **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** e **Bottom Z**.
3. **Work origin**: marque **Place the origin at XYZ** para definir **Origin X**, **Origin Y** e **Origin Z** mantendo a orientação existente (use o editor normal para seleções na área de visualização ou mudanças de orientação).
4. **Review**: verifica o resumo da preparação antes de **Finish**. Ao criar a primeira preparação havendo operações não atribuídas, marque **I understand these changes affect unassigned operations** para continuar.

A janela do assistente mantém fixas a altura do corpo e a área de status, para que **Back**, **Next**, **Finish** e **Cancel** permaneçam em uma única linha. Qualquer motivo que impeça você de continuar aparece como uma simples dica, e não como um erro, e **Next** e **Finish** são os botões principais. O assistente da ferramenta MCP deixa o pós-processador sem definir.

<a id="machines"></a>

## Máquinas

O botão de área de trabalho no grupo Setup monta uma máquina integrada para fresagem, torneamento, torno-fresamento, corte a plasma, máquina de eletroerosão a fio, eletroerosão por penetração ou corte a laser, e a faixa de opções mostra somente as operações que essa máquina pode executar. Torno-fresamento é um torno com ferramentas acionadas, e não torneamento em uma fresadora: veja [Torno-fresa](@/guide/check-and-post/machines.md#mill-turn). O CamCraft também inclui arquivos de máquina para várias fresadoras Tormach. A janela **Machines**, que é aberta a partir do nó Machine de uma preparação no Browser, seleciona e edita a máquina. A página **Library** dela permite navegar, validar e editar arquivos de máquina `.mch`. Veja [Tipos de máquina](@/guide/check-and-post/machines.md) para saber o que cada tipo permite.

A janela **Machines** tem duas páginas: **This setup** e **Library**. Ela abre em **This setup**. A página Library tem uma caixa de pesquisa e os botões de origem **All**, **Shipped**, **My machines**, **In project** e **Favourites**. A tabela abaixo deles tem um grupo para cada tipo de máquina: fresadora, torno, torno-fresa, plasma, jato de água, laser, máquina de eletroerosão a fio e eletroerosão por penetração. **My machines** lista os arquivos de máquina que você adicionou. Um arquivo de máquina que você adiciona (novo, cópia, importação) recebe uma estrela, e você pode retirá-la. **Favourites** lista as máquinas com estrela; a página abre nele quando alguma máquina tem estrela; caso contrário, em **All**. A máquina que a preparação usa permanece na lista em cada botão. Uma pesquisa ou um botão de origem abre cada grupo que tenha um resultado. O cartão de detalhes mostra as propriedades da máquina selecionada. **New...** no rodapé lista os tipos e inicia um novo arquivo de máquina do tipo escolhido. O rodapé permanece visível enquanto você rola a tabela ou o cartão.

Um clique simples seleciona uma máquina para inspeção e não altera a preparação. A lista **Use for** no alto da página indica a preparação ativa, e o botão no rodapé mostra **Use for <setup>** com esse nome. Clique no botão, ou clique duas vezes em uma linha válida e não montada da tabela, para atribuir a máquina selecionada à preparação ativa em uma única etapa de desfazer (Ctrl+Z ou Cmd+Z restaura a máquina anterior). A janela pode mostrar uma preparação que não é a ativa. Nesse caso, a página Library mostra `<setup> is not the active setup`, e o botão e o clique duplo continuam gravando a máquina da preparação ativa. Se a máquina selecionada já estiver montada, o botão fica desativado e `Cannot assign:` informa isso. Uma máquina reprovada na validação mostra `Cannot assign - fails validation`; as recusas dela são linhas de Issues.

A lista de máquinas, a lista de porta-ferramentas da janela da biblioteca de ferramentas, as listas de materiais das linhas de corte e as listas de ferramentas e porta-ferramentas de origem do assistente de ferramenta têm um campo de texto no alto da lista aberta. A digitação filtra as entradas (sem diferenciar maiúsculas de minúsculas, qualquer parte do nome); as teclas de seta movem, Enter seleciona e Escape fecha a lista e mantém o valor antigo.

Um arquivo de máquina declara dados como curso dos eixos, faixa de velocidade de rotação do fuso e suporte a rosqueamento rígido. O CamCraft verifica um programa em relação aos dados declarados pela máquina montada antes de fazer o pós-processamento. Um arquivo de máquina não é garantia de que uma máquina real seja segura para operar: confira os números dele com o manual da sua máquina.

## Preparações em máquinas diferentes

As preparações podem estar em máquinas ou pós-processadores diferentes. Cada um desses grupos é gerado em sua própria máquina, e Post grava um arquivo NC por máquina e pós-processador, cada um verificado em relação à sua própria máquina.

<a id="setup-sheets"></a>

## Folhas de preparação

A página Setups lista as ferramentas de cada preparação na ordem de troca, com os comprimentos de corte e de avanço rápido e o tempo estimado. **Export setup sheets…** grava uma página de texto por preparação. O pós-processamento não as grava.

Cada operação gerada também mostra seu próprio tempo estimado: na linha dela no Browser ("est 2:06"), na faixa de status da página Properties dela e na linha dela abaixo da respectiva ferramenta na lista de ferramentas, com o tempo de corte e o de avanço rápido separados (o tempo de corte inclui os tempos de espera dos ciclos). Uma operação desatualizada, com falha, bloqueada ou nunca gerada não mostra tempo ("stale" ou "-"), nunca 0. Cada linha de ferramenta da lista de ferramentas é a soma das suas operações mais 20 s para cada carregamento da ferramenta, mostrado como uma linha própria "tool change" (troca de ferramenta). Enquanto uma operação está desatualizada, sua trajetória antiga ainda conta na linha da ferramenta, portanto as linhas das operações não somam o valor dessa linha até que você a gere novamente. Via MCP, `get_job` fornece para cada operação atual `est_s`, `est_cut_s` e `est_rapid_s` em segundos.

Abaixo da linha de uma operação com **Entry positions (pre-drilled)** ativado, a folha instrui o operador a fazer primeiro os furos de entrada. Com uma trajetória da ferramenta atual que desce por furos já feitos, ela lista cada entrada: sua posição, o menor Z do mergulho nesse ponto, o diâmetro da broca e o nome e a ferramenta da operação Drill. Se a trajetória não descer por nenhum furo já feito (por exemplo, se a broca for estreita demais), a folha informa isso e que a entrada da operação permanece. Se a trajetória da ferramenta não estiver atual, a folha informa que as posições de entrada não são conhecidas: gere a operação. As posições são os locais onde uma descida reta em avanço da operação encontra uma de uma operação Drill anterior na mesma preparação, dentro de 0.001 mm. Uma operação sem essa opção ativada não imprime nada.

Para saber qual unidade e qual ponto zero cada número usa, veja [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
