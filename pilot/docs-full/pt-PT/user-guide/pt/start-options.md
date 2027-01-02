> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Arranque do CamCraft: opções e variáveis de ambiente

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Execute `camcraft-ui --help` para apresentar todas as opções de arranque e todas as variáveis de ambiente. Não é aberta nenhuma janela. `camcraft-ui --version` apresenta a versão.

Uma opção pode ser indicada como `--option value` ou como `--option=value`. Uma opção prevalece sobre a respetiva variável de ambiente. Uma opção que o programa não conhece produz um erro que a indica pelo nome. Nesse caso, o programa não arranca.

## Opções

| Opção | Valor | Variável de ambiente | Predefinição | O que faz |
|---|---|---|---|---|
| `--help`, `-h` | nenhum | nenhum | desativado | Apresenta o texto de ajuda e termina. |
| `--version` | nenhum | nenhum | desativado | Apresenta a versão e termina. |
| `--headless` | nenhum | nenhum | desativado | Executa sem janela: uma breve autoverificação da vista 3D. Com um ficheiro, a execução abre esse ficheiro e desenha-o no lugar do exemplo; um ficheiro que não abre faz a execução falhar. |
| `--ui` | `<name>` | nenhum | `egui` | Escolhe a interface. Só existe `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` ou `gl` | `CAMCRAFT_GPU_BACKEND` | automático | Tenta primeiro este sistema gráfico. |
| `--gpu` | parte do nome de um adaptador | `CAMCRAFT_GPU` | automático | Utiliza a placa gráfica cujo nome contém este texto. |
| `--mcp-port` | número de porta | `CAMCRAFT_MCP_PORT` | desativado | Abre o servidor MCP para agentes de IA nesta porta local. |
| `--mcp-idle-timeout` | segundos inteiros (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Período de inatividade para os clientes MCP em direto e os clientes autenticados da ligação da interface (UI). `0` desativa a expiração por inatividade e o limite de cedência de sessão. Uma sessão `--mcp-port` sem token cede o lugar ao fim de 30 minutos (ou deste período, se for mais longo) quando outro cliente se liga. Um cliente em fila que enviou uma mensagem antes de um fecho limpo continua a contar como estando à espera. O hello da ligação da interface (UI) continua a ter o seu prazo de cinco segundos. |
| `--no-activate` | nenhum | nenhum | desativado | Mostra a janela, mas não a coloca em primeiro plano. A janela que tem o foco mantém-no. |
| `--minimized` | nenhum | nenhum | desativado | Arranca com a janela minimizada. Esta não assume o foco e não tapa nenhuma outra janela. Isto também ativa `--no-activate`. |
| `--read-only` | nenhum | nenhum | desativado | Abre o ficheiro de projeto em modo só de leitura. Save não escreve por cima do ficheiro: abre Save As, que grava a sua própria cópia. A barra de título indica que é só de leitura. São permitidas alterações. Um ficheiro de modelo é importado normalmente. |

## Variáveis de ambiente sem opção correspondente

| Variável | Predefinição | O que faz |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | A quantidade de informação que o registo contém. `RUST_LOG` é a alternativa de recurso. |
| `CAMCRAFT_CONFIG_DIR` | pasta de definições do utilizador | Pasta da lista de ficheiros recentes. |
| `CAMCRAFT_MACHINES` | pasta de dados do utilizador | Pasta dos ficheiros de máquina do utilizador. |
| `CAMCRAFT_FIXTURES` | pasta de dados do utilizador | Pasta da biblioteca de dispositivos de fixação da peça do utilizador. |
| `CAMCRAFT_THEMES` | `assets/themes` junto ao programa | Pasta que contém os ficheiros de tema. |

A tabela de opções está em `crates/ui/src/cli_options.rs`. O texto de ajuda e a verificação de opções leem essa mesma tabela.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=pt&commit=485ba2026fa8702e87091060be95f53cab10e857) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=pt&commit=485ba2026fa8702e87091060be95f53cab10e857).
