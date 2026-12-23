> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Manejar SolidCraft y CamCraft con un solo agente externo

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Un único cliente MCP externo, como Claude Code, puede conectarse a las dos aplicaciones de escritorio en una sola conversación. SolidCraft crea la pieza. CamCraft importa la geometría guardada y programa sus cortes. Esto no es el AI Chat integrado de CamCraft actuando como cliente de SolidCraft.

Esta guía utiliza archivos locales y dos ventanas de escritorio visibles. Llega solo hasta la verificación por software. No pone en marcha ninguna máquina ni demuestra que la máquina sea segura. Los ejemplos de comandos se han comprobado con el código fuente y la ayuda, pero no se han ejecutado como una sesión completa con las dos aplicaciones. Use los esquemas de herramientas de las versiones que tenga instaladas.

## Conectar las dos ventanas

Instale primero las dos aplicaciones de escritorio y sus CLI correspondientes. Añada las CLI a `PATH` o use más abajo las rutas completas de sus ejecutables. Cree una carpeta local exclusiva para este ejemplo. La carpeta debe existir antes de que arranque SolidCraft. Sustituya `/home/USER/cad-cam-demo` por su ruta absoluta en todos los lugares donde aparece más abajo. No dé a un agente acceso a toda su carpeta personal.

Arranque las aplicaciones en terminales separados:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Son dos puertos de bucle local (loopback) distintos, no URL HTTP. Manténgalos locales; no los reenvíe a otro equipo ni los exponga públicamente. SolidCraft lee el token de control del archivo que su aplicación escribe para ese puerto. No copie el token en un chat ni en la configuración de un cliente. Consulte su [documentación de MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) pública para los paquetes aislados (sandbox) y la localización del archivo del token.

Para Claude Code, incorpore estas entradas al archivo `.mcp.json` del proyecto. Conserve las entradas que ya existan. Si es necesario, sustituya los nombres de los ejecutables por las rutas completas. En Windows, escape las barras invertidas de las rutas JSON como `\\`.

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

Reinicie el cliente y apruebe las dos entradas de servidor. Cada servidor de cara al cliente usa MCP a través de stdio. Cada CLI hace de puente con la ventana de su propia aplicación. Para otro cliente MCP, use su formato de configuración de servidores stdio con los mismos comandos y las mismas listas de argumentos; `.mcp.json` es específico de Claude Code. No registre estos puertos como puntos de conexión Streamable HTTP.

Use la lista de herramientas del cliente para confirmar las dos conexiones. Pida a SolidCraft `version {}` y `inspect_design {}`. Pida a CamCraft `get_job {}`. Antes de hacer cambios, confirme que las respuestas describen las ventanas previstas. El cliente puede anteponer el nombre del servidor a los nombres de las herramientas. En esta guía, **SolidCraft** y **CamCraft** identifican el servidor; los nombres en formato de código son las herramientas que publica cada servidor, sin los prefijos propios del cliente.

Sin `--connect`, CamCraft crea un documento independiente sin interfaz gráfica. Su ventana no mostrará esas modificaciones. Su servidor sin interfaz gráfica registra los vínculos con modelos, pero no ejecuta el vigilante de archivos de la ventana.

## Ejemplo: una placa con un agujero pasante

Use documentos de ejemplo vacíos, no un trabajo existente. Guarde todo el trabajo que tenga antes de empezar. Indique al agente:

> Use SolidCraft para crear una placa, en milímetros, de 40 por 30 por 10, con un agujero pasante de 6 mm en X20 Y15. Guárdela localmente. Impórtela en CamCraft y prepare una operación de mecanizado de taladrado sobre una pieza en bruto ya dimensionada. Genere y verifique, pero no ejecute el postprocesado. Pregunte antes de cambiar la máquina o el postprocesado. Deténgase ante cualquier error o cota inesperada. No envíe capturas de pantalla ni datos CAD a un proveedor en la nube sin mi permiso explícito.

### 1. Crear y guardar la pieza en SolidCraft

Compruebe que las unidades del documento de SolidCraft son milímetros. Use su herramienta `describe_command` con `{"id":"solid.box"}` y `{"id":"solid.hole"}` para comprobar los contratos de los comandos instalados. La [referencia de modelado](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) pública documenta la forma de estos comandos. Envíe cada fila a **SolidCraft**, en orden:

| Herramienta | Argumentos |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

La caja empieza en su esquina inferior, no en su centro. Un agujero sin `depth` es pasante y lo atraviesa todo. Compruebe que hay un solo cuerpo final, que sus límites van de [0,0,0] a [40,30,10] y que el agujero atraviesa la cara superior. Revise los errores de las operaciones de modelado antes de guardar. Mantenga activada la caché nativa del modelo al guardar `.sc`. No considere el mensaje de éxito de una herramienta como prueba de la forma.

CamCraft lee contenedores `.sc` y `.solidcraft`, pero solo su geometría final almacenada en caché. No vuelve a ejecutar los parámetros, los croquis ni el historial de operaciones de modelado de SolidCraft. El lector actual requiere:

- un único cuerpo B-rep final, no varios cuerpos, ni un cuerpo de retícula, ni una instancia de ensamble;
- un cuerpo de la raíz del diseño, no un cuerpo dentro de un componente. CamCraft rechaza un cuerpo de un diseño vinculado, de una copia colocada o de un componente movido, e indica su nombre. Todavía no aplica la colocación del componente (#6707).
- unidades de documento `mm`, `cm`, `m`, `in` o `ft` (el modelo tiene su tamaño real en cada una);
- una caché válida cuyos resúmenes SHA-256 del documento y de los datos (payload) coincidan;
- una estructura de contenedor y caché compatible y una codificación de cuerpos `SCBREP05`.

Las estructuras de caché actuales son `solidcraft-model-cache/8` y `solidcraft-model-cache/10`, con el productor `solidcraft-truck-adapter/4`. Un archivo guardado con una versión más reciente de SolidCraft puede ser incompatible aunque su extensión sea `.sc`. Lea el motivo de un rechazo; no lo eluda ni cambie la extensión.

Si se rechaza la importación nativa, use `export` de **SolidCraft** con `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Después, use esa ruta STEP para la importación y el vínculo de CamCraft que se indican más abajo. Exporte solo la pieza deseada cuando el diseño tenga otros cuerpos; use el filtro de exportación `bodies` de SolidCraft con los nombres reales de los cuerpos. STEP es una entrega de geometría, no una transferencia paramétrica ni del historial entre aplicaciones. Una copia STEP de un diseño con componentes (un diseño vinculado, una copia colocada o un componente movido) es un archivo STEP de ensamble. CamCraft lo rechaza, e indica el nombre, cuando el ensamble mueve, gira o repite una pieza, porque todavía no aplica las colocaciones de ensamble (#6707).

### 2. Importar y revisar el vínculo en CamCraft

Envíe estas llamadas a **CamCraft**. Cuando la ventana se lo pida, autorice en ella la lectura de ese archivo exacto y solo de ese:

| Herramienta | Argumentos |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Una importación desde un archivo ya vincula el modelo. En `get_job`, revise `models[].source`: registra `path` y `sha256`. Confirme las cotas y la orientación en la ventana. Un nombre que ya usa un modelo actualiza ese modelo, así que no vuelva a usar `Plate` para una pieza sin relación con esta.

Para vincular explícitamente un modelo existente, use `set_model_link` de **CamCraft** con `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Esto registra el resumen actual del archivo; **no** importa el archivo. Use `import_model` para sincronizar una geometría distinta antes de establecer un vínculo. Para dejar de vigilar el archivo, use `{"model":"Plate","path":null}` con la misma herramienta. `set_model_link` está en el registro que construye `tools.rs::all()`. `LinkWatch` es un servicio interno de la ventana, no una herramienta MCP que se pueda llamar.

### 3. Crear la operación de mecanizado de taladrado en CamCraft

Este ejemplo parte de una pieza en bruto que ya tiene las medidas de la caja exterior de la placa. No realiza el planeado de la pieza en bruto ni fresa su exterior. Primero revise y apruebe manualmente la selección de la máquina de ejemplo. Es una plantilla de software, no una definición confirmada de su máquina física.

| Herramienta | Argumentos |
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

Confirme que `DR-0600` es una broca de 6 mm en el catálogo instalado. Antes de la generación, compruebe su alcance, el portaherramientas, los avances, la velocidad del husillo, las coordenadas de los agujeros, las profundidades, el sobrepaso de salida, la pieza en bruto y el sistema de coordenadas de pieza. Aquí, el sistema de coordenadas de pieza está en la esquina superior de la placa. `detect_holes` rellena una operación de mecanizado existente de taladrado (Drill), mandrinado (Bore) o rosca (Thread); su argumento es el `name` de la operación de mecanizado, no el modelo. Compruebe que ha encontrado exactamente el agujero previsto. No continúe con una lista de agujeros vacía o inesperada.

En cambio, para una pieza con cajeras, `detect_pockets` de **CamCraft** con `{"model":"Plate"}` enumera las cajeras y ranuras reconocidas sin crear ninguna operación de mecanizado. Después de revisarlas, llámelo con el `index` del elemento devuelto como `create`, una herramienta `tool` compatible del documento y un nombre `name` para la operación de mecanizado. Por ejemplo, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` solo es válido después de añadir esa herramienta y confirmar el elemento 0. La placa con el agujero pasante no requiere ninguna operación de mecanizado de cajera. El reconocimiento usa la geometría; no promete que cada elemento de CAD corresponda a una operación de mecanizado de CAM.

### 4. Generar, verificar y guardar en CamCraft

| Herramienta | Argumentos |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Lea todas las notas de generación y todos los resultados de la verificación. `verify` informa de `ok`, `held_by`, los resultados de cada operación de mecanizado y un `gate` para todo el programa. Que un intercambio MCP tenga éxito no significa que se haya superado la verificación. Deténgase ante un rechazo, una trayectoria de la herramienta obsoleta, una advertencia bloqueante o un control de paso (gate) no superado. Corrija la causa y vuelva a verificar; no elimine una comprobación de seguridad para conseguir que se apruebe. Apruebe la escritura del proyecto cuando se le pida. Mantenga el proyecto `.cc` guardado separado del archivo CAD.

## Cambiar el archivo CAD sin que el programa cambie sin avisar

Guarde en SolidCraft un cambio de geometría intencionado en la misma ruta `.sc`. Con la alternativa STEP, vuelva a exportar el STEP a la misma ruta STEP vinculada; guardar solo `.sc` no cambia ese archivo STEP.

Mientras el proyecto de CamCraft está abierto en la ventana de escritorio, `LinkWatch` comprueba los archivos vinculados aproximadamente una vez por segundo. Comprueba el resumen criptográfico después de un cambio de tamaño o de hora de modificación. Un SHA-256 nuevo pone en cola una reimportación con el mismo nombre de modelo mediante `UpdateModel`. Las operaciones de mecanizado afectadas pasan a **Stale**; la pieza en bruto creada a partir de ese modelo también se actualiza. Nada se regenera ni se postprocesa automáticamente. Si el origen falta o no se puede leer, se conserva el modelo anterior y se informa del problema. Espere a que la importación haya terminado y revise el estado del modelo y de las operaciones de mecanizado con `get_job` antes de continuar.

Vuelva a comprobar las selecciones de elementos y ejecute `detect_holes` de nuevo después de modificar un agujero. Si modifica una cajera, inspeccione de nuevo `detect_pockets` y revise la geometría y las profundidades de su operación de mecanizado. Después, vuelva a generar y verificar de forma explícita. CamCraft en modo headless no tiene vigilancia automática: repita usted mismo `import_model` con el mismo nombre de modelo. Las rutas absolutas evitan ambigüedades; los vínculos relativos creados en la ventana se resuelven respecto a la carpeta del proyecto guardado.

## Las selecciones de caras siguen los nombres de SolidCraft

Un diseño `.sc` de SolidCraft (formato 10 de la caché del modelo) conserva el nombre de SolidCraft de cada cara junto a las facetas del modelo. Un archivo de formato 10 cuyos nombres no se corresponden con las facetas se importa como antes, con una nota.

Al reimportar el modelo, la selección de una cara o de un parche en una operación de mecanizado sigue a su cara mediante el nombre de SolidCraft. Una selección solo la sigue cuando los nombres no dejan lugar a dudas: exactamente una cara nueva del mismo tipo tiene los mismos nombres. Este seguimiento forma parte del paso de deshacer de la actualización.

Una operación de mecanizado con una selección que ha seguido a su cara recibe una línea de revisión. La línea de revisión retiene el postprocesado hasta que usted marque la operación de mecanizado como revisada. Cada selección que no puede seguir a su cara se nombra en el mensaje de reimportación y en la clave `picks` del resultado de `import_model`. Vuelva a seleccionar esas caras. El archivo de proyecto guarda el registro de las caras de origen del modelo en la clave opcional `source_faces`.

## Límites de deshacer, aprobación y privacidad

- **Dos pilas de deshacer:** `undo {}` de CamCraft solo cambia el historial de CamCraft. `undo {}` de SolidCraft solo cambia el historial de SolidCraft. Una conversación no es una transacción distribuida. La función **Undo Turn** del AI Chat de CamCraft no deshace los cambios que un cliente externo haya hecho en SolidCraft. Inspeccione ambas aplicaciones antes de deshacer; una persona puede haber hecho modificaciones entre las llamadas del agente.
- **Los archivos son independientes:** deshacer una importación no deshace un guardado de SolidCraft. El vigilante de la ventana no vuelve a aplicar de inmediato el mismo resumen criptográfico de ese archivo después de deshacer; otro cambio del archivo puede provocar otra importación. Guarde explícitamente la geometría CAD restaurada si ese es el estado compartido que desea.
- **Confirmación manual:** mantenga activados los mecanismos de aprobación del cliente externo. Exija una confirmación explícita para `post`, `load_machine` y `edit_machine`, con los argumentos exactos visibles. El filtro de aprobación de la ventana activa de CamCraft nunca aprueba automáticamente esas llamadas. Los cambios de archivos y de límites también pueden pedir confirmación. Cuando una llamada sujeta a aprobación se ejecuta contra la ventana activa, CamCraft abre un cuadro de diálogo `"Approve <tool>?"` en la ventana de CamCraft y rechaza la llamada hasta que usted la apruebe allí; después, el cliente debe enviar de nuevo la misma llamada con los mismos argumentos (si hay abierto otro cuadro de diálogo de CamCraft, ciérrelo primero y vuelva a intentarlo). Un servidor headless no ofrece esta interfaz de aprobación en ventana; no dé por hecho que la ofrece. Este recorrido no hace ninguna llamada a `post`. Antes de cualquier postprocesado posterior, una persona debe confirmar la máquina, el control numérico, el postprocesador, la sujeción de la pieza, las herramientas, los correctores y la ruta de salida. La verificación por software no puede certificar una máquina.
- **Privacidad en la nube:** una conexión MCP local no convierte en local al agente externo. Los argumentos y las respuestas de las herramientas pueden enviar parámetros CAD, nombres, cotas, rutas de archivos y capturas de pantalla al proveedor de su modelo. Obtenga un permiso explícito para enviar esos datos antes de usar un modelo en la nube. De lo contrario, use un agente y un modelo realmente locales/sin conexión. Compruebe los ajustes de red, registro y retención propios de ese cliente. Conserve en el disco local los archivos de intercambio CAD; no pegue sus bytes sin procesar en la conversación.
- **No se hereda ningún filtro de privacidad:** el ajuste `ai_offline_only` de la aplicación CamCraft, los interruptores de selección/captura de pantalla y los límites de respuesta del proveedor no controlan un cliente externo. No dé por hecho que elimina los bloques de imagen ni que aplica una política de nube por servidor que se haya propuesto. Desactive en el cliente externo las herramientas que devuelven imágenes, salvo que estén aprobadas. Revise también las llamadas de solo lectura: leer un diseño puede revelar su contenido aunque no cambie ningún archivo.

## Fuentes y lecturas complementarias

Contratos de CamCraft comprobados en `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registro y esquemas de herramientas](../../crates/app/src/mcp/tools.rs), su [herramienta de vinculación de modelos](../../crates/app/src/mcp/model_link_tools.rs) y la [referencia de herramientas generada](../agents/mcp-tools.md).
- [Puente CLI](../../crates/app/src/mcp/bridge.rs), [opciones de inicio](start-options.md) y [filtro de aprobación en vivo](../../crates/app/src/mcp/live.rs).
- [Lector nativo de SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [restricciones de la caché](../../crates/kernel/src/solidcraft/cache.rs) y [vigilante de vínculos de la ventana](../../crates/ui/src/model_link_watch.rs).

La documentación MCP pública de SolidCraft y su referencia de modelado están enlazadas más arriba en `69ac4646de58dc64befd804157e95120a1622803`. Léalas para conocer los cambios de la versión instalada. Son referencias de las interfaces, no una prueba de que este recorrido se haya ejecutado en ambas aplicaciones.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
