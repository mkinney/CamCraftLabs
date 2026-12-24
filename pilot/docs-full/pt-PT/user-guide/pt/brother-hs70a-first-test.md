> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testar o pós-processador Brother HS-70A

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

O pós-processador `brother-hs-wire.cps` ("Brother HS Wire EDM") e o ficheiro de máquina `brother-hs70a.mch` ("Brother HS-70A") foram escritos com base nos manuais da Brother, não a partir de um comando em funcionamento (#7518). Ainda ninguém executou o programa que eles geram numa HS-70A. Esta página explica a quem fizer o primeiro teste como verificar o programa em segurança, passo a passo, e o que comunicar.

As fontes e a página de cada informação estão em `docs/decisions/7518-brother-hs-wire-post.md`.

## O que o pós-processador escreve

Um punção quadrado de 20 x 20 mm, pós-processado com as opções predefinidas, resulta neste programa (o ficheiro de referência `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

A compensação de 0.165 mm corresponde à condição de exemplo (fio de 0.25 mm, folga de 0.04 mm).

- `G92 X Y` significa "o fio está neste ponto agora". É o operador que tem de colocar o fio nesse ponto antes do início do ciclo (em modo jog, por localização de aresta ou centragem num furo, com o fio na vertical), tal como o manual de operação da HS-70A descreve para o ponto inicial da maquinagem.
- O programa para (`M00`) para que possa enfiar o fio e carregar a condição, e volta a parar para que possa fazer o corte do fio e retirar o miolo.
- Não há palavra `F`: a condição define a velocidade de corte.
- Não há `G41` / `G42`: a compensação do fio (raio do fio mais a folga de faiscamento) já está incluída na trajetória. Defina a compensação do comando como zero, ou não chame um registo de compensação.
- Os arcos são `G2` / `G3`, com `I J` medidos a partir do início do arco.

## Antes do primeiro teste

1. Abra o editor de máquinas em "Brother HS-70A". Introduza os cursos X, Y, U e V da sua máquina. Os manuais não os indicam, pelo que o ficheiro não tem nenhum.
2. Substitua as condições de exemplo `1` e `2`: defina o diâmetro do fio e a folga de faiscamento da condição que vai carregar no comando. A compensação da trajetória é metade do diâmetro do fio mais a folga. Com os valores de exemplo, o tamanho da peça fica errado.
3. Pós-processe um punção quadrado de 20 x 20 mm (Wire Contour, o contorno a fio; lado Punch; ponto inicial 10 mm fora do quadrado) numa chapa grossa plana de sucata com cerca de 10 mm de espessura.

## Passo 1 - verifique o programa no ecrã do comando (sem movimento)

1. Carregue o ficheiro no comando (veja nas perguntas abaixo como o fazer). A chave de proteção de dados tem de estar em OFF para carregar ou editar um programa.
2. Leia o programa no ecrã PROGRAM. Esteja atento a alarmes quando o comando o ler. Anote o número e o texto de cada alarme.
3. Ative o bloqueio da máquina ([M.LCK]) e execute o programa no modo MEM. Os eixos não se movem. Verifique no ecrã gráfico ou no ecrã de posição se:
   - a trajetória é um quadrado de 20 x 20, e não de 20 x 20 µm nem 1000 vezes maior do que deveria (questão do ponto decimal);
   - o ponto inicial está onde o comentário do programa indica;
   - o programa para em cada `M00`;
   - a execução termina em `M02` sem alarme.
4. Desative o bloqueio da máquina.

## Passo 2 - ensaio em vazio sem o fio enfiado

1. Suba o Z de modo que o bico superior fique bem afastado da chapa grossa.
2. Não enfie o fio. Mantenha a potência de maquinagem ([ELEC]) e a água desligadas.
3. Posicione as guias no ponto inicial.
4. Execute o programa no modo MEM com um avanço lento (modo dry run ou a velocidade mais baixa da mesa da máquina). Em cada `M00`, prima novamente [START].
5. Observe as guias a percorrer o quadrado. Pare com [HOLD] se um bico se aproximar de um grampo.

## Passo 3 - faça o corte do quadrado em material de sucata

1. Use uma condição suave da sua própria tabela de condições (baixa potência).
2. Enfie o fio no ponto inicial, com o fio na vertical.
3. Execute o programa. No primeiro `M00`, carregue a condição e depois prima [START].
4. Após o corte, no segundo `M00`, corte o fio e retire o miolo.
5. Meça o quadrado. Indique o tamanho que mediu e o fio, a folga e a compensação que usou.

## Opções do pós-processador a experimentar se o comando recusar uma palavra

| Opção | Predefinição | Experimente esta opção quando |
|---|---|---|
| Formato numérico | Ponto decimal (`X12.5`) | O quadrado sai 1000 vezes mais pequeno do que deveria ou o comando recusa o ponto: escolha Integer um (`X12500`) |
| Ponto inicial | `G92 X Y` | O comando recusa `G92`: escolha Work offset (deslocação do zero peça) e defina o ponto zero da peça no comando |
| Escrever G21 / G20 | ativado | O comando recusa `G21` |
| Escrever a linha O | ativado | O comando recusa a linha `O` num ficheiro |
| Chamada de condição | paragem `M00` e uma nota | Confirma que `G210 U<n>` chama uma condição memorizada |
| Fim de linha | LF | A transferência precisa de CR LF |

## Perguntas em aberto

Responda a cada uma na issue ou no PR, com o texto do alarme, caso exista.

1. A HS-70A lê um ponto decimal (`X12.5`) ou µm inteiros (`X12500`)?
2. Aceita `G21` e `G20`?
3. Aceita `G92 X Y`? Caso contrário, que código define o ponto inicial?
4. Aceita `%` e uma linha `O` num ficheiro?
5. Que código chama uma condição memorizada (`G210 U<n>`)? Ou definem as condições apenas no ecrã?
6. Com AWT: que código M enfia o fio (M522?) e que código M faz o corte dele?
7. Que código ativa a conicidade e que palavra indica o ângulo? (O pós-processador recusa a conicidade até isso ser conhecido.)
8. A sua oficina usa `G41` / `G42 H<n>` (a compensação do fio do comando)?
9. O comando aceita `M01`? (O pós-processador escreve `M00` para cada paragem.)
10. Como chegam os programas ao comando (Ethernet, RS-232C, disquete, USB)? Que fim de linha, velocidade de transmissão (baud rate) e paridade?
11. Quais são os cursos X, Y, U, V e Z e o ângulo máximo de conicidade?
12. A função de chanfro/arredondamento de canto está ativada por predefinição?

Quando o teste estiver concluído, comunique-o através do formulário de issue "Machine support report" (relatório de suporte de máquina).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
