+++
title = "Amarres"
description = "Pezas en bruto, ceros peza, máquinas, posprocesadores e útiles de suxeición, por amarre."
weight = 1
aliases = ["guide/setups/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Un amarre contén a peza en bruto, o cero peza, a máquina, o posprocesador, os útiles de suxeición e as ferramentas dunha suxeición da peza. **Create first setup** (Setup > Setups) converte a peza en bruto e o cero peza do documento nun amarre explícito. **New setup** engade outro. Un amarre baleiro sen máquina herdada usa a máquina marcada con **Set as default** na Machines Library. As operacións falladas e suprimidas tamén contan. **Issues** explica as máquinas predeterminadas omitidas ou rexeitadas mentres o amarre está no proxecto aberto e non ten máquina.

## O amarre no navegador

Cada amarre aparece no navegador. Prema na fila do propio amarre {{ <icon name="tree-setup" /> }} para abrir a súa páxina **Settings**: se é o amarre activo, de onde vén a súa peza en bruto, como está aliñada a peza e a etiqueta WCS que escribe o posprocesador. Debaixo están as filas do amarre:

- {{ <icon name="tree-wcs" /> }} **WCS:** o cero peza do amarre.
- {{ <icon name="tree-stock" /> }} **Stock:** a peza en bruto do amarre.
- {{ <icon name="tree-op-group" /> }} **Operations:** as operacións do amarre.
- {{ <icon name="tree-machine" /> }} **Machine:** a máquina do amarre. Pode seguir a máquina do documento ou ter a súa propia. **Load machine (.mch)** carga un ficheiro de máquina. No navegador web, un ficheiro de máquina ou de posprocesador que se carga dura o que dura a sesión e aparece marcado como **(this session)** nas listas. A carga dun ficheiro cuxo nome de máquina xa está en uso, cun texto diferente, rexéitase e o orixinal segue dispoñible. Un só ficheiro de máquina ou de posprocesador de máis de 32 MiB rexéitase antes de que o navegador web o lea. Nunha máquina que xira a peza cun eixe rotativo, esta páxina tamén indica a orixe do WCS do amarre medida desde o pivote do eixe rotativo, que o posprocesador necesita: consulte [Desprazamento ao indexar](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** o posprocesador co que escribe o amarre: un posprocesador integrado, ou **Load post (.cps)** para un script propio.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** mordazas, bridas e outros elementos de suxeición de pezas, importados ou colocados desde a biblioteca de útiles de suxeición. Consulte [Suxeición de pezas e útiles](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** as ferramentas que usan as operacións deste amarre, na orde de cambio.

![Vista xeral dun amarre de CamCraft que mostra a árbore do navegador, a peza, o contorno da peza en bruto, o cero peza e as traxectorias 2D xeradas](../../../images/guide/setup-overview.png)

## Grupos do navegador

Os modelos pódense organizar no navegador en **grupos de modelos** persistentes. Un grupo ten unha clave estable (`ModelGroup1`, `ModelGroup2`, ...) que nunca cambia e unha etiqueta visible que se pode renomear. Un modelo pertence como máximo a un grupo, e un grupo non contén xeometría: nunca é a fonte dunha operación e non cambia a peza en bruto, a simulación nin a saída posprocesada.

Prema co botón dereito nun modelo e, en **Group**, escolla **Add to group…** (ofrece **New model group…** e os grupos existentes), **Move to group…** ou **Remove from group**. Prema co botón dereito na fila dun grupo para **Rename**, **Add models…**, **Hide group** ou **Show group**, e **Delete group (keep models)**. A fila dun grupo abre a páxina Model Group; selecciona o grupo e non os seus membros. Un control despregable na fila mostra ou oculta os membros. **Hide group** oculta os membros na vista ademais do ollo propio de cada modelo, polo que un modelo que vostede tiña oculto segue oculto cando se volve mostrar o grupo. Ao eliminar un grupo consérvanse os seus modelos, e ao desfacer a eliminación dun modelo este volve ao seu lugar no seu grupo.

Os grupos gárdanse no ficheiro do proxecto, e un ficheiro sen grupos non cambia. As ferramentas MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` e `remove_model_from_group` fan o mesmo que o navegador, cada unha como un só paso de desfacer. As transformacións de grupos, as copias, as matrices e os grupos aniñados non forman parte desta versión.

<a id="place-a-dxf-profile"></a>

## Colocar un perfil DXF

Un debuxo DXF é un perfil sobre a peza en bruto dun amarre, non un modelo sólido. Cree primeiro a peza en bruto. Na páxina **Stock**, abra **DXF profiles** e escolla **Add DXF profile…**. Na aplicación de escritorio tamén pode soltar un ficheiro `.dxf` sobre a xanela para importalo na peza en bruto do amarre activo. Soltar un ficheiro sen peza en bruto rexéitase: "make a stock first (Setup > Stock)". No navegador web rexéitase soltar ficheiros; use a aplicación de escritorio para este fluxo de traballo.

Os comandos de automatización `import_dxf` (MCP) e `cam.importDxf(path, { setup, units, join_tol, name })` (script) colócano na parte superior da peza en bruto, na orixe da peza en bruto. Nunha peza en bruto en forma de caixa ou de cilindro, esa orixe é o centro XY. Unha peza en bruto movida ou redimensionada leva consigo o seu perfil.

Cada fila de perfil ten **Profile X**, **Profile Y** e **Profile angle (deg)**. Escolla **Place profile** para aplicar a colocación, **Hide profile** ou **Show profile** para cambiar a visibilidade, ou **Delete profile** para eliminalo. Por exemplo, X 10 mm, Y 5 mm e un ángulo de 90 colocan o debuxo a 10 mm a lo ancho e 5 mm ao longo da cara da peza en bruto, xirado un cuarto de volta. O equivalente en automatización é `move_dxf_profile`. O perfil permanece nesa cara; non ten un movemento independente en Z. A importación, a colocación e a eliminación pódense desfacer; a ocultación é un estado da vista.

Un debuxo sen unidades queda á espera en **DXF units**, que mostra o seu ancho e a súa altura segundo as dúas interpretacións. Escolla **Millimeters** ou **Inches** segundo as unidades previstas do debuxo. **Cancel** non coloca nada; CamCraft nunca adiviña as unidades. A automatización rexeita a importación ata que se indiquen as unidades. Lea o resumo da importación para ver os elementos DXF omitidos.

Dous fallos do debuxo xa non fan perder o contorno enteiro. Un vértice de polilínea repetido (un segmento de lonxitude cero) omítese e cóntase no resumo da importación como "zero-length polyline segment" (segmento de polilínea de lonxitude cero), cando antes facía que se rexeitase o debuxo. Unha liña ou un arco cuxos extremos quedan dentro da tolerancia de unión rexéitase por si só, cunha mensaxe que o nomea, e os seus veciños únense só onde os seus propios extremos quedan dentro da tolerancia, de modo que o resto dun contorno pechado conserva o seu lazo e un oco máis ancho queda aberto.

**Edite as cadeas dun perfil.** Cada fila de perfil DXF ou SVG da páxina Stock ten dúas accións, que son os mesmos comandos que se poden desfacer das ferramentas MCP. Marque cadeas, escriba unha capa de destino e escolla **Move chains to layer**: un nome de capa novo crea a capa. **Split into parts** converte o perfil nun perfil por cada peza. Un rexeitamento ("DXF profile chains not moved: ..." ou "DXF profile not split: ...", é dicir, non se moveron as cadeas ou non se puido dividir o perfil) móstrase na páxina e non cambia nada: por exemplo, un nome de capa en branco, ningunha cadea marcada ou un perfil dunha soa peza.

A importación DXF expande os bloques. Cada INSERT coloca as liñas, os arcos, os círculos, as splines e as elipses do seu bloque. A colocación pode mover, xirar, escalar e reflectir o bloque, e pode repetilo en filas e columnas. Os bloques aniñados lense ata 8 niveis. As escalas desiguais, así como as splines e as elipses en cada tamaño colocado, convértense en arcos tanxentes cunha precisión de 1 µm. Un bloque que se contén a si mesmo, un bloque que falta e un exceso de copias rexéitanse cunha mensaxe que os nomea. Un ficheiro danado que oculta un rexistro MPOLYGON ou de superficie 3D nunha sección sen xeometría rexéitase; non se le omitindo ese rexistro.

**Operacións admitidas:** 2D Contour, 2D Chamfer, Trace e Engrave poden xerar a partir dun perfil enteiro ou de cadeas ou capas seleccionadas. Chamfer require cadeas pechadas. 2D Pocket, 2D Adaptive e 2D Offset requiren cadeas pechadas ou capas escollidas e rexeitan un perfil enteiro como orixe. Slot e Trochoidal slot requiren unha cadea escollida; Wire Contour require unha cadea pechada escollida. Cada tipo mantén as súas propias comprobacións de ferramenta, peza en bruto e xeometría. Os demais tipos rexeitan a xeración a partir de perfís cunha mensaxe que os nomea. Consulte [perfís DXF](@/guide/operations/operations-2d.md#dxf-profiles) para os demais límites de fresado. Unha operación 3D precisa un modelo sólido. As alturas de cara superior e de cara inferior do modelo non teñen valor nun perfil; use referencias da peza en bruto ou fixas.

**Cambio incompatible no ficheiro:** os perfís requiren a versión 71 ou posterior do formato de proxecto. Unha compilación que só le a versión 70 ou anteriores rexeita un ficheiro máis novo en lugar de abrir o amarre sen os seus perfís. Conserve unha copia máis antiga para cando precise volver a unha compilación anterior.

## Texto escrito como formas de contorno

O texto de contorno crea formas de letras pechadas cunha fonte **TrueType**. É distinto dos trazos dunha soa liña que se usan para o gravado de texto. O lazo interior dunha letra, como o oco do O, segue sendo un oco. As formas gárdanse no proxecto como un perfil sobre a cara superior da peza en bruto do amarre; non se precisa a fonte para volver abrir ese perfil.

Aínda non hai na aplicación de escritorio un diálogo de fontes de contorno nin un selector de fontes. Cree primeiro a peza en bruto e despois use un [axente MCP](@/guide/automate/mcp.md) conectado á aplicación para chamar a `insert_outline_text`. Por exemplo, os seguintes argumentos da ferramenta colocan o extremo esquerdo da liña base 10 mm a través e 5 mm ao longo da cara superior da peza en bruto desde a súa orixe. Substitúa a ruta da fonte por un ficheiro do ordenador que executa CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` é a altura das maiúsculas da fonte en mm, de 0.5 a 1000. `angle` xira a liña base en sentido antihorario, en graos, vista desde arriba. `letter_spacing` engade un espazo en mm entre as letras. Use un ficheiro `.ttf` ou un ficheiro `.otf` con contornos TrueType. Os contornos CFF, as coleccións de fontes, os caracteres que faltan, os contornos que se cruzan ou se tocan e o texto baleiro rexéitanse cunha mensaxe que os nomea. O amarre debe ter peza en bruto.

O resultado aparece cos demais **DXF profiles** na páxina Stock. Use **Profile X**, **Profile Y**, **Profile angle (deg)** e **Place profile** para movelo como se describe máis arriba. A inserción é un só paso de desfacer. Ao gardar o proxecto consérvanse as formas pechadas. As operacións de perfil admitidas e os seus límites anteriores aplícanse tamén ao texto de contorno, incluída a regra de solapamento de rexións mostreadas para 2D Chamfer. Por exemplo, 2D Contour pode seguir o contorno dunha letra, ou 2D Chamfer pode achafranar o seu bordo pechado; ningunha das dúas operacións trata o contorno como unha peza sólida nin dá permiso para facer un corte nunha peza que se conserva. Un 2D Pocket, Adaptive ou Offset baleira as cadeas pechadas escollidas das letras. O lazo interior dunha letra (por exemplo, no "O") é unha illa só cando tamén se escolle.

## Texto escrito para gravar

Escriba o texto na páxina da operación Gravado: consulte [Gravado: texto escrito](../../operations/operations-2d/#typed-text). Na páxina **Stock**, no grupo de perfís, **Add text…** abre o mesmo formulario. **Insert text** crea un perfil que se pode desfacer; escólloo como **Source** dunha operación Gravado. O control está desactivado mentres o amarre non teña peza en bruto, e un texto rexeitado permanece no formulario para que o corrixa. Ao abrir ou comezar outro proxecto bórrase o borrador de texto.

## Modelos vinculados

A importación dun modelo desde un ficheiro na aplicación de escritorio rexistra un vínculo a ese ficheiro de orixe. Cando ese ficheiro cambia, CamCraft impórtao de novo co comando de importación normal. Así consérvase a identidade do modelo e as traxectorias da ferramenta que dependen del quedan obsoletas. Rexenere e verifique o traballo despois dun cambio na orixe. De xeito predeterminado, nada se xera nin se posprocesa automaticamente. A importación é un só paso de desfacer. Desfacer conserva o modelo antigo ata que o ficheiro volva cambiar. Se o ficheiro falta ou non se pode ler, consérvase o modelo e o problema indícase na liña de estado.

Para que as traxectorias da ferramenta se actualicen sen facer clic, active **Regenerate toolpaths when a linked model changes** na páxina **Tools and import** de **Settings**. Está desactivado de xeito predeterminado. Cando está activado, CamCraft agarda ata que o ficheiro leve arredor dun segundo sen cambiar, impórtao de novo e despois rexenera as operacións que o cambio deixou como Stale (obsoletas), igual que fai **Regenerate all stale**. Unha operación que xa estaba Stale antes do cambio queda para que a trate vostede. Unha operación que non se pode rexenerar conserva a súa traxectoria antiga, segue Stale e noméase na liña de estado. Non se posprocesa nin se garda nada. A rexeneración é un paso de desfacer propio, posterior á importación. Se o ficheiro cambia mentres se está a rexenerar, CamCraft deixa que a rexeneración remate e despois importa o ficheiro e rexenera outra vez.

Un modelo dun ficheiro `.sc` de SolidCraft conserva as súas seleccións nunha reimportación deste tipo cando é posible. Unha selección de cara ou de parche segue a cara co mesmo nome de SolidCraft, e unha selección de cadea de arestas segue a cadea que vai entre as mesmas caras con nome de cada lado. Unha selección só segue a súa cara ou cadea cando os nomes non deixan dúbidas. Unha selección que non pode seguila queda como estaba, o informe de reimportación indica o seu nome (unha aresta, por exemplo, como `edge 'F2:bottom | F2:side:a'`), a operación aparece como pendente de revisión e a xeración segue rexeitando a selección perdida cunha mensaxe que a nomea.

**Save As** noutro cartafol mantén cada vínculo relativo apuntando ao mesmo ficheiro. Antes de gardar, CamCraft volve escribir cada vínculo relativo con respecto ao novo cartafol (`parts/x.stl` gardado desde `old/` en `new/` pasa a ser `../old/parts/x.stl`), como un só paso de desfacer que só entra no historial cando o gardado ten éxito. Se o gardado falla, os vínculos restáuranse. Os vínculos absolutos e o gardado no mesmo cartafol non cambian, nin tampouco o primeiro gardado dun proxecto que nunca se gardou. Un vínculo que non se pode escribir como relativo (un ficheiro noutra unidade ou un cartafol que non se pode ler) pasa a ser a ruta absoluta. A xanela, o script `cam.save` e a ferramenta MCP `save_project` fan todos isto, e a liña de estado indica cantos vínculos se volveron escribir.

Para deter as actualizacións, prema co botón dereito no modelo no navegador e escolla **Unlink from** seguido do nome do ficheiro. Desfacer restaura o vínculo. A ferramenta MCP `set_model_link` pode vincular a outra ruta ou eliminar o vínculo. Un ficheiro de orixe que se moveu precisa un vínculo novo; aínda non hai na xanela un control para vincular a un ficheiro. Consulte [abrir un ficheiro desde a liña de comandos](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Cero peza

Cada amarre ten un sistema de coordenadas de traballo {{ <icon name="tree-wcs" /> }} propio. G54 a G59 é só a etiqueta que o posprocesador escribe para el. As alturas que se miden desde o cero peza len o cero peza do amarre.

Na páxina WCS, **Pick markers in viewport** admite os marcadores da caixa, as esquinas da peza e os centros das arestas redondas. Un marcador da caixa ten prioridade cando hai puntos superpostos. Un clic nunha esquina da peza coloca alí a orixe; unha aresta redonda achega o seu centro.

Nun amarre de fresado, a páxina WCS desactiva **Tilt about X (roll)**, **Tilt about Y (pitch)** e os botóns **Turn X+**, **Turn X-**, **Turn Y+** e **Turn Y-**, porque no fresado o corte faise ao longo do eixe Z da máquina e a xeración rexeita un cero peza inclinado con respecto a Z. Unha indicación remite a **Part alignment** na páxina Setup, que o que xira é a peza. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** e **Level** seguen activos. **Set origin**, no pé da páxina, a carón de **Close**, aplica a orixe escrita. Nun torno, os campos de inclinación e os seis botóns de xiro seguen activos. Se un cero peza de fresado existente xa está inclinado, a páxina advirte de que a xeración o rexeitará: prema **Level** e despois xire a peza con Part alignment.

Os controis de aliñamento do amarre poden aliñar unha peza a partir de caras, eixes, tres puntos ou a parede dun cilindro. Para un cilindro, escolla **Pick wall**, seleccione a súa parede curva, escolla o eixe de destino e, opcionalmente, o ángulo ou a inversión, e despois escolla **Apply cylinder**. **Place origin** pode usar a caixa da peza en bruto, a caixa do modelo ou un vértice seleccionado e conserva a rotación do WCS. Estes cambios pódense desfacer. MCP ofrece os mesmos comandos de cilindro e de orixe.

Cando un eixe do cero peza está invertido, a páxina WCS mostra o rexeitamento do posprocesador para esa inversión, se o posprocesador a rexeita. A páxina di que o programa está en espello só cando o posprocesador permite a inversión. Sen ningún eixe invertido, a páxina non mostra ningunha nota sobre inversións.

Face, Contour, Pocket e 2D Adaptive poden xerar as características seleccionadas nun amarre de fresado aliñado. **3D Pocket**, **3D Adaptive** e **3D Finish** tamén funcionan nel, incluídos os controis de área e os límites seleccionados no sistema de referencia do amarre. Os controis de área adicionais nos tipos 2D, a inclinación combinada con seleccións e os tipos de operación non verificados seguen recibindo rexeitamentos que os nomean. Manteña cada selección co amarre previsto; ao cambiar o aliñamento, as traxectorias afectadas quedan desactualizadas.

<a id="carrying-stock-to-the-next-setup"></a>

## Pasar a peza en bruto ao seguinte amarre

**New setup** con **Carry stock and WCS over** marcado comeza o novo amarre a partir dunha copia da peza en bruto e da colocación do cero peza do amarre activo; recoloque a copia para describir como se volve amarrar a peza.

A copia faise unha soa vez. Se máis tarde se agranda a peza en bruto do primeiro amarre e o novo amarre aínda usa a súa propia copia sen editar, o posprocesado queda retido: a mensaxe nomea os dous amarres e indica canto sobresae a peza en bruto máis grande respecto da copia. Defina de novo a peza en bruto do novo amarre, ou deixe que tome o que deixa o amarre anterior. A copia dunha copia compárase coa primeira peza en bruto da que procede. Unha peza en bruto que defina vostede mesmo non se compara.

Na páxina Settings de calquera amarre posterior ao primeiro, a orixe da peza en bruto pode ser, en cambio, o que deixa o amarre anterior. A verificación, o mecanizado do material restante e as comprobacións dos útiles de suxeición dese amarre ven entón o material que deixou o amarre anterior, non a peza en bruto inicial. CamCraft rexeita esa opción cunha mensaxe que a nomea cando non pode verificar o traspaso, por exemplo entre amarres en máquinas distintas.

Un amarre de lado pode recibir a peza en bruto anterior a través de calquera xiro arredor de X, Y ou Z, non só dun cuarto de volta (90 graos): tamén se traspasa cunha inclinación de 30 graos da mesa xiratoria basculante e cun xiro oblicuo. O que segue rexeitado, cunha mensaxe que o nomea, é un traspaso entre amarres en máquinas distintas, un xiro que pon a peza en espello, un traspaso nunha máquina que non é unha fresadora e un xiro inclinado sobre unha peza en bruto que mantén o motor de campos. Para un traspaso de lado, a simulación por columnas mantén unha envolvente conservadora: pode conservar material de máis, pero nunca elimina material só porque o amarre xirou. Lea a nota sobre o traspaso no informe de verificación.

Cando o historial de cortes é demasiado grande para lelo con exactitude (o número de columnas multiplicado polo de cortes pasa de dez millóns), como despois dun desbaste do modelo completo, a peza en bruto traspásase a un amarre de lado como a envolvente por columnas e non se rexeita. A envolvente nunca é menor que o corpo e, nunha cara xirada, é como máximo unha cela maior, e os cortes posteriores ao xiro pasan ás columnas. O seguinte amarre xa non se avalía fronte ao bloque en bruto, polo que as súas comprobacións do portaferramentas e do mango non sinalan como peza o material sen cortar. Calquera outro rexeitamento da lectura exacta, como unha xeometría non finita, segue rexeitando cunha mensaxe que o nomea.

Unha peza en bruto en forma de caixa que conserva o seu historial de cortes tamén conserva as paredes e cavidades mecanizadas a través dun xiro de lado, sexa ou non dun cuarto de volta, e non só as alturas das columnas. O traspaso conserva a xeometría do varrido da ferramenta e le intervalos de material separados ao longo das novas columnas, e os cortes posteriores, os recortes da peza en bruto e os seguintes xiros consérvanos. As comprobacións dos útiles de suxeición usan eses intervalos, de modo que un útil pode tocar unha parede acabada ou aloxarse nunha cavidade sen unha falsa colisión. Un corte posterior que atravese a peza séguese detectando.

O veredicto conserva un corte non desexado da ferramenta na peza (gouge) feito antes do xiro, mesmo se esa envolvente o oculta na nova vista. Antes de conservar os cortes non desexados, desconta os chafráns, os rebarbados e os marcados declarados do amarre que se abandona, tamén cando o seguinte amarre parte dun bloque novo. Un corte máis profundo que o acabado declarado segue sendo un corte non desexado; un amarre posterior non pode borralo.

## Só a peza en bruto inicial

Unha peza en bruto feita a partir dun modelo pode ser unha fundición ou un material en bruto preformado que, tal como chega, xa queda por debaixo da peza. Marque **The source model is raw stock only (not judged as the part)** na páxina Stock cando o modelo de orixe sexa ese material en bruto e a peza acabada teña o seu propio modelo. A comprobación de cortes non desexados do posprocesador non avalía entón o modelo de orixe como a peza. Unha operación que mecanice o modelo de orixe volve avalialo. CamCraft avisa, co nome, cando unha marca xa non coincide co seu modelo.

Coa marca activada, unha peza en bruto que nas súas alturas de entrada xa está por debaixo da peza segue retendo o posprocesado, como un corte non desexado. Para aceptar esa peza en bruto durante a sesión, recoñeza os déficits herdados: o posprocesador compara entón a peza en bruto que recibe coa peza en bruto que deixa o programa, na mesma grella de simulación, e informa nunha nota do número de celas que quedan nas súas alturas de entrada, da maior profundidade e da súa localización. Un déficit novo ou máis profundo segue retendo o posprocesado. O recoñecemento está dispoñible a través de MCP: `set_raw_stock_only` con `report_inherited_deficits`. Dura só durante a sesión; ao abrir o proxecto bórrase e mantense a marca.

O recoñecemento ten un alcance reducido. Só informa dos déficits sen cambios para un único amarre vertical no motor de peza en bruto por columnas. Non os elimina nestes casos:

- o percorrido da peza en bruto abrangue máis dun amarre;
- unha operación planificada usa unha fresa para zonas inaccesibles desde arriba (undercut);
- o programa ten un soprete: o soprete elimina material que a peza en bruto por columnas nunca ve;
- un palpador de contacto funciona noutro amarre.

Un programa de fío nunca le a nota. A simulación da peza en bruto rexeita un corte con fío en todos os casos e nomea as leis do fío, porque son as leis do fío as que o verifican.

Un programa só de palpadores de contacto ou de sopretes non corta nada, polo que as súas operacións non avalían ningunha peza en bruto. O percorrido da peza en bruto avalía ese programa, e o posprocesador rexéitao cunha mensaxe que o nomea cando o percorrido non pode pasar a súa peza en bruto dun amarre a outro.

Fóra dese alcance, a comprobación completa de cortes non desexados segue en vigor.

## Amarre guiado: novo amarre

Na páxina **Setups** (**Setup > Setups**), prema **Guided setup…** para abrir a xanela **Amarre guiado: novo amarre**. Guía ao longo de catro pasos (ou dous cando **Set stock and WCS now** está desactivado) e crea e activa o novo amarre nun único paso de desfacer:

1. **Machine**: escolla **Machine** e **Post processor** para este amarre sen cambiar a máquina do documento nin ningún outro amarre. A lista **Post processor** contén os posprocesadores que serven para a máquina escollida e comeza co posprocesador propio do ficheiro de datos da máquina (cando é un posprocesador integrado que serve para a máquina e difire do posprocesador do documento). Desmarque **Set stock and WCS now** (activado por defecto) para omitir as páxinas Stock e Work origin: o amarre usa entón os valores por defecto, e non se aplica un bloque nin unha orixe escritos antes.
2. **Stock**: marque **Replace stock with a block** (primeiro amarre) ou **Define a block** (amarre posterior) para colocar un bloque aliñado cos eixes mediante **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** e **Bottom Z**.
3. **Work origin**: marque **Place the origin at XYZ** para definir **Origin X**, **Origin Y** e **Origin Z** mantendo a orientación existente (use o editor habitual para as seleccións na xanela gráfica ou os cambios de orientación).
4. **Review**: comproba o resumo do amarre antes de **Finish**. Ao crear o primeiro amarre cando hai operacións sen asignar, marque **I understand these changes affect unassigned operations** para continuar.

A xanela da guía mantén fixas a altura do corpo e a zona de estado, para que **Back**, **Next**, **Finish** e **Cancel** queden nunha mesma fila. Calquera motivo polo que non poida continuar aparece como unha simple indicación, non como un erro, e **Next** e **Finish** son os botóns principais. A guía da ferramenta MCP deixa o posprocesador sen definir.

<a id="machines"></a>

## Máquinas

O botón de espazo de traballo do grupo Setup monta unha máquina integrada para fresado, torneadura, fresado-torneadura, corte por plasma, electroerosión por fío, electroerosión por penetración ou corte por láser, e a cinta mostra só as operacións que esa máquina pode executar. O fresado-torneadura é un torno con ferramentas rotativas con motor, non torneadura nunha fresadora: consulte [Fresado-torneadura](@/guide/check-and-post/machines.md#mill-turn). CamCraft tamén inclúe ficheiros de datos de máquina para varias fresadoras Tormach. A xanela **Machines**, que se abre desde o nodo Machine dun amarre no Browser, selecciona e edita a máquina. A súa páxina **Library** permite explorar, validar e editar ficheiros de datos de máquina `.mch`. Consulte [Tipos de máquina](@/guide/check-and-post/machines.md) para saber o que permite cada tipo.

A xanela **Machines** ten dúas páxinas: **This setup** e **Library**. Ábrese en **This setup**. A páxina Library ten unha caixa de busca e os botóns de orixe **All**, **Shipped**, **My machines**, **In project** e **Favourites**. A táboa situada debaixo deles ten un grupo para cada tipo de máquina: fresadora, torno, fresadora-torno, plasma, chorro de auga, láser, electroerosión por fío e electroerosión por penetración. **My machines** mostra os ficheiros de máquina que vostede engadiu. Un ficheiro de máquina que engada (novo, copia, importación) recibe unha estrela, e pode quitarlla. **Favourites** mostra as máquinas marcadas con estrela; a páxina ábrese nesta lista cando algunha máquina ten estrela e, se non, en **All**. A máquina que usa o amarre permanece na lista con calquera dos botóns. Unha busca ou un botón de orixe abre cada grupo que teña algunha coincidencia. A tarxeta de detalles mostra as propiedades da máquina seleccionada. **New...**, no pé, mostra os tipos e comeza un novo ficheiro de máquina do tipo escollido. O pé permanece visible mentres se desprazan a táboa ou a tarxeta.

Un só clic selecciona unha máquina para examinala, e non cambia o amarre. A lista **Use for** da parte superior da páxina indica o nome do amarre activo, e o botón do pé pon **Use for <setup>** con ese nome. Prema o botón, ou faga dobre clic nunha fila válida e non montada da táboa, para asignar a máquina seleccionada ao amarre activo nun só paso de desfacer (Ctrl+Z ou Cmd+Z restaura a máquina anterior). A xanela pode mostrar un amarre que non sexa o activo. Nese caso, a páxina Library indica `<setup> is not the active setup`, e o botón e o dobre clic seguen escribindo a máquina do amarre activo. Se a máquina seleccionada xa está montada, o botón está desactivado e `Cannot assign:` indícao. Unha máquina que non supera a validación mostra `Cannot assign - fails validation`; os seus motivos de rexeitamento son filas de Issues.

A lista de máquinas, a lista de portaferramentas da xanela da biblioteca de ferramentas, as listas de materiais das filas de corte e as listas de ferramentas e portaferramentas de orixe da guía de ferramentas teñen un campo de texto na parte superior da lista aberta. Ao escribir fíltranse as entradas (sen distinguir maiúsculas de minúsculas, calquera parte do nome); as teclas de frecha moven a selección, Enter escolle e Escape pecha a lista e conserva o valor anterior.

Un ficheiro de máquina declara datos como o percorrido dos eixes, o rango de velocidades do fuso e a compatibilidade co roscado ríxido. CamCraft comproba un programa cos datos que declara a máquina montada antes de posprocesalo. Un ficheiro de máquina non é unha garantía de que sexa seguro poñer en marcha unha máquina real: comprobe os seus números no manual da súa máquina.

## Amarres en máquinas diferentes

Os amarres poden estar en máquinas ou posprocesadores diferentes. Cada un destes grupos xérase na súa propia máquina, e Post escribe un ficheiro NC por cada máquina e posprocesador, cada un comprobado coa súa propia máquina.

<a id="setup-sheets"></a>

## Follas de procesos

A páxina Setups mostra as ferramentas de cada amarre en orde de cambio, coas lonxitudes de corte e de avance rápido e o tempo estimado. **Export setup sheets…** escribe unha páxina de texto por amarre. O posprocesado non as escribe.

Cada operación xerada mostra tamén o seu propio tempo estimado: na súa fila do Browser ("est 2:06"), na banda de estado da súa páxina Properties e na súa liña baixo a súa ferramenta na Tool list, co tempo de corte e o de avance rápido por separado (o tempo de corte inclúe as pausas dos ciclos). Unha operación obsoleta, fallida, bloqueada ou nunca xerada non mostra ningún tempo ("stale" ou "-"), nunca 0. Cada fila de ferramenta da Tool list é a suma das súas operacións máis 20 s por cada carga da ferramenta, que se mostran nunha liña propia "tool change". Mentres unha operación está obsoleta, a súa traxectoria antiga segue contando na fila da ferramenta, polo que as liñas das operacións non suman o total da fila ata que a xere de novo. A través de MCP, `get_job` dá para cada operación actualizada `est_s`, `est_cut_s` e `est_rapid_s` en segundos.

Baixo a fila dunha operación con **Entry positions (pre-drilled)** activado, a folla indica ao operario que debe tradear primeiro os furados de entrada. Cunha traxectoria da ferramenta actualizada que baixa por furados tradeados, a folla enumera cada entrada: a súa posición, a Z máis baixa da penetración nese punto, o diámetro da broca e o nome e a ferramenta da operación de tradeado. Se a traxectoria non baixa por ningún furado tradeado (por exemplo, a broca é demasiado estreita), a folla indícao, e tamén que se mantén a entrada da operación. Se a traxectoria da ferramenta non está actualizada, a folla indica que non se coñecen as posicións de entrada: xere a operación. As posicións son os lugares onde un descenso recto en avance da operación coincide cun dunha operación de tradeado anterior no mesmo amarre, cunha marxe de 0.001 mm. Unha operación sen esta opción activada non imprime nada.

Para saber que unidade e que cero usa cada número, consulte [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
