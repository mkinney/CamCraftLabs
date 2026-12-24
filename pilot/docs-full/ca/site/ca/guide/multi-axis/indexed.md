+++
title = "Treball indexat: 3+1 i 3+2"
description = "Gireu l'eix rotatiu a un angle fix i després talleu amb operacions ordinàries de 3 eixos."
weight = 2
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

El treball indexat manté els eixos rotatius quiets mentre l'eina talla. L'eina o la peça es manté en una sola orientació durant tota l'operació, de manera que el tall en si és un treball ordinari de 3 eixos. Feu-lo servir per a diverses cares d'una peça en una sola estacada, per arribar a una cara inclinada i per fer servir eines més curtes en elements profunds.

CamCraft té un sol control per a tots dos tipus: el grup **Tilted plane (3+2)** d'una operació plana. No és un mode de màquina a part.

## Configuració

1. Munteu un fitxer de màquina amb l'eix rotatiu que necessiteu (vegeu la [llista de fitxers inclosos](@/guide/multi-axis/_index.md)).
2. Afegiu una operació plana. Aquestes admeten la inclinació: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer i Circular. El trepatge, les operacions 3D i multieix, el tornejat, Trochoidal Slot, Probe i Plasma no en tenen.
3. A les seves propietats, marqueu **Tilted plane (3+2)**. Definiu **Tool axis A** i **Tool axis B** (graus) i les coordenades X, Y i Z de **Plane origin** (el punt on s'ancora el pla de tall, en mm de l'espai global). En crear l'ordre, A està limitat a -90..90 i B a -180..180; qualsevol altre valor es rebutja. C es deixa a la màquina.
4. Tots els moviments de l'operació mantenen aquesta única orientació. Les seleccions, els desplaçaments i els límits de l'operació es llegeixen en el pla inclinat, amb les X i Y pròpies del pla.

Cada operació té la seva pròpia inclinació, de manera que una estacada pot contenir diversos girs a angle fix: definiu una inclinació diferent a cada operació. Canviar la inclinació és una edició ordinària d'un paràmetre, que es pot desfer.

**3+1** és una inclinació amb A definit i B a zero en una màquina amb una sola taula A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** defineix tant A com B en una màquina amb dos eixos rotatius (`tilthead.mch`).

## El decalatge d'origen a cada gir indexat

En una màquina amb taula rotativa, el decalatge d'origen se situa en el sistema de referència de l'estacada, i el postprocessador indexat gira la taula al voltant de la línia central de l'eix rotatiu. `tormach.cps` i `haas.cps` escriuen la seva trajectòria inclinada en el sistema de referència indexat, de manera que Y0 i Z0 del decalatge d'origen han de ser sobre la línia central de A; tots dos ho indiquen en una nota al primer gir. La comprovació de l'escombrada del gir parteix de la mateixa suposició: l'origen del WCS és sobre la línia de l'eix rotatiu. Una estacada amb l'origen del WCS en un altre lloc (una primera cara amb el zero peça a la part superior del material en brut) indica a quina distància és l'origen respecte del pivot, i la comprovació mesura des d'allà ([Escombrada del gir](@/guide/multi-axis/checks.md#index-swing)).

La manera com s'escriu un gir indexat depèn del postprocessador:

- `tormach.cps` escriu només A, com a `G0 A..` després d'una reculada a la Z segura de la màquina, a l'inici d'una secció. En una cara indexada no escriu cap paraula A en un moviment de tall. Rebutja una inclinació B o C, un A que superi el recorregut indicat, un arc sota una inclinació (una trajectòria inclinada es fa amb cordes), un moviment que giri A i que no sigui un `G0` / `G1` recte, i una inclinació en una màquina sense cap A al voltant de X. Un A que gira dins d'una operació s'escriu en `G93` (vegeu [4 eixos continus](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` escriu A de la mateixa manera, com a `G53 G0 Z` fins a la Z segura de la màquina i després `G0 A..` sol, a l'inici d'una secció, amb `M11` abans i `M10` després quan l'opció **Use rotary brake codes** està activada. Torna A a 0 al final del programa. Rebutja una inclinació B o C, un A que superi el recorregut indicat, un arc, un cicle fix o un moviment de palpador sobre un A indexat o un d'aquests que giri A, un A que giri dins d'una operació en una màquina que no indica cap velocitat per a A, i una inclinació en una màquina sense cap A al voltant de X. Un A que gira dins d'una operació s'escriu en `G93` (vegeu [4 eixos continus](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` i `doosan-dnm.cps` amb `machine.rtcp` a true activen `G43.4` i escriuen els angles (vegeu [Màquines, cinemàtica i TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` admet el treball indexat AC taula-taula amb dades de pivot mesurades. Rebutja el moviment rotatiu simultani. Feu servir la taula basculant d'exemple només després de substituir les seves cotes inventades per valors mesurats.
- Els altres postprocessadors rebutgen la inclinació.

## Un DXF en una estacada 3+2

Quan una segona estacada agafa el material en brut del model i el gira amb una alineació de peça (per exemple, A -90), l'antiga cara superior del material en brut queda de costat. `import_dxf` en aquesta estacada col·loca el perfil sobre el pla superior propi de l'estacada: l'alçada és la Z més alta del material en brut girat en el sistema de referència de l'estacada, que és la part superior del material en brut que mostra `get_job`. El pla ha de ser pla en el sistema de referència de l'estacada, de manera que el gir és només al voltant de Z. L'origen XY i el gir al voltant de Z són els del material en brut abans de l'alineació, de manera que l'alineació no mou el perfil. Un material en brut de model que està inclinat sense cap alineació que expliqui la inclinació, i un material en brut sense una part superior finita, es rebutgen, i el missatge els anomena. `import_svg`, `insert_text` i `insert_outline_text` indiquen el mateix motiu quan el material en brut no té cap part superior plana. Un material en brut dret i qualsevol estacada simple de 3 eixos conserven la seva col·locació.

## Què es comprova

- La comprovació de la màquina al postprocessador: una inclinació en una màquina que no indica cap eix rotatiu basculant, un angle fora del recorregut d'un eix rotatiu i una orientació que l'únic eix rotatiu de la màquina no pot assolir s'anomenen un per un i bloquegen el postprocessador.
- La compensació de l'eina al control numèric no s'aplica a un 2D Contour inclinat: trieu **In computer**.
- El mànec de l'eina i el portaeines respecte de la peça i els utillatges al llarg dels moviments inclinats.
- L'escombrada del gir: vegeu [Comprovacions](@/guide/multi-axis/checks.md).

![Exemple insegur de refrontat indexat a CamCraft amb avisos de tall no desitjat dins d'una peça rectangular](../../../images/guide/op-indexed-3plus2.png)

**Exemple insegur. No el passeu pel postprocessador ni el mecanitzeu.** La captura de pantalla mostra una trajectòria anterior de `Indexed Face1` a `examples/guide-multiaxis.camproj`. Mostra **30 avisos de tall no desitjat dins de la peça** on l'eina envaeix la superfície d'acabat protegida i **1 avís de primer desplaçament ràpid massa baix**. Després d'un canvi d'eina, el primer desplaçament ràpid pot travessar qualsevol punt del material en brut. A la captura de pantalla, la cantonada més alta és a 11.114 mm de l'origen del pla, mesurats al llarg de l'eix de l'eina inclinat, i l'alçada de seguretat és de només 10 mm al llarg d'aquest eix.

L'operació desada ara defineix l'alçada de seguretat a 34 mm i Top Z a 30 mm, amb una profunditat de passada de 1.5 mm. En la referència d'alçada de l'operació, la cantonada més alta del material en brut és a 31.114 mm. El primer tall arrenca com a màxim 1.114 mm de material en brut, i l'alçada de seguretat és per sobre d'aquesta cantonada. La trajectòria regenerada encara té **51 avisos de tall no desitjat dins de la peça** on travessa la superfície d'acabat protegida. El postprocessador rebutja el projecte mentre aquests avisos hi siguin.

Per a una estacada de mecanització, definiu l'alçada de seguretat per sobre del material en brut i de tots els utillatges. Alineeu el pla inclinat i el seu origen amb la cara prevista, i després corregiu la profunditat de tall i el límit de tall perquè l'eina no toqui el model acabat protegit. Regenereu la trajectòria de l'eina i comproveu que no hi hagi avisos de tall no desitjat ni de col·lisió abans d'executar el postprocessador o de mecanitzar. Un programa amb orientació inclinada que la simulació del material en brut indica com a "not judged" (no avaluat) no ha superat cap comprovació de seguretat. Vegeu [Comprovacions](@/guide/multi-axis/checks.md).

## Recepta: un bloc de tres cares, 3+1

En una màquina amb taula A (per exemple, el fitxer Tormach microARC 4).

1. Fixeu el bloc a l'eix rotatiu i situeu el decalatge d'origen a la seva línia central.
2. Operació 1: 2D Pocket o Face a la cara superior, sense inclinació (A0).
3. Operació 2: copieu-la, marqueu **Tilted plane (3+2)**, A = 90, B = 0, i definiu Plane origin al punt d'aquella cara.
4. Operació 3: el mateix amb A = -90.
5. Executeu cada operació i després el postprocessador.

En una taula d'un sol eix A, aquest control de pla inclinat arriba a angles A de -90 a 90 graus. Per arribar a la cara oposada, feu servir una segona estacada amb l'alineació de peça **Flip over X**. En aquesta estacada alineada, feu servir operacions planes sense pla inclinat; la combinació de l'alineació de l'estacada amb un pla inclinat es rebutja.

## Recepta: un forat en angle, 3+2

L'operació de trepatge de CamCraft no admet inclinació, per això un forat que no és vertical es talla com un cercle: en una màquina amb capçal inclinable, afegiu una operació **Circular** (una caixera circular al voltant d'un centre i un radi indicats), marqueu **Tilted plane (3+2)**, definiu A i B de manera que l'eix de l'eina segueixi el forat, situeu l'origen del pla al punt d'entrada del forat i definiu la profunditat. El cicle de trepatge en angle no està implementat.

## No implementat

- Cicles de trepatge inclinats.
- Avaluar un programa inclinat en la simulació del material en brut: d'un programa amb postura s'informa expressament que és "not judged" (no avaluat), en lloc d'avaluar-lo com si l'eina estigués vertical. Les comprovacions d'abast i de mànec anteriors continuen executant-se.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
