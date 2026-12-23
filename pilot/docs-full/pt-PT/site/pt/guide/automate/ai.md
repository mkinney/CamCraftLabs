+++
title = "Utilizar IA com o CamCraft"
description = "Configure o AI Chat ou um agente MCP externo, crie um trabalho de CAM, anule edições e confirme o pós-processamento."
weight = 3
aliases = ["guide/ai/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Utilize o **AI Chat** para ter um modelo dentro da aplicação ou ligue um agente MCP externo à janela aberta. Ambos utilizam os comandos de documento e as verificações de segurança. Uma resposta da IA é uma proposta. Inspecione os cartões de chamadas de ferramentas, a geometria e as trajetórias do utensílio antes de aceitar um programa.

## Configurar o painel na aplicação

Utilize a aplicação nativa para computador. Abra **View > Panels > AI Chat**. Escolha **Provider**, selecione um modelo em **Choose model** ou escreva o nome dele em **Model** e escreva em **Prompt**. Selecione **Send** para iniciar uma ronda. **Cancel** interrompe o trabalho restante; depois, inspecione os cartões das chamadas de ferramentas concluídas.

### Fornecedores na nuvem

Uma chave de API é um segredo que permite ao CamCraft utilizar a sua conta no fornecedor. Mantenha-a em segredo, como uma palavra-passe. Não a coloque num prompt de chat nem num ficheiro de projeto. A utilização na nuvem pode custar dinheiro, à parte de uma subscrição de chat.

Escolha um **Provider** na nuvem e selecione **Set API key...**. Cole a chave no campo de palavra-passe e selecione **Save key** (ou **Cancel key entry** para fechar sem guardar). O CamCraft guarda a chave no porta-chaves do sistema operativo. O campo é limpo depois de guardar, de cancelar ou de mudar de fornecedor. O CamCraft nunca mostra a chave guardada. Para a substituir, utilize **Set API key...** novamente.

O estado aparece quando escolhe um fornecedor. **Ready (key from keychain)** ou **Ready (key from environment; overrides the keychain)** significa que o CamCraft encontrou uma chave. Isto não prova que a chave funciona nem que a conta tem créditos. **No key - Set API key...** significa que tem de adicionar uma chave. **Test** permanece desativado até que o CamCraft encontre uma chave. Selecione **Test** para verificar o acesso com um pequeno pedido ao modelo selecionado. O CamCraft remove os espaços em volta do texto de **Model**. Um **Model** vazio utiliza o modelo predefinido do fornecedor e mostra esse ID como sugestão no campo. O resultado indica o nome do modelo testado. Se editar **Model** depois de um teste, o estado mostra `Model changed. Click Test to test this model.`. Abra **API key help** no painel para ver as ligações do fornecedor sobre chaves, faturação e limites de gastos. Um teste falhado mostra a causa (por exemplo, chave rejeitada, modelo desconhecido, faturação, limite de taxa ou rede), o modelo e o anfitrião, o que experimentar e o texto de erro do fornecedor. A chave nunca é mostrada. O registo da aplicação recebe o mesmo texto, para que o possa anexar a um relatório de erro. O fornecedor pode cobrar por este pedido. Desmarque **Offline only** em **Settings > AI** antes de um teste na nuvem. **Remove** elimina apenas a entrada no porta-chaves. Não revoga a chave no fornecedor nem remove uma variável de ambiente.

#### Obter uma chave da Anthropic

1. Inicie sessão na [consola da Anthropic](https://platform.claude.com/settings/keys) e abra **Settings > API keys**.
2. Selecione **Create key**. Dê um nome à chave, por exemplo, **CamCraft on my Mac**. Isto ajuda-o a revogar apenas esta chave mais tarde. Se a consola perguntar **Where does your code run?**, escolha **Somewhere else - Use an API key**. As outras opções não fornecem uma chave.
3. Copie a chave de imediato. Começa por `sk-ant-` e a consola mostra-a apenas uma vez.
4. Cole-a em **Set API key...** no CamCraft e guarde-a.
5. Mantenha-a em segredo. Para a revogar, elimine-a na mesma página de chaves de API.
6. Verifique a [faturação](https://platform.claude.com/settings/billing) e os [limites de gastos](https://platform.claude.com/settings/spend-limits) antes de utilizar. Os pedidos à nuvem consomem créditos.

Consulte as [instruções sobre chaves de API](https://platform.claude.com/docs/en/get-api-key) da Anthropic.

#### Obter uma chave da OpenAI

1. Inicie sessão na [página de chaves de API da OpenAI](https://platform.openai.com/api-keys).
2. Crie uma chave secreta. Dê-lhe um nome, por exemplo, **CamCraft on my Mac**.
3. Copie-a de imediato. Guarde o segredo quando a página o mostrar.
4. Cole-a em **Set API key...** no CamCraft e guarde-a.
5. Mantenha-a em segredo. Para a revogar, elimine-a na mesma página de chaves de API.
6. Verifique a [faturação da API](https://platform.openai.com/settings/organization/billing/overview) e os [limites](https://platform.openai.com/settings/organization/limits) antes de utilizar. Uma subscrição do ChatGPT não fornece créditos de API.

#### Obter uma chave do Gemini

Uma subscrição da aplicação Gemini não inclui uma chave de API. Crie a chave no Google AI Studio com a sua conta Google.

1. Inicie sessão no [Google AI Studio](https://aistudio.google.com/api-keys).
2. Crie uma chave de API para o seu projeto do Google Cloud. Dê-lhe um nome que identifique este computador.
3. Copie a chave e mantenha-a em segredo.
4. Cole-a em **Set API key...** no CamCraft e guarde-a.
5. Para revogar a chave, elimine-a na mesma página de chaves de API.
6. Leia sobre a [faturação da API do Gemini](https://ai.google.dev/gemini-api/docs/billing). Verifique a faturação e as quotas do projeto antes de utilizar.

#### Chaves de ambiente e seleção do modelo

| Opção de fornecedor | Credencial | Modelo predefinido | Configuração |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Selecione esta predefinição para utilizar o modelo predefinido, ou escolha ou escreva outro ID de modelo Claude em **Model**. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Utiliza a Responses API. Um modelo que só suporte Chat Completions não pode ser utilizado. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Selecione esta predefinição para utilizar o modelo predefinido, ou escolha ou escreva outro ID de modelo do Google Gemini. |

Desmarque **Offline only** em **Settings > AI** para utilizar um fornecedor na nuvem. Envie um pedido só de leitura: “Leia o trabalho atual e diga-me qual é a preparação ativa. Não altere nada.” Verifique se a preparação devolvida corresponde à que aparece no Browser.

A aplicação lê primeiro a variável de ambiente não vazia e depois o porta-chaves do sistema operativo. Uma chave de ambiente tem prioridade sobre uma chave guardada, incluindo uma substituta que guarde. Para utilizar a chave guardada, remova a variável do ambiente de arranque da aplicação. Reinicie a aplicação depois de alterar o respetivo ambiente de arranque. Uma aplicação iniciada a partir da Dock normalmente não recebe variáveis da sua shell.

O serviço no porta-chaves é **camcraft-ai**. As contas são **anthropic**, **openai** e **gemini**. O armazenamento nativo utiliza o macOS Keychain, o Windows Credential Manager ou o Secret Service do freedesktop no Linux. O CamCraft comunica uma falha de acesso ao porta-chaves, identificando a falha pelo nome. As chaves não são guardadas no projeto CAM nem no ficheiro de preferências.

#### Pedidos de permissão do porta-chaves do sistema operativo

No primeiro **Send** depois de guardar uma chave, o macOS pode indicar que o CamCraft quer utilizar informações confidenciais guardadas em **camcraft-ai**. Pode pedir a palavra-passe do porta-chaves **login**. Normalmente, é a sua palavra-passe de início de sessão no Mac. Introduza-a na janela de pedido do macOS, nunca no campo de chave do CamCraft. Escolha **Always Allow** para permitir as leituras posteriores. **Allow** permite apenas uma leitura, pelo que o macOS pode voltar a perguntar no próximo **Send**. Uma verificação de disponibilidade ou o **Test** também podem originar este pedido.

O CamCraft não tem assinatura de código. Depois de uma atualização, o macOS pode voltar a perguntar porque a aplicação mudou. Isto é esperado.

O Windows guarda a chave no **Credential Manager**. O Windows pode pedir permissão ou autenticação da conta, ou pode permitir o acesso sem perguntar. O Linux utiliza o **Secret Service**, como um porta-chaves do ambiente de trabalho. O ambiente de trabalho pode pedir que desbloqueie o porta-chaves ou que aprove o acesso. Se não houver nenhum Secret Service disponível, o CamCraft comunica que o armazenamento está indisponível.

### Ollama e modo apenas offline

Instale o Ollama a partir da [página de transferência](https://ollama.com/download) e depois inicie-o. Siga o [guia de início rápido](https://docs.ollama.com/quickstart) para instalar um modelo. Por exemplo, execute `ollama pull ornith-1.5:35b` no Terminal. Escolha um modelo que caiba na memória do seu computador.

O Ollama é executado em http://localhost:11434. O painel utiliza o endpoint do Ollama compatível com a OpenAI em http://localhost:11434/v1. O CamCraft não inicia o Ollama. Primeiro, inicie a aplicação Ollama ou execute `ollama serve`. Se a aplicação Ollama estiver na barra de menus, o servidor já está em execução. Se a aplicação não estiver em execução, inicie o servidor com `ollama serve`. Verifique-o com `curl http://localhost:11434/api/version` ou `ollama list`. No Linux, `systemctl status ollama` verifica o serviço instalado. O estado indica o nome de um servidor indisponível ou de um modelo não instalado antes de enviar um prompt. Enquanto o servidor estiver indisponível, o CamCraft volta a verificá-lo a cada 5 segundos. **Test** mostra **Testing...** e, em seguida, um resultado de aprovação ou de falha. Inicie o Ollama se o servidor estiver indisponível. Se o modelo exato indicado em **Model** estiver em falta, instale-o e selecione **Test** novamente.

1. Escolha **Offline local (Ollama)** (ou **Local Prompt-JSON** ou **Local Q&A (Read-Only)**).
2. Deixe **Model** vazio (`Automatic: installed tool-capable model`), ou escolha um modelo instalado em **Choose model**, ou escreva o nome exato dele em **Model**. Selecione **Get Ollama models** para navegar pela biblioteca do Ollama, ou abra **Ollama setup** para ver as ligações de transferência e instalação.
3. Marque **Offline only** em **Settings > AI**. O AI Chat tem uma ligação para essa opção.
4. Envie o pedido só de leitura acima.

Quando **Model** está vazio numa predefinição local, **Send** chama `GET /api/tags` e verifica cada modelo instalado, pela ordem do servidor, com `POST /api/show`. O CamCraft seleciona o primeiro modelo instalado que suporte ferramentas e mantém o modo de confirmação da predefinição selecionada. Um nome explícito em **Model** permanece tal como foi introduzido e nunca é substituído automaticamente. Se a verificação de capacidades de um modelo falhar, o CamCraft verifica os restantes modelos instalados. A descoberta para aos 5 s por pedido e aos 20 s no total. Quando a descoberta verifica todos os modelos instalados sem encontrar um modelo que suporte ferramentas, o CamCraft indica o motivo e sugere `ollama pull ornith-1.5:35b`. Se o tempo total se esgotar, pede-lhe que introduza o nome de um modelo em **Model**. Se o pedido da lista de modelos falhar, pede-lhe que inicie o Ollama e envie novamente. Se um pedido de chat falhar após a seleção automática, o erro indica o `automatic model` que foi escolhido.

Defina estas variáveis de ambiente antes de `ollama serve`:

| Variável | Efeito |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Altera a porta. O cliente precisaria de `http://127.0.0.1:11500/v1`. O painel ainda não tem um campo de endpoint; mantenha o endereço predefinido para o CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Expõe o servidor a outros computadores. Qualquer pessoa nessa rede pode utilizá-lo. O painel local do CamCraft liga-se apenas ao loopback; ainda não consegue ligar-se a um servidor GPU remoto. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Dá mais espaço de contexto à lista de ferramentas. Utilize se o computador tiver memória suficiente. Um contexto pequeno pode truncar as ferramentas. |
| `OLLAMA_KEEP_ALIVE=30m` | Mantém o modelo carregado entre as mensagens. Isto evita um recarregamento a cada Send. |

Com **Offline local (Ollama)**, o CamCraft pergunta ao Ollama, em cada **Send**, o que o modelo indicado consegue fazer. Um modelo com ferramentas altera o projeto. Um modelo sem ferramentas propõe alterações, e o utilizador confirma cada uma. Um modelo que não consegue conversar é recusado, e a mensagem indica o nome dele. **Local Prompt-JSON** pergunta sempre antes de cada edição no documento. **Local Q&A (Read-Only)** não executa nenhuma ferramenta e apresenta uma faixa de aviso. Estes dois mantêm o seu modo com qualquer modelo do Ollama.

O conjunto local de ferramentas inclui `rename_operation`, `edit_tool` e `set_work_material`. Por isso, um modelo local pode mudar o nome de uma operação, editar uma ferramenta e definir o material da peça. Estas ferramentas mantêm as verificações, a confirmação e a anulação habituais.

**Offline only** encontra-se em **Settings > AI** e é guardada nas preferências da aplicação. Bloqueia as predefinições de nuvem antes de um pedido sair da aplicação. O cliente HTTP também restringe a ligação a endpoints de loopback. Não configura um agente externo: defina separadamente o modelo e a política de rede desse agente.

### Outros ambientes de execução locais: limitação atual

A biblioteca de fornecedores define estes endpoints:

| Ambiente de execução | Endpoint | Limitação de configuração no painel distribuído |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | O endereço base do ambiente de execução é http://127.0.0.1:8888. Não existe uma predefinição selecionável no painel. |
| LM Studio | http://localhost:1234/v1 | Não existe uma predefinição selecionável no painel. |
| llama-server | http://127.0.0.1:8080/v1 | A predefinição de chamada de ferramentas da biblioteca espera que o ambiente de execução seja iniciado com **--jinja**. Não existe uma predefinição selecionável no painel. |

O painel não tem um campo de endpoint. As três opções locais do painel ligam-se todas ao Ollama. Iniciar o Unsloth Studio, o LM Studio ou o llama-server não faz com que o painel se ligue a ele. Nesta versão, não existe uma configuração do painel suportada para estes ambientes de execução. Utilize um agente MCP externo compatível, se este suportar o seu ambiente de execução. Configure essa ligação no agente externo. A opção **--jinja** pertence ao llama-server, não ao CamCraft.

### O que um turno de chat no modo Native envia

No modo Native, cada turno envia a lista de ferramentas e um prompt de sistema curto com três partes: as regras MCP partilhadas (o texto que `camcraft-cli mcp prompt` imprime), as regras do chat e uma linha sobre o documento aberto. As regras do chat dizem que `params` é um único objeto plano que nunca é encapsulado no nome do tipo, que `source` é `"stock"` ou um nome de modelo ou de perfil do documento, que se deve utilizar `edit_operation` em vez de eliminar e adicionar, e que se deve perguntar ao utilizador antes de uma eliminação. A linha do documento indica as unidades, os modelos, os perfis, as ferramentas e as operações (as operações com os respetivos tipos), no máximo vinte nomes em cada lista e depois "and N more (see get_job)" (e mais N, consulte get_job). O prompt está limitado a 4,000 (quatro mil) caracteres porque acompanha todos os pedidos. Com estes nomes, um modelo tem de adivinhar menos nomes e formatos de parâmetros. Os modos Prompt-JSON e Read-Only não foram alterados.

Em **Offline local (Ollama)**, o modo de um turno depende do modelo. Antes de construir o conteúdo das ferramentas, e enquanto a predefinição não fixar um modo, o processo de trabalho consulta o Ollama sobre o modelo uma vez em cada turno: um modelo com ferramentas recebe o modo Native, e um modelo de chat sem ferramentas recebe o modo Prompt-JSON. Um erro nessa consulta interrompe o turno, e um modelo que não consegue conversar é recusado, e a mensagem indica o nome dele. **Local Prompt-JSON** e **Local Q&A (Read-Only)** mantêm o seu próprio modo, e a consulta nunca seleciona o modo só de leitura. A lista de fornecedores tem uma única linha da OpenAI, **OpenAI (ChatGPT models)**.

### Servidores MCP externos nas preferências

O ficheiro de preferências pode listar servidores MCP externos em `externalMcpServers`. Cada entrada tem um `id` (o espaço de nomes das respetivas ferramentas, que passam a aparecer como `<id>__<tool>`), um `command` que é iniciado diretamente, sem shell, os seus `args` e `enabled`, que está desativado por predefinição; o CamCraft inicia apenas uma entrada com `enabled: true`. O CamCraft tem um cliente stdio para eles, mas não existe uma página de definições para eles e o painel de chat ainda não os utiliza. O processo filho recebe um ambiente limpo: apenas passa uma pequena lista de nomes (PATH, HOME, USER, LANG, a pasta temporária e o ecrã, com os equivalentes no Windows), além dos nomes que a entrada lista em `passEnv`. `passEnv` contém apenas nomes de variáveis, nunca valores. Uma linha de comando que pareça conter um segredo é recusada. Uma entrada também pode conter `trustedHash`, `allowCloudData` e `allowReadOnlyAuto`; o CamCraft armazena-os e ainda não atua com base neles. Uma entrada que o CamCraft recuse fica fora da lista que o CamCraft utiliza, com uma nota quando as preferências são carregadas. O ficheiro mantém o texto da entrada, inalterado, até que o próprio utilizador edite a lista.

## Ligar um agente externo

Siga [Configuração de um cliente MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) para ver os caminhos dos executáveis instalados e exemplos completos, nos modos headless ou attached, para Claude Code, Claude Desktop, Codex CLI e Cursor. Essa página também explica os ficheiros de configuração, a utilização de aspas, os reinícios e as falhas de ligação. Outros clientes, como o Gemini CLI ou o Antigravity CLI, precisam de suporte a MCP local via stdio; utilize as instruções de configuração atuais desses clientes com a mesma ponte.

Escolha o modo **attached** para um trabalho que possa acompanhar. A configuração inicia `camcraft-ui --mcp-port 7777` e, em seguida, o cliente inicia `camcraft-cli mcp --connect 127.0.0.1:7777` com os caminhos instalados. O agente partilha o documento aberto e o respetivo histórico de anulação. O modo headless mantém um documento separado, não o que está na janela. Confirme a ligação com a [primeira verificação](#first-check) antes de uma edição. A aplicação fica à escuta apenas em loopback e serve um cliente de cada vez. Desligue o primeiro cliente antes de ligar outro. Um cliente inativo é desligado após cinco minutos sem um pedido completo.

### Scripts no modo headless

Para um documento independente, sem janela da aplicação, registe o mesmo servidor apenas com o argumento **mcp**, ou inicie:

```text
camcraft-cli mcp
```

O servidor lê uma mensagem JSON-RPC por linha da entrada padrão. Escreve as respostas do protocolo na saída padrão. Um script tem de manter o processo ativo durante todo o trabalho, enviar os pedidos por ordem e verificar cada resposta antes de enviar um pedido dependente.

Inicialize a sessão, envie a notificação de inicialização concluída e, em seguida, peça o esquema atual do servidor em execução:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Os exemplos abaixo são pedidos `tools/call` individuais. Normalmente, um agente externo fá-los por si. Um script no modo headless pode enviá-los diretamente. O modo headless não tem um pedido de confirmação no painel, pelo que o operador do script tem de controlar os caminhos dos ficheiros e o pós-processamento. Guarde o projeto antes de o processo terminar se precisar de manter o respetivo documento.

## Quatro tarefas de CAM resolvidas

Para este exemplo, utilize um suporte em STEP com um fundo de bolsão plano. Verifique as unidades, o alinhamento e as dimensões do suporte antes de começar. A matéria-prima do exemplo tem 100 × 60 × 25 mm, centrada em XY, de Z=0 a Z=25. Tem de envolver a sua peça real. Ajuste estas dimensões e o sistema de coordenadas da peça (WCS) à sua peça em bruto e ao seu dispositivo de fixação da peça. Utilize um documento novo para o exercício.

Cada bloco JSON abaixo é um pedido separado. Substitua o caminho do modelo, o nome no catálogo e o ID do elemento geométrico por valores reais da sua sessão. Os pedidos mostram os argumentos das ferramentas; não afirmam que um determinado suporte, fresa ou máquina seja seguro.

## 1. Importar um modelo e criar uma preparação e a matéria-prima

Prompt no painel: “Importe bracket.step como bracket. Crie uma preparação chamada Top. Defina uma matéria-prima em caixa de 100 por 60 por 25 mm. Coloque a origem da peça no centro do topo da matéria-prima. Mostre-me o resultado e pare antes de adicionar uma operação.”

A importação pede acesso ao ficheiro. Verifique o caminho dele e selecione **Allow**, ou **Deny** se estiver errado.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Verifique na janela a preparação ativa, o posicionamento do modelo, a matéria-prima e o sistema de coordenadas da peça. Uma preparação declarada passa a estar ativa. Os comandos de matéria-prima e de sistema de coordenadas da peça atuam sobre essa preparação. Uma posição diferente do modelo exige um posicionamento da matéria-prima ou um alinhamento diferente; as dimensões da caixa, por si só, não alinham a peça.

## 2. Criar um bolsão numa face selecionada, gerar trajetórias do utensílio e ler os avisos

Selecione na área de visualização o fundo plano do bolsão. Assinale **Attach selection** antes de enviar: “Adicione um 2D Pocket chamado Pocket floor nesta face. Use uma fresa de topo adequada do catálogo. Gere-o, verifique-o e comunique todos os avisos. Não faça o pós-processamento.”

Leia a seleção real e examine as ferramentas e os parâmetros disponíveis:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Use o nome real no catálogo de uma fresa que se ajuste ao bolsão. A operação apresentada como **2D Pocket** usa o tipo **Pocket**. Confirme os parâmetros atuais dela na lista de operações devolvida.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Copie o **model** e o **id** da face selecionada em **geometry_picks**. Em alternativa, use a linha da face correspondente obtida com `list_features`. Substitua o ID abaixo; nunca adivinhe um. Não copie um **name** de apresentação para o campo de ID. O modo headless não tem seleção na área de visualização; por isso, use a lista de elementos geométricos e examine a geometria pretendida antes da geração.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Leia todas as entradas de **findings**: **op**, **move**, **kind**, **message** e **blocks_post**. As ocorrências ao nível do programa podem não ter operação nem movimento. Uma chamada de ferramenta concluída com êxito não prova que o programa é seguro. Resolva as ocorrências impeditivas e examine a trajetória gerada sobre a peça. Consulte [Como ler uma recusa](@/guide/reference/refusals.md).

## 3. Alterar um parâmetro e anular o turno

Primeiro, leia `get_job` e o esquema de parâmetros do tipo. Anote o avanço atual. Num turno separado no painel, peça: “Altere o avanço de Pocket floor para 300 mm/min. Não faça nenhuma outra edição. Indique o valor anterior e o novo.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Verifique o novo valor e se a operação está marcada como desatualizada. Selecione **Undo Turn** nesse turno concluído para reverter de uma só vez todas as alterações dele. Este botão só está disponível enquanto as edições do turno continuam a ser as entradas mais recentes do histórico. Uma edição manual posterior desativa-o; não espere que substitua trabalho posterior. Leia novamente o trabalho para confirmar o avanço original.

Para um agente externo, `undo` anula o último comando, e não um turno de conversa indicado pelo nome. Neste exemplo de uma única edição, uma chamada repõe o avanço:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Não envie também essa chamada depois de usar **Undo Turn**. Isso anularia um comando anterior. Gere novamente e verifique após uma alteração de parâmetro ou uma anulação, sempre que a operação estiver desatualizada.

## 4. Verificar um programa e pós-processar o G-code com confirmação no painel

Primeiro, escolha a máquina e o pós-processador corretos para o comando real. Use as páginas de preparação e de máquina para examinar o curso, as ferramentas, os porta-ferramentas, os dispositivos de fixação da peça, a deslocação do zero peça e os limites. As alterações à máquina também exigem aprovação. Não use um pós-processador conveniente apenas para eliminar uma recusa.

Prompt no painel: “Gere novamente o trabalho e verifique o programa inteiro. Explique cada ocorrência. Se passar, proponha a gravação de bracket.nc com o pós-processador que selecionei. Aguarde a minha confirmação.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Verifique o resultado **ok** do programa inteiro, os problemas de **gate** e os **findings**. Primeiro, resolva todas as ocorrências impeditivas. O exemplo seguinte usa Fanuc apenas quando este corresponde à máquina e ao comando escolhidos; caso contrário, substitua-o pelo nome correto do pós-processador integrado ou pelo caminho .cps correto.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

O painel mostra **Confirmation required**, a ferramenta e os argumentos dela. Examine o destino e o pós-processador. **Allow** permite este pedido; **Deny** recusa-o. O pós-processamento exige sempre aprovação na aplicação em execução. A aprovação não contorna a verificação de libertação do pós-processamento. Uma operação desatualizada, uma invasão da peça, uma colisão ou um limite da máquina excedido continuam a fazer com que a saída seja recusada.

Verifique os caminhos dos ficheiros devolvidos. Examine o programa NC no visualizador de G-code e faça a prova dele na máquina, com o procedimento normal da oficina, antes de maquinar. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).

## Privacidade e resolução de problemas

Os pedidos na nuvem enviam ao fornecedor selecionado o prompt, as descrições das ferramentas e a conversa e os resultados das ferramentas. Um modelo pode ler detalhes do documento através das ferramentas dele. Use um fornecedor na nuvem apenas para dados que tenha permissão para lhe enviar. **Attach selection** é opcional e só se aplica se o ativar. **Attach screenshot** está desativado porque a captura da área de visualização não está disponível. O modo somente offline controla o transporte interno da aplicação, não outros programas nem a atividade de rede deles.

| Sintoma | O que verificar |
|---|---|
| Um modelo não consegue chamar ferramentas | O CamCraft usa alterações propostas para um modelo do Ollama sem ferramentas, e o utilizador confirma cada uma. Escolha um modelo com ferramentas para as executar diretamente. |
| Uma janela de contexto pequena perde detalhes anteriores | Trabalhe em turnos de conversa curtos, com uma só tarefa. Peça novamente o trabalho atual e examine as respostas das ferramentas. Não trate uma resposta incompleta como uma edição concluída. |
| Um erro de ligação recusada ou “could not be reached” (não foi possível aceder) | Primeiro, inicie o runtime local ou o listener da aplicação. Verifique o anfitrião e a porta exatos. As predefinições locais do painel precisam do Ollama na porta 11434. A ponte MCP usa a porta separada da aplicação, 7777 neste guia. |
| HTTP 401 ou 403, ou uma chave rejeitada | Verifique a variável de ambiente ou a conta do porta-chaves indicada, o acesso ao fornecedor e o ID do modelo. Uma chave de ambiente desatualizada tem prioridade sobre o porta-chaves. Reinicie depois de alterar o ambiente de arranque. Não cole a chave na conversa. |
| “offline-only mode blocks cloud provider” (o modo somente offline bloqueia o fornecedor na nuvem) | Escolha uma predefinição local, ou desmarque Offline only quando a utilização da nuvem for intencional. |
| Uma ferramenta é recusada | Leia o motivo indicado pela ferramenta e examine o documento atual. Uma chamada de ferramenta que falhou não é uma edição bem-sucedida. |
| Um agente numa sessão em direto não consegue abrir um projeto | Abra-o você mesmo com File > Open. As sessões em direto recusam a substituição do documento através de `open_project`. |

Algumas ferramentas de leitura, como `list_features`, aceitam `compact` para manter as respostas curtas, e os modelos locais recebem um conjunto base de ferramentas mais pequeno. Este guia descreve os controlos, as flags e as ferramentas que já foram lançados.

<a id="first-check"></a>

## Primeira verificação

Para um cliente externo, examine primeiro nele o estado do servidor CamCraft e a lista de ferramentas. A listagem de ferramentas (`tools/list`) não precisa de nenhum pedido ao modelo nem de uma chamada paga ao fornecedor. Se usar um prompt de agente, o fornecedor dele pode cobrar essa conversa:

> Use apenas o servidor CamCraft. Liste as ferramentas dele e depois chame `list_operation_types` com `{}`. Indique os tipos de operação disponíveis. Não importe, edite, gere, guarde nem pós-processe nada.

Êxito significa uma lista de ferramentas não vazia e um resultado com tipos de operação, parâmetros e valores predefinidos, e não apenas o modelo dizer que se ligou. No modo anexado, chame também `get_job` e compare a preparação devolvida com a janela aberta. Esta operação é só de leitura. No modo headless, é normal um trabalho independente vazio. Nenhuma das duas verificações prova que um programa de maquinagem é seguro. Em caso de falhas, use [Diagnóstico de ligação](@/guide/automate/mcp.md#connection-diagnostics). Para o painel dentro da aplicação, use o prompt só de leitura sobre o trabalho atual, na configuração do fornecedor acima; a configuração do cliente externo não configura o AI Chat.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
