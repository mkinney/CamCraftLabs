+++
title = "Agentes de IA (MCP)"
description = "Deixe um agente de IA operar o CamCraft: configuração, modos de execução, ferramentas, anulação e segurança."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

O CamCraft inclui um servidor [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Um agente de IA ligado a ele pode construir um trabalho da mesma forma que o utilizador o faria na janela: importar um modelo, definir a matéria-prima, adicionar ferramentas e operações, gerar trajetórias do utensílio, verificá-las, pós-processar o programa NC e anular o que fez. Cada alteração feita por um agente executa o mesmo comando anulável que a janela utiliza, pelo que as verificações e o histórico de anulação se comportam de forma idêntica.

## Iniciar o servidor

O servidor faz parte da ferramenta de linha de comandos:

```
camcraft-cli mcp
```

Comunica em JSON-RPC 2.0 através da entrada e saída padrão, uma mensagem por linha (o transporte stdio do MCP), pelo que nada mais é impresso no stdout. Normalmente, não o executa manualmente: um cliente MCP inicia-o como processo filho e comunica com ele.

### Modos de execução

| Modo | Arranque | O que o agente opera |
|---|---|---|
| **Sem interface** | `camcraft-cli mcp` | Um documento mantido em memória pelo servidor. Sem janela. |
| **Ligado à aplicação aberta** | Inicie a aplicação com `camcraft-ui --mcp-port <port>` (ou defina `CAMCRAFT_MCP_PORT`); depois, o cliente executa `camcraft-cli mcp --connect 127.0.0.1:<port>` | O documento na janela aberta, em tempo real: acompanha o trabalho do agente, e os passos dele entram no histórico de anulação da janela. |

O modo ligado está desativado, a menos que o solicite. A aplicação escuta apenas no endereço de loopback (127.0.0.1), serve um cliente de cada vez e, por predefinição, desliga um cliente que não envie nenhuma linha completa durante 300 segundos. Uma sessão `--mcp-port` ativa também cede o lugar ao fim de 30 minutos (ou ao fim de `--mcp-idle-timeout`, quando este for mais longo) se outro cliente estiver à espera para se ligar. Um cliente em fila que enviou uma mensagem antes de um fecho limpo continua a contar como estando à espera, porque o TCP não consegue distinguir um fecho limpo de um fecho apenas do lado de escrita que aguarda uma resposta. A porta `0` escolhe uma porta livre.

Defina `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` para um período de inatividade mais longo. `CAMCRAFT_MCP_IDLE_TIMEOUT` fornece o mesmo valor; a opção prevalece. Utilize segundos inteiros não negativos que caibam num inteiro sem sinal de 64 bits. `0` desativa a expiração por inatividade, incluindo após a autenticação na ligação da interface (UI), e desativa a cedência da sessão ao fim de 30 minutos. Uma variável de ambiente em branco utiliza a predefinição. Um valor inválido interrompe o arranque com um erro que o identifica. A ligação da interface (UI) continua a exigir um hello válido no prazo de cinco segundos. Os limites de linha, a exclusividade de um único cliente e o encerramento mantêm-se inalterados. Defina esta opção na aplicação, não na ponte stdio. A ponte não volta a ligar-se automaticamente quando a aplicação fecha uma ligação.

<a id="setting-up-an-mcp-client"></a>

### Configurar um cliente MCP

Utilize um servidor **stdio local** no seu cliente. O cliente inicia `camcraft-cli`; não introduza o endereço TCP da aplicação como URL HTTP ou SSE. O modo ligado continua a utilizar a CLI como ponte stdio.

Estas instruções foram verificadas com o código-fonte do CamCraft posterior à v0.26.0 e com a documentação dos clientes indicada nas ligações. Os menus dos clientes podem mudar.

#### Localizar o executável instalado

Utilize o caminho completo, não um comando sem caminho que dependa do PATH do cliente. Mantenha a instalação completa, incluindo os respetivos recursos (assets).

| Sistema operativo e instalação | Caminho da CLI | Caminho da aplicação para o modo ligado |
|---|---|---|
| macOS, aplicação movida para `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Instalador do Windows, pasta predefinida por utilizador | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Zip portátil para Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB ou RPM | `/usr/lib/camcraft/camcraft-cli` (também acessível pelo wrapper `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (também acessível pelo wrapper `/usr/bin/camcraft`) |
| Tarball para Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

No macOS, uma localização diferente da aplicação altera o prefixo. O instalador do Windows faz, por predefinição, uma instalação por utilizador. Já o modo **all users** dele propõe `%ProgramFiles%\camcraft`. Qualquer uma das duas pastas pode ser alterada. Utilize a pasta real indicada no destino do atalho. Expanda `%LOCALAPPDATA%` ou `%ProgramFiles%` para o caminho completo antes de o colocar numa entrada do cliente; estas abreviaturas da tabela não são variáveis de cliente portáveis. Um arquivo portátil pode ser extraído para qualquer local. Para AppImage, Flatpak ou Snap, utilize o mecanismo de arranque do respetivo pacote; não presuma que o executável interno dele tem o caminho do tarball.

As pastas do Windows e do Linux precisam de `assets/posts` e `assets/machines` ao lado do executável. O pacote do macOS mantém-nos em `Contents/Resources/assets`. As ligações simbólicas para o executável instalado são suportadas desde a v0.25.0. Uma **cópia** apenas do binário não é uma instalação: não consegue encontrar esses recursos. Não mova o binário para fora da respetiva pasta.

Os exemplos abaixo utilizam o caminho do macOS. Substitua-o pelo caminho da sua instalação antes de utilizar. Em JSON, aplique o escape às barras invertidas do Windows, por exemplo `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. Em TOML, uma cadeia literal como `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` não precisa de barras invertidas duplicadas. Não coloque aspas de shell dentro de um valor de comando JSON ou TOML.

#### Escolher entre sem interface e ligado

| Cliente | Configuração sem interface | Configuração ligada |
|---|---|---|
| Claude Code | `claude mcp add` com o argumento final `mcp`, apresentado abaixo | O mesmo comando com `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | A mesma entrada com `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | A mesma tabela com `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | A mesma entrada com `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Para o modo **ligado**, inicie primeiro a aplicação instalada. Num Terminal do macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

No Linux, coloque entre aspas o caminho completo da aplicação instalada da mesma forma. No Windows PowerShell, use o operador de chamada e o seu caminho real, por exemplo:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Mantenha esta aplicação aberta. Use a mesma porta na configuração do cliente. Desligue os outros clientes ligados: a aplicação atende um de cada vez. Para a porta `0`, leia no registo da aplicação a porta selecionada e substitua `7777` abaixo. O modo sem interface gráfica não precisa da aplicação e não partilha o documento nem o histórico de anulação da janela aberta. Cada processo sem interface gráfica mantém o seu próprio documento na memória. Guarde o projeto explicitamente se precisar de conservar as edições posteriores depois de o processo terminar.

#### Claude Code

Execute **um** destes comandos na sua shell. As opções antes de `--` pertencem ao Claude Code; o comando e os argumentos depois dele pertencem ao CamCraft. O âmbito de utilizador guarda a entrada em `~/.claude.json`, para todos os projetos.

Sem interface gráfica:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Ligado:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

No Windows, use o mesmo comando com o caminho de um executável do Windows entre aspas. Não coloque `&` antes desse caminho: quem o executa é o Claude Code, não o PowerShell. Para mudar de modo, remova a entrada antiga com `claude mcp remove --scope user camcraft` e depois adicione a outra forma. Inicie uma nova sessão do Claude Code. Use `claude mcp get camcraft` ou `/mcp` para verificar o estado da ligação e as permissões das ferramentas. Consulte a [referência de MCP do Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Abra **Settings > Developer > Edit Config**. Integre a entrada `camcraft` no objeto `mcpServers` existente; mantenha os seus outros servidores.

| SO | Ficheiro de configuração |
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

Ligado, depois de iniciar a escuta da aplicação:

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

Guarde, feche completamente o Claude Desktop e volte a abri-lo. Verifique em **Connectors** se aparecem as ferramentas do CamCraft. O próprio CamCraft não precisa de Node.js nem de um wrapper `npx`. Consulte o [guia oficial de configuração de servidor local](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Integre **uma** tabela em `~/.codex/config.toml` (ou na configuração no seu `CODEX_HOME` personalizado). Não declare a mesma tabela duas vezes. O ficheiro `.codex/config.toml` de um projeto fidedigno também pode conter essa entrada.

Sem interface gráfica:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Ligado:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Inicie uma nova sessão do Codex. `codex mcp list` mostra os servidores registados; use `/mcp` no cliente de terminal para ver as ferramentas disponíveis. Consulte a [referência de MCP do Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Use `.cursor/mcp.json` no projeto, ou `~/.cursor/mcp.json` para todos os projetos neste computador. Integre o servidor no objeto existente. Estas são definições locais do editor/CLI, não a configuração de um Cloud Agent alojado.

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

Ligado:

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

Guarde o ficheiro. Verifique o servidor nas definições de MCP do Cursor, ative-o e volte a ligá-lo se necessário. Mantenha a aprovação de ferramentas ativada durante a primeira verificação. Consulte a [referência de MCP do Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnóstico da ligação

| Sintoma | Verificação e ação |
|---|---|
| Executável não encontrado, `ENOENT`, ou o processo não arranca | Verifique o caminho completo a partir do ambiente do cliente. Mantenha os espaços dentro de uma única cadeia de comando. No Windows, use `camcraft-cli.exe`. O PATH de um terminal pode ser diferente do PATH de um cliente de ambiente de trabalho. |
| `no posts folder found` ou `no machines folder found` | Reponha o pacote completo. Use o respetivo executável instalado ou uma ligação simbólica, não um binário copiado. Uma lista de ferramentas obtida com êxito não prova, por si só, que os recursos de pós-processamento estão presentes. |
| `camcraft-cli: mcp --connect ...` indica que a ligação foi recusada | Primeiro, inicie a aplicação com `--mcp-port 7777`. Use a porta correspondente. Não configure HTTP/SSE. |
| O cliente ligado fica à espera ou desliga-se | Desligue o outro cliente. Volte a ligar após o tempo limite de inatividade de cinco minutos. Verifique o registo da aplicação e o registo de MCP do cliente. |
| Nenhuma ferramenta depois de uma edição da configuração | Verifique a sintaxe JSON/TOML, reinicie ou volte a ligar o cliente e verifique nele o estado do servidor e as permissões. |
| Uma ferramenta recusa o caminho de um ficheiro | Leia o motivo indicado. Use um caminho absoluto no computador que executa o servidor. Verifique o acesso e as restrições da ferramenta. Na janela aberta da aplicação, `open_project` e `new_document` recusam-se a substituir o documento aberto; use File > Open ou File > New na aplicação. Não enfraqueça uma recusa para fazer passar um teste. |

## O que um agente pode fazer

O fluxo habitual é `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. A resposta do servidor à primeira mensagem do cliente indica isso mesmo, e `get_job` devolve o documento inteiro em qualquer momento. A lista de ferramentas atual e oficial é a que a chamada `tools/list` do cliente devolver; os grupos abaixo são as ferramentas do `main` atual.

| Área | Ferramentas |
|---|---|
| Documento e histórico | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Ajuda | `list_tips` |
| Modelos, grupos de modelos e geometrias partilhadas | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Perfis DXF e SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Texto para gravação | `insert_text` |
| Operações rápidas (formas definidas por cotas) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Texto com tipo de letra de contorno (formas fechadas) | `insert_outline_text` |
| Preparações e deslocações do zero peça | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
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
| Encaixe de peças em chapa (disposição sem estado) | `nest_sheet` |
| Inclusão ou remoção de um furo selecionado numa lista de furos | `add_picked_hole`, `remove_picked_hole` |
| Plano inclinado (3+2) de uma operação planar a partir de uma face plana selecionada | `set_tilt_from_face` |
| Seleção de geometria | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Gerar, verificar, pós-processar | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Inspeção nominal Agie | `create_agie_inspection`, `export_agie_inspection` |
| Importação de medições de apalpador | `import_probe_results` |

As ferramentas de separadores de documentos só funcionam no modo ligado, com a janela da aplicação em execução. `list_documents` devolve IDs estáveis e identifica o separador ativo. `activate_document` e `close_document` recusam a ação enquanto um pós-processamento está a ser executado ou a parar. As outras ferramentas MCP atuam no separador ativo; as mudanças de separador na interface gráfica não são comunicadas ao agente. O trabalho em espera aguarda até que o seu separador volte a estar ativo.

Uma geometria partilhada é uma lista de seleção com nome que as operações poderão partilhar; as operações ainda não podem ser associadas a ela. `create_shared_geometry` recebe `picks` (IDs de `list_features` em modelos de peças ou perfis DXF; as repetições exatas são descartadas) e um rótulo opcional, e atribui à geometria uma chave `GeometryN` estável. As ferramentas de mudar o nome e de eliminar aceitam a chave ou o rótulo. Mudar o nome mantém a chave e as seleções; eliminar não altera nenhum modelo, e anular traz de volta as seleções dela. Cada alteração é um único passo de anulação, e uma seleção inválida, um rótulo em branco ou já usado ou um nome desconhecido é recusado, com uma mensagem que indica o item pelo nome, sem qualquer alteração. `list_shared_geometries` é só de leitura. As geometrias partilhadas são guardadas no ficheiro do projeto; um projeto que contenha uma delas não pode ser aberto por uma versão mais antiga do programa.

`list_tips` devolve as dicas de Help como dados. É só de leitura e não altera o documento nem o histórico de anulação. As mesmas quatro dicas estão em **Help > Tips** na janela, e a página inicial pode mostrar uma dica por baixo das ações normais. A dica da página inicial fica oculta enquanto está em execução uma geração, uma importação, um trabalho de IA ou um pré-cálculo da matéria-prima. **Don't show again** fica guardado nas preferências de cada utilizador, e **Help > Tips** continua disponível e pode repor a dica da página inicial. **Show me** abre a página do guia correspondente a uma dica.

`finish_setup_guide` cria uma nova preparação numa única chamada. O seu `builtin` ou `path` opcional dá à preparação uma máquina própria, e o seu `post` opcional (o nome de um pós-processador integrado obtido de `list_posts`) dá-lhe um pós-processador próprio; se `post` for omitido, a preparação segue o pós-processador do documento. Uma chamada que define um pós-processador pede primeiro confirmação, como qualquer mudança de pós-processador.

`list_operation_types` devolve os parâmetros de cada tipo de operação, com os respetivos tipos e valores predefinidos; `list_tool_catalog` e `list_holder_library` devolvem as ferramentas e os porta-ferramentas integrados que um agente pode adicionar. `list_tool_catalog` aceita um filtro: `kind` (por exemplo, `"drill"`), um intervalo `min_diameter` / `max_diameter` em mm, `query` (texto contido no nome) e `compact: true` para linhas curtas. O catálogo completo é demasiado longo para o limite de resposta do painel de chat de IA.

`import_model` responde com `source`, o `path` e o `sha256` do ficheiro ao qual o modelo está associado, tanto numa primeira importação como numa atualização. Aceita ficheiros `.sc` e `.solidcraft` do SolidCraft. Uma atualização também fornece `changes`, torna desatualizadas as operações do modelo e não gera nem pós-processa. `set_model_link` faz parte do conjunto base de ferramentas que o painel AI Chat envia a um modelo local.

`turn_part` roda as peças de uma preparação tal como o fazem as linhas de rotação da página Setups. `deg` são três ângulos em torno de X, Y e Z: as peças rodam **até** esses ângulos, contados a partir da posição em que foram modeladas, ou, com `by: true`, rodam **o valor** desses ângulos a partir de onde estão agora. `pivot` mantém o ponto da peça que está na origem do sistema de coordenadas da peça (`wcs_origin`, a predefinição) ou mantém no lugar o centro dos limites das peças (`part_centre`). `setup` indica a preparação; sem ele, é usada a preparação ativa. Uma chamada é um único passo de anulação. A chamada é recusada, com uma mensagem que indica o item pelo nome, no caso de uma preparação desconhecida, de um `deg` que não sejam três números, de outro pivô, de uma preparação sem peça e de uma rotação que não altere nada.

`add_operation` e `edit_operation` aceitam `rest.source` com qualquer uma das duas palavras que `list_operation_types` lista, `entered_tool` ou `previous_operations`. Uma chave que o grupo rest não tem, como `rest.previous_tool`, continua a ser recusada, com uma mensagem que indica a chave pelo nome.

Numa operação `Drill`, `top_z` é o plano R dos ciclos de furação (onde o movimento em avanço rápido termina e o movimento em avanço de corte começa, e não a boca do furo). Uma nova operação `Drill` predefine `top_z` em 2 mm acima do topo do modelo (ou 2 mm acima do topo da matéria-prima no caso de `add_hole_pattern`). Definir `top_z` no topo de um furo continua a permitir gerar e pós-processar, com uma nota `R plane on hole top:`.

Numa operação `Contour`, `add_operation` e `edit_operation` aceitam os parâmetros opcionais `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, valores predefinidos `0.25`, `1`, `0`) e `finish_feed` (mm/min positivo). Passar `"finish": {}` ativa a sequência de acabamento com os valores predefinidos, `"finish": null` remove-a, `"finish_feed": null` apaga o avanço de substituição, de modo que os passes de acabamento e os passes em vazio (spring passes) herdam `feed`, e omitir qualquer uma das chaves preserva o respetivo valor atual.

`add_accessory` aceita `preset` para um mordente macio, um dos nove tamanhos normalizados (consulte [Fixação da peça](@/guide/set-up/workholding.md)). `add_accessory` e `set_accessory` aceitam `bolt_centres`, `screw` e `material` para um mordente macio; `null` apaga os centros dos parafusos ou o parafuso. Uma predefinição desconhecida, um `preset` noutro tipo de acessório e um material desconhecido são recusados, com uma mensagem que indica o item pelo nome.

### Referência de ferramentas e prompt para modelo local

`camcraft-cli mcp reference` imprime uma tabela Markdown com todas as ferramentas, com os respetivos argumentos e a descrição completa. Lê a mesma tabela que `tools/list`, pelo que nunca fica desatualizada. `camcraft-cli mcp prompt` imprime um prompt compacto para um modelo local (por exemplo, através do Ollama, do LM Studio ou do `llama-server`): as regras de trabalho e, em seguida, uma linha por ferramenta. A predefinição Local Prompt-JSON do painel AI Chat envia as mesmas regras.

### Alinhamento e origens

`align_part_cylinder` recebe um `pick` de parede cilíndrica obtido de `list_features`. Escolha `target: "x"`, `"y"` ou `"z"` (a predefinição é Z). O `flip` opcional inverte o eixo; `angle_deg` roda a peça alinhada em torno dele. Isto altera o alinhamento da peça, não o sistema de coordenadas da peça.

`place_setup_origin` mantém a rotação do sistema de coordenadas da peça. Defina `source` como `model_box` ou `stock_box`, com `point: "corner"` ou `"centre"`. Use `source: "vertex"` com um `pick` de vértice para posicionar a origem num elemento geométrico. Ambas as ferramentas aceitam um `setup` com nome; se for omitido, é usada a preparação ativa. Cada alteração é um único passo de anulação.

### Opções do pós-processador

`get_post_options {}` lê as opções do documento. Indique `setup` para ler as opções resolvidas de uma preparação com nome e o estado `follows_document`. `set_post_options` usa o mesmo destino explícito: sem `setup`, a alteração é feita no documento, mesmo quando outra preparação está ativa. Os campos omitidos mantêm os valores atuais.

Por exemplo, `set_post_options {"setup":"Finish","per_op":true}` dá a Finish as suas próprias opções. `set_post_options {"setup":"Finish","follow":true}` faz com que volte a seguir o documento. Não combine `follow: true` com campos de opções. As opções incluem `skip_stops`, `per_op`, `threading` (`g32` ou `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` e `explain`. Leia `tools/list` para ver os valores aceites.

`detect_holes` indica no seu campo `skipped` os furos que não cria: leia-o antes de presumir que cada furo se tornou uma operação. Um Bore recusado não é substituído silenciosamente por Drill. Com `model`, cada furo tem um `floor`: `through`, `confirmed` ou `unresolved` (uma saída no ar, não um fundo).

### Simulação de NC externo

`simulate_gcode` está disponível através do MCP headless por stdio local. Forneça um ficheiro normal local, fidedigno e em UTF-8, situado no diretório de trabalho do servidor. A verificação do caminho do ficheiro é uma convenção para entradas fidedignas. Uma entrada de diretório pode mudar entre a verificação e a abertura. Os ficheiros estão limitados a 16 MiB e a um orçamento do analisador de 100,000 (cem mil) movimentos. Os ciclos fixos contam pela sua expansão estimada antes de serem executados. Passe `path` e a `initial_position_mm` real como `[X, Y, Z]` no sistema de coordenadas de trabalho do primeiro movimento. Use `tool_map` para associar um número de ferramenta do programa a uma ferramenta do documento, por exemplo `{"7":"EM-0400-2FL"}`. Os restantes números T usam os números de ferramenta do documento. Indique `setup` para selecionar uma preparação com nome ou omita-o para usar a preparação ativa. A predefinição de `dialect` é `rs274`. Consulte `tools/list` para ver os dialetos de código G ISO de fresagem suportados. O PICOMAX Klartext está fora do âmbito desta ferramenta.

A resposta inclui as contagens de secções e de movimentos, a matéria-prima amostrada e o desvio quando a preparação tem um alvo. As constatações indicam os números das linhas de origem, quando disponíveis. Os problemas e as notas relativos a todo o programa descrevem verificações que não têm linha de origem ou que não puderam ser feitas. Os dispositivos de fixação da peça são avaliados pelas suas malhas fechadas, como em `verify`, pelo que uma ferramenta pode passar pela abertura de um torno para máquinas. Um dispositivo de fixação da peça sem malha fechada é avaliado pela sua caixa delimitadora. O relatório deixa intactos o documento e as respetivas operações geradas.

### Scripts de pós-processador

`list_posts {}` lista os pós-processadores integrados e os ficheiros `.cps` do utilizador. Cada linha indica os tipos de máquina suportados, as unidades do programa, a extensão do ficheiro e as opções declaradas. `select_post {"post":"Haas"}` seleciona o pós-processador do documento num único passo de anulação. Indique o caminho de um ficheiro `.cps` para um script personalizado ou `null` para o predefinido.

`preview_post` executa um script e devolve o texto do programa sem gravar um ficheiro. Indique `source` ou `path`, e um `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Omita `sample` para usar as operações do documento e as respetivas máquinas montadas. Indique `machine` apenas para uma amostra. Um erro de script devolve `ok: false` e a linha do erro, contada a partir de um. `findings` apresenta os avisos no formato das constatações de `verify`.

Quando a barreira de verificação do programa ou um aviso recusa `post` ou `preview_post`, a resposta mantém o seu texto e acrescenta conteúdo estruturado: `reason` (o mesmo texto) e `findings`, no formato das constatações de `verify`. Um `post` escrito apresenta os seus próprios avisos em `findings`.

`save_post_script {"file":"my-post","source":"..."}` guarda em `CAMCRAFT_POSTS` ou em `camcraft/posts` na pasta de dados do utilizador. Indique um nome de ficheiro simples. Use `"overwrite": true` para substituir um ficheiro existente. A aplicação em execução pede confirmação antes de guardar ou selecionar um pós-processador. Inicie o servidor headless (`camcraft-cli mcp`) com `--allow-post-save` para permitir guardar.

`get_readback {}` executa o pós-processador montado do documento sem gravar um ficheiro. Pode verificar um programa do pós-processador integrado Heidenhain Klartext, desde que o programa esteja num sistema de coordenadas suportado. O relatório consultivo indica `verdict`, `blocks_post`, `findings` e o número de constatações omitidas (`more`). Cada constatação indica uma regra, a gravidade, a linha do programa ou `null`, e uma mensagem. Para uma saída não suportada, o veredito é `not-checked` e o relatório indica o motivo. Se o pós-processador recusar o programa, a ferramenta devolve essa recusa. A resposta de `post` inclui um relatório `readback` do programa que gravou, incluindo quando é usada uma substituição do pós-processador.

<a id="agie-nominal-inspection"></a>

### Inspeção nominal Agie

Monte o modelo Classic 2S na preparação ativa. Coloque um DXF no topo de uma caixa de referência de 10 mm e defina a origem Z da peça no topo dessa caixa. Use `list_features` para identificar a cadeia fechada. Passe o ID dela, o nome do desenho, o nome da operação, a ferramenta de fio de 0.25 mm e o centro do furo de 3 mm para `create_agie_inspection`. As coordenadas de início são XY globais em milímetros. A operação não tem condição de maquinagem e pode ser guardada e reaberta.

Chame `export_agie_inspection` com o nome da operação guardada e um novo diretório. A última parte do nome do diretório fornece o nome base do ficheiro DOS em maiúsculas. O equivalente na CLI é `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. O formulário de criação da versão de secretária encontra-se em **Setup → Post → Agie nominal inspection**. Selecione a operação guardada para usar **Export Agie inspection setup**.

Importe a geometria ISO e mantenha o respetivo SBR junto do SBL durante a importação do script. Crie uma nova peça e confirme que há zero passos de trabalho. A peça nativa tem comprimento e largura zero porque o XY da matéria-prima física é desconhecido. O contorno usa o ponto zero da peça do projeto. O Z da matéria-prima física e o deslocamento sem limites de máquina declarados continuam por verificar. O trabalho seleciona a predefinição do comando para a entrada/saída perpendicular do fio. A fixação, as trajetórias reais de entrada e de saída e as definições efetivas de erosão continuam por verificar.

No Classic 2S offline, a verificação formal do trabalho indica tecnologia indefinida (`Technologie: te definiëren`). A verificação da peça inteira também indica que as suas dimensões são demasiado pequenas (`Dimensions X, Y, Z: Waarde te laag`), porque a peça de inspeção regista zero para o comprimento e a largura desconhecidos.

### Trabalho de simulação

`export_sim_job` grava o trabalho de simulação de uma preparação num `directory` novo ou vazio; `setup` é necessário quando o projeto tem mais do que uma. É a mesma exportação de [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), que lista os ficheiros e as recusas. Não altera nenhum documento.

### Bibliotecas de ferramentas e tabelas de ferramentas da máquina

`import_tool_library` e `export_tool_library` aceitam ficheiros `.camtools` nativos, bem como tabelas de ferramentas `.csv` do Tormach PathPilot e bibliotecas `.TCM` do Hurco WinMax. Passe, opcionalmente, `format` (`"auto"`, `"camtools"`, `"pathpilot"` ou `"hurco"`) e `units` (`"mm"` ou `"inch"`; para as tabelas do comando CNC, a predefinição são as unidades do documento). Uma exportação `.TCM` da Hurco recusa uma ferramenta cujo porta-ferramenta não declara o comprimento de referência (um perfil desenhado, um corpo importado, uma pilha de componentes): exporte essa ferramenta para `.camtools`. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) para ver a correspondência dos campos e as recusas.

### Componentes e conjuntos de ferramentas

Uma ferramenta de pastilhas intercambiáveis pode ser construída a partir de componentes: um porta-ferramenta ou adaptador, um corpo de fresa com alojamentos para pastilhas e uma pastilha. `list_tool_components` lista os componentes integrados, a sua biblioteca de componentes e os componentes do documento. Com `compatible_with`, mantém apenas os componentes que se ajustam a um componente dado, por exemplo os corpos de fresa que aceitam uma pastilha. `set_tool_assembly` empilha componentes do documento numa ferramenta, e o diâmetro, o raio de canto e o corpo do porta-ferramenta da ferramenta resultam da pilha. `get_tool_assembly` lê de volta a pilha. `upsert_tool_component` edita um componente partilhado, e todas as ferramentas construídas com ele mudam no mesmo passo de anulação. `set_tool_component_mesh` dá a um componente o seu corpo a partir de um ficheiro STEP, STL ou OBJ, posicionado pelo seu referencial de montagem, tal como um corpo de fuso ou de torno. `edit_user_holder` edita um porta-ferramenta pela sua forma (cone, grampo, furo, comprimento de referência, nariz e maior diâmetro), como faz o formulário de porta-ferramenta, num único passo de anulação. `sync_tool_component` traz para o documento a cópia de um componente que está na biblioteca. `save_library_component` e `delete_library_component` alteram o ficheiro da sua biblioteca de componentes. São edições de ficheiro e não podem ser anuladas. Os componentes integrados são só de leitura.

### Geração em segundo plano e cancelamento

No modo **Headless** (`camcraft-cli mcp`), `generate` é executado numa thread de trabalho em segundo plano (uma operação de cada vez, pela ordem do programa, para `generate {}` sem nome, ignorando as operações que já estão atualizadas ou que foram removidas antes da sua vez). O modo ligado (`--connect`) continua a ser síncrono.

Uma operação recusada não interrompe um `generate` sem nome: todas as operações posteriores continuam a ser geradas, e cada geração é um passo real, que pode ser anulado, como na aplicação. A chamada responde então com um erro que indica o nome de cada operação recusada, uma linha para cada uma, pela ordem do programa, e uma última linha `generated: A, B` com as operações que foram geradas. Um `generate` com nome volta a gerar as operações que nomeia, seja qual for o estado delas. `cam.generate()` num script funciona da mesma forma. Para reconstruir todas as operações, atualizadas ou não, consulte [Regenerar tudo](@/guide/automate/mcp-regenerate-all.md).

Enquanto um worker headless de `generate` está em execução:

- As outras chamadas respondem imediatamente na thread da sessão, pelo que as respostas JSON-RPC podem chegar fora da ordem dos pedidos (a correspondência é feita por `id`).
- `get_job` lê imediatamente o documento ativo e indica o estado atual da operação (`"never"` ou `"stale"`) até o worker terminar e entregar a trajetória (`"ok"`).
- `save_project` responde imediatamente e grava o documento no estado em que se encontra, sem a trajetória do utensílio ainda não entregue (continuam a aplicar-se as regras normais de só de leitura e de `overwrite` para ficheiro desatualizado).
- Um segundo `generate` é recusado enquanto um worker está ativo, incluindo enquanto um worker cancelado ainda está a parar (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` e `new_document` são recusados enquanto um worker está em execução (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Editar ou anular a operação de destino enquanto o respetivo worker está em execução é permitido, mas, quando o worker termina, o CamCraft verifica se a operação e a trajetória em cache ainda correspondem ao que foi preparado para a geração; se tiverem mudado, o resultado é descartado e `generate` responde com um erro (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Eliminar a operação de destino enquanto o respetivo worker está em execução (`delete_operation`, um `undo` da sua adição ou uma mudança de nome) interrompe a geração. A chamada que a removeu responde primeiro. Em seguida, `generate` responde imediatamente com um erro (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), com uma linha `not generated: A, B` para as operações em fila que deixa por gerar. O worker é cancelado como descrito abaixo e liberta a sua vaga quando chega ao ponto de cancelamento seguinte.
- Enviar a notificação JSON-RPC `notifications/cancelled` com `{ "requestId": <id> }` cancela o `generate` headless correspondente: as operações restantes em fila são removidas, não é enviada qualquer resposta para a notificação nem para o ID do pedido cancelado, e qualquer resultado em curso é descartado sem alterar o documento nem o histórico de anulação. Os geradores com suporte verificam o cancelamento de forma cooperativa para parar mais cedo e libertar a vaga do worker: a sequência de níveis do bolsão 3D e os anéis de waterline em cada nível Z, a família raster (Parallel, Scallop, Blend e Swarf) na linha seguinte, o loft do Morph no nível seguinte, os passes de Pencil e Corner na aresta ou no troço seguinte, a verificação do encabadouro e do porta-ferramenta feita pelo verificador em cada altura de corte, e os limites de início e de pós-rest de um trabalho de geração. Um gerador cancelado não devolve nenhuma trajetória do utensílio. Os restantes passes terminam a etapa atual antes de libertar a vaga, pelo que um segundo `generate` pode ser recusado durante algum tempo. No EOF da entrada padrão, o servidor espera que um worker ativo não cancelado termine e escreva a sua resposta antes de sair.

### Aninhamento em chapas

`nest_sheet` distribui peças 2D por chapas retangulares e responde com a disposição como uma proposta sem estado: os posicionamentos em cada chapa, as contagens e o aproveitamento, e as peças não posicionadas com o motivo indicado pelo solver. Cada posicionamento indica `tx`, `ty`, `angle_deg` e `mirrored`. Aplique-os por esta ordem: espelhe em X (`x` para `-x`) quando `mirrored` estiver definido, depois rode no sentido anti-horário em torno da origem das coordenadas da peça segundo o ângulo `angle_deg` e, por fim, desloque por `tx` e `ty`. Para uma peça espelhada a 90 ou 270 graus, uma ordem diferente resulta numa posição diferente.

## Exemplo de sessão

Cada chamada é um `tools/call`; as respostas abaixo estão abreviadas.

1. `import_model { "path": "bracket.step" }` - o modelo é adicionado ao documento.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - matéria-prima para a preparação ativa. Uma caixa ou um cilindro mantém a posição da matéria-prima em caixa ou cilindro da preparação (por exemplo, após `fit_stock`); indique `origin` ([x, y, z], mm) para a posicionar. Uma preparação ainda sem matéria-prima, ou com matéria-prima obtida de um modelo, começa na origem. A matéria-prima obtida de um modelo assenta sobre o respetivo modelo e recusa `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - a ferramenta é incluída no documento.
4. `list_operation_types {}` e depois `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - uma operação criada com os valores predefinidos do tipo. Ainda não foi gerada.
5. `generate {}` - trajetórias do utensílio para todas as operações que não estão atualizadas.
6. `verify {}` - constatações por operação e a autorização de pós-processamento ao nível do programa; `"ok"` só é verdadeiro quando um post seria escrito.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - os nomes dos ficheiros escritos ou os motivos da recusa.
8. `undo {}` - anula a última alteração se o resultado não for o pretendido.

## O painel AI Chat

A janela tem um painel acoplável para conversar com um modelo de IA sem sair da aplicação. Abra-o em **View > Panels > AI Chat**; abre ao lado de Properties. Chama as mesmas ferramentas MCP que um agente externo, pelo que cada edição é um comando que pode ser anulado, com as mesmas verificações.

O que o painel oferece:

- **Provider** e **Model**. Os fornecedores são Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON e Local Q&A (Read-Only). **Choose model** apresenta a lista dos modelos do fornecedor. As linhas por baixo indicam onde o fornecedor é executado e o que o modelo consegue fazer.
- **Offline only** recusa qualquer predefinição na nuvem antes de ser enviado o que quer que seja.
- **Attach selection** envia a seleção atual juntamente com o prompt. Está desligado até o assinalar. **Attach screenshot** está desativado: o painel informa que a captura de ecrã da viewport não está disponível.
- Uma caixa **Prompt** com **Send** e **Cancel**. Cada ferramenta que o modelo chama aparece como um cartão com o respetivo estado.
- Um modelo com ferramentas executa a maioria delas diretamente, mas pede primeiro confirmação para uma ferramenta que faz o pós-processamento, elimina algo (cada ferramenta `delete_`), substitui o documento, lê ou escreve um ficheiro (qualquer chamada com `path` ou `output`), ou altera a máquina, o pós-processador, o trunnion, o trabalho de chapa, o modo de peça no fuso ou a capacidade nominal da fixação da peça. Exemplos: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** e **load_machine**. Um modelo local sem ferramentas, e **Local Prompt-JSON**, pedem confirmação antes de cada ferramenta que altera o documento. **Local Q&A (Read-Only)** não executa nenhuma ferramenta e mostra um aviso. O pedido de confirmação mostra **Confirmation required**, a ferramenta e os respetivos argumentos, com **Allow** e **Deny**. Deny informa o modelo de que o utilizador recusou.
- **Undo Turn** reverte todas as alterações de um turno da conversa com um só clique. Fica desativado, e recusa-se a agir, depois de ter feito manualmente uma edição posterior.

O painel nativo para computador liga-se aos fornecedores na nuvem e ao Ollama local. As chaves são obtidas primeiro das variáveis de ambiente, ou do porta-chaves do sistema operativo através de **Set API key...** no painel. Todas as predefinições locais do painel usam o Ollama, e o painel não tem nenhum campo de endpoint. Consulte [Usar IA com o CamCraft](@/guide/automate/ai.md) para a configuração dos fornecedores, os clientes externos, os limites atuais e quatro tarefas de CAM resolvidas.

## Anular e refazer

Cada ferramenta que faz alterações é um passo de anulação, e `undo` / `redo` percorrem o mesmo histórico que Ctrl+Z / Ctrl+Y. No modo anexado, esse é o histórico da janela aberta, pelo que pode anular manualmente um passo do agente, e o agente pode anular os seus.

## Recusas

Uma ferramenta que não consegue fazer o que lhe foi pedido responde com um erro que indica o nome da ferramenta e o motivo, por exemplo `edit_operation: ...`, e o documento permanece inalterado. Um argumento que a ferramenta não conhece é recusado em vez de ignorado, para que uma gralha nunca seja lida como "done" (concluído). Aplicam-se os mesmos motivos que a janela apresenta: consulte [Como ler uma recusa](@/guide/reference/refusals.md). Uma falha interna inesperada é capturada e comunicada como recusa; não termina a sessão.

`save_project` sobre o último ficheiro aberto ou guardado é recusado quando esse ficheiro foi alterado no disco depois de a sessão o ter aberto ou guardado. Por exemplo, uma segunda janela do CamCraft, um `git pull` ou um colega numa pasta partilhada escreveu nele. O erro indica o nome do ficheiro. Guarde num caminho diferente ou chame a ferramenta novamente com `overwrite: true` para substituir o ficheiro. Na janela, Save mostra um aviso para o mesmo caso.

Algumas edições são bem-sucedidas com um campo `warning` no nível superior em vez de uma recusa. Para um bolsão **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` e `set_operation_area` incluem `"warning"` quando a ferramenta não tem nenhuma posição dentro da região exata que `generate` vai cortar (depois de subtrair o raio da ferramenta e `stock_to_leave`), avisando que `generate` a vai recusar por a região ser mais estreita do que a ferramenta. Em contrapartida, um `edit_operation` numa operação **Slot** que altera `width`, `stock_to_leave` ou `floor_radius` de modo que a ferramenta fique mais larga do que `width - 2 * stock_to_leave` é recusado de imediato e deixa o documento inalterado.

## Segurança

Um agente está sujeito às mesmas regras que o utilizador. `verify` comunica o que bloquearia o pós-processamento, e `post` recusa, indicando os motivos, quando uma operação está desatualizada, quando as verificações da própria operação encontraram algo inseguro, quando a simulação encontra uma invasão da peça pela ferramenta (gouge) ou quando é excedido um limite da máquina. Um agente não tem forma de saltar estas verificações. Um programa pós-processado continua a ter de ser comprovado da forma habitual: examine-o no visualizador de código G e teste-o na máquina (corte em vazio, bloco a bloco, override do avanço reduzido) antes de cortar o material. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Primeira verificação

Primeiro, verifique no cliente o estado do servidor CamCraft e a lista de ferramentas. A listagem de ferramentas (`tools/list`) não precisa de nenhum pedido ao modelo nem de nenhuma chamada a um fornecedor pago. Se usar um prompt de agente, o respetivo fornecedor pode cobrar essa conversa:

> Use apenas o servidor CamCraft. Liste as ferramentas dele e depois chame `list_operation_types` com `{}`. Indique os tipos de operação disponíveis. Não importe, edite, gere, guarde nem pós-processe nada.

Sucesso significa uma lista de ferramentas não vazia e um resultado com os tipos de operação, os parâmetros e os valores predefinidos, e não apenas o modelo a dizer que se ligou. No modo anexado, chame também `get_job` e compare a preparação devolvida com a janela aberta. Esta chamada é apenas de leitura. No modo headless, é normal um trabalho independente vazio. Nenhuma das duas verificações prova que um programa de maquinagem é seguro. Se falhar, leia [Diagnóstico da ligação](#connection-diagnostics) antes de pedir qualquer edição.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
