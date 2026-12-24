> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Manexar SolidCraft e CamCraft cun único axente externo

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Un único cliente MCP externo, como Claude Code, pode conectarse ás dúas aplicacións de escritorio nunha mesma conversa. SolidCraft fai a peza. CamCraft importa a xeometría gardada e programa os seus cortes. Non se trata do AI Chat integrado de CamCraft actuando como cliente de SolidCraft.

Esta guía usa ficheiros locais e dúas xanelas de escritorio visibles. Remata na verificación por software. Non pon en marcha ningunha máquina nin demostra a seguridade da máquina. Os exemplos de comandos comprobáronse contra o código fonte e a axuda, pero non se executaron como unha sesión completa coas dúas aplicacións. Use os esquemas das ferramentas das versións que teña instaladas.

## Conectar as dúas xanelas

Instale primeiro as dúas aplicacións de escritorio e as súas CLI correspondentes. Poña as CLI no `PATH` ou use as rutas completas dos seus executables máis abaixo. Cree un cartafol local dedicado para este exemplo. O cartafol debe existir antes de que se inicie SolidCraft. Substitúa `/home/USER/cad-cam-demo` pola súa ruta absoluta en todos os lugares que aparecen máis abaixo. Non lle dea a un axente acceso a todo o seu cartafol persoal.

Inicie as aplicacións en terminais separados:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Son dous portos de bucle local (loopback) diferentes, non URL HTTP. Manteñaos locais; non os redirixa a outro computador nin os expoña publicamente. SolidCraft le o token de control do ficheiro que a súa aplicación escribe para ese porto. Non copie o token nun chat nin na configuración dun cliente. Consulte a súa [documentación MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) pública sobre os paquetes illados (sandbox) e a localización do ficheiro do token.

Para Claude Code, incorpore estas entradas ao `.mcp.json` do proxecto. Conserve as entradas existentes. Substitúa os nomes dos executables por rutas completas se é necesario. En Windows, escape as barras invertidas das rutas en JSON como `\\`.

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

Reinicie o cliente e aprobe as dúas entradas de servidor. Cada servidor de cara ao cliente fala MCP a través de stdio. Cada CLI fai de ponte coa xanela da súa propia aplicación. Para outro cliente MCP, use o seu formato de configuración de servidores stdio cos mesmos comandos e listas de argumentos; `.mcp.json` é específico de Claude Code. Non rexistre estes portos como puntos de conexión Streamable HTTP.

Use a lista de ferramentas do cliente para confirmar as dúas conexións. Pídalle a SolidCraft `version {}` e `inspect_design {}`. Pídalle a CamCraft `get_job {}`. Antes de facer cambios, confirme que as respostas describen as xanelas previstas. O cliente pode antepoñer o nome do servidor aos nomes das ferramentas. Nesta guía, **SolidCraft** e **CamCraft** identifican o servidor; os nomes en formato de código son as ferramentas que publica cada servidor, sen os prefixos propios do cliente.

Sen `--connect`, CamCraft crea un documento separado sen interface gráfica. A súa xanela non amosará eses cambios. O seu servidor sen interface gráfica rexistra as ligazóns aos modelos, pero non executa o vixilante de ficheiros da xanela.

## Exemplo: unha placa cun furado pasante

Use documentos de exemplo baleiros, non un traballo existente. Garde calquera traballo existente antes de comezar. Dígalle ao axente:

> Usa SolidCraft para facer unha placa en milímetros, de 40 por 30 por 10, cun furado pasante de 6 mm en X20 Y15. Gárdaa localmente. Impórtaa en CamCraft e prepara unha operación de tradeado sobre un material en bruto xa cortado á medida. Xera e verifica, pero non posproceses. Pregunta antes de facer cambios na máquina ou no posprocesador. Detente ante calquera erro ou cota inesperada. Non envíes capturas de pantalla nin datos CAD a un provedor na nube sen o meu permiso explícito.

### 1. Facer e gardar a peza en SolidCraft

Comprobe que as unidades do documento de SolidCraft son milímetros. Use a súa ferramenta `describe_command` con `{"id":"solid.box"}` e `{"id":"solid.hole"}` para comprobar os contratos dos comandos instalados. A [referencia de modelado](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) pública documenta a forma destes comandos. Envíe cada fila a **SolidCraft**, por orde:

| Ferramenta | Argumentos |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

A caixa comeza na súa esquina inferior, non no seu centro. Un furado sen `depth` atravesa todo o material. Comprobe que hai un único corpo final, que os límites van de [0,0,0] a [40,30,10] e que o furado atravesa a cara superior. Revise os erros das características antes de gardar. Manteña activada a caché nativa do modelo ao gardar o `.sc`. Non tome a mensaxe de éxito dunha ferramenta como proba da forma.

CamCraft le contedores `.sc` e `.solidcraft`, pero só a súa xeometría final gardada na caché. Non reproduce os parámetros, os bosquexos nin o historial de características de SolidCraft. O lector actual require:

- un único corpo B-rep final, non varios corpos, un corpo de malla nin unha instancia de ensamblaxe;
- un corpo da raíz do deseño, non un corpo dentro dun compoñente. CamCraft rexeita un corpo dun deseño ligado, dunha copia colocada ou dun compoñente movido, e indica o seu nome na mensaxe. Aínda non aplica a colocación do compoñente (#6707).
- unidades do documento `mm`, `cm`, `m`, `in` ou `ft` (o modelo ten o seu tamaño real en calquera delas);
- unha caché válida na que coincidan os resumos SHA-256 do documento e dos datos (payload);
- unha estrutura de contedor e caché compatible e a codificación de corpos `SCBREP05`.

As estruturas de caché actuais son `solidcraft-model-cache/8` e `solidcraft-model-cache/10`, co produtor `solidcraft-truck-adapter/4`. Un ficheiro gardado cun SolidCraft máis recente pode ser incompatible aínda que a súa extensión sexa `.sc`. Lea o motivo dun rexeitamento; non o eluda nin cambie a extensión.

Se se rexeita a importación nativa, use `export` de **SolidCraft** con `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Despois use esa ruta STEP para a importación e a ligazón de CamCraft que se indican máis abaixo. Exporte só a peza prevista cando o deseño teña outros corpos; use o filtro de exportación `bodies` de SolidCraft cos nomes reais dos corpos. STEP é unha transferencia de xeometría, non un traspaso paramétrico nin do historial entre aplicacións. Unha copia STEP dun deseño con compoñentes (un deseño ligado, unha copia colocada ou un compoñente movido) é un ficheiro STEP de ensamblaxe. CamCraft rexéitao, indicando o seu nome, cando a ensamblaxe move, xira ou repite unha peza, porque aínda non aplica as colocacións de ensamblaxe (#6707).

### 2. Importar e inspeccionar a ligazón en CamCraft

Envíe estas chamadas a **CamCraft**. Cando se lle pida na xanela, permita a lectura só dese ficheiro concreto:

| Ferramenta | Argumentos |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Unha importación desde un ficheiro xa liga o modelo. En `get_job`, inspeccione `models[].source`: rexistra `path` e `sha256`. Confirme as cotas e a orientación na xanela. Un nome que xa usa un modelo actualiza ese modelo, así que non reutilice `Plate` para unha peza sen relación.

Para ligar explicitamente un modelo existente, use `set_model_link` de **CamCraft** con `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Isto rexistra o resumo actual do ficheiro; **non** importa o ficheiro. Use `import_model` para sincronizar unha xeometría diferente antes de establecer unha ligazón. Para deixar de vixiar o ficheiro, use `{"model":"Plate","path":null}` coa mesma ferramenta. `set_model_link` está no rexistro que monta `tools.rs::all()`. `LinkWatch` é un servizo interno da xanela, non unha ferramenta MCP que se poida chamar.

### 3. Crear a operación de tradeado en CamCraft

Este exemplo comeza cunha peza en bruto que xa ten as medidas da caixa exterior da placa. Non fai o planeado da peza en bruto nin fresa o seu exterior. Primeiro inspeccione e aprobe manualmente a selección da máquina de exemplo. É un modelo de software, non unha definición confirmada da súa máquina física.

| Ferramenta | Argumentos |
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

Confirme que `DR-0600` é unha broca de 6 mm no catálogo instalado. Antes da xeración, comprobe a súa lonxitude útil, o portaferramentas, os avances, a velocidade de xiro, as coordenadas do furado, as profundidades, a saída pola parte inferior, o material en bruto e o WCS. O WCS é aquí a esquina superior da placa. `detect_holes` completa unha operación existente Drill, Bore ou Thread (tradeado, mandriñado ou rosca); o seu argumento é o `name` da operación, non o modelo. Comprobe que atopou exactamente o furado previsto. Non continúe cunha lista de furados baleira ou inesperada.

En cambio, para unha peza con caixeados, `detect_pockets` de **CamCraft** con `{"model":"Plate"}` enumera os caixeados e as rañuras recoñecidos sen crear ningunha operación. Despois de inspeccionalos, chámeo co `index` da característica devolta como `create`, unha `tool` compatible do documento e un `name` de operación. Por exemplo, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` só é válido despois de engadir esa ferramenta e de confirmar a característica 0. A placa co furado pasante non require unha operación de caixeado. O recoñecemento usa a xeometría; non promete que cada característica CAD corresponda a unha operación CAM.

### 4. Xerar, verificar e gardar en CamCraft

| Ferramenta | Argumentos |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Lea todas as notas de xeración e todos os resultados da verificación. `verify` informa de `ok`, `held_by`, os resultados das operacións e un `gate` a nivel de programa. Un intercambio MCP correcto non equivale a unha verificación superada. Deténase ante un rexeitamento, unha traxectoria obsoleta, un aviso bloqueante ou un control de paso non superado. Corrixa a causa e volva verificar; non elimine unha comprobación de seguridade para conseguir que se supere. Aprobe a escritura do proxecto cando se lle pida. Manteña o proxecto `.cc` gardado separado do ficheiro CAD.

## Cambiar o ficheiro CAD sen cambiar o programa de forma inadvertida

Garde un cambio de xeometría intencionado en SolidCraft na mesma ruta `.sc`. Se usa a alternativa STEP, volva exportar o STEP á mesma ruta STEP ligada; gardar só o `.sc` non cambia ese ficheiro STEP.

Mentres o proxecto de CamCraft está aberto na xanela de escritorio, `LinkWatch` comproba os ficheiros ligados aproximadamente unha vez por segundo. Comproba o resumo (digest) despois dun cambio no tamaño ou na hora de modificación. Un SHA-256 novo pon en cola unha reimportación co mesmo nome de modelo mediante `UpdateModel`. As operacións afectadas pasan a **Stale**; o material en bruto creado a partir dese modelo tamén se actualiza. Nada se rexenera nin se posprocesa por si só. Se a orixe falta ou non se pode ler, o modelo anterior queda no seu sitio e infórmase do problema. Agarde a que remate a importación e inspeccione o estado do modelo e das operacións con `get_job` antes de continuar.

Volva comprobar as seleccións de elementos e execute `detect_holes` de novo despois de editar un burato. Se edita un caixeado, inspeccione `detect_pockets` de novo e revise a xeometría e as profundidades da súa operación. Despois, xere e verifique de novo de forma explícita. CamCraft sen xanela (headless) non ten vixilancia automática: repita vostede `import_model` co mesmo nome de modelo. As rutas absolutas evitan ambigüidades; as ligazóns relativas á xanela resólvense respecto do cartafol do proxecto gardado.

## As seleccións de caras seguen os nomes de SolidCraft

Un deseño `.sc` de SolidCraft (formato 10 da caché de modelos) conserva o nome que SolidCraft dá a cada cara xunto ás facetas do modelo. Un ficheiro de formato 10 cuxos nomes non encaixan coas facetas impórtase como antes, cunha nota.

Ao reimportar o modelo, unha selección de cara ou de parche dunha operación segue a súa cara polo nome de SolidCraft. Unha selección só a segue cando os nomes non deixan dúbida: exactamente unha cara nova do mesmo tipo ten os mesmos nomes. Este seguimento forma parte do paso de desfacer da actualización.

Unha operación cunha selección que seguiu a súa cara recibe unha liña de revisión. A liña de revisión retén o posprocesado ata que marque a operación como revisada. Cada selección que non pode seguir a súa cara nómbrase na mensaxe de reimportación e na clave `picks` do resultado de `import_model`. Volva seleccionar esas caras. O ficheiro de proxecto garda o rexistro das caras de orixe do modelo na clave opcional `source_faces`.

## Límites de desfacer, aprobación e privacidade

- **Dúas pilas de desfacer:** `undo {}` de CamCraft só cambia o historial de CamCraft. `undo {}` de SolidCraft só cambia o historial de SolidCraft. Unha conversa non é unha transacción distribuída. **Undo Turn** do AI Chat de CamCraft non desfai os cambios que un cliente externo fixo en SolidCraft. Inspeccione as dúas aplicacións antes de desfacer; unha persoa pode ter feito edicións entre as chamadas do axente.
- **Os ficheiros son independentes:** desfacer unha importación non desfai un gardado de SolidCraft. A vixilancia da xanela non volve aplicar de inmediato o mesmo resumo (digest) dese ficheiro despois de desfacer; outro cambio no ficheiro pode activar outra importación. Garde de forma explícita a xeometría CAD restaurada se ese é o estado compartido que se pretende.
- **Confirmación manual:** manteña activadas as opcións de aprobación do cliente externo. Esixa confirmación explícita para `post`, `load_machine` e `edit_machine`, cos argumentos exactos á vista. O control de aprobación da xanela en execución de CamCraft nunca aproba automaticamente esas chamadas. Os cambios de ficheiros e de límites tamén poden pedir confirmación. Cando unha chamada sometida a aprobación se executa contra a xanela en execución, CamCraft abre un diálogo `"Approve <tool>?"` na xanela de CamCraft e rexeita a chamada ata que a aprobe alí; despois diso, o cliente debe enviar de novo a mesma chamada cos mesmos argumentos (se hai outro diálogo de CamCraft aberto, pécheo primeiro e tente de novo). Un servidor sen xanela (headless) non ofrece esta interface de aprobación en xanela; non dea por feito que a ofrece. Este percorrido guiado non fai ningunha chamada `post`. Antes de calquera posprocesado posterior, unha persoa debe confirmar a máquina, o control numérico, o posprocesador, o amarre de pezas, as ferramentas, os correctores e desprazamentos e a ruta de saída. A verificación por software non pode certificar unha máquina.
- **Privacidade na nube:** unha conexión MCP local non fai que o axente externo sexa local. Os argumentos e as respostas das ferramentas poden enviar parámetros CAD, nomes, cotas, rutas de ficheiros e capturas de pantalla ao provedor do seu modelo. Obteña permiso explícito para eses datos antes de usar un modelo na nube. En caso contrario, use un axente e un modelo realmente locais ou sen conexión. Comprobe a configuración propia de rede, rexistro e retención dese cliente. Manteña os ficheiros de intercambio CAD no disco local; non pegue os seus bytes en bruto na conversa.
- **Non se herda ningunha barreira de privacidade:** a opción `ai_offline_only` da aplicación CamCraft, os interruptores de selección e capturas de pantalla e os límites de resposta do provedor non controlan un cliente externo. Non dea por feito que elimina os bloques de imaxe nin que aplica unha política de nube por servidor que se propoña. Desactive no cliente externo as ferramentas que devolven imaxes, salvo que estean aprobadas. Revise tamén as chamadas de só lectura: ler un deseño pode revelalo mesmo cando ningún ficheiro cambia.

## Fontes e lecturas adicionais

Contratos de CamCraft comprobados en `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Rexistro de ferramentas e esquemas](../../crates/app/src/mcp/tools.rs), a súa [ferramenta de ligazón de modelos](../../crates/app/src/mcp/model_link_tools.rs) e a [referencia de ferramentas xerada](../agents/mcp-tools.md).
- [Ponte de CLI](../../crates/app/src/mcp/bridge.rs), [opcións de inicio](start-options.md) e [barreira de aprobación en execución](../../crates/app/src/mcp/live.rs).
- [Lector nativo de SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [restricións da caché](../../crates/kernel/src/solidcraft/cache.rs) e [vixilante de ligazóns da xanela](../../crates/ui/src/model_link_watch.rs).

A documentación pública de MCP de SolidCraft e a súa referencia de modelado están ligadas máis arriba na versión `69ac4646de58dc64befd804157e95120a1622803`. Léaas para coñecer os cambios da versión instalada. Son referencias de interface, non unha proba de que este percorrido guiado se executase nas dúas aplicacións.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
