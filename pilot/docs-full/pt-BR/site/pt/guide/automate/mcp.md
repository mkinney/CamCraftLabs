+++
title = "Agentes de IA (MCP)"
description = "Deixe um agente de IA operar o CamCraft: configuração, modos de execução, ferramentas, desfazer e segurança."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

O CamCraft inclui um servidor [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Um agente de IA conectado a ele pode montar um trabalho da mesma forma que você faria na janela: importar um modelo, definir a matéria-prima, adicionar ferramentas e operações, gerar trajetórias da ferramenta, verificá-las, pós-processar o programa NC e desfazer o que fez. Cada alteração feita por um agente executa o mesmo comando, que pode ser desfeito, usado pela janela; por isso, as verificações e o histórico de desfazer se comportam de forma idêntica.

## Como iniciar o servidor

O servidor faz parte da ferramenta de linha de comando:

```
camcraft-cli mcp
```

Ele se comunica em JSON-RPC 2.0 pela entrada e saída padrão, uma mensagem por linha (o transporte stdio do MCP), de modo que nada mais é impresso no stdout. Normalmente você não o executa manualmente: um cliente MCP o inicia como processo filho e se comunica com ele.

### Modos de execução

| Modo | Inicialização | O que o agente controla |
|---|---|---|
| **Sem interface** | `camcraft-cli mcp` | Um documento mantido na memória pelo servidor. Sem janela. |
| **Conectado ao aplicativo aberto** | Inicie o aplicativo com `camcraft-ui --mcp-port <port>` (ou defina `CAMCRAFT_MCP_PORT`); depois, o cliente executa `camcraft-cli mcp --connect 127.0.0.1:<port>` | O documento na janela aberta, ao vivo: você acompanha o trabalho do agente, e os passos dele entram no histórico de desfazer da janela. |

O modo conectado fica desativado, a menos que você o solicite. O aplicativo escuta apenas no endereço de loopback (127.0.0.1), atende um cliente por vez e, por padrão, desconecta um cliente que não envie nenhuma linha completa por 300 segundos. Uma sessão `--mcp-port` ativa também cede a vez depois de 30 minutos (ou depois de `--mcp-idle-timeout`, quando esse tempo for maior) se outro cliente estiver esperando para se conectar. Um cliente na fila que enviou uma mensagem antes de um fechamento normal ainda conta como em espera, porque o TCP não consegue distinguir um fechamento normal de um meio-fechamento do lado de escrita (half-close) que aguarda uma resposta. A porta `0` escolhe uma porta livre.

Defina `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` para um período de inatividade mais longo. `CAMCRAFT_MCP_IDLE_TIMEOUT` fornece o mesmo valor; a opção prevalece. Use segundos inteiros não negativos que caibam em um inteiro sem sinal de 64 bits. `0` desativa a expiração por inatividade, inclusive após a autenticação no link da interface (UI), e desativa a cessão da sessão após 30 minutos. Uma variável de ambiente em branco usa o padrão. Um valor inválido interrompe a inicialização com um erro que o identifica. O link da interface (UI) continua exigindo um hello válido em até cinco segundos. Os limites de linha, a exclusividade de um único cliente e o encerramento permanecem inalterados. Defina essa opção no aplicativo, não na ponte stdio. A ponte não se reconecta automaticamente quando o aplicativo fecha uma conexão.

<a id="setting-up-an-mcp-client"></a>

### Como configurar um cliente MCP

Use um servidor **stdio local** no seu cliente. O cliente inicia `camcraft-cli`; não informe o endereço TCP do aplicativo como URL HTTP ou SSE. O modo conectado continua usando a CLI como ponte stdio.

Estas instruções foram conferidas com o código-fonte do CamCraft posterior à v0.26.0 e com a documentação dos clientes indicada nos links. Os menus dos clientes podem mudar.

#### Localizar o executável instalado

Use o caminho completo, não um comando sem caminho que dependa do PATH do cliente. Mantenha a instalação completa, incluindo seus recursos (assets).

| Sistema operacional e instalação | Caminho da CLI | Caminho do aplicativo para o modo conectado |
|---|---|---|
| macOS, aplicativo movido para `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Instalador do Windows, pasta padrão por usuário | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Zip portátil para Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB ou RPM | `/usr/lib/camcraft/camcraft-cli` (também acessível pelo wrapper `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (também acessível pelo wrapper `/usr/bin/camcraft`) |
| Tarball para Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

No macOS, um local diferente do aplicativo muda o prefixo. O instalador do Windows faz, por padrão, uma instalação por usuário. Já o modo **all users** dele propõe `%ProgramFiles%\camcraft`. As duas pastas podem ser alteradas. Use a pasta real indicada no destino do atalho. Expanda `%LOCALAPPDATA%` ou `%ProgramFiles%` para o caminho completo antes de colocá-lo em uma entrada do cliente; essas abreviações da tabela não são variáveis de cliente portáveis. Um arquivo compactado portátil pode ser extraído em qualquer lugar. Para AppImage, Flatpak ou Snap, use o mecanismo de inicialização do respectivo pacote; não presuma que o executável interno dele tenha o caminho do tarball.

As pastas do Windows e do Linux precisam de `assets/posts` e `assets/machines` ao lado do executável. O pacote do macOS os mantém em `Contents/Resources/assets`. Links simbólicos para o executável instalado são suportados desde a v0.25.0. Uma **cópia** apenas do binário não é uma instalação: ela não consegue encontrar esses recursos. Não mova o binário para fora da pasta dele.

Os exemplos abaixo usam o caminho do macOS. Substitua-o pelo caminho da sua instalação antes de usar. Em JSON, escape as barras invertidas do Windows, por exemplo `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. Em TOML, uma string literal como `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` não precisa de barras invertidas duplicadas. Não coloque aspas de shell dentro de um valor de comando JSON ou TOML.

#### Escolher entre sem interface e conectado

| Cliente | Configuração sem interface | Configuração conectada |
|---|---|---|
| Claude Code | `claude mcp add` com o argumento final `mcp`, mostrado abaixo | Mesmo comando com `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | Mesma entrada com `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | Mesma tabela com `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | Mesma entrada com `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Para o modo **conectado**, inicie primeiro o aplicativo instalado. Em um Terminal do macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

No Linux, coloque entre aspas o caminho completo do aplicativo instalado da mesma forma. No Windows PowerShell, use o operador de chamada e o seu caminho real, por exemplo:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Mantenha este aplicativo aberto. Use a mesma porta na configuração do cliente. Desconecte os outros clientes conectados: o aplicativo atende um de cada vez. Para a porta `0`, leia no log do aplicativo a porta selecionada e substitua `7777` abaixo. O modo sem interface gráfica não precisa do aplicativo e não compartilha o documento nem o histórico de desfazer da janela aberta. Cada processo sem interface gráfica mantém o próprio documento na memória. Salve o projeto explicitamente se precisar conservar as edições posteriores depois que o processo for encerrado.

#### Claude Code

Execute **um** destes comandos no seu shell. As opções antes de `--` pertencem ao Claude Code; o comando e os argumentos depois dele pertencem ao CamCraft. O escopo de usuário grava a entrada em `~/.claude.json`, para todos os projetos.

Sem interface gráfica:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Conectado:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

No Windows, use o mesmo comando com o caminho de um executável do Windows entre aspas. Não coloque `&` antes desse caminho: quem o executa é o Claude Code, não o PowerShell. Para trocar de modo, remova a entrada antiga com `claude mcp remove --scope user camcraft` e depois adicione a outra forma. Inicie uma nova sessão do Claude Code. Use `claude mcp get camcraft` ou `/mcp` para verificar o estado da conexão e as permissões das ferramentas. Consulte a [referência de MCP do Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Abra **Settings > Developer > Edit Config**. Incorpore a entrada `camcraft` ao objeto `mcpServers` existente; mantenha os seus outros servidores.

| SO | Arquivo de configuração |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Sem interface gráfica:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Conectado, depois de iniciar a escuta do aplicativo:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Salve, feche completamente o Claude Desktop e abra-o novamente. Verifique em **Connectors** se as ferramentas do CamCraft aparecem. O CamCraft em si não precisa de Node.js nem de um wrapper `npx`. Consulte o [guia oficial de configuração de servidor local](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Incorpore **uma** tabela a `~/.codex/config.toml` (ou à configuração no seu `CODEX_HOME` personalizado). Não declare a mesma tabela duas vezes. O arquivo `.codex/config.toml` de um projeto confiável também pode conter essa entrada.

Sem interface gráfica:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Conectado:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Inicie uma nova sessão do Codex. `codex mcp list` mostra os servidores registrados; use `/mcp` no cliente de terminal para ver as ferramentas disponíveis. Consulte a [referência de MCP do Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Use `.cursor/mcp.json` no projeto, ou `~/.cursor/mcp.json` para todos os projetos neste computador. Incorpore o servidor ao objeto existente. Estas são configurações locais do editor/CLI, não a configuração de um Cloud Agent hospedado.

Sem interface gráfica:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Conectado:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Salve o arquivo. Verifique o servidor nas configurações de MCP do Cursor, habilite-o e reconecte-o se necessário. Mantenha a aprovação de ferramentas habilitada durante a primeira verificação. Consulte a [referência de MCP do Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnóstico de conexão

| Sintoma | Verificação e ação |
|---|---|
| Executável não encontrado, `ENOENT`, ou o processo não inicia | Verifique o caminho completo a partir do ambiente do cliente. Mantenha os espaços dentro de uma única string de comando. No Windows, use `camcraft-cli.exe`. O PATH de um terminal pode ser diferente do PATH de um cliente de desktop. |
| `no posts folder found` ou `no machines folder found` | Restaure o pacote completo. Use o executável instalado dele ou um link simbólico, não um binário copiado. Uma lista de ferramentas obtida com sucesso não prova, por si só, que os recursos de pós-processamento estão presentes. |
| `camcraft-cli: mcp --connect ...` informa que a conexão foi recusada | Primeiro, inicie o aplicativo com `--mcp-port 7777`. Use a porta correspondente. Não configure HTTP/SSE. |
| O cliente conectado fica esperando ou se desconecta | Desconecte o outro cliente. Reconecte após o tempo limite de inatividade de cinco minutos. Verifique o log do aplicativo e o log de MCP do cliente. |
| Nenhuma ferramenta depois de uma edição da configuração | Verifique a sintaxe JSON/TOML, reinicie ou reconecte o cliente e verifique o estado do servidor e as permissões nele. |
| Uma ferramenta recusa o caminho de um arquivo | Leia o motivo informado. Use um caminho absoluto no computador que executa o servidor. Verifique o acesso e as restrições da ferramenta. No modo conectado ao aplicativo em execução, `open_project` e `new_document` se recusam a substituir o documento aberto; use File > Open ou File > New no aplicativo. Não enfraqueça uma recusa para fazer um teste passar. |

## O que um agente pode fazer

O fluxo usual é `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. A resposta do servidor à primeira mensagem do cliente informa isso, e `get_job` retorna o documento inteiro a qualquer momento. A lista de ferramentas atual e oficial é a que a chamada `tools/list` do cliente retornar; os grupos abaixo são as ferramentas do `main` atual.

| Área | Ferramentas |
|---|---|
| Documento e histórico | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Ajuda | `list_tips` |
| Modelos, grupos de modelos e geometrias compartilhadas | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Perfis DXF e SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Texto para gravação | `insert_text` |
| Operações rápidas (formas definidas por cotas) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Texto com fonte de contorno (formas fechadas) | `insert_outline_text` |
| Preparações e deslocamentos de ponto zero | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Dispositivos de fixação da peça e fixação da peça | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Ferramentas e porta-ferramentas | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiais e dados de corte | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Folha de preparação | `export_setup_sheet_pdf` |
| Trabalho de simulação | `export_sim_job` |
| Corpos e números de ferramentas | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Componentes e conjuntos de ferramentas | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operações | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Pastas de padrões | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Padrões de furos a partir de números (sem modelo) | `add_hole_pattern` |
| Aninhamento em chapa (leiaute sem estado) | `nest_sheet` |
| Inclusão ou remoção de um furo selecionado em uma lista de furos | `add_picked_hole`, `remove_picked_hole` |
| Plano inclinado (3+2) de uma operação planar a partir de uma face plana selecionada | `set_tilt_from_face` |
| Seleção de geometria | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Gerar, verificar, pós-processar | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Inspeção nominal Agie | `create_agie_inspection`, `export_agie_inspection` |
| Importação de medições de apalpador | `import_probe_results` |

As ferramentas de abas de documentos só funcionam no modo conectado, com a janela do aplicativo em execução. `list_documents` retorna IDs estáveis e identifica a aba ativa. `activate_document` e `close_document` recusam a ação enquanto um pós-processamento está sendo executado ou interrompido. As outras ferramentas MCP atuam na aba ativa; as trocas de aba na interface gráfica não são comunicadas ao agente. O trabalho em espera aguarda até que a sua aba volte a ficar ativa.

Uma geometria compartilhada é uma lista de seleção com nome que as operações poderão compartilhar; as operações ainda não podem ser vinculadas a ela. `create_shared_geometry` recebe `picks` (IDs de `list_features` em modelos de peças ou perfis DXF; repetições exatas são descartadas) e um rótulo opcional, e dá à geometria uma chave `GeometryN` estável. As ferramentas de renomear e de excluir aceitam a chave ou o rótulo. Renomear mantém a chave e as seleções; excluir não altera nenhum modelo, e desfazer traz de volta as seleções dela. Cada alteração é um único passo de desfazer, e uma seleção inválida, um rótulo em branco ou já usado ou um nome desconhecido é recusado, com uma mensagem que cita o item pelo nome, sem nenhuma alteração. `list_shared_geometries` é somente leitura. As geometrias compartilhadas são salvas no arquivo do projeto; um projeto que contenha uma delas não pode ser aberto por uma versão mais antiga do programa.

`list_tips` retorna as dicas de Help como dados. É somente leitura e não altera o documento nem o histórico de desfazer. As mesmas quatro dicas estão em **Help > Tips** na janela, e a página inicial pode mostrar uma dica abaixo das ações normais. A dica da página inicial fica oculta enquanto uma geração, uma importação, um trabalho de IA ou um pré-cálculo da matéria-prima está em execução. **Don't show again** fica salvo nas preferências de cada usuário, e **Help > Tips** continua disponível e pode restaurar a dica da página inicial. **Show me** abre a página do guia correspondente a uma dica.

`finish_setup_guide` cria uma nova preparação em uma única chamada. Seu `builtin` ou `path` opcional dá à preparação uma máquina própria, e seu `post` opcional (o nome de um pós-processador integrado obtido de `list_posts`) dá a ela um pós-processador próprio; se `post` for omitido, a preparação segue o pós-processador do documento. Uma chamada que define um pós-processador pede confirmação antes, como qualquer mudança de pós-processador.

`list_operation_types` retorna os parâmetros de cada tipo de operação, com os respectivos tipos e valores padrão; `list_tool_catalog` e `list_holder_library` retornam as ferramentas e os porta-ferramentas integrados que um agente pode adicionar. `list_tool_catalog` aceita um filtro: `kind` (por exemplo, `"drill"`), uma faixa `min_diameter` / `max_diameter` em mm, `query` (texto contido no nome) e `compact: true` para linhas curtas. O catálogo inteiro é longo demais para o limite de resposta do painel de chat de IA.

`import_model` responde com `source`, o `path` e o `sha256` do arquivo ao qual o modelo está vinculado, tanto em uma primeira importação quanto em uma atualização. Aceita arquivos `.sc` e `.solidcraft` do SolidCraft. Uma atualização também fornece `changes`, torna desatualizadas as operações do modelo e não gera nem pós-processa. `set_model_link` faz parte do conjunto básico de ferramentas que o painel AI Chat envia a um modelo local.

`turn_part` gira as peças de uma preparação como fazem as linhas de giro da página Setups. `deg` são três ângulos em torno de X, Y e Z: as peças giram **até** esses ângulos, contados a partir da posição em que foram modeladas, ou, com `by: true`, giram **o valor** desses ângulos a partir de onde estão agora. `pivot` mantém o ponto da peça que está na origem do sistema de coordenadas da peça (`wcs_origin`, o padrão) ou mantém no lugar o centro dos limites das peças (`part_centre`). `setup` indica a preparação; sem ele, é usada a preparação ativa. Uma chamada é um único passo de desfazer. A chamada é recusada, com uma mensagem que cita o item pelo nome, no caso de uma preparação desconhecida, de um `deg` que não sejam três números, de outro pivô, de uma preparação sem peça e de um giro que não altere nada.

`add_operation` e `edit_operation` aceitam `rest.source` com qualquer uma das duas palavras que `list_operation_types` lista, `entered_tool` ou `previous_operations`. Uma chave que o grupo rest não tem, como `rest.previous_tool`, continua sendo recusada, com uma mensagem que cita a chave pelo nome.

Em uma operação `Drill`, `top_z` é o plano R dos ciclos de furação (onde o movimento em avanço rápido termina e o movimento em avanço de corte começa, e não a boca do furo). Uma nova operação `Drill` define `top_z` por padrão em 2 mm acima do topo do modelo (ou 2 mm acima do topo da matéria-prima no caso de `add_hole_pattern`). Definir `top_z` no topo de um furo ainda permite gerar e pós-processar, com uma nota `R plane on hole top:`.

Em uma operação `Contour`, `add_operation` e `edit_operation` aceitam os parâmetros opcionais `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, valores padrão `0.25`, `1`, `0`) e `finish_feed` (mm/min positivo). Passar `"finish": {}` ativa a sequência com os valores padrão, `"finish": null` a remove, `"finish_feed": null` apaga o avanço substituto, de modo que os passes de acabamento e os passes em vazio (spring passes) herdam `feed`, e omitir qualquer uma das chaves preserva o valor atual dela.

`add_accessory` aceita `preset` para um mordente macio, um dos nove tamanhos padronizados (consulte [Fixação da peça](@/guide/set-up/workholding.md)). `add_accessory` e `set_accessory` aceitam `bolt_centres`, `screw` e `material` para um mordente macio; `null` apaga os centros dos parafusos ou o parafuso. Uma predefinição desconhecida, um `preset` em outro tipo de acessório e um material desconhecido são recusados, com uma mensagem que cita o item pelo nome.

### Referência de ferramentas e prompt para modelo local

`camcraft-cli mcp reference` imprime uma tabela Markdown com todas as ferramentas, com seus argumentos e sua descrição completa. Ele lê a mesma tabela que `tools/list`, portanto nunca fica desatualizado. `camcraft-cli mcp prompt` imprime um prompt compacto para um modelo local (por exemplo, por meio do Ollama, do LM Studio ou do `llama-server`): as regras de trabalho e, em seguida, uma linha por ferramenta. A predefinição Local Prompt-JSON do painel AI Chat envia as mesmas regras.

### Alinhamento e origens

`align_part_cylinder` recebe um `pick` de parede cilíndrica obtido de `list_features`. Escolha `target: "x"`, `"y"` ou `"z"` (o padrão é Z). O `flip` opcional inverte o eixo; `angle_deg` gira a peça alinhada em torno dele. Isso altera o alinhamento da peça, não o sistema de coordenadas da peça.

`place_setup_origin` mantém a rotação do sistema de coordenadas da peça. Defina `source` como `model_box` ou `stock_box`, com `point: "corner"` ou `"centre"`. Use `source: "vertex"` com um `pick` de vértice para posicioná-lo em um recurso. As duas ferramentas aceitam um `setup` nomeado; se for omitido, é usada a preparação ativa. Cada alteração é um único passo de desfazer.

### Opções do pós-processador

`get_post_options {}` lê as opções do documento. Informe `setup` para ler as opções resolvidas de uma preparação nomeada e o estado `follows_document`. `set_post_options` usa o mesmo alvo explícito: sem `setup`, a alteração é feita no documento, mesmo quando outra preparação está ativa. Os campos omitidos mantêm seus valores atuais.

Por exemplo, `set_post_options {"setup":"Finish","per_op":true}` dá a Finish suas próprias opções. `set_post_options {"setup":"Finish","follow":true}` faz com que volte a seguir o documento. Não combine `follow: true` com campos de opções. As opções incluem `skip_stops`, `per_op`, `threading` (`g32` ou `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` e `explain`. Leia `tools/list` para ver os valores aceitos.

`detect_holes` informa em seu campo `skipped` os furos que não cria: leia-o antes de supor que cada furo se tornou uma operação. Um Bore recusado não é substituído silenciosamente por Drill. Com `model`, cada furo tem um `floor`: `through`, `confirmed` ou `unresolved` (uma saída no ar, não um fundo).

### Simulação de NC externo

`simulate_gcode` está disponível no MCP headless por stdio local. Forneça um arquivo comum local, confiável e em UTF-8, dentro do diretório de trabalho do servidor. A verificação do caminho é uma convenção para entradas confiáveis. Uma entrada de diretório pode mudar entre a verificação e a abertura. Os arquivos são limitados a 16 MiB e a um orçamento do analisador de 100,000 (cem mil) movimentos. Os ciclos fixos contam pela sua expansão estimada antes de serem executados. Passe `path` e a `initial_position_mm` real como `[X, Y, Z]` no sistema de coordenadas de trabalho do primeiro movimento. Use `tool_map` para associar um número de ferramenta do programa a uma ferramenta do documento, por exemplo `{"7":"EM-0400-2FL"}`. Os demais números T usam os números de ferramenta do documento. Informe `setup` para selecionar uma preparação nomeada ou omita-o para usar a preparação ativa. O padrão de `dialect` é `rs274`. Consulte `tools/list` para ver os dialetos de código G ISO de fresagem compatíveis. O PICOMAX Klartext está fora do escopo desta ferramenta.

A resposta inclui as contagens de seções e de movimentos, a matéria-prima amostrada e o desvio quando a preparação tem um alvo. As constatações trazem os números das linhas de origem quando disponíveis. Os problemas e as notas referentes ao programa inteiro descrevem verificações que não têm linha de origem ou que não puderam ser feitas. Os dispositivos de fixação da peça são avaliados por suas malhas fechadas, como em `verify`, portanto uma ferramenta pode passar pelo vão de uma morsa. Um dispositivo de fixação da peça sem malha fechada é avaliado por sua caixa delimitadora. O relatório deixa intactos o documento e suas operações geradas.

### Scripts de pós-processador

`list_posts {}` lista os pós-processadores integrados e os arquivos `.cps` do usuário. Cada linha informa os tipos de máquina compatíveis, as unidades do programa, a extensão do arquivo e as opções declaradas. `select_post {"post":"Haas"}` seleciona o pós-processador do documento em um único passo de desfazer. Informe o caminho de um arquivo `.cps` para um script personalizado ou `null` para o padrão.

`preview_post` executa um script e retorna o texto do programa sem gravar um arquivo. Informe `source` ou `path`, e um `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Omita `sample` para usar as operações do documento e suas máquinas montadas. Informe `machine` somente para uma amostra. Um erro de script retorna `ok: false` e a linha do erro, contada a partir de um. `findings` fornece os avisos no mesmo formato dos apontamentos de `verify`.

Quando a barreira de verificação do programa ou um aviso recusa `post` ou `preview_post`, a resposta mantém o seu texto e acrescenta conteúdo estruturado: `reason` (o mesmo texto) e `findings`, no formato dos apontamentos de `verify`. Um `post` que gravou o arquivo lista os seus próprios avisos em `findings`.

`save_post_script {"file":"my-post","source":"..."}` salva em `CAMCRAFT_POSTS` ou em `camcraft/posts` na pasta de dados do usuário. Informe um nome de arquivo simples. Use `"overwrite": true` para substituir um arquivo existente. O aplicativo em execução pede confirmação antes de salvar ou selecionar um pós-processador. Inicie o servidor headless (`camcraft-cli mcp`) com `--allow-post-save` para permitir o salvamento.

`get_readback {}` executa o pós-processador montado do documento sem gravar um arquivo. Ele pode verificar um programa do pós-processador Heidenhain Klartext integrado em um sistema de coordenadas compatível. O relatório consultivo informa `verdict`, `blocks_post`, `findings` e o número de constatações omitidas (`more`). Cada constatação informa uma regra, a gravidade, a linha do programa ou `null`, e uma mensagem. Para uma saída não compatível, o veredito é `not-checked` e o relatório informa o motivo. Se o pós-processador recusar o programa, a ferramenta retorna essa recusa. A resposta de `post` inclui um relatório `readback` do programa que ele gravou, inclusive quando é usada uma substituição do pós-processador.

<a id="agie-nominal-inspection"></a>

### Inspeção nominal Agie

Monte o modelo Classic 2S na preparação ativa. Coloque um DXF no topo de uma caixa de referência de 10 mm e defina a origem Z da peça no topo dessa caixa. Use `list_features` para identificar a cadeia fechada. Passe o ID dela, o nome do desenho, o nome da operação, a ferramenta de fio de 0.25 mm e o centro do furo de 3 mm para `create_agie_inspection`. As coordenadas de início são XY globais em milímetros. A operação não tem condição de usinagem e pode ser salva e reaberta.

Chame `export_agie_inspection` com o nome da operação salva e um novo diretório. A última parte do nome do diretório fornece o nome base do arquivo DOS em maiúsculas. O equivalente na CLI é `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. O formulário de criação para desktop fica em **Setup → Post → Agie nominal inspection**. Selecione a operação salva para usar **Export Agie inspection setup**.

Importe a geometria ISO e mantenha o respectivo SBR ao lado do SBL durante a importação do script. Crie uma nova peça e confirme que há zero etapas de trabalho. A peça nativa tem comprimento e largura zero porque o XY da matéria-prima física é desconhecido. O contorno usa o ponto zero da peça do projeto. O Z da matéria-prima física e o curso sem limites de máquina declarados continuam não verificados. O trabalho seleciona a entrada perpendicular padrão do controle. A fixação, as trajetórias reais de entrada e saída e os ajustes efetivos de erosão continuam não verificados.

No Classic 2S offline, a verificação formal do trabalho informa tecnologia indefinida (`Technologie: te definiëren`). A verificação da peça inteira também informa que suas dimensões são pequenas demais (`Dimensions X, Y, Z: Waarde te laag`), porque a peça de inspeção registra zero para o comprimento e a largura desconhecidos.

### Trabalho de simulação

`export_sim_job` grava o trabalho de simulação de uma preparação em um `directory` novo ou vazio; `setup` é necessário quando o projeto tem mais de uma. É a mesma exportação de [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), que lista os arquivos e as recusas. Ele não altera nenhum documento.

### Bibliotecas de ferramentas e tabelas de ferramentas da máquina

`import_tool_library` e `export_tool_library` aceitam arquivos `.camtools` nativos, bem como tabelas de ferramentas `.csv` do Tormach PathPilot e bibliotecas `.TCM` do Hurco WinMax. Passe, opcionalmente, `format` (`"auto"`, `"camtools"`, `"pathpilot"` ou `"hurco"`) e `units` (`"mm"` ou `"inch"`; para as tabelas do comando, o padrão são as unidades do documento). Uma exportação `.TCM` da Hurco recusa uma ferramenta cujo porta-ferramenta não declara o comprimento de referência (um perfil desenhado, um corpo importado, uma pilha de componentes): exporte essa ferramenta para `.camtools`. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) para ver o mapeamento dos campos e as recusas.

### Componentes e conjuntos de ferramentas

Uma ferramenta de pastilhas intercambiáveis pode ser montada a partir de componentes: um porta-ferramenta ou adaptador, um corpo de fresa com alojamentos para pastilhas e uma pastilha. `list_tool_components` lista os componentes integrados, a sua biblioteca de componentes e os componentes do documento. Com `compatible_with`, mantém somente os componentes que se encaixam em um componente dado, por exemplo os corpos de fresa que aceitam uma pastilha. `set_tool_assembly` empilha componentes do documento em uma ferramenta, e o diâmetro, o raio de canto e o corpo do porta-ferramenta da ferramenta resultam da pilha. `get_tool_assembly` lê a pilha de volta. `upsert_tool_component` edita um componente compartilhado, e todas as ferramentas montadas com ele mudam no mesmo passo de desfazer. `set_tool_component_mesh` dá a um componente seu corpo a partir de um arquivo STEP, STL ou OBJ, posicionado por seu referencial de montagem, como um corpo de fuso ou de torno. `edit_user_holder` edita um porta-ferramenta por sua forma (cone, fixação, furo, comprimento de referência, nariz e maior diâmetro), como faz o formulário de porta-ferramenta, em um único passo de desfazer. `sync_tool_component` traz para o documento a cópia de um componente que está na biblioteca. `save_library_component` e `delete_library_component` alteram o arquivo da sua biblioteca de componentes. São edições de arquivo e não podem ser desfeitas. Os componentes integrados são somente leitura.

### Geração em segundo plano e cancelamento

No modo **Headless** (`camcraft-cli mcp`), `generate` é executado em uma thread de trabalho em segundo plano (uma operação por vez, na ordem do programa, para `generate {}` sem nome, ignorando as operações que já estão atualizadas ou que foram removidas antes da sua vez). O modo conectado (`--connect`) continua síncrono.

Uma operação recusada não interrompe um `generate` sem nome: todas as operações posteriores ainda são geradas, e cada geração é um passo real, que pode ser desfeito, como no aplicativo. A chamada então responde com um erro que informa o nome de cada operação recusada, uma linha para cada, na ordem do programa, e uma última linha `generated: A, B` com as operações que foram geradas. Um `generate` com nome regenera as operações que ele nomeia, qualquer que seja o estado delas. `cam.generate()` em um script funciona da mesma forma. Para recriar todas as operações, atualizadas ou não, consulte [Regenerar tudo](@/guide/automate/mcp-regenerate-all.md).

Enquanto um worker headless de `generate` está em execução:

- As outras chamadas respondem imediatamente na thread da sessão, portanto as respostas JSON-RPC podem chegar fora da ordem das solicitações (a correspondência é feita por `id`).
- `get_job` lê o documento ativo imediatamente e informa o status atual da operação (`"never"` ou `"stale"`) até que o worker termine e entregue a trajetória (`"ok"`).
- `save_project` responde imediatamente e grava o documento no estado em que se encontra, sem a trajetória da ferramenta ainda não entregue (as regras normais de somente leitura e de `overwrite` para arquivo desatualizado continuam valendo).
- Um segundo `generate` é recusado enquanto um worker está ativo, inclusive enquanto um worker cancelado ainda está parando (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` e `new_document` são recusados enquanto um worker está em execução (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Editar ou desfazer a operação de destino enquanto o worker dela está em execução é permitido, mas, quando o worker termina, o CamCraft verifica se a operação e a trajetória em cache ainda correspondem ao que foi preparado para a geração; se tiverem mudado, o resultado é descartado e `generate` responde com um erro (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Excluir a operação de destino enquanto o worker dela está em execução (`delete_operation`, um `undo` da sua adição ou uma mudança de nome) interrompe a geração. A chamada que a removeu responde primeiro. Em seguida, `generate` responde imediatamente com um erro (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), com uma linha `not generated: A, B` para as operações na fila que ele deixa sem gerar. O worker é cancelado como descrito abaixo e libera sua vaga quando chega ao próximo ponto de cancelamento.
- Enviar a notificação JSON-RPC `notifications/cancelled` com `{ "requestId": <id> }` cancela o `generate` headless correspondente: as operações restantes na fila são removidas, nenhuma resposta é enviada para a notificação nem para o ID da requisição cancelada, e qualquer resultado em andamento é descartado sem alterar o documento nem o histórico de desfazer. Os geradores com suporte verificam o cancelamento de forma cooperativa para parar antes e liberar a vaga do worker: a sequência de níveis do bolsão 3D e os anéis de waterline em cada nível Z, a família raster (Parallel, Scallop, Blend e Swarf) na próxima linha, o loft do Morph no próximo nível, os passes de Pencil e Corner na próxima aresta ou no próximo trecho, a verificação da haste e do porta-ferramenta feita pelo verificador em cada altura de corte, e os limites de início e de pós-rest de um trabalho de geração. Um gerador cancelado não retorna nenhuma trajetória da ferramenta. Os demais passes terminam a etapa atual antes de liberar a vaga, portanto um segundo `generate` pode ser recusado por algum tempo. No EOF da entrada padrão, o servidor espera que um worker ativo não cancelado termine e grave sua resposta antes de encerrar.

### Aninhamento em chapas

`nest_sheet` distribui peças 2D em chapas retangulares e responde com o layout como uma proposta sem estado: os posicionamentos em cada chapa, as contagens e o aproveitamento, e as peças não posicionadas com o motivo informado pelo solver. Cada posicionamento informa `tx`, `ty`, `angle_deg` e `mirrored`. Aplique-os nesta ordem: espelhe em X (`x` para `-x`) quando `mirrored` estiver definido, depois gire no sentido anti-horário em torno da origem das coordenadas da peça pelo ângulo `angle_deg` e, por fim, desloque por `tx` e `ty`. Para uma peça espelhada a 90 ou 270 graus, uma ordem diferente resulta em uma posição diferente.

## Exemplo de sessão

Cada chamada é um `tools/call`; as respostas abaixo estão abreviadas.

1. `import_model { "path": "bracket.step" }` - o modelo é adicionado ao documento.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - matéria-prima para a preparação ativa. Uma caixa ou um cilindro mantém a posição da matéria-prima em caixa ou cilindro da preparação (por exemplo, após `fit_stock`); informe `origin` ([x, y, z], mm) para posicioná-la. Uma preparação ainda sem matéria-prima, ou com matéria-prima obtida de um modelo, começa na origem. A matéria-prima obtida de um modelo fica sobre o seu modelo e recusa `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - a ferramenta é incluída no documento.
4. `list_operation_types {}` e depois `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - uma operação criada com os valores padrão do tipo. Ela ainda não foi gerada.
5. `generate {}` - trajetórias da ferramenta para todas as operações que não estão atualizadas.
6. `verify {}` - constatações por operação e a liberação do pós-processamento no nível do programa; `"ok"` só é verdadeiro quando um post seria gravado.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - os nomes dos arquivos gravados ou os motivos da recusa.
8. `undo {}` - desfaz a última alteração se o resultado não for o que você queria.

## O painel AI Chat

A janela tem um painel acoplável para conversar com um modelo de IA sem sair do aplicativo. Abra-o em **View > Panels > AI Chat**; ele abre ao lado de Properties. Ele chama as mesmas ferramentas MCP que um agente externo, portanto cada edição é um comando que pode ser desfeito, com as mesmas verificações.

O que o painel oferece:

- **Provider** e **Model**. Os provedores são Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON e Local Q&A (Read-Only). **Choose model** lista os modelos do provedor. As linhas abaixo informam onde o provedor é executado e o que o modelo pode fazer.
- **Offline only** recusa qualquer predefinição na nuvem antes que algo seja enviado.
- **Attach selection** envia a sua seleção atual junto com o prompt. Fica desativado até que você o marque. **Attach screenshot** está desabilitado: o painel informa que a captura de tela da viewport não está disponível.
- Uma caixa **Prompt** com **Send** e **Cancel**. Cada ferramenta que o modelo chama aparece como um cartão com o seu status.
- Um modelo com ferramentas executa a maioria delas diretamente, mas pede confirmação antes para uma ferramenta que faz o pós-processamento, exclui algo (cada ferramenta `delete_`), substitui o documento, lê ou grava um arquivo (qualquer chamada com `path` ou `output`), ou altera a máquina, o pós-processador, o trunnion, o trabalho de chapa, o modo peça no eixo-árvore ou a capacidade nominal da fixação da peça. Exemplos: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** e **load_machine**. Um modelo local sem ferramentas, e **Local Prompt-JSON**, pedem confirmação antes de toda ferramenta que altera o documento. **Local Q&A (Read-Only)** não executa nenhuma ferramenta e mostra um aviso. O pedido de confirmação mostra **Confirmation required**, a ferramenta e seus argumentos, com **Allow** e **Deny**. Deny informa ao modelo que o usuário recusou.
- **Undo Turn** reverte todas as alterações de um turno do chat com um clique. Ele fica desabilitado, e se recusa a agir, depois que você faz uma edição posterior manualmente.

O painel nativo para desktop se conecta aos provedores na nuvem e ao Ollama local. As chaves vêm primeiro das variáveis de ambiente, ou do chaveiro do sistema operacional por meio de **Set API key...** no painel. Todas as predefinições locais do painel usam o Ollama, e o painel não tem campo de endpoint. Consulte [Usar IA com o CamCraft](@/guide/automate/ai.md) para ver a configuração dos provedores, os clientes externos, os limites atuais e quatro tarefas de CAM resolvidas.

## Desfazer e refazer

Cada ferramenta que faz alterações é um passo de desfazer, e `undo` / `redo` percorrem o mesmo histórico que Ctrl+Z / Ctrl+Y. No modo anexado, esse é o histórico da janela aberta, portanto você pode desfazer manualmente um passo do agente, e o agente pode desfazer os seus.

## Recusas

Uma ferramenta que não consegue fazer o que foi pedido responde com um erro que informa o nome da ferramenta e o motivo, por exemplo `edit_operation: ...`, e o documento permanece inalterado. Um argumento que a ferramenta não conhece é recusado em vez de ignorado, para que um erro de digitação nunca seja lido como "done" (concluído). Valem os mesmos motivos que a janela apresenta: consulte [Como ler uma recusa](@/guide/reference/refusals.md). Uma falha interna inesperada é capturada e informada como recusa; ela não encerra a sessão.

`save_project` sobre o último arquivo aberto ou salvo é recusado quando esse arquivo foi alterado no disco depois que a sessão o abriu ou salvou. Por exemplo, uma segunda janela do CamCraft, um `git pull` ou um colega em uma pasta compartilhada gravou nele. O erro informa o nome do arquivo. Salve em um caminho diferente ou chame a ferramenta novamente com `overwrite: true` para substituir o arquivo. Na janela, Save mostra um aviso para o mesmo caso.

Algumas edições são bem-sucedidas com um campo `warning` no nível superior em vez de uma recusa. Para um **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` e `set_operation_area` incluem `"warning"` quando a ferramenta não tem nenhuma posição dentro da região exata que `generate` vai cortar (depois de subtrair o raio da ferramenta e `stock_to_leave`), avisando que `generate` vai recusá-la por ser mais estreita que a ferramenta. Em contrapartida, um `edit_operation` em uma **Slot** que altera `width`, `stock_to_leave` ou `floor_radius` de modo que a ferramenta fique mais larga que `width - 2 * stock_to_leave` é recusado de imediato e deixa o documento inalterado.

## Segurança

Um agente está sujeito às mesmas regras que você. `verify` informa o que bloquearia o pós-processamento, e `post` recusa, informando os motivos, quando uma operação está desatualizada, quando as verificações da própria operação encontraram algo inseguro, quando a simulação encontra uma invasão da peça pela ferramenta (gouge) ou quando um limite da máquina é excedido. Um agente não tem como pular essas verificações. Um programa pós-processado ainda deve ser comprovado da maneira usual: examine-o no visualizador de código G e teste-o na máquina (corte em vazio, bloco a bloco, override de avanço reduzido) antes de cortar o material. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Primeira verificação

Primeiro, verifique no cliente o status do servidor CamCraft e a lista de ferramentas. A listagem de ferramentas (`tools/list`) não precisa de nenhuma requisição ao modelo nem de chamada a um provedor pago. Se você usar um prompt de agente, o provedor dele pode cobrar por essa conversa:

> Use somente o servidor CamCraft. Liste as ferramentas dele e depois chame `list_operation_types` com `{}`. Informe os tipos de operação disponíveis. Não importe, edite, gere, salve nem pós-processe nada.

Sucesso significa uma lista de ferramentas não vazia e um resultado com os tipos de operação, parâmetros e valores padrão, e não apenas o modelo dizendo que se conectou. No modo anexado, chame também `get_job` e compare a preparação retornada com a janela aberta. Essa chamada é somente leitura. No modo headless, um trabalho independente vazio é normal. Nenhuma das duas verificações comprova que um programa de usinagem é seguro. Se houver falha, leia [Diagnóstico de conexão](#connection-diagnostics) antes de pedir qualquer edição.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
