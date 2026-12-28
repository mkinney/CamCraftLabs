> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Inicio de CamCraft: opciones y variables de entorno

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Ejecute `camcraft-ui --help` para mostrar todas las opciones de inicio y todas las variables de entorno. No se abre ninguna ventana. `camcraft-ui --version` muestra la versión.

Una opción puede escribirse como `--option value` o como `--option=value`. Una opción tiene prioridad sobre su variable de entorno. Una opción que el programa no conoce produce un error que indica su nombre. En ese caso, el programa no se inicia.

## Opciones

| Opción | Valor | Variable de entorno | Valor predeterminado | Qué hace |
|---|---|---|---|---|
| `--help`, `-h` | ninguno | ninguno | desactivado | Muestra el texto de ayuda y sale. |
| `--version` | ninguno | ninguno | desactivado | Muestra la versión y sale. |
| `--headless` | ninguno | ninguno | desactivado | Ejecuta sin ventana: una breve autocomprobación de la vista 3D. Con un archivo, la ejecución abre ese archivo y lo dibuja en lugar del ejemplo; si un archivo no se abre, la ejecución falla. |
| `--ui` | `<name>` | ninguno | `egui` | Elige la interfaz. Solo existe `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` o `gl` | `CAMCRAFT_GPU_BACKEND` | automático | Prueba primero este sistema gráfico. |
| `--gpu` | parte del nombre de un adaptador | `CAMCRAFT_GPU` | automático | Usa la tarjeta gráfica cuyo nombre contiene este texto. |
| `--mcp-port` | número de puerto | `CAMCRAFT_MCP_PORT` | desactivado | Abre el servidor MCP para agentes de IA en este puerto local. |
| `--mcp-idle-timeout` | segundos enteros (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Periodo de inactividad para los clientes MCP en vivo y los clientes autenticados del enlace con la interfaz. `0` desactiva la caducidad por inactividad y el límite de cesión de la sesión. Una sesión `--mcp-port` sin token cede el turno después de 30 minutos (o de este periodo, si es mayor) cuando se conecta otro cliente. Un cliente en cola que envió un mensaje antes de un cierre limpio sigue contando como en espera. El saludo (hello) del enlace con la interfaz sigue teniendo su plazo de cinco segundos. |
| `--no-activate` | ninguno | ninguno | desactivado | Muestra la ventana, pero no la pone en primer plano. La ventana que tiene el foco lo conserva. |
| `--minimized` | ninguno | ninguno | desactivado | Inicia con la ventana minimizada. No toma el foco ni tapa ninguna otra ventana. Esto también activa `--no-activate`. |
| `--read-only` | ninguno | ninguno | desactivado | Abre el archivo de proyecto en modo de solo lectura. Save no sobrescribe el archivo: abre Save As, que escribe su propia copia. La barra de título indica que es de solo lectura. Se permiten cambios. Un archivo de modelo se importa como de costumbre. |

## Variables de entorno sin opción

| Variable | Valor predeterminado | Qué hace |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Cuánta información escribe el registro. `RUST_LOG` es la alternativa de reserva. |
| `CAMCRAFT_CONFIG_DIR` | carpeta de configuración del usuario | Carpeta para la lista de archivos recientes. |
| `CAMCRAFT_MACHINES` | carpeta de datos del usuario | Carpeta para los archivos de máquina del usuario. |
| `CAMCRAFT_FIXTURES` | carpeta de datos del usuario | Carpeta para la biblioteca de utillajes del usuario. |
| `CAMCRAFT_THEMES` | `assets/themes` junto al programa | Carpeta que contiene los archivos de temas. |

La tabla de opciones está en `crates/ui/src/cli_options.rs`. El texto de ayuda y la comprobación de opciones leen ambos esa tabla.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
