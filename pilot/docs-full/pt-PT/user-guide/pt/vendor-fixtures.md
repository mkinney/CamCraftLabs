> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Como utilizar o STEP de um dispositivo de fixação da peça ou de um torno para máquinas de um fornecedor

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Os fornecedores de placas de fixação, placas base e tornos modulares para máquinas publicam modelos STEP dos seus equipamentos. Esta página mostra como trazer um deles para o CamCraft como dispositivo de fixação da peça, rodá-lo para a orientação correta, posicioná-lo na máquina e guardá-lo na biblioteca de dispositivos de fixação da peça. As etiquetas abaixo são as que a aplicação mostra.

## 1. Abra o modelo: unidades e escala

1. Escolha **File > Model** (Ctrl+O) e selecione o ficheiro `.step` (ou `.stp`).
2. Um ficheiro STEP que declara polegadas é lido em polegadas e mostrado em milímetros. Compare uma cota conhecida com o desenho do fornecedor (por exemplo, o comprimento total de uma placa). Se houver uma diferença de 25.4 vezes, a unidade do ficheiro não é a que o desenho indica; peça ao fornecedor um modelo métrico ou corrigido antes de continuar.
3. A página **Post** da preparação tem uma opção **Program units**, **Millimeters** ou **Inches**. Altera a forma como os números são mostrados e introduzidos, e a unidade do programa pós-processado. O modelo em si é sempre armazenado em milímetros.
4. Um conjunto STEP que desloca, roda ou repete uma peça através das respetivas ocorrências é recusado, e a mensagem indica o nome do corpo. O CamCraft ainda não aplica os posicionamentos de conjunto (#6707). Antes de #6707, uma peça assim era importada no sítio errado, ou era importada apenas uma cópia. Peça ao fornecedor o modelo como uma única peça ou exporte-o de um programa CAD como uma única peça, sem a estrutura de conjunto.

## 2. Oriente-o para que assente na mesa da máquina

O modelo deve assentar com a face de montagem voltada para baixo, na mesa da máquina.

1. Selecione o modelo importado na árvore do navegador para abrir a respetiva página **Model**. Os botões **Turn X+ / X- / Y+ / Y- / Z+ / Z-** rodam o modelo um quarto de volta em torno dos eixos globais e são aplicados de imediato.
2. Para qualquer outro ângulo, introduza **Tilt about X (roll)**, **Tilt about Y (pitch)** e **Turn about Z (yaw)** em graus (e **X**, **Y**, **Z** para o deslocar) e, em seguida, prima **Apply**. Cada alteração é um passo de anulação. (Os controlos de rotação e **Align WCS (3-2-1)** em **Setup > Origin** deslocam o sistema de coordenadas da peça da preparação, não o modelo. Não os utilize para pôr em pé um dispositivo de fixação da peça.)
3. Observe o modelo de cima antes de continuar: a peça deve estar na posição em que vai ficar na máquina.

## 3. Marque-o como dispositivo de fixação da peça

1. Na árvore do navegador, abra o menu do modelo e escolha **Use as fixture** (ou **Stop using as fixture** para anular).
2. Um dispositivo de fixação da peça é verificado quanto a colisões com as trajetórias do utensílio. Não é maquinado: o CamCraft recusa uma operação cuja origem seja um dispositivo de fixação da peça.
3. Para adicionar um dispositivo de fixação da peça diretamente a partir de um ficheiro, abra o nó **Fixtures** da preparação e escolha **Import fixture…**.

## 4. Posicione-o na máquina

1. Abra **Setup > Setups**, localize o dispositivo de fixação da peça na secção **Fixtures** e escolha **Locate part…** na respetiva linha.
2. Selecione uma a três restrições de montagem: uma face ou um vértice da peça e, depois, a face ou o vértice do dispositivo de fixação da peça em que assenta. As restrições típicas são um fundo, um mordente fixo e um batente (três pontos, 3-2-1).
3. Se necessário, defina um desvio em milímetros ou uma rotação em graus e, em seguida, escolha **Apply locate**. O CamCraft recusa um posicionamento que coloque a peça dentro do dispositivo de fixação da peça e indica o motivo.
4. O mesmo posicionamento pode ser iniciado a partir da linha **Locate in fixture** da peça, na página do modelo.

## 5. Guarde-o na biblioteca e reutilize-o

1. No nó **Fixtures** da preparação, escolha **Save fixture to library…**. O CamCraft pede confirmação antes de substituir uma entrada com o mesmo nome.
2. Noutra preparação ou noutro documento, abra o nó **Fixtures**, escolha **Insert from library…** e selecione a entrada.

## 6. Limitações a conhecer

- **Abertura fixa entre os mordentes.** Um modelo de torno para máquinas de um fornecedor tem uma única abertura entre os mordentes. Modele-o com a abertura que vai utilizar ou utilize os tornos para máquinas paramétricos integrados (incluídos na PR #802, #788).
- **Grelha de furos da placa de fixação.** As placas de fixação integradas posicionam dispositivos de fixação da peça numa grelha de furos num único passo (incluídas na PR #823, #819). Utilize **Locate part…** para posicionar um dispositivo de fixação da peça que não esteja na grelha de uma placa de fixação.
- **Verifique as distâncias de segurança.** A exatidão do modelo não é superior à do ficheiro do fornecedor. Verifique a distância de segurança no equipamento real antes do primeiro corte.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
