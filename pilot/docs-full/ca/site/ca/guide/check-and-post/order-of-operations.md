+++
title = "Ordre de les operacions"
description = "Com seqüenciar les operacions d'una tasca i com CamCraft us ajuda a comprovar-ne l'ordre."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

L'ordre d'un programa és una decisió de mecanització i és una de les habilitats principals en CAM. Les mateixes operacions en un ordre diferent poden fer el tall més ràpid, subjectar millor, deixar un acabat més fi o trencar una eina. CamCraft passa les operacions pel postprocessador en l'ordre en què les mostra el navegador, per tant l'ordre que trieu és l'ordre que executa la màquina.

## Principis i per què

- **Primer el refrontat.** El refrontat crea una referència plana i una Z coneguda. Totes les fondàries posteriors es mesuren des d'una superfície que heu tallat, no des d'un tall de serra basta.
- **Desbast abans de l'acabat.** El desbast elimina la major part del material i deixa un excedent uniforme. Després, la passada d'acabat fa un tall amb una càrrega lleugera i constant, cosa que manté estables la flexió i el desgast de l'eina, i uniforme la superfície.
- **Talls forts mentre la peça és rígida.** Elimineu el gruix del material mentre el material en brut encara és un bloc sòlid. Les parets primes, els nervis alts i els ressalts petits van al final, perquè un cop queden aïllats es flexionen, vibren i es poden moure durant el tall.
- **Primer les eines grans, després les petites per al que han deixat.** Una fresa gran buida de pressa, però no pot entrar a les cantonades estretes. Després, una de més petita neteja només el que queda, de manera que passa poc temps tallant i es desgasta menys.
- **Forats per etapes.** Primer puntegeu o centreu perquè la broca comenci ben centrada, després feu el trepatge i després escarieu, feu el mandrinat o rosqueu amb mascle de roscar o amb fresa de roscar. Que convingui trepar abans o després d'una caixera al mateix lloc depèn de l'evacuació de l'encenall i de la sortida de la broca: si trepeu primer, la fresa de la caixera té un forat d'inici; si trepeu després, la broca troba un fons pla en lloc d'un d'interromput.
- **Els xamfrans i el desbarbat, al final.** Mateu una aresta només quan les cares que la formen estiguin acabades; si no, la passada següent deixa una rebava nova o elimina el xamfrà.
- **Canvis d'eina o agrupació per elements.** Fer juntes totes les operacions d'una eina estalvia canvis d'eina. Fer juntes totes les operacions d'un element pot estalviar reposicionaments i manté pròxims en el temps el desbast i l'acabat de l'element. Cap de les dues opcions no guanya sempre: preferiu menys canvis, tret que la peça es mogui o es refredi entre les passades que han de coincidir.
- **Agrupeu per estacada.** Feu a la primera estacada tot el que la segona necessiti per subjectar i situar la peça: una cara de referència neta, un cantell escairat, un mandrinat de posicionament. Vegeu [Estacades](@/guide/set-up/setups.md).
- **Tornejat.** Feu el refrontat de l'extrem, el desbast de l'exterior, l'acabat de l'exterior, les ranures i la rosca, i després separeu la peça de la barra amb el tall de tronçament. Feu el treball interior (trepatge i mandrinatge) abans que la peça quedi debilitada per ranures fondes o per una volada llarga.
- **Multieix.** Agrupeu les passades que comparteixen un angle d'inclinació o d'indexació, i ordeneu les indexacions de manera que l'eix rotatiu es desplaci tan poc com sigui possible.

Això són costums, no lleis. Una peça prima i llarga pot sortir millor si s'acaba a la meitat del programa per mantenir-la rígida, i pot ser que un material tou no necessiti cap acabat separat. Trieu segons la peça que teniu al davant.

## Com CamCraft ajuda amb l'ordre

### Canvi d'ordre

Arrossegueu una operació al navegador per moure-la, o crideu l'eina MCP `reorder_operation` per moure'n una abans o després d'una altra operació de la mateixa estacada. Totes dues fan la mateixa ordre reversible, de manera que un sol desfer reverteix el moviment. Moure una operació a una estacada diferent es rebutja: l'operació pertany a una sola estacada, per tant creeu-la allà.

L'ordre es desa amb el projecte i és l'únic ordre del programa. El postprocessament el llegeix, i també la simulació i el material restant, de manera que el que veieu al navegador és el que es postprocessa i se simula. Vegeu [Postprocessament](@/guide/check-and-post/posting.md).

### Les operacions posteriors veuen les anteriors

Per als tipus d'operació en si, vegeu [Operacions](@/guide/operations/_index.md).

CamCraft va fent els talls al material en brut seguint l'ordre del programa, de manera que una operació veu el material que han deixat les anteriors:

- **3D Pocket** té una opció **Rest roughing**: una escala de tancament que fa el tall del que les passades per nivells han deixat sense tallar, amb la meitat del pas.
- Les comprovacions d'abast i de portaeines de **Drill** llegeixen la superfície que deixen les operacions anteriors de l'estacada. Un trepatge posterior a una caixera s'avalua respecte del fons de la caixera, no de la part superior original del material en brut.
- Una estacada nova pot agafar el seu material en brut del que deixa l'estacada anterior, de manera que la verificació, el mecanitzat del material restant i les comprovacions d'utillatge d'aquella estacada veuen la peça mecanitzada. Vegeu [Passar el material en brut a l'estacada següent](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Per això, moure una operació pot canviar el que fa una altra. Després de canviar l'ordre, regenereu les operacions posteriors i comproveu el resultat.

### Rebutjos que depenen de l'ordre

CamCraft prefereix rebutjar abans que fer el tall d'un programa dolent (vegeu [Llegir un rebuig](@/guide/reference/refusals.md)). Alguns rebutjos deriven de l'ordre, perquè avaluen l'eina respecte del material que hi ha en aquell punt:

- Una broca amb un canal que no arriba al fons del forat es rebutja amb un missatge com ara "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (el canal de l'eina no arriba prou avall; més enllà, el mànec entra amb l'avanç en material en brut sense mecanitzar, una col·lisió). Com que la comprovació llegeix el material en brut que deixen les operacions anteriors, moure el trepatge després d'una caixera que ha abaixat la superfície pot fer desaparèixer el rebuig, i moure'l abans de la caixera pot fer-lo tornar.
- Un mànec o un portaeines que queda en buit, perquè una operació anterior de l'estacada ha retirat el material d'aquell lloc, no es rebutja. CamCraft torna a comprovar cada rebuig per mànec o portaeines amb el material que les operacions anteriors han deixat, tal com fa amb els moviments ràpids i les penetracions. El rebuig es manté en un moviment ràpid, en un moviment inclinat i en el primer moviment d'un cicle, i sempre que no es pugui llegir el material anterior. Un portaeines sobre material que encara hi és es continua rebutjant.
- Un mascle de roscar s'avalua al nucli de la rosca. Un mascle amb un pas massa gran per deixar nucli es rebutja amb un missatge que l'anomena ("tap leaves no thread core": el mascle no deixa nucli de rosca).

L'ordre també s'avalua. Un mascle de roscar o una fresa de roscar es comprova contra el material en brut que deixa la part del programa que el precedeix: un forat que cap operació anterior de l'estacada no ha obert prou fondo es rebutja amb un missatge que l'identifica ("the hole at (x, y) is not drilled yet": el forat encara no està trepat). Ordeneu primer el punteig, després el trepatge i després el roscat amb fresa o amb mascle per fer la rosca, i feu servir la simulació per confirmar-ho.

Un forat passant pot sortir a l'aire lliure per sota de la peça. Quan la broca ha travessat una orella fins a un buit, com ara l'espai entre les dues orelles d'una forquilla o l'aire sota un voladís, el mascle de roscar o la fresa de roscar pot baixar dins d'aquest buit. La comprovació llegeix el material que les operacions anteriors han deixat realment sobre el forat, no només la superfície superior. El material en brut que cap broca no ha obert es continua rebutjant.

### La simulació com a comprovació

Avanceu pas a pas amb **Simulate** en l'ordre del programa abans de postprocessar, i feu servir **Deviate** per veure on queda material o on el programa ha fet un tall dins la peça. Sovint és aquí on es veu primer un ordre equivocat: una eina que talla en buit, una passada d'acabat que troba un esglaó gruixut, una broca que entra en material en brut sense mecanitzar.

## Un exemple pràctic

Una placa petita, de 80 x 50 x 20 mm, amb una caixera, quatre forats passants i una aresta exterior amb xamfrà. Un primer esborrany, en l'ordre en què es van crear les operacions:

| # | Operació | Eina |
|---|---|---|
| 1 | Xamfrà de l'aresta exterior | Fresa de 90 graus per fer xamfrans |
| 2 | Caixera (acabat, profunditat total) | Fresa cilíndrica de 6 mm |
| 3 | Trepatge de quatre forats | Broca de 8 mm |
| 4 | Planejat de la cara superior | Fresa de planejar de 50 mm |
| 5 | Caixera (desbast) | Fresa cilíndrica de 12 mm |

Després de reordenar-les amb el navegador (o amb `reorder_operation`):

| # | Operació | Eina |
|---|---|---|
| 1 | Planejat de la cara superior | Fresa de planejar de 50 mm |
| 2 | Caixera (desbast) | Fresa cilíndrica de 12 mm |
| 3 | Caixera (acabat) | Fresa cilíndrica de 6 mm |
| 4 | Trepatge de quatre forats | Broca de 8 mm |
| 5 | Xamfrà de l'aresta exterior | Fresa de 90 graus per fer xamfrans |

Per què el segon ordre és millor:

- El planejat passa al principi, de manera que totes les profunditats posteriors es mesuren des de la cara superior obtinguda amb el tall.
- La caixera es divideix en un desbast i, després, un acabat. La fresa gran fa el gruix de la feina i la petita només repassa i fa l'acabat, en lloc que la fresa petita ho faci tot.
- Els forats van després de la caixera, de manera que la broca no queda interrompuda per una paret de caixera en desbast i la seva llargada útil es comprova contra la superfície que hi ha en aquell moment.
- El xamfrà va l'últim, després d'haver acabat les arestes de la cara superior i de la caixera que trenca, de manera que cap passada posterior no hi deixi rebava.
- Les eines grans treballen primer, i l'acabat delicat es fa al final.

Per passar de la primera llista a la segona, moveu "Planejat de la cara superior" i la caixera de desbast a dalt de tot, després la caixera d'acabat i el trepatge, i "Xamfrà de l'aresta exterior" al final. Després, simuleu i comproveu el resultat abans de postprocessar.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
