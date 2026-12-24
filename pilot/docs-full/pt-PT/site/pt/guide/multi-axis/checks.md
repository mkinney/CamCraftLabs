+++
title = "Verificações em trabalhos de eixos múltiplos"
description = "Alcance e curso, a tolerância de inclinação, colisão da ferramenta e do porta-ferramentas, rotação de indexação e o que é recusado ou apenas gera aviso."
weight = 5
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Tudo o que uma verificação assinale como inseguro bloqueia o pós-processamento. As verificações abaixo são executadas em trabalhos de eixos múltiplos. Cada uma indica o que abrange e o que não abrange.

## Verificação da máquina: alcance e curso por eixo

Antes de um programa ser pós-processado, a verificação da máquina avalia os movimentos em cache de cada operação face ao ficheiro da máquina montada, com uma frase por problema. Para movimentos inclinados e rotativos, indica:

- o movimento inclina a ferramenta, mas a máquina não declara nenhum eixo rotativo basculante;
- o movimento comanda uma letra de eixo rotativo para a qual a máquina não declara nenhum eixo;
- o ângulo comandado está fora do curso desse eixo rotativo (a mensagem mostra o intervalo);
- um único eixo rotativo em torno de X não consegue alcançar a pose, avaliada através do eixo da ferramenta;
- uma rotação C do fuso numa máquina sem eixo C, ou fora do curso desse eixo.

Uma máquina que não declare o curso de um eixo não é verificada quanto a esse eixo ("the unstated-limit law", a lei do limite não declarado). Confira os valores do seu ficheiro de máquina com o manual da máquina. Se o número de problemas ultrapassar o limite do relatório, os restantes são contados.

Uma recusa por curso numa máquina AC indica o movimento original do programa, para que o possa encontrar na trajetória do utensílio.

## Tolerância de inclinação

As leis de alcance tratam uma ferramenta como vertical quando a sua inclinação em relação a +Z está dentro de 1e-9 radianos (`UPRIGHT_TILT_RAD`); assim, um movimento inclinado apenas por ruído de vírgula flutuante (cerca de 1e-10 graus, como uma preparação rodada pode produzir) é avaliado como vertical e não gera uma falsa colisão do porta-ferramentas. Uma inclinação real superior a esse valor segue o tratamento de ferramenta inclinada.

## Colisão do encabadouro, do porta-ferramentas e do dispositivo de fixação da peça

Ao longo dos movimentos inclinados, o verificador confronta o encabadouro da ferramenta e o porta-ferramentas com a matéria-prima não maquinada e com a peça, e as faixas do dispositivo de fixação da peça com a ferramenta, na pose de cada movimento. Um contacto é comunicado como contacto do encabadouro (uma vez por movimento). A função Shank avoid nas operações de 5 eixos desloca a pose para fora desse contacto, dentro do cone de Max tilt, antes de este ser comunicado.

Um Rotary Flow num eixo A em rotação já não recebe uma falsa recusa "spindle housing strikes a fixture" (a caixa do fuso atinge um dispositivo de fixação da peça) quando a pose radial atravessa o equador da linha A.

## Reprodução num eixo rotativo que roda a peça

Numa máquina com um eixo rotativo que roda a peça (por exemplo, uma mesa rotativa de eixo A), a reprodução da simulação desenha a cinemática real. A peça, a matéria-prima e a fixação da peça rodam em torno da linha declarada do eixo rotativo. A ferramenta permanece na vertical. As versões anteriores desenhavam a ferramenta a oscilar em torno da própria ponta. Esta é apenas uma alteração de apresentação: nenhuma verificação a lê. A matéria-prima traçada que a reprodução mostra em vez da caixa simples da matéria-prima também roda com a peça; assim, a caixa, a peça e a matéria-prima traçada com o corte ficam num mesmo referencial, em vez de a matéria-prima ficar onde estava enquanto a peça roda.

## Reprodução numa máquina com cabeça basculante

Numa máquina com cabeça basculante em que um eixo rotativo transporta o outro, o pós-processador escreve, e a verificação de curso avalia, os ângulos de articulação que a cadeia de inclinação calcula. A repetição da simulação lê o mesmo cálculo: a faixa do eixo rotativo e os tempos dos troços usam os ângulos de articulação, e o mostrador dos controlos de reprodução indica esses ângulos, não as letras A e B do fluxo. Uma máquina sem cadeia de inclinação não muda. Trata-se apenas de uma apresentação e de uma estimativa de tempo; as palavras pós-processadas não mudam.

<a id="index-swing"></a>

## Rotação de indexação

Antes de um eixo rotativo que roda a peça (uma mesa rotativa de eixo A ou B) indexar, o pós-processador faz a retirada da ferramenta até ao Z seguro da máquina. Em seguida, a barreira do pós-processador verifica se a ponta da ferramenta, a essa altura, passa livre, com uma margem de 5 mm, do raio que a matéria-prima, as peças e a fixação da peça que rodam com o eixo rotativo varrem em torno da linha desse eixo. Uma distância de segurança insuficiente faz com que o pós-processamento seja recusado, com uma mensagem que identifica o problema pelo nome.

- Precisa do `nose_to_axis` do eixo rotativo (a distância do nariz do fuso à linha de centro no Z seguro) no ficheiro da máquina. Um valor não declarado ou inválido causa a recusa, porque a barreira não consegue demonstrar que a rotação passa livre.
- Mede o varrimento a partir do pivô da preparação: um ponto da linha do eixo rotativo (para dois eixos rotativos que rodam a peça, o ponto onde as respetivas linhas se encontram). Uma preparação declara onde se encontra a origem do seu sistema de coordenadas da peça (WCS) em relação a esse pivô: a origem do WCS menos o pivô, em mm ao longo dos eixos do documento. `[0, 0, 0]` declara que a origem está sobre o pivô.
  - **Na página da preparação.** Clique na linha **Machine** da preparação. Por baixo das linhas da linha de centro do eixo rotativo, **WCS origin from the rotary pivot** mostra `not stated` até que a preparação declare o valor. Assinale **This setup states its WCS origin from the rotary pivot**: o valor começa em X 0, Y 0, Z 0 (a origem sobre o pivô), e a página indica-o. Introduza outro X, Y ou Z nos campos, na unidade do documento. Cada alteração é um passo de anulação, e desmarcar a caixa apaga o valor. Um campo recusa um texto que não seja um número finito e um valor superior a 100000 mm, e indica o motivo; o valor mantém-se como estava.
  - **Através de MCP.** `set_setup_wcs_from_pivot` recebe `[x, y, z]`, e `null` apaga o valor. Uma coordenada que não seja finita ou que seja superior a 100000 mm, e uma chamada que não altere nada, são recusadas. `get_rotary_stack` lê o valor de volta como `stated_wcs_from_pivot`.

  A verificação da peça varrida contra a face de montagem e os dispositivos de fixação da peça fixos (abaixo) usa o mesmo pivô. O pós-processador recusa uma preparação que não declara nada (`rotary pivot not stated`): uma leitura em torno da origem do sistema de coordenadas da peça pode ficar demasiado alta ou demasiado baixa quando o ponto zero da peça está no topo da matéria-prima ou sobre uma chapa grossa.
- Avalia uma linha de eixo rotativo horizontal (A em torno de X, B em torno de Y). Uma linha vertical (C) mantém todas as alturas. Uma linha inclinada é recusada, com uma mensagem que a identifica pelo nome.
- Não se aplica a um eixo rotativo que transporta a cabeça (uma cabeça basculante).

A barreira também verifica a peça varrida contra a face de montagem do eixo rotativo e os dispositivos de fixação da peça fixos. O `axis_to_table` da máquina declara a distância da linha de centro do eixo rotativo até à respetiva face de montagem. Uma colisão faz com que o pós-processamento seja recusado. Uma altura da face de montagem não declarada, ou partes fixas de aço que a verificação por raio não consegue avaliar, dão um resultado "not judged" (não avaliado) que identifica o item pelo nome. Verifique por si mesmo essas distâncias de segurança; "not judged" não é uma aprovação de segurança.

## Recusado ou apenas com aviso

| Condição | Resultado |
|---|---|
| Inclinação numa máquina sem eixo rotativo basculante | Recusado pela verificação da máquina e pelo pós-processador |
| Ângulo do eixo rotativo fora do curso da máquina | Recusado |
| Inclinação fora dos modos indexados ou simultâneos suportados pelo pós-processador selecionado | Recusado pelo pós-processador; um aviso contabilizado bloqueia o pós-processamento |
| Distância de segurança da rotação de indexação demasiado pequena, ou `nose_to_axis` não declarado | Recusado, com o item identificado pelo nome |
| Encabadouro ou porta-ferramentas dentro da peça ou da matéria-prima | Aviso que bloqueia o pós-processamento |
| Simulação da matéria-prima de um programa com poses | "Not judged" (não avaliado), com o item identificado pelo nome: o motor de colunas não consegue avaliar uma ferramenta inclinada, pelo que não é declarada nenhuma aprovação |
| Peça varrida contra uma face de montagem declarada ou um dispositivo de fixação da peça fixo que a barreira consegue avaliar | Uma colisão faz com que o pós-processamento seja recusado; uma geometria desconhecida dá "not judged" |
| Corpo do fuso declarado contra a geometria do dispositivo de fixação da peça | Uma colisão detetada bloqueia o pós-processamento |
| Corpo do fuso ou corpo completo da máquina contra a peça e a matéria-prima | Não verificado pela verificação entre o fuso e o dispositivo de fixação da peça |

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
