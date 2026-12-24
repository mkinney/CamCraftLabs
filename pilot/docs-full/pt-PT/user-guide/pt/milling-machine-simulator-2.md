> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testes no Milling Machine Simulator 2

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

O jogo Milling Machine Simulator 2 tem uma "Five-axis CNC mill" (fresadora CNC de cinco eixos): uma máquina de fresagem horizontal com a configuração de uma Grob G550. O CamCraft tem um ficheiro de máquina para ela e pós-processa os respetivos programas com o pós-processador Fanuc. Este guia explica como pós-processar um programa, como executá-lo no jogo pela primeira vez e o que verificar. O trabalho é a issue #7522. Conte-nos aí o que observar.

O CamCraft ainda não foi testado com o jogo. Considere cada programa como não testado até ter executado o kit de corte em vazio abaixo.

## A máquina

- **Ficheiro de máquina:** `Horizontal 5-axis A/B (G550-style, MMS2)` na biblioteca de máquinas (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Eixos:** o fuso é horizontal, ao longo de Z. X é horizontal, Y aponta para cima. A mesa da máquina assenta num braço basculante (A, em torno de X, de -45 a +225 deg). A mesa rotativa (B) está montada sobre o braço e roda sem limite.
- **Em A0 B0, a mesa da máquina está virada para cima.** B roda então em torno da linha vertical (Y). Em A90, a face da mesa da máquina fica virada para o fuso.
- **Cursos:** X 510, Y 825, Z 1350 mm (os números que o jogo mostra).
- **Comando:** código G ao estilo Fanuc com controlo do ponto central da ferramenta em 5 eixos (`G43.4`). O programa indica a ponta da ferramenta na deslocação do zero peça, e o comando roda A e B e move X, Y e Z para que a ponta se mantenha na trajetória. O jogo define a deslocação do zero peça em A0 B0.

Os valores que não são conhecidos estão marcados como EXAMPLE no ficheiro de máquina ou não são indicados (consulte "Open questions" (questões em aberto)).

## Preparar o trabalho no CamCraft

1. **Máquina:** selecione `Horizontal 5-axis A/B (G550-style, MMS2)` para a preparação. O respetivo pós-processador é `Fanuc`.
2. **Opção do pós-processador:** nas opções do pós-processador Fanuc (grupo "Behavior"), defina **Tool offset words** como **Mounted tool**. O jogo utiliza o comprimento e o raio da ferramenta que está no fuso, pelo que o pós-processador escreve então `G43`, `G43.4` e `G41`/`G42` sem a palavra `H` e sem a palavra `D`. Com esta opção, o pós-processador recusa a correção de desgaste: o jogo aplica o raio total da ferramenta. Na linha de comandos: `--option toolOffsetWords=mounted`.
3. **Deslocação do zero peça (WCS):** o X, o Y e o Z do programa têm de ser os do jogo em A0 B0. Rode o sistema de coordenadas da peça (WCS) da preparação de modo que:
   - o X do sistema de coordenadas da peça siga o X da máquina (da esquerda para a direita quando está de frente para a mesa da máquina);
   - o Y do sistema de coordenadas da peça aponte para cima, para fora da face da mesa da máquina (para uma peça modelada com Z para cima, o Y do sistema de coordenadas da peça é o +Z do modelo);
   - o Z do sistema de coordenadas da peça aponte da peça para o fuso (horizontal).

   Verifique a tríade do sistema de coordenadas da peça na janela de visualização antes de pós-processar. A face superior de uma peça é então alcançada em A90. Uma operação de 3 eixos em A0 B0 faz o corte na face da peça que está virada para o fuso.
4. **Origem:** coloque a origem do sistema de coordenadas da peça no eixo B (o centro da mesa rotativa) sempre que possível, por exemplo no centro da face superior da matéria-prima. A verificação de indexação do próprio CamCraft pressupõe que as linhas A e B passam pela origem. A saída `G43.4` não depende disso: o jogo mantém a ponta em relação à deslocação do zero peça que definir.

## Pós-processamento

Pós-processe como habitualmente e guarde o programa como um ficheiro `.nc`. O programa:

- começa com `%` e um número `O` e escreve `G21` (mm);
- ativa `G43.4` antes do primeiro movimento inclinado e escreve A e B nos blocos `G00`/`G01`; o avanço é em mm/min (`G94`);
- escreve os ângulos A e B da máquina (A positivo roda a face da mesa da máquina em direção ao fuso, consulte "Open questions" (questões em aberto));
- permite que B ultrapasse os 360 deg: B segue o caminho mais curto a partir do último ângulo, pelo que um passe que atravessa B 180 continua até 190, sem voltar a -170;
- entre operações, levanta Z com `G91 G28 Z0` e roda A e B de volta a zero. Quando B está em 270 ou 360 nesse momento, roda essa mesma quantidade para trás com o Z levantado.

O CamCraft recusa-se a pós-processar os casos seguintes e indica o nome de cada um:

- um A fora de -45..225 deg;
- um corte que rodaria A ou B muito mais do que varia o seu eixo da ferramenta. Isto acontece perto de A90, onde B não tem significado: se uma trajetória passar sobre a linha de centro da mesa da máquina com a ferramenta ao longo dela, B tem de dar meia volta nesse ponto. Divida a trajetória ou incline a ferramenta para a afastar da vertical;
- um ciclo fixo inclinado (`G81`-`G89` sob `G43.4`).

## Carregar o programa no jogo

Copie o ficheiro `.nc` para a pasta a partir da qual o jogo lê os seus programas e abra-o na fresadora de cinco eixos. O jogo mostra os blocos no respetivo ecrã.

## O primeiro teste seguro: o kit de corte em vazio

Utilize primeiro os programas em `docs/tester-kits/horizontal-ab-5axis-mms2/`. Mantêm a ponta a pelo menos 10 mm de um cubo de 100 mm e nunca fazem corte. Leia o README dessa pasta para saber o que faz cada programa.

1. Coloque um cubo de 100 mm na mesa da máquina, centrado no eixo B. Utilize uma ferramenta com, no máximo, 10 mm de diâmetro e 80 mm de comprimento.
2. Em A0 B0, defina G54 no centro da face superior do cubo. **Na primeira execução, defina o Y de G54 100 mm acima da face.** Assim, tudo é executado 100 mm acima do cubo.
3. Execute `indexed_faces.nc` em **bloco a bloco** com um **override baixo de avanço e de avanço rápido**, se o jogo os tiver. Observe cada bloco antes de iniciar o seguinte.
4. Quando a primeira execução estiver correta, volte a colocar o Y de G54 na face e execute novamente o programa. Depois, execute `tcp_cone.nc` da mesma forma.

## O que verificar

- **O programa carrega.** Informe-nos se o jogo recusar `%`, a linha `O0001`, `G43 Z200.` sem `H` ou qualquer outro bloco. Indique a linha.
- **Sentido +A.** No primeiro bloco `A90.`, a face da mesa da máquina tem de rodar em direção ao fuso. Se rodar para o lado oposto, pare: o sinal de A no ficheiro de máquina está errado para o jogo.
- **Sentido +B.** Em `indexed_faces.nc`, o bloco `B90.` leva até ao fuso a face do cubo que estava em +X (em A0 B0). Se for a face -X a chegar, o sinal de B está errado.
- **Controlo do ponto central da ferramenta.** Em `tcp_cone.nc`, a ponta tem de permanecer num único ponto enquanto A e B rodam. Em `indexed_faces.nc`, os quatro quadrados acima da face superior (B0, B90, B180, B-90) têm de ficar no mesmo lugar do cubo.
- **B continua.** B sobe até 270 nas laterais e até 360 no cone. Não pode voltar para trás em 180.
- **Nenhuma colisão.** O CamCraft verificou o corpo da ferramenta apenas contra o cubo. Não conhece a forma do braço basculante, da mesa da máquina nem do alojamento do fuso. Observe-os quando A se inclinar em direção a -45 e em direção a 90.

## O que o CamCraft não verifica aqui

- O `camcraft-sim` não consegue ler programas com palavras A e B, pelo que a simulação da matéria-prima não é executada neles. Os testes do kit de teste verificam o corpo da ferramenta contra o cubo com um modelo próprio.
- A verificação de máquina do CamCraft avalia o curso de A, o ramo de articulação de cada movimento e X, Y e Z tal como o programa os indica (a ponta na deslocação do zero peça). Não avalia as posições dos carros sob `G43.4`: o jogo converte a ponta em posições dos carros, e o CamCraft não sabe onde se situam os centros dos eixos rotativos. Um programa aprovado pode, ainda assim, atingir um limite de um carro no jogo.

## Perguntas em aberto

Responda-lhes em #7522. Cada resposta altera o ficheiro de máquina e algumas alteram o programa.

1. Onde fica a linha do eixo A em relação ao ponto zero da máquina e onde fica o centro da mesa rotativa B? A que altura acima do centro de B fica o topo da mesa da máquina?
2. Em que sentido roda a mesa da máquina para +A e para +B?
3. Quais são as velocidades de avanço rápido e o avanço máximo de X, Y, Z (mm/min) e de A e B (deg/min)?
4. Onde é feita a troca de ferramenta? Onde fica o Z0 da máquina: é a posição de retirada, afastada da mesa da máquina?
5. O jogo recusa ou ignora uma palavra `H` em `G43`/`G43.4` e uma palavra `D` em `G41`/`G42`?
6. A indicação de B volta ao início aos 360 deg ou mantém um valor de várias voltas (por exemplo, 720)?
7. Qual é a velocidade de rotação máxima do fuso e quantas posições de ferramenta existem?
8. O jogo aceita `%` e a linha do número `O` no início do programa?

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
