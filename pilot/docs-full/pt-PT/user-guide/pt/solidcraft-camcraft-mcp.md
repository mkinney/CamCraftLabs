> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Comande o SolidCraft e o CamCraft com um único agente externo

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Um único cliente MCP externo, como o Claude Code, pode ligar-se às duas aplicações de secretária numa só conversa. O SolidCraft faz a peça. O CamCraft importa a geometria guardada e programa os respetivos cortes. Isto não é o AI Chat integrado do CamCraft a atuar como cliente do SolidCraft.

Este guia utiliza ficheiros locais e duas janelas de secretária visíveis. Vai apenas até à verificação por software. Não opera uma máquina nem comprova a segurança da máquina. Os exemplos de comandos foram conferidos com o código-fonte e a ajuda, mas não foram executados como uma sessão completa com as duas aplicações. Utilize os esquemas das ferramentas das versões que tem instaladas.

## Ligar as duas janelas

Primeiro, instale as duas aplicações de secretária e as CLI correspondentes. Coloque as CLI no `PATH` ou utilize abaixo os caminhos completos dos executáveis. Crie uma pasta local dedicada a este exemplo. A pasta tem de existir antes de o SolidCraft arrancar. Em tudo o que se segue, substitua `/home/USER/cad-cam-demo` pelo caminho absoluto dessa pasta. Não dê a um agente acesso a toda a sua pasta pessoal.

Inicie as aplicações em terminais separados:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Estas são duas portas de loopback diferentes, não URL HTTP. Mantenha-as locais; não as reencaminhe para outro computador nem as exponha publicamente. O SolidCraft lê o token de controlo no ficheiro que a respetiva aplicação grava para essa porta. Não copie o token para um chat nem para a configuração de um cliente. Consulte a [documentação MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) pública do SolidCraft sobre pacotes em sandbox e a localização do ficheiro do token.

No Claude Code, junte estas entradas ao `.mcp.json` do projeto. Preserve as entradas existentes. Se necessário, substitua os nomes dos executáveis pelos caminhos completos. No Windows, escape as barras invertidas nos caminhos em JSON como `\\`.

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

Reinicie o cliente e aprove as duas entradas de servidor. Cada servidor voltado para o cliente comunica em MCP através de stdio. Cada CLI faz a ponte com a janela da sua própria aplicação. Noutro cliente MCP, utilize o formato de configuração de servidor stdio desse cliente, com os mesmos comandos e as mesmas listas de argumentos; `.mcp.json` é específico do Claude Code. Não registe estas portas como endpoints Streamable HTTP.

Utilize a lista de ferramentas do cliente para confirmar as duas ligações. Peça ao SolidCraft `version {}` e `inspect_design {}`. Peça ao CamCraft `get_job {}`. Antes de fazer alterações, confirme que as respostas descrevem as janelas pretendidas. O cliente pode acrescentar o nome de um servidor como prefixo aos nomes das ferramentas. Neste guia, **SolidCraft** e **CamCraft** identificam o servidor; os nomes em código são as ferramentas que cada servidor publica, sem os prefixos específicos do cliente.

Sem `--connect`, o CamCraft cria um documento separado, sem interface gráfica. A respetiva janela não mostrará essas edições. O servidor sem interface gráfica regista as ligações dos modelos, mas não executa o monitor de ficheiros da janela.

## Exemplo: uma chapa grossa com um furo passante

Utilize documentos de exemplo vazios, não um trabalho existente. Guarde qualquer trabalho existente antes de começar. Diga ao agente:

> Utilize o SolidCraft para fazer uma chapa grossa em milímetros, de 40 por 30 por 10, com um furo passante de 6 mm em X20 Y15. Guarde-a localmente. Importe-a para o CamCraft e prepare uma operação de furação com broca numa peça em bruto já dimensionada. Gere e verifique, mas não faça o pós-processamento. Pergunte antes de qualquer alteração à máquina ou ao pós-processador. Pare perante qualquer erro ou dimensão inesperada. Não envie capturas de ecrã nem dados CAD para um fornecedor de serviços na nuvem sem a minha autorização explícita.

### 1. Fazer e guardar a peça no SolidCraft

Confirme que as unidades do documento no SolidCraft são milímetros. Utilize a respetiva ferramenta `describe_command` com `{"id":"solid.box"}` e `{"id":"solid.hole"}` para conferir os contratos dos comandos instalados. A [referência de modelação](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) pública documenta os formatos destes comandos. Envie cada linha ao **SolidCraft**, por ordem:

| Ferramenta | Argumentos |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

A caixa começa no canto inferior, não no centro. Um furo sem `depth` atravessa tudo. Confirme que há um único corpo final, com limites de [0,0,0] a [40,30,10], e que o furo atravessa a face superior. Inspecione os erros dos recursos antes de guardar. Mantenha ativada a cache do modelo nativo ao guardar o `.sc`. Não considere a mensagem de êxito de uma ferramenta como prova da forma.

O CamCraft lê contentores `.sc` e `.solidcraft`, mas apenas a geometria final guardada em cache nos mesmos. Não volta a executar os parâmetros, os esboços nem o histórico de recursos do SolidCraft. O leitor atual exige:

- um único corpo B-rep final, não vários corpos, um corpo de grelha nem uma instância de conjunto;
- um corpo da raiz do projeto, não um corpo dentro de um componente. O CamCraft recusa um corpo de um projeto ligado, de uma cópia posicionada ou de um componente movido, e indica o nome desse corpo na recusa. Ainda não aplica o posicionamento do componente (#6707).
- unidades do documento `mm`, `cm`, `m`, `in` ou `ft` (em cada uma, o modelo tem o seu tamanho real);
- uma cache válida cujos digests SHA-256 do documento e do payload correspondam;
- uma estrutura de contentor/cache suportada e a codificação de corpo `SCBREP05`.

As estruturas de cache atuais são `solidcraft-model-cache/8` e `solidcraft-model-cache/10`, com o produtor `solidcraft-truck-adapter/4`. Um ficheiro guardado por um SolidCraft mais recente pode ser incompatível mesmo quando a extensão é `.sc`. Leia a mensagem de recusa; não a contorne nem mude o nome da extensão.

Se a importação nativa for recusada, utilize `export` do **SolidCraft** com `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Depois, utilize esse caminho STEP na importação e na ligação do CamCraft descritas abaixo. Exporte apenas a peça pretendida quando o projeto tiver outros corpos; utilize o filtro de exportação `bodies` do SolidCraft com os nomes reais dos corpos. O STEP é uma transferência de geometria, não uma transferência paramétrica nem de histórico entre aplicações. Uma cópia STEP de um projeto com componentes (um projeto ligado, uma cópia posicionada ou um componente movido) é um ficheiro STEP de conjunto. O CamCraft recusa-o, indicando o nome, quando o conjunto move, roda ou repete uma peça, porque ainda não aplica posicionamentos de conjunto (#6707).

### 2. Importar e inspecionar a ligação no CamCraft

Envie estas chamadas ao **CamCraft**. Quando lhe for pedido, autorize na janela a leitura apenas desse ficheiro exato:

| Ferramenta | Argumentos |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Uma importação a partir de um ficheiro já liga o modelo. Em `get_job`, inspecione `models[].source`: regista `path` e `sha256`. Confirme as dimensões e a orientação na janela. Um nome já utilizado por um modelo atualiza esse modelo; por isso, não reutilize `Plate` para uma peça não relacionada.

Para ligar explicitamente um modelo existente, utilize `set_model_link` do **CamCraft** com `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Isto regista o digest atual do ficheiro; **não** importa o ficheiro. Utilize `import_model` para sincronizar uma geometria diferente antes de definir uma ligação. Para parar a monitorização, utilize `{"model":"Plate","path":null}` com a mesma ferramenta. `set_model_link` está no registo criado por `tools.rs::all()`. `LinkWatch` é um serviço interno da janela, não uma ferramenta MCP que se deva chamar.

### 3. Fazer a operação de furação com broca no CamCraft

Este exemplo começa com uma peça em bruto já dimensionada de acordo com a caixa exterior da chapa grossa. Não faz o faceamento da matéria-prima nem fresa o exterior da mesma. Primeiro, inspecione e aprove manualmente a seleção da máquina de exemplo. É um modelo de software, não uma definição confirmada da sua máquina física.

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

Confirme que `DR-0600` é uma broca de 6 mm no catálogo instalado. Antes da geração, verifique o alcance, o porta-ferramenta, os avanços, a velocidade de rotação, as coordenadas do furo, as profundidades, a ultrapassagem na saída, a matéria-prima e o sistema de coordenadas da peça. O sistema de coordenadas da peça, aqui, fica no canto superior da chapa grossa. `detect_holes` preenche uma operação Drill, Bore ou Thread existente; o argumento é o `name` da operação, não o modelo. Confirme que encontrou exatamente o furo pretendido. Não continue com uma lista de furos vazia ou inesperada.

Já no caso de uma peça com bolsões, `detect_pockets` do **CamCraft** com `{"model":"Plate"}` apresenta a lista dos bolsões e das ranhuras reconhecidos sem criar uma operação. Depois da inspeção, chame-o com o `index` do recurso devolvido como `create`, uma `tool` compatível do documento e um `name` de operação. Por exemplo, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` só é válido depois de essa ferramenta ser adicionada e o recurso 0 ser confirmado. A chapa grossa com furo passante não exige uma operação de bolsão. O reconhecimento utiliza a geometria; não é uma promessa de que todos os recursos CAD correspondem a uma operação CAM.

### 4. Gerar, verificar e guardar no CamCraft

| Ferramenta | Argumentos |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Leia todas as notas de geração e todas as constatações da verificação. `verify` comunica `ok`, `held_by`, as constatações das operações e um `gate` ao nível do programa. Uma troca MCP bem-sucedida não significa que a verificação tenha sido aprovada. Pare em caso de recusa, trajetória desatualizada, aviso impeditivo ou gate reprovado. Corrija a causa e verifique novamente; não remova uma verificação de segurança para obter aprovação. Aprove a gravação do projeto quando lhe for pedido. Mantenha o projeto `.cc` guardado separado do ficheiro CAD.

## Alterar o ficheiro CAD sem mudar silenciosamente o programa

Guarde uma alteração intencional de geometria no SolidCraft no mesmo caminho `.sc`. No caso da alternativa STEP, exporte novamente o STEP para o mesmo caminho STEP ligado; guardar apenas o `.sc` não altera esse ficheiro STEP.

Enquanto o projeto do CamCraft está aberto na janela da aplicação de ambiente de trabalho, `LinkWatch` verifica os ficheiros ligados cerca de uma vez por segundo. Verifica o digest após uma alteração do tamanho ou da data de modificação. Um novo SHA-256 coloca em fila de espera uma reimportação com o mesmo nome de modelo através de `UpdateModel`. As operações afetadas passam a **Stale**; a matéria-prima criada a partir desse modelo também é atualizada. Nada é regenerado nem pós-processado por si só. Uma origem em falta ou ilegível mantém o modelo antigo no lugar e o problema é comunicado. Aguarde que a importação termine e inspecione o estado do modelo e das operações com `get_job` antes de prosseguir.

Volte a verificar as seleções de recursos e execute `detect_holes` novamente após a edição de um furo. Após a edição de um bolsão, inspecione novamente `detect_pockets` e reveja a geometria e as profundidades da respetiva operação. Em seguida, gere e verifique novamente de forma explícita. O CamCraft sem interface gráfica não tem monitorização automática: repita você mesmo `import_model` com o mesmo nome de modelo. Os caminhos absolutos evitam ambiguidades; na janela, as ligações relativas são resolvidas a partir da pasta do projeto guardado.

## As seleções de faces acompanham os nomes do SolidCraft

Um projeto `.sc` do SolidCraft (formato 10 da cache do modelo) mantém o nome que o SolidCraft deu a cada face junto às facetas do modelo. Um ficheiro no formato 10 cujos nomes não correspondem às facetas é importado como antes, com uma nota.

Numa reimportação do modelo, uma seleção de face ou de região de superfície de uma operação acompanha a respetiva face pelo nome do SolidCraft. Uma seleção só a acompanha quando os nomes não deixam dúvidas: exatamente uma face nova do mesmo tipo tem os mesmos nomes. Este acompanhamento faz parte do passo de anulação da atualização.

Uma operação com uma seleção que acompanhou a face recebe uma linha de revisão. A linha de revisão retém o pós-processamento até marcar a operação como revista. Cada seleção que não consegue acompanhar a face é indicada pelo nome na mensagem de reimportação e na chave `picks` do resultado de `import_model`. Volte a selecionar essas faces. O ficheiro de projeto guarda o registo das faces de origem do modelo na chave opcional `source_faces`.

## Limites da anulação, da aprovação e da privacidade

- **Duas pilhas de anulação:** o `undo {}` do CamCraft altera apenas o histórico do CamCraft. O `undo {}` do SolidCraft altera apenas o histórico do SolidCraft. Uma conversa não é uma transação distribuída. O **Undo Turn** do AI Chat do CamCraft não anula as alterações que um cliente externo fez no SolidCraft. Inspecione as duas aplicações antes de anular; uma pessoa pode ter feito edições entre as chamadas do agente.
- **Os ficheiros são separados:** anular uma importação não anula uma gravação do SolidCraft. A monitorização da janela não volta a aplicar imediatamente o mesmo digest desse ficheiro após uma anulação; outra alteração no ficheiro pode desencadear outra importação. Guarde explicitamente a geometria CAD restaurada se for esse o estado partilhado pretendido.
- **Confirmação manual:** mantenha ativados os controlos de aprovação do cliente externo. Exija confirmação explícita para `post`, `load_machine` e `edit_machine`, com os argumentos exatos visíveis. A barreira de aprovação da janela em execução do CamCraft nunca aprova automaticamente essas chamadas. As alterações de ficheiros e de limites também podem pedir confirmação. Quando uma chamada sujeita a aprovação é feita à janela em execução, o CamCraft abre uma caixa de diálogo `"Approve <tool>?"` na janela do CamCraft e recusa a chamada até que a aprove aí; depois disso, o cliente tem de enviar novamente a mesma chamada com os mesmos argumentos (se estiver aberta outra caixa de diálogo do CamCraft, feche-a primeiro e tente de novo). Um servidor headless não fornece esta interface de aprovação em janela; não parta do princípio de que o faz. Este guia passo a passo não faz nenhuma chamada `post`. Antes de qualquer pós-processamento posterior, uma pessoa tem de confirmar a máquina, o comando, o pós-processador, a fixação da peça, as ferramentas, as deslocações do zero peça, as compensações da ferramenta e o caminho de saída. A verificação por software não pode certificar uma máquina.
- **Privacidade na nuvem:** uma ligação MCP local não torna local o agente externo. Os argumentos e as respostas das ferramentas podem enviar parâmetros de CAD, nomes, dimensões, caminhos de ficheiro e capturas de ecrã para o fornecedor do modelo do agente. Obtenha autorização explícita para esses dados antes de utilizar um modelo na nuvem. Caso contrário, utilize um agente e um modelo verdadeiramente locais/offline. Verifique as definições de rede, de registo e de retenção do próprio cliente. Mantenha em disco local os ficheiros CAD de transferência; não cole os bytes em bruto destes ficheiros na conversa.
- **Nenhuma barreira de privacidade herdada:** o `ai_offline_only` interno da aplicação CamCraft, os interruptores de seleção/captura de ecrã e os limites de resposta do fornecedor não controlam um cliente externo. Não parta do princípio de que este remove blocos de imagem ou impõe uma política de nuvem por servidor que tenha sido proposta. Desative no cliente externo as ferramentas que devolvem imagens, a menos que tenham sido aprovadas. Reveja também as chamadas só de leitura: a leitura de um projeto pode revelá-lo mesmo quando nenhum ficheiro é alterado.

## Fontes e leitura complementar

Contratos do CamCraft verificados em `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registo e esquemas de ferramentas](../../crates/app/src/mcp/tools.rs), a sua [ferramenta de ligação de modelos](../../crates/app/src/mcp/model_link_tools.rs) e a [referência de ferramentas gerada](../agents/mcp-tools.md).
- [Ponte de CLI](../../crates/app/src/mcp/bridge.rs), [opções de arranque](start-options.md) e [barreira de aprovação em execução](../../crates/app/src/mcp/live.rs).
- [Leitor nativo do SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [restrições da cache](../../crates/kernel/src/solidcraft/cache.rs) e [monitorização de ligações da janela](../../crates/ui/src/model_link_watch.rs).

A documentação pública de MCP e a referência de modelação do SolidCraft têm ligações acima, na revisão `69ac4646de58dc64befd804157e95120a1622803`. Leia-as para conhecer as alterações da versão instalada. São referências de interface e não uma prova de que este guia passo a passo foi executado nas duas aplicações.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
