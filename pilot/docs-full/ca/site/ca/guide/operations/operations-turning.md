+++
title = "Operacions de tornejat"
description = "Una secció per a cada tipus de tornejat: per a què serveix, els ajustos principals i els valors per defecte, l'eina que fa servir i els rebuigs que és més probable que trobeu."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència dels tipus del grup **Turning** de la cinta d'[operacions](@/guide/operations/_index.md): Facing (refrontat), Profile Rough (desbast de perfil), Profile Finish (acabat de perfil), Groove Rough (desbast de ranura), Groove Finish (acabat de ranura), Part (tronçat), Threading (roscatge), Chamfer (xamfrà), Taper (conicitat), Multi-Pass (multipassada), Form (forma) i Bore (mandrinat). La cinta els mostra en un document de torn o de tornejat-fresat (eines motoritzades). Per a les pestanyes, vegeu aquella pàgina; per al significat d'un rebuig en general, vegeu [Com llegir un rebuig](@/guide/reference/refusals.md).

> **Dos significats de "mill-turn".**
>
> - **Tornejat-fresat (eines motoritzades)**: un torn, o un centre de tornejat multitasca, que també pot fresar amb eines accionades a la torreta, normalment amb un eix C i de vegades amb un eix Y. Aquest és el tipus de màquina que CamCraft anomena **Mill-turn**: el fitxer integrat `millturn.mch` (Multitasking 5-axis) i la pestanya **Mill-turning** de la cinta.
> - **Tornejat en una fresadora**: una fresadora utilitzada com a torn. La peça gira al capçal de la fresadora, les eines de torn són fixes sobre la taula i cada eina té el seu propi decalatge d'origen. El mode d'estacada està disponible mitjançant MCP, arran de la recerca de #2580. Permet el tornejat i un trepatge centrat, però rebutja el fresatge i el trepatge de forats transversals. La interfície completa i el flux de treball de postprocessament encara no estan disponibles.
>
> En aquesta guia, "mill-turn" sempre es refereix al tipus amb eines motoritzades.

Les longituds són en mm (polzades en un document en polzades) i els avanços en mm/min (in/min). Els valors per defecte següents són aquells amb què comença una operació acabada de crear: avanç 1200, avanç de penetració 300, alçada de seguretat 25 per damunt de la part superior del material en brut, Z superior de la peça a la part superior del model, l'altura inferior (Z inferior de la peça o Z del pla de tronçat) a la part inferior del model i tolerància 0.05. Facing és l'excepció: comença a la part superior del material en brut i refronta cap avall fins a la part superior del model. Una operació a la qual es canvia el tipus conserva els números que ja tenia.

El blau mostra el recorregut de l'operació; el taronja discontinu mostra l'aproximació i la reculada; el gris mostra la peça. Aquests esquemes no són trajectòries NC generades i no tenen escala.

## El que comparteixen tots els tipus de tornejat

**Punts d'inici i de sortida.** Un tipus de tornejat treballa a partir del model fet girar al voltant del seu eix: el seu límit és la silueta pròpia del perfil tornejat, llegida entre les dues altures, i els ajustos de límit (Boundary) no s'hi apliquen. Tots els tipus excepte Threading admeten un **Start point** i un **Exit point** a la pestanya Geometry, cadascun un punt en el pla (Z, X) del torn (MCP: `picks`, on cada selecció indica el seu `z`, i el radi es llegeix respecte a l'eix de tornejat). La primera passada comença al punt d'inici i l'última passada surt pel punt de sortida. Si no s'indica cap punt, la trajectòria és la mateixa que abans. Threading manté la seva pròpia regla d'inici. Un punt que no es pot utilitzar es rebutja amb un missatge que anomena l'operació i el punt:

- Facing, Profile Rough, Profile Finish, Chamfer, Taper i Multi-Pass (els tipus amb plaqueta amb punta): el punt ha de ser fora del material, l'avanç ràpid cap al punt i des del punt no ha de travessar la barra, i l'avanç entre el punt i el tall ha de mantenir la punta apartada de la peça. Un punt impossible es rebutja amb un missatge que l'anomena.
- Groove Rough i Groove Finish: la regla de la fulla comprova l'amplada de la fulla, no un sol cercle. Es rebutgen tots els casos següents: un punt dins del radi de la barra o mitja amplada de fulla abans de l'extrem lliure de la barra, un moviment ràpid que travessa la barra, un avanç la banda del qual toca la peça més el sobregruix (de manera que un costat de la fulla passaria a través d'una paret de la ranura), un avanç que no arriba seguint la llargada de la fulla i un punt en una trajectòria de fulla que té un arc.
- Part conserva el centre de l'amplada del solc de tall, tots dos flancs de la fulla i el tros seleccionat; la comprovació final del solc de tall s'executa sobre tota la trajectòria. Form conserva el perfil de la corona i el tall radial a cada vall, i un canvi en Z es fa fora del material, al radi seleccionat. Bore admet un radi en l'aproximació o la retirada radial entre la punta centrada i la paret i, al radi de la punta centrada, una Z al llarg del recorregut axial. Bore comprova la punta, el capçal i el mànec contra la peça, el material en brut i els talls ja fets, i rebutja un recorregut en diagonal que no pot demostrar. La comprovació de la plaqueta completa inclou els utillatges fixos i les grapes giratòries, i el postprocessador la repeteix contra la col·locació actual dels utillatges. Una selecció de punt es pot rebutjar al costat d'un esglaó local perquè el volum de seguretat dels tipus exteriors és conservador.

**L'eina.** Cada tipus comprova el seu tipus d'eina: Facing, Profile Rough, Profile Finish, Chamfer, Taper i Multi-Pass fan servir una plaqueta de tornejat; Groove Rough, Groove Finish i Part, una fulla de ranurar; Threading, una plaqueta de roscar; Form, una galga de forma; Bore, una barra de mandrinar. Una eina equivocada es rebutja i el missatge n'indica el nom ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). El radi de la punta de la plaqueta, l'amplada de la fulla, l'amplada i l'angle de forma de la plaqueta de roscar, i l'amplada de banda i el radi de corona de la galga de forma es defineixen a l'eina, no a l'operació.

**L'eix del capçal.** El torn programa tots els diàmetres al voltant de l'eix Z global mitjançant el decalatge d'origen. Una peça l'eix de la qual està inclinat respecte de l'eix Z global, o desplaçat de l'origen, en més del que el postprocessador pot escriure es rebutja, abans de la generació i una altra vegada al postprocessador: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**Velocitat de tall i avanç per volta.** Una plaqueta de tornejat, una fulla de ranurar, una galga de forma o una barra de mandrinar poden indicar dades de tornejat a la pàgina de l'eina: **Surface speed** (m/min, ft/min en un document en polzades), **Feed per rev** (mm/rev) i el seu propi **Max rpm**. Si s'indiquen, tots els tipus de tornejat excepte Threading fan que el postprocessador escrigui velocitat de tall constant (G96); si no, escriu les rpm de l'eina (G97). Threading sempre funciona a rpm constants: una passada sincronitzada ho necessita. El suggeriment de la pestanya Feeds llegeix el diàmetre de gir del material en brut; un cop aplicat, estableix els avanços en mm/min que el postprocessador escriu com l'avanç per volta de la taula.

**El límit màxim de rpm.** Una estacada pot indicar les rpm màximes nominals del seu plat o de la seva pinça (la fila de subjecció de la peça a la pàgina Setups). La velocitat de tall constant queda limitada al més baix d'aquests valors: el de la màquina, el de l'eina i aquest límit. Una secció a rpm constants que el superi es rebutja al postprocessador, mai no es limita sense avisar: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**El portaeines.** El cos d'una eina muntada al torn es comprova en cada moviment contra el material en brut tal com és en aquell instant; només la zona de tall pot tocar el material.

**No al capçal de la peça.** Un postprocessador de torn fa girar la peça per als tipus de tornejat i per a un trepatge sobre l'eix del capçal. Un tipus de fresatge enviat a un postprocessador de torn es rebutja ("a <kind> operation would be posted on the work spindle
- ..."), tret que la seva trajectòria indiqui un angle C: això és treball amb eina motoritzada, amb l'eina girant i la peça subjectada en C.

## Facing (refrontat)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Vista lateral de passades radials que refronten l'extrem d'una barra en rotació.](../../../operation-paths.svg#Facing)

**Per a:** fer el refrontat de l'extrem de la barra en esquadra amb l'eix, penetrant per graons des de la part superior de la peça fins al pla de refrontat. Trieu-lo per netejar l'extrem abans de perfilar; un tipus de perfil torneja al llarg de la barra, no a través del seu extrem.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z del pla de refrontat | 25 per sobre de la part superior del material en brut / part superior del material en brut / part superior del model |
| Alçades | Profunditat de passada (penetració axial per graó) | 0.5 |
| Passades | Tolerància | 0.05 |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

La profunditat de passada ha de ser inferior al doble del radi de la punta de la plaqueta; altrament, quedaria la cresta entre graons.

**Rebuigs habituals:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"; "nothing to face - the facing plane stands at or above the top of both the part and its stock"; "the facing ladder would run ... stations - the stepdown is far too fine ...".

## Profile Rough (desbast de perfil)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Vista lateral de passades de desbast successives per fora d'un perfil tornejat.](../../../operation-paths.svg#ProfileRough)

**Per a:** fer el desbast del perfil exterior baixant per una escala de graons radials, deixant una capa fina per a una passada d'acabat. Trieu-lo abans de Profile Finish; trieu Multi-Pass per fer el desbast i l'acabat en una sola operació.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Alçades | Profunditat de passada (capa radial per graó) | 0.5 |
| Alçades | Sobregruix | 0.25 |
| Passades | Tolerància | 0.05 |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

L'eina penetra per un extrem de la finestra i surt lliscant per l'altre.

Profile Rough accepta una peça de revolució amb un con i espatlles en esquadra. Una generació que rebutjava un model així perquè les seves normals no compartien cap eix de rotació ara torna a ajustar el punt comú de les normals de les facetes dins de la tolerància de distància habitual, i fa servir el nou ajust només quan tots els contactes originals es mantenen dins d'aquesta tolerància. Les comprovacions de suport i de rebuig conserven els seus límits, i una peça amb un bony gran fora de l'eix es continua rebutjant, i el missatge n'indica el nom.

**Rebuigs habituals:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."; "nothing to turn - the height window holds no length of the bar"; "the roughing ladder holds no rung"; "the roughing ladder would run ... radial rungs - the stepdown is far too ...".

## Profile Finish (acabat de perfil)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Vista lateral d'una passada d'acabat al llarg d'un perfil tornejat.](../../../operation-paths.svg#ProfileFinish)

**Per a:** una sola passada de la punta de la plaqueta al llarg del perfil acabat. Trieu-lo després de Profile Rough (o quan la peça en brut ja s'hi acosta).

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Passades | Tolerància | 0.05 |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

No hi ha profunditat de passada: el patró és una sola passada.

**Rebuigs habituals:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"; "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## Groove Rough (desbast de ranura)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Vista lateral de penetracions successives de la fulla a l'ample d'una ranura.](../../../operation-paths.svg#GrooveRough)

**Per a:** obrir una ranura amb una fulla de ranurar, penetració a penetració, deixant una capa fina a les parets i al fons. Trieu-lo en lloc de Profile Rough quan el perfil tingui contrasortides (una ranura que una plaqueta amb punta no pot assolir); feu l'acabat amb Groove Finish.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Alçades | Profunditat de passada | 0.5 |
| Alçades | Sobregruix | 0.25 |
| Passades | Tolerància | 0.05 |
| Avanços | Avanç de penetració | 300 |

L'amplada de la fulla és l'amplada del solc de tall: la ranura es talla per centres al llarg de la finestra.

**Rebuigs habituals:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"; "a blade of width ... cuts no band ..."; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"; "grooving needs a positive stepdown"; "the center sweep would run more than ... passes - the blade is far too narrow for the window ...".

## Groove Finish (acabat de ranura)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Vista lateral de penetracions de la fulla fins al fons acabat de la ranura.](../../../operation-paths.svg#GrooveFinish)

**Per a:** una penetració per centre fins al fons de la ranura, sense deixar sobregruix. Trieu-lo després de Groove Rough.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Passades | Tolerància | 0.05 |
| Avanços | Avanç de penetració | 300 |

**Rebuigs habituals:** els rebuigs de finestra i de fulla de Groove Rough, i "nothing to groove - the height window holds no length of the bar".

## Part (tronçat)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Vista lateral d'una trajectòria de tronçat radial cap a l'eix de gir.](../../../operation-paths.svg#Part)

**Per a:** separar la peça acabada de la barra amb una fulla de ranurar, al pla de tronçat. L'escala baixa per tota l'altura de la barra i l'últim graó posa la punta sobre l'eix. Trieu-lo en darrer lloc.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z del pla de tronçat | 25 per sobre de la part superior del material en brut / part inferior del model |
| Alçades | Profunditat de passada (penetració radial per graó) | 0.5 |
| Passades | Tolerància | 0.05 |
| Passades | La peça és | Tros tallat |
| Passades | Sobregruix posterior | 0 |
| Avanços | Avanç de penetració | 300 |
| Alimentador de barres | Carregar la barra abans del tall / Avançament de la barra | desactivat / Topall de l'alimentador |
| Alimentador de barres | Descarregar la peça després del tall / Transferir al capçal secundari | desactivat / desactivat |
| Alimentador de barres | Marge del palpador | Desactivat |

**The part is** selecciona quin tros és la peça acabada. **Cut-off piece** conserva el tros tallat de l'extrem lliure. **Chuck piece** conserva el tros que queda al plat i talla un cap de l'extrem lliure. Tot el solc de tall queda al costat del retall respecte del pla de tronçat.

**Back stock** allunya tot el solc de tall del pla de tronçat. La peça conserva aquesta quantitat de material a la cara de l'extrem per a una passada posterior de refrontat. Amb zero, el flanc de la fulla queda sobre el pla.

La pestanya Bar feeder (alimentador de barra) no dona forma a cap trajectòria de l'eina: indica quins senyals emet el programa postprocessat al voltant del tall. **Transfer to sub-spindle** es rebutja a la comprovació prèvia del programa en una màquina que no declara cap segon capçal. Amb un **Probe budget**, el postprocessador genera un mesurament de la peça acabada i reté la sortida quan el material sobresurt per sobre del model més que aquest valor.

**Rebuigs habituals:** "nothing to part - the parting plane stands off the end of the bar" (no hi ha res a tronçar: el pla de tronçat queda fora de l'extrem de la barra); "nothing to part - the parting plane stands in the air past the bar's top" (no hi ha res a tronçar: el pla de tronçat queda en buit, més enllà de la part superior de la barra); "parting needs a positive stepdown" (el tronçat necessita una profunditat de passada positiva).

## Threading (roscatge)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vista de passades de roscatge helicoidals sincronitzades sobre una barra que gira.](../../../operation-paths.svg#Threading)

**Per a:** el roscatge amb una sola punta d'una rosca modelada (una secció en V de revolució) amb una plaqueta de roscar, en passades de profunditat creixent. Totes les passades avancen cap al plat.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Passades | Tolerància | 0.05 |
| Passades | Pas | 2 |
| Passades | Profunditat | 1.08 |
| Passades | Penetració | 0.4 |
| Passades | Sentit | A dretes |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

L'angle de la V prové de l'eina (el seu angle de forma), no de l'operació. Amb rosca a dretes, el postprocessador genera el codi amb M03; a esquerres, amb M04, amb la plaqueta muntada per a la rotació inversa. Threading es postprocessa amb rpm constants (G97).

**Repeat each depth**, desactivada per defecte a la pestanya Passes, repeteix cada passada de desbast amb la mateixa profunditat, el mateix flanc i la mateixa fase de l'hèlix. No repeteix les passades d'acabat ni les passades de repàs al fons de la rosca. La sortida G32/G33 inclou aquestes passades repetides; els cicles G76 de Fanuc i de Tormach PathPilot rebutgen l'opció perquè els seus cicles tallen cada profunditat de desbast una sola vegada.

Amb l'opció de postprocessador **G76** de Fanuc, l'excedent d'acabat i el nombre de passades de repàs descriuen les passades verificades. La rosca mètrica per defecte ara escriu `R0.4`, en lloc de `R0`, per evitar una passada addicional a tota la profunditat. G32 continua sent la sortida per defecte. G76 rebutja la penetració alterna, una rosca d'una sola passada o un angle de flanc duplicat diferent de 0, 29, 30, 55, 60 o 80 graus. També rebutja una seqüència de valors de paraula arrodonits que no pugui coincidir amb el nombre de passades verificat. Aquestes són comprovacions de programari; el comportament del G76 de Fanuc amb penetració pel flanc encara s'ha de provar en un control. Llegiu el programa i confirmeu el cicle del control abans de mecanitzar.

El nucli de càlcul de rosques rebutja un pas, una profunditat o una penetració que no siguin finits i positius, i un avanç o un avanç de penetració que no siguin finits, i indica pel seu nom quin és. No escriu moviments per a aquests valors.

**Rebuigs habituals:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (no hi ha res a roscar: a la finestra no hi ha cap vall per sota de la superfície de la barra; el roscatge talla una rosca MODELADA); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (una plaqueta d'aquesta amplada no s'ajusta al pas: la V és més ampla que la ranura que se li demana tallar); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (una rosca d'aquesta profunditat en una barra d'aquest radi de cresta passa més enllà de l'eix); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (la profunditat de la rosca queda dins de la seva tolerància i la vall no es pot distingir de la cresta: feu la rosca més profunda o reduïu la tolerància); "the bar's axis stands ... degrees off the spindle ..." (l'eix de la barra està desviat uns graus respecte del capçal); "the thread would run more than ... turns ..." (la rosca tindria més voltes que les indicades); "threading needs a positive pitch" (el roscatge necessita un pas positiu) (o profunditat, o penetració).

## Chamfer (xamfrà)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Vista lateral d'una passada de tornejat sobre un xamfrà modelat.](../../../operation-paths.svg#Chamfering)

**Per a:** resseguir, amb una plaqueta de tornejat i amb un angle indicat, un xamfrà que el model ja té. Trieu-lo en lloc de l'acabat de perfil (Profile Finish) per tallar per separat un sol con modelat, dins d'una finestra estreta.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Passades | Tolerància | 0.05 |
| Passades | Angle respecte del cilindre | 45° |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

**Rebuigs habituals:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (en aquesta finestra el model no és un xamfrà d'aquests graus: la seva superfície se separa del con definit en una posició; modeleu la cara o estrenyeu la finestra fins a ella); "a chamfer of ... degrees is a face - facing is its own kind" (un xamfrà d'aquests graus és una cara: el refrontat és un tipus propi); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (un xamfrà d'aquests graus és un cilindre: aquest tipus només admet un con).

## Taper (conicitat)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Vista lateral d'una passada de tornejat al llarg d'una conicitat modelada.](../../../operation-paths.svg#TaperTurning)

**Per a:** resseguir, amb una plaqueta de tornejat, una conicitat modelada entre dos diàmetres indicats.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Passades | Tolerància | 0.05 |
| Passades | Diàmetre inferior / Diàmetre superior | 20 / 16 |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

Els diàmetres són un compromís que el model ha de complir dins de la tolerància.

**Rebuigs habituals:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (el model no és el con definit: la seva superfície se separa de la línia de conicitat en una posició; feu el desbast de la barra a prop d'ella o afegiu el perfil del con al model); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (aquest diàmetre no és una mida vàlida: els extrems de la conicitat estan sobre l'eix o ...); "a taper that stands on the axis at both ends is a line, not a part ..." (una conicitat amb els dos extrems sobre l'eix és una línia, no una peça).

## Multi-Pass (multipassada)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Vista lateral de passades de desbast i d'acabat al llarg d'un perfil tornejat.](../../../operation-paths.svg#MultiPassTurning)

**Per a:** el desbast i l'acabat del perfil exterior en una sola operació: les passades esglaonades del desbast de perfil (Profile Rough) i, després, passades d'acabat que es reparteixen el sobregruix. Trieu-la en lloc de la parella formada pel desbast de perfil (Profile Rough) i l'acabat de perfil (Profile Finish) quan una sola eina fa totes dues coses.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Passades | Tolerància | 0.05 |
| Passades | Profunditat de passada | 0.5 |
| Passades | Sobregruix | 0.25 |
| Passades | Passades d'acabat | 3 |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

**Rebuigs habituals:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (un tornejat multipassada sense cap passada d'acabat deixa material sobrant sense tallar: l'acabat és qui defineix el perfil); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (tantes passades d'acabat són una seqüència de poliment, no un programa de tornejat: aquest tipus limita el nombre de passades esglaonades); els rebuigs de profunditat de passada i de sobregruix del desbast de perfil (Profile Rough).

## Form (forma)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Vista lateral d'una eina de forma que penetra en una ranura corbada.](../../../operation-paths.svg#FormTurning)

**Per a:** enfonsar una forma modelada (una ranura de revolució amb el fons corbat) amb una fulla de forma que té una corona rectificada que hi coincideix. Trieu-la en lloc del desbast de ranura (Groove Rough) quan el fons és un arc que la fulla porta rectificat.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Passades | Tolerància | 0.05 |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

No cal definir cap profunditat: la indica el model, i la corona prové de l'eina.

**Rebuigs habituals:** "nothing to form - no surface stands ... down from the bar in this window ..." (no hi ha res a conformar: en aquesta finestra no hi ha cap superfície per sota de la barra); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (una corona d'aquest radi no és cap arc: un fons pla correspon a una fulla ampla); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (una banda d'aquesta amplada està rectificada més enllà de l'abast de la seva pròpia corona: rectifiqueu-la més estreta o amb una corona menys profunda); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (la finestra conté més superfícies de forma de les que aquest nucli programa en una sola operació; dividiu la finestra); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (la corona que s'ajusta a la vall en una posició queda sobre l'eix o el travessa de forma passant: això és un forat, i els forats són feina de mandrinat).

## Bore (mandrinat)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Vista lateral d'una barra de mandrinar que ressegueix la paret d'un forat existent.](../../../operation-paths.svg#BoringTurning)

**Per a:** el tornejat de la paret interior d'un forat que la peça ja té, amb una barra de mandrinar que ressegueix la paret amb la punta. Trieu-lo per a un diàmetre interior que tingui el model; on el model és sòlid a l'eix, es rebutja, perquè el mandrinat no fa trepatge.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de seguretat / Z superior de la peça / Z inferior de la peça | 25 per sobre de la part superior del material en brut / part superior del model / part inferior del model |
| Passades | Tolerància | 0.05 |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

La mida que manté el mandrinat prové del radi de la punta de la barra, definit a l'eina.

**Rebuigs habituals:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (no hi ha res a mandrinar: a la finestra no hi ha cap forat obert; en una posició l'eix és metall sòlid, i el trepatge no és cosa d'aquesta operació); "the window's bottom stands within the nose's reach of the hole's floor ..." (la part inferior de la finestra queda a l'abast de la punta respecte del fons del forat); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (la part superior de la finestra queda a l'abast de la punta respecte d'un sostre; abaixeu la Z superior fins al valor indicat o més avall); "nothing to bore - the window holds no wall off the axis" (no hi ha res a mandrinar: la finestra no conté cap paret separada de l'eix).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
