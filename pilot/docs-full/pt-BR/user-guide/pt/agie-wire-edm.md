> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Pós-processar um trabalho para a Agie Classic Cut 2S

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

O CamCraft grava diretamente o contorno nominal, o manifesto de recursos e o script de peça. O trabalho abre com zero etapas de erosão. Ele solicita aço para matrizes de trabalho a frio (material 0001), fio Berco Cut 0.25 mm e um acabamento desejado de Ra 0.30 µm. Verifique a tecnologia de trabalho efetiva no comando instalado antes de atribuir quaisquer etapas de corte. O comando calcula as compensações e os repasses. A pré-visualização do centro do fio no CamCraft usa uma folga de acabamento representativa de 0.005 mm.

## Pós-processar a partir do ambiente de trabalho de eletroerosão a fio

1. Monte **AGIECUT Classic 2S (template)** como a máquina da preparação. No editor de máquinas, abra **EDM** e adicione uma condição com ID **AGIE_QN2**, função **rough**, diâmetro do fio **0.25 mm** e gap de pré-visualização **0.005 mm**. Aplique essa alteração à máquina montada. Escolha **Agie Wire EDM (AgieVision)** no seletor de pós-processador.
2. Defina uma matéria-prima retangular alinhada aos eixos, com no máximo 350 × 250 mm em planta. Escolha uma espessura da matéria-prima de 15, 20, 40 ou 80 mm. A matéria-prima e a origem da peça, juntas, devem caber nessa extensão. Verifique no Agie Control o ponto zero da peça instalado e o curso de eixo disponível. O CamCraft recusa perfis com um limite de curso em X ou Y declarado, porque sua pré-visualização não consegue verificar a trajetória residente completa em relação a esse limite. Coloque a primeira origem da peça, sem rotação, no topo da matéria-prima. A posição XY dela determina as coordenadas do trabalho.
3. Use uma única peça modelada e crie um **Wire Contour**. Para dois a nove punções na mesma matéria-prima, siga **Agrupar punções capturados** abaixo. Para uma abertura de matriz, siga **Selecionar uma abertura de matriz** abaixo. Para duas aberturas em uma chapa grossa, siga **Agrupar duas aberturas de matriz em uma chapa grossa** abaixo. Para um punção, selecione o modelo completo do punção. Use um punção com lados retos, paredes verticais e extremidades planas nos planos da matéria-prima. Faces em ângulo são suportadas. Deixe pelo menos 0.4 mm de matéria-prima ao redor do polígono nominal. Cantos agudos podem exigir mais matéria-prima: o pós-processador também verifica nesse canto a interseção das duas linhas de face deslocadas e a área varrida pelo fio. O CamCraft verifica cada canto com a compensação de desbaste medida para a espessura da matéria-prima selecionada. A margem da matéria-prima inclui o raio do fio de 0.125 mm. Alguns contornos reentrantes são suportados. Um canto interno apertado é reprovado se a compensação de desbaste para a espessura da matéria-prima selecionada deixar mais de 0.002 mm no vértice nominal. Segmentos curtos e faces muito próximas entre si são reprovados se trajetórias de desbaste adjacentes puderem se encontrar. O punção deve ter uma face externa reta que permita que a entrada fique inteiramente no lado do retalho. Corpos adicionais, subperfis selecionados, furos e degraus são recusados. Selecione um fio de 0.25 mm e a condição **AGIE_QN2**. Ajuste os planos de trabalho ao topo e à base da matéria-prima e especifique como o punção é retido. O ajuste de retenção confirma que há apoio para o punção quando ele é liberado. Mantenha o fio na vertical. Conicidade, quatro eixos, erosão total sem miolo (burnout), repasses explícitos, pontes de fixação e modelos de dispositivo de fixação da peça não são suportados.
4. Posicione no retalho o centro de um furo pré-furado de 2 mm para a passagem do fio. O furo inteiro deve estar dentro da matéria-prima. Permita uma aproximação perpendicular ao interior de uma face reta, com pelo menos 3 mm de entrada e pelo menos 3 mm de face reta de cada lado do ponto de entrada. Gere a operação.
5. Abra **Post**, escolha **One program** e mantenha as configurações gerais do pós-processador nos valores padrão. Em **Wire EDM technology**, defina **Separation cut length (mm)** como **1.0**. Para um contorno fechado, o valor zero deixa a separação não especificada e impede o pós-processamento. Para um seccionamento aberto, consulte **Pós-processar um seccionamento aberto reto**. Esse comprimento se aplica ao segmento de separação que o Agie Control gera. Verifique a posição dele, os repasses e a sequência de liberação na pré-visualização do trabalho no comando. Informe a pasta de destino e um **Job folder name** novo, como `PUNCH40`. Use até oito letras maiúsculas ou dígitos, começando por uma letra. O pós-processador publica o diretório inteiro após a validação. Para manter um trabalho anterior, dê ao novo um nome diferente.

### Selecionar uma abertura de matriz

Use uma chapa grossa de 20 mm de espessura que permanece como peça, com uma abertura passante, faces superior e inferior planas e paredes verticais. Outras espessuras de chapa grossa são recusadas: o comando verificou o ciclo de matriz somente com 20 mm. Na aba **Geometry** do Wire Contour, escolha **Edges** e clique duas vezes em uma aresta da borda superior da abertura para selecionar a borda inteira, ou use Ctrl+clique ou Shift+clique para selecionar as arestas conectadas uma a uma. Defina o lado do fio como **Die** e marque **Freed piece captured** quando a fixação da peça retiver o miolo liberado. O CamCraft compara a borda selecionada com a abertura da chapa grossa em toda a altura. Um bolsão cego, uma aresta externa ou uma borda incompleta são recusados.

Os cantos arredondados de um sólido (um modelo STEP) são escritos como arcos. O CamCraft lê cada arco de volta da malha do modelo, como o Wire Contour faz, e o objeto ISO tem os mesmos blocos `G03` que para um desenho da abertura. Então se aplicam as condições de **Abertura de matriz a partir de uma cadeia DXF de linhas e arcos**. Se os arcos não puderem ser escritos, o CamCraft usa as facetas como paredes retas, e uma reprovação também diz por que os arcos não foram escritos.

Uma abertura de paredes retas deve ser convexa. O comando desloca a compensação de uma matriz para o interior da abertura, portanto cada canto da abertura é um canto interno da chapa grossa. Cada canto é reprovado se a compensação de desbaste da linha de 20 mm (0.245 mm) deixar mais de 0.002 mm no vértice nominal. Um canto em esquadro é reprovado. As facetas de uma malha, como nas extremidades facetadas do exemplo, são aprovadas quando são compridas o bastante para manter seus cantos de desbaste separados. Deixe pelo menos 0.4 mm de chapa grossa e matéria-prima entre cada parede e a borda da matéria-prima.

Posicione o furo completo de 2 mm para a passagem do fio dentro da abertura. O CamCraft faz a entrada na parede reta mais próxima que tenha pelo menos 3 mm de percurso de entrada a partir do furo e pelo menos 3 mm de parede reta de cada lado da entrada perpendicular. O ponto de entrada fica a pelo menos 0.4 mm de cada uma das outras paredes. O objeto ISO lista a abertura nominal no sentido anti-horário a partir da entrada, e o script de preparação informa o lado da matriz (`c_die`).

### Agrupar duas aberturas de matriz em uma chapa grossa

Use uma chapa grossa que permanece como peça, com exatamente duas aberturas passantes, uma única preparação, matéria-prima de 20 mm e a mesma condição de fio **AGIE_QN2** para as duas operações. A chapa grossa deve ser o único modelo, sem nenhum desenho posicionado. Crie um **Wire Contour** para cada abertura. Selecione a borda superior de cada abertura, informe o respectivo furo de passagem do fio dentro dessa abertura e confirme a retenção do miolo dela. Cada abertura deve atender às regras de **Selecionar uma abertura de matriz** acima. Deixe uma faixa livre de chapa grossa ao longo de X ou Y entre as duas áreas de corte. A área de corte de cada trabalho inclui a abertura, o furo de passagem do fio dela, a entrada de 3 mm, o canto de desbaste mais distante e o raio do fio de 0.125 mm. Gere as duas operações e pós-processe para uma nova pasta de trabalho com um nome de até sete caracteres. O CamCraft recusa um punção e uma matriz no mesmo grupo, a mesma abertura selecionada duas vezes, uma chapa grossa com outro número de aberturas e AGIE_BERCO_RA035.

Execute o exemplo original de duas aberturas a partir da raiz do projeto.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

A pasta `DUODI20` contém dois arquivos ISO, um SBR e um SBL. No trabalho esquerdo `CUT1`, o fio é passado em X−35.5 Y0. No trabalho direito `CUT2`, o fio é passado em X24.5 Y0. Os dois trabalhos informam o lado da matriz (`c_die`) e fazem referência a uma única qualidade CCB030. Atribua a linha TECCUT a cada trabalho.

Na verificação offline no comando, cada trabalho mostrou **Matrijs** e `CCB030[4]` após o TECCUT, com compensações de 0.245, 0.155, 0.140 e 0.134 mm para dentro da respectiva abertura. A verificação formal não relatou erros. A simulação gráfica cortou primeiro o passe principal das duas aberturas, depois as duas separações de 1 mm, depois os três repasses de `CUT1` e os três repasses de `CUT2`. Nenhum movimento de corte atravessou a chapa grossa entre as aberturas. Apoie os dois miolos antes que o comando libere cada trecho de separação. Verifique cada compensação para dentro e a liberação dos dois miolos na pré-visualização do comando antes de executar o trabalho.

<a id="qn2-offsets-by-stock-thickness"></a>

### Compensações QN2 por espessura da matéria-prima

O Agie Control calculou estas compensações do centro do fio nas faces externas retas de um punção retangular sintético. Todas as dimensões estão em milímetros. O trabalho AgieVision envia a geometria nominal. A tecnologia residente aplica cada compensação. A revisão do pós-processamento informa as compensações da espessura selecionada. Verifique-as no comando antes de GRAFICHECK e FORMALCHECK.

| Espessura da matéria-prima | Desbaste | Repasse 1 | Repasse 2 | Repasse 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

A verificação de folga arredonda a soma da compensação de desbaste com o raio do fio para cima, até o próximo décimo de milímetro. Para estas quatro espessuras, isso resulta em 0.4 mm em uma face reta. Em um canto pontiagudo, o pós-processador verifica separadamente o encontro em meia-esquadria para essa espessura. Outras espessuras são recusadas. Elas precisam de medições próprias no comando.

### Solicitar Ra 0.35 µm para um punção de 20 mm

Para um único punção poligonal fechado em aço para matrizes de trabalho a frio de 20 mm, você pode solicitar a qualidade **CCB035** em vez de CCB030. Adicione uma condição à máquina montada com ID **AGIE_BERCO_RA035**, função **rough**, diâmetro do fio **0.25 mm** e gap de pré-visualização **0.005 mm**. Selecione **AGIE_BERCO_RA035** no campo de condição do Wire Contour. O arquivo de projeto mantém a seleção. O trabalho solicita **Ra 0.35**, **Te 1.50** e **Tkm 1.00**, com a opção de velocidade (**Snelheid** no comando) ativada e as outras duas opções desativadas. O trabalho não ativa nenhuma tecnologia: após a importação, o trabalho mostra **CCB035[0]**. Todos os outros arquivos do trabalho são iguais aos de CCB030.

No comando offline, o cabeçalho do TECCUT para esta solicitação mostra **TYPE:VS**, e o TECCUT pré-seleciona a tecnologia Ra 0.35 **`estbca25nsn060b035020`**. Identifique a tecnologia por esse nome. O número na primeira coluna do TECCUT é uma distância de correspondência que muda conforme a solicitação; não é um número de linha. Com essa tecnologia atribuída, o trabalho tem **5 passes** (o corte principal e quatro repasses) com estes deslocamentos: **0.234, 0.189, 0.154, 0.139 e 0.129 mm**. O último repasse segue no sentido do corte principal e termina sobre a face do contorno. Se o cabeçalho, a tecnologia pré-selecionada, o número de passes ou os deslocamentos forem diferentes, pare e não corte. Ra é o valor solicitado; somente um corte físico permite medir a superfície.

O CamCraft recusa AGIE_BERCO_RA035 para outras espessuras de matéria-prima, uma abertura de matriz, um seccionamento aberto, um grupo de punções e um círculo ou oblongo DXF. Nenhum arquivo é gravado. Use AGIE_QN2 para esses trabalhos.

Execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` com um diretório de destino `FINE20` novo.

### Solicitar o Cobra Cut D 0.25 mm para um punção de 40 mm

Para um punção poligonal fechado em aço para trabalho a frio de 40 mm, você pode usar o fio Cobra Cut D 0.25 mm. Adicione uma condição de máquina montada com a função **rough**, diâmetro do fio **0.25 mm** e gap de pré-visualização **0.005 mm**, e selecione-a no campo de condição do Wire Contour. Cada condição solicita seu próprio nome de qualidade:

| Condição | Qualidade | Solicitação | Passes | Deslocamentos em mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, três opções desativadas | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, três opções desativadas | 3 | 0.245, 0.165, 0.140 |

Tanto a peça quanto o trabalho definem o fio **Cobra Cut D 0.25**. O trabalho mantém a separação de 1 mm. O CamCraft usa o primeiro deslocamento da qualidade nas suas verificações da distância de segurança do desbaste. Os deslocamentos vêm de dois trabalhos offline sintéticos. São valores de movimento; somente uma peça física permite medir a superfície. Antes de atribuir o TECCUT, verifique se o comando mostra Cobra Cut D 0.25, a qualidade solicitada e o número de passes. Se algum for diferente, pare e não corte.

O CamCraft recusa AGIE_COBRA_RA030 e AGIE_COBRA_RA070 para outras espessuras de matéria-prima, uma abertura de matriz, um seccionamento aberto, um grupo de punções e um círculo ou oblongo DXF. Nenhum arquivo é gravado.

## Experimente o punção sintético

A partir da raiz do projeto, execute o script fornecido com uma compilação local da CLI desktop do CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

O script importa um punção retangular original de 40 × 20 × 20 mm, coloca-o em uma matéria-prima de 80 × 60 × 20 mm e define o ponto de enfiamento em X−30 Y0. Sua chamada de pós-processamento seleciona o corte de separação com `options: {separationLengthMm: 1.0}`. O topo da matéria-prima é Z0 no trabalho. O diretório `PUNCH40` contém o contorno nominal em `PUNCH40.ISO`, sua referência de importação em `PUNCH40.SBR` e a peça, o ponto inicial e a qualidade solicitada em `PUNCH40.SBL`. Destinos existentes são recusados. Edite o nome de saída no script para criar outro trabalho.

Para uma entrada oblíqua, execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` com um destino `POLY20` novo. Este punção pentagonal tem uma face de entrada inclinada em 3:4. Seu furo de enfiamento em X−20.5 Y6 se aproxima de X−12.5 Y0 perpendicularmente ao meio dessa face.

Execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` para obter uma face de entrada 7:10. O trabalho `SLOPE20` mantém o furo feito com broca em X−20.5 Y6. Sua entrada perpendicular fica entre coordenadas ISO de cinco casas decimais. O CamCraft pode mover a entrada em até 0.00001 mm em direção ao retalho, preservando o movimento de entrada, o espaço para a separação e a distância de segurança do passe de desbaste. Os dois trabalhos abrem com zero passos de erosão, assim como o trabalho retangular.

Execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` para obter um entalhe reentrante de 20 mm de largura e 1 mm de profundidade. O trabalho `NOTCH20` entra em X−20 Y0 a partir do furo em X−30 Y0. A ponta nominal do entalhe fica em X0 Y9. O trabalho abre com zero passos de erosão, assim como os outros trabalhos.

Execute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` para obter uma abertura de matriz. O script seleciona a borda superior completa de uma chapa grossa de 60 × 60 × 20 mm em uma matéria-prima de 70 × 70 × 20 mm. A abertura de 38 lados tem paredes retas em X±12.5 e extremidades semicirculares facetadas. O trabalho `DIE20` entra na parede em X−12.5 Y0 a partir do furo em X−5.5 Y0. Ele abre com zero passos de erosão. Seu script de preparação é o do punção, com o lado matriz.

## Agrupar punções capturados

Use uma única preparação com matéria-prima de 20 mm e de dois a nove punções modelados completos. Crie um **Wire Contour** para cada punção. Selecione o modelo do punção, o lado do fio **Punch** e, para todos eles, a mesma ferramenta de fio e a mesma condição **AGIE_QN2**. Dê a cada operação seu próprio furo de enfiamento e confirme a captura separadamente para cada punção. Cada modelo deve ser o punção de uma operação. Outro modelo, um desenho posicionado, uma abertura de matriz, um seccionamento aberto ou uma décima operação são recusados.

Mantenha uma faixa livre ao longo de X ou Y entre as áreas completas de corte de cada par de punções, inclusive de dois punções que não sejam adjacentes no programa. A área de cada punção inclui o sólido, o furo de enfiamento, a entrada de 3 mm, o canto mais afastado do desbaste, calculado com os valores da linha de 20 mm da tabela, e o raio do fio de 0.125 mm. O CamCraft recusa o trabalho quando duas áreas não estão separadas, e a mensagem cita os nomes dos dois trabalhos. Essa verificação pode recusar alguns leiautes aninhados ou diagonais que são seguros.

Escolha um novo nome de trabalho com até sete letras e dígitos. O pós-processador acrescenta um dígito ao nome para cada objeto ISO, por exemplo `PAIR201.ISO` e `PAIR202.ISO`. O único SBR lista todos os objetos ISO, e o único SBL tem um grupo com os trabalhos `CUT1`, `CUT2` e assim por diante, na ordem do programa. Todos os trabalhos usam a origem da matéria-prima e a única qualidade solicitada. Cada trabalho abre com zero passos de erosão. Atribua o TECCUT a cada trabalho. Na pré-visualização do comando, verifique a sequência de perfil e separação e o furo de enfiamento de cada trabalho. O comando pode concluir os passes de perfil de todos os punções antes de iniciar os cortes de separação deles.

Execute o exemplo original a partir da raiz do repositório:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

O punção retangular da esquerda começa em X-30 Y0. O punção de cinco lados da direita começa em X1 Y0. Copie juntos todos os quatro arquivos do diretório `PAIR20`.

O exemplo de três punções grava um trabalho `TRIO20` de cinco arquivos. O exemplo em grade posiciona nove punções retangulares com passo de 32 mm em uma matéria-prima de 120 × 100 × 20 mm e grava onze arquivos no diretório `NINE20`. Cada punção começa 13 mm à esquerda do seu centro.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Pós-processar um seccionamento aberto reto

Use aço para trabalho a frio de 20 mm, Berco Cut 0.25 mm e AGIE_QN2. Modele o sólido que será mantido como um único prisma de altura total. Selecione a aresta de parede reta, paralela a X ou a Y, que alcança faces opostas da matéria-prima retangular. Em **Geometry**, escolha **Left** ou **Right** de modo que a largura do corte fique no lado do retalho no sentido em que a cadeia selecionada é percorrida. Desmarque **Start hole stated**. O pós-processador AgieVision prolonga cada extremidade do corte nominal em 4 mm para fora do material. Ele usa uma aproximação perpendicular separada em cada extremidade.

Prenda as duas peças resultantes de forma independente. Mantenha os grampos afastados de toda a trajetória do fio, dos prolongamentos de 4 mm e das duas aproximações de 3 mm. O passe de desbaste separa totalmente o retalho antes de mais três repasses. Um coletor, sozinho, ainda deixa o retalho se mover. Centralize a matéria-prima nos pontos médios dos cursos X e Y instalados. Em **Passes**, confirme **Both pieces clamped through all passes** e **Stock centered in installed XY travel**. O pós-processador verifica os prolongamentos fora do material, os pontos de aproximação, a origem do trabalho e o envelope do fio em relação ao curso centralizado de 350 × 250 mm. Ele usa o deslocamento de desbaste da linha de 20 mm (0.245 mm) mais o raio do fio de 0.125 mm. Use uma distância de segurança de run-out de 3.6 mm ou menos.

Escolha **Agie Wire EDM (AgieVision)**, defina **Separation cut length (mm)** como zero e escolha um novo diretório de saída. O comando alterna o sentido do deslocamento ao longo da peça em passes sucessivos. Depois do TECCUT, os quatro passes da linha de 20 mm ficam deslocados 0.245, 0.155, 0.140 e 0.134 mm em direção ao retalho. Inspecione a verificação formal e os quatro passes de corte plotados antes de usinar.

Execute um dos exemplos originais a partir da raiz do repositório:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Os exemplos selecionam lados opostos de uma matéria-prima sintética de 80 × 60 × 20 mm. Cada um grava um trabalho AgieVision, chamado `LOWER20` ou `UPPER20`. Cada trabalho abre com zero passos de erosão e sem corte de separação. O trabalho da esquerda tem o lado `c_left` e o da direita tem `c_right`. O ponto de entrada `stp1` e o ponto de saída `stp2` ficam 4 mm além de faces opostas da matéria-prima e 3 mm para o lado do retalho em relação à linha. Atribua a linha correspondente do TECCUT no comando antes da verificação formal.

## Punção a partir de um círculo ou oblongo DXF

Crie uma matéria-prima em bloco com 20 mm de espessura, importe um perfil DXF e posicione-o no topo da matéria-prima. Crie um punção **Wire Contour** vertical capturado. Em **Geometry**, selecione a cadeia fechada do contorno do punção. A cadeia deve ser um `CIRCLE` DXF ou um oblongo formado por duas linhas retas e duas entidades `ARC` semicirculares tangentes de mesmo raio. Os lados retos devem ter pelo menos 6 mm de comprimento. As demais geometrias do desenho devem ficar afastadas do corte.

O gerador e as leis do fio usam um polígono que envolve cada arco verdadeiro com desvio máximo de 0.000025 mm. O objeto ISO do AgieVision tem os arcos nominais: blocos `G03` com os centros exatos dos arcos como valores incrementais de `I` e `J`. O comando aplica o seu próprio offset do fio. O script de preparação é o do punção modelado.

O trabalho do AgieVision tem estes limites:

- O oblongo tem lados retos paralelos a X ou Y. Posicione o furo de enfiamento do fio fora de um lado reto, a pelo menos 3 mm dele, com pelo menos 3 mm desse lado de cada lado da entrada perpendicular.
- O círculo tem um raio de 6 a 15 mm. Posicione o furo de enfiamento do fio em um raio horizontal ou vertical, pelo menos 3 mm além do círculo. O objeto ISO começa nesse ponto do círculo e tem dois semicírculos. O comando aplica a separação de 1 mm ao longo do círculo.
- Os centros, o raio e as extremidades dos arcos devem estar na malha ISO de cinco casas decimais.
- A matéria-prima deve ter pelo menos 0.4 mm além de cada ponto extremo dos arcos, e o furo completo deve ficar dentro da matéria-prima. O restante do desenho deve ficar fora dessa mesma área.

Aberturas de matriz com arcos, outras alturas de matéria-prima e grupos são recusados. Execute os exemplos originais a partir da raiz do repositório, cada um com um destino novo:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

O trabalho `RACE20` tem um oblongo R10, deslocado e girado em 90 graus, com os centros das extremidades arredondadas em X−6 Y1 e X10 Y1. O trabalho `CIRCLE20` tem um círculo R10 com o furo em X−17 Y0. O trabalho `NORTH15` tem um círculo R15 com o furo em X0 Y22.

## Punção a partir de um contorno DXF fechado e convexo de linhas e arcos tangentes

Uma cadeia DXF fechada de entidades `LINE` e `ARC` que não seja um círculo nem um oblongo também pode ser um punção. Selecione a cadeia como para um oblongo. Aplicam-se estas condições:

- Cada junção deve ser tangente, e o contorno deve ser convexo: cada arco gira no sentido anti-horário em torno do punção, no máximo 180 graus. Os arcos podem ter raios diferentes, de 0.5 a 20 mm.
- O contorno tem pelo menos um lado reto e no máximo 128 segmentos.
- Pelo menos um lado reto é paralelo a X ou Y. Posicione o furo de enfiamento do fio fora desse lado, a pelo menos 3 mm dele, com pelo menos 3 mm desse lado de cada lado da entrada perpendicular. Os outros lados podem ser oblíquos.
- Todas as junções e os centros dos arcos devem estar na malha ISO de cinco casas decimais. O pós-processador verifica, em unidades da malha, o quadrado exato do raio nas duas extremidades de cada arco e a direção tangente em cada junção.
- A matéria-prima deve ter pelo menos 0.4 mm além de cada ponto extremo do contorno, e o furo completo deve ficar dentro da matéria-prima. O restante do desenho deve ficar fora dessa mesma área.

O gerador e as leis do fio usam um polígono de até 2,048 (dois mil e quarenta e oito) vértices que envolve cada arco verdadeiro com desvio máximo de 0.000025 mm. O objeto ISO do AgieVision mantém cada ponto final nominal e cada centro de arco. O comando aplica o seu próprio offset do fio a cada arco e a cada reta.

Execute os exemplos originais a partir da raiz do repositório, cada um com um destino novo:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

O trabalho `ROUND20` tem quatro arcos de canto com raios alternados de 6 e 4 mm, e o furo em X0 Y−21. O trabalho `THREEARC` tem três arcos R5 que abrangem cerca de 143.13, 126.87 e 90 graus, um lado reto oblíquo e o furo em X12 Y−12.

## Abertura de matriz a partir de uma cadeia DXF de linhas e arcos

Uma cadeia DXF fechada de entidades `LINE` e `ARC` pode ser uma abertura de matriz em uma chapa grossa de 20 mm. A abertura pode ser reentrante: partes da chapa grossa podem avançar para dentro dela. Defina o lado do fio como **Die**, selecione a cadeia como para um punção, coloque o furo de enfiamento do fio dentro da abertura e ative **Freed piece captured**. Aplicam-se estas condições:

- Cada arco se une aos seus vizinhos tangencialmente. Somente duas paredes retas podem se encontrar em um canto vivo.
- Um canto vivo em que a chapa grossa avança para dentro da abertura é aceito: o comando faz o fio contorná-lo. Um canto vivo interno da chapa grossa é reprovado se o offset de desbaste (0.245 mm) deixar mais de 0.002 mm no vértice. Use ali um arredondamento.
- Um arco que gira no sentido anti-horário na abertura percorrida no sentido anti-horário (um arredondamento interno da chapa grossa) deve ter um raio maior que o offset de desbaste, 0.245 mm. O comando não recusa um arco menor: ele omite esse arco em cada passe cujo offset seja maior e corta um canto vivo. O CamCraft recusa esse arco. Todos os arcos têm raios de 0.5 a 20 mm.
- Paredes que não são vizinhas ficam separadas por mais de dois offsets de desbaste mais o canto de desbaste mais longo, cerca de 1 a 1.2 mm.
- Pelo menos uma parede reta é paralela a X ou Y. Posicione o furo no interior da abertura, a pelo menos 3 mm dessa parede, com pelo menos 3 mm da parede de cada lado da entrada perpendicular. O furo completo de 2 mm fica a mais de 1 mm de todas as paredes, e o trecho reto de entrada permanece a mais de 0.4 mm de todas as outras paredes. O CamCraft entra pela parede desse tipo mais próxima.
- Todas as junções e os centros dos arcos devem estar na malha ISO de cinco casas decimais, com quadrados dos raios iguais nas duas extremidades de cada arco. O comando desloca o centro de um arco cujos raios diferem ligeiramente e não plota nenhuma trajetória quando eles diferem mais.
- Deixe pelo menos 0.4 mm de chapa grossa entre cada parede e cada ponto extremo de arco da abertura e a borda da matéria-prima. Outras geometrias do desenho não podem tocar a abertura nem entrar nela.

O objeto ISO lista a abertura nominal no sentido anti-horário a partir da entrada, com blocos `G01`, `G02` e `G03` e centros incrementais `I`/`J`. O script de preparação é o da preparação da matriz (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

O trabalho `REENT20` tem cantos R2, um dente com duas pontas vivas na parede direita, uma lingueta com uma ponta arredondada R4 na parede superior e o furo em X0 Y−7. Em uma cópia offline do software do comando, o trabalho foi importado com zero passos, recebeu a linha TECCUT para 20 mm e passou no FORMALCHECK. O gráfico mostrou o passe de desbaste dentro da abertura, um arco concêntrico para cada arredondamento, um giro arredondado em cada ponta de dente e a separação de 1 mm antes da entrada.

## Abrir o trabalho no comando Agie

Mantenha juntos todos os arquivos do diretório do trabalho. Um grupo de punções tem um objeto ISO para cada trabalho: importe cada um deles. No gerenciador de arquivos do comando, abra **Imp/exp** e importe o objeto ISO para **ISO Sys**. Em seguida, importe o SBL para **SBL Sys**, mantendo o SBR correspondente ao lado do SBL. Na lista de peças, escolha **New workpiece → Script Files**, selecione o SBL importado e confirme com **OK**.

Selecione a peça recém-criada. Após uma nova importação, uma peça anterior pode conservar os seus passos de usinagem. Confira se a geometria ISO e o furo de enfiamento do fio do novo trabalho correspondem à preparação. Verifique se o novo trabalho mostra **[0]**. Neste ponto, o **FORMALCHECK** deve indicar tecnologia indefinida.

1. Abra **Work Details** no novo trabalho. Verifique o aço **0001**, o fio **Berco Cut 0.25**, a altura da matéria-prima que você selecionou (**15**, **20**, **40** ou **80 mm** para um punção, **20 mm** para uma matriz) e a qualidade efetiva do trabalho. Os valores de **CCB030** solicitados são **Ra 0.30**, **Te 1.50** e **Tkm 1.00**, com três opções desativadas. Para **CCB035**, o Ra solicitado é **0.35** e a opção de velocidade está ativada. Confira as duas opções que o comando exibe. Uma qualidade residente com o mesmo nome pode conter valores diferentes.
2. Se algum valor visível for diferente, use **Quality → Define** neste trabalho para selecionar os valores solicitados. Confirme as configurações efetivas antes de prosseguir.
3. Abra **Technology**, selecione **TECCUT** e escolha **Assign** na linha correspondente. Inspecione os passos gerados. Os offsets de desbaste e de repasse devem coincidir com a linha da espessura de matéria-prima selecionada em [Offsets QN2 por espessura da matéria-prima](#qn2-offsets-by-stock-thickness), nessa ordem. A revisão do pós-processador indica os mesmos quatro offsets. Para **CCB035**, verifique em vez disso o nome da tecnologia e os cinco offsets em **Solicitar Ra 0.35 µm para um punção de 20 mm**. Uma chapa grossa de matriz e um corte de separação aberto sempre têm 20 mm de espessura, portanto usam a linha de 20 mm. Para matéria-prima de 20 mm, os offsets são **0.245, 0.155, 0.140 e 0.134 mm**.
4. Execute o **FORMALCHECK**. Inspecione os erros e os avisos. Salve a peça e execute o **GRAFICHECK**. Verifique o ponto zero XY e o curso instalados, a aproximação a partir do furo e a correção: por fora de um punção, por dentro de uma abertura de matriz. Verifique o trecho de separação de 1 mm, a sequência de repasses e o apoio para a soltura do punção ou do miolo. O CamCraft não comanda uma pausa manual antes do corte do trecho que solta a peça.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=pt&commit=485ba2026fa8702e87091060be95f53cab10e857) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=pt&commit=485ba2026fa8702e87091060be95f53cab10e857).
