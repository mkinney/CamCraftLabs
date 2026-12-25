+++
title = "Verificações em trabalhos de eixos múltiplos"
description = "Alcance e curso, a tolerância de inclinação, colisão da ferramenta e do porta-ferramenta, giro de indexação e o que é recusado ou apenas gera aviso."
weight = 5
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Tudo o que uma verificação sinaliza como inseguro bloqueia o pós-processamento. As verificações abaixo são executadas em trabalhos de eixos múltiplos. Cada uma informa o que cobre e o que não cobre.

## Verificação da máquina: alcance e curso por eixo

Antes de um programa ser pós-processado, a verificação da máquina avalia os movimentos em cache de cada operação em relação ao arquivo da máquina montada, com uma frase por problema. Para movimentos inclinados e rotativos, ela informa:

- o movimento inclina a ferramenta, mas a máquina não declara nenhum eixo rotativo basculante;
- o movimento comanda uma letra de rotativo para a qual a máquina não declara nenhum eixo;
- o ângulo comandado está fora do curso desse eixo rotativo (a mensagem mostra o intervalo);
- um único eixo rotativo em torno de X não consegue alcançar a pose, avaliada pelo eixo da ferramenta;
- um giro C do fuso em uma máquina sem eixo C, ou fora do curso dele.

Uma máquina que não declara o curso de um eixo não é verificada quanto a ele ("the unstated-limit law", a lei do limite não declarado). Confira os valores do seu arquivo de máquina com o manual da máquina. Se o número de problemas ultrapassar o limite do relatório, os restantes são contados.

Uma recusa por curso em uma máquina AC informa o movimento original do programa, para que você possa encontrá-lo na trajetória da ferramenta.

## Tolerância de inclinação

As leis de alcance tratam uma ferramenta como vertical quando sua inclinação em relação a +Z está dentro de 1e-9 radianos (`UPRIGHT_TILT_RAD`); assim, um movimento inclinado apenas por ruído de ponto flutuante (cerca de 1e-10 graus, como uma preparação rotacionada pode produzir) é avaliado como vertical e não gera uma falsa colisão do porta-ferramenta. Uma inclinação real maior que isso segue o tratamento de ferramenta inclinada.

## Colisão da haste, do porta-ferramenta e do dispositivo de fixação da peça

Ao longo dos movimentos inclinados, o verificador confronta a haste e o porta-ferramenta com a matéria-prima não usinada e com a peça, e as faixas do dispositivo de fixação da peça com a ferramenta, na pose de cada movimento. Um contato é informado como contato da haste (uma vez por movimento). A função Shank avoid das operações de 5 eixos desloca a pose para fora desse contato, dentro do cone de Max tilt, antes que ele seja informado.

Um Rotary Flow em um eixo A em rotação não recebe mais uma recusa falsa "spindle housing strikes a fixture" (a carcaça do fuso atinge um dispositivo de fixação da peça) quando a pose radial cruza o equador da linha A.

## Reprodução em um eixo rotativo que gira a peça

Em uma máquina com um eixo rotativo que gira a peça (por exemplo, uma mesa rotativa de eixo A), a reprodução da simulação desenha a cinemática real. A peça, a matéria-prima e a fixação da peça giram em torno da linha declarada do eixo rotativo. A ferramenta permanece na vertical. Versões anteriores desenhavam a ferramenta girando em torno da própria ponta. Esta é apenas uma mudança de exibição: nenhuma verificação a lê. A matéria-prima traçada que a reprodução mostra no lugar da caixa simples da matéria-prima também gira com a peça; assim, a caixa, a peça e a matéria-prima traçada com o corte ficam em um mesmo referencial, em vez de a matéria-prima ficar onde estava enquanto a peça gira.

## Reprodução em uma máquina com cabeçote basculante

Em uma máquina com cabeçote basculante em que um eixo rotativo carrega o outro, o pós-processador grava, e a verificação de curso avalia, os ângulos de articulação que a cadeia de inclinação calcula. A repetição da simulação lê o mesmo cálculo: a faixa do eixo rotativo e os tempos dos trechos usam os ângulos de articulação, e o mostrador dos controles de reprodução informa esses ângulos, não as letras A e B do fluxo. Uma máquina sem cadeia de inclinação não muda. Isso é apenas uma exibição e uma estimativa de tempo; as palavras pós-processadas não mudam.

<a id="index-swing"></a>

## Giro de indexação

Antes de um eixo rotativo que gira a peça (uma mesa rotativa de eixo A ou B) indexar, o pós-processador faz a retirada da ferramenta até o Z seguro da máquina. Em seguida, a barreira do pós-processador verifica se a ponta da ferramenta, nessa altura, passa livre, com uma margem de 5 mm, do raio que a matéria-prima, as peças e a fixação da peça que giram com o eixo rotativo varrem em torno da linha desse eixo. Uma distância de segurança insuficiente faz o pós-processamento ser recusado, com uma mensagem que identifica o problema pelo nome.

- Ela precisa do `nose_to_axis` do eixo rotativo (a distância do nariz do fuso à linha de centro no Z seguro) no arquivo da máquina. Um valor não declarado ou inválido causa recusa, porque a barreira não consegue demonstrar que o giro passa livre.
- Ela mede a varredura a partir do pivô da preparação: um ponto da linha do eixo rotativo (para dois eixos rotativos que giram a peça, o ponto onde as linhas deles se encontram). Uma preparação declara onde está a origem do seu sistema de coordenadas da peça (WCS) em relação a esse pivô: a origem do WCS menos o pivô, em mm ao longo dos eixos do documento. `[0, 0, 0]` declara que a origem está sobre o pivô.
  - **Na página da preparação.** Clique na linha **Machine** da preparação. Abaixo das linhas da linha de centro do eixo rotativo, **WCS origin from the rotary pivot** mostra `not stated` até que a preparação declare o valor. Marque **This setup states its WCS origin from the rotary pivot**: o valor começa em X 0, Y 0, Z 0 (a origem sobre o pivô), e a página informa isso. Digite outro X, Y ou Z nos campos, na unidade do documento. Cada alteração é um passo de desfazer, e desmarcar a caixa apaga o valor. Um campo recusa um texto que não seja um número finito e um valor acima de 100000 mm, e informa o motivo; o valor permanece como estava.
  - **Over MCP.** `set_setup_wcs_from_pivot` recebe `[x, y, z]`, e `null` apaga o valor. Uma coordenada que não seja finita ou que esteja acima de 100000 mm, e uma chamada que não altere nada, são recusadas. `get_rotary_stack` lê o valor de volta como `stated_wcs_from_pivot`.

  A verificação da peça varrida contra a face de montagem e os dispositivos de fixação da peça fixos (abaixo) usa o mesmo pivô. O pós-processador recusa uma preparação que não declara nada (`rotary pivot not stated`): uma leitura em torno da origem do sistema de coordenadas da peça (WCS) pode ficar alta demais ou baixa demais quando o ponto zero da peça está no topo da matéria-prima ou sobre uma chapa grossa.
- Ela avalia uma linha de eixo rotativo horizontal (A em torno de X, B em torno de Y). Uma linha vertical (C) mantém todas as alturas. Uma linha inclinada é recusada, com uma mensagem que a identifica pelo nome.
- Ela não se aplica a um eixo rotativo que carrega o cabeçote (um cabeçote basculante).

A barreira também verifica a peça varrida contra a face de montagem do eixo rotativo e os dispositivos de fixação da peça fixos. O `axis_to_table` da máquina declara a distância da linha de centro do eixo rotativo até a face de montagem dele. Uma colisão faz o pós-processamento ser recusado. Uma altura da face de montagem não declarada, ou partes fixas de aço que a verificação por raio não consegue avaliar, geram um resultado "not judged" (não avaliado) que identifica o item pelo nome. Verifique você mesmo essas distâncias de segurança; "not judged" não é uma aprovação de segurança.

## Recusado ou apenas com aviso

| Condição | Resultado |
|---|---|
| Inclinação em uma máquina sem eixo rotativo basculante | Recusado pela verificação da máquina e pelo pós-processador |
| Ângulo do eixo rotativo fora do curso da máquina | Recusado |
| Inclinação fora dos modos indexados ou simultâneos aceitos pelo pós-processador selecionado | Recusado pelo pós-processador; um aviso contado bloqueia o pós-processamento |
| Distância de segurança do giro de indexação pequena demais, ou `nose_to_axis` não declarado | Recusado, com o item identificado pelo nome |
| Haste ou porta-ferramenta dentro da peça ou da matéria-prima | Aviso que bloqueia o pós-processamento |
| Simulação da matéria-prima de um programa com poses | "Not judged" (não avaliado), com o item identificado pelo nome: o motor de colunas não consegue avaliar uma ferramenta inclinada, por isso nenhuma aprovação é declarada |
| Peça varrida contra uma face de montagem declarada ou um dispositivo de fixação da peça fixo que a barreira consegue avaliar | Uma colisão faz o pós-processamento ser recusado; uma geometria desconhecida gera "not judged" |
| Corpo do fuso declarado contra a geometria do dispositivo de fixação da peça | Uma colisão detectada bloqueia o pós-processamento |
| Corpo do fuso ou corpo completo da máquina contra a peça e a matéria-prima | Não verificado pela verificação entre o fuso e o dispositivo de fixação da peça |

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
