+++
title = "Estacades"
description = "Material en brut, decalatges d'origen, màquines, postprocessadors i utillatges, per estacada."
weight = 1
aliases = ["guide/setups/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Una estacada conté el material en brut, el decalatge d'origen, la màquina, el postprocessador, els utillatges i les eines d'un sol amarratge. **Create first setup** (Setup > Setups) converteix el material en brut i el decalatge d'origen del document en una estacada explícita. **New setup** n'afegeix una altra. Una estacada buida sense cap màquina heretada fa servir la màquina **Set as default** de la Machines Library. Les operacions fallides i les inhibides compten. **Issues** explica els valors per defecte omesos o rebutjats mentre l'estacada és al projecte obert i no té cap màquina.

## L'estacada al navegador

Cada estacada apareix al navegador. Feu clic a la fila pròpia de l'estacada {{ <icon name="tree-setup" /> }} per obrir-ne la pàgina **Settings**: si és l'estacada activa, d'on prové el seu material en brut, com està alineada la peça i l'etiqueta WCS que escriu el postprocessador. A sota hi ha les files de l'estacada:

- {{ <icon name="tree-wcs" /> }} **WCS:** el decalatge d'origen de l'estacada.
- {{ <icon name="tree-stock" /> }} **Stock:** el material en brut de l'estacada.
- {{ <icon name="tree-op-group" /> }} **Operations:** les operacions de l'estacada.
- {{ <icon name="tree-machine" /> }} **Machine:** la màquina de l'estacada. Pot seguir la màquina del document o tenir-ne una de pròpia. **Load machine (.mch)** carrega un fitxer de màquina. Al navegador, un fitxer de màquina o de postprocessador que carregueu dura el que dura la sessió i es marca amb **(this session)** a les llistes. La càrrega d'un fitxer amb un nom de màquina que ja està en ús, però amb un text diferent, es rebutja i l'original continua disponible. Un sol fitxer de màquina o de postprocessador de més de 32 MiB es rebutja abans que el navegador el llegeixi. En una màquina que gira la peça amb un eix rotatiu, aquesta pàgina també indica l'origen WCS de l'estacada respecte del pivot rotatiu, que el postprocessador necessita: consulteu [Gir d'indexació](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** el postprocessador amb què escriu l'estacada: un postprocessador integrat, o **Load post (.cps)** per a un script propi.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** mordasses, brides i altres elements d'amarratge, importats o col·locats des de la biblioteca d'utillatges. Consulteu [Amarratge i utillatges](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** les eines que fan servir les operacions d'aquesta estacada, en l'ordre de canvi.

![Vista general d'una estacada a CamCraft amb l'arbre del navegador, la peça, el contorn del material en brut, el decalatge d'origen i les trajectòries de l'eina 2D generades](../../../images/guide/setup-overview.png)

## Grups del navegador

Els models es poden organitzar al navegador en **grups de models** persistents. Un grup té una clau estable (`ModelGroup1`, `ModelGroup2`, ...) que no canvia mai i una etiqueta visible que podeu canviar de nom. Un model pertany com a màxim a un grup, i un grup no conté cap geometria: no és mai la geometria de partida d'una operació, i no modifica el material en brut, la simulació ni la sortida postprocessada.

Feu clic amb el botó dret en un model i, a **Group**, trieu **Add to group…** (ofereix **New model group…** i els grups existents), **Move to group…** o **Remove from group**. Feu clic amb el botó dret a la fila d'un grup per a **Rename**, **Add models…**, **Hide group** o **Show group**, i **Delete group (keep models)**. La fila d'un grup obre la pàgina Model Group; selecciona el grup i no els seus membres. Un commutador de desplegament a la fila mostra o amaga els membres. **Hide group** amaga els membres a la vista, a més del que estableix l'ull propi de cada model, de manera que un model que havíeu amagat continua amagat quan es torna a mostrar el grup. En suprimir un grup se'n conserven els models, i en desfer la supressió d'un model, aquest torna al seu lloc dins del grup.

Els grups es desen al fitxer del projecte, i un fitxer sense grups no canvia. Les eines MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` i `remove_model_from_group` fan el mateix que el navegador, cadascuna com un sol pas de desfer. Les transformacions, les còpies i les matrius de grups, i també els grups imbricats, no formen part d'aquesta versió.

<a id="place-a-dxf-profile"></a>

## Col·loqueu un perfil DXF

Un dibuix DXF és un perfil sobre el material en brut d'una estacada, no un model sòlid. Primer creeu el material en brut. A la pàgina **Stock**, obriu **DXF profiles** i trieu **Add DXF profile…**. A l'aplicació d'escriptori també podeu deixar anar un fitxer `.dxf` sobre la finestra per importar-lo sobre el material en brut de l'estacada activa. Si el deixeu anar sense material en brut, es rebutja: "make a stock first (Setup > Stock)" (creeu primer un material en brut). Al navegador es rebutja deixar-hi anar fitxers; feu servir l'aplicació d'escriptori per a aquest procediment.

Les ordres d'automatització `import_dxf` (MCP) i `cam.importDxf(path, { setup, units, join_tol, name })` (script) el col·loquen a la cara superior del material en brut, a l'origen del material en brut. Per a un material en brut en forma de caixa o de cilindre, aquest origen és el centre XY. Si el material en brut es mou o es redimensiona, s'endú el perfil.

Cada fila de perfil té **Profile X**, **Profile Y** i **Profile angle (deg)**. Trieu **Place profile** per aplicar la col·locació, **Hide profile** o **Show profile** per canviar-ne la visibilitat, o **Delete profile** per suprimir-lo. Per exemple, X 10 mm, Y 5 mm i angle 90 col·loquen el dibuix 10 mm a l'ample i 5 mm al llarg de la cara del material en brut, girat un quart de volta. L'equivalent d'automatització és `move_dxf_profile`. El perfil es manté en aquesta cara; no té un moviment independent en Z. La importació, la col·locació i la supressió es poden desfer; amagar-lo només és un estat de la vista.

Un dibuix sense unitats queda en espera a **DXF units** i mostra l'amplada i l'alçada amb les dues lectures. Trieu **Millimeters** o **Inches** segons les unitats previstes del dibuix. **Cancel** no col·loca res; CamCraft no endevina mai les unitats. L'automatització rebutja la importació fins que no s'indiquen les unitats. Llegiu el resum d'importació per veure els elements DXF omesos.

Dos defectes del dibuix ja no fan perdre tot el contorn. Un vèrtex de polilínia repetit (un segment de longitud zero) s'omet i es compta al resum d'importació com a "zero-length polyline segment" (segment de polilínia de longitud zero), mentre que abans feia que es rebutgés el dibuix. Una línia o un arc els extrems del qual queden dins de la tolerància d'unió es rebutja individualment, i el missatge l'anomena; els seus veïns només s'uneixen allà on els seus propis extrems queden dins de la tolerància, de manera que la resta d'un contorn tancat conserva el seu llaç i un buit més ample continua obert.

**Editeu les cadenes d'un perfil.** Cada fila de perfil DXF o SVG a la pàgina Stock té dues accions, les mateixes ordres que es poden desfer que les eines MCP. Marqueu cadenes, escriviu una capa de destinació i trieu **Move chains to layer**: un nom de capa nou crea la capa. **Split into parts** converteix el perfil en un perfil per a cada peça. Un rebuig ("DXF profile chains not moved: ..." o "DXF profile not split: ...") es mostra a la pàgina i no canvia res: per exemple, un nom de capa en blanc, cap cadena marcada o un perfil d'una sola peça.

La importació DXF expandeix els blocs. Cada INSERT col·loca les línies, els arcs, els cercles, els splines i les el·lipses del seu bloc. La col·locació pot moure, girar, canviar d'escala i reflectir el bloc, i pot repetir-lo en files i columnes. Els blocs imbricats es llegeixen fins a 8 nivells. Les escales desiguals, i els splines i les el·lipses a cada mida col·locada, es converteixen en arcs tangents amb un marge de 1 µm. Un bloc que es conté a si mateix, un bloc que falta i un excés de còpies es rebutgen amb un missatge que els anomena. Un fitxer malmès que amaga un MPOLYGON o un registre de superfície 3D en una secció sense geometria es rebutja, no es llegeix sense aquest registre.

**Operacions admeses:** 2D Contour, 2D Chamfer, Trace i Engrave poden generar a partir d'un perfil sencer o de cadenes o capes seleccionades. L'operació de xamfrà (Chamfer) requereix cadenes tancades. Les operacions 2D Pocket (caixera), 2D Adaptive i 2D Offset requereixen cadenes tancades o capes seleccionades i rebutgen un perfil sencer com a origen. Slot (ranura) i Trochoidal slot requereixen una cadena seleccionada; Wire Contour requereix una cadena tancada seleccionada. Cada tipus manté les seves pròpies comprovacions d'eina, de material en brut i de geometria. Els altres tipus rebutgen la generació a partir d'un perfil amb un missatge que els anomena. Vegeu [perfils DXF](@/guide/operations/operations-2d.md#dxf-profiles) per a la resta de limitacions de fresatge. Una operació 3D necessita un model sòlid. Les altures de la part superior i inferior del model no tenen cap valor per a un perfil; feu servir referències del material en brut o fixes.

**Canvi de fitxer incompatible:** els perfils requereixen la versió 71 o posterior del format de projecte. Una compilació que només llegeix la versió 70 o anteriors rebutja un fitxer més nou en lloc d'obrir l'estacada sense els seus perfils. Conserveu una còpia més antiga quan necessiteu tornar a una compilació més antiga.

## Text escrit com a formes de contorn

El text de contorn crea formes de lletra tancades amb un tipus de lletra **TrueType**. És diferent dels traços d'una sola línia que s'utilitzen per gravar text. El llaç interior d'una lletra, com ara el forat de la O, continua sent un forat. Les formes es desen al projecte com un perfil sobre la part superior del material en brut de l'estacada; el tipus de lletra no cal per tornar a obrir aquest perfil.

Encara no hi ha cap diàleg d'escriptori per a tipus de lletra de contorn ni cap selector de tipus de lletra. Primer creeu el material en brut i després feu servir un [agent MCP](@/guide/automate/mcp.md) connectat a l'aplicació per cridar `insert_outline_text`. Per exemple, els arguments de l'eina que hi ha a continuació col·loquen l'extrem esquerre de la línia base 10 mm en horitzontal i 5 mm al llarg de la part superior del material en brut des del seu origen. Substituïu el camí del tipus de lletra per un fitxer de l'ordinador on s'executa CamCraft:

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

`height` és l'altura de les majúscules del tipus de lletra en mm, de 0.5 a 1000. `angle` gira la línia base en sentit antihorari, en graus, vist des de dalt. `letter_spacing` afegeix un espai en mm entre lletres. Feu servir un fitxer `.ttf` o un fitxer `.otf` amb contorns TrueType. Els contorns CFF, les col·leccions de tipus de lletra, els caràcters que falten, els contorns que es creuen o es toquen i el text buit es rebutgen amb un missatge que els anomena. L'estacada ha de tenir material en brut.

El resultat apareix amb els altres **DXF profiles** a la pàgina Stock. Feu servir **Profile X**, **Profile Y**, **Profile angle (deg)** i **Place profile** per moure'l tal com s'ha descrit més amunt. La inserció és un sol pas de desfer. En desar el projecte es conserven les formes tancades. Les operacions de perfil admeses i les seves limitacions indicades més amunt també s'apliquen al text de contorn, inclosa la regla de superposició de regions mostrejades per a 2D Chamfer (xamfrà). Per exemple, 2D Contour pot seguir el contorn d'una lletra, o 2D Chamfer pot trencar-ne la vora tancada; cap de les dues operacions tracta el contorn com una peça sòlida ni concedeix permís per fer cap tall en una peça que es conserva. Una operació de caixera 2D Pocket, Adaptive o Offset buida les cadenes tancades seleccionades de les lletres. El llaç interior d'una lletra (per exemple a "O") només és una illa quan també se selecciona.

## Text escrit per gravar

Escriviu el text a la pàgina de l'operació Engrave: vegeu [Engrave: text escrit](../../operations/operations-2d/#typed-text). A la pàgina **Stock**, al grup de perfils, **Add text…** obre el mateix formulari. **Insert text** crea un perfil que es pot desfer; trieu-lo com a **Source** d'una operació Engrave. El control està desactivat mentre l'estacada no té material en brut, i un text rebutjat es queda al formulari perquè el corregiu. En obrir o començar un altre projecte s'esborra l'esborrany del text.

## Models enllaçats

La importació d'un model des d'un fitxer a l'aplicació d'escriptori registra un enllaç a aquest fitxer d'origen. Quan el fitxer canvia, CamCraft el torna a importar amb l'ordre d'importació normal. Això conserva la identitat del model i deixa obsoletes les trajectòries de l'eina que en depenen. Després d'un canvi a l'origen, regenereu i verifiqueu la tasca. Per defecte, no es genera res ni s'executa el postprocessador automàticament. La importació és un sol pas de desfer. Desfer conserva el model antic fins que el fitxer torni a canviar. Si el fitxer falta o no es pot llegir, es conserva el model i s'informa del problema a la línia d'estat.

Perquè les trajectòries de l'eina segueixin els canvis sense cap clic, activeu **Regenerate toolpaths when a linked model changes** a la pàgina **Tools and import** de **Settings**. Està desactivat per defecte. Quan està activat, CamCraft espera fins que el fitxer no hagi canviat durant aproximadament un segon, el torna a importar i després regenera les operacions que el canvi ha deixat en estat Stale, tal com fa **Regenerate all stale**. Una operació que ja estava en estat Stale abans del canvi es deixa a les vostres mans. Una operació que no es pot regenerar conserva la trajectòria de l'eina antiga, es manté en estat Stale i s'anomena a la línia d'estat. No es postprocessa ni es desa res. La regeneració és un pas de desfer propi després de la importació. Si el fitxer canvia mentre s'executa una regeneració, CamCraft la deixa acabar i després importa el fitxer i torna a regenerar.

Un model d'un fitxer `.sc` de SolidCraft conserva les seves seleccions en una reimportació d'aquest tipus allà on pot. Una selecció de cara o de pedaç segueix la cara amb el mateix nom de SolidCraft, i una selecció de cadena d'arestes segueix la cadena que passa entre les mateixes cares amb nom a cada costat. Una selecció només segueix quan els noms no deixen cap dubte. Una selecció que no pot seguir es queda com estava, l'informe de reimportació l'anomena (una aresta com, per exemple, `edge 'F2:bottom | F2:side:a'`), l'operació apareix com a pendent de revisió i la generació continua rebutjant la selecció perduda amb un missatge que l'anomena.

**Save As** en una altra carpeta manté cada enllaç relatiu apuntant al mateix fitxer. Abans de desar, CamCraft torna a escriure cada enllaç relatiu en relació amb la carpeta nova (`parts/x.stl`, desat des de `old/` a `new/`, passa a ser `../old/parts/x.stl`), com un sol pas de desfer que només entra a l'historial quan el desament té èxit. Si el desament falla, els enllaços es restauren. Els enllaços absoluts i un desament a la mateixa carpeta no canvien, i tampoc el primer desament d'un projecte que no s'ha desat mai. Un enllaç que no es pot escriure com a relatiu (un fitxer en una altra unitat de disc, o una carpeta que no es pot llegir) passa a ser el camí absolut. La finestra, l'script `cam.save` i l'ordre MCP `save_project` fan això, i la línia d'estat indica quants enllaços ha tornat a escriure.

Per aturar les actualitzacions, feu clic amb el botó dret sobre el model al navegador i trieu **Unlink from** seguit del nom del fitxer. Desfer restaura l'enllaç. L'ordre MCP `set_model_link` pot enllaçar amb un altre camí o eliminar l'enllaç. Un fitxer d'origen que s'ha mogut necessita un enllaç nou; encara no hi ha cap control Link to file a la finestra. Vegeu [obrir un fitxer des de la línia d'ordres](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Decalatge d'origen

Cada estacada té un sol {{ <icon name="tree-wcs" /> }} sistema de coordenades de treball. G54 a G59 només és l'etiqueta que el postprocessador escriu per a aquest sistema. Les altures que es mesuren des del decalatge d'origen llegeixen el decalatge de l'estacada.

A la pàgina WCS, **Pick markers in viewport** accepta els marcadors de la caixa, les cantonades de la peça i els centres d'arestes rodones. Un marcador de la caixa té prioritat quan els punts se superposen. Un clic en una cantonada de la peça hi col·loca l'origen; una aresta rodona en proporciona el centre.

En una estacada de fresatge, la pàgina WCS desactiva **Tilt about X (roll)**, **Tilt about Y (pitch)** i els botons **Turn X+**, **Turn X-**, **Turn Y+** i **Turn Y-**, perquè el fresatge fa el tall al llarg de l'eix Z de la màquina i la generació rebutja un decalatge d'origen inclinat respecte de Z. Una indicació remet a **Part alignment** a la pàgina Setup, que en lloc d'això gira la peça. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** i **Level** continuen actius. **Set origin**, al peu de la pàgina, al costat de **Close**, aplica l'origen escrit. En un torn, els camps d'inclinació i els sis botons de gir continuen actius. Si un decalatge d'origen de fresatge existent ja està inclinat, la pàgina avisa que la generació el rebutjarà: feu clic a **Level** i després gireu la peça amb Part alignment.

Els controls d'alineació de l'estacada poden alinear una peça a partir de cares, eixos, tres punts o la paret d'un cilindre. Per a un cilindre, trieu **Pick wall**, seleccioneu-ne la paret corba, trieu l'eix de destinació i, opcionalment, un angle o una inversió, i després trieu **Apply cylinder**. **Place origin** pot fer servir una caixa del material en brut, una caixa del model o un vèrtex seleccionat, i manté la rotació del WCS. Aquests canvis es poden desfer. L'MCP ofereix les mateixes ordres de cilindre i d'origen.

Quan un eix del decalatge d'origen està invertit, la pàgina WCS mostra el rebuig del postprocessador per a aquesta inversió, si el postprocessador la rebutja. La pàgina només diu que el programa està emmirallat quan el postprocessador permet la inversió. Si no hi ha cap eix invertit, la pàgina no mostra cap nota d'inversió.

Face, Contour, Pocket i 2D Adaptive poden generar trajectòries per a elements geomètrics seleccionats en una estacada de fresatge alineada. **3D Pocket**, **3D Adaptive** i **3D Finish** també hi funcionen, inclosos els controls d'àrea i les corbes límit seleccionades en el sistema de l'estacada. Els controls d'àrea addicionals en els tipus 2D, la inclinació combinada amb seleccions i els tipus d'operació no verificats encara reben rebuigs que els anomenen. Manteniu cada selecció amb l'estacada a la qual està destinada; si canvieu l'alineació, les trajectòries afectades queden obsoletes.

<a id="carrying-stock-to-the-next-setup"></a>

## Traspàs del material en brut a l'estacada següent

**New setup** amb **Carry stock and WCS over** marcat inicia l'estacada nova a partir d'una còpia del material en brut i de la col·locació del decalatge d'origen de l'estacada activa; torneu a col·locar la còpia per descriure com es torna a subjectar la peça.

La còpia es fa una sola vegada. Si més tard s'engrandeix el material en brut de la primera estacada i l'estacada nova encara fa servir la seva pròpia còpia sense editar, el postprocessador queda retingut: el missatge anomena les dues estacades i indica quant sobresurt el material en brut més gran respecte de la còpia. Torneu a definir el material en brut de l'estacada nova, o feu que agafi el que deixa l'estacada anterior. Una còpia d'una còpia es compara amb el primer material en brut del qual prové. Un material en brut que heu definit vós mateix no es compara.

A la pàgina Settings de qualsevol estacada posterior a la primera, l'origen del material en brut pot ser, en canvi, el que deixa l'estacada anterior. La verificació, el mecanitzat del material restant i les comprovacions dels utillatges d'aquesta estacada veuen llavors el material que ha deixat l'estacada precedent, no el material en brut inicial. CamCraft rebutja aquesta opció, i l'anomena al missatge, quan no pot verificar el traspàs, per exemple entre estacades en màquines diferents.

Una estacada de costat pot traspassar el material en brut anterior a través de qualsevol gir al voltant de X, Y o Z, no només d'un quart de volta (90 degrees): també es traspassen una inclinació de 30 degree de la taula basculant amb suport a banda i banda i un gir oblic. El que continua rebutjat, amb un missatge que ho anomena, és un traspàs entre estacades en màquines diferents, un gir que emmiralla la peça, un traspàs en una màquina que no és una fresadora i un gir inclinat sobre un material en brut que manté el motor de camp. En un traspàs de costat, la simulació per columnes manté una envolupant conservadora: pot retenir material de més, però mai no elimina material només perquè l'estacada ha girat. Llegiu la nota de traspàs a l'informe de verificació.

Quan l'historial de talls és massa gran per llegir-lo exactament (les columnes multiplicades pels talls superen els deu milions), com després d'un desbast de tot el model, una estacada de costat es traspassa com a envolupant de columnes i no es rebutja. L'envolupant mai no és més petita que el cos i com a màxim és una cel·la més gran en una cara girada, i els talls posteriors al gir passen a les columnes. L'estacada següent ja no es jutja respecte del bloc en brut, de manera que les seves comprovacions del portaeines i del mànec no marquen com a peça el material sense mecanitzar. Qualsevol altre rebuig de la lectura exacta, com ara una geometria no finita, continua rebutjant i ho anomena al missatge.

Un material en brut en forma de caixa que conserva el seu historial de talls també conserva les parets i les cavitats mecanitzades a través d'un gir de costat, sigui o no d'un quart de volta, i no només les alçades de les columnes. El traspàs conserva la geometria escombrada per l'eina i llegeix intervals de material separats al llarg de les columnes noves, i els talls posteriors, els retalls del material en brut i els girs següents els conserven. Les comprovacions dels utillatges fan servir aquests intervals, de manera que un utillatge pot tocar una paret acabada o estar dins d'una cavitat sense una falsa col·lisió. Si un tall posterior travessa la peça, encara es detecta.

El veredicte conserva un tall no desitjat dins de la peça fet abans del gir, encara que aquella envolupant l'amagui a la vista nova. Abans de conservar els talls no desitjats dins de la peça, descompta els xamfrans, els desbarbats i les marques declarats de l'estacada que es deixa, també quan l'estacada següent comença a partir d'un bloc nou. Un tall més profund que l'acabat declarat continua sent un tall no desitjat dins de la peça; una estacada posterior no pot esborrar-lo.

## Només material en brut

Un material en brut fet a partir d'un model pot ser una peça de fosa o una peça en brut que, tal com arriba, ja queda per sota de la peça. Marqueu **The source model is raw stock only (not judged as the part)** a la pàgina Stock quan el model d'origen és aquesta peça en brut i la peça acabada és un model propi. Llavors la comprovació de talls no desitjats dins de la peça del postprocessador no jutja el model d'origen com a peça. Una operació que mecanitza el model d'origen el torna a jutjar. CamCraft ho diu i anomena la marca quan ja no coincideix amb el seu model.

Amb la marca activada, un material en brut que a les seves alçades d'entrada ja és per sota de la peça continua retenint el postprocessador, com un tall no desitjat dins de la peça. Per acceptar aquest material en brut durant la sessió, confirmeu els dèficits heretats: llavors el postprocessador compara el material en brut que rep amb el material en brut que deixa el programa, sobre la mateixa graella de simulació, i informa en una nota del nombre de cel·les que es mantenen a les alçades d'entrada, de la profunditat més gran i de la seva ubicació. Un dèficit nou o més profund continua retenint el postprocessador. La confirmació està disponible a través de l'MCP: `set_raw_stock_only` amb `report_inherited_deficits`. Només dura la sessió; en obrir el projecte s'esborra i es conserva la marca.

La confirmació té un abast reduït. Informa dels dèficits sense canvis només per a una sola estacada vertical al motor de material en brut per columnes. No els elimina en aquests casos:

- el recorregut del material en brut abasta més d'una estacada;
- una operació planificada fa servir una fresa per a contrasortides;
- el programa té una torxa: la torxa elimina material que el material en brut per columnes no veu mai;
- un palpador de contacte s'executa en una altra estacada.

Un programa de fil no llegeix mai la nota. La simulació del material en brut rebutja un tall amb fil en tots els casos i anomena les lleis del fil, perquè són les lleis del fil les que el verifiquen.

Un programa format només per palpadors de contacte o torxes no talla res, de manera que les seves operacions no jutgen cap material en brut. El recorregut del material en brut jutja aquest programa, i el postprocessador el rebutja, i l'anomena al missatge, quan el recorregut no pot traspassar el seu material en brut entre estacades.

Fora d'aquest abast, la comprovació completa de talls no desitjats dins de la peça continua vigent.

## Estacada guiada: estacada nova

A la pàgina **Setups** (**Setup > Setups**), feu clic a **Guided setup…** per obrir la finestra **Estacada guiada: estacada nova**. La finestra us guia per quatre passos (o dos quan **Set stock and WCS now** està desactivat) i crea i activa l'estacada nova en un sol pas de desfer:

1. **Machine**: trieu el camp **Machine** i **Post processor** per a aquesta estacada sense canviar la màquina del document ni cap altra estacada. La llista **Post processor** conté els postprocessadors que serveixen per a la màquina triada i comença amb el postprocessador propi del fitxer de descripció de la màquina (quan és un postprocessador integrat que serveix per a la màquina i és diferent del postprocessador del document). Desmarqueu **Set stock and WCS now** (activat per defecte) per ometre les pàgines Stock i Work origin: llavors l'estacada fa servir els valors per defecte, i no s'aplica cap bloc ni origen que s'hagi escrit abans.
2. **Stock**: marqueu **Replace stock with a block** (primera estacada) o **Define a block** (estacada posterior) per col·locar un bloc alineat amb els eixos mitjançant **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** i **Bottom Z**.
3. **Work origin**: marqueu **Place the origin at XYZ** per definir **Origin X**, **Origin Y** i **Origin Z** mantenint l'orientació existent (feu servir l'editor normal per a seleccions a la finestra gràfica o per a canvis d'orientació).
4. **Review**: comprova el resum de l'estacada abans de **Finish**. Quan creeu la primera estacada i hi ha operacions sense assignar, marqueu **I understand these changes affect unassigned operations** per continuar.

La finestra de la guia manté fixes l'alçada del cos i l'àrea d'estat, de manera que **Back**, **Next**, **Finish** i **Cancel** es mantenen en una sola fila. Qualsevol motiu pel qual no pugueu continuar apareix com una indicació simple, no com un error, i **Next** i **Finish** són els botons principals. La guia de l'eina MCP deixa el postprocessador sense definir.

<a id="machines"></a>

## Màquines

El botó d'espai de treball del grup Setup munta una màquina integrada per a fresatge, tornejat, tornejat i fresat, tall per plasma, electroerosió per fil, electroerosió per penetració o tall per làser, i la cinta només mostra les operacions que aquesta màquina pot executar. El tornejat i fresat és un torn amb eines motoritzades, no tornejat en una fresadora: vegeu [Tornejat i fresat](@/guide/check-and-post/machines.md#mill-turn). CamCraft també inclou fitxers de descripció de la màquina per a diverses fresadores Tormach. La finestra **Machines**, que s'obre des del node Machine d'una estacada al Browser, permet triar i editar la màquina. La seva pàgina **Library** permet explorar, validar i editar fitxers de descripció de la màquina `.mch`. Vegeu [Tipus de màquina](@/guide/check-and-post/machines.md) per saber què permet cada tipus.

La finestra **Machines** té dues pàgines: **This setup** i **Library**. S'obre a **This setup**. La pàgina Library té un quadre de cerca i els botons d'origen **All**, **Shipped**, **My machines**, **In project** i **Favourites**. La taula que hi ha a sota té un grup per a cada tipus de màquina: fresadora, torn, màquina de tornejat i fresat, plasma, raig d'aigua, làser, electroerosió per fil i electroerosió per penetració. **My machines** llista els fitxers de descripció de la màquina que heu afegit. Un fitxer de descripció de la màquina que afegiu (nou, copiat, importat) rep una estrella, que podeu treure. **Favourites** llista les màquines amb estrella; la pàgina s'obre en aquest botó quan alguna màquina té estrella i, si no, a **All**. La màquina que utilitza l'estacada es manté a la llista amb qualsevol dels botons. Una cerca o un botó d'origen obre cada grup que té alguna coincidència. La fitxa de detalls mostra les propietats de la màquina seleccionada. **New...** al peu llista els tipus i inicia un fitxer de descripció de la màquina nou d'aquell tipus. El peu es manteix visible mentre desplaceu la taula o la fitxa.

Un sol clic selecciona una màquina per inspeccionar-la i no canvia l'estacada. La llista **Use for** de la part superior de la pàgina indica l'estacada activa, i el botó del peu diu **Use for <setup>** amb aquest nom. Feu clic al botó, o feu doble clic a una fila vàlida i no muntada de la taula, per assignar la màquina seleccionada a l'estacada activa en un sol pas de desfer (Ctrl+Z o Cmd+Z recupera la màquina anterior). La finestra pot mostrar una estacada que no és l'activa. Aleshores la pàgina Library diu `<setup> is not the active setup`, i el botó i el doble clic continuen escrivint la màquina de l'estacada activa. Si la màquina seleccionada ja està muntada, el botó està desactivat i `Cannot assign:` ho indica. Una màquina que no supera la validació mostra `Cannot assign - fails validation`; els motius del rebuig són files d'Issues.

La llista de màquines, la llista de portaeines de la finestra de la biblioteca d'eines, les llistes de material de les files de tall i les llistes d'eina d'origen i de portaeines d'origen de la guia d'eines tenen un camp de text a la part superior de la llista oberta. En escriure-hi es filtren les entrades (sense distingir majúscules i minúscules, qualsevol part del nom); les tecles de fletxa permeten moure's, Enter tria i Escape tanca la llista i conserva el valor anterior.

Un fitxer de descripció de la màquina declara dades com ara la cursa dels eixos, el rang de velocitat de gir del capçal i la compatibilitat amb el roscatge rígid. CamCraft comprova un programa amb les dades que declara la màquina muntada abans d'executar el postprocessador. Un fitxer de descripció de la màquina no garanteix que sigui segur fer funcionar una màquina real: comproveu-ne els valors amb el manual de la vostra màquina.

## Estacades en màquines diferents

Les estacades poden estar en màquines o postprocessadors diferents. Cada grup d'aquests es genera a la seva pròpia màquina, i Post escriu un fitxer NC per màquina i postprocessador, cadascun comprovat amb la seva pròpia màquina.

<a id="setup-sheets"></a>

## Fulls de fase

La pàgina Setups llista les eines de cada estacada en l'ordre de canvi, amb les longituds de tall i de moviment ràpid i el temps estimat. **Export setup sheets…** escriu una pàgina de text per estacada. El postprocessament no els escriu.

Cada operació generada també mostra el seu propi temps estimat: a la seva fila del Browser ("est 2:06"), a la banda d'estat de la seva pàgina Properties i a la seva línia sota la seva eina a la llista d'eines, amb el temps de tall i el de moviment ràpid per separat (el temps de tall inclou les parades temporitzades dels cicles). Una operació obsoleta, fallida, bloquejada o mai generada no mostra cap temps ("stale" o "-"), mai 0. Cada fila d'eina de la llista d'eines és la suma de les seves operacions més 20 s per cada càrrega de l'eina, que es mostren com una línia "tool change" pròpia. Mentre una operació està obsoleta, la seva trajectòria antiga encara compta a la fila de l'eina, de manera que les línies de les operacions no sumen el total de la fila fins que la torneu a generar. Mitjançant MCP, `get_job` dona per a cada operació actualitzada `est_s`, `est_cut_s` i `est_rapid_s` en segons.

Sota la fila d'una operació que té **Entry positions (pre-drilled)** activat, el full indica a l'operari que primer trepi els forats d'entrada. Amb una trajectòria de l'eina actualitzada que baixa per forats trepats, llista cada entrada: la posició, la Z més baixa de la penetració en aquell punt, el diàmetre de la broca i el nom i l'eina de l'operació Drill. Si la trajectòria no baixa per cap forat trepat (per exemple, perquè la broca és massa estreta), el full ho indica i diu que l'entrada de l'operació es manté. Si la trajectòria de l'eina no està actualitzada, el full diu que les posicions d'entrada no es coneixen: genereu l'operació. Les posicions són els llocs on un descens recte amb avanç de l'operació coincideix amb el d'una operació Drill anterior de la mateixa estacada, amb un marge de 0.001 mm. Una operació sense aquest interruptor no imprimeix res.

Per saber quina unitat i quin zero utilitza cada número, consulteu [Unitats i coordenades](@/guide/reference/units-and-coordinates.md).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
