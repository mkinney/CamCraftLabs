+++
title = "Si viene de otro sistema CAM"
description = "Qué puede traer a CamCraft desde su sistema CAM actual, cómo traerlo y qué tiene que rehacer."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

CamCraft lee sus propios formatos y formatos neutros. No lee los archivos de biblioteca de herramientas, los archivos de proyecto ni los postprocesados de ningún otro sistema CAM, y nada de lo que aquí se explica se lo pide. Usted traslada una pieza y una lista de herramientas en formatos sencillos, y vuelve a crear el resto. Esta página lo explica paso a paso, empezando por las herramientas.

## Actualización a 0.26.0

CamCraft 0.26.0 guarda el formato de proyecto **78**. Abre los proyectos antiguos compatibles y los convierte al cargarlos. Las versiones anteriores, incluida la 0.25.0, rechazan un proyecto guardado con 0.26.0. Conserve una copia antigua si otra persona todavía necesita una versión anterior. Este cambio de formato incluye el significado del ancho de cuerda en el desbarbado, el orden de creación de los amarres y las reservas de herramientas almacenadas.

Vuelva a generar cada operación de mecanizado de **tronzado** antes de ejecutar el postprocesado de un proyecto antiguo. El ancho del corte queda ahora por completo en el lado de la barra respecto al plano de tronzado; una trayectoria de la herramienta anterior guardada en caché no admite el postprocesado hasta que se vuelva a generar.

Las versiones posteriores volvieron a cambiar el formato de proyecto. Las notas de la versión enumeran cada cambio, y un CamCraft más antiguo rechaza un proyecto más reciente.

Con un archivo **STEP** sin unidad de longitud, la aplicación de escritorio pregunta si el modelo se dibujó en **milímetros** o en **pulgadas**. Elija la unidad prevista; Cancel no importa nada. CamCraft ya no presupone milímetros. Las importaciones por MCP y por script deben indicar `units` (`"mm"` o `"in"`). Consulte [Unidades y coordenadas](@/guide/reference/units-and-coordinates.md#imported-models) para las reglas de unidades existentes y los límites para portaherramientas y utillajes.

## Herramientas

El procedimiento es el siguiente: exporte la lista de herramientas de su sistema CAM actual en un formato neutro (la mayoría de los sistemas pueden generar una lista de herramientas en CSV o en hoja de cálculo), asigne sus columnas a los campos de herramienta de CamCraft, escriba un archivo de biblioteca de herramientas de CamCraft e impórtelo.

Una tabla de herramientas de Tormach PathPilot (`.csv`) o una tabla de Hurco WinMax (`.TCM`) no necesita un archivo así: CamCraft la importa directamente. Consulte [Tablas de herramientas de la máquina](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### El archivo de biblioteca de herramientas

Una biblioteca de herramientas es un archivo JSON en el formato propio de CamCraft, `camcraft-tools`, versión 1. La aplicación propone la extensión `.camtools`; un nombre `.json` también sirve. Tiene este aspecto:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` debe ser exactamente como se muestra. `version` es 1 para esta forma simple; CamCraft lee las versiones 1 a 11 (una herramienta con un `max_chip_load` indicado convierte el archivo en versión 11). `units` es opcional y, si está presente, debe ser `"mm"`: todas las longitudes del archivo están en milímetros, sean cuales sean las unidades que muestre la aplicación. Si una hoja de herramientas está en pulgadas, conviértala antes de escribir el archivo.
- Cada herramienta necesita un `name` no vacío y único. Un nombre repetido, una definición ausente o una definición que no supere la comprobación de coherencia de CamCraft hacen que se rechace el archivo entero, y se indica por su nombre el elemento causante; no se importa nada a medias.
- También se acepta una simple lista de objetos `{name, definition}` sin la estructura envolvente.

La `definition` de una herramienta contiene estos campos. Todos los campos son obligatorios salvo que se marquen como opcionales; use `0` cuando un campo no se aplique al tipo de herramienta:

| Campo | Significado |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, los tipos de torneado `turning`, `groove`, `thread` y `form`, y más; para un tipo que no figure aquí, copie la palabra de una exportación de una herramienta de ese tipo (véase más abajo). |
| `diameter` | Diámetro de corte, mm. Debe ser mayor que 0 y como máximo 500. |
| `corner_r` | Radio de la esquina, mm. `0` para una fresa frontal plana; como máximo la mitad del diámetro. |
| `tip_angle` | Ángulo de punta incluido en grados, que utilizan las brocas (por ejemplo, `118`). Opcional; el valor predeterminado es `0`. |
| `pitch` | Paso de rosca en mm por revolución, que utilizan los machos de roscar. Opcional; el valor predeterminado es `0`. |
| `flute_len` | Longitud de las acanaladuras de corte, mm. |
| `shank_d`, `shank_len` | Diámetro y longitud del mango, mm. |
| `holder_d`, `holder_len` | Diámetro y longitud del cilindro del portaherramientas, mm: el cuerpo simple de portaherramientas que usan las comprobaciones de colisión. |
| `material_group` | Etiqueta de texto del material al que corresponden las velocidades sugeridas. |
| `rpm`, `feed` | Velocidad del husillo (rpm) y avance (mm/min) sugeridos. |

Entre los campos opcionales están `flutes` (el número de filos de corte, que lee la sugerencia de avance por diente) y `number` (el número de herramienta del controlador; sin él, una herramienta sale en el postprocesado con su posición en la lista).

La forma más rápida de ver todos los campos de un tipo que necesite es añadir una herramienta de ese tipo en la aplicación, ejecutar **Export library...** en la página **Tool library** y abrir el archivo; la exportación es un JSON con formato legible que puede leer y editar a mano.

### Un ejemplo resuelto: de CSV a `camcraft-tools`

Supongamos que la exportación de su lista de herramientas tiene este aspecto (longitudes en mm; los nombres de las columnas son los que escriba su sistema, solo tiene que asignarlos una vez):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

El archivo de CamCraft correspondiente contiene las mismas tres herramientas:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Observe lo que ha tenido que decidir la conversión. La columna `stick_out` pasó a ser `shank_len`; el tamaño del portaherramientas no está en el CSV, así que el script pone un cilindro de portaherramientas predeterminado (aquí, de 40 mm por 50 mm) que después debe sustituir por sus portaherramientas reales; `tip_angle` es el ángulo de punta de una broca, que el CSV no incluía, así que el script indica 118 grados. Compruebe cada uno de estos datos con su hoja de herramientas.

Un script corto hace la conversión. Es Python 3, sin paquetes adicionales:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Ejecútelo como `python convert.py tools.csv shop.camtools`. Si su hoja de herramientas está en pulgadas, multiplique en el script las longitudes por 25.4 y los avances (pulgadas por minuto) por 25.4. Compruebe la salida del script importándola: CamCraft rechaza un archivo que no entiende e indica la herramienta y el campo que fallan.

### Importación de la biblioteca

En la página **Tool library**, elija **Import library...** y seleccione el archivo. Junto al botón, una opción de modo indica qué hacer con los nombres que el documento ya tiene:

- **Add (rename duplicates)**: nunca sobrescribe. Una herramienta idéntica a una que ya tiene se omite; una herramienta con el mismo nombre pero diferente entra con un nombre nuevo, como `Name (2)`.
- **Update same-named**: una herramienta con el mismo nombre adopta en su sitio la definición del archivo y conserva su número de herramienta, de modo que las operaciones de mecanizado que la usan siguen vinculadas a ella y aparecen como obsoletas hasta que las regenere. Se añaden los nombres que el documento no tiene.
- **Replace library**: el archivo pasa a ser el conjunto completo de herramientas del documento. Las herramientas que no estén en el archivo se eliminan; si una operación de mecanizado usa una de ellas, se rechaza toda la importación y no cambia nada.

La importación informa de lo que ha hecho (añadidas, renombradas, omitidas, actualizadas y, en el caso de Replace, eliminadas), y cada importación es un solo paso de deshacer. La misma importación está disponible desde un script como `cam.importTools(path, "add" | "update" | "replace")`, y `cam.exportTools(path)` vuelve a escribir las herramientas del documento como archivo de biblioteca, que además es una copia de seguridad práctica. Ejecute un script con `camcraft-cli script`; los comandos se enumeran en `assets/scripts/cam.d.ts`.

### Portaherramientas

Una herramienta empieza con el cilindro simple de portaherramientas definido por `holder_d` y `holder_len`. Una herramienta también puede llevar un perfil de portaherramientas dibujado o un modelo de portaherramientas colocado, que se define en la sección Body del editor de herramientas (**Import body...**). Un archivo de biblioteca lleva esos cuerpos bajo una clave `body` y los importa de forma predeterminada (`holders` es verdadero en `cam.importTools`; pase `false` para omitirlos, y el resumen cuenta entonces los portaherramientas omitidos). Un modelo de portaherramientas importado de un archivo STEP de un proveedor sigue las mismas comprobaciones de unidades y colocación que se describen en la [guía de utillajes de proveedores](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Comprobaciones antes del corte

Después de importar, compare unas cuantas herramientas con su hoja de herramientas: diámetro, longitud de corte, voladizo y número de herramienta. Los números de herramienta son lo más importante. Una herramienta sin `number` sale en el postprocesado con su posición en la lista, y CamCraft se niega a realizar el postprocesado de un programa en el que dos herramientas saldrían con el mismo número.

## Modelos

Incorpore la pieza con **File > Model**. STEP es el formato preferido; también se aceptan retículas STL y OBJ. El modelo se almacena en milímetros. Un archivo STEP que declara pulgadas se lee en pulgadas y se muestra en milímetros, así que compruebe una cota conocida con su plano de taller: si difiere en un factor de 25.4, corrija el archivo antes de continuar.

Un modelo STEP se convierte en una retícula de triángulos. El límite de esa retícula es el presupuesto de facetas STEP, 30 millones de triángulos de forma predeterminada. Un modelo demasiado grande para ese presupuesto se importa reducido, y CamCraft indica con qué precisión se aproximan sus superficies: las comprobaciones contra él son más estrictas, y las operaciones de mecanizado sobre un modelo demasiado basto para comprobarlo se rechazan en el postprocesado. Para evitarlo, impórtelo de nuevo con un presupuesto mayor: ajuste **STEP facet budget (next import)** en la página del modelo antes de importar, o páselo desde un script, `cam.import(path, name, facetBudget)`. De cualquiera de las dos formas, admite de 1 000 a 60 000 000.

## Máquinas y postprocesados

Elija en **Setup** la máquina y el postprocesado integrados que más se parezcan a su máquina; consulte [Amarres](@/guide/set-up/setups.md) y [Postprocesado](@/guide/check-and-post/posting.md). CamCraft incluye archivos de máquina (`.mch`) para fresadoras genéricas, un torno y un centro de torneado y fresado (un torno con herramienta motorizada), y para varias máquinas Tormach y de otras marcas, así como postprocesados (scripts `.cps`) para Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera y Fanuc Lathe. Para una máquina que no tenga ninguno, la guía para colaboradores [Incorporación de máquinas](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) explica qué registra un archivo de máquina y de dónde proceden sus datos.

El postprocesado de su sistema actual no se transfiere, y su salida no debe copiarse. Vuelva a crear la máquina en un archivo `.mch` a partir del manual de su propia máquina, y use o escriba un postprocesado de CamCraft. No se importa nada de los archivos de máquina o de postprocesado de otro sistema.

El primer programa que CamCraft genera en el postprocesado para una máquina se valida como cualquier postprocesado nuevo: lea el código G, haga una prueba en vacío con el husillo parado y Z elevado, y ejecútelo bloque a bloque antes de que realice ningún corte. Superar las comprobaciones de CamCraft no certifica que su máquina sea segura.

## Conceptos

Su sistema actual tiene sus propios nombres para estos conceptos; los de CamCraft son:

| Idea | En CamCraft |
|---|---|
| Una sujeción y orientación de la pieza | Un **amarre**, con su propia máquina y postprocesado si lo desea |
| El sistema de coordenadas de trabajo | El **decalaje de origen** del amarre, definido desde **Setup > Origin** |
| El material de partida | **Stock**, que puede continuar desde un amarre anterior |
| Un paso de corte | Una **operation**, en la lista del amarre |
| Una herramienta de corte | Una **tool** en la biblioteca de herramientas, con un número de controlador |
| El generador de archivos NC | Un **postprocesado** (`.cps`), ejecutado con los datos de la máquina de `.mch` |

CamCraft se niega a realizar el postprocesado cuando no puede demostrar que un programa es seguro frente al modelo, la pieza en bruto, los utillajes y los datos de la máquina que conoce. Puede parecer más estricto de lo que está acostumbrado; consulte [Cuándo se niega CamCraft](@/guide/reference/refusals.md).

## Lo que no se migra

Las trayectorias de la herramienta y los programas NC existentes no se importan. Las operaciones de mecanizado se vuelven a generar en CamCraft a partir de la pieza, y el programa pasa de nuevo por el postprocesado. Los avances, las velocidades y todos los parámetros de cada operación de mecanizado se introducen de nuevo; tenga su antigua hoja de preparación junto a la pantalla mientras lo hace. Las máquinas y los postprocesados se vuelven a crear como se ha descrito antes.

## Lista de comprobación para el primer trabajo

1. Instale y compruebe la aplicación ([Instalación](@/guide/getting-started/install.md), [Primer arranque](@/guide/getting-started/first-run.md)).
2. Importe su lista de herramientas y compárela con su hoja de herramientas.
3. Importe la pieza y compruebe una cota, incluida su unidad.
4. Configure la máquina, el postprocesado, la pieza en bruto y el decalaje de origen ([Amarres](@/guide/set-up/setups.md)).
5. Añada operaciones de mecanizado y genérelas; lea los diagnósticos.
6. Ejecute el postprocesado ([Postprocesado](@/guide/check-and-post/posting.md)). Un rechazo es un resultado, no un fallo: léalo ([Rechazos](@/guide/reference/refusals.md)).
7. Lea el código G. Haga una prueba en vacío con el husillo parado y Z elevado, y después ejecute bloque a bloque en el control numérico antes de cortar material.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
