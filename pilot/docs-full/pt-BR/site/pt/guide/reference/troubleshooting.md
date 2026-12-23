+++
title = "Solução de problemas"
description = "Encontre a mensagem que você vê, saiba o que ela significa e como corrigir o problema."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Esta página está organizada pelo que você vê. Encontre a mensagem (ou o início dela; os trechos entre os sinais de menor e maior são preenchidos com a sua operação, ferramenta ou números), leia o que ela significa e depois siga a correção. Para as regras por trás das recusas, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

## O aplicativo não abre uma janela

### `no GPU adapter could render to this window`

**Significado.** O CamCraft desenha com a placa de vídeo, e nenhum dos adaptadores testados conseguiu apresentar a imagem na janela. Em seguida, a mensagem lista o que foi testado e o que foi ignorado.

**Causas.** Um driver de vídeo antigo ou ausente; uma área de trabalho remota ou máquina virtual sem GPU; um driver que funciona em apenas um backend gráfico.

**Correção.**
1. Atualize o driver de vídeo e inicie o aplicativo novamente.
2. Escolha um backend: inicie o CamCraft com `--gpu-backend dx12`, `metal`, `vulkan` ou `gl`, ou defina a variável de ambiente `CAMCRAFT_GPU_BACKEND` com um deles. A opção de linha de comando tem prioridade sobre a variável.
3. Se uma das placas for a errada, indique a que você quer com `--gpu <part of its name>` (ou `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Significado.** O backend que você pediu não é um dos quatro. O CamCraft o recusa, citando o nome, em vez de escolher outro sem avisar.

**Correção.** Corrija a grafia em `--gpu-backend` ou `CAMCRAFT_GPU_BACKEND`. Uma opção sem valor (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) é recusada da mesma forma: informe um valor.

## A área de trabalho trava ou reinicia quando o CamCraft abre (Linux, duas GPUs)

**Significado.** Você tem mais de uma placa de vídeo, e o CamCraft desenhou a janela em uma placa dedicada que não tem nenhum monitor conectado, enquanto seus monitores estão na outra placa (muitas vezes a integrada ao processador). Alguns ambientes de desktop Wayland não conseguem receber a imagem de uma placa que não controla nenhum monitor. Isso foi observado com o KDE Plasma 6.8 e uma placa Intel Arc em um computador de mesa: o ambiente de desktop registra `Vulkan device lost` no log e pode travar, o que fecha todas as janelas abertas. Outros programas na mesma placa fazem o mesmo, por exemplo `vkcube`; portanto, a causa é o ambiente de desktop e o driver de vídeo, não o CamCraft.

O log (`camcraft.log`) informa qual placa foi usada. Quando havia uma segunda placa disponível, ele também contém uma linha que começa com `gpu: drawing on the discrete`.

**Solução.** Escolha a placa na qual seus monitores estão conectados:
1. Inicie o CamCraft com `--gpu <part of its name>`, por exemplo `--gpu "UHD Graphics 630"`, ou defina `CAMCRAFT_GPU` com o mesmo texto. Os nomes estão nas linhas `gpu: seen` do log.
2. Ou execute-o pelo X11 em vez do Wayland, o que mantém a placa dedicada: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## A computação na GPU passa para a CPU

O log pode informar `uncaptured GPU error` ou `GPU compute device lost`. O dispositivo de computação compartilhado fica então desativado até o fim do processo. O CamCraft guarda o motivo da primeira falha, registra-o uma vez no log e usa o caminho pela CPU nos cálculos posteriores de corte da matéria-prima. Ele não fica recriando repetidamente o dispositivo de computação que falhou.

Para iniciar com a computação desativada, defina `CAMCRAFT_GPU_COMPUTE=off` antes de iniciar o CamCraft. Isso não seleciona o adaptador que desenha a janela. A passagem da computação para a CPU não recupera todas as falhas do driver de vídeo: se a janela não puder ser desenhada, use os passos de solução de problemas da janela descritos acima. O uso da CPU como alternativa não contorna a verificação nem comprova a segurança da máquina.

## Pós-processamento

Todas estas mensagens aparecem na janela **Post refused**; nada foi gravado no arquivo.

### `no operations to post`

**Significado.** O documento não tem nenhuma operação para gravar.

**Solução.** Adicione uma operação, depois gere-a e faça o pós-processamento novamente.

### `no operations to post: every operation is suppressed`

**Significado.** Há operações, mas todas estão desativadas, portanto o programa ficaria vazio.

**Solução.** Reative as operações que devem estar no programa.

### `<operation>: no toolpath yet - generate it first`

**Significado.** A operação nunca foi gerada, portanto não há nada para pós-processar.

**Solução.** Selecione a operação, clique em **Generate** e faça o pós-processamento novamente.

### `<operation>: inputs moved since generation - regenerate before posting`

**Significado.** A trajetória da ferramenta da operação está desatualizada. O modelo, a matéria-prima, a ferramenta, o deslocamento de ponto zero ou as configurações da própria operação mudaram depois que ela foi gerada. A página da operação mostra o mesmo estado como `Stale`, com o motivo.

**Solução.** Selecione a operação e clique em **Generate**. Para encontrar todas as operações desatualizadas, procure `Stale` nas páginas das operações. Uma ferramenta de mesmo nome carregada de um arquivo de biblioteca de ferramentas também deixa desatualizadas as operações que a usam: gere-as novamente.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Significado.** A ferramenta com a qual a operação foi criada foi excluída, não é mais uma ferramenta ou não pode fazer o corte deste tipo de operação (a mensagem informa o que a operação precisa). Gerar novamente não resolveria, por isso o pós-processamento é bloqueado, e a mensagem cita o nome do item.

**Solução.** Abra a operação, escolha uma ferramenta adequada na aba Geometry (ou adicione a ferramenta novamente) e clique outra vez em **Generate**.

### `<operation>: tool <n> is not in the library`

**Significado.** O número da ferramenta da operação não está na biblioteca de ferramentas do documento.

**Solução.** Adicione a ferramenta, ou escolha outra para a operação, e depois gere novamente.

### `post blocked - <operation>: <n> warning(s): ...`

**Significado.** As verificações da própria operação encontraram algo inseguro na trajetória da ferramenta. Os movimentos sinalizados são marcados na viewport. As entradas abaixo explicam os avisos comuns.

**Solução.** Leia os avisos, corrija a configuração ou a geometria que cada um indica e gere novamente.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Significado.** A simulação do programa inteiro encontrou material removido da peça, em um certo número de células da grade, com a maior profundidade e o local.

**Causas.** Um sobremetal a deixar pequeno demais ou negativo; uma ferramenta grande demais para um canto; matéria-prima ou modelo posicionados incorretamente um em relação ao outro; a trajetória da ferramenta de uma operação anterior que faz um corte na superfície de acabamento.

**Correção.**
1. Execute **Simulate** e **Deviate** para ver onde.
2. Corrija a operação que faz o corte nesse local (verifique o sobremetal a deixar, a ferramenta e as profundidades) e gere-a novamente.
3. Faça o pós-processamento novamente.

### `stock sim did not judge this program: ...`

**Significado.** A simulação da matéria-prima não conseguiu verificar o programa, portanto o CamCraft não pode afirmar que ele é seguro. Quando nenhuma outra verificação abrange as operações, o pós-processamento é recusado em vez de ser aprovado sem avaliação.

**Solução.** Leia o motivo após os dois-pontos. Os motivos típicos são a falta de matéria-prima (veja a entrada `no stock yet` abaixo) ou uma operação sem um resultado atualizado: defina a matéria-prima, gere novamente as operações citadas e faça o pós-processamento outra vez.

### `<operation> carries no generator-time verify verdict`

**Significado.** A trajetória da ferramenta da operação foi gerada sem a verificação de segurança que é executada na geração, portanto nada a avaliou.

**Solução.** Gere a operação novamente.

## Operações ficam desatualizadas após uma atualização

Uma nova versão pode corrigir um defeito em um gerador de trajetórias de ferramenta. Quando essa correção altera a trajetória da ferramenta, cada trajetória da ferramenta em cache que um projeto salvou antes da correção aparece uma vez como desatualizada. Gere essas operações novamente antes de fazer o pós-processamento. Assim, um movimento antigo errado nunca poderá ser pós-processado sem aviso.

## Avisos de verificação (colisões)

Eles aparecem na página da operação e na viewport, e bloqueiam o pós-processamento.

### `shank/holder at move <n> collides with the uncut stock` (ou `... the part or an island`)

**Significado.** A haste da ferramenta ou o porta-ferramenta atinge o material nesse movimento: a ferramenta é curta demais para a profundidade, ou o porta-ferramenta é largo demais para o espaço.

**Solução.** Use uma ferramenta mais longa ou com mais balanço (**Tools**, o porta-ferramenta e o comprimento da ferramenta), um porta-ferramenta mais fino ou um incremento de profundidade menor, e gere novamente.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Significado.** O porta-ferramenta chega a uma distância da peça ou da matéria-prima não usinada menor que a sua distância de segurança.

**Solução.** A mesma acima: mais balanço ou um porta-ferramenta menor.

A simulação NC de um programa externo (um programa que o CamCraft não gerou) também considera a ferramenta como ela está instalada: o balanço, o pescoço desenhado e o corpo do porta-ferramenta, avaliados em relação à peça, e não um cilindro simples. Assim, um colar do porta-ferramenta que atinge a peça em um programa desse tipo é relatado pela simulação como uma ocorrência do corpo, e não é aprovado sem aviso.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Significado.** Um movimento rápido passaria através da matéria-prima em vez de acima dela. O movimento está abaixo do plano de segurança, ou está no plano de segurança e o próprio plano está dentro da matéria-prima. No segundo caso, a operação também traz a nota `Clearance in stock: ...` com as alturas.

**Solução.** Aumente a altura de segurança na aba Heights da operação até o topo da matéria-prima ou acima dele, e gere novamente. O faceamento da matéria-prima em uma operação anterior não corrige um plano de segurança que está dentro da matéria-prima: o primeiro movimento da operação ainda precisa passar livre da matéria-prima como ela era no início (veja abaixo a entrada sobre o primeiro avanço rápido).

A simulação NC de um programa pós-processado ou externo faz o corte da matéria-prima na ordem do programa e avalia cada avanço rápido em relação à matéria-prima que os movimentos anteriores deixam; assim, um avanço rápido em matéria-prima que ainda não passou pelo corte também é detectado ali. Um avanço rápido que a verificação não conseguiu alcançar dentro do seu limite de processamento aparece como "rapid move <n> was not judged (station budget spent)". Isso não significa aprovação.

### `tool meets the part on rapid move <n>`

**Significado.** A ferramenta, a haste ou o porta-ferramenta toca a peça acabada em um movimento rápido. O movimento pode ser uma subida ou uma descida, não apenas um deslocamento lateral. Esta não é a mensagem sobre a matéria-prima acima: o plano de segurança pode estar correto. Os diagnósticos mostram os avanços rápidos que atingem a peça em um grupo próprio, separado dos avanços rápidos que atingem a matéria-prima, cada um com o número do movimento. O `verify` do MCP informa o tipo `rapid_in_part`. Essa ocorrência bloqueia o pós-processamento.

**Solução.** Selecione na viewport o movimento citado. Afaste da peça a entrada ou a ligação, aumente a altura de retração ou de segurança, ou use um conjunto de ferramenta mais curto ou mais fino. Depois, gere novamente.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Significado.** Após uma troca de ferramenta, a máquina não sabe onde a ferramenta está sobre a mesa da máquina. Primeiro ela sobe ou desce até a altura de segurança e depois se desloca lateralmente até o início da operação nessa altura. Esse movimento pode passar sobre qualquer parte da matéria-prima ou sobre qualquer dispositivo de fixação da peça. (O pós-processador Haas, em vez disso, sobe até a altura segura da máquina quando o arquivo da máquina a informa, e desce no início da operação. A verificação é a mesma.) Aqui, a altura de segurança `Z<h>` está abaixo do topo da matéria-prima ou de um dispositivo de fixação da peça (`Z<t>`), portanto o movimento poderia colidir com ele. A verificação considera toda a matéria-prima como ela era no início e todos os dispositivos de fixação da peça na preparação, onde quer que estejam, porque o local de onde a ferramenta vem não é conhecido. Em uma operação inclinada (3+2), as alturas são medidas ao longo da ferramenta inclinada, a partir da origem do plano inclinado.

**Solução.** Aumente a altura de segurança na aba Heights da operação para acima de `Z<t>` e gere novamente. Isso também vale para uma operação em um bolsão cujo corte uma operação anterior já fez: a altura de segurança dela ainda precisa ficar acima do topo da matéria-prima como ela era no início e do topo de cada dispositivo de fixação da peça.

O pós-processamento e **Verify** refazem essa verificação em relação aos dispositivos de fixação da peça e à matéria-prima como estão agora, sem regenerar. Um dispositivo de fixação da peça que você adicionar ou elevar depois de Generate é detectado no pós-processamento, e um dispositivo de fixação da peça que você afastar do primeiro movimento deixa de bloqueá-lo. Quando essa nova leitura não pode ser concluída, ou não consegue avaliar a mesa da máquina, os veredictos do último Generate permanecem, e a linha do pós-processamento informa isso. A página da operação mostra o veredicto do último Generate até que a operação seja gerada novamente.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Significado.** A mesma verificação do item acima, em uma operação inclinada (3+2). As alturas são medidas ao longo da ferramenta inclinada. `<h>` é a altura da distância de segurança conforme definida na operação, e `<t>` é o canto mais alto da matéria-prima ou de um dispositivo de fixação da peça, medido da mesma forma. O canto mais alto fica no lado que a inclinação levanta, portanto pode ficar mais alto que o topo da matéria-prima quando ela está na posição vertical.

**Correção.** Aumente a altura da distância de segurança na aba Heights da operação em pelo menos `<d>` mm e regenere.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Significado.** A ferramenta, o porta-ferramenta ou um avanço rápido atinge uma morsa, um grampo ou outro dispositivo de fixação da peça na preparação. A verificação usa a ferramenta como está instalada: o balanço, o pescoço desenhado e o corpo do porta-ferramenta. A simulação NC de um programa pós-processado avalia a mesma forma instalada em relação aos dispositivos de fixação da peça.

**Correção.** Mova ou redimensione o dispositivo de fixação da peça na página Fixtures da preparação, ou altere a operação para que ela se mantenha afastada (uma ferramenta mais longa, outra aproximação), e regenere.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Significado.** A preparação tem elementos de fixação da peça, e a verificação dos dispositivos de fixação da peça foi executada sem a carcaça do fuso, porque o arquivo da máquina não informa o tamanho dela (ou nenhuma máquina está montada: nesse caso, a linha diz "no machine is mounted" (nenhuma máquina está montada)). A ferramenta, a haste e o porta-ferramenta foram verificados. O CamCraft nunca presume um tamanho de carcaça. O relatório de verificação e a simulação NC exibem essa linha. É uma linha "not judged" (não avaliado), não uma aprovação.

**Correção.** Informe o diâmetro e o comprimento do corpo do fuso no cabeçote da máquina (`body_diameter` e `body_length` no arquivo `.mch`), ou monte uma máquina que os informe, e verifique novamente. Até lá, verifique na máquina a distância de segurança entre a carcaça do fuso e os elementos de fixação da peça.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Significado.** A preparação tem elementos de fixação da peça, e o arquivo da máquina informa apenas o nariz do fuso (`body_nose_only: true`). A verificação dos dispositivos de fixação da peça avaliou a ferramenta, a haste, o porta-ferramenta e o nariz, mas não o cabeçote do fuso, mais largo, acima do nariz. Os arquivos da Tormach PCNC 770 e PCNC 1100 exibem essa linha: a Tormach publica o tamanho do nariz, mas não a forma completa do cabeçote. É uma linha "not judged" (não avaliado), não uma aprovação.

**Correção.** Verifique na máquina a distância de segurança entre o cabeçote do fuso e os elementos altos de fixação da peça. Se você conhece a forma do seu cabeçote, informe na sua própria cópia do arquivo da máquina um corpo que o contenha e remova `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Significado.** O verificador Envelope verificou, em relação ao sólido do modelo, se há sobrecortes nos movimentos de corte retos e com ferramenta na vertical de fresas de topo reto ou toroidais (movimentos em arco ou inclinados são reprovados por precaução como sobrecortes), mas não mediu o sobremetal remanescente para essas fresas. Ele o mede para uma operação 3D Finish Waterline na profundidade de corte informada nela; mesmo assim, você ainda vê este aviso nesse caso quando o modelo tem mais faces do que a verificação amostra, ou uma face voltada para baixo dentro dos níveis. O `verify` do MCP informa isso como o tipo `rest_unjudged`.

**Correção.** Como o sobremetal remanescente não medido nunca é tratado como zero, este aviso bloqueia o pós-processamento. Use uma fresa esférica nas operações de acabamento Envelope, ou verifique o modo da operação e o tipo de ferramenta antes de pós-processar.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Significado.** Uma operação 3D Finish Waterline com uma fresa de topo reto ou toroidal deixa sobremetal que a fresa não consegue alcançar: posicionada para tocar o modelo ali, ela faria um corte em uma face vizinha. A causa usual é um canto interno com raio menor que o da ferramenta. O número é o maior sobremetal deixado, medido a partir dos cortes desta operação. O `verify` do MCP informa isso como o tipo `rest_unformed`.

**Correção.** O aviso bloqueia o pós-processamento, mesmo quando uma operação posterior usinaria o canto. Use uma ferramenta cujo raio não seja maior que o do canto.

## Limites da máquina

### `machine <name>: <n> limit problem(s): ...`

**Significado.** O programa exige mais do que a máquina montada informa que pode fazer. Cada problema é identificado pelo nome. Dois que você verá com frequência:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (ou `below`): a velocidade de rotação do fuso está fora da faixa da máquina.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: um movimento ultrapassa o fim de um eixo.

**Causas.** O programa realmente está fora da faixa da máquina, ou o número no arquivo da máquina está errado.

**Correção.**
1. Para rpm, altere a velocidade de rotação do fuso da operação (ou a da ferramenta).
2. Para um curso, mova o deslocamento de ponto zero ou a peça de modo que o movimento fique dentro do curso, ou escolha outra máquina.
3. Se o número no arquivo da máquina estiver errado, corrija-o no editor de máquinas, consultando o manual da máquina.

## Matéria-prima, preparações e dispositivos de fixação da peça

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Significado.** A operação precisa de uma matéria-prima para os cálculos, e a preparação não tem nenhuma.

**Correção.** Vá até Setup > Stock e defina a matéria-prima (consulte [Preparações](@/guide/set-up/setups.md)); depois gere novamente. A caixa de diálogo da morsa diz o mesmo com outras palavras: uma morsa prende a matéria-prima, não o modelo importado.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Significado.** A morsa e a matéria-prima se sobrepõem, por isso a morsa não pode ser posicionada.

**Correção.** Afaste a morsa da matéria-prima (ou corrija o tamanho ou a posição da matéria-prima na página Stock) e posicione-a novamente.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Significado.** Uma operação 2D Pocket, 2D Adaptive ou 2D Offset com origem na matéria-prima, em torno do material mantido da peça, não consegue posicionar a fresa em nenhum lugar da tira de matéria-prima depois de aplicados os controles de área e o sobremetal a deixar. Em uma faixa retangular entre matéria-prima e peça, a mensagem inclui `(minimum side width <w>)`; faixas curvas, côncavas ou com várias ilhas omitem essa largura. Todos os comprimentos estão nas unidades do documento.

**Correção.** Use uma ferramenta menor, aumente a margem da matéria-prima em Setup > Stock, reduza o sobremetal a deixar ou, em vez disso, faça o corte da parte externa da peça com um **2D Contour**.

## Ferramentas

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Significado.** Uma ferramenta de torno não tem orientação da pastilha, por isso o CamCraft não consegue saber qual canto é referenciado por toque.

**Correção.** Abra a ferramenta no editor de ferramentas e defina a orientação de torno dela com o número de 1 a 9 que corresponde à pastilha.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Significado.** O porta-ferramenta que você desenhou, importou ou escolheu na biblioteca não foi aceito. O motivo vem em seguida. Para um porta-ferramenta da biblioteca, pode ser `a Ø<d> mm shank does not fit - the holder takes <sizes>` ou `there is no holder '<name>' in the holder library`; para um corpo de ferramenta, `the tool body reaches into the flutes`.

**Correção.** Escolha um porta-ferramenta que aceite a haste da ferramenta, ou corrija o perfil para que ele comece na extremidade da haste, e aplique-o novamente. A ferramenta mantém o cilindro do porta-ferramenta até que um perfil seja aceito.

## O programa não é gravado

### `cannot write <path>: <reason>`

**Significado.** Não foi possível salvar o programa NC no local que você escolheu. Nada foi pós-processado.

**Causas.** A pasta não existe ou é somente leitura, o arquivo está aberto em outro programa ou o disco está cheio.

**Correção.** Feche o arquivo no outro lugar onde está aberto, escolha uma pasta na qual você possa gravar e pós-processe novamente.

### `<operation>: no post resolved for its setup`

**Significado.** A preparação da operação não tem pós-processador.

**Correção.** Abra a página Post da preparação e escolha um pós-processador integrado, ou carregue um script de pós-processador `.cps` com **Load post (.cps)**.

## Importação de um modelo

### `file is empty`

**Significado.** O arquivo que você escolheu não tem conteúdo.

**Correção.** Exporte novamente o modelo a partir do seu programa CAD e importe o novo arquivo.

### `corrupt STL: <reason>` (também `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Significado.** Não foi possível ler o arquivo no formato que a extensão dele indica. O motivo após os dois-pontos informa onde houve a falha. Nada foi importado.

**Causas.** Um arquivo truncado por uma cópia ou um download que falhou; um arquivo renomeado para outra extensão; uma exportação que gravou algo que não é um modelo.

**Correção.** Exporte novamente a partir do programa CAD e verifique se o arquivo abre nele.

### `STEP model not meshed: <reason>`

**Significado.** O arquivo STEP foi lido, mas o CamCraft não conseguiu criar uma malha de um corpo que permaneça dentro da tolerância de importação. O motivo informa o nome do corpo e o que impediu a geração da malha. Nada foi importado: uma malha fora da tolerância nunca é usada para uma trajetória da ferramenta.

**Causas.** Na maioria das vezes, é um limite do gerador de malha, não um defeito no arquivo. Por exemplo, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` informa que o gerador de malha parou de refinar a face 0 enquanto os triângulos dela ainda estavam a 0.27 mm da superfície, e a importação precisa de 0.005 mm. Outros motivos indicam um corpo grande demais para a tolerância, ou uma malha que não se fecha.

**Correção.** Para uma face ou uma aresta que ficou `capped`, exporte novamente essa superfície ou curva em uma forma mais simples (por exemplo, como uma B-spline de grau 3), ou importe um STL da peça. Para os outros motivos, exporte novamente o modelo ou importe um STL.

### Subdivisão de curva STEP recusada

**Significado.** Uma aresta ou curva de varredura é descontínua, produz pontos não finitos ou excede o limite estabelecido de avaliações. A mensagem informa o nome da aresta e da casca, ou da face de varredura. O CamCraft interrompe essa importação em vez de gastar um tempo ilimitado subdividindo-a.

**Correção.** Repare ou exporte novamente a geometria de origem. Um nó de junção de uma B-spline pode ser válido; um salto real não pode ser tornado seguro por uma tolerância grosseira.

Uma casca que lista a mesma face mais de uma vez é recusada quando a casca é lida, antes que qualquer face receba uma malha. A mensagem identifica a face, por exemplo "face #53 is used twice" (a face é usada duas vezes). Corrija o modelo de origem; não aumente uma tolerância para contornar o problema.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Significado.** É um aviso, não uma recusa. Um modelo de superfícies (uma folha, não um sólido fechado) tem duas faces cujas arestas abertas correm lado a lado, mas não estão unidas: há uma fresta dentro da folha. O aviso cita cada par de faces uma vez (os oito primeiros, depois "and N more" (e mais N)) e a maior folga. A folha é importada como antes. Para uma folha muito grande, aparece em vez disso "the free edges of the sheet were not checked for gaps between its faces" (as arestas livres da folha não foram verificadas quanto a folgas entre suas faces).

**Correção.** Se a fresta for importante para a trajetória da ferramenta, costure ou una essas faces no programa de CAD e importe o arquivo novamente.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Significado.** Não foi possível gerar uma malha fechada de um sólido, e o CamCraft não conseguiu identificar as faces que permanecem abertas. Ele recusa a importação em vez de fornecer um modelo com um buraco que nenhuma mensagem indica.

**Correção.** Repare ou reexporte o sólido no programa de CAD.

### Importação STEP recusada por um vértice afastado de suas arestas

**Significado.** Após a correção automática, o sólido ainda tem uma folga entre extremidades maior que o limite de importação. O limite é de 0.001 mm quando o arquivo não declara nenhuma tolerância; um arquivo que declara uma recebe essa tolerância, dentro de 0.001 a 0.01 mm. A recusa informa o limite usado e fornece a folga e as coordenadas, em milímetros, do vértice com a pior folga, por exemplo `vertex (40.000000, 40.000000, 60.500000) mm`, para que você possa encontrá-lo no programa de CAD.

**Correção.** Repare ou reexporte o modelo nesse vértice.

Alguns arquivos são lidos com menos problemas que antes. Um sólido não é mais recusado quando o kernel termina uma curva construída sobre uma face a um erro de arredondamento antes da aresta dessa face (uma aresta elíptica do Fusion em um raio de canto). Um arquivo cujas arestas curvas ficam fora de suas superfícies e que declara uma tolerância pode receber uma nova tentativa de geração de malha com uma tolerância mais grosseira que a solicitada, até onde as folgas de suas arestas permitirem. Esse modelo tem fidelidade reduzida, e as verificações o tratam como tal; um arquivo para o qual nem assim é possível gerar a malha é recusado, e a mensagem informa a tolerância solicitada. O cancelamento de uma leitura STEP agora também interrompe o processo durante a construção das curvas de uma face com muitas arestas.

### o modelo '<model>' foi `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Significado.** O modelo foi carregado para inspeção, mas uma casca STEP fechada tem paredes ausentes após a geração da malha. A página do modelo e o status da importação identificam o buraco. Toda operação sobre o modelo é recusada no pós-processamento, porque nenhuma verificação de invasão da peça (gouge) em relação a ele é confiável.

**Correção.** Reexporte o modelo ou importe um STL íntegro. Um limite de facetas maior resolve superfícies grosseiras, não essas paredes ausentes. As importações de corpos de ferramenta e de dispositivos de fixação da peça continuam recusando essas cascas em vez de carregá-las incompletas.

### `unsupported file type: <ext>`

**Significado.** O CamCraft lê arquivos STEP, STL e OBJ; esta extensão não é de nenhum deles.

**Correção.** Exporte o modelo como STEP (a melhor opção, pois mantém as superfícies exatas), STL ou OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Significado.** Os arquivos IGES (`.iges`, `.igs`) e os arquivos CAD nativos (por exemplo `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) são recusados com uma mensagem que os identifica pelo nome: o CamCraft não tem um leitor para eles. O aplicativo para desktop tem uma linha **cadmpeg program** em **Settings > Tools and import** para um conversor de arquivos nativos em STEP, mas nenhum formato nativo é convertido por meio dele ainda. Na versão para navegador, os mesmos arquivos são recusados antes do início da importação.

**Correção.** Reexporte o modelo do seu programa de CAD como STEP.

### `model exceeds the import limit`

**Significado.** O modelo tem mais facetas do que uma importação pode conter.

**Correção.** Exporte uma malha mais grosseira ou um arquivo STEP (na importação, ele é tesselado dentro de um limite de facetas).

### `imported mesh contains non-finite coordinates`

**Significado.** O arquivo contém uma coordenada que não é um número, portanto o modelo não é confiável.

**Correção.** Repare ou reexporte o modelo no programa de CAD.

### `the STEP file states no length unit`

**Significado.** O arquivo STEP não tem unidade de comprimento em seus contextos de unidade. O CamCraft não lê o modelo em uma unidade presumida, porque uma suposição errada torna a peça 25.4 vezes grande demais ou pequena demais.

**Correção.** No aplicativo para desktop, escolha a unidade na pergunta **Length unit** que a importação exibe. Um script ou um cliente MCP importa o arquivo novamente com `units` definido como `"mm"` ou `"in"`. Para um porta-ferramenta ou um dispositivo de fixação da peça, exporte o arquivo novamente com a unidade declarada. O CamCraft não guarda a resposta: a próxima importação do arquivo, inclusive a importação que ocorre após uma alteração em um arquivo vinculado, pergunta novamente.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Significado.** Um arquivo STEP declara mais de uma unidade de comprimento, e elas divergem. O CamCraft recusa o arquivo em vez de adivinhar a escala da sua peça.

**Correção.** Reexporte o arquivo STEP com uma única unidade de comprimento. Um arquivo em polegadas que chega 25.4 vezes pequeno demais ou grande demais foi exportado sem uma unidade declarada: verifique o tamanho na página do modelo e reexporte em milímetros.

### Uma malha de usinagem é recusada ou refeita

Uma malha de usinagem é a superfície que as verificações de invasão da peça (gouge) leem. Se o desvio medido em relação ao modelo exceder a tolerância solicitada, o CamCraft tenta gerá-la mais uma vez com a metade da corda, mantendo todas as verificações de aceitação, e registra a corda menor no relatório da malha. O desvio em faces spline e de revolução é medido por projeção ortogonal, e o limite calculado do desvio abrange a superfície entre os pontos de amostragem, não apenas os pontos de amostragem. Uma malha cujo limite calculado ainda excede a tolerância é recusada, e a mensagem a identifica pelo nome. Reexporte um modelo com faces mais simples ou aceite uma tolerância mais folgada somente se a peça permitir.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Significado.** O modelo STEP foi tesselado de forma mais grosseira que o teto usual para ficar dentro do limite de facetas, e a página do modelo informa isso.

**Correção.** Se precisar de verificações mais rigorosas, aumente o **STEP facet budget** na página do modelo e importe novamente. Quando uma face atingiu o teto de avaliações do refinamento, ou uma face curva não pôde ser medida, um limite maior não ajuda: exporte o modelo novamente ou importe um STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Significado.** As verificações de segurança da operação precisam de um modelo mais fino que o importado, por isso o pós-processamento é bloqueado em vez de ser aprovado sem avaliação. Uma forma relacionada termina em `imported too coarsely to verify; re-import with a larger STEP facet budget`. Duas outras formas informam a causa: `imported too coarsely to verify because a face hit the refinement evaluation cap` e `imported too coarsely to verify because a curved face could not be measured`. A causa é mantida com o modelo através de edições, do desfazer e do arquivo de projeto.

**Correção.** Faça o que a mensagem diz. Para a forma geral, importe o modelo novamente com um **STEP facet budget** maior e depois gere novamente. Para o teto de avaliações ou uma face curva não medida, um limite maior não ajuda: exporte o modelo novamente do seu programa de CAD ou importe um STL e depois gere novamente.

## Torneamento

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Significado.** Uma operação de torneamento recebeu uma ferramenta que não é uma pastilha de torneamento. A mesma redação inicia as mensagens de Profile Rough, Profile Finish, Chamfering, Taper Turning e Multi-Pass Turning.

**Correção.** Escolha uma pastilha de torneamento na aba Geometry da operação.

### `the part's axis of revolution is not the lathe spindle: ...`

**Significado.** A peça está inclinada ou fora da linha de centro do fuso, de modo que, torneada conforme pós-processada, o corte produziria uma conicidade ou um excêntrico. A mensagem informa a inclinação e o deslocamento.

**Correção.** Alinhe o eixo da peça com o Z global e mova o deslocamento de ponto zero para o fuso, como diz a mensagem, e depois gere novamente.

### `a Plasma Profile operation cannot be posted through a lathe post` (também Probe)

**Significado.** Um pós-processador de torno gira a peça na rotação da ferramenta; uma operação que não é de torneamento seria escrita de forma errada. Uma mensagem que começa com `a <kind> operation would be posted on the work spindle` é a mesma recusa para uma operação de fresagem.

**Correção.** Pós-processe a operação com o pós-processador da própria máquina dela, faça o corte com ferramenta acionada no eixo C quando a máquina tiver esse recurso, ou suprima a operação.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Significado.** A ferramenta da operação não é uma tocha.

**Correção.** Escolha uma ferramenta do tipo tocha; o diâmetro dela é a largura do corte.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Significado.** Uma operação de plasma não tem trajetória da ferramenta, portanto as verificações de ordem de corte e de largura do corte (kerf) não tinham nada para avaliar.

**Correção.** Selecione a operação, clique em **Generate** e depois pós-processe novamente.

### `the 3D stock sim does not run for plasma`

**Significado.** Não é uma falha: o relatório informa que uma tocha é avaliada pelas regras de plasma (ordem de corte, cruzamento da largura do corte (kerf) e similares) e não pela simulação 3D do material bruto.

**Correção.** Nenhuma; se as regras de plasma recusarem o programa, o pós-processador informa o problema.

## Relatar um problema ou solicitar um recurso

Abra **Report an issue** na barra de status, ao lado de **Debug info**. Digite um título curto e depois escolha **Report a bug** ou **Request a feature**. O CamCraft abre no seu navegador uma issue do GitHub já preenchida. O título, as informações de diagnóstico e a etiqueta de bug ou de melhoria vêm preenchidos. Acrescente o que aconteceu e os passos que reproduzem o problema e depois envie a issue no GitHub. Abrir o navegador não a envia por você.

O mesmo botão solicita uma captura de tela de toda a janela do aplicativo e a copia para a área de transferência. Cole a imagem na descrição da issue do GitHub. A linha de status confirma a cópia ou informa que nenhuma captura de tela chegou. Verifique primeiro as issues abertas para evitar uma duplicata. Se o CamCraft não conseguir ler de volta a imagem da janela, a linha de status informa isso e não permanece na etapa de cópia. O relatório de texto completo é mantido.

## Configurações de conexão do AI Chat

Abra **AI Chat** em **View > Panels**. Escolha um **Provider** e um **Model**. As versões para desktop são compatíveis com Anthropic, OpenAI (modelos ChatGPT), Gemini e Ollama. Todas as predefinições locais do painel usam Ollama. O painel não tem um campo para o endpoint. Para outros ambientes de execução e agentes externos, consulte o [guia de IA](../../automate/ai/). As chaves de nuvem vêm primeiro de `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` ou `GEMINI_API_KEY` e depois do chaveiro do sistema operacional. Use **Set API key...** no painel para salvar uma chave no chaveiro do sistema operacional; as chaves não são salvas no projeto nem nas preferências.

**Offline only** (em **Settings > AI**) é lembrado entre as execuções e permite apenas endpoints de loopback neste computador. Desative essa opção para usar um provedor de nuvem. Um endpoint HTTP sem criptografia que não seja local é recusado. Esta é uma breve indicação sobre a conexão; consulte o [guia de IA](../../automate/ai/) para ver todas as etapas de configuração.

## Ainda não abordado

As recusas de eletroerosão a fio e por penetração ainda não estão nesta página. Se você encontrar uma mensagem que não esteja aqui, [relate o problema](https://github.com/NeoTech/Camcraft/issues) com o texto e, se puder, o arquivo do projeto.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
