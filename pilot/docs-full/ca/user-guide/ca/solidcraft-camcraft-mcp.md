> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Controlar SolidCraft i CamCraft amb un sol agent extern

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Un sol client MCP extern, com ara Claude Code, es pot connectar a les dues aplicacions d'escriptori en una mateixa conversa. SolidCraft fa la peça. CamCraft importa la geometria desada i en programa els talls. Això no és el xat integrat AI Chat de CamCraft actuant com a client de SolidCraft.

Aquesta guia utilitza fitxers locals i dues finestres d'escriptori visibles. S'atura a la verificació per programari. No fa funcionar cap màquina ni estableix que la màquina sigui segura. Les ordres dels exemples s'han contrastat amb el codi font i l'ajuda, però no s'han executat com una sessió completa amb les dues aplicacions. Utilitzeu els esquemes d'eines de les versions que tingueu instal·lades.

## Connectar les dues finestres

Primer instal·leu les dues aplicacions d'escriptori i les CLI corresponents. Afegiu les CLI al `PATH`, o utilitzeu més avall els camins complets dels seus executables. Creeu una carpeta local dedicada per a aquest exemple. La carpeta ha d'existir abans que s'iniciï SolidCraft. A tot el que ve a continuació, substituïu `/home/USER/cad-cam-demo` pel seu camí absolut. No doneu a un agent accés a tota la vostra carpeta personal.

Inicieu les aplicacions en terminals separats:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Aquests són dos ports de bucle local (loopback) diferents, no URL HTTP. Manteniu-los locals; no els redirigiu a un altre ordinador ni els exposeu públicament. SolidCraft llegeix el testimoni de control del fitxer que la seva aplicació escriu per a aquell port. No copieu el testimoni en un xat ni en la configuració d'un client. Consulteu la seva [documentació MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) pública sobre els paquets en entorn aïllat (sandbox) i sobre com es localitza el fitxer del testimoni.

Per a Claude Code, incorporeu aquestes entrades al fitxer `.mcp.json` del projecte. Conserveu les entrades existents. Si cal, substituïu els noms dels executables pels camins complets. Al Windows, escapeu les barres invertides dels camins JSON com a `\\`.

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

Reinicieu el client i aproveu les dues entrades de servidor. Cada servidor que es comunica amb el client parla MCP per stdio. Cada CLI fa de pont amb la finestra de la seva aplicació. Per a un altre client MCP, utilitzeu el seu format de configuració de servidors stdio amb les mateixes ordres i llistes d'arguments; `.mcp.json` és específic de Claude Code. No registreu aquests ports com a punts de connexió Streamable HTTP.

Utilitzeu la llista d'eines del client per confirmar les dues connexions. Demaneu a SolidCraft `version {}` i `inspect_design {}`. Demaneu a CamCraft `get_job {}`. Abans de fer canvis, confirmeu que les respostes descriuen les finestres previstes. El client pot posar el nom del servidor com a prefix dels noms de les eines. En aquesta guia, **SolidCraft** i **CamCraft** identifiquen el servidor; els noms en format de codi són les eines que publica cada servidor, sense els prefixos propis del client.

Sense `--connect`, CamCraft crea un document independent sense interfície gràfica. La seva finestra no mostrarà aquestes edicions. El seu servidor sense interfície gràfica registra els vincles amb els models, però no executa el vigilant de fitxers de la finestra.

## Exemple: una placa amb un forat passant

Utilitzeu documents d'exemple buits, no un treball existent. Abans de començar, deseu la feina que tingueu oberta. Digueu a l'agent:

> Utilitza SolidCraft per fer una placa en mil·límetres, de 40 per 30 per 10, amb un forat passant de 6 mm a X20 Y15. Desa-la localment. Importa-la a CamCraft i prepara una operació de trepatge sobre una peça en brut ja tallada a mida. Genera i verifica, però no executis el postprocessador. Pregunta abans de fer canvis a la màquina o al postprocessador. Atura't davant de qualsevol error o cota inesperada. No enviïs captures de pantalla ni dades CAD a un proveïdor al núvol sense el meu permís explícit.

### 1. Fer i desar la peça a SolidCraft

Comproveu que les unitats del document de SolidCraft siguin mil·límetres. Utilitzeu la seva eina `describe_command` amb `{"id":"solid.box"}` i `{"id":"solid.hole"}` per comprovar els contractes de les ordres instal·lades. La [referència de modelatge](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) pública documenta el format d'aquestes ordres. Envieu cada fila a **SolidCraft**, per ordre:

| Eina | Arguments |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

La caixa comença a la seva cantonada inferior, no al centre. Un forat sense `depth` és passant: ho travessa tot. Comproveu que hi hagi un sol cos final, que els límits vagin de [0,0,0] a [40,30,10] i que el forat travessi la cara superior. Inspeccioneu els errors de les característiques abans de desar. Manteniu activada la memòria cau del model natiu quan deseu `.sc`. No preneu el missatge d'èxit d'una eina com a prova que la forma és correcta.

CamCraft llegeix contenidors `.sc` i `.solidcraft`, però només la geometria final que tenen a la memòria cau. No torna a executar els paràmetres, els esbossos ni l'historial de característiques de SolidCraft. El lector actual requereix:

- un sol cos B-rep final, no diversos cossos, un cos de malla ni una instància d'un conjunt;
- un cos de l'arrel del disseny, no un cos dins d'un component. CamCraft rebutja un cos d'un disseny vinculat, d'una còpia col·locada o d'un component desplaçat, i n'indica el nom. Encara no aplica la col·locació del component (#6707).
- unitats del document `mm`, `cm`, `m`, `in` o `ft` (el model té la seva mida real en cadascuna);
- una memòria cau vàlida, amb els resums SHA-256 del document i de les dades (payload) coincidents;
- una estructura de contenidor i memòria cau admesa i una codificació de cos `SCBREP05`.

Les estructures de memòria cau actuals són `solidcraft-model-cache/8` i `solidcraft-model-cache/10`, amb el productor `solidcraft-truck-adapter/4`. Un fitxer desat amb un SolidCraft més nou pot ser incompatible fins i tot quan té l'extensió `.sc`. Llegiu el missatge de rebuig; no l'eludiu ni canvieu l'extensió.

Si es rebutja la importació nativa, utilitzeu `export` de **SolidCraft** amb `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Després, utilitzeu aquest camí STEP per a la importació i el vincle de CamCraft que s'expliquen més avall. Exporteu només la peça prevista quan el disseny tingui altres cossos; utilitzeu el filtre d'exportació `bodies` de SolidCraft amb els noms reals dels cossos. STEP és un traspàs de geometria, no una transferència paramètrica ni de l'historial entre aplicacions. Una còpia STEP d'un disseny amb components (un disseny vinculat, una còpia col·locada o un component desplaçat) és un fitxer STEP de conjunt. CamCraft el rebutja, i n'indica el nom, quan el conjunt desplaça, gira o repeteix una peça, perquè encara no aplica les col·locacions del conjunt (#6707).

### 2. Importar i inspeccionar el vincle a CamCraft

Envieu aquestes crides a **CamCraft**. Quan la finestra us ho demani, permeteu-hi la lectura d'aquest fitxer exacte:

| Eina | Arguments |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Una importació des d'un fitxer ja vincula el model. A `get_job`, inspeccioneu `models[].source`: hi consten `path` i `sha256`. Confirmeu les cotes i l'orientació a la finestra. Un nom que ja utilitza un model actualitza aquell model, de manera que no torneu a utilitzar `Plate` per a una peça que no hi tingui relació.

Per vincular explícitament un model existent, utilitzeu `set_model_link` de **CamCraft** amb `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Això registra el resum (digest) actual del fitxer; **no** importa el fitxer. Utilitzeu `import_model` per sincronitzar una geometria diferent abans de definir un vincle. Per deixar de vigilar el fitxer, utilitzeu `{"model":"Plate","path":null}` amb la mateixa eina. `set_model_link` és al registre que munta `tools.rs::all()`. `LinkWatch` és un servei intern de la finestra, no una eina MCP que s'hagi de cridar.

### 3. Fer l'operació de trepatge a CamCraft

Aquest exemple comença amb una peça en brut que ja té les mides de la caixa exterior de la placa. No fa el refrontat del material en brut ni en fresa l'exterior. Primer inspeccioneu i aproveu manualment la selecció de la màquina d'exemple. És una plantilla de programari, no una definició confirmada de la vostra màquina física.

| Eina | Arguments |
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

Confirmeu que `DR-0600` sigui una broca de 6 mm al catàleg instal·lat. Abans de generar, comproveu-ne la llargada útil, el portaeines, els avanços, la velocitat de gir del capçal, les coordenades dels forats, les profunditats, la sortida per l'altra cara, el material en brut i el WCS. Aquí el WCS és la cantonada superior de la placa. `detect_holes` omple una operació existent de trepatge (Drill), de mandrinat (Bore) o de rosca (Thread); el seu argument és el `name` de l'operació, no el model. Comproveu que hagi trobat exactament el forat previst. No continueu amb una llista de forats buida o inesperada.

En canvi, per a una peça amb caixeres, `detect_pockets` de **CamCraft** amb `{"model":"Plate"}` llista les caixeres i ranures reconegudes sense crear cap operació. Després d'inspeccionar-les, crideu-lo amb l'`index` de la característica retornada com a `create`, un `tool` compatible del document i un `name` d'operació. Per exemple, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` només és vàlid després d'haver afegit aquesta eina i d'haver confirmat la característica 0. La placa amb el forat passant no requereix cap operació de caixera. El reconeixement utilitza la geometria; no promet que cada característica CAD correspongui a una operació CAM.

### 4. Generar, verificar i desar a CamCraft

| Eina | Arguments |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Llegiu totes les notes de generació i tots els resultats de la verificació. `verify` informa de `ok`, `held_by`, les incidències de les operacions i un `gate` a escala de programa. Que l'intercanvi MCP tingui èxit no vol dir que la verificació s'hagi superat. Atureu-vos davant d'un rebuig, una trajectòria d'eina obsoleta, un avís bloquejant o un control no superat. Corregiu-ne la causa i torneu a verificar; no elimineu cap comprovació de seguretat per aconseguir que se superi. Aproveu l'escriptura del projecte quan se us demani. Manteniu el projecte `.cc` desat separat del fitxer CAD.

## Canviar el fitxer CAD sense que el programa canviï silenciosament

Deseu un canvi de geometria deliberat a SolidCraft al mateix camí `.sc`. Si feu servir l'alternativa STEP, torneu a exportar l'STEP al mateix camí STEP vinculat; desar només el `.sc` no canvia aquell fitxer STEP.

Mentre el projecte de CamCraft està obert a la finestra d'escriptori, `LinkWatch` comprova els fitxers enllaçats aproximadament una vegada per segon. Comprova el resum criptogràfic després d'un canvi de mida o de data de modificació. Un SHA-256 nou posa a la cua una reimportació amb el mateix nom de model mitjançant `UpdateModel`. Les operacions afectades passen a **Stale**; el material en brut creat a partir d'aquest model també s'actualitza. Res no es regenera ni es passa pel postprocessador per si sol. Si el fitxer d'origen falta o no es pot llegir, es conserva el model antic i s'informa del problema. Abans de continuar, espereu que la importació hagi acabat i inspeccioneu l'estat del model i de les operacions amb `get_job`.

Torneu a revisar les seleccions d'elements i executeu `detect_holes` de nou després d'editar un forat. Si editeu una caixera, torneu a inspeccionar `detect_pockets` i reviseu la geometria i les profunditats de la seva operació. Després, genereu i verifiqueu de nou explícitament. CamCraft sense finestra no té cap vigilant automàtic: repetiu vosaltres mateixos `import_model` amb el mateix nom de model. Els camins absoluts eviten l'ambigüitat; els enllaços relatius a la finestra es resolen respecte de la carpeta del projecte desat.

## Les seleccions de cares segueixen els noms de SolidCraft

Un disseny `.sc` de SolidCraft (format 10 de la memòria cau del model) conserva el nom de SolidCraft de cada cara al costat de les facetes del model. Un fitxer de format 10 els noms del qual no s'ajusten a les facetes s'importa com abans, amb una nota.

En una reimportació del model, la selecció d'una cara o d'un pegat d'una operació segueix la seva cara pel nom de SolidCraft. Una selecció només la segueix quan els noms no deixen cap dubte: exactament una cara nova del mateix tipus té els mateixos noms. El seguiment forma part del pas de desfer de l'actualització.

Una operació amb una selecció que ha seguit la seva cara rep una línia de revisió. La línia de revisió reté el postprocessador fins que marqueu l'operació com a revisada. Cada selecció que no pot seguir la seva cara s'indica pel nom al missatge de reimportació i a la clau `picks` del resultat de `import_model`. Torneu a seleccionar aquestes cares. El fitxer de projecte desa el registre de les cares d'origen del model sota la clau opcional `source_faces`.

## Límits de la funció de desfer, de l'aprovació i de la privadesa

- **Dues piles de desfer:** `undo {}` de CamCraft només canvia l'historial de CamCraft. `undo {}` de SolidCraft només canvia l'historial de SolidCraft. Una conversa no és una transacció distribuïda. **Undo Turn** de l'AI Chat de CamCraft no desfà els canvis que un client extern ha fet a SolidCraft. Inspeccioneu totes dues aplicacions abans de desfer; una persona pot haver fet edicions entre les crides de l'agent.
- **Els fitxers són independents:** desfer una importació no desfà un desament de SolidCraft. El vigilant de la finestra no torna a aplicar immediatament el mateix resum criptogràfic del fitxer després de desfer; un altre canvi al fitxer pot activar una altra importació. Deseu explícitament la geometria CAD restaurada si aquest és l'estat compartit que voleu.
- **Confirmació manual:** mantingueu activats els mecanismes d'aprovació del client extern. Exigiu una confirmació explícita per a `post`, `load_machine` i `edit_machine`, amb els arguments exactes visibles. El filtre de la finestra de CamCraft en execució mai no aprova automàticament aquestes crides. Els canvis de fitxers i de límits també poden demanar confirmació. Quan una crida sotmesa a aprovació s'executa contra la finestra en execució, CamCraft obre un diàleg `"Approve <tool>?"` a la finestra de CamCraft i rebutja la crida fins que l'aproveu allà; després, el client ha d'enviar de nou la mateixa crida amb els mateixos arguments (si hi ha un altre diàleg de CamCraft obert, tanqueu-lo primer i torneu-ho a provar). Un servidor sense finestra no proporciona aquesta interfície d'aprovació en finestra; no doneu per fet que sí que ho fa. Aquesta guia pas a pas no fa cap crida `post`. Abans de qualsevol postprocessament posterior, una persona ha de confirmar la màquina, el control numèric, el postprocessador, la subjecció de la peça, les eines, els decalatges d'origen, els correctors d'eina i el camí de sortida. La verificació per programari no pot certificar una màquina.
- **Privadesa al núvol:** una connexió MCP local no fa que l'agent extern sigui local. Els arguments i les respostes de les eines poden enviar paràmetres CAD, noms, cotes, camins de fitxers i captures de pantalla al proveïdor del seu model. Obteniu un permís explícit per a aquestes dades abans d'utilitzar un model al núvol. Si no, utilitzeu un agent i un model realment locals o fora de línia. Comproveu la configuració de xarxa, de registre i de retenció pròpia d'aquest client. Conserveu al disc local els fitxers CAD d'intercanvi; no enganxeu els seus bytes en brut a la conversa.
- **No s'hereta cap filtre de privadesa:** el paràmetre `ai_offline_only` de l'aplicació CamCraft, els interruptors de selecció i captura de pantalla i els límits de resposta del proveïdor no controlen un client extern. No doneu per fet que elimina els blocs d'imatge ni que aplica una política de núvol per servidor que s'hagi proposat. Desactiveu al client extern les eines que retornen imatges, tret que estiguin aprovades. Reviseu també les crides de només lectura: llegir un disseny el pot divulgar encara que no canviï cap fitxer.

## Fonts i lectures complementàries

Contractes de CamCraft comprovats a `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registre i esquemes d'eines](../../crates/app/src/mcp/tools.rs), la seva [eina d'enllaç de models](../../crates/app/src/mcp/model_link_tools.rs) i la [referència d'eines generada](../agents/mcp-tools.md).
- [Pont CLI](../../crates/app/src/mcp/bridge.rs), [opcions d'inici](start-options.md) i [filtre d'aprovació en viu](../../crates/app/src/mcp/live.rs).
- [Lector natiu de SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [restriccions de la memòria cau](../../crates/kernel/src/solidcraft/cache.rs) i [vigilant d'enllaços de la finestra](../../crates/ui/src/model_link_watch.rs).

La documentació pública d'MCP i la referència de modelatge de SolidCraft estan enllaçades més amunt a `69ac4646de58dc64befd804157e95120a1622803`. Llegiu-les per conèixer els canvis de la versió instal·lada. Són referències d'interfície, no proves que aquesta guia pas a pas s'hagi executat en totes dues aplicacions.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
