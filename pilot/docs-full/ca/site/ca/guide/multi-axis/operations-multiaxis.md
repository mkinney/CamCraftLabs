+++
title = "Operacions multieix"
description = "Una secció per a cada classe multieix: per a què serveix, els paràmetres principals i els valors per defecte, què selecciona, les comprovacions d'abast i de col·lisió i els rebuigs que és més probable que trobeu."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència de les classes del grup **Multi-axis** de la cinta d'[operacions](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough i Multi-Axis Deburr. Per a les pestanyes i per a allò que selecciona un clic, vegeu aquella pàgina; per al significat general d'un rebuig, vegeu [Com llegir un rebuig](@/guide/reference/refusals.md).

Les longituds són en mm (polzades en un document en polzades), els avanços en mm/min (in/min) i els angles en graus. Els valors per defecte següents són els que té d'entrada una operació acabada de crear: avanç 1200, avanç de penetració 300, fresatge en concordança activat, altura de seguretat 25 per sobre de la part superior de la peça en brut, cota superior a la part superior del model, cota inferior a la part inferior del model, profunditat de passada 5, amplada de tall 3 i tolerància 0.05. Una operació a la qual es canvia el tipus conserva els valors que ja tenia; un canvi de tipus des d'una operació indexada (3+2) n'elimina la inclinació.

El blau mostra el recorregut de l'operació; el taronja discontinu mostra l'aproximació i la reculada; el gris mostra la peça. Aquests esquemes no són trajectòries NC generades i no tenen escala.

## Què comparteixen totes les classes multieix

**L'eina.** Les classes d'acabat i de desbast següents fan servir una eina de punta esfèrica. Rotary Parallel, Rotary Flow i Rotary Guided també accepten una fresa cilíndrica de punta plana o una fresa tòrica, però un programa amb una d'aquestes encara no es pot generar amb el postprocessador (vegeu [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) i [Rotary Guided](#rotary-guided)). Multi-Axis Deburr fa servir en canvi una fresa per fer xamfrans. Una eina incorrecta es rebutja amb un missatge que la nomena.

**La postura: angle d'avanç, inclinació lateral i inclinació màxima.** Cada classe té els mateixos tres angles a la pestanya de passades. Els valors per defecte són 0 / 0 / 90, excepte a Multi-Axis Deburr, on la inclinació màxima comença en 30 graus:

| Paràmetre | Què fa |
|---|---|
| Angle d'avanç de l'eina | amb signe, en la direcció de l'avanç: un angle d'avanç positiu inclina l'eina cap endavant en el sentit de l'avanç, respecte de la normal a la superfície (respecte de la direcció radial en les classes rotatives). Un angle d'avanç negatiu la inclina cap enrere, de manera que queda endarrerida respecte del tall: és el que els mecanitzadors anomenen angle de retard (lag) |
| Angle d'inclinació lateral | transversalment a l'avanç: un valor positiu inclina l'extrem del fusell cap a la dreta de la direcció d'avanç, vist des del fusell; un valor negatiu l'inclina cap a l'esquerra |
| Inclinació màxima | el con dins del qual el fusell es pot obrir respecte de la normal; on la superfície en demana més, la inclinació es replega sobre la vora del con |

El fitxer de projecte i MCP conserven el nom desat `lag_deg` per a la inclinació lateral, de manera que els projectes i els scripts antics mantenen els seus valors. Multi-Axis Deburr és diferent: el seu angle d'avanç i **Tool lag angle** inclinen tots dos l'eina en la direcció del recorregut, i l'eina avança inclinada segons l'angle d'avanç menys l'angle de retard ([Multi-Axis Deburr](#multi-axis-deburr)).

El centre de la bola no es mou quan l'eina s'inclina: la postura decideix cap on apunta el fusell, no on cau el tall. Les classes amb eina de bola verifiquen els seus talls contra el model com una bola escombrada, dins de la tolerància de la classe. Multi-Axis Deburr, en canvi, comprova el seu con, el mànec i el portaeines.

**Notes del pla base.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf i Multi-Axis Rough primer planifiquen els punts de tall i després hi orienten l'eina. La trajectòria orientada conserva les notes d'aquell pla, al principi i en ordre, de manera que una nota com ara una mostra rebutjada o un flanc abrupte sense tall apareix a la línia d'estat i a l'operació, i no es perd quan s'orienta l'eina.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour i Multi-Axis Rough; desactivat per defecte). On el mànec de l'eina orientada tocaria la peça, el capçal s'inclina fins a l'angle lliure més proper dins del con d'inclinació màxima; les posicions no es mouen mai. On cap angle del con queda lliure, la generació s'atura: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (el mànec de l'eina toca la peça en un moviment de la trajectòria orientada i cap orientació dins del con d'inclinació màxima ho evita: amplieu el con, escurceu l'eina o desactiveu l'evitació del mànec). Amb l'opció desactivada, la verificació a la barrera del postprocessador encara detecta un mànec que toca.

**Els canvis d'orientació es fan en buit, lluny del material.** Es rebutja un canvi d'orientació de més de 30 degrees entre moviments per sota del pla de seguretat ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut": un gir d'orientació que supera aquest límit es fa en buit, mai durant un tall); en lloc d'això, els moviments d'unió fan la retracció, el gir i la penetració.

**La màquina ha de poder assolir l'orientació.** Un moviment inclinat necessita una màquina amb eixos rotatius basculants. La comprovació de la màquina rebutja cada moviment que la màquina muntada no pot mantenir, i l'indica pel seu nom: "move ... tilts the tool; <machine> states no tilting rotary" (el moviment inclina l'eina i la màquina no declara cap eix rotatiu basculant), "move ... commands B ... deg; <machine> states no B axis" (el moviment ordena un gir en B i la màquina no declara cap eix B), "move ... commands A ... deg, the travel is ..." (el moviment ordena un gir en A fora de la cursa). Una màquina que té com a únic eix rotatiu un que gira al voltant de X (una taula de 4t eix) s'avalua a partir d'aquest sol eix: "<machine>'s only rotary, A about X, cannot reach that pose" (l'únic eix rotatiu de la màquina, A al voltant de X, no pot assolir aquella orientació). La màquina integrada **Tilt-head 5-axis** pot mantenir les orientacions; el VMC simple no, per tant passeu les feines multieix pel postprocessador amb una màquina que declari els seus eixos rotatius.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Casos d'exemple**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vista de passades a Z constant amb un eix d'eina inclinat.](../../../operation-paths.svg#Contour5D)

**Per a:** l'acabat de parets abruptes amb anells a Z constant, amb l'eina inclinada separant-se de la paret. Trieu-lo en lloc del contornejat a Z constant de 3D Finish quan el portaeines o el mànec fregarien una paret profunda amb l'eina vertical.

**Seleccions:** cap; envolta amb anells tot el model.

Només recorre l'exterior del model. On la seva banda Z troba una paret interior oberta per dalt (una finestra passant, un forat o una caixera), deixaria aquella paret sense tallar, per això rebutja el nivell i indica la Z i les X Y de l'obertura: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ..." (només recorre l'exterior del model: a aquella Z la banda troba una paret interior). Desplaceu la banda (Z superior i Z inferior) fora de l'obertura, o mecanitzeu la paret interior amb un 2D Contour o un 2D Pocket. No es rebutja una obertura on l'eina no pot entrar per dalt (una caixera oberta només per baix).

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior / Z inferior | La superior és el pla del primer anell; la inferior, el de l'últim nivell |
| Alçades | Salt per sota de la Z de seguretat (Z de retracció) | desactivat |
| Passades | Inclinació en l'avanç / inclinació lateral / inclinació màxima | 0 / 0 / 90 |
| Passades | Evita les col·lisions del mànec | desactivat |
| Passades | Alçada de cresta | 0.05: els nivells baixen 2 x sqrt(radi de l'eina x alçada de cresta) |
| Avanços | Avanç / Avanç de penetració / Fresatge en concordança | 1200 / 300 / activat |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vista de passades paral·leles sobre una superfície amb un eix d'eina inclinat.](../../../operation-paths.svg#Parallel5D)

**Per a:** l'acabat amb passades paral·leles d'anada i tornada de zones obertes, de pendent suau a moderat, amb una eina inclinada. Trieu-lo en lloc del paral·lel de 3D Finish quan un angle d'inclinació en l'avanç evita que la bola talli amb el seu centre mort en zones més aviat planes.

**Seleccions:** cap; cobreix tot el model.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Passades | Ample de tall | Auto: a partir de l'alçada de cresta i de l'eina segons la llei de crestes, multiplicat pel cosinus del pendent |
| Passades | Inclinació en l'avanç / inclinació lateral / inclinació màxima | 0 / 0 / 90 |
| Passades | Evita les col·lisions del mànec | desactivat |
| Passades | Alçada de cresta | 0.05 |
| Avanços | Avanç / Avanç de penetració / Fresatge en concordança | 1200 / 300 / activat |

Un ample de tall indicat és la separació en zona plana; en un pendent segueix el cosinus del relleu.

5-Axis Parallel admet un punt d'inici i un punt de sortida. El tall comença a la cantonada del patró de passades més propera al punt d'inici. L'última passada acaba a la cantonada més propera al punt de sortida. Es rebutja, indicant-ne el nom, una selecció que no tingui cap cantonada a prop.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Casos d'exemple**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vista de passades corbes sobre una superfície que segueixen la direcció de la superfície.](../../../operation-paths.svg#Flow5D)

**Per a:** les línies de 5-Axis Parallel, però seguint la direcció de curvatura mínima de la mateixa superfície en lloc d'un patró recte de passades paral·leles. Trieu-lo en zones fusionades i amb corbes amples on les línies rectes creuen el flux; les zones planes es tallen amb passades rectes. Els paràmetres i els valors per defecte són els de 5-Axis Parallel; la direcció es llegeix del model, no s'introdueix.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vista d'una eina inclinada que segueix una cadena espacial seleccionada.](../../../operation-paths.svg#MultiAxisContour)

**Per a:** recórrer amb la bola les arestes seleccionades del model, siguin on siguin, amb una eina inclinada: un xamfrà o un seguiment al llarg d'una aresta 3D. Trieu-lo en lloc de 2D Trace quan l'aresta no és en un sol pla.

**Seleccions:** una o més cadenes d'arestes a la pestanya Geometry. Una operació nova no fa cap tall fins que se seleccionen cadenes: "multi-axis contour needs at least one picked edge chain of two distinct points" (cal almenys una cadena d'arestes seleccionada amb dos punts diferents).

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior / Z inferior | la finestra de mecanitzat; una cadena que en queda fora es rebutja, no es retalla mai |
| Passades | Inclinació en l'avanç / inclinació lateral / inclinació màxima | 0 / 0 / 90 |
| Passades | Evita les col·lisions del mànec | desactivat |
| Passades | Tolerància | 0.05 (només el marge de la verificació; no genera res) |
| Avanços | Avanç / Avanç de penetració / Fresatge en concordança | 1200 / 300 / activat |

**Rebuigs habituals:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (cal una eina de punta esfèrica); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (la cadena seleccionada és fora de la finestra: amplieu la Z superior o inferior de la peça o torneu a seleccionar); "multi-axis contour found no model to ride" (no s'ha trobat cap model per recórrer).

## Swarf

<!-- catalog:examples:start -->
**Casos d'exemple**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vista de passades al llarg d'un flanc reglat amb una eina inclinada.](../../../operation-paths.svg#Swarf)

**Per a:** l'acabat de flancs reglats (superfícies rectes en una direcció, com ara una paret amb angle de desemmotllament) amb passades al llarg de la generatriu. Trieu-lo en parets reglades; les zones de doble curvatura són feina de 5-Axis Parallel.

**Seleccions:** cap; la generatriu es llegeix del model.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior / Z inferior | La superior és el pla de la primera línia; la inferior, el de l'última |
| Passades | Ample de tall | Auto: segons la llei de crestes, transversalment a la generatriu |
| Passades | Inclinació en l'avanç / inclinació lateral / inclinació màxima | 0 / 0 / 90 |
| Passades | Alçada de cresta | 0.05 |
| Avanços | Avanç / Avanç de penetració / Fresatge en concordança | 1200 / 300 / activat |

![Exemple insegur de swarf de cinc eixos de CamCraft amb trajectòries de col·lisió vermelles al llarg d'un àlep cilíndric](../../../images/guide/op-multiaxis-swarf.png)

**Exemple insegur: no el passeu pel postprocessador ni el mecanitzeu.** A `examples/guide-multiaxis.camproj`, `Swarf1` té **1197 avisos de xoc del mànec** (el mànec o el portaeines interseca material), **19 avisos de xoc en l'escombrat** (el conjunt d'eina interseca material durant un canvi d'orientació), **9 avisos d'avanç ràpid dins del material en brut** (els moviments ràpids entren en material que encara queda) i **6 avisos d'avanç ràpid contra la peça** (l'eina topa amb la peça en un moviment ràpid). Les trajectòries vermelles mostren aquest estat insegur; això no és una recepta de swarf verificada. El postprocessador rebutja el projecte i indica aquestes col·lisions pel seu nom. Aquest rebuig és correcte. Abans de fer servir aquesta estacada, elimineu en desbast el material en brut que interfereix i trieu un conjunt d'eina amb prou abast per salvar la peça. Corregiu la inclinació en l'avanç o la inclinació lateral, o dividiu i reorienteu les passades on el conjunt no pot salvar el flanc. Ajusteu les alçades de seguretat i de retracció perquè els moviments ràpids i els canvis d'orientació es facin lluny del material en brut restant, de la peça i dels utillatges. Torneu a generar la trajectòria de l'eina i verifiqueu que l'operació corregida no tingui cap avís de xoc del mànec, d'avanç ràpid dins del material en brut, de xoc en l'escombrat ni de tall no desitjat dins de la peça abans de passar-la pel postprocessador o mecanitzar. Un programa amb orientacions que la simulació de la peça en brut marca com a "not judged" (no avaluat) no ha superat cap control de seguretat; vegeu [Comprovacions](@/guide/multi-axis/checks.md).

**Rebuigs habituals:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (no hi ha cap generatriu per seguir: aquesta superfície es corba més o menys igual en totes direccions; les zones de doble curvatura són feina del paral·lel de cinc eixos o de Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (la generatriu va al llarg de Z, amb parets verticals: els flancs corresponen als anells a Z constant, que són feina del contornejat de cinc eixos); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (la generatriu gira al llarg de la regió i cap direcció única de passada recta no la segueix: dividiu les cares reglades o feu l'acabat amb el paral·lel de cinc eixos); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (la malla és massa grollera per veure la generatriu enlloc: refineu-la o feu l'acabat amb el paral·lel de cinc eixos).

Cada pujada de sortida amb l'eina ajaguda es demostra amb una distància exacta de l'escombrat de l'eina. Un avanç ràpid de retracció que no pot pujar recte primer se separa seguint la normal de contacte.

## Advanced Swarf

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vista de passades successives, gruixudes i fines, al llarg d'un flanc reglat.](../../../operation-paths.svg#AdvancedSwarf)

**Per a:** executar Swarf de més groller a més fi. Cada passada de desbast multiplica per quatre l'alçada de cresta admesa i duplica la separació; l'última passada talla fins a l'alçada de cresta indicada. Trieu-lo en lloc de Swarf quan una sola passada arrencaria massa material de cop.

Els mateixos paràmetres que Swarf, més **Pass count** a la pestanya Passes: 2 en una operació nova, d'1 a 4 (el tauler limita el valor a aquest interval). Els mateixos rebuigs que Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Casos d'exemple**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vista de passades en anell al voltant de l'eix de rotació ajustat.](../../../operation-paths.svg#RotaryContour)

**Per a:** l'acabat d'una peça tornejada amb anells al voltant del seu eix, amb l'eina orientada a partir de la direcció radial. L'eix segueix el **Rotation axis** de l'operació; si no, la màquina muntada; si no, un ajust al model. Trieu-lo per a una peça dreta sobre el seu eix; una barra ajaguda és feina de Rotary Parallel. Les icones de la barra d'eines de Rotary Contour i Rotary Parallel mostren aquesta diferència: un eix de peça Z vertical i un eix de peça X horitzontal.

**Seleccions:** cap.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior / Z inferior | es projecten en estacions al llarg de l'eix ajustat: la superior on comença el recorregut, la inferior on acaba |
| Alçades | Radi de seguretat | desactivat; mentre està activat, el radi fixa els moviments ràpids i els moviments d'unió, i Clearance Z conserva una nota. Mantingueu Clearance Z per sobre de la peça: un valor per sota pot canviar el programa. Top Z i Bottom Z es mantenen: són estacions al llarg de l'eix |
| Passades | Inclinació en l'avanç / inclinació lateral / inclinació màxima | 0 / 0 / 90, respecte de la direcció radial |
| Passades | Alçada de cresta | 0.05: les estacions es col·loquen segons la llei de l'escaló entre passades |
| Lead in / Lead out | Lead in/out / Lead arc radius | None: una penetració radial d'entrada i una elevació radial de sortida (Tangential proposa un radi de 2 mm) |
| Avanços | Avanç / Avanç de penetració / Fresatge en concordança | 1200 / 300 / activat |

**Lead in / Lead out.** Amb **Lead in/out** ajustat a **Tangential**, cada passada (cada anell a Rotary Contour) en què s'entra amb una penetració radial arriba a la peça seguint un semicercle del **Lead arc radius**, tangent a la passada en el seu inici. Cada passada que s'abandona amb una elevació radial surt seguint el semicercle simètric. El cercle es troba en el pla de la passada i la direcció radial, de manera que la penetració s'atura a dos radis de la peça. L'eina manté una mateixa orientació durant tota l'entrada o sortida, de manera que l'eix rotatiu no gira. Cada entrada o sortida es comprova contra la peça amb la mateixa comprovació de folgança de la bola que les passades, i s'ha de mantenir per sota del radi de reculada. Amb un **Stock to leave** a Rotary Parallel, la comprovació considera la bola, el mànec i el portaeines engruixits amb aquest valor, de manera que l'entrada o sortida també respecta l'excedent. Amb elements **Do not touch** a Rotary Parallel, cada entrada o sortida també ha de mantenir la distància de seguretat respecte d'ells. Amb una eina que no talla al centre, no s'escriu cap entrada o sortida que penetraria en la peça en brut. Una entrada o sortida que no supera una comprovació s'omet: aquella passada conserva la penetració o l'elevació, i una nota indica la passada i el motiu. Les notes també compten les entrades i sortides escrites. Un moviment d'unió que no és radial no porta entrada ni sortida, per exemple els moviments d'unió axials d'una peça dreta sense altures radials. Un radi que no sigui un nombre superior a 0 es rebutja amb un missatge que l'anomena. A Rotary Parallel, una entrada o sortida Tangential també es rebutja, amb un missatge que l'anomena, amb una fresa cilíndrica plana o una eina tòrica ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), i juntament amb una **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): desactiveu l'entrada i la sortida per als nivells de desbast o deixeu la profunditat de passada buida. **None** és el programa sense entrades ni sortides, sense canvis.

**Resolved rotation axis.** A la pestanya **Passes**, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided mostren **Resolved rotation axis** amb el seu origen (**Stated by operation**, **Stated by machine** o **Fitted from model**), l'**Axis point (setup frame)** i l'**Axis direction**. Les files llegeixen l'esborrany actual i fan servir el mateix mètode de determinació de l'eix que la generació. Mostren **Unavailable** quan aquest mètode no pot donar una línia.

**Rebuigs habituals:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (les normals del model no comparteixen cap eix de rotació: una peça de treball tornejada és feina d'eix rotatiu; feu l'acabat d'una forma lliure amb els tipus de cinc eixos); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (tots els eixos s'ajusten igual a aquest model: es corba igual tot al voltant; les zones bombades són feina de Contour o Parallel de cinc eixos); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (l'eix de la peça és paral·lel a la taula: l'acabat d'una barra ajaguda es fa amb passades al llarg d'ella: Rotary Parallel).

**Una peça que no és un sòlid de revolució.** Sobre una línia rotativa indicada (l'eix propi de l'operació o el de la màquina), Rotary Contour fa l'acabat amb anells d'una peça ovalada, lobulada o amb plans. A cada estació axial, la bola fa una volta a la peça, abaixada sobre ella en direcció radial, i la comprovació del recorregut de la bola verifica cada moviment. Un anell s'interromp on la bola radial no pot fer l'acabat: una cara a l'equador de la bola, una zona més prima que la bola, o el mànec o el portaeines indicats a menys de 0.5 mm de la peça. Una nota indica cada tipus d'interrupció amb les seves estacions axials i el material en brut que hi queda. La verificació no informa d'una passada que falta, per tant feu l'acabat d'aquest material en brut amb una altra operació. En una peça així, l'angle d'avanç, la inclinació lateral, una banda radial, les cares seleccionades i els elements Do not touch es rebutgen amb un missatge que els anomena. Cada anell tancat fa girar A una volta sencera en el mateix sentit, de manera que A va acumulant voltes, anell rere anell, i l'operació següent les desfà. Això costa temps de cicle: amb una velocitat d'A de 360 graus per minut, cada anell triga com a mínim un minut. La nota del programa indica les voltes.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Cilindres d'altura dels tipus rotatius

Una altura que és un radi al voltant de l'eix de rotació es mostra a la vista 3D com un cilindre translúcid al voltant d'aquest eix. Té el color de la seva altura (Clearance, Retract, Top, Bottom), un cercle a cada extrem, línies al llarg de la seva longitud, un farciment clar i una etiqueta amb el nom. Comença una mica abans de la peça en brut i acaba una mica després. Sense peça en brut, abasta el model.

- A Rotary Contour, Rotary Parallel i Rotary Offset, el cilindre se situa on va **la punta de l'eina**. Una altura sense radi és una Z, i es mostra com un pla. Mentre **Clearance radius** està activat, els moviments ràpids fan servir aquest radi i no la Clearance Z que hi ha a sobre a la pàgina.
- A Rotary Parallel amb **Stock to leave**, els moviments ràpids i els moviments d'unió se situen més enfora que el cilindre, a una distància igual a l'excedent. Per exemple, amb un excedent de 0.5 mm, un cilindre Clearance a 16.2 mm té els seus moviments ràpids a 16.7 mm.
- A Rotary Flow i Rotary Guided, el cilindre se situa on va **el centre de la bola**. L'etiqueta amb el nom i la llegenda d'altures diuen "(ball center)" (centre de la bola).
- A Rotary Contour i Rotary Parallel, els moviments d'unió salten al més petit dels dos radis. Si hi ajusteu Retract per sobre de Clearance, el seu cilindre es mostra al radi Clearance.
- El cilindre segueix un valor mentre l'editeu. La llegenda d'altures dona el valor amb una "R".
- Un clic travessa el cilindre i arriba a la peça. El cilindre no canvia cap trajectòria de l'eina.
- Si la vista no mostra cap cilindre, no es pot llegir l'eix o el radi. Per exemple, "Stock OD" necessita una peça en brut.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Casos d'exemple**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vista de passades al llarg d'una barra en posicions rotatives successives.](../../../operation-paths.svg#RotaryParallel)

**Per a:** l'acabat d'una barra tornejada amb passades al llarg del seu eix ajustat, repartides al voltant de la volta. Trieu-lo per a una barra ajaguda sobre la taula.

Els mateixos ajustos que Rotary Contour (inclosa la nota sobre **Clearance radius** a la pestanya Heights), més **Stepover** (Auto: segons la llei de l'escaló entre passades, al voltant de la volta; un valor indicat és la separació al voltant de la volta). Les seves altures es llegeixen com a radis al voltant de l'eix de la barra. La vista 3D mostra un radi ajustat com un cilindre translúcid (vegeu [Cilindres d'altura](#height-cylinders-of-the-rotary-kinds)).

**L'eina.** Una eina de mitja bola, una fresa cilíndrica plana o una eina tòrica. Les dues últimes segueixen les passades de la bola, amb cada punt desplaçat cap enfora fins que la fresa real recolza sobre la peça.

> Un programa amb una fresa cilíndrica plana o una eina tòrica **encara no es pot postprocessar**. La comprovació detecta un tall no desitjat de la fresa real dins de la peça, però no mesura el material en brut que la fresa deixa, de manera que es rebutja el pas pel postprocessador. Feu servir una eina de mitja bola per a una peça que vulgueu tallar.

Amb aquestes dues eines, l'operació rebutja, amb un missatge que ho anomena:

- una peça que no és rodona;
- un sobregruix (stock to leave);
- elements **Do not touch**;
- un angle d'avanç o de retard;
- cares seleccionades;
- una altura superior o inferior radial;
- peça en brut que continua més enllà d'un extrem del model;
- una eina que no talla al centre, en els casos en què necessitaria una entrada en rampa.

**Stock to leave** a la pestanya Passes (mm, 0 per defecte) deixa un excedent radial a la peça, com a Rotary Flow (vegeu-hi [Stock to leave](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Profunditat de passada a Rotary Parallel

**Stepdown (radial)** a la pestanya Passes (mm, buit per defecte) fa el desbast de la barra per nivells amb les mateixes passades que en fan l'acabat, com a Rotary Flow (vegeu [Profunditat de passada a Rotary Flow](#stepdown-on-rotary-flow) per als nivells, el recorregut en buit omès, els cilindres dels moviments d'unió i **Max passes**). Les diferències són:

- Les passades es planifiquen una sola vegada, amb el **Stock to leave** de l'operació. Cada nivell manté aquestes passades fora del seu propi cilindre al voltant de l'eix de rotació, de manera que cada nivell és el patró d'acabat de passades paral·leles, elevat on la peça queda dins del cilindre.
- Per ometre el recorregut en buit, la peça en brut es llegeix com el cilindre que envolta la peça en brut de l'estacada, no posició per posició. Per això, sobre una barra esglaonada es recorre més buit amb avanç de treball que a Rotary Flow, mai menys. Amb un angle d'avanç o de retard, els moviments que el nivell superior ja ha tallat es tornen a recórrer amb avanç de treball.
- Cada nivell entra en direcció radial a cada tram que talla. Per tant, una profunditat de passada necessita una eina de mitja bola que talli al centre: una eina que ha d'entrar en rampa es rebutja amb un missatge que l'anomena.
- L'escala d'altures llegeix la part superior a partir de la peça en brut de l'estacada i la part inferior a partir de la peça. Un **Top** o un **Bottom** radial indicat a la pestanya Heights es rebutja amb un missatge que l'anomena; la banda Z (Top i Bottom of Part Z) continua delimitant les passades al llarg de la barra. Les cares seleccionades mantenen el tall de cada nivell sobre la selecció.
- Els elements **Do not touch** només els evita la passada única. Una profunditat de passada amb qualsevol element es rebutja amb un missatge que ho anomena: esborreu els elements o deixeu buida la profunditat de passada. Una peça que no és cap forma de revolució (les passades envoltants) tampoc no admet profunditat de passada.
- Cada nivell es comprova contra la peça amb la bola prevista. Al costat d'una paret orientada de través respecte del radi (el costat d'un xaveter), un nivell que hauria de retrocedir endinsant-se a la paret es rebutja amb un missatge que l'anomena, i no es talla mai.
- Si es deixa buit, dona el mateix programa que abans, i el fitxer de projecte no escriu les claus. Mitjançant MCP, definiu `stepdown` i `max_passes` als `params` de `add_operation` o `edit_operation`. Una profunditat de passada que no sigui superior a 0, un Max passes inferior a 1 o un Max passes sense profunditat de passada es rebutja quan l'apliqueu o quan obriu el fitxer.

**Rebuigs habituals:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (la peça està dreta sobre el seu eix: les passades al llarg d'una barra dreta són els seus anells); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (l'altura es llegeix com un radi al voltant de l'eix de la barra i no supera el radi de la peça: augmenteu-la); "Rotary Parallel: a stepdown needs the setup's stock ..." (la profunditat de passada necessita la peça en brut de l'estacada); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (la profunditat de passada pren el seu límit superior a partir del radi de la peça en brut i el seu límit inferior a partir de la peça); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (entra a cada tram seguint el radi i necessita una fresa de bola que talli al centre); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (calen més nivells que el màxim de passades: augmenteu-lo o augmenteu la profunditat de passada); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (la profunditat de passada no té en compte aquests elements: esborreu-los en aquesta operació o deixeu-la buida); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (talla nivells radials d'una peça que gira al voltant del seu eix, i aquesta peça no és de revolució); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (limita els nivells de la profunditat de passada: definiu-la o esborreu el límit); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (l'entrada de passada encara no està comprovada per a una eina plana o tòrica: desactiveu-la) (el mateix amb "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (l'arc d'una entrada tangencial es comprova contra la peça, no contra el material en brut que deixen els nivells: desactiveu l'entrada tangencial o deixeu buida la profunditat de passada).

**Do not touch** a **Geometry > Boundary** protegeix cares del model o cadenes d'arestes, com a 3D Finish (vegeu [Rotary Guided](#rotary-guided) per saber com s'hi aturen les passades).

## Rotary Offset

<!-- catalog:examples:start -->
**Casos d'exemple**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vista de passades de desbast que envolten una peça tornejada.](../../../operation-paths.svg#RotaryOffset)

**Per a:** el desbast envoltant d'una barra tornejada: cada nivell pela de la superfície exterior una penetració radial, amb les passades repartides al voltant de la barra. Trieu-la per fer el desbast abans de Rotary Contour o Rotary Parallel.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior / Z inferior | posicions al llarg de l'eix ajustat; l'escala de nivells fa el desbast només entre elles |
| Alçades | Radi de seguretat | desactivat; mentre està activat, la fila Clearance Z està amagada: Rotary Offset no llegeix Clearance Z, i el seu valor torna quan el radi es desactiva. Top Z es manté: és una posició al llarg de l'eix |
| Alçades | Profunditat de passada (radial) | 5 |
| Passades | Ample de tall | 3, en longitud d'arc desenvolupada al voltant de la barra |
| Passades | Sobregruix | 0 |
| Passades | Estratègia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passades | Inclinació en l'avanç / inclinació lateral / inclinació màxima | 0 / 0 / 90 |
| Passades | Tolerància | 0.05 (el marge de la verificació) |
| Lead in / Lead out | Entrada | Penetració, cap avall seguint el radi (també Rampa, Hèlix, Arc) |
| Lead in / Lead out | Final de nivell | Retirada recta (també Arc) |

**Entrada i final de nivell.** Amb **Entry** definit com a **Plunge**, cada nivell comença amb una baixada seguint el radi dins de la peça en brut. **Ramp** i **Helix** baixen a cada nivell al llarg del tall o al voltant d'un forat. L'angle de rampa i l'angle d'hèlix són angles reals a la punta de l'eina, al radi de cada nivell, no sobre el full desenvolupat, de manera que cap part d'una entrada no és més inclinada que l'angle que definiu (el centre de la bola, més enfora, té menys pendent). Una hèlix definida pel seu pas manté aquesta baixada per volta. Una Ramp sense angle propi fa ziga-zaga amb l'angle de rampa de nivell a nivell. Amb **Entry** definit com a **Plunge**, no es transforma res: un moviment d'unió de nivell Keep down que baixa en rampa al llarg d'un anell conserva el seu angle de rampa de nivell a nivell tal com es mesura sobre el full desenvolupat. Amb **Level end** definit com a **Arc**, cada nivell acaba amb un quart d'arc que puja al llarg del seu darrer tall, en lloc d'una retirada recta. El seu radi és el radi d'arc, o el diàmetre de l'eina quan no hi ha cap radi d'arc definit.

Cada entrada i cada sortida ha de cabre a la zona que el nivell ha buidat, per sota del radi de seguretat i sense tocar la peça en el programa amb l'eina orientada. Quan una no hi cap, aquell nivell conserva la penetració o la retirada recta. La línia d'estat anomena el nivell pel seu radi i en dona el motiu, per exemple "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead" (l'espai per a l'arc de sortida està bloquejat: es fa una retirada recta). Si una entrada o una sortida s'acosta massa a la peça en el programa amb l'eina orientada (la bola, o l'eina per damunt d'ella segons la seva orientació, inclinada amb qualsevol inclinació d'avanç o lateral: els llavis, el mànec i el portaeines amb els seus propis diàmetres, o el coll dibuixat de l'eina i el cos modelat del portaeines quan els té), tots els nivells fan servir la penetració i la retirada recta, i la línia d'estat en diu el motiu. Aquest programa es comprova de la mateixa manera; si també falla, l'operació es rebutja amb tots dos motius. **Level end: Arc** només està disponible a Rotary Offset. Per MCP és el paràmetre d'operació `links.approach.level_exit_arc` (`true` per a l'arc). El fitxer de projecte només escriu aquesta clau quan l'arc està activat.

Amb **Strategy** definit com a **Zigzag**, cada nivell fa l'acabat de les seves parets amb un anell de tancament. Això elimina les crestes entre els extrems de les files en les zones planes i en altres parets perpendiculars a les files. Un anell que fa la volta completa omet les arestes duplicades de la costura, de manera que no talla dues vegades la mateixa línia de costura. Una corba límit que no envolta la costura es tanca normalment. Inspeccioneu la trajectòria generada; això no canvia els rebuigs de costura d'Adaptive que s'indiquen més avall.

L'embolcall obre la peça al llarg d'una costura. Quan cap angle de costura no queda lliure dels elements de la peça, per exemple en un tambor esglaonat d'un fitxer STEP amb una caixera embolcallada a la seva superfície exterior, l'embolcall talla la seva costura directament a través d'una banda llisa de la superfície exterior o d'una tapa d'extrem, al mig de la més ampla d'aquestes bandes, lluny de qualsevol element. La peça només es rebutja quan un element fa tota la volta, de manera que tots els angles el troben.

**Rebuigs habituals:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (l'embolcall rotatiu necessita un sòlid tancat, però la malla és oberta: hi ha arestes que només limiten una faceta, un forat a la superfície); "at every angle the seam could take (a feature all the way round), ..." (en tots els angles possibles de la costura, un element fa tota la volta); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (un element no tornejat, com un pla, un xaveter o un forat transversal, travessa la costura); "the wrapped work has no radial extent to rough" (la peça embolcallada no té extensió radial per al desbast); "the height window leaves no station of the work to rough" (l'interval d'altures no deixa cap posició de la peça per al desbast).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vista de passades de flux que fan la transició entre dues arestes helicoïdals seleccionades en un rotor tornejat.](../../../operation-paths.svg#RotaryFlow)

**Per a:** l'acabat d'una banda helicoïdal en una peça tornejada, com ara el flanc d'un rotor de cargol o una ranura en espiral, amb un eix rotatiu continu de 4 eixos. Les passades fan la transició d'una aresta guia seleccionada a la següent, de manera que cada passada segueix l'hèlix. Trieu-la quan els anells (Rotary Contour) o les passades rectes (Rotary Parallel) creuen la banda amb un angle dolent.

**Seleccions:** una o més cadenes d'arestes a la pestanya Geometry: les arestes de la banda. No hi ha Top Z ni Bottom Z: les cadenes seleccionades delimiten la banda. Les cadenes seleccionades es llegeixen com un sol conjunt ordenat:

- Dues cadenes mecanitzen una banda entre elles.
- Tres o més cadenes mecanitzen una banda per cada parella adjacent. Una cadena límit compartida es talla una vegada, no dues.
- Una sola cadena helicoïdal mecanitza la revolució completa: la seva segona aresta és la volta següent de la mateixa cadena.
- Una cadena que va en sentit contrari al de la seva parella es recorre al revés, i les notes ho indiquen. No cal que invertiu cap selecció.

Rotary Flow rebutja un conjunt de guies en què dues cadenes guia qualssevol es toquin o es creuin, no només les adjacents. El rebuig indica les dues guies i el punt de creuament.

**Rotation axis.** L'eix s'indica, no només s'ajusta: l'eix propi de l'operació o, si no n'hi ha, l'eix rotatiu de la màquina que passa per l'origen de peça (work offset). Sense cap dels dos, l'eix s'ajusta al model com a Rotary Contour.

Un eix indicat no necessita una forma de revolució. Un cilindre amb tall a biaix (un extrem a escaire, l'altre tallat en angle), un rotor helicoidal, una peça ovalada o lobulada i un pla en D prenen la recta indicada, tant si és l'eix propi de l'operació com la recta de l'eix rotatiu de la màquina. L'avaluació llegeix la mateixa recta indicada i mai un reajust. Quan un ajust fiable de la peça es troba sobre la mateixa recta, la recta indicada s'accepta. Quan un ajust fiable es troba sobre una recta diferent, l'operació es rebutja amb un missatge que anomena l'eix ajustat propi de la peça i us demana que alineeu la peça, i la recta indicada no se substitueix mai sense avisar. Una peça sense cap revolució fiable (una forma lliure) pren la primera recta indicada. En una peça que és de revolució amb uns quants elements als extrems, com ara el pla final en angle, el filtre tolera la minoria de cares que no hi concorden. La bola arriba a les valls d'una peça lobulada, i la comprovació de la bola escombrada continua demostrant cada moviment emès respecte de cada faceta. Els altres tipus rotatius continuen rebutjant una peça que no és una forma de revolució.

**Keep the cut off the tool's tip.** A la punta, una fresa de mitja bola gira gairebé sense velocitat de tall, de manera que frega en lloc de tallar. Aquesta fila de la pestanya Passes allunya el tall de la línia central de l'eina amb un de dos mètodes que fan la mateixa feina. Trieu-ne un a la seva llista desplegable; a sota només es mostren les files d'aquest mètode, amb una línia que diu què fa a la màquina:

- **Off** (per defecte): l'eina se situa sobre l'eix i fa el tall a la seva línia central.
- **Tilt the tool**: les files **Tool lead angle**, **Side tilt angle** i **Max tilt**. L'eina s'inclina respecte de la radial segons els angles; **Max tilt** és el con que la inclinació pot obrir, i no limita res més. En una màquina amb dos eixos rotatius, tots dos es mouen per mantenir la inclinació. En una màquina amb un sol eix rotatiu (una taula de 4 eixos), l'angle d'avanç gira l'eina al voltant d'aquest eix rotatiu, inclinant-la cap al costat cap on cada passada gira al voltant de l'eix; una passada que va al llarg de l'eix, o que gira en tots dos sentits (una guia en forma de S), es rebutja en generar, amb un missatge que l'anomena, i també una inclinació lateral, que inclina l'eina cap a l'eix rotatiu. En una màquina de tornejat i fresat que té com a únic eix rotatiu el C del capçal, el valor C escrit manté l'eina motoritzada a la seva posició radial, de manera que qualsevol inclinació es rebutja en generar, amb un missatge que l'anomena. L'eina adopta la posició inclinada de la passada en l'aire, per sobre de la peça, i fa la penetració en aquesta mateixa posició.
- **Shift the tool**: la fila **Lateral shift**. L'eina es manté dreta, sobre la radial, i la bola queda a aquesta distància al costat de l'eix, de manera que el tall el fa el seu costat i no la punta: un valor positiu és el davant (-Y de la màquina, en un eix A al voltant de +X), un valor negatiu és el darrere. Les altures continuen sent la part radial. Un desplaçament necessita un eix indicat (el propi de l'operació, o l'eix rotatiu de la màquina); amb un eix ajustat es rebutja, perquè un eix ajustat no té davant ni darrere. Un desplaçament massa gran perquè la bola arribi a la peça es rebutja, amb un missatge que l'anomena.

Canviar el mètode a la llista desplegable no canvia cap valor: el mètode antic es manté al programa fins que definiu un valor del nou, i llavors es deixa de banda. **Off** posa tots dos mètodes a 0; mentre la pàgina continua en l'operació, en tornar a triar un mètode se'n recuperen els valors. Un projecte que indica alhora una inclinació i un desplaçament (desat abans que s'excloguessin mútuament, o definit mitjançant MCP) mostra que l'opció s'ha de corregir, amb les files de tots dos mètodes obertes, i la generació el rebutja: "Rotary Flow: lead/side tilt and shift both set; pick one" (la inclinació d'avanç o lateral i el desplaçament estan definits alhora; trieu-ne un). Poseu-ne un a 0, o trieu el mètode que voleu conservar.

**L'eina.** Una eina de punta esfèrica, una fresa cilíndrica de punta plana o una fresa tòrica. Les dues últimes segueixen les passades de flux de l'eina esfèrica: cada punt es desplaça cap enfora al llarg de l'eix de l'eina fins que la fresa real recolza sobre la peça. En una cara plana, l'eina queda a escaire amb la part plana, tal com ho fa la posició de l'eina esfèrica, i la travessa en un sol moviment.

> Un programa amb una fresa cilíndrica plana o una eina tòrica **encara no es pot postprocessar**. La comprovació detecta un tall no desitjat de la fresa real dins de la peça, però no mesura el material en brut que la fresa deixa, de manera que es rebutja el pas pel postprocessador. Feu servir una eina de mitja bola per a una peça que vulgueu tallar.

Amb aquestes dues eines, l'operació rebutja, amb un missatge que ho anomena:

- un sobregruix (stock to leave);
- una profunditat de passada;
- una entrada o sortida de passada: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (les entrades i sortides de passada encara no estan comprovades per a una eina plana o tòrica: poseu-les a none);
- un angle d'avanç o de retard;
- un desplaçament lateral;
- els estils d'unió **Spiral** i **Spiral lap** (feu servir **Lift**).

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Radi de seguretat | 25 per sobre de la part superior de la peça en brut, llegit com un radi al centre de la bola respecte de l'eix; es mostra com un [cilindre](#height-cylinders-of-the-rotary-kinds) |
| Alçades | Radi de reculada | desactivat: les unions es fan al radi de seguretat |
| Passades | Eix de rotació | segueix la màquina |
| Passades | Allunyar el tall de la punta de l'eina | Off: la bola se situa sobre l'eix |
| Passades | Sobregruix | 0: la bola va sobre la peça |
| Passades | Profunditat de passada (radial) | Una passada: tota la profunditat en un sol nivell (vegeu [Profunditat de passada a Rotary Flow](#stepdown-on-rotary-flow)) |
| Passades | Nombre màxim de passades | Sense límit; es mostra quan s'ha definit una profunditat de passada |
| Passades | Ample de tall | Auto: segons la llei de l'escaló entre passades; un valor indicat és la separació al radi més exterior de la franja |
| Passades | Estil d'unió | Lift |
| Passades | Angle d'avanç / inclinació lateral / inclinació màx. (inclinar) | 0 / 0 / 90 |
| Passades | Desplaçament lateral (desplaçar) | 0 |
| Passades | Alçada de cresta | 0.05: el marge d'escaló entre passades |
| Lead in / Lead out | Entrada i sortida tangencials | desactivat: la penetració radial a cada passada i l'aixecament radial en sortir-ne; activat, un radi en mm (2 en activar-lo) |
| Avanços | Avanç / Avanç de penetració / Fresatge en concordança | 1200 / 300 / activat |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Sobregruix en els tipus rotatius amb fresa de bola

**Stock to leave**, a la pestanya Passes (mm, 0 per defecte), deixa material a la peça per a una passada posterior. És igual a Rotary Flow, Rotary Guided i Rotary Parallel. El centre de la bola queda aquesta distància més allunyat de la peça, al llarg de la normal a la superfície: l'operació planifica una bola de radi `r + stock to leave` sobre la peça. Les aturades als extrems abruptes, les aturades als extrems prims i les proteccions de la bola escombrada es calculen per a aquesta bola més gran, de manera que cada moviment conserva el sobregruix. El programa NC continua indicant la punta de la bola real.

- Feu-lo servir per fer el desbast o el semiacabat amb una bola gran, i després feu l'acabat amb el mateix tipus i una bola més petita a 0.
- Verify avalua el programa respecte de la peça engruixida amb el sobregruix. El sobregruix no s'informa com a material restant. Una bola que entra en el sobregruix és un tall no desitjat dins de la peça. L'escaló entre passades es mesura per a la bola real sobre la superfície engruixida, de manera que la cresta és la que deixa la bola real.
- El límit de l'amplada de tall és el de la bola real. Una amplada de tall massa gran per a la bola real a 0 també es rebutja amb un sobregruix.
- 0 dona el mateix programa que abans, i el fitxer de projecte no escriu la clau.
- Un valor negatiu es rebutja quan l'apliqueu o obriu el fitxer. Un valor tan gran que la bola engruixida no té una mida finita es rebutja quan genereu.
- Les Notes indiquen el sobregruix.
- Els radis de seguretat i de reculada són radis al centre de la bola, de manera que no canvien. A Rotary Parallel són radis a la punta: els moviments ràpids i les unions queden llavors més enfora en la mesura del sobregruix.
- A Rotary Parallel, una franja radial indicada limita el tall: les passades es mantenen entre el Top R i el Bottom R indicats amb el sobregruix. Si una passada no pot mantenir-se dins la franja, l'operació es rebutja i s'anomena el moviment. A Rotary Guided la franja s'expressa en radis al centre de la bola, de manera que el sobregruix no la canvia.
- L'operació següent s'avalua respecte de la peça en brut declarada, no respecte del material en brut que ha deixat la passada amb sobregruix. Això és segur, però l'operació següent pot informar d'una unió o d'un portaeines dins de material en brut que ja s'ha eliminat.

<a id="stepdown-on-rotary-flow"></a>

### Profunditat de passada a Rotary Flow

**Stepdown (radial)**, a la pestanya Passes (mm, buit per defecte), fa el desbast de la franja per nivells amb el mateix patró de flux que en fa l'acabat. Cada nivell és el patró d'acabat, mantingut fora d'un cilindre al voltant de l'eix de rotació:

- El cilindre del primer nivell queda una profunditat de passada cap endins del radi exterior de la peça en brut de l'estacada. Cada nivell posterior se situa una profunditat de passada més endins. L'últim nivell és el mateix patró d'acabat, amb el **Stock to leave** propi de l'operació (o sobre la peça quan aquest és 0).
- On la peça queda dins del cilindre d'un nivell, aquest nivell va sobre el cilindre. On la peça sobresurt d'aquest, el nivell va sobre la peça. Així, en cada posició, cap nivell no fa un tall de més d'una profunditat de passada per sota del nivell superior, mesurada radialment. Això es compleix tant en una ranura massa estreta per als nivells superiors com al diàmetre obert.
- Cada nivell es comprova respecte de la peça engruixida amb el sobregruix, la mateixa llei que a Stock to leave. Verify elimina el material en brut moviment a moviment, de manera que el mànec i el portaeines de cada nivell es comproven respecte del material en brut que han deixat els nivells anteriors.
- **Els moviments en buit s'ometen.** Un moviment en què tota l'eina es manté fora de la peça en brut no es fa amb avanç. Tampoc no es torna a fer amb avanç un moviment el tall del qual ja ha fet un nivell superior. Amb l'estil d'unió **Lift**, la passada es divideix en trams que sí que fan tall. Entre dos trams, l'eina recula fins al cilindre d'unió, indexa i fa la penetració, com entre dues passades. Un nivell que no fa cap tall se suprimeix.
  - El material en brut es llegeix al voltant de l'eix, posició per posició: una barra esglaonada, o una barra en què un desbast anterior ha deixat una ranura o una cara plana, es llegeix tal com és, no com el cilindre que l'envolta. Cada faceta de la malla del material en brut compta pel seu vèrtex més exterior, perquè la malla d'una barra rodona és un polígon de cordes i la barra real arriba fins als vèrtexs. Per això les cares planes d'una peça en brut rectangular o hexagonal compten segons els seus vèrtexs en tota la seva amplada.
  - La comprovació llegeix tota l'eina al llarg del moviment: la bola, els llavis, el mànec i el portaeines (tal com els indica la biblioteca d'eines; res per sobre del portaeines). Amb un angle d'avanç o una inclinació lateral, l'eina s'aparta de la direcció radial, i un moviment sobre un graó baix encara pot ficar els llavis o el mànec en un graó alt del costat. Aquest moviment es fa com a tall.
  - Sense angle d'avanç ni inclinació lateral, un moviment és el propi del nivell superior quan els dos centres de la bola queden fora del cilindre d'aquell nivell. Amb un angle d'avanç o una inclinació lateral, la postura depèn del recorregut, de manera que un moviment només compta com el propi del nivell superior quan un nivell superior ha fet exactament el mateix moviment: les mateixes puntes i les mateixes postures de l'eina.
  - La malla de la peça en brut ha de ser tancada. Si no ho és, la profunditat de passada llegeix el cilindre que l'envolta, i les Notes ho indiquen.
  - El que han eliminat les operacions de fresatge anteriors de la mateixa estacada també és buit: un desbast indexat (3+2), un desbast rotatiu o un de 3 eixos, amb una fresa cilíndrica integral, tòrica o de mitja bola. Les Notes indiquen quantes operacions s'han llegit. Només compta allò que és segur que aquestes eines tallen, unes centèsimes de mil·límetre cap a dins de les seves trajectòries. En cas de dubte, el moviment es fa com a tall.
  - Una eina es llegeix pels seus valors numèrics (diàmetre, radi de cantonada, longitud de la part tallant), no per una forma de fresa dibuixada.
  - Els cicles de forats, el tornejat, les freses de plaquetes, les operacions suprimides, els membres d'una carpeta de patró i les trajectòries amb compensació al control numèric no es llegeixen. Una operació que encara no s'ha generat tampoc no es llegeix. Una profunditat de passada dins d'una carpeta de patró no llegeix cap operació anterior.
  - No es llegeix res quan el programa permet que el control numèric suavitzi o fusioni la trajectòria: **Smoothing** activat a les opcions del postprocessador de l'estacada activa o de l'estacada de la mateixa profunditat de passada (sigui quin sigui el tipus de l'operació anterior); Fanuc amb control de contorn AI; LinuxCNC amb el control de trajectòria G64 P (el seu valor per defecte); Tormach PathPilot, Mach3, Mach4 i TinyG, les capçaleres dels quals sempre escriuen G64; un fitxer de script de postprocessador, o un postprocessador que no s'anomena aquí, o una còpia editada d'un postprocessador inclòs. Feu servir LinuxCNC amb el control de trajectòria G61, o un postprocessador que no escrigui cap paraula de fusió de trajectòria, perquè la profunditat de passada llegeixi els talls anteriors.
  - Un postprocessador o unes opcions de postprocessador que només es trien quan postprocesseu (`cam.post` d'un script, o bé `--cps` i `--post-option` a la línia d'ordres) es comproven en aquell moment. Si fusionen la trajectòria i la profunditat de passada ha llegit talls anteriors, el postprocessament es rebutja i el missatge indica la profunditat de passada. Seleccioneu aquest postprocessador i aquestes opcions per a l'estacada i torneu a generar la profunditat de passada: llavors talla aquell buit.
  - No es llegeix cap tall fet abans d'un cicle de palpador que fixa un decalatge d'origen: el palpador mou el sistema de referència. Un cicle de palpador suprimit no es postprocessa i no mou res.
  - Els correctors de longitud i de desgast de l'eina, i el suavitzat que el control numèric aplica segons els seus propis paràmetres, es donen per ajustats per l'operari, com en qualsevol altra operació. En un control numèric que suavitza per defecte (per exemple, un Haas amb G187 activat per defecte, o un Fanuc amb el control de contorn AI activat per un paràmetre), desactiveu-ho, o no feu servir una profunditat de passada després d'operacions anteriors.
  - El buit més profund del que poden arribar els llavis de la bola no s'omet.
  - Quan una operació anterior canvia, es mou dins del programa o se suprimeix, o quan canvien el postprocessador, les seves opcions o **Smoothing**, la profunditat de passada queda obsoleta: torneu-la a generar.
  - Si les operacions anteriors no han deixat res per tallar, la profunditat de passada es planifica com si no haguessin fet cap tall, i les Notes ho indiquen.
- Els cilindres d'unió i de seguretat s'eleven, quan cal, perquè la bola passi lliure de la peça en brut. Les Notes indiquen quan s'eleven.
- **Max passes** limita el nombre de nivells. Una peça en brut que necessita més nivells es rebutja; mai no es talla amb menys nivells. Només es pot definir amb una profunditat de passada: si es torna la profunditat de passada a una sola passada, s'esborra.
- Les Notes indiquen la profunditat de passada, els nivells i els seus cilindres, els moviments omesos a cada nivell i qualsevol nivell descartat.
- Si es deixa buit, s'obté el mateix programa que abans, i el fitxer de projecte no escriu les claus. Mitjançant MCP, definiu `stepdown` i `max_passes` a `params` de `add_operation` o `edit_operation`.
- **Amb un estil d'unió en espiral**, cada nivell és l'espiral sencera, mantinguda fora del cilindre del nivell, i l'eina no s'aixeca dins d'un nivell. L'últim nivell és la mateixa espiral d'acabat. Entre dos nivells, l'eina surt fins al cilindre de seguretat, fa la indexació i penetra amb l'avanç de penetració.
  - El buit només s'omet abans del primer tall d'un nivell i després del seu últim tall. Entre tots dos, l'eina es manté avall amb l'avanç de tall, també on el nivell superior ja ha acabat la zona. Les Notes indiquen quants moviments de cada nivell, i quants mil·límetres, avancen sense que hi quedi material en brut.
  - **Lift** omet aquest buit, però es retira i penetra a cada interrupció. En una barra rodona dins d'una peça en brut rodona hi ha poc o res per ometre, i l'espiral dona el programa més curt. En un oval o un pla dins d'una peça en brut rodona, els nivells profunds només tallen una part de cada volta, i l'espiral avança per la resta.
  - Tots els nivells fan girar l'eix rotatiu en el mateix sentit, de manera que l'angle de l'eix continua augmentant d'un nivell a l'altre.
  - On l'espiral baixa radialment per una paret, com cap a una ranura anular, cada nivell baixa més que el superior al mateix lloc, i una bola més profunda escombra un angle més ample. Allà, el costat de la bola pot trobar més d'una profunditat de passada de material en brut, en una franja prima al llarg de la paret, i el nucli de la bola, una mica més. En una ranura de 3 mm tallada amb una bola de 2.5 mm i una profunditat de passada de 1 mm, hem mesurat fins a 1.06 mm al nucli i 2.56 mm al costat amb **Spiral**, i 1.13 mm i 2.68 mm amb **Spiral lap**. Cada nivell que baixa d'aquesta manera genera un avís: l'operació mostra **Review**, la seva pàgina i la llista Issues anomenen el nivell, i el postprocessament no es reté. L'avís només llegeix la trajectòria de l'eina, no el material en brut al costat de la baixada, de manera que és prudent: pot anomenar un nivell el costat del qual no passa d'una profunditat de passada. Feu servir **Lift** quan aquesta càrrega sigui important: les seves passades no baixen d'aquesta manera.
- Una profunditat de passada necessita la peça en brut de l'estacada. Una profunditat de passada que no sigui superior a 0, un Max passes inferior a 1, o un Max passes sense profunditat de passada es rebutgen quan l'apliqueu o quan obriu el fitxer.

**Límits de la profunditat de passada.**

- Els nivells només tallen la banda. El material en brut situat al costat d'una banda que no envolta tota la peça es queda a l'altura completa. El mànec o el portaeines d'un nivell profund pot topar amb aquesta paret. Llavors Verify informa d'un cop del mànec o del portaeines i bloqueja el postprocessador. Feu servir una banda que cobreixi la peça en brut, una eina amb els llavis més llargs, o feu primer el desbast de la resta.
- La profunditat de passada limita la profunditat radial de cada nivell. En una paret inclinada en sentit transversal a la passada, la bola també talla lateralment, com en qualsevol passada d'acabat. La càrrega de tall no es comprova.
- Un angle d'avanç o una inclinació lateral que la passada d'acabat no pot demostrar es rebutja en tots els nivells, i el missatge l'anomena.

**Link style.** **Lift**, el valor per defecte, retira cada passada fins al cilindre d'unió i fa el pas lateral. **Spiral** manté l'eina dins del tall. En una banda completa, en què les dues arestes són llaços tancats que es troben dins de l'amplada de tall, la banda és una sola espiral contínua: entra per la primera aresta, gira només en un sentit, avança una amplada de tall a cada volta i surt per la segona aresta. No hi ha costura, ni moviment d'unió, ni cap volta pel camí llarg, de manera que no queda cap franja sense tallar en una costura. En un parell obert, **Spiral** travessa en rampa la superfície de la banda una amplada de tall a cada volta; on la superfície no pot demostrar que aquest encreuament és segur, s'hi fa el salt de **Lift**. **Spiral lap** manté aquest patró de volta i rampa, també en una banda completa. Quan la banda gira sobre un eix C amb el recorregut limitat, els dos estils en espiral es rebutgen i el missatge els anomena: no tenen cap moviment d'unió amb retirada on desenrotllar l'eix C. Feu servir-hi **Lift**, o una màquina amb un eix C que giri sense límit.

**Tangential lead.** La pestanya Lead in / Lead out té la mateixa entrada i sortida que Rotary Guided. Amb l'entrada i sortida activades, l'eina ja no penetra recta cap avall a l'inici de cada passada, ni s'aixeca recta al final, on aquestes marques quedarien a la banda acabada. Entra per una semicircumferència del radi indicat que troba la passada movent-se en la mateixa direcció, i surt per la semicircumferència simètrica. La circumferència és al pla de la passada i de la direcció radial des de l'eix, i l'eina manté la seva orientació mentre la recorre: l'eix rotatiu no gira durant una entrada o sortida. Amb un angle d'avanç o un angle d'inclinació de l'eina cap enrere, o amb un desplaçament lateral, l'entrada i la sortida també mantenen aquesta orientació. Hi ha una entrada o sortida allà on l'eina s'aixeca: a l'entrada de la primera passada, entre passades amb la unió **Lift**, entre bandes i a la sortida de l'última passada. Una unió **Spiral** que es manté dins del tall no porta entrada ni sortida: l'espiral té una sola entrada per accedir-hi i una sola sortida per abandonar-la. Quan una unió **Spiral** recorre al salt **Lift**, aquest salt porta l'entrada i la sortida. Cada entrada i sortida es comprova abans d'escriure-la, com les de Rotary Guided: ha de quedar per sota del radi de reculada (o del radi de seguretat), i cap part de l'eina (la bola, la part dels llavis, el mànec i el portaeines, cadascun amb el seu propi diàmetre i amb el seu propi extrem pla) no pot tocar la peça enlloc al llarg de la penetració o l'aixecament, de la semicircumferència ni del gir a l'aire d'una eina inclinada. Les entrades i sortides es comproven contra el model, no contra la peça en brut. Una entrada o sortida que no supera la comprovació s'omet: aquella passada conserva la seva penetració o el seu aixecament, i les notes indiquen la passada (pass 3 of band 1) i el motiu. L'última nota compta les entrades i sortides escrites. Un radi que no sigui superior a 0 es rebutja amb un missatge que l'anomena. L'entrada i sortida encara no es pot combinar amb una **Stepdown** ni amb un **Stock to leave** superior a 0: cadascun es rebutja amb un missatge que l'anomena ("the tangential lead is not proved on a stepdown level" (l'entrada i sortida tangencial no està verificada en un nivell de profunditat de passada), "... with a stock to leave" (... amb un sobregruix)), perquè l'entrada o sortida d'un nivell encara no es comprova contra el material en brut que deixa el nivell superior, i una entrada o sortida amb sobregruix encara no s'ha verificat de cap a cap en l'operació. Desactiveu l'entrada i sortida per a aquestes passades.

**Rebuigs habituals:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (cal almenys una cadena guia seleccionada: seleccioneu una aresta helicoïdal per a una revolució completa, o les dues arestes que delimiten la banda); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (les bandes entre cadenes avancen en sentits oposats: seleccioneu les cadenes guia en l'ordre de les bandes al llarg de la superfície); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (l'altura de seguretat es llegeix com un radi del centre de la bola al voltant de l'element indicat: augmenteu-la); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (cal una eina de punta esfèrica, una fresa cilíndrica de punta plana o una fresa tòrica); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (encara no està comprovat per a una eina plana o tòrica); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (un moviment gira l'eina per una trajectòria que les lletres del control no segueixen: feu que la peça giri al voltant de X o feu servir una eina de punta esfèrica) (una eina plana o tòrica en una peça que gira al voltant de Y, on un gir de l'eina faria saltar `B` a través dels 180 graus); "Rotary Flow: a stepdown needs the setup's stock ..." (una profunditat de passada necessita la peça en brut de l'estacada); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (calen més nivells que el màxim de passades: augmenteu el màxim de passades o la profunditat de passada); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita els nivells de la profunditat de passada: definiu stepdown o buideu max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (aquí un nivell no pot mantenir l'espiral fora del seu fons perquè la corba creua l'eix de rotació: feu servir l'estil d'unió Lift o deixeu buida la profunditat de passada).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Casos d'exemple**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vista de passades que recorren la longitud d'una barra tornejada, cadascuna corbada com l'aresta guia seleccionada que la dirigeix.](../../../operation-paths.svg#RotaryGuided)

**Per a:** l'acabat d'una peça torçada o amb canals en un eix rotatiu continu de 4 eixos, com ara una peça en brut per a una broca helicoïdal, una barra torçada o un cargol amb avanç variable, amb passades que recorren la longitud de la peça. Cada passada segueix la torsió de les guies seleccionades, de manera que l'eina talla al llarg de les canals, no a través d'elles. Trieu-lo quan les passades rectes de Rotary Parallel creuen la torsió amb un angle desfavorable, o quan la torsió canvia de sentit al llarg de la peça.

**Seleccions:** una o més cadenes d'arestes a la pestanya Geometry: les guies. Una guia és una aresta que recorre la peça, en un sol sentit al llarg de l'eix, en la direcció que segueixen les passades: l'aresta d'una canal, un plec o una costura al llarg de la barra. No seleccioneu un bucle d'extrem ni una vora que envolti la peça. Rotary Flow els pren com a costats de la seva banda, però una guia no pot ser-ho: torna enrere al llarg de l'eix, i Rotary Guided la rebutja amb un missatge que l'anomena. La primera línia del grup Selection de la pestanya Geometry ho diu, i el seu indicador emergent dona la regla completa.

Les cadenes que comparteixen un extrem s'uneixen en una sola guia, i la pestanya Geometry les anomena **Guide 1**, **Guide 2**, etc.: Ctrl+clic (Cmd+clic a macOS) afegeix el tros següent d'una costura. Una cara o un punt es rebutgen. Una costura tangent d'un model STEP (on un arrodoniment es troba amb una paret) només es pot seleccionar quan el model té la seva taula de cares B-rep. Si la costura no s'il·lumina, torneu a importar el model.

**Les guies dirigeixen; no delimiten.** A diferència de Rotary Flow, les guies no marquen les vores de l'àrea. Les passades cobreixen tota la peça, tot al voltant i d'un extrem a l'altre al llarg de l'eix. Entre dues guies, la torsió de cada passada fa una transició gradual d'una guia a la següent. Per mecanitzar només una part de la longitud, indiqueu una **Axial window**.

- Totes les passades van en un sol sentit al llarg de l'eix i fan el tall en concordança (o en oposició) de la mateixa manera. Entre passades, l'eina s'aixeca fins al radi de reculada (o al radi de seguretat) i torna al costat d'inici.
- Allà on la torsió canvia de sentit, les passades la segueixen i l'eix A s'inverteix; les notes indiquen en quina posició.
- Una guia que torna enrere al llarg de l'eix (un bucle d'extrem, per exemple) es rebutja amb un missatge que l'anomena: una passada no la pot seguir de cap a cap. També es rebutja una guia més curta que un diàmetre de bola al llarg de l'eix (una vora d'extrem a escaire no n'abasta gens). Els dos rebuigs diuen què cal seleccionar en lloc seu.

**Rotation axis.** Com a Rotary Flow: l'eix indicat per la mateixa operació; si no, l'eix rotatiu de la màquina que passa pel zero peça; si no, l'eix ajustat al model. Un **Lateral shift** necessita un eix indicat.

**Keep the cut off the tool's tip.** La mateixa fila que a [Rotary Flow](#rotary-flow), amb **Tilt the tool** desactivat: aquest tipus encara no té inclinació de l'eina, i un angle d'avanç o una inclinació lateral indicats per un projecte es rebutgen en generar (llavors l'opció mostra Tilt, amb les seves files obertes perquè es puguin posar a 0). **Shift the tool** obre **Lateral shift**.

**Do not touch.** A la pestanya Geometry, sota **Boundary**, trieu **Pick protected**, seleccioneu les cares o cadenes d'arestes de les quals l'eina s'ha de mantenir allunyada (una cara acabada, una cara de referència, l'extrem subjectat), trieu **Done**, definiu **Clearance** i premeu **Apply**. Una passada que acostaria la bola, els llavis o el mànec a un element protegit més que la distància de seguretat s'atura abans d'arribar-hi, s'aixeca fins al radi de reculada i torna a començar després de l'element. Les notes indiquen cada element protegit i quants trams s'hi han aturat. La unió per sobre de l'element també es comprova: si el radi de reculada és tan baix que l'aixecament, el moviment de travessa o la penetració s'acosten més que la distància de seguretat, l'operació es rebutja amb "raise the retract"; augmenteu **Retract** (i **Clearance**) o reduïu la distància de seguretat. Després, cada moviment es comprova contra els elements protegits amb tota l'eina, portaeines inclòs; un moviment que encara sigui massa a prop es rebutja amb un missatge que l'anomena i no es pot passar pel postprocessador. L'eix de rotació i les guies continuen llegint tot el model. Amb un **Stock to leave**, l'eina es manté allunyada d'un element protegit la distància de seguretat més el sobregruix, com en els altres tipus. Rotary Parallel funciona de la mateixa manera.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Radi de seguretat | 25 per sobre de la part superior de la peça en brut, llegit com un radi al centre de la bola respecte de l'eix; es mostra com un [cilindre](#height-cylinders-of-the-rotary-kinds) |
| Alçades | Radi de reculada | desactivat: les unions es fan al radi de seguretat |
| Passades | Eix de rotació | segueix la màquina |
| Passades | Allunyar el tall de la punta de l'eina | Off; Shift the tool obre **Lateral shift** (0). Tilt the tool no es pot triar: aquest tipus encara no té inclinació de l'eina |
| Passades | Sobregruix | 0: la bola va recolzada sobre la peça (com a [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Passades | Profunditat de passada (radial) | Una passada: tota la profunditat en un sol nivell (vegeu [Profunditat de passada a Rotary Guided](#stepdown-on-rotary-guided)) |
| Passades | Nombre màxim de passades | Sense límit; es mostra quan s'ha definit una profunditat de passada |
| Passades | Ample de tall | Auto: segons la llei de l'escaló entre passades; un valor indicat és la distància més gran entre els centres de bola de passades veïnes, a cada posició (les passades estan espaiades de manera desigual) |
| Passades | Alçada de cresta | 0.05: el marge d'escaló entre passades |
| Passades | Finestra axial | desactivat: tota la peça al llarg de l'eix; des de i fins a en mm al llarg de l'eix a partir de l'origen del zero peça |
| Lead in / Lead out | Entrada i sortida tangencials | desactivat: la penetració radial a cada passada i l'aixecament radial en sortir-ne; activat, un radi en mm (2 en activar-lo) |
| Avanços | Avanç / Avanç de penetració / Fresatge en concordança | 1200 / 300 / activat |

**L'eina.** Una eina de mitja bola, una fresa cilíndrica de punta plana o una eina tòrica. La fresa de punta plana i la fresa tòrica segueixen les passades de la bola, amb cada punt desplaçat cap enfora segons la seva direcció radial fins que la fresa real (la seva cara plana, la seva vora o la seva cantonada) recolza sobre la peça. Cada moviment entre dos d'aquests punts es comprova amb la fresa real i es talla en trams més curts on cal. Allà on una passada travessa una zona plana amb l'eix rotatiu immobilitzat, els trams que són sobre una mateixa línia es tornen a unir, de manera que la passada continua sent un sol moviment llarg. Una eina tòrica amb una longitud de la part tallant més curta que el seu radi de cantonada es rebutja amb un missatge que l'anomena: la comprovació no pot llegir la cantonada d'una eina així en una passada que gira.

> Un programa amb una fresa cilíndrica plana o una eina tòrica **encara no es pot postprocessar**. La comprovació detecta un tall no desitjat de la fresa real dins de la peça, però no mesura el material en brut que la fresa deixa, de manera que es rebutja el pas pel postprocessador. Feu servir una eina de mitja bola per a una peça que vulgueu tallar.

Amb una fresa cilíndrica plana o una eina tòrica, l'operació rebutja els elements següents i anomena en el missatge el que rebutja:

- un desplaçament lateral;
- un sobregruix (stock to leave);
- una profunditat de passada o un màxim de passades;
- l'entrada i sortida tangencial;
- elements **Do not touch**;
- peça en brut que continua més enllà d'un extrem del model, tret que la finestra axial s'aturi abans d'aquell extrem a una distància d'almenys el diàmetre de l'eina més la tolerància;
- un angle d'inclinació d'avanç o lateral (es rebutja per a qualsevol eina en aquest tipus d'operació).

L'eina se situa en la direcció radial des de l'eix. La inclinació d'avanç i la lateral encara no estan disponibles en aquest tipus d'operació; un projecte que les indiqui es rebutja amb un missatge que les anomena, i llavors la pestanya Passes mostra els dos angles perquè pugueu posar-los a 0.

**Tangential lead.** Amb l'entrada i sortida activades, l'eina ja no penetra en línia recta cap avall a l'inici de cada passada, ni s'aixeca en línia recta al final, on aquestes marques quedarien a la superfície acabada. Entra seguint un semicercle del radi indicat que arriba a la passada movent-se en la seva mateixa direcció, i surt seguint el semicercle simètric. El cercle és en el pla definit per la passada i la direcció radial des de l'eix, de manera que s'aixeca de la peça igual que ho fa la penetració, i l'eina hi manté la seva orientació: l'eix rotatiu no gira durant una entrada o sortida. Es fa servir una entrada o sortida a tot arreu on l'eina s'aixeca: a l'entrada de la primera passada, entre passades, on un buit sense material divideix una passada i a la sortida de l'última passada. Cada entrada o sortida es comprova abans d'escriure-la: ha de quedar per sota del radi de reculada (o del radi de seguretat), i cap part de l'eina - la bola, la part tallant, el mànec i el portaeines, cadascun amb el seu propi diàmetre i amb el seu propi extrem pla, engrandits per tots els costats amb el sobregruix que hi hagi (també l'extrem pla) - no pot tocar la peça en cap punt al llarg de la penetració o l'aixecament, del semicercle o del gir d'una eina inclinada fora del material. Les entrades i sortides es comproven amb el model, no amb la peça en brut: una entrada cap a un buit que encara és material en brut el travessa amb avanç, tal com ho faria la penetració. Una entrada o sortida que no supera la comprovació s'omet: aquella passada conserva la penetració o l'aixecament, i les notes indiquen la passada i el motiu. L'última nota indica quantes entrades i sortides s'han escrit. Un radi que no sigui superior a 0 es rebutja amb un missatge que l'anomena.

<a id="stepdown-on-rotary-guided"></a>

### Profunditat de passada a Rotary Guided

**Stepdown (radial)** a la pestanya Passes (mm, buit per defecte) fa el desbast de la peça per nivells amb les mateixes passades guiades que en fan l'acabat. Els nivells segueixen la llei de [Profunditat de passada a Rotary Flow](#stepdown-on-rotary-flow):

- El primer nivell manté les passades fora d'un cilindre situat una profunditat de passada cap endins del radi exterior de la peça en brut de l'estacada; cada nivell posterior les manté fora d'un cilindre situat una profunditat de passada més endins. L'últim nivell és la mateixa passada d'acabat, amb el **Stock to leave** propi de l'operació (o sobre la peça quan aquest és 0). Així, cap nivell no talla més d'una profunditat de passada per sota del nivell superior, mesurada radialment.
- **Se salten les zones sense material.** Un tram d'una passada que és fora de la peça en brut, o que el nivell superior ja ha tallat, no es recorre amb avanç. Cada passada es talla en els trams que tallen material en brut. Entre dos trams, l'eina fa una reculada en direcció radial fins al cilindre d'unió, gira la peça a l'angle següent i penetra seguint la direcció radial següent, com entre dues passades. Un nivell que no talla res s'elimina, i les notes ho indiquen. Aquesta versió considera que la peça en brut és el cilindre que envolta la peça en brut de l'estacada, no el material en brut tal com l'han deixat les operacions anteriors.
- Cada nivell es comprova amb la peça engrandida amb el sobregruix, i tot el programa es torna a comprovar amb la bola real contra la peça. Verify elimina el material en brut moviment a moviment, de manera que el mànec i el portaeines de cada nivell es comproven contra el material en brut que han deixat els nivells anteriors.
- **Do not touch** funciona en cada nivell igual que en la passada d'acabat: cada nivell s'atura abans d'un element protegit i continua després d'aquest, i cada moviment d'unió i cada enllaç entre nivells es comprova amb els elements. Un nivell al qual els elements protegits no deixen res per tallar s'elimina, i les notes ho indiquen.
- Els cilindres d'unió i de seguretat s'eleven, quan cal, perquè la bola passi lliure de la peça en brut. Les Notes indiquen quan s'eleven.
- **Max passes** limita el nombre de nivells. Una peça en brut que necessita més nivells es rebutja; mai no es talla amb menys nivells. Només es pot definir amb una profunditat de passada: si es torna la profunditat de passada a una sola passada, s'esborra.
- Les Notes indiquen la profunditat de passada, els nivells i els seus cilindres, i qualsevol nivell eliminat.
- Si es deixa buit, s'obté el mateix programa que abans, i el fitxer de projecte no escriu les claus. Mitjançant MCP, definiu `stepdown` i `max_passes` a `params` de `add_operation` o `edit_operation`.
- Una profunditat de passada necessita la peça en brut de l'estacada i una bola amb tall al centre: a cada tram s'hi entra amb una penetració al llarg del radi, dins del material en brut que ha deixat el nivell superior. Un **Lateral shift** funciona amb una profunditat de passada; la inclinació d'avanç i la lateral continuen rebutjades en aquest tipus d'operació, amb profunditat de passada o sense.
- Una profunditat de passada amb **Tangential lead** activat es rebutja amb un missatge que l'anomena. Una entrada o sortida es comprova amb la peça, no amb el material en brut que han deixat els nivells superiors, i el seu arc va més enllà de l'inici del tram: més enllà de l'extrem de la peça, allò és material en brut que cap nivell no ha tallat. Desactiveu l'entrada i sortida per als nivells de desbast; la passada d'acabat sense profunditat de passada la pot conservar. Una profunditat de passada que no sigui superior a 0, un Max passes inferior a 1 o un Max passes sense profunditat de passada es rebutgen quan l'apliqueu o quan obriu el fitxer.

**Rebuigs habituals:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". En una màquina amb un recorregut limitat de l'eix rotatiu, una passada que gira més enllà d'aquest recorregut es rebutja, i el postprocessador queda bloquejat amb un missatge que l'anomena.

## Multi-Axis Rough (desbast multieix)

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vista de nivells de desbast amb eixos de l'eina que s'inclinen a prop de les parets.](../../../operation-paths.svg#MultiAxisRough)

**Per a:** el desbast nivell per nivell de l'operació de caixera 3D Pocket, moviment per moviment, amb el capçal orientat on una paret o una cantonada ho necessita i vertical on un fons no ho demana. Trieu-lo en lloc de 3D Pocket quan el mànec o el portaeines arribarien a tocar una paret profunda amb una orientació vertical.

**Seleccions:** cap; fa el desbast al voltant de tot el model. Igual que una operació de [caixera 3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) sobre tot el model, buida fins al contorn de la peça en brut, inclòs el material en brut allunyat de la silueta, i s'estén a través de les boques obertes de les entalles sense deixar una cresta de l'amplada del radi de l'eina. Les altres peces continuen protegides per les mateixes comprovacions.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Profunditat de passada | 5 |
| Passades | Amplada de tall / Sobregruix | 3 / 0 |
| Passades | Estratègia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passades | Inclinació en l'avanç / inclinació lateral / inclinació màxima | 0 / 0 / 90 |
| Passades | Evita les col·lisions del mànec | desactivat |
| Passades | Tolerància | 0.05 (el marge de la verificació) |
| Lead in / Lead out | Entrada | Penetració |

Els seus rebuigs són els de l'operació de caixera 3D Pocket, més les comprovacions d'orientació descrites més amunt.

<a id="multi-axis-deburr"></a>

## Multi-Axis Deburr (desbarbat multieix)

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Secció d'una eina de xamfrà inclinada sobre un trencament d'aresta, amb un flanc sobre el pla del xamfrà.](../../../operation-paths.svg#MultiAxisDeburr)

**Per a:** el trencament d'aresta de [Deburr](@/guide/operations/operations-3d.md#deburr) amb l'eix de l'eina inclinat sobre cada trencament. Un flanc del con queda sobre el pla del xamfrà, de manera que les arestes que un con vertical no pot assolir reben el mateix trencament.

**Seleccions:** cap; igual que Deburr, troba les arestes exposades del model, amb els mateixos filtres d'arestes i la mateixa mida de trencament. La peça en brut ha de ser el mateix model d'origen. L'estacada pot contenir altres peces. Cada moviment es comprova contra elles amb la seva pròpia inclinació, i també mentre la inclinació canvia. L'eina no esquiva les altres peces: una trajectòria que entra en una d'elles es genera igualment, però la verificació la marca i el postprocessador la rebutja. La mateixa comprovació es torna a fer al postprocessador, de manera que també es detecta una peça que afegiu o moveu més tard.

En un llaç tancat d'arestes que gira cap a l'eina, com ara la boca d'una finestra o la vora d'una caixera, el tall fa tota la volta d'una sola tirada. A cada cantonada, l'eina gira on es troben les línies de la punta de les dues arestes (el biaix), no al vèrtex, de manera que la cantonada i els dos extrems de cada aresta recta reben el trencament d'aresta.

**Eina:** una fresa per fer xamfrans. Qualsevol altre tipus d'eina es rebutja ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...").

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Amplada del trencament | 0.5 |
| Geometry | Angle mínim d'aresta | 40 |
| Geometry | Arestes inabastables | Skip with note (o Refuse) |
| Passades | Mode d'eixos | Inclinació de 5 eixos (o rotatiu de 4 eixos, A al voltant de X) |
| Passades | Avanç / retard / inclinació màx. | 0 / 0 / 30 |
| Passades | Protecció del mànec i del portaeines | Sempre activada |

El límit d'inclinació, l'avanç i el retard estan limitats cadascun de 0 a 85 graus, i el 0 està permès. Un valor fora de l'interval es rebutja indicant el nom del camp, l'interval i el valor, per exemple "max_tilt_deg must be from 0 to 85 degrees (got 86)". Una inclinació resultant, la diferència entre l'avanç i el retard, superior al límit d'inclinació es rebutja indicant els tres valors. L'MCP `list_operation_types` indica l'interval dels tres camps.

**Abast.** Aquí la inclinació màxima es mesura des de la posició natural de l'aresta, i l'avanç menys el retard ha de quedar-hi dins. Una aresta sense cap posició lliure dins de la inclinació màxima queda fora d'abast: **Skip with note** la deixa i trenca les altres, **Refuse** atura l'operació. El con, el mànec i el portaeines es comproven contra la peça a cada posició. Quan hi ha arestes exposades però cap posició no n'abasta cap, l'operació es rebutja amb "no pose reaches the picked edges" (o les arestes exposades dins de la finestra programada). El missatge indica la inclinació màxima, el nombre de segments que en queden fora i el nombre de segments bloquejats pel mànec, el portaeines o el con, cadascun amb el seu primer lloc. Augmenteu **Max tilt**, feu servir Axis5, feu servir una eina que sobresurti més del portaeines o trenqueu aquestes arestes en una altra estacada.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
