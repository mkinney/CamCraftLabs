+++
title = "Se vén doutro sistema CAM"
description = "Que pode traer a CamCraft desde o seu sistema CAM actual, como traelo e que ten que refacer."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

CamCraft le os seus propios formatos e os formatos neutros. Non le os ficheiros de biblioteca de ferramentas, os ficheiros de proxecto nin os posprocesadores de ningún outro sistema CAM, e nada do que aquí se explica llo pide. Vostede trae unha peza e unha lista de ferramentas en formatos sinxelos e volve crear o resto. Esta páxina explica ese proceso, comezando polas ferramentas.

## Actualizar á versión 0.26.0

CamCraft 0.26.0 garda os proxectos no formato **78**. Abre os proxectos antigos compatibles e convérteos ao cargalos. As versións anteriores, incluída a 0.25.0, rexeitan un proxecto gardado coa 0.26.0. Conserve unha copia antiga se outra persoa aínda necesita unha versión anterior. Este cambio de formato inclúe o significado da largura de corda ao rebarbar, a orde de creación dos amarres e as reservas de ferramentas gardadas.

Volva xerar cada operación **part-off** antes de posprocesar un proxecto antigo. A largura do corte queda agora enteiramente no lado da barra do plano de tronzado; unha traxectoria anterior gardada na caché non se pode posprocesar ata que se volva xerar.

Versións posteriores volveron cambiar o formato de proxecto. As notas de cada versión enumeran todos os cambios, e un CamCraft máis antigo rexeita un proxecto máis novo.

Para un ficheiro **STEP** sen unidade de lonxitude, a aplicación de escritorio pregunta se o modelo se debuxou en **milímetros** ou en **polgadas**. Escolla a unidade prevista; Cancel non importa nada. CamCraft xa non presupón os milímetros. As importacións por MCP e por script deben indicar `units` (`"mm"` ou `"in"`). Véxase [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md#imported-models) para consultar as regras de unidades existentes e os límites para os portaferramentas e os útiles de suxeición.

## Ferramentas

O camiño é este: exporte a lista de ferramentas do seu sistema CAM actual nun formato neutro (a maioría dos sistemas poden escribir unha lista de ferramentas en CSV ou en folla de cálculo), asigne as súas columnas aos campos de ferramenta de CamCraft, escriba un ficheiro de biblioteca de ferramentas de CamCraft e impórteo.

Unha táboa de ferramentas de Tormach PathPilot (`.csv`) ou unha táboa de Hurco WinMax (`.TCM`) non necesita ese ficheiro: CamCraft impórtaa directamente. Véxase [Táboas de ferramentas de máquina](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### O ficheiro de biblioteca de ferramentas

Unha biblioteca de ferramentas é un ficheiro JSON no formato propio de CamCraft, `camcraft-tools`, versión 1. A aplicación suxire a extensión `.camtools`; un nome `.json` tamén serve. Ten este aspecto:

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

- `format` debe ser exactamente como se mostra. `version` é 1 para esta forma simple; CamCraft le as versións da 1 á 11 (unha ferramenta cun `max_chip_load` indicado fai que o ficheiro sexa da versión 11). `units` é opcional e, se está presente, debe ser `"mm"`: todas as lonxitudes do ficheiro están en milímetros, sexan cales sexan as unidades que mostre a aplicación. Antes de escribir o ficheiro, converta as follas de ferramentas que estean en polgadas.
- Cada ferramenta necesita un `name` único e non baleiro. Un nome repetido, unha definición ausente ou unha definición que non supera a comprobación de coherencia de CamCraft fan que se rexeite o ficheiro enteiro, e a mensaxe nomea o que falla; nada se importa a medias.
- Tamén se acepta unha lista simple de obxectos `{name, definition}` sen o envoltorio.

A `definition` dunha ferramenta contén estes campos. Todos os campos son obrigatorios agás os marcados como opcionais; use `0` cando un campo non se aplique ao tipo de ferramenta:

| Campo | Significado |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, os tipos de torneadura `turning`, `groove`, `thread` e `form`, e outros; para un tipo que non apareza aquí, copie a palabra dunha exportación dunha ferramenta dese tipo (véxase máis abaixo). |
| `diameter` | Diámetro de corte, mm. Debe ser maior que 0 e como máximo 500. |
| `corner_r` | Raio da esquina, mm. `0` para unha fresa cilíndrica plana; como máximo a metade do diámetro. |
| `tip_angle` | Ángulo total da punta en graos, que se le nas brocas (por exemplo `118`). Opcional; o valor predeterminado é `0`. |
| `pitch` | Paso de rosca en mm por revolución, que se le nos machos de roscar. Opcional; o valor predeterminado é `0`. |
| `flute_len` | Lonxitude dos labios de corte, mm. |
| `shank_d`, `shank_len` | Diámetro e lonxitude do mango, mm. |
| `holder_d`, `holder_len` | Diámetro e lonxitude do cilindro do portaferramentas, mm: o corpo simple de portaferramentas que usan as comprobacións de colisión. |
| `material_group` | Etiqueta de texto do material para o que son as velocidades suxeridas. |
| `rpm`, `feed` | Velocidade de rotación do fuso (rpm) e avance (mm/min) suxeridos. |

Entre os campos opcionais están `flutes` (o número de arestas de corte, que le a suxestión de avance por dente) e `number` (o número de ferramenta no control numérico; sen el, unha ferramenta posprocésase coa súa posición na lista como número).

O xeito máis rápido de ver todos os campos dun tipo que necesite é engadir unha ferramenta dese tipo na aplicación, executar **Export library...** na páxina **Tool library** e abrir o ficheiro; a exportación é un JSON con formato lexible que pode ler e editar á man.

### Un exemplo resolto: de CSV a `camcraft-tools`

Supoña que a exportación da súa lista de ferramentas ten este aspecto (lonxitudes en mm; os nomes das columnas son os que escriba o seu sistema, só ten que asignalos unha vez):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

O ficheiro de CamCraft correspondente contén as mesmas tres ferramentas:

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

Fíxese no que tivo que decidir a conversión. A columna `stick_out` pasou a ser `shank_len`; o tamaño do portaferramentas non está no CSV, así que o script pon un cilindro de portaferramentas predeterminado (aquí de 40 mm por 50 mm) que despois debe substituír polos seus portaferramentas reais; `tip_angle` é o ángulo de punta dunha broca, que o CSV non incluía, así que o script indica 118 graos. Comprobe cada un destes datos coa súa folla de ferramentas.

Un script curto fai a conversión. Este é Python 3, sen paquetes adicionais:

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

Execúteo como `python convert.py tools.csv shop.camtools`. Se a súa folla de ferramentas está en polgadas, multiplique no script as lonxitudes por 25.4 e os avances (polgadas por minuto) por 25.4. Comprobe a saída do script importándoa: CamCraft rexeita un ficheiro que non entende e indica o nome da ferramenta e o campo que fallan.

### Importar a biblioteca

Na páxina **Tool library**, escolla **Import library...** e seleccione o ficheiro. A carón do botón, unha opción de modo indica que facer cos nomes que o documento xa ten:

- **Add (rename duplicates)**: nunca sobrescribe. Unha ferramenta idéntica a outra que xa ten omítese; unha ferramenta co mesmo nome pero diferente entra cun nome novo, como `Name (2)`.
- **Update same-named**: unha ferramenta co mesmo nome recibe no seu sitio a definición do ficheiro e conserva o seu número de ferramenta, polo que as operacións que a usan seguen vinculadas e aparecen como desactualizadas ata que as volva xerar. Engádense os nomes que non están no documento.
- **Replace library**: o ficheiro pasa a ser o conxunto completo de ferramentas do documento. Elimínanse as ferramentas que non están no ficheiro; se unha operación usa algunha delas, rexéitase toda a importación e nada cambia.

A importación informa do que fixo (engadidas, renomeadas, omitidas, actualizadas e, no caso de Replace, eliminadas), e cada importación é un só paso de desfacer. A mesma importación está dispoñible desde un script como `cam.importTools(path, "add" | "update" | "replace")`, e `cam.exportTools(path)` volve escribir as ferramentas do documento como ficheiro de biblioteca, que tamén é unha cómoda copia de seguranza. Execute un script con `camcraft-cli script`; os verbos están listados en `assets/scripts/cam.d.ts`.

### Portaferramentas

Unha ferramenta comeza co cilindro simple de portaferramentas definido por `holder_d` e `holder_len`. Unha ferramenta tamén pode levar un perfil de portaferramentas debuxado ou un modelo de portaferramentas colocado, que se definen na sección Body do editor de ferramentas (**Import body...**). Un ficheiro de biblioteca leva eses corpos baixo unha clave `body` e impórtaos de xeito predeterminado (`holders` é true en `cam.importTools`; indique `false` para deixalos fóra, e o resumo conta entón os portaferramentas que quedaron fóra). Un modelo de portaferramentas importado dun ficheiro STEP dun fabricante sométese ás mesmas comprobacións de unidades e de colocación descritas na [guía de útiles de suxeición de fabricantes](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Comprobacións antes do corte

Despois de importar, compare unhas cantas ferramentas coa súa folla de ferramentas: diámetro, lonxitude de corte, lonxitude que sobresae do portaferramentas e número de ferramenta. Os números de ferramenta son o máis importante. Unha ferramenta sen `number` posprocésase coa súa posición na lista como número, e CamCraft négase a posprocesar un programa no que dúas ferramentas sairían co mesmo número.

## Modelos

Importe a peza con **File > Model**. STEP é o formato preferido; tamén se aceptan mallas STL e OBJ. O modelo gárdase en milímetros. Un ficheiro STEP que declara polgadas lese en polgadas e móstrase en milímetros, así que comprobe unha cota coñecida co seu plano: se difire nun factor de 25.4, corrixa o ficheiro antes de continuar.

Un modelo STEP convértese nunha malla de triángulos. O límite desa malla é o orzamento de facetas STEP, 30 millóns de triángulos de forma predeterminada. Un modelo demasiado grande para o orzamento impórtase reducido, e CamCraft indica con canta precisión quedan aproximadas as súas superficies: as comprobacións contra el son máis estritas, e as operacións sobre un modelo demasiado groseiro para comprobalo rexéitanse no posprocesado. Para resolvelo, impórteo de novo cun orzamento maior: axuste **STEP facet budget (next import)** na páxina do modelo antes de importar, ou páseo desde un script, `cam.import(path, name, facetBudget)`. En ambos os casos admite de 1 000 a 60 000 000.

## Máquinas e posprocesadores

Escolla en **Setup** a máquina e o posprocesador integrados máis próximos á súa máquina; consulte [Amarres](@/guide/set-up/setups.md) e [Posprocesado](@/guide/check-and-post/posting.md). CamCraft inclúe ficheiros de máquina (`.mch`) para fresadoras xenéricas, un torno e unha máquina que fresa e tornea (un torno con ferramentas rotativas con motor), e para varias máquinas Tormach e doutras marcas, así como posprocesadores (scripts `.cps`) para Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera e Fanuc Lathe. Para unha máquina que non teña ningún, a guía para colaboradores [Incorporación de máquinas](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) explica que recolle un ficheiro de máquina e de onde proceden os seus datos.

O posprocesador do seu sistema actual non se traslada, e a súa saída non se debe copiar. Volva crear a máquina nun ficheiro `.mch` a partir do manual da súa propia máquina, e use ou escriba un posprocesador de CamCraft. Non se importa nada dos ficheiros de máquina ou de posprocesador doutro sistema.

O primeiro programa que CamCraft posprocesa para unha máquina verifícase como con calquera posprocesador novo: lea o código G, execúteo en baleiro (dry run) co fuso parado e Z elevado, e execúteo bloque a bloque antes de que faga ningún corte. Superar as comprobacións de CamCraft non é un certificado de que a súa máquina sexa segura.

## Conceptos

O seu sistema actual ten os seus propios nomes para estes conceptos; os de CamCraft son:

| Idea | En CamCraft |
|---|---|
| Unha forma de suxeitar e orientar a peza | Un **amarre**, coa súa propia máquina e posprocesador se o desexa |
| O sistema de coordenadas da peza | O **cero peza** do amarre, definido desde **Setup > Origin** |
| O material de partida | **Stock**, que pode vir dun amarre anterior |
| Un paso de corte | Unha **operation**, na lista do amarre |
| Unha ferramenta de corte | Unha **tool** na biblioteca de ferramentas, cun número no control |
| O xerador do ficheiro NC | Un **posprocesador** (`.cps`), executado cos datos do ficheiro `.mch` da máquina |

CamCraft néagase a posprocesar cando non pode demostrar que un programa é seguro fronte ao modelo, á peza en bruto, aos útiles de suxeición e aos datos da máquina que coñece. Isto pode parecer máis estrito do que está afeito; consulte [Cando CamCraft rexeita](@/guide/reference/refusals.md).

## Que non se migra

As traxectorias de ferramenta e os programas NC existentes non se importan. As operacións xéranse de novo en CamCraft a partir da peza, e o programa posprocésase outra vez. Os avances, as velocidades e todos os parámetros das operacións introdúcense de novo; manteña a súa folla de procesos antiga a carón da pantalla mentres o fai. As máquinas e os posprocesadores vólvense crear como se describe máis arriba.

## Lista de comprobación para o primeiro traballo

1. Instale e comprobe a aplicación ([Instalación](@/guide/getting-started/install.md), [Primeira execución](@/guide/getting-started/first-run.md)).
2. Importe a súa lista de ferramentas e compárea coa súa folla de ferramentas.
3. Importe a peza e comprobe unha cota, incluída a súa unidade.
4. Defina a máquina, o posprocesador, a peza en bruto e o cero peza ([Amarres](@/guide/set-up/setups.md)).
5. Engada operacións e xéreas; lea os diagnósticos.
6. Posprocese ([Posprocesado](@/guide/check-and-post/posting.md)). Un rexeitamento é un resultado, non un fallo: léao ([Rexeitamentos](@/guide/reference/refusals.md)).
7. Lea o código G. Faga unha execución en baleiro (dry run) co fuso parado e Z elevado, e despois execute bloque a bloque no control antes de cortar material.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
