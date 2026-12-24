+++
title = "Si veniu d'un altre sistema CAM"
description = "Què podeu portar a CamCraft des del vostre sistema CAM actual, com portar-ho i què cal tornar a fer."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

CamCraft llegeix els seus propis formats i els formats neutres. No llegeix els fitxers de biblioteca d'eines, els fitxers de projecte ni els postprocessadors de cap altre sistema CAM, i aquí res no li ho demana. Vosaltres traslladeu una peça i una llista d'eines en formats senzills, i la resta la torneu a crear. Aquesta pàgina ho explica pas a pas, començant per les eines.

## Actualització a la versió 0.26.0

CamCraft 0.26.0 desa el format de projecte **78**. Obre els projectes antics compatibles i els converteix en carregar-los. Les versions anteriors, inclosa la 0.25.0, rebutgen un projecte desat amb la 0.26.0. Conserveu una còpia antiga si una altra persona encara necessita una versió anterior. Aquest canvi de format inclou el significat de l'amplada de corda de Deburr, l'ordre de creació de les estacades i les reserves d'eines emmagatzemades.

Torneu a generar cada operació **part-off** abans de postprocessar un projecte antic amb el postprocessador. El solc de tall ara queda completament al costat de la barra respecte del pla de tronçat de la peça; una trajectòria anterior desada en memòria cau no es pot postprocessar fins que no es torni a generar.

Versions posteriors han tornat a canviar el format de projecte. Les notes de la versió enumeren cada canvi, i un CamCraft més antic rebutja un projecte més nou.

Per a un fitxer **STEP** sense unitat de longitud, l'aplicació d'escriptori pregunta si el model s'ha dibuixat en **millimetres** (mil·límetres) o en **inches** (polzades). Trieu la unitat prevista; Cancel no importa res. CamCraft ja no suposa que siguin mil·límetres. Les importacions per MCP i per script han d'indicar `units` (`"mm"` o `"in"`). Vegeu [Unitats i coordenades](@/guide/reference/units-and-coordinates.md#imported-models) per a les regles d'unitats existents i els límits per als portaeines i els utillatges.

## Eines

El camí és aquest: exporteu la llista d'eines del vostre sistema CAM actual en un format neutre (la majoria de sistemes poden escriure una llista d'eines en CSV o en full de càlcul), feu correspondre les seves columnes amb els camps d'eina de CamCraft, escriviu un fitxer de biblioteca d'eines de CamCraft i importeu-lo.

Una taula d'eines de Tormach PathPilot (`.csv`) o una taula de Hurco WinMax (`.TCM`) no necessita aquest fitxer: CamCraft la importa directament. Vegeu [Taules d'eines de màquina](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### El fitxer de biblioteca d'eines

Una biblioteca d'eines és un fitxer JSON en el format propi de CamCraft `camcraft-tools`, versió 1. L'aplicació proposa l'extensió `.camtools`; un nom `.json` també funciona. Té aquest aspecte:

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

- `format` ha de ser exactament com es mostra. `version` és 1 per a aquesta forma senzilla; CamCraft llegeix les versions de la 1 a la 11 (una eina amb un `max_chip_load` indicat fa que el fitxer sigui de la versió 11). `units` és opcional i, si hi és, ha de ser `"mm"`: totes les longituds del fitxer són en mil·límetres, sigui quina sigui la unitat que mostri l'aplicació. Convertiu a mil·límetres els fulls d'eines en polzades abans d'escriure el fitxer.
- Cada eina necessita un `name` no buit i únic. Un nom repetit, una definició que falta o una definició que no supera la comprovació de coherència de CamCraft fa que es rebutgi tot el fitxer, amb un missatge que anomena l'element afectat; no s'importa res a mitges.
- També s'accepta una llista simple d'objectes `{name, definition}` sense l'embolcall.

El camp `definition` d'una eina conté aquests camps. Tots els camps són obligatoris si no estan marcats com a opcionals; feu servir `0` quan un camp no s'apliqui al tipus d'eina:

| Camp | Significat |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, els tipus de tornejat `turning`, `groove`, `thread` i `form`, i més; per a un tipus que no surti aquí, copieu la paraula d'una exportació d'una eina d'aquest tipus (vegeu més avall). |
| `diameter` | Diàmetre de tall, mm. Ha de ser superior a 0 i com a màxim 500. |
| `corner_r` | Radi de cantonada, mm. `0` per a una fresa cilíndrica plana; com a màxim la meitat del diàmetre. |
| `tip_angle` | Angle de punta inclòs en graus, que llegeixen les broques (per exemple `118`). Opcional; per defecte és `0`. |
| `pitch` | Pas de rosca en mm per revolució, que llegeixen els mascles de roscar. Opcional; per defecte és `0`. |
| `flute_len` | Longitud dels llavis de tall, mm. |
| `shank_d`, `shank_len` | Diàmetre i longitud del mànec, mm. |
| `holder_d`, `holder_len` | Diàmetre i longitud del cilindre del portaeines, mm: el cos simple del portaeines que fan servir les comprovacions de col·lisió. |
| `material_group` | Etiqueta de text del material per al qual es proposen les velocitats. |
| `rpm`, `feed` | Velocitat de gir del capçal (rpm) i avanç (mm/min) proposats. |

Els camps opcionals inclouen `flutes` (el nombre d'arestes de tall, que llegeix la proposta d'avanç per dent) i `number` (el nombre d'eina del control numèric; sense aquest camp, el postprocessador escriu com a nombre d'una eina la seva posició a la llista).

La manera més ràpida de veure tots els camps d'un tipus que necessiteu és afegir una eina d'aquest tipus a l'aplicació, executar **Export library...** a la pàgina **Tool library** i obrir el fitxer; l'exportació és un JSON amb format llegible que podeu llegir i editar a mà.

### Un exemple resolt: de CSV a `camcraft-tools`

Suposem que l'exportació de la vostra llista d'eines té aquest aspecte (longituds en mm; els noms de les columnes són els que escrigui el vostre sistema, només els heu de fer correspondre una vegada):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

El fitxer de CamCraft corresponent conté les mateixes tres eines:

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

Fixeu-vos en el que ha hagut de decidir la conversió. La columna `stick_out` ha passat a ser `shank_len`; la mida del portaeines no és al CSV, de manera que l'script hi posa un cilindre de portaeines per defecte (aquí 40 mm per 50 mm) que després substituïu pels vostres portaeines reals; `tip_angle` és l'angle de punta d'una broca, que el CSV no portava, de manera que l'script indica 118 graus. Comproveu cadascuna d'aquestes dades amb el vostre full d'eines.

Un script curt fa la conversió. És Python 3, sense paquets addicionals:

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

Executeu-lo amb `python convert.py tools.csv shop.camtools`. Si el vostre full d'eines és en polzades, multipliqueu a l'script les longituds per 25.4 i els avanços (polzades per minut) per 25.4. Comproveu la sortida de l'script important-la: CamCraft rebutja un fitxer que no entén i indica l'eina i el camp que fallen.

### Importació de la biblioteca

A la pàgina **Tool library**, trieu **Import library...** i seleccioneu el fitxer. Al costat del botó, una opció de mode indica què cal fer amb els noms que el document ja té:

- **Add (rename duplicates)**: no sobreescriu mai. Una eina idèntica a una que ja teniu s'omet; una eina amb el mateix nom però diferent entra amb un nom nou, com ara `Name (2)`.
- **Update same-named**: una eina amb el mateix nom adopta la definició del fitxer al mateix lloc i conserva el nombre d'eina, de manera que les operacions que la fan servir hi continuen vinculades i es mostren com a desactualitzades fins que les torneu a generar. S'afegeixen els noms que el document no té.
- **Replace library**: el fitxer passa a ser tot el conjunt d'eines del document. S'eliminen les eines que no són al fitxer; si una operació en fa servir alguna, es rebutja tota la importació i no canvia res.

La importació informa del que ha fet (afegides, reanomenades, omeses, actualitzades i, en el cas de Replace, eliminades), i cada importació és un sol pas de desfer. La mateixa importació està disponible des d'un script com a `cam.importTools(path, "add" | "update" | "replace")`, i `cam.exportTools(path)` torna a escriure les eines del document en un fitxer de biblioteca, que també és una còpia de seguretat pràctica. Executeu un script amb `camcraft-cli script`; els verbs s'enumeren a `assets/scripts/cam.d.ts`.

### Portaeines

Una eina comença amb el cilindre de portaeines simple definit per `holder_d` i `holder_len`. Una eina també pot portar un perfil de portaeines dibuixat o un model de portaeines col·locat, que es defineix a l'apartat Body de l'editor d'eines (**Import body...**). Un fitxer de biblioteca porta aquests cossos sota una clau `body` i els importa per defecte (`holders` és true a `cam.importTools`; passeu `false` per deixar-los fora, i llavors el resum compta els portaeines que han quedat fora). Un model de portaeines importat d'un fitxer STEP d'un proveïdor passa les mateixes comprovacions d'unitats i de col·locació que es descriuen a la [guia d'utillatges de proveïdors](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Comproveu abans de fer el tall

Després d'importar, compareu unes quantes eines amb el vostre full d'eines: diàmetre, longitud de la part tallant, voladís i nombre d'eina. Els nombres d'eina són el més important. Per a una eina sense `number`, el postprocessador escriu com a nombre la seva posició a la llista, i CamCraft es nega a postprocessar un programa en què dues eines quedarien amb el mateix nombre.

## Models

Porteu la peça amb **File > Model**. STEP és el format preferit; també s'accepten malles STL i OBJ. El model s'emmagatzema en mil·límetres. Un fitxer STEP que declara polzades es llegeix en polzades i es mostra en mil·límetres, així que comproveu una cota coneguda amb el vostre plànol: si difereix en un factor de 25.4, corregiu el fitxer abans de continuar.

Un model STEP es converteix en una malla de triangles. El límit d'aquesta malla és el pressupost de facetes STEP, 30 milions de triangles per defecte. Un model massa gran per al pressupost s'importa reduït, i CamCraft indica amb quina fidelitat se n'aproximen les superfícies: les comprovacions contra el model són més estrictes, i les operacions sobre un model massa groller per comprovar-lo es rebutgen al postprocessador. Torneu-lo a importar amb un pressupost més gran per resoldre-ho: establiu **STEP facet budget (next import)** a la pàgina del model abans d'importar, o passeu-lo des d'un script, `cam.import(path, name, facetBudget)`. De totes dues maneres, accepta de 1 000 a 60 000 000.

## Màquines i postprocessadors

Trieu a **Setup** la màquina i el postprocessador integrats que més s'acostin a la vostra màquina; vegeu [Estacades](@/guide/set-up/setups.md) i [Postprocessament](@/guide/check-and-post/posting.md). CamCraft inclou fitxers de descripció de la màquina (`.mch`) per a fresadores genèriques, un torn i una màquina de tornejat i fresat (un torn amb eines motoritzades), i per a diverses màquines Tormach i d'altres, i postprocessadors (scripts `.cps`) per a Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera i Fanuc Lathe. Per a una màquina que no en tingui, la guia per a col·laboradors [Incorporació de màquines](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) explica què registra un fitxer de descripció de la màquina i d'on provenen les seves dades.

El postprocessador del vostre sistema actual no es pot traslladar, i no se n'ha de copiar la sortida. Torneu a crear la màquina en un fitxer `.mch` a partir del manual de la vostra màquina, i feu servir o escriviu un postprocessador de CamCraft. No s'importa res dels fitxers de màquina o de postprocessador d'un altre sistema.

El primer programa que CamCraft genera amb el postprocessador per a una màquina es valida com qualsevol postprocessador nou: llegiu el codi G, executeu-lo en buit amb el capçal aturat i la Z aixecada, i executeu-lo bloc a bloc abans que faci cap tall. Superar les comprovacions de CamCraft no és cap certificat que la vostra màquina sigui segura.

## Conceptes

El vostre sistema actual té els seus propis noms per a això; els de CamCraft són:

| Idea | A CamCraft |
|---|---|
| Una subjecció i orientació de la peça | Una **estacada**, amb la seva pròpia màquina i el seu postprocessador si voleu |
| El sistema de coordenades de treball | El **decalatge d'origen** de l'estacada, establert des de **Setup > Origin** |
| El material en brut | **Stock**, que pot continuar des d'una estacada anterior |
| Un pas de tall | Una **operation**, a la llista de l'estacada |
| Una eina de tall | Una **tool** a la biblioteca d'eines, amb un número al control numèric |
| El generador del fitxer NC | Un **postprocessador** (`.cps`), executat amb les dades del fitxer `.mch` de la màquina |

CamCraft es nega a passar un programa pel postprocessador quan no pot demostrar que és segur respecte del model, el material en brut, els utillatges i les dades de la màquina que coneix. Això pot semblar més estricte del que esteu acostumats; vegeu [Quan CamCraft rebutja](@/guide/reference/refusals.md).

## Què no es pot migrar

Les trajectòries de l'eina i els programes NC existents no s'importen. Les operacions es tornen a generar a CamCraft a partir de la peça, i el programa es torna a passar pel postprocessador. Els avanços, les velocitats i tots els paràmetres de les operacions s'introdueixen de nou; tingueu el vostre full de fase antic al costat de la pantalla mentre ho feu. Les màquines i els postprocessadors es tornen a crear tal com s'ha descrit més amunt.

## Llista de comprovació per a la primera feina

1. Instal·leu l'aplicació i comproveu-la ([Instal·lació](@/guide/getting-started/install.md), [Primera execució](@/guide/getting-started/first-run.md)).
2. Importeu la vostra llista d'eines i compareu-la amb el vostre full d'eines.
3. Importeu la peça i comproveu una cota, inclosa la seva unitat.
4. Establiu la màquina, el postprocessador, el material en brut i el decalatge d'origen ([Estacades](@/guide/set-up/setups.md)).
5. Afegiu operacions i genereu-les; llegiu els diagnòstics.
6. Passeu el programa pel postprocessador ([Postprocessament](@/guide/check-and-post/posting.md)). Un rebuig és un resultat, no una fallada: llegiu-lo ([Rebuigs](@/guide/reference/refusals.md)).
7. Llegiu el codi G. Feu una execució en buit amb el capçal aturat i la Z aixecada, i després executeu bloc a bloc al control numèric abans de tallar material.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
