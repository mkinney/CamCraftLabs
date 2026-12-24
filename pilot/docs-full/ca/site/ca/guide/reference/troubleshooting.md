+++
title = "Resolució de problemes"
description = "Trobeu el missatge que veieu i apreneu què significa i com solucionar-ho."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Aquesta pàgina està organitzada segons el que veieu. Trobeu el missatge (o el seu començament; les parts entre claudàtors angulars s'omplen amb la vostra operació, eina o números), llegiu què significa i després seguiu la solució. Per a les regles que hi ha darrere dels rebuigs, consulteu [Com llegir un rebuig](@/guide/reference/refusals.md).

## L'aplicació no obre cap finestra

### `no GPU adapter could render to this window`

**Significat.** CamCraft dibuixa amb la targeta gràfica, i cap dels adaptadors que ha provat no ha pogut presentar la imatge a la finestra. A continuació, el missatge enumera què s'ha provat i què s'ha omès.

**Causes.** Un controlador gràfic antic o inexistent; un escriptori remot o una màquina virtual sense GPU; un controlador que funciona amb un sol backend gràfic.

**Solució.**
1. Actualitzeu el controlador gràfic i torneu a engegar l'aplicació.
2. Trieu un backend: engegueu CamCraft amb `--gpu-backend dx12`, `metal`, `vulkan` o `gl`, o assigneu un d'aquests valors a la variable d'entorn `CAMCRAFT_GPU_BACKEND`. L'opció de la línia d'ordres preval sobre la variable.
3. Si una targeta no és la correcta, indiqueu la que voleu amb `--gpu <part of its name>` (o `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Significat.** El backend que heu demanat no és cap dels quatre. CamCraft el rebutja indicant-ne el nom, en lloc de triar-ne un altre sense avisar.

**Solució.** Corregiu l'ortografia a `--gpu-backend` o `CAMCRAFT_GPU_BACKEND`. Una opció sense valor (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) es rebutja de la mateixa manera: doneu-li un valor.

## L'escriptori es penja o es reinicia quan s'obre CamCraft (Linux, dues GPU)

**Significat.** Teniu més d'una targeta gràfica, i CamCraft ha dibuixat la seva finestra en una targeta dedicada que no té cap monitor connectat, mentre que els vostres monitors són a l'altra targeta (sovint la integrada al processador). Alguns escriptoris Wayland no aconsegueixen agafar la imatge d'una targeta que no controla cap monitor. S'ha observat amb KDE Plasma 6.8 i una targeta Intel Arc en un ordinador de sobretaula: l'escriptori registra `Vulkan device lost` i pot fallar, cosa que tanca totes les finestres obertes. Altres programes a la mateixa targeta fan el mateix, per exemple `vkcube`, de manera que la causa és l'escriptori i el controlador gràfic, no CamCraft.

El registre (`camcraft.log`) diu quina targeta s'ha utilitzat. Quan hi havia una segona targeta disponible, també conté una línia que comença per `gpu: drawing on the discrete`.

**Solució.** Trieu la targeta on teniu connectats els monitors:
1. Engegueu CamCraft amb `--gpu <part of its name>`, per exemple `--gpu "UHD Graphics 630"`, o assigneu el mateix text a `CAMCRAFT_GPU`. Els noms són a les línies `gpu: seen` del registre.
2. O bé executeu-lo mitjançant X11 en lloc de Wayland, cosa que manté la targeta dedicada: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## El càlcul a la GPU passa a la CPU

El registre pot informar de `uncaptured GPU error` o `GPU compute device lost`. Aleshores el dispositiu de càlcul compartit queda desactivat durant la resta del procés. CamCraft conserva el motiu de la primera fallada, el registra una vegada i utilitza la via de la CPU per als càlculs posteriors de tall del material en brut. No torna a crear repetidament el dispositiu de càlcul que ha fallat.

Per engegar amb el càlcul desactivat, definiu `CAMCRAFT_GPU_COMPUTE=off` abans d'engegar CamCraft. Això no selecciona l'adaptador que dibuixa la finestra. El pas del càlcul a la CPU no permet recuperar-se de totes les fallades del controlador gràfic: si la finestra no es pot dibuixar, seguiu els passos de resolució de problemes de la finestra descrits més amunt. El pas a la CPU no omet la verificació ni acredita la seguretat de la màquina.

## Postprocessament

Tots aquests apareixen a la finestra **Post refused**; no s'ha escrit res al fitxer.

### `no operations to post`

**Significat.** El document no té cap operació per escriure.

**Solució.** Afegiu una operació, genereu-la i torneu a executar el postprocessador.

### `no operations to post: every operation is suppressed`

**Significat.** Hi ha operacions, però totes estan desactivades, de manera que el programa quedaria buit.

**Solució.** Torneu a activar les operacions que han de ser al programa.

### `<operation>: no toolpath yet - generate it first`

**Significat.** L'operació no s'ha generat mai, de manera que no hi ha res per passar pel postprocessador.

**Solució.** Seleccioneu l'operació, feu clic a **Generate** i torneu a executar el postprocessador.

### `<operation>: inputs moved since generation - regenerate before posting`

**Significat.** La trajectòria de l'eina de l'operació està desactualitzada. El model, el material en brut, l'eina, el decalatge d'origen o els paràmetres propis de l'operació han canviat després de generar-la. La pàgina de l'operació mostra el mateix estat com a `Stale`, amb el motiu.

**Solució.** Seleccioneu l'operació i feu clic a **Generate**. Per trobar totes les operacions obsoletes, busqueu `Stale` a les pàgines de les operacions. Una eina amb el mateix nom carregada des d'un fitxer de biblioteca d'eines també fa que les operacions que la utilitzen quedin obsoletes: torneu-les a generar.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Significat.** L'eina amb què es va construir l'operació s'ha suprimit, ja no és una eina o no pot fer el tall d'aquest tipus d'operació (el missatge indica què necessita l'operació). Tornar a generar no serviria de res, per això es bloqueja la sortida del postprocessador i el missatge indica el nom de l'operació i de l'eina.

**Solució.** Obriu l'operació, trieu una eina adequada a la seva pestanya Geometry (o torneu a afegir l'eina) i torneu a fer clic a **Generate**.

### `<operation>: tool <n> is not in the library`

**Significat.** El número d'eina de l'operació no és a la biblioteca d'eines del document.

**Solució.** Afegiu l'eina, o trieu-ne una altra per a l'operació, i després torneu a generar.

### `post blocked - <operation>: <n> warning(s): ...`

**Significat.** Les comprovacions pròpies de l'operació han trobat alguna cosa insegura a la seva trajectòria de l'eina. Els moviments assenyalats estan marcats a la vista gràfica. Les files següents expliquen els avisos habituals.

**Solució.** Llegiu els avisos, corregiu el paràmetre o la geometria que indica cadascun i torneu a generar.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Significat.** La simulació de tot el programa ha trobat material eliminat de la peça, en un nombre de cel·les de la graella, amb la profunditat més desfavorable i la seva ubicació.

**Causes.** Un sobregruix massa petit o negatiu; una eina massa gran per a una cantonada; el material en brut o el model mal col·locats l'un respecte de l'altre; la trajectòria de l'eina d'una operació anterior que fa un tall dins la superfície d'acabat.

**Solució.**
1. Executeu **Simulate** i **Deviate** per veure on passa.
2. Corregiu l'operació que fa el tall en aquell lloc (comproveu-ne el sobregruix, l'eina i les profunditats) i torneu-la a generar.
3. Torneu a executar el postprocessador.

### `stock sim did not judge this program: ...`

**Significat.** La simulació del material en brut no ha pogut comprovar el programa, de manera que CamCraft no pot dir que sigui segur. Quan tampoc cap altra comprovació cobreix les operacions, es rebutja la sortida del programa pel postprocessador en lloc de donar el programa per bo sense haver-lo avaluat.

**Solució.** Llegiu el motiu que hi ha després dels dos punts. Els motius típics són que falta el material en brut (vegeu l'entrada `no stock yet` més avall) o que una operació no té un resultat actualitzat: definiu el material en brut, torneu a generar les operacions anomenades i torneu a executar el postprocessador.

### `<operation> carries no generator-time verify verdict`

**Significat.** La trajectòria de l'eina de l'operació s'ha generat sense la comprovació de seguretat que s'executa durant la generació, de manera que res no l'ha avaluada.

**Solució.** Torneu a generar l'operació.

## Les operacions queden obsoletes després d'una actualització

Una versió nova pot corregir un defecte en un generador de trajectòries de l'eina. Quan una correcció així canvia la trajectòria de l'eina, cada trajectòria de l'eina en memòria cau que un projecte va desar abans de la correcció apareix com a obsoleta una vegada. Torneu a generar aquestes operacions abans de passar-les pel postprocessador. D'aquesta manera, un moviment antic erroni mai no es pot postprocessar sense avís.

## Avisos de verificació (col·lisions)

Es mostren a la pàgina de l'operació i a la finestra gràfica, i bloquegen el postprocessador.

### `shank/holder at move <n> collides with the uncut stock` (o `... the part or an island`)

**Significat.** El mànec o el portaeines de l'eina entra dins del material en aquest moviment: l'eina és massa curta per a la profunditat, o el portaeines és massa ample per a l'espai.

**Solució.** Feu servir una eina més llarga o més voladís (**Tools**, el portaeines i la llargada de l'eina), un portaeines més prim o una profunditat de passada més petita, i torneu a generar.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Significat.** El portaeines s'acosta a la peça o al material en brut sense mecanitzar a menys de la seva distància de seguretat.

**Solució.** La mateixa d'abans: més voladís o un portaeines més petit.

La simulació NC d'un programa extern (un programa que CamCraft no ha generat) també llegeix l'eina tal com està muntada: el voladís, el coll dibuixat i el cos del portaeines, avaluats respecte a la peça, i no un simple cilindre. Per tant, un collar del portaeines que colpeja la peça en un programa així es notifica com una troballa de cos de la simulació, i no es dona per bo en silenci.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Significat.** Un moviment ràpid passaria a través del material en brut en lloc de passar-hi per sobre. El moviment és per sota del pla de seguretat, o és al pla de seguretat i el mateix pla és dins del material en brut. En el segon cas, l'operació també porta la nota `Clearance in stock: ...` amb les altures.

**Solució.** Pugeu l'altura de seguretat a la pestanya Heights de l'operació fins a la part superior del material en brut o més amunt, i torneu a generar. Fer un planejat per rebaixar el material en brut en una operació anterior no corregeix un pla de seguretat que és dins del material en brut: el primer moviment de l'operació encara ha de passar per sobre del material en brut, sense tocar-lo, tal com era al començament (vegeu més avall l'apartat sobre el primer moviment ràpid).

La simulació NC d'un programa postprocessat o extern talla el material en brut en l'ordre del programa i avalua cada moviment ràpid respecte al material en brut que deixen els moviments anteriors, de manera que també s'hi detecta un moviment ràpid dins de material en brut que encara no s'ha tallat. Un moviment ràpid que la comprovació no ha pogut abastar dins del seu pressupost diu "rapid move <n> was not judged (station budget spent)" (moviment ràpid no avaluat: pressupost d'estacions esgotat). Això no vol dir que hagi superat la comprovació.

### `tool meets the part on rapid move <n>`

**Significat.** L'eina, el mànec o el portaeines toca la peça acabada en un moviment ràpid. El moviment pot ser una pujada o una baixada, no només un desplaçament travesser. Aquest no és el missatge sobre el material en brut d'abans: el pla de seguretat pot ser correcte. El diagnòstic mostra els moviments ràpids contra la peça en un grup propi, separats dels moviments ràpids contra el material en brut, cadascun amb el seu número de moviment. La funció `verify` d'MCP notifica el tipus `rapid_in_part`. La troballa bloqueja el postprocessador.

**Solució.** Seleccioneu el moviment indicat a la finestra gràfica. Allunyeu de la peça l'entrada o el moviment d'unió, pugeu l'altura de reculada o de seguretat, o feu servir un conjunt d'eina més curt o més prim. Després torneu a generar.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Significat.** Després d'un canvi d'eina, la màquina no sap on és l'eina sobre la taula. Primer puja o baixa fins a l'altura de seguretat, i després es desplaça a aquesta altura fins a l'inici de l'operació. Aquest moviment pot passar per sobre de qualsevol zona del material en brut o de qualsevol utillatge. (El postprocessador de Haas, en canvi, puja fins a l'altura segura de la màquina quan el fitxer de màquina n'indica una, i baixa a l'inici de l'operació. La comprovació és la mateixa.) Aquí, l'altura de seguretat `Z<h>` és més baixa que la part superior del material en brut o d'un utillatge (`Z<t>`), de manera que el moviment hi podria topar. La comprovació té en compte tot el material en brut tal com era al començament i tots els utillatges de l'estacada, siguin on siguin, perquè no se sap d'on ve l'eina. En una operació inclinada (3+2), les altures es mesuren al llarg de l'eina inclinada, des de l'origen del pla inclinat.

**Solució.** Pugeu l'altura de seguretat a la pestanya Heights de l'operació per sobre de `Z<t>`, i torneu a generar. Això també s'aplica a una operació en una caixera que una operació anterior ja ha tallat: la seva altura de seguretat encara ha de quedar per sobre de la part superior del material en brut tal com era al començament, i per sobre de la part superior de cada utillatge.

En passar pel postprocessador i amb **Verify** es torna a fer aquesta comprovació contra els utillatges i el material en brut tal com són ara, sense tornar a generar. Un utillatge que afegiu o apugeu després de Generate es detecta al postprocessador, i un utillatge que aparteu del primer moviment deixa de retenir-lo. Quan aquesta nova lectura no es pot completar, o no pot avaluar la taula de la màquina, es mantenen els veredictes de l'última generació (Generate), i la línia del postprocessador ho indica. La pàgina de l'operació mostra el veredicte de l'última generació fins que l'operació es torna a generar.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Significat.** La mateixa comprovació que a l'apartat anterior, en una operació inclinada (3+2). Les altures es mesuren al llarg de l'eina inclinada. `<h>` és l'altura de seguretat tal com la defineix l'operació, i `<t>` és el cantó més alt del material en brut o d'un utillatge, mesurat de la mateixa manera. El cantó més alt és al costat que la inclinació aixeca, de manera que pot ser més alt que la part superior del material en brut quan aquest està dret.

**Solució.** Pugeu l'altura de seguretat a la pestanya Heights de l'operació com a mínim `<d>` mm, i torneu a generar.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Significat.** L'eina, el portaeines o un moviment ràpid topa amb una mordassa, una brida o un altre utillatge de l'estacada. La comprovació fa servir l'eina tal com està muntada: el voladís, el coll dibuixat i el cos del portaeines. La simulació NC d'un programa postprocessat avalua la mateixa forma muntada contra els utillatges.

**Solució.** Moveu l'utillatge o canvieu-ne la mida a la pàgina Fixtures de l'estacada, o canvieu l'operació perquè se'n mantingui apartada (una eina més llarga, una aproximació diferent), i torneu a generar.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Significat.** L'estacada té subjecció de la peça, i la comprovació d'utillatges s'ha fet sense la carcassa del capçal, perquè el fitxer de màquina no n'indica cap mida (o no hi ha cap màquina muntada: aleshores la línia diu "no machine is mounted" (no hi ha cap màquina muntada)). S'han comprovat l'eina, el mànec i el portaeines. CamCraft mai no suposa una mida de carcassa. L'informe de verificació i la simulació NC donen tots dos aquesta línia. És una línia "not judged" (no avaluat), no una comprovació superada.

**Solució.** Indiqueu el diàmetre i la llargada del cos del capçal al cap de la màquina (`body_diameter` i `body_length` al fitxer `.mch`), o munteu una màquina que els indiqui, i torneu a verificar. Fins llavors, comproveu a la màquina la distància de seguretat entre la carcassa del capçal i la subjecció de la peça.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Significat.** L'estacada té subjecció de la peça, i el fitxer de màquina només indica la punta del capçal (`body_nose_only: true`). La comprovació d'utillatges ha avaluat l'eina, el mànec, el portaeines i la punta, però no el cap del capçal, més ample, per sobre de la punta. Els fitxers de Tormach PCNC 770 i PCNC 1100 donen aquesta línia: Tormach publica la mida de la punta, però no la forma completa del cap. És una línia "not judged" (no avaluat), no una comprovació superada.

**Solució.** Comproveu a la màquina la distància de seguretat entre el cap del capçal i els elements d'amarratge alts. Si coneixeu la forma del vostre cap, indiqueu un cos que el contingui a la vostra pròpia còpia del fitxer de màquina i traieu `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Significat.** El verificador Envelope ha comprovat els moviments de tall en línia recta i amb l'eina dreta (sense inclinar) de fresa cilíndrica plana o fresa tòrica contra el sòlid del model per detectar talls no desitjats dins de la peça (els moviments en arc o amb l'eina inclinada es rebutgen per precaució com a talls no desitjats), però no ha mesurat el material en brut restant per a aquestes freses. El mesura per a una operació 3D Finish Waterline amb la profunditat de passada indicada; allà encara veureu aquest avís quan el model té més cares que les que la comprovació mostreja, o una cara que mira cap avall dins dels nivells. La funció `verify` d'MCP ho notifica com a tipus `rest_unjudged`.

**Solució.** Com que el material en brut restant no mesurat mai no es considera zero, aquest avís reté el postprocessador. Feu servir una fresa de mitja bola per a les operacions d'acabat Envelope, o comproveu el mode de l'operació i el tipus d'eina abans de passar pel postprocessador.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Significat.** Una operació 3D Finish Waterline amb una fresa cilíndrica plana o una fresa tòrica deixa material en brut que la fresa no pot assolir: col·locada de manera que toqui el model allà, tallaria una cara veïna. La causa habitual és un cantó interior amb un radi més petit que el de l'eina. El número és la quantitat més gran de material en brut que queda, mesurada a partir dels talls d'aquesta operació. La funció `verify` d'MCP ho notifica com a tipus `rest_unformed`.

**Solució.** L'avís reté el postprocessador, fins i tot quan una operació posterior hagi de mecanitzar el cantó. Feu servir una eina amb un radi no més gran que el del cantó.

## Límits de la màquina

### `machine <name>: <n> limit problem(s): ...`

**Significat.** El programa demana més del que la màquina muntada indica que pot fer. Cada problema s'anomena. N'hi ha dos que veureu sovint:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (o `below`): la velocitat de gir del capçal és fora de l'interval de la màquina.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: un moviment passa més enllà del final d'un eix.

**Causes.** El programa és realment fora de l'interval de la màquina, o el número del fitxer de màquina és erroni.

**Solució.**
1. Per a les rpm, canvieu la velocitat de gir del capçal de l'operació (o la de l'eina).
2. Per a un recorregut, moveu el decalatge d'origen o la peça perquè el moviment quedi dins del recorregut, o trieu una altra màquina.
3. Si el número del fitxer de descripció de la màquina és erroni, corregiu-lo a l'editor de màquines d'acord amb el manual de la màquina.

## Material en brut, estacades i utillatges

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Significat.** L'operació necessita material en brut per fer els càlculs i l'estacada no en té cap.

**Solució.** Aneu a Setup > Stock i definiu el material en brut (vegeu [Estacades](@/guide/set-up/setups.md)); després, torneu a generar. El quadre de diàleg de la mordassa diu el mateix amb altres paraules: una mordassa subjecta el material en brut, no el model importat.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Significat.** La mordassa i el material en brut se superposen, de manera que la mordassa no es pot col·locar.

**Solució.** Aparteu la mordassa del material en brut (o corregiu la mida o la posició del material en brut a la pàgina Stock) i torneu-la a col·locar.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Significat.** Una operació 2D Pocket, 2D Adaptive o 2D Offset amb origen en el material en brut, al voltant del material de la peça que es conserva, no pot col·locar l'eina de tall enlloc de la franja de material en brut un cop aplicats els controls d'àrea i el sobregruix. En una franja rectangular entre el material en brut i la peça, el missatge inclou `(minimum side width <w>)`; les franges corbes, còncaves o amb diverses illes ometen aquesta amplada. Totes les longituds són en les unitats del document.

**Solució.** Feu servir una eina més petita, augmenteu el marge de material en brut a Setup > Stock, reduïu el sobregruix o, en lloc d'això, feu el tall de l'exterior de la peça amb un **2D Contour**.

## Eines

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Significat.** Una eina de torn no té cap orientació de plaqueta, de manera que CamCraft no pot saber quina cantonada es fa servir per prendre la referència per contacte.

**Solució.** Obriu l'eina a l'editor d'eines i establiu-ne l'orientació de torn amb el número de l'1 al 9 que correspongui a la plaqueta.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Significat.** El portaeines que heu dibuixat, importat o triat de la biblioteca no s'ha acceptat. A continuació se n'indica el motiu. Per a un portaeines de la biblioteca pot ser `a Ø<d> mm shank does not fit - the holder takes <sizes>` o `there is no holder '<name>' in the holder library`; per a un cos d'eina, `the tool body reaches into the flutes`.

**Solució.** Trieu un portaeines que admeti el mànec de l'eina, o corregiu el perfil perquè comenci a l'extrem del mànec, i torneu-lo a aplicar. L'eina conserva el cilindre de portaeines fins que s'accepta un perfil.

## El programa no s'escriu

### `cannot write <path>: <reason>`

**Significat.** El programa NC no s'ha pogut desar al lloc que heu triat. No s'ha postprocessat res.

**Causes.** La carpeta no existeix o és només de lectura, el fitxer està obert en un altre programa o el disc és ple.

**Solució.** Tanqueu el fitxer a l'altre lloc, trieu una carpeta on pugueu escriure i torneu a executar el postprocessador.

### `<operation>: no post resolved for its setup`

**Significat.** L'estacada de l'operació no té cap postprocessador.

**Solució.** Obriu la pàgina Post de l'estacada i trieu un postprocessador integrat, o carregueu un script de postprocessador `.cps` amb **Load post (.cps)**.

## Importació d'un model

### `file is empty`

**Significat.** El fitxer que heu triat no té contingut.

**Solució.** Torneu a exportar el model des del programa CAD i importeu el fitxer nou.

### `corrupt STL: <reason>` (també `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Significat.** El fitxer no s'ha pogut llegir en el format que la seva extensió indica. El motiu que hi ha després dels dos punts diu on ha fallat. No s'ha importat res.

**Causes.** Un fitxer truncat per una còpia o una baixada fallida; un fitxer al qual s'ha canviat l'extensió per una altra; una exportació que ha escrit una cosa que no és un model.

**Solució.** Torneu a exportar des del programa CAD i comproveu que el fitxer s'hi obre.

### `STEP model not meshed: <reason>`

**Significat.** S'ha llegit el fitxer STEP, però CamCraft no ha pogut fer d'un cos una malla que es mantingui dins de la tolerància d'importació. El motiu indica el cos i què ha impedit fer la malla. No s'ha importat res: una malla que està fora de la seva tolerància no es fa servir mai per a una trajectòria de l'eina.

**Causes.** Molt sovint és un límit del generador de malles, no un error del fitxer. Per exemple, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` diu que el generador de malles ha deixat de refinar la cara 0 quan els seus triangles encara eren a 0.27 mm de la superfície, i la importació necessita 0.005 mm. Altres motius indiquen un cos que és massa gran per a la tolerància, o una malla que no es tanca.

**Solució.** Per a una cara o una aresta que ha quedat `capped`, torneu a exportar aquesta superfície o corba en una forma més simple (per exemple, com una B-spline de grau 3), o importeu un STL de la peça. Per als altres motius, torneu a exportar el model o importeu un STL.

### Subdivisió de corba STEP rebutjada

**Significat.** Una aresta o una corba d'escombratge és discontínua, produeix punts no finits o supera el límit fixat d'avaluacions. El missatge indica l'aresta i el shell, o la cara d'escombratge. CamCraft atura aquesta importació en lloc de dedicar un temps il·limitat a subdividir-la.

**Solució.** Repareu o torneu a exportar la geometria d'origen. Un nus d'unió d'una B-spline pot ser vàlid; una tolerància grollera no pot fer que un salt real sigui segur.

Un shell que conté la mateixa cara més d'una vegada es rebutja quan es llegeix el shell, abans que es faci la malla de cap cara. El missatge indica la cara, per exemple "face #53 is used twice". Corregiu el model d'origen; no amplieu cap tolerància per esquivar-ho.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Significat.** És un avís, no un rebuig. Un model de superfície (una làmina, no un sòlid tancat) té dues cares amb arestes obertes que discorren costat per costat però no estan unides: una esquerda dins de la làmina. L'avís anomena cada parell de cares una sola vegada (els vuit primers i després "and N more") i indica la separació més gran. La làmina s'importa com abans. En canvi, una làmina molt gran rep "the free edges of the sheet were not checked for gaps between its faces".

**Solució.** Si l'esquerda afecta la trajectòria de l'eina, uniu o cosiu aquestes cares al programa CAD i torneu a importar el fitxer.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Significat.** No s'ha pogut fer una malla tancada d'un sòlid, i CamCraft no ha pogut identificar les cares que queden obertes. Rebutja la importació en lloc de donar un model amb un forat que cap missatge no assenyala.

**Solució.** Repareu o torneu a exportar el sòlid al programa CAD.

### Importació STEP rebutjada per un vèrtex separat de les seves arestes

**Significat.** Després de la reparació, el sòlid encara té una separació entre extrems més gran que el límit d'importació. El límit és de 0.001 mm quan el fitxer no indica cap tolerància; un fitxer que n'indica una rep aquesta tolerància, dins de l'interval de 0.001 a 0.01 mm. El rebuig indica el límit que ha fet servir i dona la separació i les coordenades en mil·límetres del vèrtex amb la separació més gran, per exemple `vertex (40.000000, 40.000000, 60.500000) mm`, perquè el pugueu trobar al programa CAD.

**Solució.** Repareu o torneu a exportar el model en aquest vèrtex.

Alguns fitxers es llegeixen amb menys problemes que abans. Ja no es rebutja un sòlid quan el nucli geomètric acaba una corba generada sobre una cara abans d'arribar a la seva aresta per una diferència d'arrodoniment (una aresta el·líptica de Fusion en un radi de cantonada). Un fitxer amb arestes corbes que queden fora de les seves superfícies i que indica una tolerància es pot tornar a convertir en malla una vegada més amb una tolerància més grollera que la demanada, fins on ho permetin les separacions de les seves arestes. Aquest model té una fidelitat reduïda, i les comprovacions el tracten com a tal; un fitxer del qual no es pot fer la malla ni tan sols així es rebutja, i el missatge indica la tolerància demanada. A més, ara la cancel·lació d'una lectura STEP també atura el procés durant la generació de les corbes d'una cara amb moltes arestes.

### el model '<model>' va quedar `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Significat.** El model s'ha carregat per inspeccionar-lo, però a un shell STEP tancat li falten parets després de fer la malla. La pàgina del model i l'estat de la importació indiquen el forat. Totes les operacions sobre el model es rebutgen al postprocessador perquè no es pot confiar en cap comprovació de talls no desitjats dins de la peça respecte d'aquest model.

**Solució.** Torneu a exportar el model o importeu un STL correcte. Un límit de facetes més alt serveix per a les superfícies massa grolleres, no per a aquestes parets que falten. Les importacions de cossos d'eina i d'utillatges continuen rebutjant aquests shells en lloc de carregar-los incomplets.

### `unsupported file type: <ext>`

**Significat.** CamCraft llegeix fitxers STEP, STL i OBJ; aquesta extensió no és cap d'aquests.

**Solució.** Exporteu el model com a STEP (la millor opció, ja que conserva les superfícies exactes), STL o OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Significat.** Els fitxers IGES (`.iges`, `.igs`) i els fitxers CAD natius (per exemple `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) es rebutgen indicant-ne el nom: CamCraft no té cap lector per a aquests fitxers. L'aplicació d'escriptori té una fila **cadmpeg program** a **Settings > Tools and import** per a un convertidor de fitxers natius a STEP, però encara no es converteix cap format natiu mitjançant aquest convertidor. A la versió per al navegador, aquests mateixos fitxers es rebutgen abans que comenci la importació.

**Solució.** Torneu a exportar el model des del programa CAD com a STEP.

### `model exceeds the import limit`

**Significat.** El model té més facetes de les que pot contenir una importació.

**Solució.** Exporteu una malla més grollera o un fitxer STEP (en importar-lo, es tessel·la fins a un límit de facetes).

### `imported mesh contains non-finite coordinates`

**Significat.** El fitxer conté una coordenada que no és un número, de manera que no es pot confiar en el model.

**Solució.** Repareu o torneu a exportar el model al programa CAD.

### `the STEP file states no length unit`

**Significat.** El fitxer STEP no té cap unitat de longitud als seus contextos d'unitats. CamCraft no llegeix el model en una unitat suposada, perquè una suposició errònia fa la peça 25.4 vegades massa gran o massa petita.

**Solució.** A l'aplicació d'escriptori, trieu la unitat a la pregunta **Length unit** que mostra la importació. Un script o un client MCP torna a importar el fitxer amb `units` definit com a `"mm"` o `"in"`. Per a un portaeines o un utillatge, torneu a exportar el fitxer indicant-ne la unitat. CamCraft no desa la resposta: la següent importació del fitxer, inclosa la importació que es fa després d'un canvi en un fitxer enllaçat, torna a preguntar-ho.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Significat.** Un fitxer STEP declara més d'una unitat de longitud i no coincideixen. CamCraft el rebutja en lloc d'endevinar l'escala de la vostra peça.

**Solució.** Torneu a exportar el fitxer STEP amb una sola unitat de longitud. Un fitxer en polzades que arriba 25.4 vegades massa petit o massa gran s'ha exportat sense cap unitat declarada: comproveu la mida a la pàgina del model i torneu a exportar en mil·límetres.

### Una malla de mecanitzat es rebutja o es torna a intentar

Una malla de mecanitzat és la superfície que llegeixen les comprovacions de talls no desitjats dins de la peça. Si la desviació mesurada respecte del model supera la tolerància demanada, CamCraft la torna a intentar una vegada amb la meitat de la corda, mantenint totes les comprovacions d'acceptació, i registra la corda més fina a l'informe de la malla. La desviació a les cares spline i de revolució es mesura per projecció ortogonal, i el límit superior de la desviació abasta la superfície entre els punts de mostreig, no només els punts de mostreig. Una malla amb un límit superior de la desviació que encara supera la tolerància es rebutja amb un missatge que l'anomena. Torneu a exportar un model amb cares més senzilles, o accepteu una tolerància menys estricta només si la peça ho permet.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Significat.** El model STEP s'ha tessel·lat de manera més grollera que el límit habitual per no sobrepassar el pressupost de facetes, i la pàgina del model ho indica.

**Solució.** Si necessiteu comprovacions més estrictes, augmenteu el **STEP facet budget** a la pàgina del model i torneu a importar. Quan una cara ha arribat al límit d'avaluacions del refinament, o no s'ha pogut mesurar una cara corba, un pressupost més gran no ajuda: torneu a exportar el model, o importeu un STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Significat.** Les comprovacions de seguretat de l'operació necessiten un model més fi que l'importat, de manera que el postprocessador es bloqueja en lloc de deixar-la passar sense avaluar. Una forma relacionada acaba en `imported too coarsely to verify; re-import with a larger STEP facet budget`. Dues altres formes n'indiquen la causa: `imported too coarsely to verify because a face hit the refinement evaluation cap` i `imported too coarsely to verify because a curved face could not be measured`. La causa es conserva amb el model a través de les edicions, l'acció de desfer i el fitxer de projecte.

**Solució.** Feu el que diu el missatge. Per a la forma general, torneu a importar el model amb un **STEP facet budget** més gran i després regenereu. Per al límit d'avaluacions o una cara corba no mesurada, un pressupost més gran no ajuda: torneu a exportar el model des del vostre programa CAD, o importeu un STL, i després regenereu.

## Tornejat

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Significat.** A una operació de tornejat se li ha assignat una eina que no és una plaqueta de tornejat. La mateixa redacció comença per a Profile Rough, Profile Finish, Chamfering, Taper Turning i Multi-Pass Turning.

**Solució.** Trieu una plaqueta de tornejat a la pestanya Geometry de l'operació.

### `the part's axis of revolution is not the lathe spindle: ...`

**Significat.** La peça està inclinada, o fora de la línia central del capçal, de manera que, si es torneja tal com surt del postprocessador, el tall produiria un con o una excèntrica. El missatge indica la inclinació i el desplaçament.

**Solució.** Alineeu l'eix de la peça amb la Z global i moveu el decalatge d'origen sobre el capçal, tal com diu el missatge, i després regenereu.

### `a Plasma Profile operation cannot be posted through a lathe post` (també Probe, el palpador)

**Significat.** Un postprocessador de torn fa girar la peça a la velocitat de l'eina; una operació que no és de tornejat s'escriuria malament. Un missatge que comença per `a <kind> operation would be posted on the work spindle` és el mateix rebuig per a una operació de fresatge.

**Solució.** Postprocesseu-la amb el postprocessador de la seva pròpia màquina, feu-ne el tall com a eines motoritzades amb eix C si la màquina en té, o desactiveu l'operació (sense esborrar-la).

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Significat.** L'eina de l'operació no és una torxa.

**Solució.** Trieu una eina de tipus torxa; el seu diàmetre és l'amplada del solc de tall.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Significat.** Una operació de plasma no té cap trajectòria de l'eina, de manera que les comprovacions de l'ordre de tall i del solc de tall no tenien res per avaluar.

**Solució.** Seleccioneu l'operació, feu clic a **Generate** i torneu a executar el postprocessador.

### `the 3D stock sim does not run for plasma`

**Significat.** No és cap error: l'informe diu que una torxa s'avalua amb les regles del plasma (ordre de tall, encreuament del solc de tall i similars) i no amb la simulació 3D del material en brut.

**Solució.** Cap; si les regles del plasma rebutgen el programa, el postprocessador indica el problema.

## Informar d'un problema o demanar una funció

Obriu **Report an issue** a la barra d'estat, al costat de **Debug info**. Introduïu un títol curt i després trieu **Report a bug** o **Request a feature**. CamCraft obre al navegador una incidència de GitHub emplenada prèviament. El títol, la informació de diagnòstic i l'etiqueta d'error o de millora ja estan emplenats. Afegiu-hi què ha passat i els passos per reproduir-ho, i després envieu la incidència a GitHub. Obrir el navegador no l'envia per vós.

El mateix botó demana una captura de pantalla de tota la finestra de l'aplicació i la copia al porta-retalls. Enganxeu la imatge a la descripció de la incidència de GitHub. La línia d'estat confirma la còpia o informa que no ha arribat cap captura de pantalla. Comproveu primer les incidències obertes per evitar un duplicat. Si CamCraft no pot tornar a llegir la imatge de la finestra, la línia d'estat ho diu i no es queda en l'estat de còpia. L'informe de text complet es conserva.

## Configuració de la connexió d'AI Chat

Obriu **AI Chat** des de **View > Panels**. Trieu un **Provider** i un **Model**. Les versions d'escriptori admeten Anthropic, OpenAI (models de ChatGPT), Gemini i Ollama. Tots els valors predefinits locals del tauler fan servir Ollama. El tauler no té cap camp per al punt de connexió. Per a altres entorns d'execució i agents externs, consulteu la [guia d'IA](../../automate/ai/). Les claus del núvol s'obtenen primer de `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` o `GEMINI_API_KEY`, i després del clauer del sistema operatiu. Feu servir **Set API key...** al tauler per desar una clau al clauer del sistema operatiu; les claus no es desen al projecte ni a les preferències.

**Offline only** (a **Settings > AI**) es recorda entre execucions i només permet punts de connexió de bucle local (loopback) en aquest ordinador. Desactiveu-ho per fer servir un proveïdor al núvol. Un punt de connexió HTTP sense xifratge que no sigui local es rebutja. Això és només una breu indicació sobre la connexió; consulteu la [guia d'IA](../../automate/ai/) per veure tots els passos de configuració.

## Encara no inclòs

Els rebuigs d'electroerosió per fil i per penetració encara no són en aquesta pàgina. Si us trobeu amb un missatge que no és aquí, [informeu-ne](https://github.com/NeoTech/Camcraft/issues) amb el text i, si podeu, amb el fitxer de projecte.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
