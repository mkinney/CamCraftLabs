+++
title = "Linha de comandos"
description = "Processe projetos e scripts sem janela, ou envie chamadas MCP a uma janela em execução."
weight = 1
aliases = ["guide/cli/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

`camcraft-cli` é normalmente executado em modo headless: os mesmos comandos e a mesma verificação de libertação do pós-processamento da janela, sem interface gráfica. Com `--ui`, passa antes a controlar uma janela existente. Compile-o conforme indicado em [Instalação](@/guide/getting-started/install.md) (uma compilação de depuração é `target/debug/camcraft-cli`; uma compilação de release é `target/release/camcraft-cli`). Os exemplos de saída headless abaixo foram executados com a compilação 0.18.0 deste repositório, a partir da raiz do repositório, e a saída está cortada onde indicado. As linhas de registo (com data e hora) foram reduzidas à mensagem.

<a id="open-a-file-in-the-window"></a>

## Abrir um ficheiro na janela

Use o executável para computador `camcraft-ui` para abrir um ficheiro a partir da linha de comandos. Isto inicia uma nova janela; é algo separado da ligação `--ui` a uma janela existente, descrita abaixo.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

A janela aceita `.stl`, `.obj`, `.step`, `.stp`, projetos de design do Solidcraft nos formatos nativos `.sc` e `.solidcraft`, e projetos (`.cc` ou um ficheiro `.camproj` mais antigo). Um modelo passa pelo comando normal de importação; um projeto passa pelo comando normal de abertura. O valor de uma opção não é tratado como caminho de ficheiro.

Mais do que um ficheiro, uma extensão desconhecida ou um caminho que não é um ficheiro são recusados, e uma mensagem (`open refused: ...`) indica pelo nome o que foi recusado. A janela é iniciada mesmo assim com um projeto vazio. Isto não encaminha ficheiros para uma janela já em execução. No macOS, passar o caminho ao binário funciona; os eventos de ficheiro de `open -a` não são suportados por esta via de argumentos de arranque.

`camcraft-ui --read-only job.cc` abre o projeto só para leitura. Use-o para um exemplo fornecido, um trabalho libertado ou uma cópia de referência numa pasta partilhada. Pode fazer alterações. Save não grava por cima do ficheiro aberto: abre Save As. Escolha um caminho diferente para gravar a sua própria cópia e continuar a editá-la. Escolher o ficheiro aberto em Save As é recusado. A barra de título mostra **(read-only)** até guardar num ficheiro diferente. Um ficheiro de modelo é importado como habitualmente, porque uma importação cria um novo projeto. Um agente obtém o mesmo resultado com a ferramenta MCP `open_project` e `read_only: true`.

## Controlar uma janela em execução

Inicie primeiro o CamCraft. O modo `--ui` envia as mesmas [ferramentas MCP](@/guide/automate/mcp.md) para essa janela. Cada chamada é executada no próprio documento e no histórico de anulação da janela: as alterações aparecem aí, e **Ctrl+Z** anula-as. Nunca recorre a um documento headless separado.

Utilize estas formas de comando (não são saída capturada):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` lista os IDs de processo, as versões e os caminhos dos projetos abertos a partir dos ficheiros de descoberta. Uma janela que tenha terminado devido a uma falha pode deixar um ficheiro obsoleto. Com várias janelas, escolha uma com `--window` e o respetivo ID de processo ou o caminho do projeto aberto. `call` recebe o nome de uma ferramenta MCP e um objeto JSON opcional. Imprime a resposta da ferramenta. `mcp` faz a ponte entre a sessão MCP stdio de um agente e a janela; não inicia outro documento. `script` e `process` não aceitam `--ui`.

- Nenhuma janela em execução (ou apenas ficheiros de ligação obsoletos ou não comprovados): saída 3, sem nada executado.
- Várias janelas sem uma seleção, ou argumentos inválidos: saída 2.
- Uma chamada de ferramenta recusada: saída 1.
- Uma janela ocupada com outro comando: saída 4. A ligação serve um cliente de cada vez. Enquanto um comando ativo (como um `generate` demorado) ou uma sessão `--ui mcp` aberta mantém a ligação, uma segunda conexão `call` ou `mcp` espera até 5 segundos pelo handshake, imprime `is busy with another call (nothing ran)` com o ID de processo e o projeto da janela (ou `an unsaved document`) e sai com 4. Aguarde que a chamada ativa termine e tente novamente, em vez de reiniciar a janela ou eliminar ficheiros de ligação.
- Uma chamada bem-sucedida: saída 0.

A descoberta utiliza a pasta local de ligação do utilizador atual. Não partilhe os ficheiros dessa pasta: contêm o token de ligação. `CAMCRAFT_UI_LINK_DIR` substitui essa pasta. Uma janela iniciada com `CAMCRAFT_UI_LINK=off` não tem ligação.

## Ajuda e versão

Utilize `camcraft-cli help` para ver a lista de comandos, ou adicione `--help` a um comando para ler as respetivas opções sem o executar. `camcraft-cli --ui --help` descreve o modo de janela em execução. A captura headless mais antiga abaixo mostra o ecrã de utilização da versão 0.18.0, não a lista atual completa de comandos.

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

`process` carrega um projeto (`.cc`, ou um `.camproj` mais antigo), gera as respetivas trajetórias do utensílio, executa as mesmas verificações que o Post e, com `-o`, escreve o programa NC. Com `-o`, `--post-option <key=value>` substitui uma opção do script do pós-processador; repita-o para mais opções.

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

Sem `-o`, apenas gera e verifica, sem escrever nada (aqui também saída 0).

Escolha o pós-processador com `--cps`: um nome integrado (distingue maiúsculas de minúsculas, conforme indicado no erro abaixo) ou o caminho de um ficheiro `.cps`.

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

Um trabalho de simulação é aquilo de que uma simulação precisa para uma preparação: a peça, a matéria-prima, a fixação da peça, as ferramentas e a trajetória do utensílio planeada de cada operação. É um diretório `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` indica a preparação e é necessário quando o projeto tem mais do que uma. O diretório tem de ser novo ou estar vazio. As trajetórias do utensílio têm de estar geradas e atualizadas: `sim-job` não as gera. Saída: 0 escrito, 1 recusado, 2 erro de utilização.

| Ficheiro | Conteúdo |
|---|---|
| `setup.json` | o manifesto, a origem da deslocação do zero peça e, para um bloco ou cilindro, a matéria-prima analítica |
| `tools.json` | as ferramentas das operações: tipo, fresa, encabadouro e porta-ferramenta, e o ângulo de ponta incluído de uma broca (`tip_angle_deg`) |
| `part.stl` | a peça, virada da forma como a preparação a fixa |
| `stock.stl` | a matéria-prima, quando não é um bloco alinhado com os eixos nem um cilindro na vertical |
| `workholding/NN.stl` | os dispositivos de fixação da peça da preparação e a mesa da máquina |
| `plan/NN.cl` | a trajetória do centro da ferramenta de cada operação, pela ordem do programa |

Todos os comprimentos estão em milímetros no sistema de coordenadas da preparação, incluindo as alturas Z das trajetórias planeadas. Uma coordenada de programa é uma coordenada da preparação menos a origem da deslocação do zero peça.

`sim-job` não escreve nada e indica o motivo quando o trabalho não pode declarar a verdade: uma trajetória do utensílio desatualizada ou em falta, falta de matéria-prima ou de peça, matéria-prima deixada por uma preparação anterior, uma ferramenta que não seja uma fresa de topo, esférica ou toroidal nem uma broca pontiaguda (uma broca de marcação, uma broca de fundo plano, um macho de roscar e as outras ferramentas para furos são recusados), uma operação de torno, chapa, fio, inclinada ou com eixo rotativo, um padrão pós-processado, ou uma deslocação do zero peça rodada ou invertida. Um trabalho declara geometria e trajetórias. Não é prova de que o programa esteja livre de colisões.

<a id="run-a-script"></a>

## Executar um script

`script` executa um trabalho em JavaScript (um ficheiro `.js` ou `.camscript`) através dos verbos `cam` (tipados em `assets/scripts/cam.d.ts`; um exemplo executável é `assets/scripts/example-batch.js`). Todas as alterações ao mundo da aplicação passam pelos mesmos comandos anuláveis que na janela. `cam.log` escreve no registo, e a resposta do último verbo do script é impressa como JSON no stdout.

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

(`cam.log` imprime cada argumento numa linha própria.) `importTools` recebe o modo `"add"`, `"update"` ou `"replace"`, `holders` opcional, `format` opcional (`"auto"`, `"camtools"`, `"pathpilot"` ou `"hurco"`) e `units` opcional (`"mm"` ou `"inch"`). `exportTools` também aceita `format` e `units` opcionais (ou deteta `.csv` do PathPilot e `.TCM` da Hurco pela extensão do caminho). Uma exportação `.TCM` da Hurco recusa uma ferramenta cujo porta-ferramenta não declara o comprimento de referência (gauge length) (exporte essa ferramenta para `.camtools`). Leia [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md) antes de substituir uma biblioteca. Essa página explica os formatos suportados, os números das ferramentas e as recusas de importação. Exporte uma cópia antes de uma substituição quando precisar de manter a biblioteca atual.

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

`cam.save()` sem caminho guarda por cima do ficheiro que `cam.load` abriu. Recusa-se a guardar, e indica o nome do ficheiro, quando esse ficheiro no disco foi alterado depois do carregamento ou da última gravação. Por exemplo, uma segunda janela do CamCraft, um `git pull` ou um colega numa pasta partilhada escreveu-o. Guarde num caminho diferente, ou substitua o ficheiro com `cam.save(null, { overwrite: true })`.

## Códigos de saída

| Código | Significado | Observado |
|---|---|---|
| 0 | aprovado: a execução terminou e, para `process`, a verificação passou | todas as execuções acima |
| 1 | recusado ou falhado: um pós-processamento recusado, um ficheiro em falta, um nome de pós-processador desconhecido, um erro de script | abaixo |
| 2 | erro de utilização: comando em falta ou desconhecido, um argumento em falta, um ficheiro de script ilegível, ou `--ui` com várias janelas e sem `--window` | abaixo |
| 3 | apenas `--ui`: nenhuma janela em execução respondeu (ou os ficheiros de ligação estão obsoletos ou não comprovados); nada foi executado | modo de janela em execução |
| 4 | apenas `--ui`: a janela está ocupada com outra chamada; nada foi executado | modo de janela em execução |

As recusas são impressas no stderr, e um pós-processamento recusado não escreve nenhum ficheiro. Quando a barreira de verificação do programa ou um aviso recusa o pós-processamento, o stdout recebe também uma linha JSON: `reason` (o texto no stderr) e `findings`. Cada constatação tem `op`, `move`, `kind`, `message` e `blocks_post`, tal como a ferramenta `verify` os apresenta; um problema da barreira tem também `gate_kind`. `kind` é `null` para um texto do script do pós-processador. Uma recusa que só tem um texto, como as abaixo, não imprime JSON.

Com `-o`, a resposta JSON de `process` tem `post_findings`: os avisos do pós-processamento que foi escrito, os quais não bloqueiam nada. Num script de trabalho, `cam.post` devolve-os como `findings`, e o erro de um `cam.post` recusado também tem `findings`.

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

A linha acima sobre o argumento de `script` mostra o texto atual.

Num script de shell, teste o código de saída, não o texto: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalar a skill de agente

`camcraft-cli --skill <folder|claude|copilot> install` escreve uma skill de agente de IA que ensina esta linha de comandos: os modos, os códigos de saída, exemplos e o texto completo da ajuda. `folder` escreve `SKILL.md` na pasta indicada por `--dir`; `claude` escreve `.claude/skills/camcraft-cli/SKILL.md` na pasta atual, ou na pasta pessoal com `--user`; `copilot` escreve um ficheiro `.github/instructions/camcraft-cli.instructions.md`. `--force` substitui um ficheiro de skill que já lá esteja.

A instalação recusa uma ligação simbólica na pasta que indicar ou em qualquer ponto abaixo dela, incluindo uma ligação quebrada e uma junção do Windows, mesmo com `--force`. O diagnóstico indica o caminho da ligação. É permitida uma ligação simbólica acima da pasta indicada, como `/tmp` no macOS. `--force` continua a substituir um ficheiro normal.

## Verificar um programa pós-processado com o camcraft-sim

`camcraft-sim` é um programa autónomo. `camcraft-sim check` volta a ler um ficheiro de código G pós-processado e avalia-o com base na matéria-prima, nas ferramentas, no ficheiro da máquina e nos dispositivos de fixação da peça, sem uma janela. O seu código de saída é 0 quando todas as verificações foram executadas e passaram (isto requer `--start`), 1 para entrada inválida, 2 quando uma verificação falhou (cada problema encontrado indica a respetiva linha NC) e 3 quando uma verificação não foi avaliada.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` e cada `--fixture` recebem um bloco `x0,y0,z0,x1,y1,z1` em mm, no sistema de coordenadas da primeira deslocação do zero peça do programa. `--tools` associa cada número de ferramenta ao respetivo diâmetro em mm, com palavras opcionais: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` e `holder=<diameter>x<length>`, por exemplo `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. A verificação do fuso reprova cada movimento de avanço, de arco ou de ciclo que corte a matéria-prima enquanto o fuso está parado (nenhum `M3` ou `M4` desde o início, desde um `M5` ou desde uma troca de ferramenta); com `--dialect haas`, é o próprio ciclo de roscagem com macho `G84`, com uma velocidade superior a zero, que arranca o fuso, pelo que os seus movimentos fazem rodar o fuso, e o fuso volta a ficar parado depois do ciclo (um `G84` sem a palavra `S` ou com `S0`, e um `G74`, continuam a contar como cortes com o fuso parado); `probe` assinala um apalpador de toque, que não remove matéria-prima, e isenta essa ferramenta. Um movimento com o fuso parado que passa a uma distância até cerca de duas células da grelha da matéria-prima em relação ao material, sem um corte que essa grelha consiga mostrar, é indicado como não avaliado. `--wcs G54=x,y,z` indica a posição na máquina de uma deslocação do zero peça, uma para cada deslocação de G54 a G59. Uma verificação que necessite da posição na máquina de uma deslocação do zero peça que nenhum `--wcs` indique é assinalada como não avaliada. A posição é o lugar do nariz do fuso quando este está no ponto zero da deslocação: a verificação soma o comprimento total de cada ferramenta (canelado, encabadouro e porta-ferramenta). Uma ferramenta sem `flute=` ou sem `holder=` é assinalada como não avaliada no modelo da máquina, e no fim de curso do Z quando a sua ponta não passa além do fim de curso superior. Num ficheiro de máquina sem modelo URDF, cada linha em que G28, G30 ou G53 declaram um Z é assinalada como não avaliada: o ficheiro não indica o fim de curso do carro Z. `--cell <mm>` define a célula da grelha da matéria-prima; sem ele, a célula é determinada pela ferramenta mais pequena. `--passive-m 10,11` (ou `M10,M11`) indica os códigos M da máquina que não movem nenhum eixo, como os de um grampo ou de uma porta: cada um é mantido e não move nada. Um código que o leitor já conhece (M0 a M9, M30, M88, M89) e M98 ou M99 são recusados.

**Mergulhos a direito.** A verificação `entry` lê cada movimento reto de descida em avanço para dentro da matéria-prima. Reprova, indicando a linha NC, quando a ferramenta não tem aresta de corte no centro ou quando o furo é mais fundo do que o canelado. Declare a ferramenta com `center-cut` ou `no-center-cut` e com `flute=` em `--tools`, por exemplo `T1=10:flute=20:no-center-cut`; uma ferramenta `ball` não precisa de nenhuma palavra. Um mergulho de uma ferramenta que não os declara é assinalado como não avaliado. O mesmo acontece com um mergulho num fundo fino, num rebordo ou numa parede que a grelha da matéria-prima não consiga distinguir do vazio, quando a ferramenta não o poderia executar; um `--cell` mais pequeno lê com mais pormenor. Um mergulho com um A indexado, ou depois de um corte feito com um A indexado, também não é avaliado.

Um movimento de descida em avanço que não seja reto só é lido num caso: quando a sua inclinação é superior a 30 graus em relação à horizontal e a sua ferramenta declara `no-center-cut` ou nenhuma das duas palavras. Para uma ferramenta assim, isso não é uma rampa, nem é um mergulho a direito. Quando entra no material, ou fica demasiado perto dele para a grelha da matéria-prima, é assinalado como não avaliado, indicando a linha NC. Uma rampa de poucos graus e uma hélice G2 ou G3 não são lidas, e a linha PASS da verificação indica-o.

A verificação tem de conhecer a posição de onde parte um avanço ao longo de Z: X, Y e Z. Não conhece nenhuma das três antes do primeiro movimento sem `--start`, nem depois de um movimento G28, G30 ou G53 numa deslocação do zero peça sem `--wcs`. Um eixo volta a ser conhecido depois de uma linha G0 ou G1 em G90 que o declare, e a posição é conhecida quando os três o são. Um avanço ao longo de Z antes disso é assinalado como não avaliado, indicando a linha NC; forneça `--wcs` e `--start`, ou declare X, Y e Z em movimentos rápidos antes do mergulho. Um apalpador de toque (`probe`) que avança a direito para dentro do material também é assinalado como não avaliado, e não precisa da palavra `center-cut` nem de `flute=`.

### Verificar em relação a um trabalho de simulação

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Com `--job`, a matéria-prima, as ferramentas, os dispositivos de fixação da peça e a deslocação do zero peça vêm do trabalho de simulação de uma preparação, pelo que `--stock`, `--tools` e `--fixture` são recusados. `--job` também aceita o próprio projeto `.cc` ou `.camproj`, com `--setup` quando o projeto tem várias preparações: o `camcraft-cli` na mesma pasta que o `camcraft-sim` escreve o trabalho numa pasta temporária, que é removida.

A verificação recusa um programa que utilize uma deslocação do zero peça diferente da do trabalho, ou `G10`, `G52` ou `G92`. Não avalia aquilo que o trabalho não declara com exatidão, e indica-o: uma matéria-prima fornecida como grelha, uma ferramenta sem porta-ferramenta completo e um trabalho sem dispositivos de fixação da peça ou com uma lista de dispositivos de fixação da peça incompleta (uma mesa da máquina sem modelo de dispositivo de fixação é uma lista assim). Um dispositivo de fixação da peça cuja grelha não é fechada é avaliado como a sua caixa envolvente.

Uma broca corta com o cone da sua ponta, em cada passo da perfuração profunda com quebra de cavacos do seu ciclo fixo. Um avanço rápido a direito para cima lê a broca com esse cone, pelo que a retirada de um furo não acusa nada. Todos os outros avanços rápidos leem o diâmetro total da broca até à ponta, pelo que podem comunicar material que a ponta não atingiria, por exemplo um avanço rápido de volta para baixo para dentro de um furo feito com broca. Um fuso parado que apenas toca num furo feito com broca não é avaliado. Uma ferramenta sem tipo declarado em `tools.json` é avaliada como uma fresa de topo, esférica ou toroidal, e uma nota indica o nome dela.

A verificação `entry` também é executada num trabalho. Uma broca do trabalho corta no centro. O trabalho não declara isto para uma ferramenta de outro tipo, pelo que o seu mergulho a direito no material é assinalado como não avaliado.

Uma aprovação **não** indica que o programa corresponde às trajetórias do utensílio planeadas do trabalho, nem que poupa a peça: nenhum dos dois é comparado.

A simulação headless mais antiga da matéria-prima de um CLFile é agora `camcraft-sim cl`. `camcraft-sim cl --help` e `camcraft-sim check --help` imprimem as opções de cada um.

**Dialetos.** `--dialect` é um de `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` ou `carvera`, ou `--post` obtém-no de um pós-processador. Foram adicionadas estas regras do leitor:

- Um `P` em `G84` é o tempo de espera no fundo do furo roscado no dialeto FANUC (em milissegundos da unidade P do seu ciclo), no dialeto Tormach e no dialeto LinuxCNC (em segundos). O tempo de espera é modal ao longo da série de furos, tal como o tempo de espera dos outros ciclos, e o movimento de roscagem com macho não muda. Todos os outros dialetos continuam a recusar `P` em `G84`, com indicação da linha. O nome `linuxcnc` correspondia anteriormente ao leitor `rs274` simples. Assim, o dialeto LinuxCNC lê o ciclo de roscagem que `linuxcnc.cps` escreve, e o dialeto Tormach lê de volta a saída de roscagem de `tormach.cps`.
- `G97` é lido nos dialetos LinuxCNC, Tormach e FANUC, nos quais `S` continua em rpm, e é recusado nos restantes, com uma mensagem que o indica pelo nome. `G92.1` é lido nos dialetos RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG e Carvera e recusado nos dialetos FANUC e Haas. O leitor verifica `G92.1` em relação às outras palavras do grupo 0 e verifica também se um bloco tem duas palavras de modo do fuso. `G96`, `G92`, `G92.2` e `G92.3` são recusados, com uma mensagem que os indica pelo nome. No Carvera, as palavras de eixo num bloco de reset não provocam nenhum movimento, e um bloco de reset com um código de movimento explícito é recusado. Assim, o preâmbulo que o pós-processador LinuxCNC escreve é lido de volta por inteiro.

**Um eixo A indexado.** `--indexed-a +X` (ou `-X` para o sentido invertido) declara que a máquina tem um eixo A em torno de X, que passa por Y0 Z0 da deslocação do zero peça, tal como fazem as operações de 4.º eixo do CamCraft. Uma palavra A sozinha num bloco (G0, G1 ou sem código de movimento) roda a peça e não move nenhum ponto da ferramenta; G91 soma ao índice. Um novo índice inicia uma nova secção. `--stock` declara a matéria-prima em A0. Os movimentos de corte num índice A diferente de 0 são avaliados quanto à matéria-prima e à regra do porta-ferramenta no sistema de coordenadas da peça (uma ocorrência diz, por exemplo, "part frame, A90"), e quanto ao curso de X, Y e Z nas palavras do programa. Os dispositivos de fixação da peça e o modelo da máquina não são avaliados nesses movimentos, e uma secção indexada cuja deslocação do zero peça difira da da matéria-prima em Y ou Z é indicada como não avaliada na verificação da matéria-prima. É recusado, com indicação da linha, um bloco que tenha uma palavra A juntamente com X, Y ou Z, uma palavra de arco, uma mudança de ferramenta, uma palavra de plano, de unidades ou de correção do raio da ferramenta, um arco ou um ciclo fixo num índice diferente de 0, ou qualquer palavra B ou C.

**Um modelo de máquina URDF.** `--machine <file.mch>` lê o ficheiro de máquina. Quando esse ficheiro declara `kinematics.default.urdf`, o modelo da máquina é construído a partir do ficheiro URDF, que é lido da pasta do ficheiro `.mch`, e as respetivas malhas, da pasta do ficheiro URDF. O carregador aceita elos (links) do tipo caixa, cilindro, esfera e malha STL ou OBJ, converte metros em mm e radianos em graus e posiciona o modelo pela letra do eixo. Um ficheiro URDF ou uma malha em falta, ilegível ou inválido provoca a recusa com o código de saída 1 e nunca leva à utilização do modelo gerado como alternativa; um `.mch` sem `urdf` mantém o modelo gerado. A verificação de colisão das partes da máquina é executada sobre os corpos do URDF e avalia cada movimento como uma varredura, e uma ocorrência indica o primeiro ponto de contacto. O `travel` do ficheiro de máquina continua a ser o limite para o programa. Um movimento para além do batente de uma articulação do URDF falha, com indicação da linha, como um limite mecânico, e nenhum valor é truncado para o limite. Um limite do URDF que diverge do ficheiro de máquina gera uma nota.

## Servidor para agentes

`camcraft-cli mcp` inicia um servidor Model Context Protocol em stdio para um agente de IA; `--connect <host:port>` faz a ponte com uma janela em execução iniciada com `--mcp-port`. Não está abrangido pelos exemplos acima.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
