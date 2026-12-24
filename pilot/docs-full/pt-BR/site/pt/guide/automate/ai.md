+++
title = "Usar IA com o CamCraft"
description = "Configure o AI Chat ou um agente MCP externo, crie um trabalho de CAM, desfaça edições e confirme o pós-processamento."
weight = 3
aliases = ["guide/ai/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Use o **AI Chat** para ter um modelo dentro do aplicativo ou conecte um agente MCP externo à janela aberta. Ambos usam os comandos de documento e as verificações de segurança. Uma resposta da IA é uma proposta. Inspecione os cartões de chamadas de ferramentas, a geometria e as trajetórias da ferramenta antes de aceitar um programa.

## Configurar o painel no aplicativo

Use o aplicativo nativo para desktop. Abra **View > Panels > AI Chat**. Escolha **Provider**, selecione um modelo em **Choose model** ou digite o nome dele em **Model** e escreva em **Prompt**. Selecione **Send** para iniciar uma rodada. **Cancel** interrompe o trabalho restante; depois, inspecione os cartões das chamadas de ferramentas concluídas.

### Provedores na nuvem

Uma chave de API é um segredo que permite ao CamCraft usar a sua conta no provedor. Mantenha-a em segredo, como uma senha. Não a coloque em um prompt de chat nem em um arquivo de projeto. O uso na nuvem pode custar dinheiro, à parte de uma assinatura de chat.

Escolha um **Provider** na nuvem e selecione **Set API key...**. Cole a chave no campo de senha e selecione **Save key** (ou **Cancel key entry** para fechar sem salvar). O CamCraft armazena a chave no chaveiro do sistema operacional. O campo é limpo depois de salvar, de cancelar ou de mudar de provedor. O CamCraft nunca mostra a chave armazenada. Para substituí-la, use **Set API key...** novamente.

O status aparece quando você escolhe um provedor. **Ready (key from keychain)** ou **Ready (key from environment; overrides the keychain)** significa que o CamCraft encontrou uma chave. Isso não prova que a chave funciona nem que a conta tem créditos. **No key - Set API key...** significa que você precisa adicionar uma chave. **Test** permanece desativado até que o CamCraft encontre uma chave. Selecione **Test** para verificar o acesso com uma pequena solicitação ao modelo selecionado. O CamCraft remove os espaços em volta do texto de **Model**. Um **Model** vazio usa o modelo padrão do provedor e mostra esse ID como dica no campo. O resultado informa o nome do modelo testado. Se você editar **Model** depois de um teste, o status mostra `Model changed. Click Test to test this model.`. Abra **API key help** no painel para ver os links do provedor sobre chaves, cobrança e limites de gastos. Um teste com falha mostra a causa (por exemplo, chave rejeitada, modelo desconhecido, cobrança, limite de taxa ou rede), o modelo e o host, o que tentar e o texto de erro do provedor. A chave nunca é mostrada. O log do aplicativo recebe o mesmo texto, para que você possa anexá-lo a um relatório de bug. O provedor pode cobrar por essa solicitação. Desmarque **Offline only** em **Settings > AI** antes de um teste na nuvem. **Remove** exclui somente a entrada no chaveiro. Não revoga a chave no provedor nem remove uma variável de ambiente.

#### Obter uma chave da Anthropic

1. Entre no [console da Anthropic](https://platform.claude.com/settings/keys) e abra **Settings > API keys**.
2. Selecione **Create key**. Dê um nome à chave, por exemplo, **CamCraft on my Mac**. Isso ajuda você a revogar somente esta chave mais tarde. Se o console perguntar **Where does your code run?**, escolha **Somewhere else - Use an API key**. As outras opções não fornecem uma chave.
3. Copie a chave imediatamente. Ela começa com `sk-ant-`, e o console a mostra apenas uma vez.
4. Cole-a em **Set API key...** no CamCraft e salve-a.
5. Mantenha-a em segredo. Para revogá-la, exclua-a na mesma página de chaves de API.
6. Verifique a [cobrança](https://platform.claude.com/settings/billing) e os [limites de gastos](https://platform.claude.com/settings/spend-limits) antes de usar. As solicitações à nuvem consomem créditos.

Consulte as [instruções sobre chaves de API](https://platform.claude.com/docs/en/get-api-key) da Anthropic.

#### Obter uma chave da OpenAI

1. Entre na [página de chaves de API da OpenAI](https://platform.openai.com/api-keys).
2. Crie uma chave secreta. Dê um nome a ela, por exemplo, **CamCraft on my Mac**.
3. Copie-a imediatamente. Salve o segredo quando a página o mostrar.
4. Cole-a em **Set API key...** no CamCraft e salve-a.
5. Mantenha-a em segredo. Para revogá-la, exclua-a na mesma página de chaves de API.
6. Verifique a [cobrança da API](https://platform.openai.com/settings/organization/billing/overview) e os [limites](https://platform.openai.com/settings/organization/limits) antes de usar. Uma assinatura do ChatGPT não fornece créditos de API.

#### Obter uma chave do Gemini

Uma assinatura do app Gemini não inclui uma chave de API. Crie a chave no Google AI Studio com a sua conta do Google.

1. Entre no [Google AI Studio](https://aistudio.google.com/api-keys).
2. Crie uma chave de API para o seu projeto do Google Cloud. Dê a ela um nome que identifique este computador.
3. Copie a chave e mantenha-a em segredo.
4. Cole-a em **Set API key...** no CamCraft e salve-a.
5. Para revogar a chave, exclua-a na mesma página de chaves de API.
6. Leia sobre a [cobrança da API do Gemini](https://ai.google.dev/gemini-api/docs/billing). Verifique a cobrança e as cotas do projeto antes de usar.

#### Chaves de ambiente e seleção do modelo

| Opção de provedor | Credencial | Modelo padrão | Configuração |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Selecione esta predefinição para usar o padrão, ou escolha ou digite outro ID de modelo Claude em **Model**. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Usa a Responses API. Um modelo compatível somente com Chat Completions não pode ser usado. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Selecione esta predefinição para usar o padrão, ou escolha ou digite outro ID de modelo do Google Gemini. |

Desmarque **Offline only** em **Settings > AI** para usar um provedor na nuvem. Envie uma solicitação somente de leitura: “Leia o trabalho atual e diga qual preparação está ativa. Não altere nada.” Verifique se a preparação retornada corresponde à que aparece no Browser.

O aplicativo lê primeiro a variável de ambiente não vazia e depois o chaveiro do sistema operacional. Uma chave de ambiente tem prioridade sobre uma chave armazenada, inclusive sobre uma substituta que você salvar. Para usar a chave armazenada, remova a variável do ambiente de inicialização do aplicativo. Reinicie o aplicativo depois de alterar o ambiente de inicialização dele. Um aplicativo iniciado pelo Dock normalmente não recebe variáveis do seu shell.

O serviço no chaveiro é **camcraft-ai**. As contas são **anthropic**, **openai** e **gemini**. O armazenamento nativo usa o macOS Keychain, o Windows Credential Manager ou o Secret Service do freedesktop no Linux. O CamCraft informa uma falha de acesso ao chaveiro identificando a falha pelo nome. As chaves não são armazenadas no projeto CAM nem no arquivo de preferências.

#### Pedidos de permissão do chaveiro do sistema operacional

No primeiro **Send** depois de você armazenar uma chave, o macOS pode informar que o CamCraft quer usar informações confidenciais armazenadas em **camcraft-ai**. Ele pode pedir a senha do chaveiro **login**. Normalmente, é a sua senha de login no Mac. Digite-a na janela de solicitação do macOS, nunca no campo de chave do CamCraft. Escolha **Always Allow** para permitir as leituras posteriores. **Allow** permite apenas uma leitura, portanto o macOS pode perguntar de novo no próximo **Send**. Uma verificação de prontidão ou o **Test** também pode provocar essa solicitação.

O CamCraft não tem assinatura de código. Depois de uma atualização, o macOS pode perguntar de novo porque o aplicativo mudou. Isso é esperado.

O Windows armazena a chave no **Credential Manager**. O Windows pode pedir permissão ou autenticação da conta, ou pode permitir o acesso sem perguntar. O Linux usa o **Secret Service**, como um chaveiro do ambiente de desktop. O ambiente de desktop pode pedir que você desbloqueie o chaveiro ou aprove o acesso. Se nenhum Secret Service estiver disponível, o CamCraft informa que o armazenamento está indisponível.

### Ollama e modo somente offline

Instale o Ollama pela [página de download](https://ollama.com/download) e depois inicie-o. Siga o [guia de início rápido](https://docs.ollama.com/quickstart) para instalar um modelo. Por exemplo, execute `ollama pull ornith-1.5:35b` no Terminal. Escolha um modelo que caiba na memória do seu computador.

O Ollama é executado em http://localhost:11434. O painel usa o endpoint compatível com a OpenAI do Ollama em http://localhost:11434/v1. O CamCraft não inicia o Ollama. Primeiro, inicie o aplicativo Ollama ou execute `ollama serve`. Se o aplicativo Ollama estiver na barra de menus, o servidor já está em execução. Se o aplicativo não estiver em execução, inicie o servidor com `ollama serve`. Verifique-o com `curl http://localhost:11434/api/version` ou `ollama list`. No Linux, `systemctl status ollama` verifica o serviço instalado. O status informa o nome de um servidor indisponível ou de um modelo não instalado antes de você enviar um prompt. Enquanto o servidor estiver indisponível, o CamCraft o verifica novamente a cada 5 segundos. **Test** mostra **Testing...** e depois um resultado de aprovação ou de falha. Inicie o Ollama se o servidor estiver indisponível. Se o modelo exato indicado em **Model** estiver faltando, instale-o e selecione **Test** novamente.

1. Escolha **Offline local (Ollama)** (ou **Local Prompt-JSON** ou **Local Q&A (Read-Only)**).
2. Deixe **Model** vazio (`Automatic: installed tool-capable model`), ou escolha um modelo instalado em **Choose model**, ou digite o nome exato dele em **Model**. Selecione **Get Ollama models** para navegar pela biblioteca do Ollama, ou abra **Ollama setup** para ver os links de download e instalação.
3. Marque **Offline only** em **Settings > AI**. O AI Chat tem um link para essa opção.
4. Envie a solicitação somente de leitura acima.

Quando **Model** está vazio em uma predefinição local, **Send** chama `GET /api/tags` e verifica cada modelo instalado, na ordem do servidor, com `POST /api/show`. O CamCraft seleciona o primeiro modelo instalado com suporte a ferramentas e mantém o modo de confirmação da predefinição selecionada. Um nome explícito em **Model** permanece como foi digitado e nunca é substituído automaticamente. Se a verificação de capacidades de um modelo falhar, o CamCraft verifica os demais modelos instalados. A descoberta para em 5 s por solicitação e 20 s no total. Quando a descoberta verifica todos os modelos instalados sem encontrar um modelo com suporte a ferramentas, o CamCraft informa o motivo e sugere `ollama pull ornith-1.5:35b`. Se o tempo total se esgotar, ele pede que você digite o nome de um modelo em **Model**. Se a solicitação da lista de modelos falhar, ele pede que você inicie o Ollama e envie novamente. Se uma solicitação de chat falhar após a seleção automática, o erro informa o `automatic model` que foi escolhido.

Defina estas variáveis de ambiente antes de `ollama serve`:

| Variável | Efeito |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Altera a porta. O cliente precisaria de `http://127.0.0.1:11500/v1`. O painel ainda não tem um campo de endpoint; mantenha o endereço padrão para o CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Expõe o servidor a outros computadores. Qualquer pessoa nessa rede pode usá-lo. O painel local do CamCraft se conecta somente ao loopback; ele ainda não consegue se conectar a um servidor GPU remoto. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Dá à lista de ferramentas mais espaço de contexto. Use se o computador tiver memória suficiente. Um contexto pequeno pode truncar as ferramentas. |
| `OLLAMA_KEEP_ALIVE=30m` | Mantém o modelo carregado entre as mensagens. Isso evita uma recarga a cada Send. |

Com **Offline local (Ollama)**, o CamCraft pergunta ao Ollama, a cada **Send**, o que o modelo indicado consegue fazer. Um modelo com ferramentas altera o projeto. Um modelo sem ferramentas propõe alterações, e você confirma cada uma. Um modelo que não consegue conversar é recusado, e a mensagem cita o nome dele. **Local Prompt-JSON** sempre pergunta antes de cada edição no documento. **Local Q&A (Read-Only)** não executa nenhuma ferramenta e exibe um aviso em faixa. Esses dois mantêm seu modo para qualquer modelo do Ollama.

O conjunto local de ferramentas inclui `rename_operation`, `edit_tool` e `set_work_material`. Portanto, um modelo local pode renomear uma operação, editar uma ferramenta e definir o material da peça. Essas ferramentas mantêm as verificações, a confirmação e o desfazer habituais.

**Offline only** fica em **Settings > AI** e é salva nas preferências do aplicativo. Ela bloqueia as predefinições de nuvem antes que uma solicitação saia do aplicativo. O cliente HTTP também restringe a conexão a endpoints de loopback. Ela não configura um agente externo: defina separadamente o modelo e a política de rede desse agente.

### Outros ambientes de execução locais: limitação atual

A biblioteca de provedores define estes endpoints:

| Ambiente de execução | Endpoint | Limitação de configuração no painel distribuído |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | O endereço base do ambiente de execução é http://127.0.0.1:8888. Não há uma predefinição selecionável no painel. |
| LM Studio | http://localhost:1234/v1 | Não há uma predefinição selecionável no painel. |
| llama-server | http://127.0.0.1:8080/v1 | A predefinição de chamada de ferramentas da biblioteca espera que o ambiente de execução seja iniciado com **--jinja**. Não há uma predefinição selecionável no painel. |

O painel não tem um campo de endpoint. Todas as três opções locais do painel se conectam ao Ollama. Iniciar o Unsloth Studio, o LM Studio ou o llama-server não faz o painel se conectar a ele. Nesta versão, não há uma configuração do painel com suporte para esses ambientes de execução. Use um agente MCP externo compatível, se ele tiver suporte ao seu ambiente de execução. Configure essa conexão no agente externo. A opção **--jinja** pertence ao llama-server, não ao CamCraft.

### O que um turno de chat no modo Native envia

No modo Native, cada turno envia a lista de ferramentas e um prompt de sistema curto com três partes: as regras MCP compartilhadas (o texto que `camcraft-cli mcp prompt` imprime), as regras do chat e uma linha sobre o documento aberto. As regras do chat dizem que `params` é um único objeto plano que nunca é encapsulado no nome do tipo, que `source` é `"stock"` ou um nome de modelo ou de perfil do documento, que se deve usar `edit_operation` em vez de excluir e adicionar, e que se deve perguntar a você antes de uma exclusão. A linha do documento cita as unidades, os modelos, os perfis, as ferramentas e as operações (as operações com seus tipos), no máximo vinte nomes em cada lista e depois "and N more (see get_job)" (e mais N, consulte get_job). O prompt é limitado a 4,000 (quatro mil) caracteres porque acompanha todas as solicitações. Com esses nomes, um modelo precisa adivinhar menos nomes e formatos de parâmetros. Os modos Prompt-JSON e Read-Only não foram alterados.

Em **Offline local (Ollama)**, o modo de um turno depende do modelo. Antes de montar o conteúdo das ferramentas, e enquanto a predefinição não fixa um modo, o processo de trabalho consulta o Ollama sobre o modelo uma vez em cada turno: um modelo com ferramentas recebe o modo Native, e um modelo de chat sem ferramentas recebe o modo Prompt-JSON. Um erro nessa consulta interrompe o turno, e um modelo que não consegue conversar é recusado, e a mensagem cita o nome dele. **Local Prompt-JSON** e **Local Q&A (Read-Only)** mantêm seu próprio modo, e a consulta nunca seleciona o modo somente leitura. A lista de provedores tem uma única linha da OpenAI, **OpenAI (ChatGPT models)**.

### Servidores MCP externos nas preferências

O arquivo de preferências pode listar servidores MCP externos em `externalMcpServers`. Cada entrada tem um `id` (o namespace de suas ferramentas, que passam a aparecer como `<id>__<tool>`), um `command` que é iniciado diretamente, sem shell, seus `args` e `enabled`, que vem desativado por padrão; o CamCraft inicia somente uma entrada com `enabled: true`. O CamCraft tem um cliente stdio para eles, mas não há uma página de configurações para eles, e o painel de chat ainda não os usa. O processo filho recebe um ambiente limpo: somente uma pequena lista de nomes é repassada (PATH, HOME, USER, LANG, a pasta temporária e a tela, com seus equivalentes no Windows), além dos nomes que a entrada lista em `passEnv`. `passEnv` contém somente nomes de variáveis, nunca valores. Uma linha de comando que pareça conter um segredo é recusada. Uma entrada também pode conter `trustedHash`, `allowCloudData` e `allowReadOnlyAuto`; o CamCraft os armazena e ainda não age com base neles. Uma entrada que o CamCraft recusa fica fora da lista que o CamCraft usa, com uma observação quando as preferências são carregadas. O arquivo mantém o texto da entrada, inalterado, até que você mesmo edite a lista.

## Conectar um agente externo

Siga [Configuração de um cliente MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) para ver os caminhos dos executáveis instalados e exemplos completos, nos modos headless ou attached, para Claude Code, Claude Desktop, Codex CLI e Cursor. Essa página também explica os arquivos de configuração, o uso de aspas, as reinicializações e as falhas de conexão. Outros clientes, como o Gemini CLI ou o Antigravity CLI, precisam de suporte a MCP local via stdio; use as instruções de configuração atuais deles com a mesma ponte.

Escolha o modo **attached** para um trabalho que você possa acompanhar. A configuração inicia `camcraft-ui --mcp-port 7777` e, em seguida, o cliente inicia `camcraft-cli mcp --connect 127.0.0.1:7777` com os caminhos instalados. O agente compartilha o documento aberto e o histórico de desfazer dele. O modo headless mantém um documento separado, não o que está na janela. Confirme a conexão com a [primeira verificação](#first-check) antes de uma edição. O aplicativo escuta somente no loopback e atende um cliente por vez. Desconecte o primeiro cliente antes de conectar outro. Um cliente ocioso é desconectado após cinco minutos sem uma solicitação completa.

### Scripts no modo headless

Para um documento independente, sem janela do aplicativo, registre o mesmo servidor somente com o argumento **mcp**, ou inicie:

```text
camcraft-cli mcp
```

O servidor lê uma mensagem JSON-RPC por linha da entrada padrão. Ele grava as respostas do protocolo na saída padrão. Um script deve manter o processo ativo durante todo o trabalho, enviar as solicitações em ordem e verificar cada resposta antes de enviar uma solicitação dependente.

Inicialize a sessão, envie a notificação de inicialização concluída e, em seguida, solicite o esquema em tempo real:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Os exemplos abaixo são solicitações `tools/call` individuais. Normalmente, um agente externo as faz por você. Um script no modo headless pode enviá-las diretamente. O modo headless não tem um pedido de confirmação no painel, portanto o operador do script deve controlar os caminhos de arquivos e o pós-processamento. Salve o projeto antes que o processo termine se precisar manter o documento dele.

## Quatro tarefas de CAM resolvidas

Para este exemplo, use um suporte em STEP com um fundo de bolsão plano. Verifique as unidades, o alinhamento e as dimensões dele antes de começar. A matéria-prima do exemplo tem 100 × 60 × 25 mm, centrada em XY, de Z=0 a Z=25. Ela deve envolver a sua peça real. Ajuste essas dimensões e o sistema de coordenadas da peça (WCS) à sua peça em bruto e ao seu dispositivo de fixação da peça. Use um novo documento para o exercício.

Cada bloco JSON abaixo é uma solicitação separada. Substitua o caminho do modelo, o nome no catálogo e o ID da feature por valores reais da sua sessão. As solicitações mostram os argumentos das ferramentas; elas não afirmam que um determinado suporte, fresa ou máquina seja seguro.

## 1. Importar um modelo e criar uma preparação e a matéria-prima

Prompt no painel: “Importe bracket.step como bracket. Crie uma preparação chamada Top. Defina uma matéria-prima em caixa de 100 por 60 por 25 mm. Coloque a origem da peça no centro do topo da matéria-prima. Mostre-me o resultado e pare antes de adicionar uma operação.”

A importação pede acesso ao arquivo. Verifique o caminho dele e selecione **Allow**, ou **Deny** se estiver errado.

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

Verifique na janela a preparação ativa, o posicionamento do modelo, a matéria-prima e o sistema de coordenadas da peça. Uma preparação declarada torna-se ativa. Os comandos de matéria-prima e de sistema de coordenadas da peça atuam sobre essa preparação. Uma posição diferente do modelo exige um posicionamento da matéria-prima ou um alinhamento diferente; as dimensões da caixa, sozinhas, não alinham a peça.

## 2. Criar um bolsão em uma face selecionada, gerar trajetórias de ferramenta e ler os avisos

Selecione na viewport o fundo plano do bolsão. Marque **Attach selection** antes de enviar: “Adicione um 2D Pocket chamado Pocket floor nesta face. Use uma fresa de topo adequada do catálogo. Gere-o, verifique-o e informe todos os avisos. Não faça o pós-processamento.”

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

Use o nome real no catálogo de uma fresa que se ajuste ao bolsão. A operação exibida como **2D Pocket** usa o tipo **Pocket**. Confirme os parâmetros atuais dela na lista de operações retornada.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Copie o **model** e o **id** da face selecionada em **geometry_picks**. Como alternativa, use a linha da face correspondente obtida com `list_features`. Substitua o ID abaixo; nunca adivinhe um. Não copie um **name** de exibição para o campo de ID. O modo headless não tem seleção na viewport; portanto, use a lista de features e examine a geometria pretendida antes da geração.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Leia todas as entradas de **findings**: **op**, **move**, **kind**, **message** e **blocks_post**. Apontamentos no nível do programa podem não ter operação nem movimento. Uma chamada de ferramenta concluída com êxito não prova que o programa é seguro. Resolva os apontamentos impeditivos e examine a trajetória gerada sobre a peça. Consulte [Como ler uma recusa](@/guide/reference/refusals.md).

## 3. Alterar um parâmetro e desfazer o turno

Primeiro leia `get_job` e o esquema de parâmetros do tipo. Anote o avanço atual. Em um turno separado no painel, peça: “Altere o avanço de Pocket floor para 300 mm/min. Não faça nenhuma outra edição. Informe o valor anterior e o novo.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Verifique o novo valor e se a operação está marcada como desatualizada. Selecione **Undo Turn** nesse turno concluído para desfazer de uma só vez todas as alterações dele. Esse botão está disponível somente enquanto as edições do turno continuam sendo as entradas mais recentes do histórico. Uma edição manual posterior o desativa; não espere que ele sobrescreva um trabalho posterior. Leia o trabalho novamente para confirmar o avanço original.

Para um agente externo, `undo` desfaz o último comando, e não um turno de chat indicado pelo nome. Neste exemplo de uma única edição, uma chamada restaura o avanço:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Não envie também essa chamada depois de usar **Undo Turn**. Ela desfaria um comando anterior. Gere novamente e verifique após uma alteração de parâmetro ou um desfazer, sempre que a operação estiver desatualizada.

## 4. Verificar um programa e pós-processar o G-code com confirmação no painel

Primeiro escolha a máquina e o pós-processador corretos para o comando real. Use as páginas de preparação e de máquina para examinar o curso, as ferramentas, os porta-ferramentas, os dispositivos de fixação da peça, o deslocamento de ponto zero e os limites. Alterações na máquina também exigem aprovação. Não use um pós-processador conveniente apenas para eliminar uma recusa.

Prompt no painel: “Gere o trabalho novamente e verifique o programa inteiro. Explique cada apontamento. Se ele passar, proponha gravar bracket.nc com o pós-processador que selecionei. Aguarde a minha confirmação.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Verifique o resultado **ok** do programa inteiro, os problemas de **gate** e os **findings**. Primeiro resolva todos os apontamentos impeditivos. O próximo exemplo usa Fanuc somente quando ele corresponde à máquina e ao comando escolhidos; caso contrário, substitua-o pelo nome correto do pós-processador integrado ou pelo caminho .cps correto.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

O painel mostra **Confirmation required**, a ferramenta e os argumentos dela. Examine o destino e o pós-processador. **Allow** permite esta solicitação; **Deny** a recusa. O pós-processamento sempre exige aprovação no aplicativo em execução. A aprovação não contorna a verificação de liberação do pós-processamento. Uma operação desatualizada, uma invasão da peça, uma colisão ou um limite da máquina excedido ainda fazem a saída ser recusada.

Verifique os caminhos dos arquivos retornados. Examine o programa NC no visualizador de G-code e faça a prova dele na máquina, com o procedimento normal da oficina, antes de usinar. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).

## Privacidade e solução de problemas

As solicitações na nuvem enviam ao provedor selecionado o prompt, as descrições das ferramentas e a conversa/os resultados das ferramentas. Um modelo pode ler detalhes do documento por meio das ferramentas dele. Só use um provedor na nuvem para dados que você tenha permissão de enviar a ele. **Attach selection** é opcional e só vale se você o ativar. **Attach screenshot** está desativado porque a captura da viewport não está disponível. O modo somente offline controla o transporte interno do aplicativo, não outros programas nem a atividade de rede deles.

| Sintoma | O que verificar |
|---|---|
| Um modelo não consegue chamar ferramentas | O CamCraft usa alterações propostas para um modelo do Ollama sem ferramentas, e você confirma cada uma. Escolha um modelo com ferramentas para executá-las diretamente. |
| Uma janela de contexto pequena perde detalhes anteriores | Trabalhe em turnos curtos, com uma só tarefa. Peça novamente o trabalho atual e examine as respostas das ferramentas. Não trate uma resposta incompleta como uma edição concluída. |
| Um erro de conexão recusada ou “could not be reached” (não foi possível acessar) | Primeiro inicie o runtime local ou o listener do aplicativo. Verifique o host e a porta exatos. As predefinições locais do painel precisam do Ollama na porta 11434. A ponte MCP usa a porta separada do aplicativo, 7777 neste guia. |
| HTTP 401 ou 403, ou uma chave rejeitada | Verifique a variável de ambiente ou a conta do chaveiro indicada, o acesso ao provedor e o ID do modelo. Uma chave de ambiente desatualizada tem prioridade sobre o chaveiro. Reinicie depois de alterar o ambiente de inicialização. Não cole a chave na conversa. |
| “offline-only mode blocks cloud provider” (o modo somente offline bloqueia o provedor na nuvem) | Escolha uma predefinição local, ou desmarque Offline only quando o uso da nuvem for intencional. |
| Uma ferramenta é recusada | Leia o motivo indicado pela ferramenta e examine o documento atual. Uma chamada de ferramenta que falhou não é uma edição bem-sucedida. |
| Um agente em uma sessão ao vivo não consegue abrir um projeto | Abra-o você mesmo com File > Open. Sessões ao vivo recusam a substituição do documento por meio de `open_project`. |

Algumas ferramentas de leitura, como `list_features`, aceitam `compact` para manter as respostas pequenas, e os modelos locais recebem um conjunto básico menor de ferramentas. Este guia descreve os controles, os flags e as ferramentas que já foram lançados.

<a id="first-check"></a>

## Primeira verificação

Para um cliente externo, primeiro examine o status do servidor CamCraft nele e a lista de ferramentas. A listagem de ferramentas (`tools/list`) não precisa de nenhuma solicitação ao modelo nem de chamada paga ao provedor. Se você usar um prompt de agente, o provedor dele pode cobrar por essa conversa:

> Use somente o servidor CamCraft. Liste as ferramentas dele e depois chame `list_operation_types` com `{}`. Informe os tipos de operação disponíveis. Não importe, edite, gere, salve nem pós-processe nada.

Êxito significa uma lista de ferramentas não vazia e um resultado com tipos de operação, parâmetros e valores padrão, e não apenas o modelo dizendo que se conectou. No modo anexado, chame também `get_job` e compare a preparação retornada com a janela aberta. Essa chamada é somente leitura. No modo headless, um trabalho independente vazio é normal. Nenhuma das duas verificações prova que um programa de usinagem é seguro. Em caso de falhas, use [Diagnóstico de conexão](@/guide/automate/mcp.md#connection-diagnostics). Para o painel dentro do aplicativo, use o prompt somente leitura sobre o trabalho atual, na configuração do provedor acima; a configuração do cliente externo não configura o AI Chat.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
