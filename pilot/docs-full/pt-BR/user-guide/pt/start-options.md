> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Como iniciar o CamCraft: opções e variáveis de ambiente

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Execute `camcraft-ui --help` para exibir todas as opções de inicialização e todas as variáveis de ambiente. Nenhuma janela é aberta. `camcraft-ui --version` exibe a versão.

Uma opção pode ser informada como `--option value` ou como `--option=value`. Uma opção prevalece sobre a sua variável de ambiente. Uma opção que o programa não conhece gera um erro que a cita pelo nome. Nesse caso, o programa não inicia.

## Opções

| Opção | Valor | Variável de ambiente | Padrão | O que faz |
|---|---|---|---|---|
| `--help`, `-h` | nenhum | nenhum | desativado | Exibe o texto de ajuda e encerra. |
| `--version` | nenhum | nenhum | desativado | Exibe a versão e encerra. |
| `--headless` | nenhum | nenhum | desativado | Executa sem janela: uma breve autoverificação da vista 3D. Com um arquivo, a execução abre esse arquivo e o desenha no lugar do exemplo; um arquivo que não abre faz a execução falhar. |
| `--ui` | `<name>` | nenhum | `egui` | Escolhe a interface. Existe somente `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` ou `gl` | `CAMCRAFT_GPU_BACKEND` | automático | Tenta primeiro este sistema gráfico. |
| `--gpu` | parte do nome de um adaptador | `CAMCRAFT_GPU` | automático | Usa a placa de vídeo cujo nome contém este texto. |
| `--mcp-port` | número de porta | `CAMCRAFT_MCP_PORT` | desativado | Abre o servidor MCP para agentes de IA nesta porta local. |
| `--mcp-idle-timeout` | segundos inteiros (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Janela de inatividade para clientes MCP ativos e clientes autenticados do link de UI. `0` desativa a expiração por inatividade e o limite para ceder a sessão. Uma sessão `--mcp-port` sem token é cedida após 30 minutos (ou após esta janela, se for mais longa) quando outro cliente se conecta. Um cliente na fila que enviou uma mensagem antes de um fechamento normal ainda conta como em espera. A saudação (hello) do link de UI continua tendo o seu prazo de cinco segundos. |
| `--no-activate` | nenhum | nenhum | desativado | Mostra a janela, mas não a coloca em primeiro plano. A janela que tem o foco continua com ele. |
| `--minimized` | nenhum | nenhum | desativado | Inicia com a janela minimizada. Ela não assume o foco e não cobre nenhuma outra janela. Isso também ativa `--no-activate`. |
| `--read-only` | nenhum | nenhum | desativado | Abre o arquivo de projeto somente para leitura. Save não grava por cima do arquivo: ele abre Save As, que grava a sua própria cópia. A barra de título indica somente leitura. Alterações são permitidas. Um arquivo de modelo é importado normalmente. |

## Variáveis de ambiente sem opção correspondente

| Variável | Padrão | O que faz |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Quanto o log registra. `RUST_LOG` é a alternativa usada como reserva. |
| `CAMCRAFT_CONFIG_DIR` | pasta de configurações do usuário | Pasta da lista de arquivos recentes. |
| `CAMCRAFT_MACHINES` | pasta de dados do usuário | Pasta dos arquivos de máquina do usuário. |
| `CAMCRAFT_FIXTURES` | pasta de dados do usuário | Pasta da biblioteca do usuário de dispositivos de fixação da peça. |
| `CAMCRAFT_THEMES` | `assets/themes` ao lado do programa | Pasta que contém os arquivos de tema. |

A tabela de opções está em `crates/ui/src/cli_options.rs`. O texto de ajuda e a verificação de opções leem essa mesma tabela.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
