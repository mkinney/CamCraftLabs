+++
title = "Resolução de problemas"
description = "Encontre a mensagem que vê, saiba o que significa e como corrigir o problema."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Esta página está organizada por aquilo que vê. Encontre a mensagem (ou o início dela; as partes entre os sinais de menor e maior são preenchidas com a sua operação, ferramenta ou números), leia o que significa e depois siga a solução. Para as regras subjacentes às recusas, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

## A aplicação não abre uma janela

### `no GPU adapter could render to this window`

**Significado.** O CamCraft desenha com a placa gráfica, e nenhum dos adaptadores que experimentou conseguiu apresentar a imagem na janela. A mensagem indica em seguida o que foi experimentado e o que foi ignorado.

**Causas.** Um controlador gráfico antigo ou em falta; um ambiente de trabalho remoto ou uma máquina virtual sem GPU; um controlador que funciona em apenas um backend gráfico.

**Solução.**
1. Atualize o controlador gráfico e inicie novamente a aplicação.
2. Escolha um backend: inicie o CamCraft com `--gpu-backend dx12`, `metal`, `vulkan` ou `gl`, ou defina a variável de ambiente `CAMCRAFT_GPU_BACKEND` com um deles. A opção da linha de comandos tem prioridade sobre a variável.
3. Se uma das placas for a errada, indique a que pretende com `--gpu <part of its name>` (ou `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Significado.** O backend que pediu não é um dos quatro. O CamCraft recusa-o, indicando o respetivo nome, em vez de escolher outro sem avisar.

**Solução.** Corrija a grafia em `--gpu-backend` ou `CAMCRAFT_GPU_BACKEND`. Uma opção sem valor (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) é recusada da mesma forma: indique-lhe um valor.

## O ambiente de trabalho bloqueia ou reinicia quando o CamCraft abre (Linux, duas GPUs)

**Significado.** Tem mais do que uma placa gráfica, e o CamCraft desenhou a janela numa placa dedicada que não tem nenhum monitor ligado, enquanto os seus monitores estão na outra placa (muitas vezes a integrada no processador). Alguns ambientes de trabalho Wayland não conseguem receber a imagem de uma placa que não controla nenhum monitor. Isto foi observado com o KDE Plasma 6.8 e uma placa Intel Arc num computador de secretária: o ambiente de trabalho regista `Vulkan device lost` e pode falhar, o que fecha todas as janelas abertas. Outros programas na mesma placa fazem o mesmo, por exemplo `vkcube`, pelo que a causa é o ambiente de trabalho e o controlador gráfico, não o CamCraft.

O registo (`camcraft.log`) indica que placa foi utilizada. Quando havia uma segunda placa disponível, contém também uma linha que começa por `gpu: drawing on the discrete`.

**Solução.** Escolha a placa à qual os seus monitores estão ligados:
1. Inicie o CamCraft com `--gpu <part of its name>`, por exemplo `--gpu "UHD Graphics 630"`, ou defina `CAMCRAFT_GPU` com o mesmo texto. Os nomes estão nas linhas `gpu: seen` do registo.
2. Ou execute-o através do X11 em vez do Wayland, o que mantém a placa dedicada: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## O cálculo na GPU passa para a CPU

O registo pode indicar `uncaptured GPU error` ou `GPU compute device lost`. O dispositivo de cálculo partilhado fica então desativado até ao fim do processo. O CamCraft guarda o motivo da primeira falha, regista-o uma vez e utiliza a via pela CPU nos cálculos posteriores de corte da matéria-prima. Não volta a criar repetidamente o dispositivo de cálculo que falhou.

Para iniciar com o cálculo na GPU desativado, defina `CAMCRAFT_GPU_COMPUTE=off` antes de iniciar o CamCraft. Isto não seleciona o adaptador que desenha a janela. A passagem do cálculo para a CPU não permite recuperar de todas as falhas do controlador gráfico: se não for possível desenhar a janela, siga os passos de resolução de problemas da janela descritos acima. O recurso à CPU não contorna a verificação nem comprova a segurança da máquina.

## Pós-processamento

Todas estas mensagens aparecem na janela **Post refused**; nada foi escrito no ficheiro.

### `no operations to post`

**Significado.** O documento não tem nenhuma operação para escrever.

**Solução.** Adicione uma operação, depois gere-a e faça novamente o pós-processamento.

### `no operations to post: every operation is suppressed`

**Significado.** Há operações, mas estão todas desativadas, pelo que o programa ficaria vazio.

**Solução.** Reative as operações que devem estar no programa.

### `<operation>: no toolpath yet - generate it first`

**Significado.** A operação nunca foi gerada, pelo que não há nada para pós-processar.

**Solução.** Selecione a operação, clique em **Generate** e faça novamente o pós-processamento.

### `<operation>: inputs moved since generation - regenerate before posting`

**Significado.** A trajetória do utensílio da operação está desatualizada. O modelo, a matéria-prima, a ferramenta, a deslocação do zero peça ou as definições da própria operação mudaram depois de ter sido gerada. A página da operação mostra o mesmo estado como `Stale`, com o motivo.

**Solução.** Selecione a operação e clique em **Generate**. Para encontrar todas as operações desatualizadas, procure `Stale` nas páginas das operações. Uma ferramenta com o mesmo nome carregada de um ficheiro de biblioteca de ferramentas também torna desatualizadas as operações que a utilizam: gere-as novamente.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Significado.** A ferramenta com a qual a operação foi criada foi eliminada, já não é uma ferramenta ou não pode fazer o corte deste tipo de operação (a mensagem indica o que a operação necessita). Gerar novamente não ajudaria, por isso o pós-processamento é bloqueado, e a mensagem indica o nome do item.

**Solução.** Abra a operação, escolha uma ferramenta adequada no separador Geometry (ou volte a adicionar a ferramenta) e clique novamente em **Generate**.

### `<operation>: tool <n> is not in the library`

**Significado.** O número da ferramenta da operação não está na biblioteca de ferramentas do documento.

**Solução.** Adicione a ferramenta, ou escolha outra para a operação, e depois gere novamente.

### `post blocked - <operation>: <n> warning(s): ...`

**Significado.** As verificações da própria operação encontraram algo inseguro na trajetória do utensílio. Os movimentos assinalados são marcados na viewport. As entradas abaixo explicam os avisos mais comuns.

**Solução.** Leia os avisos, corrija a definição ou a geometria que cada um indica e gere novamente.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Significado.** A simulação do programa completo encontrou material removido da peça, num determinado número de células da grelha, com a maior profundidade e o local.

**Causas.** Uma sobre-espessura a deixar demasiado pequena ou negativa; uma ferramenta demasiado grande para um canto; matéria-prima ou modelo mal posicionados um em relação ao outro; a trajetória do utensílio de uma operação anterior que faz um corte na superfície de acabamento.

**Solução.**
1. Execute **Simulate** e **Deviate** para ver onde.
2. Corrija a operação que faz o corte nesse local (verifique a sobre-espessura a deixar, a ferramenta e as profundidades) e gere-a novamente.
3. Faça novamente o pós-processamento.

### `stock sim did not judge this program: ...`

**Significado.** A simulação da matéria-prima não conseguiu verificar o programa, pelo que o CamCraft não pode afirmar que é seguro. Quando também não há nenhuma outra verificação que abranja as operações, o pós-processamento é recusado em vez de ser aprovado sem avaliação.

**Solução.** Leia o motivo a seguir aos dois pontos. Os motivos típicos são a falta de matéria-prima (consulte a entrada `no stock yet` abaixo) ou uma operação sem um resultado atualizado: defina a matéria-prima, gere novamente as operações indicadas e faça outra vez o pós-processamento.

### `<operation> carries no generator-time verify verdict`

**Significado.** A trajetória do utensílio da operação foi gerada sem a verificação de segurança que é executada durante a geração, pelo que nada a avaliou.

**Solução.** Volte a gerar a operação.

## As operações ficam desatualizadas após uma atualização

Uma nova versão pode corrigir um defeito num gerador de trajetórias do utensílio. Quando essa correção altera a trajetória do utensílio, cada trajetória do utensílio em cache que um projeto guardou antes da correção aparece uma vez como desatualizada. Volte a gerar essas operações antes de fazer o pós-processamento. Assim, um movimento antigo errado nunca poderá ser pós-processado sem aviso.

## Avisos de verificação (colisões)

Aparecem na página da operação e na janela de visualização, e bloqueiam o pós-processamento.

### `shank/holder at move <n> collides with the uncut stock` (ou `... the part or an island`)

**Significado.** O encabadouro da ferramenta ou o porta-ferramenta atinge o material nesse movimento: a ferramenta é demasiado curta para a profundidade, ou o porta-ferramenta é demasiado largo para o espaço.

**Solução.** Utilize uma ferramenta mais comprida ou com mais balanço (**Tools**, o porta-ferramenta e o comprimento da ferramenta), um porta-ferramenta mais fino ou um incremento de profundidade menor, e volte a gerar.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Significado.** O porta-ferramenta aproxima-se da peça ou da matéria-prima não maquinada a menos do que a sua distância de segurança.

**Solução.** A mesma que acima: mais balanço ou um porta-ferramenta mais pequeno.

A simulação NC de um programa externo (um programa que o CamCraft não gerou) também considera a ferramenta tal como está instalada: o balanço, o pescoço desenhado e o corpo do porta-ferramenta, avaliados em relação à peça, e não um simples cilindro. Assim, um colar do porta-ferramenta que atinja a peça num programa deste tipo é comunicado pela simulação como uma ocorrência do corpo, e não é aprovado sem aviso.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Significado.** Um movimento rápido passaria através da matéria-prima em vez de passar acima dela. O movimento está abaixo do plano da distância de segurança, ou está no plano da distância de segurança e o próprio plano está dentro da matéria-prima. No segundo caso, a operação também tem a nota `Clearance in stock: ...` com as alturas.

**Solução.** Aumente a altura da distância de segurança no separador Heights da operação até ao topo da matéria-prima ou acima dele, e volte a gerar. O faceamento da matéria-prima numa operação anterior não corrige um plano da distância de segurança que está dentro da matéria-prima: o primeiro movimento da operação tem ainda de passar livre da matéria-prima tal como estava no início (ver abaixo a entrada sobre o primeiro avanço rápido).

A simulação NC de um programa pós-processado ou externo faz o corte da matéria-prima pela ordem do programa e avalia cada avanço rápido em relação à matéria-prima que os movimentos anteriores deixam; assim, um avanço rápido para dentro de matéria-prima que ainda não foi sujeita a corte também é detetado aí. Um avanço rápido que a verificação não conseguiu alcançar dentro do seu limite de processamento aparece como "rapid move <n> was not judged (station budget spent)". Isso não é uma aprovação.

### `tool meets the part on rapid move <n>`

**Significado.** A ferramenta, o seu encabadouro ou o seu porta-ferramenta toca na peça acabada num movimento rápido. O movimento pode ser uma subida ou uma descida, e não apenas uma deslocação lateral. Esta não é a mensagem sobre a matéria-prima acima: o plano da distância de segurança pode estar correto. Os diagnósticos mostram os avanços rápidos que atingem a peça num grupo próprio, separado dos avanços rápidos que atingem a matéria-prima, cada um com o número do movimento. O `verify` do MCP comunica o tipo `rapid_in_part`. Esta ocorrência bloqueia o pós-processamento.

**Solução.** Selecione na janela de visualização o movimento indicado. Afaste da peça a entrada ou a ligação, aumente a altura de retirada ou a altura da distância de segurança, ou utilize um conjunto de ferramenta mais curto ou mais fino. Depois, volte a gerar.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Significado.** Após uma mudança de ferramenta, a máquina não sabe onde a ferramenta se encontra sobre a mesa da máquina. Primeiro sobe ou desce até à altura da distância de segurança e depois desloca-se lateralmente até ao início da operação a essa altura. Esse movimento pode passar sobre qualquer parte da matéria-prima ou sobre qualquer dispositivo de fixação da peça. (O pós-processador Haas, em vez disso, sobe até à altura segura da máquina quando o ficheiro da máquina a indica, e desce no início da operação. A verificação é a mesma.) Aqui, a altura da distância de segurança `Z<h>` é inferior ao topo da matéria-prima ou de um dispositivo de fixação da peça (`Z<t>`), pelo que o movimento poderia colidir com ele. A verificação considera toda a matéria-prima tal como estava no início e todos os dispositivos de fixação da peça na preparação, onde quer que estejam, porque não se sabe de onde vem a ferramenta. Numa operação inclinada (3+2), as alturas são medidas ao longo da ferramenta inclinada, a partir da origem do plano inclinado.

**Solução.** Aumente a altura da distância de segurança no separador Heights da operação para acima de `Z<t>` e volte a gerar. Isto também se aplica a uma operação num bolsão cujo corte uma operação anterior já fez: a sua altura da distância de segurança tem ainda de ficar acima do topo da matéria-prima tal como estava no início e do topo de cada dispositivo de fixação da peça.

O pós-processamento e **Verify** voltam a fazer esta verificação em relação aos dispositivos de fixação da peça e à matéria-prima tal como estão agora, sem voltar a gerar. Um dispositivo de fixação da peça que adicione ou eleve depois de Generate é detetado no pós-processamento, e um dispositivo de fixação da peça que afaste do primeiro movimento deixa de bloquear o pós-processamento. Quando essa nova leitura não pode ser concluída, ou não consegue avaliar a mesa da máquina, os veredictos do último Generate mantêm-se, e a linha do pós-processamento indica-o. A página da operação mostra o veredicto do último Generate até a operação voltar a ser gerada.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Significado.** A mesma verificação da entrada acima, numa operação inclinada (3+2). As alturas são medidas ao longo da ferramenta inclinada. `<h>` é a altura da distância de segurança tal como definida na operação, e `<t>` é o canto mais alto da matéria-prima ou de um dispositivo de fixação da peça, medido da mesma forma. O canto mais alto está no lado que a inclinação levanta, pelo que pode ficar mais alto do que o topo da matéria-prima quando esta não está inclinada.

**Solução.** Aumente a altura da distância de segurança no separador Heights da operação em pelo menos `<d>` mm e volte a gerar.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Significado.** A ferramenta, o porta-ferramenta ou um avanço rápido atinge um torno para máquinas, um grampo ou outro dispositivo de fixação da peça na preparação. A verificação utiliza a ferramenta tal como está instalada: o balanço, o pescoço desenhado e o corpo do porta-ferramenta. A simulação NC de um programa pós-processado avalia a mesma forma instalada em relação aos dispositivos de fixação da peça.

**Solução.** Mova ou redimensione o dispositivo de fixação da peça na página Fixtures da preparação, ou altere a operação para que se mantenha afastada (uma ferramenta mais comprida, outra aproximação), e volte a gerar.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Significado.** A preparação tem elementos de fixação da peça, e a verificação dos dispositivos de fixação da peça foi executada sem a carcaça do fuso, porque o ficheiro da máquina não indica o tamanho dela (ou não há nenhuma máquina montada: nesse caso, a linha diz "no machine is mounted" (nenhuma máquina está montada)). A ferramenta, o encabadouro e o porta-ferramenta foram verificados. O CamCraft nunca presume um tamanho de carcaça. O relatório de verificação e a simulação NC apresentam ambos esta linha. É uma linha "not judged" (não avaliado), não uma aprovação.

**Solução.** Indique o diâmetro e o comprimento do corpo do fuso na cabeça da máquina (`body_diameter` e `body_length` no ficheiro `.mch`), ou monte uma máquina que os indique, e verifique novamente. Até lá, verifique na máquina a distância de segurança entre a carcaça do fuso e os elementos de fixação da peça.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Significado.** A preparação tem elementos de fixação da peça, e o ficheiro da máquina indica apenas o nariz do fuso (`body_nose_only: true`). A verificação dos dispositivos de fixação da peça avaliou a ferramenta, o encabadouro, o porta-ferramenta e o nariz, mas não a cabeça do fuso, mais larga, acima do nariz. Os ficheiros da Tormach PCNC 770 e PCNC 1100 apresentam esta linha: a Tormach publica o tamanho do nariz, mas não a forma completa da cabeça. É uma linha "not judged" (não avaliado), não uma aprovação.

**Solução.** Verifique na máquina a distância de segurança entre a cabeça do fuso e os elementos altos de fixação da peça. Se conhece a forma da sua cabeça, indique na sua própria cópia do ficheiro da máquina um corpo que a contenha e remova `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Significado.** O verificador Envelope verificou, em relação ao sólido do modelo, se há invasões nos movimentos de corte retos e com a ferramenta na vertical de fresas de topo plano ou toroidais (os movimentos em arco ou inclinados são reprovados por precaução como invasões), mas não mediu o material remanescente para essas fresas. Mede-o para uma operação 3D Finish Waterline com o incremento de profundidade (Stepdown) nela indicado; mesmo assim, este aviso continua a aparecer nesse caso quando o modelo tem mais faces do que as que a verificação amostra, ou uma face voltada para baixo dentro dos níveis. O `verify` do MCP comunica isto como o tipo `rest_unjudged`.

**Solução.** Como a sobre-espessura remanescente não medida nunca é tratada como zero, este aviso retém o pós-processamento. Utilize uma fresa esférica nas operações de acabamento Envelope, ou verifique o modo da operação e o tipo de ferramenta antes de pós-processar.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Significado.** Uma operação 3D Finish Waterline com uma fresa de topo plano ou toroidal deixa sobre-espessura que a fresa não consegue alcançar: posicionada para tocar no modelo nesse ponto, faria um corte numa face vizinha. A causa habitual é um canto interior com um raio menor do que o da ferramenta. O número é a maior sobre-espessura deixada, medida a partir dos cortes desta operação. O `verify` do MCP comunica isto como o tipo `rest_unformed`.

**Solução.** O aviso retém o pós-processamento, mesmo quando uma operação posterior maquinaria o canto. Utilize uma ferramenta cujo raio não seja maior do que o do canto.

## Limites da máquina

### `machine <name>: <n> limit problem(s): ...`

**Significado.** O programa exige mais do que aquilo que a máquina montada indica que consegue fazer. Cada problema é identificado pelo nome. Dois que verá com frequência:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (ou `below`): a velocidade de rotação do fuso está fora da gama da máquina.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: um movimento ultrapassa o fim de um eixo.

**Causas.** O programa está realmente fora da gama da máquina, ou o valor no ficheiro da máquina está errado.

**Solução.**
1. Para as rpm, altere a velocidade de rotação do fuso da operação (ou a da ferramenta).
2. Para um curso, mova a deslocação do zero peça ou a peça de modo que o movimento fique dentro do curso, ou escolha outra máquina.
3. Se o número no ficheiro da máquina estiver errado, corrija-o no editor de máquinas, consultando o manual da máquina.

## Matéria-prima, preparações e dispositivos de fixação da peça

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Significado.** A operação precisa de uma matéria-prima para os cálculos, e a preparação não tem nenhuma.

**Correção.** Vá a Setup > Stock e defina a matéria-prima (consulte [Preparações](@/guide/set-up/setups.md)); depois gere novamente. A caixa de diálogo do torno para máquinas diz o mesmo por outras palavras: um torno para máquinas aperta a matéria-prima, não o modelo importado.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Significado.** O torno para máquinas e a matéria-prima sobrepõem-se, por isso o torno para máquinas não pode ser posicionado.

**Correção.** Afaste o torno para máquinas da matéria-prima (ou corrija o tamanho ou a posição da matéria-prima na página Stock) e posicione-o novamente.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Significado.** Uma operação 2D Pocket, 2D Adaptive ou 2D Offset com origem na matéria-prima, em torno do material da peça que é mantido, não consegue posicionar a fresa em nenhum ponto da tira de matéria-prima depois de aplicados os controlos de área e o sobremetal a deixar. Numa faixa retangular entre a matéria-prima e a peça, a mensagem inclui `(minimum side width <w>)`; as faixas curvas, côncavas ou com várias ilhas omitem essa largura. Todos os comprimentos estão nas unidades do documento.

**Correção.** Use uma ferramenta mais pequena, aumente a margem da matéria-prima em Setup > Stock, reduza o sobremetal a deixar ou, em alternativa, faça o corte do exterior da peça com um **2D Contour**.

## Ferramentas

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Significado.** Uma ferramenta de torno não tem orientação da pastilha, por isso o CamCraft não consegue saber qual é o canto referenciado por toque.

**Correção.** Abra a ferramenta no editor de ferramentas e defina a respetiva orientação de torno com o número de 1 a 9 que corresponde à pastilha.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Significado.** O porta-ferramentas que desenhou, importou ou escolheu na biblioteca não foi aceite. O motivo é indicado a seguir. Para um porta-ferramentas da biblioteca, pode ser `a Ø<d> mm shank does not fit - the holder takes <sizes>` ou `there is no holder '<name>' in the holder library`; para um corpo de ferramenta, `the tool body reaches into the flutes`.

**Correção.** Escolha um porta-ferramentas que aceite o encabadouro da ferramenta, ou corrija o perfil para que comece na extremidade do encabadouro, e aplique-o novamente. A ferramenta mantém o cilindro do porta-ferramentas até que um perfil seja aceite.

## O programa não é gravado

### `cannot write <path>: <reason>`

**Significado.** Não foi possível guardar o programa NC no local que escolheu. Nada foi pós-processado.

**Causas.** A pasta não existe ou é só de leitura, o ficheiro está aberto noutro programa ou o disco está cheio.

**Correção.** Feche o ficheiro no outro local onde está aberto, escolha uma pasta onde possa gravar e pós-processe novamente.

### `<operation>: no post resolved for its setup`

**Significado.** A preparação da operação não tem pós-processador.

**Correção.** Abra a página Post da preparação e escolha um pós-processador integrado, ou carregue um script de pós-processador `.cps` com **Load post (.cps)**.

## Importação de um modelo

### `file is empty`

**Significado.** O ficheiro que escolheu não tem conteúdo.

**Correção.** Exporte novamente o modelo a partir do seu programa CAD e importe o novo ficheiro.

### `corrupt STL: <reason>` (também `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Significado.** Não foi possível ler o ficheiro no formato que a respetiva extensão indica. O motivo após os dois pontos indica onde ocorreu a falha. Nada foi importado.

**Causas.** Um ficheiro truncado devido a uma cópia ou a uma transferência que falhou; um ficheiro cuja extensão foi mudada para outra; uma exportação que gravou algo que não é um modelo.

**Correção.** Exporte novamente a partir do programa CAD e verifique se o ficheiro abre nesse programa.

### `STEP model not meshed: <reason>`

**Significado.** O ficheiro STEP foi lido, mas o CamCraft não conseguiu criar uma grelha de um corpo que se mantenha dentro da tolerância de importação. O motivo indica o nome do corpo e o que impediu a criação da grelha. Nada foi importado: uma grelha fora da tolerância nunca é usada para uma trajetória do utensílio.

**Causas.** Na maioria das vezes, trata-se de um limite do gerador de grelha, não de um defeito no ficheiro. Por exemplo, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` indica que o gerador de grelha deixou de refinar a face 0 quando os respetivos triângulos ainda estavam a 0.27 mm da superfície, e a importação precisa de 0.005 mm. Outros motivos indicam um corpo demasiado grande para a tolerância, ou uma grelha que não fecha.

**Correção.** Para uma face ou uma aresta que ficou `capped`, exporte novamente essa superfície ou curva numa forma mais simples (por exemplo, como uma B-spline de grau 3), ou importe um STL da peça. Para os outros motivos, exporte novamente o modelo ou importe um STL.

### Subdivisão de curva STEP recusada

**Significado.** Uma aresta ou curva de varrimento é descontínua, produz pontos não finitos ou excede o limite estabelecido de avaliações. A mensagem indica o nome da aresta e da casca, ou da face de varrimento. O CamCraft interrompe essa importação em vez de gastar um tempo ilimitado a subdividi-la.

**Correção.** Repare ou exporte novamente a geometria de origem. Um nó de união de uma B-spline pode ser válido; um salto real não pode ser tornado seguro por uma tolerância grosseira.

Uma casca que liste a mesma face mais do que uma vez é recusada quando a casca é lida, antes de ser criada a grelha de qualquer face. A mensagem identifica a face, por exemplo "face #53 is used twice" (a face é usada duas vezes). Corrija o modelo de origem; não aumente uma tolerância para contornar o problema.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Significado.** É uma nota, não uma recusa. Um modelo de superfícies (uma folha, não um sólido fechado) tem duas faces cujas arestas abertas correm lado a lado, mas não estão unidas: há uma fenda dentro da folha. A nota indica cada par de faces uma vez (os oito primeiros, depois "and N more" (e mais N)) e a maior folga. A folha é importada como antes. Para uma folha muito grande, surge em alternativa "the free edges of the sheet were not checked for gaps between its faces" (não foi verificado se há folgas entre as faces da folha nas respetivas arestas livres).

**Correção.** Se a fenda for relevante para a trajetória do utensílio, cosa ou una essas faces no programa CAD e importe o ficheiro novamente.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Significado.** Não foi possível criar uma grelha fechada de um sólido, e o CamCraft não conseguiu identificar as faces que permanecem abertas. Recusa a importação em vez de fornecer um modelo com um buraco que nenhuma mensagem indica.

**Correção.** Repare ou exporte novamente o sólido no programa CAD.

### Importação STEP recusada devido a um vértice afastado das suas arestas

**Significado.** Após a correção automática, o sólido ainda tem uma folga entre extremidades superior ao limite de importação. O limite é de 0.001 mm quando o ficheiro não declara nenhuma tolerância; um ficheiro que declare uma recebe essa tolerância, entre 0.001 e 0.01 mm. A recusa indica o limite usado e fornece a folga e as coordenadas, em milímetros, do vértice com a pior folga, por exemplo `vertex (40.000000, 40.000000, 60.500000) mm`, para que o possa encontrar no programa CAD.

**Correção.** Repare ou exporte novamente o modelo nesse vértice.

Alguns ficheiros são lidos com menos problemas do que antes. Um sólido já não é recusado quando o kernel termina uma curva construída sobre uma face a um erro de arredondamento antes da aresta dessa face (uma aresta elíptica do Fusion num raio de canto). Um ficheiro cujas arestas curvas fiquem fora das respetivas superfícies e que declare uma tolerância pode ter uma nova tentativa de criação da grelha com uma tolerância mais grosseira do que a pedida, até onde as folgas das suas arestas o permitirem. Esse modelo tem fidelidade reduzida, e as verificações tratam-no como tal; um ficheiro para o qual nem assim seja possível criar a grelha é recusado, e a mensagem indica a tolerância pedida. O cancelamento de uma leitura STEP agora também interrompe o processo durante a construção das curvas de uma face com muitas arestas.

### o modelo '<model>' foi `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Significado.** O modelo foi carregado para inspeção, mas uma casca STEP fechada tem paredes em falta após a criação da grelha. A página do modelo e o estado da importação identificam o buraco. Todas as operações sobre o modelo são recusadas no pós-processamento, porque nenhuma verificação de invasão da peça (gouge) em relação a ele é fiável.

**Correção.** Exporte novamente o modelo ou importe um STL íntegro. Um limite de facetas mais elevado resolve superfícies grosseiras, não estas paredes em falta. As importações de corpos de ferramenta e de dispositivos de fixação da peça continuam a recusar essas cascas em vez de as carregar incompletas.

### `unsupported file type: <ext>`

**Significado.** O CamCraft lê ficheiros STEP, STL e OBJ; esta extensão não é de nenhum deles.

**Correção.** Exporte o modelo como STEP (a melhor opção, pois mantém as superfícies exatas), STL ou OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Significado.** Os ficheiros IGES (`.iges`, `.igs`) e os ficheiros CAD nativos (por exemplo `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) são recusados com uma mensagem que os identifica pelo nome: o CamCraft não tem um leitor para eles. A aplicação para computador tem uma linha **cadmpeg program** em **Settings > Tools and import** para um conversor de ficheiros nativos em STEP, mas ainda nenhum formato nativo é convertido através dele. Na versão para navegador, os mesmos ficheiros são recusados antes do início da importação.

**Correção.** Exporte novamente o modelo do seu programa CAD como STEP.

### `model exceeds the import limit`

**Significado.** O modelo tem mais facetas do que uma importação pode conter.

**Correção.** Exporte uma grelha mais grosseira ou um ficheiro STEP (na importação, é tesselado dentro de um limite de facetas).

### `imported mesh contains non-finite coordinates`

**Significado.** O ficheiro contém uma coordenada que não é um número, pelo que o modelo não é fiável.

**Correção.** Repare ou exporte novamente o modelo no programa CAD.

### `the STEP file states no length unit`

**Significado.** O ficheiro STEP não tem unidade de comprimento nos seus contextos de unidade. O CamCraft não lê o modelo numa unidade presumida, porque uma suposição errada torna a peça 25.4 vezes demasiado grande ou demasiado pequena.

**Correção.** Na aplicação para computador, escolha a unidade na pergunta **Length unit** que a importação apresenta. Um script ou um cliente MCP importa o ficheiro novamente com `units` definido como `"mm"` ou `"in"`. Para um porta-ferramentas ou um dispositivo de fixação da peça, exporte o ficheiro novamente com a unidade declarada. O CamCraft não guarda a resposta: a próxima importação do ficheiro, incluindo a importação que se segue a uma alteração num ficheiro ligado, volta a perguntar.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Significado.** Um ficheiro STEP declara mais do que uma unidade de comprimento, e estas divergem. O CamCraft recusa o ficheiro em vez de adivinhar a escala da sua peça.

**Correção.** Reexporte o ficheiro STEP com uma única unidade de comprimento. Um ficheiro em polegadas que chega 25.4 vezes demasiado pequeno ou demasiado grande foi exportado sem uma unidade declarada: verifique o tamanho na página do modelo e reexporte em milímetros.

### Uma grelha de maquinagem é recusada ou refeita

Uma grelha de maquinagem é a superfície que as verificações de gouge (invasão da peça) leem. Se o desvio medido em relação ao modelo exceder a tolerância pedida, o CamCraft tenta gerá-la mais uma vez com metade da corda, mantendo todas as verificações de aceitação, e regista a corda mais pequena no relatório da grelha. O desvio em faces spline e de revolução é medido por projeção ortogonal, e o limite calculado do desvio abrange a superfície entre os pontos de amostragem, e não apenas os pontos de amostragem. Uma grelha cujo limite calculado ainda exceda a tolerância é recusada, e a mensagem indica-a pelo nome. Reexporte um modelo com faces mais simples, ou aceite uma tolerância mais larga apenas se a peça o permitir.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Significado.** O modelo STEP foi triangulado de forma mais grosseira do que o máximo habitual para ficar dentro do limite de facetas, e a página do modelo indica-o.

**Correção.** Se precisar de verificações mais apertadas, aumente o **STEP facet budget** na página do modelo e importe novamente. Quando uma face atingiu o máximo de avaliações do refinamento, ou uma face curva não pôde ser medida, um limite maior não ajuda: exporte o modelo novamente ou importe um STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Significado.** As verificações de segurança da operação precisam de um modelo mais fino do que o importado, pelo que o pós-processamento é bloqueado em vez de ser aprovado sem avaliação. Uma forma relacionada termina em `imported too coarsely to verify; re-import with a larger STEP facet budget`. Duas outras formas indicam a causa: `imported too coarsely to verify because a face hit the refinement evaluation cap` e `imported too coarsely to verify because a curved face could not be measured`. A causa é mantida com o modelo ao longo de edições, do anular e do ficheiro de projeto.

**Correção.** Faça o que a mensagem diz. Para a forma geral, importe o modelo novamente com um **STEP facet budget** maior e depois gere novamente. Para o máximo de avaliações ou uma face curva não medida, um limite maior não ajuda: exporte o modelo novamente a partir do seu programa de CAD, ou importe um STL, e depois gere novamente.

## Torneamento

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Significado.** A uma operação de torneamento foi atribuída uma ferramenta que não é uma pastilha de torneamento. A mesma redação inicia as mensagens de Profile Rough, Profile Finish, Chamfering, Taper Turning e Multi-Pass Turning.

**Correção.** Escolha uma pastilha de torneamento no separador Geometry da operação.

### `the part's axis of revolution is not the lathe spindle: ...`

**Significado.** A peça está inclinada ou fora da linha de centro do fuso, pelo que, torneada tal como foi pós-processada, o corte produziria uma conicidade ou um excêntrico. A mensagem indica a inclinação e o desvio.

**Correção.** Alinhe o eixo da peça com o Z global e mova a deslocação do zero peça para o fuso, como diz a mensagem, e depois gere novamente.

### `a Plasma Profile operation cannot be posted through a lathe post` (também Probe)

**Significado.** Um pós-processador de torno roda a peça à velocidade da ferramenta; uma operação que não seja de torneamento seria escrita de forma errada. Uma mensagem que comece por `a <kind> operation would be posted on the work spindle` é a mesma recusa para uma operação de fresagem.

**Correção.** Pós-processe a operação com o pós-processador da respetiva máquina, faça o corte com ferramenta motorizada no eixo C quando a máquina tiver esse recurso, ou suprima a operação.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Significado.** A ferramenta da operação não é uma tocha.

**Correção.** Escolha uma ferramenta do tipo tocha; o diâmetro dela é a largura do corte.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Significado.** Uma operação de plasma não tem trajetória do utensílio, pelo que as verificações de ordem de corte e de largura do corte (kerf) não tinham nada para avaliar.

**Correção.** Selecione a operação, clique em **Generate** e depois pós-processe novamente.

### `the 3D stock sim does not run for plasma`

**Significado.** Não é uma falha: o relatório indica que uma tocha é avaliada pelas regras de plasma (ordem de corte, cruzamento da largura do corte (kerf) e semelhantes) e não pela simulação 3D da matéria-prima.

**Correção.** Nenhuma; se as regras de plasma recusarem o programa, o pós-processador indica o problema.

## Comunicar um problema ou pedir uma funcionalidade

Abra **Report an issue** na barra de estado, ao lado de **Debug info**. Introduza um título curto e depois escolha **Report a bug** ou **Request a feature**. O CamCraft abre no seu navegador uma issue do GitHub já preenchida. O título, as informações de diagnóstico e a etiqueta de erro ou de melhoria vêm preenchidos. Acrescente o que aconteceu e os passos que reproduzem o problema e depois submeta a issue no GitHub. Abrir o navegador não a submete por si.

O mesmo botão pede uma captura de ecrã de toda a janela da aplicação e copia-a para a área de transferência. Cole a imagem na descrição da issue do GitHub. A linha de estado confirma a cópia ou indica que não chegou nenhuma captura de ecrã. Verifique primeiro as issues abertas para evitar um duplicado. Se o CamCraft não conseguir ler de volta a imagem da janela, a linha de estado indica-o e não fica parada no passo de cópia. O relatório de texto completo é mantido.

## Definições de ligação do AI Chat

Abra **AI Chat** em **View > Panels**. Escolha um **Provider** e um **Model**. As versões para computador são compatíveis com Anthropic, OpenAI (modelos ChatGPT), Gemini e Ollama. Todas as predefinições locais do painel usam o Ollama. O painel não tem um campo para o endpoint. Para outros ambientes de execução e agentes externos, consulte o [guia de IA](../../automate/ai/). As chaves de nuvem são obtidas primeiro de `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` ou `GEMINI_API_KEY` e depois do porta-chaves do sistema operativo. Use **Set API key...** no painel para guardar uma chave no porta-chaves do sistema operativo; as chaves não são guardadas no projeto nem nas preferências.

**Offline only** (em **Settings > AI**) é memorizado entre execuções e permite apenas endpoints de loopback neste computador. Desative esta opção para usar um fornecedor de nuvem. Um endpoint HTTP simples (sem encriptação) que não seja local é recusado. Esta é uma breve indicação sobre a ligação; consulte o [guia de IA](../../automate/ai/) para ver todos os passos de configuração.

## Ainda não abordado

As recusas de eletroerosão a fio e por penetração ainda não estão nesta página. Se encontrar uma mensagem que não esteja aqui, [comunique o problema](https://github.com/NeoTech/Camcraft/issues) com o texto e, se puder, o ficheiro do projeto.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
