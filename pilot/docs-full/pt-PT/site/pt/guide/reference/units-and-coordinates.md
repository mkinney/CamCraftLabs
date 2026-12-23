+++
title = "Unidades e coordenadas"
description = "Em que unidade está cada número e a partir de que referencial é medida cada coordenada."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

A maioria dos erros de unidades e coordenadas resulta de supor que dois números partilham uma unidade ou um ponto zero quando não os partilham. Esta página indica, para cada tipo de número no CamCraft, em que é medido e a partir de onde.

## Unidade do documento e unidade do programa

Dentro do CamCraft, todos os comprimentos estão sempre em milímetros. A **unidade do documento** (milímetros ou polegadas, escolhida com a definição **Units** na página Setup > Stock) é apenas uma lente: altera a forma como os comprimentos e os avanços são apresentados e introduzidos e a forma como as mensagens os citam. Um valor introduzido em polegadas é convertido em milímetros no momento em que é inserido, e a geometria e os parâmetros armazenados não mudam quando volta a trocar a lente.

A **unidade do programa** é aquela que o pós-processador escreve, e é a unidade do documento: cada pós-processador recebe essa escolha, nunca a do ficheiro da máquina.

- A maioria dos pós-processadores escreve programas em milímetros ou em polegadas. Defina o documento em polegadas e gere o programa em polegadas.
- Os pós-processadores Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM (máquina de eletroerosão a fio) e Sodick LN2W escrevem apenas em milímetros e recusam um documento em polegadas, indicando-o pelo nome na mensagem.
- A escolha das unidades finais na página **Post** ("Program's unit" (unidade do programa), "Inch (G20)", "mm (G21)") apenas define que palavra de unidade um pós-processador compatível escreve antes do fim do programa, para que o comando não fique na outra unidade. A predefinição mantém em vigor a unidade do próprio programa.

Verifique a palavra de unidade e algumas coordenadas do seu primeiro programa antes de o executar.

<a id="imported-models"></a>

## Modelos importados

- **STEP** declara a sua unidade de comprimento no ficheiro. O CamCraft lê-a antes de construir qualquer geometria: milímetros, metros e outros prefixos do SI, bem como unidades baseadas em conversão, como a polegada, são convertidos para milímetros na importação. O resumo da importação na linha de estado indica a unidade, por exemplo `length unit: in (stated by the file)`. Um ficheiro cujos contextos divergem, ou cuja unidade o CamCraft não consegue converter, é recusado com uma mensagem que o indica pelo nome, em vez de a unidade ser adivinhada.
- **Um ficheiro STEP que não declara nenhuma unidade de comprimento** nunca é lido com uma unidade adivinhada. A aplicação para computador pergunta em que unidade o modelo foi desenhado: **Millimeters (mm)** ou **Inches (in)**. Em seguida, importa o ficheiro nessa unidade, e o resumo mostra `stated at import`. **Cancel** não importa nada. A pergunta volta a aparecer na próxima importação desse ficheiro. Um script ou um cliente MCP declara a unidade com `units` (`"mm"` ou `"in"`); sem isso, a importação é recusada. Um porta-ferramenta ou um dispositivo de fixação da peça proveniente de um ficheiro assim é recusado: reexporte o ficheiro com a respetiva unidade.
- **STL** e **OBJ** não contêm unidade. Os leitores não aplicam qualquer escala, pelo que os números são tomados tal como estão, ou seja, como milímetros. Por isso, um modelo exportado em polegadas chega 25.4 vezes mais pequeno do que deveria.
- **Os perfis DXF e SVG** são desenhos 2D situados sobre a face superior da matéria-prima de uma preparação (`import_dxf` e `import_svg` via MCP, `cam.importDxf` e `cam.importSvg` em scripts). Um DXF indica a sua unidade em `$INSUNITS`. Um SVG indica o seu tamanho nos `width` e `height` do elemento `<svg>`: mm, cm, in, pt, pc ou px (96 px por polegada), com o `viewBox` para as unidades do desenho. Um desenho que não indique nenhum dos dois é recusado com uma mensagem que indica o seu nome até que forneça a unidade de uma unidade de desenho (mm ou in); esta nunca é adivinhada. O eixo Y do SVG aponta para baixo, pelo que o CamCraft o inverte: o desenho tem o mesmo aspeto que no Inkscape ou no Illustrator. Os arcos circulares continuam a ser arcos; as curvas de Bézier e outras elipses passam a ser linhas curtas dentro de 0.005 mm. A importação aplica as transformações de grupo e usa os rótulos ou IDs dos grupos de nível superior como camadas do esboço. O sufixo de unidade de um tamanho como `10MM` é lido sem distinguir maiúsculas de minúsculas. Para um SVG sem tamanho físico, passe `units: "mm"` ou `units: "in"` nas opções de importação. Para um SVG com tamanho definido, omita `units`. A importação ignora textos, imagens, caminhos de recorte, máscaras e marcadores e conta-os na resposta. Converta os textos em caminhos no editor antes de exportar. O preenchimento e o traço não são lidos: uma forma com traço é importada como a sua linha central, não como o contorno do traço. Para fazer o corte do contorno, converta o traço num caminho no editor. Uma folha de estilos só pode conter regras de pintura e de texto. Um ficheiro com uma regra que oculte, mova ou redimensione uma forma, com um elemento de animação ou com uma referência a uma entidade DOCTYPE é recusado com uma mensagem que indica o seu nome: a importação nunca faz o corte de uma forma que o editor mostre com um tamanho diferente ou que não mostre.
- **Verifique o tamanho após cada importação.** A página Stock indica o tamanho e as extensões dos modelos. Compare uma cota que conheça, por exemplo uma chapa grossa de 2 in que deve indicar 50.8 mm (ou 2.0000 in com o documento em polegadas). Um resultado errado por um fator de 25.4 significa que a unidade do ficheiro não era a que se supôs.
- **O limite de facetas STEP** é o número máximo de triângulos que uma importação STEP pode produzir durante a tesselação (campo na página do modelo; o argumento `facetBudget` de `cam.import` em scripts). É um limite de qualidade, não uma unidade, mas um limite demasiado baixo resulta num modelo grosseiro. Um valor fora do intervalo permitido é recusado com uma mensagem que indica o seu nome, e o limite só é registado com o modelo quando difere da predefinição.

## Ferramentas, bibliotecas de ferramentas, máquinas e porta-ferramentas

- Um ficheiro de **biblioteca de ferramentas** (`format: camcraft-tools`) tem um `units` opcional no nível superior. Os leitores aceitam apenas `mm` (ou nenhum `units`) e recusam qualquer outra coisa ("lengths are mm" (os comprimentos são em mm)). Todos os números no ficheiro são em milímetros, seja qual for a unidade do documento.
- Um **ficheiro de máquina** (`.mch`) indica a sua própria unidade de comprimento em `kinematics.default.units.length`: `mm`, ou `inch` / `inches`. Quando indica polegadas, o leitor multiplica por 25.4, no carregamento, todas as distâncias e distâncias por minuto; assim, os cursos, a retirada segura e números semelhantes são indicados na unidade do ficheiro e usados em milímetros. A ficha de propriedades da máquina mostra os números tal como o ficheiro os indica. `units.angle` é em graus. Uma unidade de comprimento diferente de mm ou polegada faz com que o ficheiro seja recusado.
- **Os porta-ferramentas e os dispositivos de fixação da peça** são malhas, pelo que seguem a regra dos modelos: os números na malha são em milímetros, a menos que um ficheiro STEP declare outra coisa. Um ficheiro STEP que não declare nenhuma unidade é recusado neste caso. Os comprimentos passados aos comandos das ferramentas de software e de MCP são em milímetros, não na unidade do documento.

## Referenciais e coordenadas

1. **Referencial do modelo.** As coordenadas da geometria importada (em milímetros, depois de aplicada a unidade do STEP).
2. **Referencial da preparação.** Cada preparação pode posicionar a peça de forma diferente: o seu alinhamento da peça é a transformação rígida do referencial do modelo para a preparação, que define qual a face que fica sobre a mesa da máquina ou qual a aresta que corre ao longo de X. A matéria-prima, o sistema de coordenadas da peça (WCS) e os dispositivos de fixação da peça dessa preparação são posicionados nesse referencial.
3. **WCS (sistema de coordenadas da peça).** Cada preparação tem exatamente um: uma origem e eixos. As seleções que o definem (funções de origem, X, Y e Z a partir de elementos da janela de visualização, ou a grelha de pontos de ancoragem) colocam em fila o mesmo comando, que pode ser anulado. As alturas "from the work offset" (a partir da deslocação do zero peça) leem este mesmo WCS.
4. **Palavra de deslocação do zero peça.** De `G54` a `G59` é apenas o rótulo que o pós-processador escreve para o sistema de coordenadas da peça (WCS) da preparação. Alterá-lo não move nada; não seleciona nenhuma origem memorizada. Uma preparação sem rótulo escreve `G54`. Um programa num único ficheiro no qual duas preparações usem a mesma palavra no pós-processamento com posicionamentos diferentes é recusado, porque o comando tem um único registo por palavra.
5. **Referencial da máquina.** As coordenadas do próprio comando. O programa está expresso no sistema de coordenadas da peça (WCS): o pós-processador subtrai a origem do WCS às coordenadas globais, e o comando volta a somar o valor `G54` que tem memorizado durante a execução. O ponto zero da máquina é o que definir no comando ao fazer o zero por toque.

O pós-processador transfere a translação e uma deslocação do zero peça rodada em torno de Z nos pós-processadores e operações que o suportam (incorporada em XY ou através da rotação do próprio comando). Uma deslocação do zero peça inclinada é recusada com uma mensagem que indica o seu nome. Uma rotação em torno de Z também é recusada onde não foi verificada, por exemplo em apalpação, eletroerosão, torneamento e trabalhos com eixo rotativo, com eixos múltiplos e 3+2 inclinados; nesses casos, use o alinhamento da peça da preparação.

**Porque é que o ponto zero em Z é importante.** Todos os valores de Z gerados pelo pós-processador são relativos à origem do sistema de coordenadas da peça (WCS). Se a origem estiver no topo da matéria-prima, uma profundidade de 5 mm sai como `Z-5`; se estiver na mesa da máquina, o mesmo corte sai como um Z positivo. Faça o zero por toque no comando no local onde colocou a origem do WCS, ou o programa ficará deslocado pela diferença.

## Matéria-prima

A matéria-prima é uma caixa, um cilindro ou um sólido criado a partir de um modelo, posicionado no referencial da preparação, tal como o sistema de coordenadas da peça (WCS). A origem do WCS é o ponto zero a partir do qual o programa é escrito, e a matéria-prima é apenas o material; um não define o outro. Para uma caixa ou um cilindro alinhado em esquadria com a preparação, rodar a peça mantém o sobre-metal da matéria-prima em cada lado, pelo que o topo continua a ser o topo. Uma segunda preparação pode, em vez disso, usar o material que a preparação anterior deixa.

## Eixos rotativos e tornos

- Os ângulos são em graus em todo o lado: ficheiros de máquina, cursos rotativos e palavras do programa.
- O vetor `axis` de um eixo rotativo dá a sua direção, e o sinal do vetor é o seu sentido: `[1, 0, 0]` significa que um A positivo roda a ferramenta em torno de +X, em relação à peça, segundo a regra da mão direita. Uma máquina que rode no sentido contrário declara `[-1, 0, 0]`, e o pós-processador Tormach inverte o sinal das respetivas palavras A para essa máquina.
- Os pós-processadores para torno (Fanuc Lathe, Tormach lathe) usam X em **diâmetro**: a palavra X é o dobro do raio a partir do eixo da árvore, no plano G18 (ZX).

## Erros comuns

- Um esquema ou script que indicasse a um agente a unidade errada para um desvio de porta-ferramentas teria posicionado o porta-ferramentas com um erro de 25.4 vezes: os números das ferramentas de software e do MCP são em milímetros, seja o que for que o documento mostre.
- Um STL ou OBJ em polegadas importado sem verificação do tamanho (25.4 vezes mais pequeno do que devia).
- Medir o ponto zero em Z a partir do local errado, ou rotular uma preparação como `G55` quando o `G55` do comando nunca foi zerado por toque.
- Ler os números de um ficheiro de máquina como milímetros quando o ficheiro diz `inch`.
- Ler uma palavra X de torno como um raio.
- Ler na unidade errada um número numa mensagem de recusa: verifique a unidade que a mensagem indica.

Consulte também [Preparações](@/guide/set-up/setups.md) e [Pós-processamento](@/guide/check-and-post/posting.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
