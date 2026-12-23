> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testes no Milling Machine Simulator 2

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

O jogo Milling Machine Simulator 2 tem uma "Five-axis CNC mill" (fresadora CNC de cinco eixos): uma máquina de fresagem horizontal com a configuração de uma Grob G550. O CamCraft tem um arquivo de máquina para ela e pós-processa os programas dela com o pós-processador Fanuc. Este guia explica como pós-processar um programa, como executá-lo no jogo pela primeira vez e o que verificar. O trabalho é a issue #7522. Conte-nos ali o que você observar.

O CamCraft ainda não foi testado com o jogo. Considere cada programa como não testado até que você tenha executado o kit de corte em vazio abaixo.

## A máquina

- **Arquivo de máquina:** `Horizontal 5-axis A/B (G550-style, MMS2)` na biblioteca de máquinas (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Eixos:** o fuso é horizontal, ao longo de Z. X é horizontal, Y aponta para cima. A mesa da máquina fica sobre um braço basculante (A, em torno de X, de -45 a +225 deg). A mesa rotativa (B) é montada sobre o braço e gira sem limite.
- **Em A0 B0, a mesa da máquina fica voltada para cima.** B então gira em torno da linha vertical (Y). Em A90, a face da mesa da máquina fica voltada para o fuso.
- **Cursos:** X 510, Y 825, Z 1350 mm (os números que o jogo mostra).
- **Comando:** código G no estilo Fanuc com controle do ponto central da ferramenta em 5 eixos (`G43.4`). O programa indica a ponta da ferramenta no deslocamento de ponto zero, e o comando gira A e B e move X, Y e Z para que a ponta permaneça na trajetória. O jogo define o deslocamento de ponto zero em A0 B0.

Os valores que não são conhecidos estão marcados como EXAMPLE no arquivo de máquina ou não são informados (consulte "Open questions" (questões em aberto)).

## Prepare o trabalho no CamCraft

1. **Máquina:** selecione `Horizontal 5-axis A/B (G550-style, MMS2)` para a fixação da peça. O pós-processador dela é `Fanuc`.
2. **Opção do pós:** nas opções do pós Fanuc (grupo "Behavior"), defina **Tool offset words** como **Mounted tool**. O jogo usa o comprimento e o raio da ferramenta que está no fuso, portanto o pós escreve `G43`, `G43.4` e `G41`/`G42` sem a palavra `H` e sem a palavra `D`. Com essa opção, o pós recusa a correção de desgaste: o jogo aplica o raio total da ferramenta. Na linha de comando: `--option toolOffsetWords=mounted`.
3. **Deslocamento de ponto zero (WCS):** o X, o Y e o Z do programa devem ser os do jogo em A0 B0. Gire o sistema de coordenadas da peça (WCS) da fixação da peça de modo que:
   - o X do sistema de coordenadas da peça siga o X da máquina (da esquerda para a direita quando você está de frente para a mesa da máquina);
   - o Y do sistema de coordenadas da peça aponte para cima, saindo da face da mesa da máquina (para uma peça modelada com Z para cima, o Y do sistema de coordenadas da peça é o +Z do modelo);
   - o Z do sistema de coordenadas da peça aponte da peça em direção ao fuso (horizontal).

   Verifique a tríade do sistema de coordenadas da peça na viewport antes de pós-processar. A face superior de uma peça é então alcançada em A90. Uma operação de 3 eixos em A0 B0 faz o corte na face da peça que está voltada para o fuso.
4. **Origem:** coloque a origem do sistema de coordenadas da peça no eixo B (o centro da mesa rotativa) onde for possível, por exemplo no centro da face superior da matéria-prima. A verificação de indexação do próprio CamCraft pressupõe que as linhas A e B passem pela origem. A saída `G43.4` não depende disso: o jogo mantém a ponta em relação ao deslocamento de ponto zero que você definir.

## Pós-processamento

Pós-processe como de costume e salve o programa como um arquivo `.nc`. O programa:

- começa com `%` e um número `O` e escreve `G21` (mm);
- ativa `G43.4` antes do primeiro movimento inclinado e escreve A e B nos blocos `G00`/`G01`; o avanço é em mm/min (`G94`);
- escreve os ângulos A e B da máquina (A positivo gira a face da mesa da máquina em direção ao fuso, consulte "Open questions" (questões em aberto));
- permite que B passe de 360 deg: B segue o caminho mais curto a partir do último ângulo, portanto um passe que cruza B 180 continua até 190, sem voltar para -170;
- entre as operações, levanta Z com `G91 G28 Z0` e gira A e B de volta a zero. Quando B está em 270 ou 360 nesse momento, ele gira de volta essa mesma quantidade com o Z levantado.

O CamCraft se recusa a pós-processar os casos a seguir e informa o nome de cada um:

- um A fora de -45..225 deg;
- um corte que giraria A ou B muito mais do que a variação do seu eixo da ferramenta. Isso acontece perto de A90, onde B não tem significado: se uma trajetória passa sobre a linha de centro da mesa da máquina com a ferramenta ao longo dela, B precisa dar meia volta ali. Divida a trajetória ou incline a ferramenta para afastá-la da vertical;
- um ciclo fixo inclinado (`G81`-`G89` sob `G43.4`).

## Carregue o programa no jogo

Copie o arquivo `.nc` para a pasta da qual o jogo lê seus programas e abra-o na fresadora de cinco eixos. O jogo mostra os blocos na tela dele.

## O primeiro teste seguro: o kit de corte em vazio

Use primeiro os programas em `docs/tester-kits/horizontal-ab-5axis-mms2/`. Eles mantêm a ponta a pelo menos 10 mm de um cubo de 100 mm e nunca fazem corte. Leia o README dessa pasta para saber o que cada programa faz.

1. Coloque um cubo de 100 mm sobre a mesa da máquina, centralizado no eixo B. Use uma ferramenta com no máximo 10 mm de diâmetro e 80 mm de comprimento.
2. Em A0 B0, defina G54 no centro da face superior do cubo. **Na primeira execução, defina o Y de G54 100 mm acima da face.** Assim, tudo é executado 100 mm acima do cubo.
3. Execute `indexed_faces.nc` em **bloco a bloco** com um **override baixo de avanço e de avanço rápido**, se o jogo tiver esses recursos. Observe cada bloco antes de iniciar o próximo.
4. Quando a primeira execução estiver correta, recoloque o Y de G54 na face e execute o programa novamente. Depois, execute `tcp_cone.nc` da mesma forma.

## O que verificar

- **O programa carrega.** Avise-nos se o jogo recusar `%`, a linha `O0001`, `G43 Z200.` sem `H` ou qualquer outro bloco. Informe a linha.
- **Sentido +A.** No primeiro bloco `A90.`, a face da mesa da máquina deve girar em direção ao fuso. Se ela girar para o lado oposto, pare: o sinal de A no arquivo de máquina está errado para o jogo.
- **Sentido +B.** Em `indexed_faces.nc`, o bloco `B90.` leva até o fuso a face do cubo que estava em +X (em A0 B0). Se vier a face -X, o sinal de B está errado.
- **Controle do ponto central da ferramenta.** Em `tcp_cone.nc`, a ponta deve permanecer em um único ponto enquanto A e B giram. Em `indexed_faces.nc`, os quatro quadrados acima da face superior (B0, B90, B180, B-90) devem ficar no mesmo lugar do cubo.
- **O B continua.** B sobe até 270 nas laterais e até 360 no cone. Ele não deve voltar em 180.
- **Nenhuma colisão.** O CamCraft verificou o corpo da ferramenta somente contra o cubo. Ele não conhece a forma do braço oscilante, da mesa da máquina nem do alojamento do fuso. Observe-os quando A se inclinar em direção a -45 e em direção a 90.

## O que o CamCraft não verifica aqui

- O `camcraft-sim` não consegue ler programas com palavras A e B, portanto a simulação de matéria-prima não é executada neles. Os testes do kit de testador verificam o corpo da ferramenta contra o cubo com um modelo próprio.
- A verificação de máquina do CamCraft avalia o curso de A, o ramo de articulação de cada movimento e X, Y e Z conforme o programa os indica (a ponta no deslocamento de ponto zero). Ela não avalia as posições dos carros sob `G43.4`: o jogo converte a ponta em posições dos carros, e o CamCraft não sabe onde ficam os centros dos eixos rotativos. Um programa aprovado ainda pode atingir um limite de um carro no jogo.

## Perguntas em aberto

Responda a elas em #7522. Cada resposta altera o arquivo de máquina, e algumas alteram o programa.

1. Onde fica a linha do eixo A em relação ao ponto zero da máquina e onde fica o centro da mesa rotativa B? A que altura acima do centro de B fica o topo da mesa?
2. Em que sentido a mesa da máquina gira para +A e para +B?
3. Quais são as velocidades de avanço rápido e o avanço máximo de X, Y, Z (mm/min) e de A e B (deg/min)?
4. Onde acontece a troca de ferramenta? Onde fica o Z0 da máquina: ele é a posição de retirada, afastada da mesa da máquina?
5. O jogo recusa ou ignora uma palavra `H` em `G43`/`G43.4` e uma palavra `D` em `G41`/`G42`?
6. A indicação de B reinicia em 360 deg ou mantém um valor de várias voltas (por exemplo, 720)?
7. Qual é a velocidade de rotação máxima do fuso e quantas posições de ferramenta existem?
8. O jogo aceita `%` e a linha do número `O` no início do programa?

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
