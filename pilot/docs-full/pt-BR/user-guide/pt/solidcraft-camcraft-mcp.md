> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Comande o SolidCraft e o CamCraft com um único agente externo

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Um único cliente MCP externo, como o Claude Code, pode se conectar aos dois aplicativos de desktop em uma só conversa. O SolidCraft faz a peça. O CamCraft importa a geometria salva e programa os cortes dela. Isso não é o AI Chat integrado do CamCraft atuando como cliente do SolidCraft.

Este guia usa arquivos locais e duas janelas de desktop visíveis. Ele vai somente até a verificação por software. Ele não opera uma máquina nem comprova a segurança da máquina. Os exemplos de comandos foram conferidos com o código-fonte e a ajuda, mas não foram executados como uma sessão completa com os dois aplicativos. Use os esquemas de ferramentas das versões que você tem instaladas.

## Conecte as duas janelas

Primeiro, instale os dois aplicativos de desktop e as CLIs correspondentes. Coloque as CLIs no `PATH` ou use abaixo os caminhos completos dos executáveis. Crie uma pasta local dedicada para este exemplo. A pasta precisa existir antes de o SolidCraft iniciar. Em tudo o que vem abaixo, substitua `/home/USER/cad-cam-demo` pelo caminho absoluto dessa pasta. Não dê a um agente acesso a toda a sua pasta pessoal.

Inicie os aplicativos em terminais separados:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Estas são duas portas de loopback diferentes, não URLs HTTP. Mantenha-as locais; não as redirecione para outro computador nem as exponha publicamente. O SolidCraft lê o token de controle no arquivo que o aplicativo dele grava para essa porta. Não copie o token para um chat nem para a configuração de um cliente. Consulte a [documentação MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) pública dele sobre pacotes em sandbox e localização do arquivo de token.

No Claude Code, mescle estas entradas no `.mcp.json` do projeto. Preserve as entradas existentes. Se necessário, substitua os nomes dos executáveis pelos caminhos completos. No Windows, escape as barras invertidas nos caminhos em JSON como `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Reinicie o cliente e aprove as duas entradas de servidor. Cada servidor voltado ao cliente fala MCP por stdio. Cada CLI faz a ponte com a janela do seu próprio aplicativo. Em outro cliente MCP, use o formato de configuração de servidor stdio desse cliente, com os mesmos comandos e as mesmas listas de argumentos; `.mcp.json` é específico do Claude Code. Não registre essas portas como endpoints Streamable HTTP.

Use a listagem de ferramentas do cliente para confirmar as duas conexões. Peça ao SolidCraft `version {}` e `inspect_design {}`. Peça ao CamCraft `get_job {}`. Antes de fazer alterações, confirme que as respostas descrevem as janelas desejadas. O cliente pode acrescentar o nome de um servidor como prefixo aos nomes das ferramentas. Neste guia, **SolidCraft** e **CamCraft** identificam o servidor; os nomes em código são as ferramentas que cada servidor publica, sem os prefixos específicos do cliente.

Sem `--connect`, o CamCraft cria um documento separado, sem interface gráfica. A janela dele não mostrará essas edições. O servidor sem interface gráfica registra os vínculos de modelos, mas não executa o monitor de arquivos da janela.

## Exemplo: uma chapa grossa com um furo passante

Use documentos de exemplo vazios, não um trabalho existente. Salve qualquer trabalho existente antes de começar. Diga ao agente:

> Use o SolidCraft para fazer uma chapa grossa em milímetros, de 40 por 30 por 10, com um furo passante de 6 mm em X20 Y15. Salve-a localmente. Importe-a no CamCraft e prepare uma operação de furação com broca em uma peça em bruto já dimensionada. Gere e verifique, mas não faça o pós-processamento. Pergunte antes de qualquer alteração de máquina ou de pós-processador. Pare em qualquer erro ou dimensão inesperada. Não envie capturas de tela nem dados CAD a um provedor de nuvem sem a minha permissão explícita.

### 1. Faça e salve a peça no SolidCraft

Confira se as unidades do documento no SolidCraft são milímetros. Use a ferramenta `describe_command` dele com `{"id":"solid.box"}` e `{"id":"solid.hole"}` para conferir os contratos dos comandos instalados. A [referência de modelagem](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) pública documenta os formatos desses comandos. Envie cada linha ao **SolidCraft**, na ordem:

| Ferramenta | Argumentos |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

A caixa começa no canto inferior dela, não no centro. Um furo sem `depth` atravessa tudo. Confira se há um único corpo final, com limites de [0,0,0] a [40,30,10], e se o furo atravessa a face superior. Inspecione os erros de recursos antes de salvar. Mantenha ativado o cache do modelo nativo ao salvar o `.sc`. Não considere a mensagem de sucesso de uma ferramenta como prova da forma.

O CamCraft lê contêineres `.sc` e `.solidcraft`, mas somente a geometria final armazenada em cache neles. Ele não reexecuta os parâmetros, os esboços nem o histórico de recursos do SolidCraft. O leitor atual exige:

- um único corpo B-rep final, não vários corpos, um corpo de malha nem uma instância de conjunto;
- um corpo da raiz do projeto, não um corpo dentro de um componente. O CamCraft recusa um corpo de um projeto vinculado, de uma cópia posicionada ou de um componente movido, e informa o nome dele na recusa. Ele ainda não aplica o posicionamento do componente (#6707).
- unidades do documento `mm`, `cm`, `m`, `in` ou `ft` (em cada uma, o modelo tem o seu tamanho real);
- um cache válido cujos digests SHA-256 do documento e do payload conferem;
- um layout de contêiner/cache compatível e a codificação de corpo `SCBREP05`.

Os layouts de cache atuais são `solidcraft-model-cache/8` e `solidcraft-model-cache/10`, com o produtor `solidcraft-truck-adapter/4`. Um arquivo salvo por um SolidCraft mais novo pode ser incompatível mesmo quando a extensão é `.sc`. Leia a mensagem de recusa; não a contorne nem renomeie a extensão.

Se a importação nativa for recusada, use `export` do **SolidCraft** com `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Depois, use esse caminho STEP na importação e no vínculo do CamCraft descritos abaixo. Exporte somente a peça desejada quando o projeto tiver outros corpos; use o filtro de exportação `bodies` do SolidCraft com os nomes reais dos corpos. O STEP é uma transferência de geometria, não uma transferência paramétrica nem de histórico entre aplicativos. Uma cópia STEP de um projeto com componentes (um projeto vinculado, uma cópia posicionada ou um componente movido) é um arquivo STEP de conjunto. O CamCraft o recusa, citando o nome, quando o conjunto move, gira ou repete uma peça, porque ainda não aplica posicionamentos de conjunto (#6707).

### 2. Importe e inspecione o vínculo no CamCraft

Envie estas chamadas ao **CamCraft**. Quando solicitado, permita na janela a leitura somente desse arquivo exato:

| Ferramenta | Argumentos |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Uma importação a partir de um arquivo já vincula o modelo. Em `get_job`, inspecione `models[].source`: ele registra `path` e `sha256`. Confirme as dimensões e a orientação na janela. Um nome já usado por um modelo atualiza esse modelo; portanto, não reutilize `Plate` para uma peça não relacionada.

Para vincular explicitamente um modelo existente, use `set_model_link` do **CamCraft** com `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Isso registra o digest atual do arquivo; **não** importa o arquivo. Use `import_model` para sincronizar uma geometria diferente antes de definir um vínculo. Para parar o monitoramento, use `{"model":"Plate","path":null}` com a mesma ferramenta. `set_model_link` está no registro montado por `tools.rs::all()`. `LinkWatch` é um serviço interno da janela, não uma ferramenta MCP a ser chamada.

### 3. Faça a operação de furação com broca no CamCraft

Este exemplo começa com uma peça em bruto já dimensionada conforme a caixa externa da chapa grossa. Ele não faz o faceamento da matéria-prima nem fresa o lado externo dela. Primeiro, inspecione e aprove manualmente a seleção da máquina de exemplo. Ela é um modelo de software, não uma definição confirmada da sua máquina física.

| Ferramenta | Argumentos |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Confirme que `DR-0600` é uma broca de 6 mm no catálogo instalado. Antes da geração, confira o alcance, o porta-ferramenta, os avanços, a velocidade de rotação, as coordenadas do furo, as profundidades, a ultrapassagem na saída, a matéria-prima e o sistema de coordenadas da peça. O sistema de coordenadas da peça, aqui, fica no canto superior da chapa grossa. `detect_holes` preenche uma operação Drill, Bore ou Thread existente; o argumento é o `name` da operação, não o modelo. Confira se foi encontrado exatamente o furo desejado. Não continue com uma lista de furos vazia ou inesperada.

Já em uma peça com bolsões, `detect_pockets` do **CamCraft** com `{"model":"Plate"}` lista os bolsões e as ranhuras reconhecidos sem criar uma operação. Depois da inspeção, chame-o com o `index` do recurso retornado como `create`, uma `tool` compatível do documento e um `name` de operação. Por exemplo, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` só é válido depois que essa ferramenta for adicionada e o recurso 0 for confirmado. A chapa grossa com furo passante não exige uma operação de bolsão. O reconhecimento usa a geometria; não é uma promessa de que todo recurso CAD corresponde a uma operação CAM.

### 4. Gere, verifique e salve no CamCraft

| Ferramenta | Argumentos |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Leia todas as notas de geração e todos os apontamentos da verificação. `verify` informa `ok`, `held_by`, os apontamentos das operações e um `gate` em nível de programa. Uma troca MCP bem-sucedida não significa que a verificação foi aprovada. Pare em caso de recusa, trajetória desatualizada, aviso impeditivo ou gate reprovado. Corrija a causa e verifique novamente; não remova uma verificação de segurança para obter aprovação. Aprove a gravação do projeto quando solicitado. Mantenha o projeto `.cc` salvo separado do arquivo CAD.

## Altere o arquivo CAD sem mudar o programa silenciosamente

Salve uma alteração intencional de geometria no SolidCraft no mesmo caminho `.sc`. No caso da alternativa STEP, exporte o STEP novamente para o mesmo caminho STEP vinculado; salvar somente o `.sc` não altera esse arquivo STEP.

Enquanto o projeto do CamCraft está aberto na janela de desktop, `LinkWatch` verifica os arquivos vinculados cerca de uma vez por segundo. Ele verifica o digest após uma mudança de tamanho ou de data de modificação. Um novo SHA-256 coloca na fila uma reimportação com o mesmo nome de modelo por meio de `UpdateModel`. As operações afetadas passam a **Stale**; a matéria-prima criada a partir desse modelo também é atualizada. Nada é regenerado nem pós-processado sozinho. Uma origem ausente ou ilegível mantém o modelo antigo no lugar e o problema é informado. Aguarde a importação terminar e inspecione o estado do modelo e das operações com `get_job` antes de prosseguir.

Confira novamente as seleções de recursos e execute `detect_holes` outra vez após a edição de um furo. Após a edição de um bolsão, inspecione `detect_pockets` novamente e revise a geometria e as profundidades da operação correspondente. Em seguida, gere e verifique novamente de forma explícita. O CamCraft sem interface gráfica não tem monitor automático: repita você mesmo `import_model` com o mesmo nome de modelo. Caminhos absolutos evitam ambiguidade; vínculos relativos na janela são resolvidos a partir da pasta do projeto salvo.

## As seleções de faces acompanham os nomes do SolidCraft

Um projeto `.sc` do SolidCraft (formato 10 do cache do modelo) mantém o nome de cada face dado pelo SolidCraft junto às facetas do modelo. Um arquivo no formato 10 cujos nomes não correspondem às facetas é importado como antes, com uma nota.

Em uma reimportação do modelo, uma seleção de face ou de região de superfície de uma operação acompanha a sua face pelo nome do SolidCraft. Uma seleção só acompanha quando os nomes não deixam dúvida: exatamente uma face nova do mesmo tipo tem os mesmos nomes. Esse acompanhamento faz parte da etapa de desfazer da atualização.

Uma operação com uma seleção que acompanhou a face recebe uma linha de revisão. A linha de revisão retém o pós-processamento até você marcar a operação como revisada. Cada seleção que não pode acompanhar é citada pelo nome na mensagem de reimportação e na chave `picks` do resultado de `import_model`. Selecione essas faces novamente. O arquivo de projeto salva o registro das faces de origem do modelo na chave opcional `source_faces`.

## Limites de desfazer, aprovação e privacidade

- **Duas pilhas de desfazer:** o `undo {}` do CamCraft altera somente o histórico do CamCraft. O `undo {}` do SolidCraft altera somente o histórico do SolidCraft. Uma conversa não é uma transação distribuída. O **Undo Turn** do AI Chat do CamCraft não desfaz as alterações que um cliente externo fez no SolidCraft. Inspecione os dois aplicativos antes de desfazer; uma pessoa pode ter feito edições entre as chamadas do agente.
- **Os arquivos são separados:** desfazer uma importação não desfaz um salvamento do SolidCraft. O monitor da janela não reaplica imediatamente o mesmo resumo (digest) desse arquivo depois de um desfazer; outra alteração no arquivo pode disparar outra importação. Salve explicitamente a geometria CAD restaurada se esse for o estado compartilhado pretendido.
- **Confirmação manual:** mantenha ativados os controles de aprovação do cliente externo. Exija confirmação explícita para `post`, `load_machine` e `edit_machine`, com os argumentos exatos visíveis. A barreira de aprovação da janela em execução do CamCraft nunca aprova automaticamente essas chamadas. Alterações de arquivos e de limites também podem pedir confirmação. Quando uma chamada sujeita a aprovação é feita à janela em execução, o CamCraft abre uma caixa de diálogo `"Approve <tool>?"` na janela do CamCraft e recusa a chamada até que você a aprove ali; depois disso, o cliente precisa enviar novamente a mesma chamada com os mesmos argumentos (se outra caixa de diálogo do CamCraft estiver aberta, feche-a primeiro e tente de novo). Um servidor headless não fornece essa interface de aprovação em janela; não presuma que forneça. Este passo a passo não faz nenhuma chamada `post`. Antes de qualquer pós-processamento posterior, uma pessoa precisa confirmar a máquina, o comando, o pós-processador, a fixação da peça, as ferramentas, as compensações e o caminho de saída. A verificação por software não pode certificar uma máquina.
- **Privacidade na nuvem:** uma conexão MCP local não torna local o agente externo. Os argumentos e as respostas das ferramentas podem enviar parâmetros de CAD, nomes, dimensões, caminhos de arquivo e capturas de tela ao provedor do modelo de IA dele. Obtenha permissão explícita para esses dados antes de usar um modelo na nuvem. Caso contrário, use um agente e um modelo realmente locais/offline. Verifique as próprias configurações de rede, registro de log e retenção desse cliente. Mantenha em disco local os arquivos CAD de transferência; não cole os bytes brutos deles na conversa.
- **Nenhuma barreira de privacidade herdada:** o `ai_offline_only` interno do CamCraft, as chaves de seleção/captura de tela e os limites de resposta do provedor não controlam um cliente externo. Não presuma que ele remova blocos de imagem ou imponha uma política de nuvem por servidor que tenha sido proposta. Desative no cliente externo as ferramentas que retornam imagens, a menos que tenham sido aprovadas. Revise também as chamadas somente de leitura: a leitura de um projeto pode revelá-lo mesmo quando nenhum arquivo é alterado.

## Fontes e leitura complementar

Contratos do CamCraft verificados em `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registro e esquemas de ferramentas](../../crates/app/src/mcp/tools.rs), sua [ferramenta de vínculo de modelos](../../crates/app/src/mcp/model_link_tools.rs) e a [referência de ferramentas gerada](../agents/mcp-tools.md).
- [Ponte de CLI](../../crates/app/src/mcp/bridge.rs), [opções de inicialização](start-options.md) e [barreira de aprovação ao vivo](../../crates/app/src/mcp/live.rs).
- [Leitor nativo do SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [restrições de cache](../../crates/kernel/src/solidcraft/cache.rs) e [monitor de vínculos da janela](../../crates/ui/src/model_link_watch.rs).

A documentação pública de MCP e a referência de modelagem do SolidCraft têm seus links acima, na revisão `69ac4646de58dc64befd804157e95120a1622803`. Leia-as para conhecer as alterações da versão instalada. São referências de interface, e não uma evidência de que este passo a passo foi executado nos dois aplicativos.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
