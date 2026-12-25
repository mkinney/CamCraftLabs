> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Como usar o STEP de um dispositivo de fixação da peça ou de uma morsa de um fornecedor

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Os fornecedores de placas de fixação, placas base e morsas modulares publicam modelos STEP dos seus equipamentos. Esta página mostra como trazer um deles para o CamCraft como dispositivo de fixação da peça, girá-lo para a orientação correta, posicioná-lo na máquina e salvá-lo na biblioteca de dispositivos de fixação da peça. Os rótulos abaixo são os que o aplicativo mostra.

## 1. Abra o modelo: unidades e escala

1. Escolha **File > Model** (Ctrl+O) e selecione o arquivo `.step` (ou `.stp`).
2. Um arquivo STEP que declara polegadas é lido em polegadas e mostrado em milímetros. Confira uma dimensão conhecida com o desenho do fornecedor (por exemplo, o comprimento total de uma placa). Se houver uma diferença de 25.4 vezes, a unidade do arquivo não é a que o desenho indica; peça ao fornecedor um modelo métrico ou corrigido antes de continuar.
3. A página **Post** da preparação tem uma opção **Program units**, **Millimeters** ou **Inches**. Ela altera a forma como os números são mostrados e digitados e a unidade do programa pós-processado. O modelo em si é sempre armazenado em milímetros.
4. Um conjunto STEP que move, gira ou repete uma peça por meio das suas ocorrências é recusado, e a mensagem informa o nome do corpo. O CamCraft ainda não aplica os posicionamentos de conjunto (#6707). Antes da #6707, uma peça assim era importada no lugar errado, ou somente uma cópia era importada. Peça ao fornecedor o modelo como uma única peça ou exporte-o de um programa CAD como uma única peça, sem a estrutura de conjunto.

## 2. Oriente-o para que fique apoiado na mesa da máquina

O modelo deve ficar com a face de montagem voltada para baixo, sobre a mesa da máquina.

1. Selecione o modelo importado na árvore do navegador para abrir a página **Model** dele. Os botões **Turn X+ / X- / Y+ / Y- / Z+ / Z-** giram o modelo um quarto de volta em torno dos eixos globais e são aplicados imediatamente.
2. Para qualquer outro ângulo, digite **Tilt about X (roll)**, **Tilt about Y (pitch)** e **Turn about Z (yaw)** em graus (e **X**, **Y**, **Z** para movê-lo) e, em seguida, pressione **Apply**. Cada alteração é um passo de desfazer. (Os controles de giro e **Align WCS (3-2-1)** em **Setup > Origin** movem o sistema de coordenadas da peça da preparação, não o modelo. Não os use para colocar um dispositivo de fixação da peça em pé.)
3. Olhe o modelo por cima antes de continuar: a peça deve estar na posição em que vai ficar na máquina.

## 3. Marque-o como dispositivo de fixação da peça

1. Na árvore do navegador, abra o menu do modelo e escolha **Use as fixture** (ou **Stop using as fixture** para desfazer).
2. Um dispositivo de fixação da peça é verificado quanto a colisões com as trajetórias da ferramenta. Ele não é usinado: o CamCraft recusa uma operação cuja origem seja um dispositivo de fixação da peça.
3. Para adicionar um dispositivo de fixação da peça diretamente de um arquivo, abra o nó **Fixtures** da preparação e escolha **Import fixture…**.

## 4. Posicione-o na máquina

1. Abra **Setup > Setups**, localize o dispositivo de fixação da peça na seção **Fixtures** e escolha **Locate part…** na linha dele.
2. Selecione de uma a três restrições de montagem: uma face ou um vértice da peça e, depois, a face ou o vértice do dispositivo de fixação da peça em que se apoia. As restrições típicas são um fundo, um mordente fixo e um batente (três pontos, 3-2-1).
3. Se necessário, defina um deslocamento em milímetros ou um giro em graus e, em seguida, escolha **Apply locate**. O CamCraft recusa um posicionamento que coloque a peça dentro do dispositivo de fixação da peça e informa o motivo.
4. O mesmo posicionamento pode ser iniciado pela linha **Locate in fixture** da peça, na página do modelo.

## 5. Salve-o na biblioteca e reutilize-o

1. No nó **Fixtures** da preparação, escolha **Save fixture to library…**. O CamCraft pergunta antes de substituir uma entrada com o mesmo nome.
2. Em outra preparação ou em outro documento, abra o nó **Fixtures**, escolha **Insert from library…** e selecione a entrada.

## 6. Limitações que você deve conhecer

- **Abertura fixa entre os mordentes.** Um modelo de morsa de um fornecedor tem uma única abertura entre os mordentes. Modele-o na abertura que você vai usar ou use as morsas paramétricas integradas (incluídas na PR #802, #788).
- **Grade de furos da placa de fixação.** As placas de fixação integradas posicionam dispositivos de fixação da peça em uma grade de furos em um único passo (incluídas na PR #823, #819). Use **Locate part…** para posicionar um dispositivo de fixação da peça que não esteja na grade de uma placa.
- **Verifique as distâncias de segurança.** A exatidão do modelo não é maior que a do arquivo do fornecedor. Confira a distância de segurança no equipamento real antes do primeiro corte.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
