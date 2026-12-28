+++
title = "Preparações"
description = "Matéria-prima, deslocações do zero peça, máquinas, pós-processadores e dispositivos de fixação da peça, por preparação."
weight = 1
aliases = ["guide/setups/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Uma preparação contém a matéria-prima, a deslocação do zero peça, a máquina, o pós-processador, os dispositivos de fixação da peça e as ferramentas de um aperto. **Create first setup** (Setup > Setups) transforma a matéria-prima e a deslocação do zero peça do documento numa preparação explícita. **New setup** adiciona outra. Uma preparação vazia sem máquina herdada usa a máquina marcada com **Set as default** na Machines Library. As operações com falha e as suprimidas contam. **Issues** explica as predefinições ignoradas ou recusadas enquanto a preparação está no projeto aberto e não tem máquina.

## A preparação no navegador

Cada preparação aparece no navegador. Clique na linha da própria preparação {{ <icon name="tree-setup" /> }} para abrir a respetiva página **Settings**: se é a preparação ativa, de onde vem a sua matéria-prima, como a peça está alinhada e o rótulo do sistema de coordenadas da peça que o pós-processador escreve. Por baixo estão as linhas da preparação:

- {{ <icon name="tree-wcs" /> }} **WCS:** a deslocação do zero peça da preparação.
- {{ <icon name="tree-stock" /> }} **Stock:** a matéria-prima da preparação.
- {{ <icon name="tree-op-group" /> }} **Operations:** as operações da preparação.
- {{ <icon name="tree-machine" /> }} **Machine:** a máquina da preparação. Pode seguir a máquina do documento ou ter a sua própria. **Load machine (.mch)** carrega um ficheiro de máquina. No navegador, um ficheiro de máquina ou de pós-processador que carregue dura enquanto durar a sessão e é assinalado com **(this session)** nas listas. O carregamento de um ficheiro cujo nome de máquina já está a ser utilizado, com texto diferente, é recusado, e o original continua disponível. Um único ficheiro de máquina ou de pós-processador com mais de 32 MiB é recusado antes de o navegador o ler. Numa máquina que roda a peça num eixo rotativo, esta página também indica a origem do sistema de coordenadas da peça da preparação a partir do pivô rotativo, da qual o pós-processador necessita: consulte [Rotação de indexação](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** o pós-processador com o qual a preparação escreve o programa: um pós-processador integrado, ou **Load post (.cps)** para um script seu.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** tornos para máquinas, grampos e outros meios de fixação da peça, importados ou posicionados a partir da biblioteca de dispositivos de fixação da peça. Consulte [Fixação da peça e dispositivos de fixação da peça](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** as ferramentas utilizadas pelas operações desta preparação, pela ordem de troca.

![Visão geral de uma preparação no CamCraft, com a árvore do navegador, a peça, o contorno da matéria-prima, a deslocação do zero peça e as trajetórias do utensílio 2D geradas](../../../images/guide/setup-overview.png)

## Grupos no navegador

Os modelos podem ser organizados no navegador em **grupos de modelos** persistentes. Um grupo tem uma chave estável (`ModelGroup1`, `ModelGroup2`, ...), que nunca muda, e um rótulo de apresentação cujo nome pode alterar. Um modelo pertence, no máximo, a um grupo, e um grupo não contém geometria: nunca é a origem de uma operação e não altera a matéria-prima, a simulação nem a saída pós-processada.

Clique com o botão direito num modelo e, em **Group**, escolha **Add to group…** (que disponibiliza **New model group…** e os grupos existentes), **Move to group…** ou **Remove from group**. Clique com o botão direito na linha de um grupo para utilizar **Rename**, **Add models…**, **Hide group** ou **Show group**, e **Delete group (keep models)**. A linha de um grupo abre a página Model Group; seleciona o grupo, e não os seus membros. Um botão de expansão na linha mostra ou oculta os membros. **Hide group** oculta os membros na vista, para além do estado definido pelo ícone de olho de cada modelo, pelo que um modelo que tinha ocultado continua oculto quando o grupo é mostrado novamente. Eliminar um grupo mantém os seus modelos, e anular a eliminação de um modelo repõe-no no seu lugar no grupo.

Os grupos são guardados no ficheiro de projeto, e um ficheiro sem grupos permanece inalterado. As ferramentas MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` e `remove_model_from_group` fazem o mesmo que o navegador, cada uma como um único passo de anulação. Transformações, cópias e matrizes de grupos, bem como grupos aninhados, não fazem parte desta versão.

<a id="place-a-dxf-profile"></a>

## Posicionar um perfil DXF

Um desenho DXF é um perfil sobre a matéria-prima de uma preparação, não um modelo sólido. Crie primeiro a matéria-prima. Na página **Stock**, abra **DXF profiles** e escolha **Add DXF profile…**. Na aplicação para ambiente de trabalho, também pode largar um ficheiro `.dxf` na janela para o importar para a matéria-prima da preparação ativa. Largar um ficheiro sem matéria-prima é recusado: "make a stock first (Setup > Stock)" (crie primeiro uma matéria-prima). Largar ficheiros no navegador é recusado; utilize a aplicação para ambiente de trabalho neste fluxo de trabalho.

Os comandos de automatização `import_dxf` (MCP) e `cam.importDxf(path, { setup, units, join_tol, name })` (script) posicionam-no no topo da matéria-prima, na origem da matéria-prima. Em matéria-prima em forma de caixa ou de cilindro, essa origem é o centro em XY. Uma matéria-prima movida ou redimensionada leva consigo o seu perfil.

Cada linha de perfil tem **Profile X**, **Profile Y** e **Profile angle (deg)**. Escolha **Place profile** para aplicar o posicionamento, **Hide profile** ou **Show profile** para alterar a visibilidade, ou **Delete profile** para o remover. Por exemplo, X 10 mm, Y 5 mm e ângulo 90 posicionam o desenho 10 mm na largura e 5 mm no comprimento da face da matéria-prima, rodado um quarto de volta. O equivalente na automatização é `move_dxf_profile`. O perfil permanece nessa face; não tem movimento independente em Z. A importação, o posicionamento e a eliminação podem ser anulados; a ocultação é um estado da vista.

Um desenho sem unidades fica a aguardar em **DXF units**, que mostra a respetiva largura e altura nas duas interpretações. Escolha **Millimeters** ou **Inches** de acordo com as unidades pretendidas no desenho. **Cancel** não posiciona nada; o CamCraft nunca tenta adivinhar as unidades. A automatização recusa a importação até que as unidades sejam indicadas. Leia o resumo da importação para ver os itens DXF ignorados.

Duas falhas de desenho já não fazem perder o contorno inteiro. Um vértice de polilinha repetido (um segmento de comprimento zero) é ignorado e contado no resumo da importação como "zero-length polyline segment" (segmento de polilinha de comprimento zero), quando antes fazia com que o desenho fosse recusado. Uma linha ou um arco cujas extremidades estejam dentro da tolerância de união é recusado individualmente, e a mensagem identifica-o pelo nome; os elementos vizinhos só se unem onde as respetivas extremidades estejam dentro da tolerância, pelo que o resto de um contorno fechado mantém o seu laço e uma folga maior permanece aberta.

**Editar as cadeias de um perfil.** Cada linha de perfil DXF ou SVG na página Stock tem duas ações, os mesmos comandos das ferramentas MCP, que podem ser anulados. Assinale cadeias, escreva uma camada de destino e escolha **Move chains to layer**: um nome de camada novo cria a camada. **Split into parts** transforma o perfil num perfil para cada peça. Uma recusa ("DXF profile chains not moved: ..." ou "DXF profile not split: ...") aparece na página e não altera nada: por exemplo, um nome de camada em branco, nenhuma cadeia assinalada ou um perfil de uma só peça.

A importação DXF expande os blocos. Cada INSERT posiciona as linhas, os arcos, os círculos, as splines e as elipses do seu bloco. O posicionamento pode mover, rodar, redimensionar e espelhar o bloco, e pode repeti-lo em linhas e colunas. Os blocos imbricados são lidos até 8 níveis. As escalas desiguais, bem como as splines e as elipses em cada tamanho posicionado, tornam-se arcos tangentes com um desvio máximo de 1 µm. Um bloco que se contém a si próprio, um bloco em falta e um excesso de cópias são recusados, e a mensagem identifica-os pelo nome. Um ficheiro danificado que esconde um registo MPOLYGON ou de superfície 3D numa secção sem geometria é recusado, e não lido sem esse registo.

**Operações suportadas:** Contorno 2D, Chanfro 2D, Traçado e Gravação podem gerar a partir de um perfil inteiro ou de cadeias ou camadas selecionadas. O chanfro exige cadeias fechadas. Bolsão 2D, Adaptativo 2D e Deslocamento 2D exigem a seleção de cadeias ou camadas fechadas e recusam um perfil inteiro como origem. Ranhura e Ranhura trocoidal exigem uma cadeia selecionada; Contorno a fio exige uma cadeia fechada selecionada. Cada tipo mantém as suas próprias verificações de ferramenta, matéria-prima e geometria. Os outros tipos recusam a geração a partir de perfis, e a mensagem identifica-os pelo nome. Consulte [Perfis DXF](@/guide/operations/operations-2d.md#dxf-profiles) para ver as restantes limitações de fresagem. Uma operação 3D precisa de um modelo sólido. As alturas do topo do modelo e do fundo do modelo não têm valor para um perfil; use referências da matéria-prima ou fixas.

**Alteração de ficheiro incompatível:** os perfis exigem o formato de projeto versão 71 ou posterior. Uma compilação que leia apenas a versão 70 ou anteriores recusa um ficheiro mais recente, em vez de abrir a preparação sem os respetivos perfis. Guarde uma cópia mais antiga para quando precisar de voltar a uma compilação mais antiga.

## Texto introduzido como formas de contorno

O texto de contorno cria formas de letras fechadas num tipo de letra **TrueType**. É diferente dos traços de linha única usados para gravar texto. O laço interior de uma letra, como o furo do O, continua a ser um furo. As formas são guardadas no projeto como um perfil no topo da matéria-prima da preparação; o tipo de letra não é necessário para reabrir esse perfil.

Ainda não existe na aplicação para computador uma caixa de diálogo de tipos de letra de contorno nem um seletor de tipos de letra. Crie primeiro a matéria-prima e depois use um [agente MCP](@/guide/automate/mcp.md) ligado à aplicação para chamar `insert_outline_text`. Por exemplo, os argumentos da ferramenta abaixo colocam a extremidade esquerda da linha de base a 10 mm na largura e 5 mm no comprimento do topo da matéria-prima, a partir da origem deste. Substitua o caminho do tipo de letra por um ficheiro no computador que executa o CamCraft:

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

`height` é a altura das maiúsculas do tipo de letra em mm, de 0.5 a 1000. `angle` roda a linha de base no sentido anti-horário, em graus, vista de cima. `letter_spacing` acrescenta um espaço em mm entre as letras. Use um ficheiro `.ttf` ou um ficheiro `.otf` com contornos TrueType. Os contornos CFF, as coleções de tipos de letra, os carateres em falta, os contornos que se cruzam ou se tocam e o texto vazio são recusados, e a mensagem identifica-os pelo nome. A preparação tem de ter matéria-prima.

O resultado aparece juntamente com os outros **DXF profiles** na página Stock. Use **Profile X**, **Profile Y**, **Profile angle (deg)** e **Place profile** para o mover conforme descrito acima. A inserção é um único passo de anulação. Guardar o projeto conserva as formas fechadas. As operações de perfil suportadas e as respetivas limitações descritas acima também se aplicam ao texto de contorno, incluindo a regra de sobreposição por regiões amostradas do Chanfro 2D. Por exemplo, o Contorno 2D pode seguir o contorno de uma letra, ou o Chanfro 2D pode chanfrar o seu rebordo fechado; nenhuma das duas operações trata o contorno como uma peça sólida nem concede permissão para o corte de uma peça a manter. Um Bolsão 2D, Adaptativo ou Deslocamento remove o material no interior das cadeias fechadas selecionadas das letras. O laço interior de uma letra (por exemplo, no "O") só é uma ilha quando também é selecionado.

## Texto introduzido para gravação

Escreva o texto na página da operação de gravação: consulte [Gravação: texto introduzido](../../operations/operations-2d/#typed-text). Na página **Stock**, no grupo de perfis, **Add text…** abre o mesmo formulário. **Insert text** cria um perfil que pode ser anulado; escolha-o como **Source** de uma operação de gravação. O controlo fica desativado enquanto a preparação não tiver matéria-prima, e um texto recusado permanece no formulário para que o possa corrigir. Abrir ou iniciar outro projeto apaga o rascunho do texto.

## Modelos ligados

A importação de um modelo a partir de um ficheiro na aplicação para computador regista uma ligação a esse ficheiro de origem. Quando o ficheiro muda, o CamCraft importa-o novamente através do comando de importação normal. Isto mantém a identidade do modelo e torna desatualizadas as trajetórias do utensílio que dependem dele. Gere novamente e verifique o trabalho após uma alteração na origem. Por predefinição, nada é gerado nem pós-processado automaticamente. A importação é um único passo de anulação. Anular mantém o modelo antigo até que o ficheiro volte a mudar. Um ficheiro em falta ou ilegível mantém o modelo e comunica o problema na linha de estado.

Para que as trajetórias do utensílio acompanhem o modelo sem nenhum clique, ative **Regenerate toolpaths when a linked model changes** na página **Tools and import** de **Settings**. A opção está desativada por predefinição. Quando está ativada, o CamCraft espera até o ficheiro estar cerca de um segundo sem mudar, importa-o novamente e depois regenera as operações que a alteração deixou no estado Stale, como faz **Regenerate all stale**. Uma operação que já estava Stale antes da alteração fica a seu cargo. Uma operação que não possa ser regenerada mantém a trajetória antiga, continua Stale e é indicada pelo nome na linha de estado. Nada é pós-processado nem guardado. A regeneração é um passo de anulação próprio, posterior à importação. Se o ficheiro mudar enquanto decorre uma regeneração, o CamCraft deixa-a terminar e depois importa o ficheiro e regenera novamente.

Um modelo proveniente de um ficheiro `.sc` do SolidCraft mantém as suas seleções nessa reimportação sempre que possível. Uma seleção de face ou de região acompanha a face com o mesmo nome no SolidCraft, e uma seleção de cadeia de arestas acompanha a cadeia que passa entre as faces com os mesmos nomes de cada lado. Uma seleção só é transferida quando os nomes não deixam dúvidas. Uma seleção que não possa ser transferida permanece como estava, o relatório de reimportação indica-a pelo nome (uma aresta, por exemplo, como `edge 'F2:bottom | F2:side:a'`), a operação passa a indicar que precisa de revisão, e a geração continua a recusar a seleção perdida, identificando-a pelo nome.

**Save As** para outra pasta mantém cada ligação relativa a apontar para o mesmo ficheiro. Antes de guardar, o CamCraft volta a escrever cada ligação relativa em relação à nova pasta (`parts/x.stl` guardado de `old/` para `new/` torna-se `../old/parts/x.stl`), como um único passo de anulação que só entra no histórico se a gravação for bem-sucedida. Se a gravação falhar, as ligações são repostas. As ligações absolutas e uma gravação na mesma pasta não mudam, nem a primeira gravação de um projeto que nunca foi guardado. Uma ligação que não possa ser escrita como relativa (um ficheiro noutra unidade ou uma pasta que não pode ser lida) torna-se o caminho absoluto. A janela, o script `cam.save` e o `save_project` do MCP fazem todos isto, e a linha de estado indica quantas ligações foram reescritas.

Para parar as atualizações, clique com o botão direito do rato no modelo no navegador e escolha **Unlink from** seguido do nome do ficheiro. Anular repõe a ligação. O `set_model_link` do MCP pode ligar a outro caminho ou remover a ligação. Um ficheiro de origem que tenha sido movido precisa de uma nova ligação; ainda não existe na janela um controlo Link to file. Consulte [como abrir um ficheiro a partir da linha de comandos](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Deslocação do zero peça

Cada preparação tem o seu próprio sistema de coordenadas da peça {{ <icon name="tree-wcs" /> }}. G54 a G59 é apenas a designação que o pós-processador escreve para ele. As alturas medidas a partir da deslocação do zero peça usam a deslocação da preparação.

Na página do sistema de coordenadas da peça (WCS), **Pick markers in viewport** aceita os marcadores da caixa, os cantos da peça e os centros das arestas circulares. Um marcador da caixa tem prioridade quando há pontos sobrepostos. Um clique num canto da peça coloca a origem nesse ponto; uma aresta circular fornece o seu centro.

Numa preparação de fresagem, a página do sistema de coordenadas da peça (WCS) desativa **Tilt about X (roll)**, **Tilt about Y (pitch)** e os botões **Turn X+**, **Turn X-**, **Turn Y+** e **Turn Y-**, porque na fresagem o corte é feito ao longo do Z da máquina e a geração recusa uma deslocação do zero peça inclinada em relação a Z. Uma sugestão remete para **Part alignment** na página Setup, que em alternativa roda a peça. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** e **Level** continuam ativos. Um valor introduzido é aplicado quando sai do respetivo campo, como um único passo de anulação. Num torno, os campos de inclinação e os seis botões de rotação continuam ativos. Se uma deslocação do zero peça de fresagem já existente estiver inclinada, a página avisa que a geração a recusará: clique em **Level** e depois rode a peça com Part alignment.

Os comandos de alinhamento da preparação podem alinhar uma peça a partir de faces, eixos, três pontos ou uma parede cilíndrica. Para um cilindro, escolha **Pick wall**, selecione a respetiva parede curva, escolha o eixo de destino e, opcionalmente, um ângulo ou uma inversão, e depois escolha **Apply cylinder**. **Place origin** pode usar uma caixa da matéria-prima, uma caixa do modelo ou um vértice selecionado, mantendo a rotação do sistema de coordenadas da peça. Estas alterações podem ser anuladas. O MCP disponibiliza os mesmos comandos de cilindro e de origem.

Quando um eixo da deslocação do zero peça está invertido, a página WCS mostra a recusa do pós-processador para essa inversão, caso o pós-processador a recuse. A página indica que o programa está espelhado apenas quando o pós-processador permite a inversão. Sem nenhum eixo invertido, a página não mostra nenhuma nota de inversão.

As operações de faceamento, contorno, bolsão e 2D Adaptive podem gerar trajetórias para elementos selecionados numa preparação de fresagem alinhada. **3D Pocket**, **3D Adaptive** e **3D Finish** também funcionam nesse caso, incluindo os comandos de área e os limites selecionados no referencial da preparação. Os comandos de área adicionais nos tipos 2D, a inclinação combinada com seleções e os tipos de operação não verificados continuam a ser recusados com mensagens que os identificam pelo nome. Mantenha cada seleção na preparação a que se destina; alterar o alinhamento torna desatualizadas as trajetórias afetadas.

<a id="carrying-stock-to-the-next-setup"></a>

## Transferência da matéria-prima para a preparação seguinte

**New setup** com **Carry stock and WCS over** assinalado inicia a nova preparação a partir de uma cópia da matéria-prima e do posicionamento da deslocação do zero peça da preparação ativa; reposicione a cópia para descrever como a peça volta a ser apertada.

A cópia é feita uma única vez. Se a matéria-prima da primeira preparação for aumentada mais tarde e a nova preparação ainda usar a sua própria cópia, não editada, o pós-processamento é retido: a mensagem indica as duas preparações e quanto a matéria-prima maior ultrapassa a cópia. Defina novamente a matéria-prima da nova preparação ou deixe que esta receba o que a preparação anterior deixa. Uma cópia de uma cópia é comparada com a primeira matéria-prima da qual teve origem. Uma matéria-prima definida por si não é comparada.

Na página Settings de qualquer preparação posterior à primeira, a origem da matéria-prima pode ser, em vez disso, o que a preparação anterior deixa. A verificação, a maquinagem de sobras e as verificações do dispositivo de fixação da peça dessa preparação passam então a considerar o material deixado pela preparação anterior, e não a matéria-prima inicial. O CamCraft recusa essa escolha, com uma mensagem que a identifica pelo nome, quando não consegue verificar a transferência, por exemplo entre preparações em máquinas diferentes.

Uma preparação de lado pode transferir a matéria-prima anterior através de qualquer rotação em torno de X, Y ou Z, e não apenas de um quarto de volta (90 graus): uma inclinação de berço basculante de 30 graus e uma rotação oblíqua também são transferidas. O que continua a ser recusado, com indicação do nome, é uma transferência entre preparações em máquinas diferentes, uma rotação que espelha a peça, uma transferência numa máquina que não seja uma fresadora e uma rotação inclinada numa matéria-prima mantida pelo motor de simulação por campo de alturas. Numa transferência lateral, a simulação por colunas mantém um invólucro conservador: pode reter material a mais, mas nunca remove material apenas porque a preparação foi rodada. Leia a nota de transferência no relatório de verificação.

Quando o histórico de cortes é demasiado grande para ser lido com exatidão (o número de colunas multiplicado pelo número de cortes ultrapassa dez milhões), como após um desbaste do modelo inteiro, uma preparação lateral é transferida como a envolvente das colunas, e não é recusada. A envolvente nunca é menor do que o corpo e é, no máximo, uma célula maior numa face rodada, e os cortes posteriores à rotação são registados nas colunas. A preparação seguinte deixa de ser avaliada em relação ao bloco em bruto, pelo que as suas verificações de porta-ferramenta e de encabadouro não assinalam matéria-prima não cortada como se fosse a peça. Qualquer outra recusa da leitura exata, como geometria não finita, continua a ser uma recusa com uma mensagem que identifica o item pelo nome.

Uma matéria-prima em forma de caixa que mantém o seu histórico de cortes mantém também as paredes e cavidades maquinadas após uma rotação para o lado, seja ou não de um quarto de volta, e não apenas as alturas das colunas. A transferência mantém a geometria varrida pela ferramenta e lê intervalos de material separados ao longo das novas colunas, e os cortes posteriores, os recortes da matéria-prima e as rotações seguintes mantêm-nos. As verificações do dispositivo de fixação da peça usam esses intervalos, pelo que um dispositivo de fixação da peça pode encostar a uma parede acabada ou ficar dentro de uma cavidade sem gerar uma falsa colisão. Um corte posterior que atravesse a peça continua a ser detetado.

O veredito mantém uma invasão cortada antes da rotação, mesmo que essa envolvente a oculte na nova vista. Antes de manter as invasões, desconta os chanfros, as rebarbações e as marcações declarados pela preparação que é deixada, inclusive quando a preparação seguinte começa a partir de um novo bloco. Um corte mais profundo do que o acabamento declarado continua a ser uma invasão; uma preparação posterior não a pode apagar.

## Apenas matéria-prima em bruto

Uma matéria-prima criada a partir de um modelo pode ser uma peça fundida ou uma peça em bruto que, no ponto onde entra na preparação, já está abaixo da peça. Assinale **The source model is raw stock only (not judged as the part)** na página Stock quando o modelo de origem for essa peça em bruto e a peça acabada for um modelo próprio. Nesse caso, a verificação de invasão do pós-processador não avalia o modelo de origem como a peça. Uma operação que maquina o modelo de origem volta a avaliá-lo. O CamCraft informa, indicando o nome, quando uma marca deixa de corresponder ao seu modelo.

Com a marca ativada, uma matéria-prima que já esteja abaixo da peça nas alturas de entrada continua a reter o pós-processamento, como uma invasão. Para aceitar essa matéria-prima durante a sessão, reconheça os défices herdados: o pós-processador passa então a comparar a matéria-prima que recebe com a matéria-prima que o programa deixa, na mesma grelha de simulação, e indica numa nota o número de células que permanecem nas alturas de entrada, a maior profundidade e a sua localização. Um défice novo ou mais profundo continua a reter o pós-processamento. O reconhecimento está disponível através do MCP: `set_raw_stock_only` com `report_inherited_deficits`. É válido apenas durante a sessão; abrir o projeto apaga-o e mantém a marca.

O reconhecimento tem um âmbito restrito. Indica os défices inalterados apenas para uma única preparação vertical no motor de matéria-prima por colunas. Não os liberta nos seguintes casos:

- o percurso da matéria-prima abrange mais do que uma preparação;
- uma operação planeada usa uma fresa para contradesmolde;
- o programa tem uma tocha: a tocha remove material que a matéria-prima por colunas nunca vê;
- um apalpador é executado noutra preparação.

Um programa de fio nunca lê a nota. A simulação da matéria-prima recusa um corte a fio em todos os casos e indica as leis do fio, porque são as leis do fio que o verificam.

Um programa apenas de apalpadores ou de tochas não efetua nenhum corte, pelo que as suas operações não avaliam nenhuma matéria-prima. O percurso da matéria-prima avalia esse programa, e o pós-processador recusa-o, indicando-o pelo nome, quando o percurso não consegue transferir a respetiva matéria-prima entre preparações.

Fora desse âmbito, a verificação completa de invasão continua em vigor.

## Preparação guiada: nova preparação

Na página **Setups** (**Setup > Setups**), clique em **Guided setup…** para abrir a janela **Preparação guiada: nova preparação**. Esta percorre quatro passos (ou dois quando **Set stock and WCS now** está desativado) e cria e ativa a nova preparação num único passo de anulação:

1. **Machine**: escolha a **Machine** e o **Post processor** para esta preparação sem alterar a máquina do documento nem qualquer outra preparação. A lista **Post processor** contém os pós-processadores que servem a máquina escolhida e começa com o pós-processador do próprio ficheiro de máquina (quando este é um pós-processador integrado que serve a máquina e difere do pós-processador do documento). Desmarque **Set stock and WCS now** (ativado por predefinição) para ignorar as páginas Stock e Work origin: a preparação usa então as predefinições, e um bloco ou uma origem introduzidos anteriormente não são aplicados.
2. **Stock**: assinale **Replace stock with a block** (primeira preparação) ou **Define a block** (preparação posterior) para posicionar um bloco alinhado com os eixos através de **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** e **Bottom Z**.
3. **Work origin**: assinale **Place the origin at XYZ** para definir **Origin X**, **Origin Y** e **Origin Z** mantendo a orientação existente (use o editor normal para seleções na área de visualização ou alterações de orientação).
4. **Review**: verifica o resumo da preparação antes de **Finish**. Ao criar a primeira preparação existindo operações não atribuídas, assinale **I understand these changes affect unassigned operations** para continuar.

A janela do assistente mantém fixas a altura do corpo e a área de estado, para que **Back**, **Next**, **Finish** e **Cancel** permaneçam numa única linha. Qualquer motivo que impeça de continuar aparece como uma simples sugestão, e não como um erro, e **Next** e **Finish** são os botões principais. O assistente da ferramenta MCP deixa o pós-processador por definir.

<a id="machines"></a>

## Máquinas

O botão de área de trabalho no grupo Setup monta uma máquina integrada para fresagem, torneamento, torneamento-fresagem, corte por plasma, máquina de eletroerosão a fio, eletroerosão por penetração ou corte a laser, e o friso mostra apenas as operações que essa máquina pode executar. O torneamento-fresagem é um torno com ferramentas motorizadas, e não torneamento numa fresadora: consulte [Torneamento-fresagem](@/guide/check-and-post/machines.md#mill-turn). O CamCraft inclui também ficheiros de máquina para várias fresadoras Tormach. A janela **Machines**, que se abre a partir do nó Machine de uma preparação no Browser, seleciona e edita a máquina. A sua página **Library** permite navegar, validar e editar ficheiros de máquina `.mch`. Consulte [Tipos de máquina](@/guide/check-and-post/machines.md) para saber o que cada tipo permite.

A janela **Machines** tem duas páginas: **This setup** e **Library**. Abre em **This setup**. A página Library tem uma caixa de pesquisa e os botões de origem **All**, **Shipped**, **My machines**, **In project** e **Favourites**. A tabela por baixo deles tem um grupo para cada tipo de máquina: fresadora, torno, torno-fresa, plasma, jato de água, laser, máquina de eletroerosão a fio e eletroerosão por penetração. **My machines** apresenta os ficheiros de máquina que adicionou. Um ficheiro de máquina que adicione (novo, cópia, importação) recebe uma estrela, e é possível retirá-la. **Favourites** apresenta as máquinas com estrela; a página abre nesta opção quando alguma máquina tem estrela; caso contrário, em **All**. A máquina que a preparação utiliza permanece na lista em cada botão. Uma pesquisa ou um botão de origem abre cada grupo que tenha um resultado. O cartão de detalhes mostra as propriedades da máquina selecionada. **New...** no rodapé apresenta os tipos e inicia um novo ficheiro de máquina do tipo escolhido. O rodapé permanece visível enquanto percorre a tabela ou o cartão.

Um clique simples seleciona uma máquina para inspeção e não altera a preparação. A lista **Use for** no topo da página indica a preparação ativa, e o botão no rodapé mostra **Use for <setup>** com esse nome. Clique no botão, ou faça duplo clique numa linha válida e não montada da tabela, para atribuir a máquina selecionada à preparação ativa num único passo de anulação (Ctrl+Z ou Cmd+Z repõe a máquina anterior). A janela pode mostrar uma preparação que não é a ativa. Nesse caso, a página Library mostra `<setup> is not the active setup`, e o botão e o duplo clique continuam a gravar a máquina da preparação ativa. Se a máquina selecionada já estiver montada, o botão fica desativado e `Cannot assign:` indica-o. Uma máquina que falha a validação mostra `Cannot assign - fails validation`; as respetivas recusas são linhas de Issues.

A lista de máquinas, a lista de porta-ferramentas da janela da biblioteca de ferramentas, as listas de materiais das linhas de corte e as listas de ferramentas e porta-ferramentas de origem do assistente de ferramenta têm um campo de texto no topo da lista aberta. A escrita filtra as entradas (sem distinguir maiúsculas de minúsculas, em qualquer parte do nome); as teclas de seta deslocam a seleção, Enter escolhe e Escape fecha a lista e mantém o valor antigo.

Um ficheiro de máquina declara dados como o curso dos eixos, a gama de velocidade de rotação do fuso e o suporte de roscagem rígida. O CamCraft verifica um programa face aos dados declarados pela máquina montada antes de fazer o pós-processamento. Um ficheiro de máquina não é garantia de que seja seguro operar uma máquina real: confirme os valores do ficheiro no manual da sua máquina.

## Preparações em máquinas diferentes

As preparações podem estar em máquinas ou pós-processadores diferentes. Cada um desses grupos é gerado na sua própria máquina, e Post escreve um ficheiro NC por máquina e pós-processador, cada um verificado face à sua própria máquina.

<a id="setup-sheets"></a>

## Folhas de preparação

A página Setups apresenta as ferramentas de cada preparação pela ordem de troca, com os comprimentos de corte e de avanço rápido e o tempo estimado. **Export setup sheets…** escreve uma página de texto por preparação. O pós-processamento não as escreve.

Cada operação gerada também mostra o seu próprio tempo estimado: na respetiva linha no Browser ("est 2:06"), na faixa de estado da sua página Properties e na sua linha por baixo da respetiva ferramenta na lista de ferramentas, com o tempo de corte e o de avanço rápido em separado (o tempo de corte inclui os tempos de espera dos ciclos). Uma operação desatualizada, com falha, bloqueada ou nunca gerada não mostra tempo ("stale" ou "-"), nunca 0. Cada linha de ferramenta da lista de ferramentas é a soma das suas operações mais 20 s por cada carregamento da ferramenta, mostrado numa linha própria "tool change" (troca de ferramenta). Enquanto uma operação está desatualizada, a sua trajetória antiga continua a contar na linha da ferramenta, pelo que a soma das linhas das operações não corresponde ao valor dessa linha até voltar a gerar a operação. Através de MCP, `get_job` fornece para cada operação atual `est_s`, `est_cut_s` e `est_rapid_s` em segundos.

Por baixo da linha de uma operação com **Entry positions (pre-drilled)** ativado, a folha indica ao operador que faça primeiro os furos de entrada. Com uma trajetória do utensílio atual que desce por furos já feitos, apresenta cada entrada: a sua posição, o Z mais baixo do mergulho nesse ponto, o diâmetro da broca e o nome e a ferramenta da operação Drill. Se a trajetória não descer por nenhum furo já feito (por exemplo, se a broca for demasiado estreita), a folha informa disso e de que a entrada da operação se mantém. Se a trajetória do utensílio não estiver atual, a folha informa que as posições de entrada não são conhecidas: gere a operação. As posições são os locais onde uma descida reta em avanço da operação coincide com uma de uma operação Drill anterior na mesma preparação, com uma margem de 0.001 mm. Uma operação sem essa opção ativada não imprime nada.

Para saber que unidade e que ponto zero cada número utiliza, consulte [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
