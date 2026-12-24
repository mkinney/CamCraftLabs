+++
title = "Palpatge"
description = "L'operació de palpador: què troba, els seus paràmetres i valors per defecte, què escriu al programa i les proteccions al voltant de l'estilet."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència de **Probe**, al grup **Drilling** de la cinta [d'operacions](@/guide/operations/_index.md). Per a les pestanyes en si i què tria un clic, vegeu aquella pàgina; per saber què significa un rebuig en general, vegeu [Com llegir un rebuig](@/guide/reference/refusals.md).

Les longituds són en mm (polzades en un document en polzades) i els avanços en mm/min (in/min).

El blau mostra el recorregut de l'operació; el taronja discontinu mostra l'aproximació i la reculada; el gris mostra la peça. Aquests esquemes no són trajectòries NC generades i no tenen escala.

## Palpador

<!-- catalog:examples:start -->
**Casos d'exemple**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vista d'un palpador que s'acosta a una superfície, mesura i retrocedeix.](../../../operation-paths.svg#Probe)

**Per a què serveix:** mesurar la peça a la màquina amb un palpador de contacte muntat al capçal i, o bé definir un decalatge d'origen a partir del que troba, o bé comprovar la peça respecte al model. No fa cap tall i no elimina material en brut.

**L'eina.** Un palpador de contacte; qualsevol altra cosa es rebutja: "a probe operation mounts a touch probe, not a ..." (una operació de palpador munta un palpador de contacte, no una altra cosa). El diàmetre de la bola de l'estilet és el diàmetre de l'eina.

**Seleccions.** Un element de la pestanya Geometry inicia l'operació; la selecció escriu el mode, les direccions i el contacte previst, i un sol desfer ho reverteix tot:

- una cara plana: un contacte **Face** contra la seva normal exterior;
- una aresta recta: un contacte **Edge** a la cara lateral que hi ha a sota;
- una cantonada: un **Outside corner**, un contacte en X i un contacte en Y;
- una paret o una vora vertical i de contorn rodó: un **Bore centre** o un **Boss centre**.

El que el palpador no pot tocar de manera fiable es rebutja: "the picked face is not planar - a face touch needs a flat face" (la cara seleccionada no és plana: un contacte de cara necessita una cara plana); "the picked face looks down - the stylus only descends in Z; probe it from a side" (la cara seleccionada mira cap avall: l'estilet només baixa en Z; palpeu-la des d'un costat); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (la cara seleccionada està desviada dels eixos X, Y i Z: un palpador toca al llarg d'un eix); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (la paret seleccionada no és vertical, sinó un con, un arrodoniment o una paret inclinada: el centre d'un mandrinat o d'un ressalt es troba en una paret vertical de contorn rodó).

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Cerca | Cara (Aresta, Cantonada exterior, Centre de mandrinat, Centre de ressalt, Ressalt rectangular / nervi, Caixera rectangular / ranura) |
| Geometry | Direcció del contacte | -Z (una cantonada: direccions de contacte en X i en Y, +Y per a Y) |
| Geometry | Radi (mandrinat / ressalt) | 10 |
| Geometry | Longitud en X / Amplada en Y (rectangle) | 0 / 0 (0 omet aquell eix) |
| Geometry | Contacte previst X / Y / Z | 0, 0, 0 (la selecció el defineix) |
| Alçades | Alçada de seguretat (pla segur) | 25 per sobre de la part superior del material en brut |
| Passades | Distància lliure d'aproximació | 5 |
| Passades | Distància de palpatge | 1 |
| Passades | Retrocés | 1 |
| Passades | Profunditat per sota de l'aresta / Separació de la cantonada | 3 / 5 |
| Avanços | Avanç de cerca / Avanç de mesura | 300 / 30 |
| Màquina | Resultat | Fixa G54 (Informa i atura, Fixa de G54 a G59) |
| Màquina | Tolerància | 0.5 |

Cada contacte consta d'una cerca ràpida, un retrocés i un nou palpatge lent de mesura; un centre és la mitjana dels contactes en parets oposades. Un **ressalt rectangular** (o un nervi) es toca cap endins des de fora, amb dos contactes transversals en X i dos en Y; en una **caixera rectangular** (o una ranura) s'entra pel centre i es toca cap enfora. Una mida de 0 omet el seu eix, de manera que un nervi o una ranura es palpen només en un eix. Un rectangle també dona l'error de mida en cada eix palpat: la distància entre els dos dispars menys la distància nominal (la bola de l'estilet s'anul·la). Un valor positiu indica un element més gran. L'error de mida només s'informa; **Tolerance** s'aplica al centre. La **Probe distance** és un límit de cerca més enllà del contacte previst, no una destinació: el palpador s'atura allà on toca, i genera una alarma si abans d'arribar al límit no s'ha disparat.

**Què escriu.** El postprocessador escriu cada contacte com un moviment de palpatge (skip), el retrocés com un moviment incremental des d'on s'hagi disparat l'estilet, i els moviments entre contactes com a moviments protegits que s'aturen en cas d'un contacte inesperat. Després, el resultat: amb **Set G54..G59**, la posició trobada s'escriu en aquell decalatge d'origen; amb **Report and stop** no es fixa res. En tots dos casos, una posició trobada que s'allunyi del model més que **Tolerance** atura el programa amb un missatge, i un contacte que no troba res genera una alarma.

**Els valors que informa un programa Tormach (PathPilot).** Tots els valors són en la unitat del programa (polzades en un programa G20, mm en un programa G21). Cada valor té una línia `DEBUG` a la pantalla d'estat que indica la unitat; el programa no s'atura per això.

| Paràmetre | Cerca | Valor |
|---|---|---|
| `#190`, `#191` | tots els modes | la desviació de cada eix trobat, en l'ordre X, Y, Z: la posició trobada menys la posició prevista. Un mandrinat o un ressalt dona l'error del centre en X (`#190`) i en Y (`#191`) |
| `#192` | Centre de mandrinat, Centre de ressalt, un rectangle palpat en X i Y | l'error de diàmetre (o de mida) en X: el diàmetre mesurat entre els contactes en X menys el doble del **Radius**, o, per a un rectangle, la longitud mesurada menys **Length in X** |
| `#193` | Centre de mandrinat, Centre de ressalt, un rectangle palpat en X i Y | l'error de diàmetre (o de mida) en Y, igualment entre els contactes en Y |

Un error de diàmetre positiu indica un mandrinat o un ressalt més gran que la seva mida nominal. El diàmetre és la distància entre els dos dispars oposats més el diàmetre de la bola de l'estilet (mandrinat) o menys aquest diàmetre (ressalt). El diàmetre de la bola és el diàmetre de l'eina de palpatge (el palpador). L'error de diàmetre només s'informa: no se li aplica cap tolerància i mai no modifica cap decalatge d'origen. L'error de mida d'un rectangle és el mateix valor entre els seus dos contactes oposats, i la seva línia `DEBUG` també diu `DIA ERROR`. Un rectangle palpat només en un eix (un nervi o una ranura) té un sol eix trobat: la seva desviació és `#190` i el seu error de mida és `#191`.

Els postprocessadors de Fanuc, Haas, Sinumerik, Mazak, Doosan DNM i Tormach escriuen el palpatge. Els postprocessadors de Heidenhain i Carvera rebutgen el palpatge. Un script de postprocessador que no pot escriure un moviment de palpatge es rebutja amb un missatge que l'anomena ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused") (palpatge: aquest script de postprocessador no defineix onProbeMove; no pot escriure un moviment de palpatge (skip), de manera que l'operació de palpador es rebutja). El postprocessador de Tormach informa dels errors de mida d'un mandrinat, d'un ressalt i d'un rectangle. Els altres postprocessadors només fixen o comproven el centre.

**Les proteccions.**

- Cada moviment de l'estilet s'avalua respecte al model: una bola que s'acosta a la peça a menys del seu radi en qualsevol punt abans o després del contacte previst és un estilet forçat a través del material, es marca com un tall no desitjat dins de la peça i el postprocessador queda bloquejat. Si el cos del palpador està modelat, també s'avalua per damunt de l'estilet.
- Una distància de palpatge superior a 2 mm es marca ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)") (distància de palpatge en el moviment indicat: la cerca pot arribar a aquesta distància més enllà del contacte previst, per damunt de la sobrecursa que es considera segura per a un estilet; el postprocessador no queda bloquejat).

**Rebutjos habituals:** "the back-off must not exceed the approach clearance" (el retrocés no ha de superar la distància lliure d'aproximació); "probe feeds must be positive and the measuring feed no faster than the seek" (els avanços del palpador han de ser positius i l'avanç de mesura no ha de ser més ràpid que el de cerca); "an edge is probed along X or Y, not Z" (una aresta es palpa al llarg de X o de Y, no de Z); "a corner takes one X touch and one Y touch" (una cantonada requereix un contacte en X i un en Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (en un mandrinat d'aquest radi no hi caben la bola de l'estilet i el seu retrocés); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (un ressalt o una caixera rectangular necessita una mida en X o en Y; un zero omet un eix); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (en una caixera d'aquesta amplada en X no hi caben la bola de l'estilet i el seu retrocés); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (el pla segur en Z no queda prou per damunt de l'element palpat per deixar lloc a la bola de l'estilet i l'aproximació); "the probe tolerance must be positive" (la tolerància del palpador ha de ser positiva); "the work offset to set must be one of G54..G59" (el decalatge d'origen que s'ha de fixar ha de ser un dels del rang indicat).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
