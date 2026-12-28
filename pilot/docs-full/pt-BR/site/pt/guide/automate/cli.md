+++
title = "Linha de comando"
description = "Processe projetos e scripts sem janela, ou envie chamadas MCP a uma janela em execução."
weight = 1
aliases = ["guide/cli/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

`camcraft-cli` normalmente é executado em modo headless: os mesmos comandos e a mesma verificação de liberação do pós-processamento da janela, sem interface gráfica. Com `--ui`, ele passa a controlar uma janela existente. Compile-o conforme mostrado em [Instalação](@/guide/getting-started/install.md) (uma compilação de depuração é `target/debug/camcraft-cli`; uma compilação de release é `target/release/camcraft-cli`). Os exemplos de saída headless abaixo foram executados com a compilação 0.18.0 deste repositório, a partir da raiz do repositório, e a saída está cortada onde indicado. As linhas de log (com data e hora) foram reduzidas à mensagem.

<a id="open-a-file-in-the-window"></a>

## Abrir um arquivo na janela

Use o executável para desktop `camcraft-ui` para abrir um arquivo pela linha de comando. Isso inicia uma nova janela; é algo separado da conexão `--ui` a uma janela existente, descrita abaixo.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

A janela aceita `.stl`, `.obj`, `.step`, `.stp`, projetos de design do Solidcraft nos formatos nativos `.sc` e `.solidcraft`, e projetos (`.cc` ou um arquivo `.camproj` mais antigo). Um modelo passa pelo comando normal de importação; um projeto passa pelo comando normal de abertura. O valor de uma opção não é tratado como caminho de arquivo.

Mais de um arquivo, uma extensão desconhecida ou um caminho que não é um arquivo são recusados, e uma mensagem (`open refused: ...`) cita pelo nome o que foi recusado. A janela ainda assim é iniciada com um projeto vazio. Isso não encaminha arquivos para uma janela já em execução. No macOS, passar o caminho ao binário funciona; os eventos de arquivo de `open -a` não são aceitos por essa via de argumentos de inicialização.

`camcraft-ui --read-only job.cc` abre o projeto somente para leitura. Use-o para um exemplo fornecido, um trabalho liberado ou uma cópia de referência em uma pasta compartilhada. Você pode fazer alterações. Save não grava por cima do arquivo aberto: ele abre Save As. Escolha um caminho diferente para gravar a sua própria cópia e continuar a editá-la. Escolher o arquivo aberto em Save As é recusado. A barra de título mostra **(read-only)** até você salvar em um arquivo diferente. Um arquivo de modelo é importado como de costume, porque uma importação cria um novo projeto. Um agente obtém o mesmo resultado com a ferramenta MCP `open_project` e `read_only: true`.

## Controlar uma janela em execução

Inicie o CamCraft primeiro. O modo `--ui` envia as mesmas [ferramentas MCP](@/guide/automate/mcp.md) para essa janela. Cada chamada é executada no próprio documento e no histórico de desfazer da janela: as alterações aparecem ali, e **Ctrl+Z** as desfaz. Ele nunca recorre a um documento headless separado.

Use estas formas de comando (não são saída capturada):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` lista os IDs de processo, as versões e os caminhos dos projetos abertos a partir dos arquivos de descoberta. Uma janela que foi encerrada por uma falha pode deixar um arquivo obsoleto. Com várias janelas, escolha uma com `--window` e o ID de processo dela ou o caminho do projeto aberto. `call` recebe o nome de uma ferramenta MCP e um objeto JSON opcional. Ele imprime a resposta da ferramenta. `mcp` faz a ponte entre a sessão MCP stdio de um agente e a janela; ele não inicia outro documento. `script` e `process` não aceitam `--ui`.

- Nenhuma janela em execução (ou apenas arquivos de link obsoletos ou não comprovados): saída 3, sem nada executado.
- Várias janelas sem uma seleção, ou argumentos inválidos: saída 2.
- Uma chamada de ferramenta recusada: saída 1.
- Uma janela ocupada com outro comando: saída 4. O link atende um cliente por vez. Enquanto um comando ativo (como um `generate` demorado) ou uma sessão `--ui mcp` aberta mantém o link, uma segunda conexão `call` ou `mcp` espera até 5 segundos pelo handshake, imprime `is busy with another call (nothing ran)` com o ID de processo e o projeto da janela (ou `an unsaved document`) e sai com 4. Espere a chamada ativa terminar e tente novamente, em vez de reiniciar a janela ou excluir arquivos de link.
- Uma chamada bem-sucedida: saída 0.

A descoberta usa a pasta local de link do usuário atual. Não compartilhe os arquivos dela: eles contêm o token de conexão. `CAMCRAFT_UI_LINK_DIR` substitui essa pasta. Uma janela iniciada com `CAMCRAFT_UI_LINK=off` não tem link.

## Ajuda e versão

Use `camcraft-cli help` para ver a lista de comandos, ou adicione `--help` a um comando para ler suas opções sem executá-lo. `camcraft-cli --ui --help` descreve o modo de janela ativa. A captura headless mais antiga abaixo mostra a tela de uso da versão 0.18.0, não a lista atual completa de comandos.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Gerar e pós-processar um projeto

`process` carrega um projeto (`.cc`, ou um `.camproj` mais antigo), gera suas trajetórias da ferramenta, executa as mesmas verificações que o Post e, com `-o`, grava o programa NC. Com `-o`, `--post-option <key=value>` substitui uma opção do script do pós-processador; repita-o para mais opções.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Sem `-o`, ele apenas gera e verifica, sem gravar nada (aqui também saída 0).

Escolha o pós-processador com `--cps`: um nome integrado (diferencia maiúsculas de minúsculas, conforme listado no erro abaixo) ou o caminho de um arquivo `.cps`.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Exportar um trabalho de simulação

Um trabalho de simulação é o que uma simulação precisa para uma preparação: a peça, a matéria-prima, a fixação da peça, as ferramentas e a trajetória da ferramenta planejada de cada operação. É um diretório `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` indica a preparação e é necessário quando o projeto tem mais de uma. O diretório deve ser novo ou estar vazio. As trajetórias da ferramenta devem estar geradas e atualizadas: `sim-job` não as gera. Saída: 0 gravado, 1 recusado, 2 erro de uso.

| Arquivo | Conteúdo |
|---|---|
| `setup.json` | o manifesto, a origem do deslocamento de ponto zero e, para um bloco ou cilindro, a matéria-prima analítica |
| `tools.json` | as ferramentas das operações: tipo, parte cortante, haste e porta-ferramenta, e o ângulo de ponta incluído de uma broca (`tip_angle_deg`) |
| `part.stl` | a peça, virada da forma como a preparação a fixa |
| `stock.stl` | a matéria-prima, quando ela não é um bloco alinhado aos eixos nem um cilindro em pé |
| `workholding/NN.stl` | os dispositivos de fixação da peça da preparação e a mesa da máquina |
| `plan/NN.cl` | a trajetória do centro da ferramenta de cada operação, na ordem do programa |

Todos os comprimentos estão em milímetros no sistema de coordenadas da preparação, inclusive as alturas Z das trajetórias planejadas. Uma coordenada de programa é uma coordenada da preparação menos a origem do deslocamento de ponto zero.

`sim-job` não grava nada e informa o motivo quando o trabalho não pode declarar a verdade: uma trajetória da ferramenta desatualizada ou ausente, falta de matéria-prima ou de peça, matéria-prima deixada por uma preparação anterior, uma ferramenta que não seja uma fresa de topo, esférica ou toroidal nem uma broca com ponta (uma broca de marcação, uma broca de fundo plano, um macho de roscar e as demais ferramentas para furos são recusados), uma operação de torno, chapa, fio, inclinada ou com eixo rotativo, um padrão pós-processado, ou um deslocamento de ponto zero rotacionado ou invertido. Um trabalho declara geometria e trajetórias. Ele não é prova de que o programa esteja livre de colisões.

<a id="run-a-script"></a>

## Executar um script

`script` executa um trabalho em JavaScript (um arquivo `.js` ou `.camscript`) por meio dos verbos `cam` (tipados em `assets/scripts/cam.d.ts`; um exemplo executável é `assets/scripts/example-batch.js`). Toda alteração no mundo do aplicativo passa pelos mesmos comandos que podem ser desfeitos, como na janela. `cam.log` grava no log, e a resposta do último verbo do script é impressa como JSON em stdout.

Importar um modelo e uma biblioteca de ferramentas (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` imprime cada argumento em sua própria linha.) `importTools` recebe o modo `"add"`, `"update"` ou `"replace"`, `holders` opcional, `format` opcional (`"auto"`, `"camtools"`, `"pathpilot"` ou `"hurco"`) e `units` opcional (`"mm"` ou `"inch"`). `exportTools` também aceita `format` e `units` opcionais (ou detecta `.csv` do PathPilot e `.TCM` da Hurco pela extensão do caminho). Uma exportação `.TCM` da Hurco recusa uma ferramenta cujo porta-ferramenta não informa o comprimento de referência (gauge length) (exporte uma ferramenta assim para `.camtools`). Leia [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md) antes de substituir uma biblioteca. Essa página explica os formatos compatíveis, os números de ferramenta e as recusas de importação. Exporte uma cópia antes de uma substituição quando precisar manter a biblioteca atual.

Gerar e pós-processar um projeto (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` sem caminho salva por cima do arquivo que `cam.load` abriu. Ele se recusa a salvar, e informa o nome do arquivo, quando esse arquivo no disco mudou depois do carregamento ou do último salvamento. Por exemplo, uma segunda janela do CamCraft, um `git pull` ou um colega em uma pasta compartilhada o gravou. Salve em um caminho diferente, ou substitua o arquivo com `cam.save(null, { overwrite: true })`.

## Códigos de saída

| Código | Significado | Observado |
|---|---|---|
| 0 | aprovado: a execução terminou e, para `process`, a verificação passou | todas as execuções acima |
| 1 | recusado ou com falha: um pós-processamento recusado, um arquivo ausente, um nome de pós-processador desconhecido, um erro de script | abaixo |
| 2 | erro de uso: comando ausente ou desconhecido, um argumento ausente, um arquivo de script ilegível, ou `--ui` com várias janelas e sem `--window` | abaixo |
| 3 | somente `--ui`: nenhuma janela em execução respondeu (ou os arquivos de link estão obsoletos ou não comprovados); nada foi executado | modo de janela ativa |
| 4 | somente `--ui`: a janela está ocupada com outra chamada; nada foi executado | modo de janela ativa |

As recusas são impressas em stderr, e um pós-processamento recusado não grava nenhum arquivo. Quando a barreira de verificação do programa ou um aviso recusa o pós-processamento, stdout também recebe uma linha JSON: `reason` (o texto em stderr) e `findings`. Cada constatação tem `op`, `move`, `kind`, `message` e `blocks_post`, como a ferramenta `verify` os fornece; um problema da barreira de verificação também tem `gate_kind`. `kind` é `null` para um texto do script do pós-processador. Uma recusa que tem apenas um texto, como as abaixo, não imprime nenhum JSON.

Com `-o`, a resposta JSON de `process` tem `post_findings`: os avisos do pós-processamento que foi gravado, os quais não impedem nada. Em um script de trabalho, `cam.post` os retorna como `findings`, e o erro de um `cam.post` recusado também tem `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

A linha sobre o argumento de `script` acima mostra o texto atual.

Em um script de shell, teste o código de saída, não o texto: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalar a skill de agente

`camcraft-cli --skill <folder|claude|copilot> install` grava uma skill de agente de IA que ensina esta linha de comando: os modos, os códigos de saída, exemplos e o texto completo da ajuda. `folder` grava `SKILL.md` na pasta indicada por `--dir`; `claude` grava `.claude/skills/camcraft-cli/SKILL.md` na pasta atual, ou na pasta pessoal com `--user`; `copilot` grava um arquivo `.github/instructions/camcraft-cli.instructions.md`. `--force` substitui um arquivo de skill que já esteja lá.

A instalação recusa um link simbólico na pasta que você indicar ou em qualquer ponto abaixo dela, incluindo um link quebrado e uma junção do Windows, mesmo com `--force`. O diagnóstico informa o caminho do link. Um link simbólico acima da pasta indicada é permitido, como `/tmp` no macOS. `--force` ainda substitui um arquivo comum.

## Verificar um programa pós-processado com camcraft-sim

`camcraft-sim` é um programa independente. `camcraft-sim check` lê de volta um arquivo de código G pós-processado e o avalia com base na matéria-prima, nas ferramentas, no arquivo da máquina e nos dispositivos de fixação da peça, sem uma janela. Seu código de saída é 0 quando cada verificação foi executada e passou (isso requer `--start`), 1 para entrada inválida, 2 quando uma verificação falhou (cada achado indica sua linha NC) e 3 quando uma verificação não foi avaliada.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` e cada `--fixture` recebem um bloco `x0,y0,z0,x1,y1,z1` em mm, no sistema de coordenadas do primeiro deslocamento de ponto zero do programa. `--tools` associa cada número de ferramenta ao seu diâmetro em mm, com palavras opcionais: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` e `holder=<diameter>x<length>`, por exemplo `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. A verificação do fuso reprova cada movimento de avanço, de arco ou de ciclo que corte a matéria-prima enquanto o fuso está parado (nenhum `M3` ou `M4` desde o início, desde um `M5` ou desde uma troca de ferramenta); com `--dialect haas`, um ciclo de rosqueamento com macho `G84` com uma rotação acima de zero liga o fuso por conta própria, de modo que seus movimentos são feitos com o fuso girando, e o fuso volta a ficar parado depois do ciclo (um `G84` sem palavra `S` ou com `S0`, e um `G74`, continuam contando como cortes com o fuso parado); `probe` marca um apalpador de toque, que não remove matéria-prima, e isenta essa ferramenta. Um movimento com o fuso parado que passa a uma distância de até cerca de duas células da grade da matéria-prima em relação ao material, sem um corte que essa grade consiga mostrar, é indicado como não avaliado. `--wcs G54=x,y,z` informa a posição de máquina de um deslocamento de ponto zero, um para cada deslocamento de G54 a G59. Uma verificação que precise da posição de máquina de um deslocamento que nenhum `--wcs` informe é indicada como não avaliada. A posição é o lugar do nariz do fuso quando ele está no ponto zero do deslocamento: a verificação soma o comprimento total de cada ferramenta (canelado, encabadouro e porta-ferramenta). Uma ferramenta sem `flute=` ou sem `holder=` é indicada como não avaliada no modelo da máquina e, quanto ao fim de curso do Z, quando a sua ponta não ultrapassa o fim de curso superior. Em um arquivo de máquina sem modelo URDF, cada linha em que G28, G30 ou G53 informa um Z é indicada como não avaliada: o arquivo não informa o fim de curso do carro Z. `--cell <mm>` define a célula da grade da matéria-prima; sem ele, a célula é determinada pela menor ferramenta. `--passive-m 10,11` (ou `M10,M11`) indica os códigos M da máquina que não movem nenhum eixo, como os de um grampo ou de uma porta: cada um é mantido e não move nada. Um código que o leitor já conhece (M0 a M9, M30, M88, M89) e M98 ou M99 são recusados.

**Mergulhos retos.** A verificação `entry` lê cada avanço reto para baixo, para dentro da matéria-prima. Ela reprova, indicando a linha NC, quando a ferramenta não tem aresta de corte no centro ou quando o furo é mais fundo que o canal. Informe a ferramenta com `center-cut` ou `no-center-cut` e com `flute=` em `--tools`, por exemplo `T1=10:flute=20:no-center-cut`; uma ferramenta `ball` não precisa de nenhuma palavra. Um mergulho de uma ferramenta que não informa esses dados é indicado como não avaliado. O mesmo vale para um mergulho em um fundo fino, uma borda ou uma parede que a grade da matéria-prima não consegue distinguir do vazio, quando a ferramenta não poderia fazê-lo; um `--cell` menor permite uma leitura mais precisa. Um mergulho com o eixo A indexado, ou depois de um corte feito com ele indexado, também não é avaliado.

Um avanço para baixo que não é reto é lido em um único caso: ele tem inclinação maior que 30 graus em relação à horizontal, e sua ferramenta informa `no-center-cut` ou nenhuma das duas palavras. Isso não é uma rampa para uma ferramenta assim, e não é um mergulho reto. Onde ele entra no material, ou passa perto demais dele para a grade da matéria-prima, é indicado como não avaliado, pela linha NC. Uma rampa de poucos graus e uma hélice G2 ou G3 não são lidas, e a linha PASS da verificação informa isso.

A verificação precisa conhecer a posição de onde parte um avanço ao longo de Z: X, Y e Z. Ela não conhece nenhuma das três antes do primeiro movimento sem `--start`, nem depois de um movimento G28, G30 ou G53 em um deslocamento de ponto zero sem `--wcs`. Um eixo volta a ser conhecido depois de uma linha G0 ou G1 em G90 que o informe, e a posição é conhecida quando os três são conhecidos. Um avanço ao longo de Z antes disso é indicado como não avaliado, pela linha NC; forneça `--wcs` e `--start`, ou informe X, Y e Z em avanços rápidos antes do mergulho. Um apalpador de toque (`probe`) que avança em linha reta para dentro do material também é indicado como não avaliado, e não precisa de nenhuma palavra `center-cut` ou `flute=`.

### Verificar com base em um trabalho de simulação

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Com `--job`, a matéria-prima, as ferramentas, os dispositivos de fixação da peça e o deslocamento de ponto zero vêm do trabalho de simulação de uma preparação, portanto `--stock`, `--tools` e `--fixture` são recusados. `--job` também aceita o próprio projeto `.cc` ou `.camproj`, com `--setup` quando o projeto tem várias preparações: o `camcraft-cli` que está na mesma pasta que `camcraft-sim` grava o trabalho em uma pasta temporária, que é removida.

A verificação recusa um programa que use um deslocamento de ponto zero diferente do usado pelo trabalho, ou `G10`, `G52` ou `G92`. Ela não avalia o que o trabalho não informa com exatidão, e avisa isso: uma matéria-prima fornecida como malha, uma ferramenta sem um porta-ferramenta completo e um trabalho sem dispositivos de fixação da peça ou com uma lista de dispositivos de fixação da peça incompleta (uma mesa da máquina sem modelo de dispositivo de fixação da peça é uma lista desse tipo). Um dispositivo de fixação da peça cuja malha não é fechada é avaliado como sua caixa delimitadora.

Uma broca corta com o cone da sua ponta, em cada avanço parcial (peck) do seu ciclo fixo. Um avanço rápido que sobe em linha reta considera a broca com esse cone, portanto o recuo para fora de um furo é considerado livre. Todos os outros avanços rápidos consideram o diâmetro total da broca até a ponta, por isso podem acusar material que a ponta não atingiria, por exemplo em um avanço rápido de volta para dentro de um furo já feito pela broca. Um fuso parado que apenas toca um furo feito pela broca não é avaliado. Uma ferramenta sem tipo declarado em `tools.json` é avaliada como uma fresa de topo, esférica ou toroidal, e uma nota a identifica.

A verificação `entry` também é executada em um trabalho. Uma broca do trabalho corta no seu centro. O trabalho não informa isso para uma ferramenta de outro tipo, portanto o mergulho reto dela no material é indicado como não avaliado.

Uma aprovação **não** afirma que o programa corresponde às trajetórias da ferramenta planejadas no trabalho, nem que ele poupa a peça: nenhuma das duas coisas é comparada.

A simulação headless mais antiga da matéria-prima de um CLFile agora é `camcraft-sim cl`. `camcraft-sim cl --help` e `camcraft-sim check --help` imprimem as opções de cada um.

**Dialetos.** `--dialect` é um de `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` ou `carvera`, ou `--post` o obtém de um pós-processador. Estas regras do leitor foram adicionadas:

- Um `P` em `G84` é o tempo de espera no fundo do furo rosqueado no dialeto FANUC (em milissegundos da unidade P do seu ciclo), no dialeto Tormach e no dialeto LinuxCNC (em segundos). O tempo de espera é modal ao longo da série de furos, como o tempo de espera dos outros ciclos, e o movimento de rosqueamento com macho não muda. Todos os outros dialetos continuam recusando `P` em `G84`, com indicação da linha. O nome `linuxcnc` antes correspondia ao leitor `rs274` simples. Assim, o dialeto LinuxCNC lê o ciclo de rosqueamento que `linuxcnc.cps` grava, e o dialeto Tormach lê de volta a saída de rosqueamento de `tormach.cps`.
- `G97` é lido nos dialetos LinuxCNC, Tormach e FANUC, nos quais `S` continua em rpm, e é recusado nos demais, com uma mensagem que o cita pelo nome. `G92.1` é lido nos dialetos RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG e Carvera e recusado nos dialetos FANUC e Haas. O leitor verifica `G92.1` em relação às outras palavras do grupo 0 e verifica também se um bloco tem duas palavras de modo do fuso. `G96`, `G92`, `G92.2` e `G92.3` são recusados, com uma mensagem que os cita pelo nome. No Carvera, palavras de eixo em um bloco de reset não causam nenhum movimento, e um bloco de reset com um código de movimento explícito é recusado. Portanto, o preâmbulo que o pós-processador LinuxCNC grava é lido de volta por inteiro.

**Um eixo A indexado.** `--indexed-a +X` (ou `-X` para o sentido invertido) declara que a máquina tem um eixo A em torno de X, que passa por Y0 Z0 do deslocamento de ponto zero, como fazem as operações de 4º eixo do CamCraft. Uma palavra A sozinha em um bloco (G0, G1 ou sem código de movimento) gira a peça e não move nenhum ponto da ferramenta; G91 soma ao índice. Um novo índice inicia uma nova seção. `--stock` declara a matéria-prima em A0. Os movimentos de corte em um índice A diferente de 0 são avaliados quanto à matéria-prima e à regra do porta-ferramenta no sistema de coordenadas da peça (uma ocorrência diz, por exemplo, "part frame, A90"), e quanto ao curso de X, Y e Z nas palavras do programa. Os dispositivos de fixação da peça e o modelo da máquina não são avaliados nesses movimentos, e uma seção indexada cujo deslocamento de ponto zero difere do da matéria-prima em Y ou Z é indicada como não avaliada na verificação da matéria-prima. É recusado, com indicação da linha, um bloco que tenha uma palavra A junto com X, Y ou Z, uma palavra de arco, uma troca de ferramenta, uma palavra de plano, de unidades ou de correção do raio da ferramenta, um arco ou um ciclo fixo em um índice diferente de 0, ou qualquer palavra B ou C.

**Um modelo de máquina URDF.** `--machine <file.mch>` lê o arquivo de máquina. Quando esse arquivo declara `kinematics.default.urdf`, o modelo da máquina é construído a partir do arquivo URDF, que é lido da pasta do arquivo `.mch`, e as suas malhas, da pasta do arquivo URDF. O carregador aceita elos (links) do tipo caixa, cilindro, esfera e malha STL ou OBJ, converte metros em mm e radianos em graus e posiciona o modelo pela letra do eixo. Um arquivo URDF ou uma malha ausente, ilegível ou inválido causa recusa com o código de saída 1 e nunca leva ao uso do modelo gerado como alternativa; um `.mch` sem `urdf` mantém o modelo gerado. A verificação de colisão entre as partes da própria máquina é executada sobre os corpos do URDF e avalia cada movimento como uma varredura, e uma ocorrência indica o primeiro ponto de contato. O `travel` do arquivo de máquina continua sendo o limite para o programa. Um movimento além do batente de uma articulação do URDF falha, com indicação da linha, como um limite mecânico, e nenhum valor é truncado para o limite. Um limite do URDF que diverge do arquivo de máquina gera uma nota.

## Servidor para agentes

`camcraft-cli mcp` inicia um servidor Model Context Protocol em stdio para um agente de IA; `--connect <host:port>` faz a ponte com uma janela em execução iniciada com `--mcp-port`. Ele não é abrangido pelos exemplos acima.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
