> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Inicio de CamCraft: opcións e variables de contorno

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Execute `camcraft-ui --help` para imprimir todas as opcións de inicio e todas as variables de contorno. Non se abre ningunha xanela. `camcraft-ui --version` imprime a versión.

Unha opción pode escribirse como `--option value` ou como `--option=value`. Unha opción prevalece sobre a súa variable de contorno. Unha opción que o programa non coñece produce un erro que a nomea. O programa non se inicia nese caso.

## Opcións

| Opción | Valor | Variable de contorno | Predeterminado | Que fai |
|---|---|---|---|---|
| `--help`, `-h` | ningún | ningún | desactivado | Imprimir o texto de axuda e saír. |
| `--version` | ningún | ningún | desactivado | Imprimir a versión e saír. |
| `--headless` | ningún | ningún | desactivado | Executar sen xanela: unha breve autocomprobación da vista 3D. Cun ficheiro, a execución abre ese ficheiro e debúxao en lugar da mostra; un ficheiro que non se abre fai que a execución falle. |
| `--ui` | `<name>` | ningún | `egui` | Escoller a interface. Só existe `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` ou `gl` | `CAMCRAFT_GPU_BACKEND` | automático | Probar primeiro este sistema gráfico. |
| `--gpu` | parte do nome dun adaptador | `CAMCRAFT_GPU` | automático | Usar a tarxeta gráfica cuxo nome contén este texto. |
| `--mcp-port` | número de porto | `CAMCRAFT_MCP_PORT` | desactivado | Abrir o servidor MCP para axentes de IA neste porto local. |
| `--mcp-idle-timeout` | segundos enteiros (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Período de inactividade para os clientes MCP activos e os clientes autenticados da ligazón da interface de usuario. `0` desactiva a caducidade por inactividade e o límite de cesión da sesión. Unha sesión `--mcp-port` sen token cede o sitio despois de 30 minutos (ou despois deste período se é maior) cando se conecta outro cliente. Un cliente en cola que enviou unha mensaxe antes dun peche limpo aínda conta como agardando. O hello da ligazón da interface de usuario segue a ter o seu prazo de cinco segundos. |
| `--no-activate` | ningún | ningún | desactivado | Mostrar a xanela sen convertela na xanela de primeiro plano. A xanela que ten o foco consérvao. |
| `--minimized` | ningún | ningún | desactivado | Iniciar coa xanela minimizada. Non colle o foco e non tapa ningunha outra xanela. Isto tamén activa `--no-activate`. |
| `--read-only` | ningún | ningún | desactivado | Abrir o ficheiro de proxecto en só lectura. Save non escribe sobre o ficheiro: abre Save As, que escribe a súa propia copia. A barra de título indica que é de só lectura. Os cambios están permitidos. Un ficheiro de modelo impórtase como é habitual. |

## Variables de contorno sen opción

| Variable | Predeterminado | Que fai |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Canta información dá o rexistro. `RUST_LOG` é a alternativa de reserva. |
| `CAMCRAFT_CONFIG_DIR` | cartafol de configuración do usuario | Cartafol da lista de ficheiros recentes. |
| `CAMCRAFT_MACHINES` | cartafol de datos do usuario | Cartafol dos ficheiros de máquina do usuario. |
| `CAMCRAFT_FIXTURES` | cartafol de datos do usuario | Cartafol da biblioteca de útiles de suxeición do usuario. |
| `CAMCRAFT_THEMES` | `assets/themes` xunto ao programa | Cartafol que contén os ficheiros de temas. |

A táboa de opcións está en `crates/ui/src/cli_options.rs`. Tanto o texto de axuda como a comprobación de opcións len esa táboa.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
