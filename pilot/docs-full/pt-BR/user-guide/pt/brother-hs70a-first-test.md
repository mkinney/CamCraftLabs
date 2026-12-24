> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testar o pós-processador Brother HS-70A

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

O pós-processador `brother-hs-wire.cps` ("Brother HS Wire EDM") e o arquivo de máquina `brother-hs70a.mch` ("Brother HS-70A") foram escritos com base nos manuais da Brother, não a partir de um comando em funcionamento (#7518). Ninguém executou ainda a saída deles em uma HS-70A. Esta página explica a quem fizer o primeiro teste como verificar o programa com segurança, passo a passo, e o que relatar.

As fontes e a página de cada informação estão em `docs/decisions/7518-brother-hs-wire-post.md`.

## O que o pós-processador grava

Um punção quadrado de 20 x 20 mm, pós-processado com as opções padrão, resulta neste programa (o arquivo de referência `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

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

- `G92 X Y` significa "o fio está neste ponto agora". Você posiciona o fio ali antes da partida do ciclo (por jog, localização de borda ou centragem em furo, com o fio na vertical), como o manual de operação da HS-70A descreve para o ponto inicial da usinagem.
- O programa para (`M00`) para que você passe o fio e carregue a condição, e para novamente para que você faça o corte do fio e retire o miolo.
- Não há palavra `F`: a condição define a velocidade de corte.
- Não há `G41` / `G42`: a compensação do fio (raio do fio mais a folga de centelhamento) já está incluída na trajetória. Ajuste a compensação do comando para zero, ou não chame um registro de compensação.
- Os arcos são `G2` / `G3`, com `I J` medidos a partir do início do arco.

## Antes do primeiro teste

1. Abra o editor de máquinas em "Brother HS-70A". Informe os cursos X, Y, U e V da sua máquina. Os manuais não os informam, portanto o arquivo não tem nenhum.
2. Substitua as condições de exemplo `1` e `2`: informe o diâmetro do fio e a folga de centelhamento da condição que você vai carregar no comando. A compensação da trajetória é a metade do diâmetro do fio mais a folga. Com os números de exemplo, o tamanho da peça fica errado.
3. Pós-processe um punção quadrado de 20 x 20 mm (Wire Contour, o contorno a fio; lado Punch; ponto inicial 10 mm fora do quadrado) em uma chapa grossa plana de refugo com cerca de 10 mm de espessura.

## Passo 1 - verifique o programa na tela do comando (sem movimento)

1. Carregue o arquivo no comando (veja nas perguntas abaixo como fazer isso). A chave de proteção de dados deve estar em OFF para carregar ou editar um programa.
2. Leia o programa na tela PROGRAM. Observe se surgem alarmes quando o comando o lê. Anote o número e o texto de cada alarme.
3. Ative o bloqueio da máquina ([M.LCK]) e execute o programa no modo MEM. Os eixos não se movem. Verifique na tela gráfica ou na tela de posição se:
   - a trajetória é um quadrado de 20 x 20, e não de 20 x 20 µm nem 1000 vezes maior do que deveria (questão do ponto decimal);
   - o ponto inicial está onde o comentário do programa indica;
   - o programa para em cada `M00`;
   - a execução termina em `M02` sem alarme.
4. Desative o bloqueio da máquina.

## Passo 2 - teste a seco sem o fio passado

1. Suba o Z de modo que o bico superior fique bem afastado da chapa grossa.
2. Não passe o fio. Mantenha a potência de usinagem ([ELEC]) e a água desligadas.
3. Posicione as guias no ponto inicial.
4. Execute o programa no modo MEM com avanço lento (modo dry run ou a menor velocidade da mesa da máquina). Em cada `M00`, pressione [START] novamente.
5. Observe as guias percorrerem o quadrado. Pare com [HOLD] se um bico chegar perto de um grampo.

## Passo 3 - faça o corte do quadrado em material de refugo

1. Use uma condição suave da sua própria tabela de condições (baixa potência).
2. Passe o fio no ponto inicial, com o fio na vertical.
3. Execute o programa. No primeiro `M00`, carregue a condição e depois pressione [START].
4. Após o corte, no segundo `M00`, corte o fio e retire o miolo.
5. Meça o quadrado. Informe o tamanho que você mediu e o fio, a folga e a compensação que você usou.

## Opções do pós-processador para tentar se o comando recusar uma palavra

| Opção | Padrão | Tente esta opção quando |
|---|---|---|
| Formato numérico | Ponto decimal (`X12.5`) | O quadrado sai 1000 vezes menor do que deveria ou o comando recusa o ponto: escolha Integer um (`X12500`) |
| Ponto inicial | `G92 X Y` | O comando recusa `G92`: escolha Work offset (deslocamento de ponto zero) e defina o ponto zero da peça no comando |
| Gravar G21 / G20 | ativado | O comando recusa `G21` |
| Gravar a linha O | ativado | O comando recusa a linha `O` em um arquivo |
| Chamada de condição | parada `M00` e uma nota | Você confirma que `G210 U<n>` chama uma condição armazenada |
| Final de linha | LF | A transferência precisa de CR LF |

## Perguntas em aberto

Responda a cada uma na issue ou no PR, com o texto do alarme, se houver.

1. A HS-70A lê um ponto decimal (`X12.5`) ou µm inteiros (`X12500`)?
2. Ela aceita `G21` e `G20`?
3. Ela aceita `G92 X Y`? Se não, qual código define o ponto inicial?
4. Ela aceita `%` e uma linha `O` em um arquivo?
5. Qual código chama uma condição armazenada (`G210 U<n>`)? Ou vocês definem as condições somente na tela?
6. Com AWT: qual código M passa o fio (M522?) e qual código M faz o corte dele?
7. Qual código ativa a conicidade e qual palavra informa o ângulo? (O pós-processador recusa a conicidade até que isso seja conhecido.)
8. A sua oficina usa `G41` / `G42 H<n>` (a compensação do fio do comando)?
9. O comando aceita `M01`? (O pós-processador grava `M00` para cada parada.)
10. Como os programas chegam ao comando (Ethernet, RS-232C, disquete, USB)? Qual final de linha, taxa de transmissão (baud rate) e paridade?
11. Quais são os cursos X, Y, U, V e Z e o ângulo máximo de conicidade?
12. A função de chanfro/arredondamento de canto vem ativada por padrão?

Quando o teste estiver concluído, relate-o usando o formulário de issue "Machine support report" (relatório de suporte de máquina).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
