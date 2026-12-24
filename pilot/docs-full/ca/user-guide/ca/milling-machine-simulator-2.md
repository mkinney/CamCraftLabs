> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Proves a Milling Machine Simulator 2

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

El joc Milling Machine Simulator 2 té una "Five-axis CNC mill" (fresadora CNC de cinc eixos): una fresadora horitzontal amb la configuració d'una Grob G550. CamCraft té un fitxer de descripció de la màquina per a aquesta i en genera els programes amb el postprocessador Fanuc. Aquesta guia explica com postprocessar un programa, com executar-lo al joc la primera vegada i què cal comprovar. Aquesta feina és la incidència #7522. Expliqueu-nos-hi què veieu.

CamCraft encara no s'ha provat amb el joc. Considereu que cada programa no està provat fins que hàgiu executat el kit de tall en buit que s'explica més avall.

## La màquina

- **Fitxer de màquina:** `Horizontal 5-axis A/B (G550-style, MMS2)` a la biblioteca de màquines (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Eixos:** el capçal és horitzontal, al llarg de Z. X és horitzontal i Y va cap amunt. La taula va sobre un braç basculant (A, al voltant de X, de -45 a +225 deg). La taula giratòria (B) va muntada sobre el braç i gira sense límit.
- **En A0 B0 la taula mira cap amunt.** Llavors B gira al voltant de la línia vertical (Y). En A90 la cara de la taula mira cap al capçal.
- **Recorreguts:** X 510, Y 825, Z 1350 mm (els números que mostra el joc).
- **Control:** codi G d'estil Fanuc amb control del punt central de l'eina en 5 eixos (`G43.4`). El programa indica la punta de l'eina en el decalatge d'origen, i el control gira A i B i mou X, Y i Z de manera que la punta es mantingui sobre la trajectòria. El joc fixa el decalatge d'origen en A0 B0.

Els valors que no es coneixen estan marcats com a EXAMPLE al fitxer de màquina, o bé no s'indiquen (vegeu «Preguntes obertes»).

## Preparar la tasca a CamCraft

1. **Màquina:** seleccioneu `Horizontal 5-axis A/B (G550-style, MMS2)` per a l'estacada. El seu postprocessador és `Fanuc`.
2. **Opció del postprocessador:** a les opcions del postprocessador Fanuc (grup "Behavior"), poseu **Tool offset words** a **Mounted tool**. El joc agafa la longitud i el radi de l'eina que hi ha al capçal, de manera que el postprocessador escriu `G43`, `G43.4` i `G41`/`G42` sense cap paraula `H` ni `D`. Amb aquesta opció, el postprocessador rebutja la compensació de desgast: el joc aplica el radi complet de l'eina. Des de la línia d'ordres: `--option toolOffsetWords=mounted`.
3. **Decalatge d'origen (WCS):** les X, Y i Z del programa han de ser les del joc en A0 B0. Gireu el WCS de l'estacada de manera que:
   - l'eix X del WCS vagi al llarg de l'eix X de la màquina (d'esquerra a dreta mirant la taula de cara);
   - l'eix Y del WCS apunti cap amunt, sortint de la cara de la taula (per a una peça modelada amb Z cap amunt, l'eix Y del WCS és el +Z del model);
   - l'eix Z del WCS apunti des de la peça cap al capçal (horitzontal).

   Comproveu el tríedre del WCS a la finestra gràfica abans d'executar el postprocessador. Llavors s'arriba a la cara superior d'una peça en A90. Una operació de 3 eixos en A0 B0 fa el tall a la cara de la peça que mira cap al capçal.
4. **Origen:** quan pugueu, poseu l'origen del WCS sobre l'eix B (el centre de la taula giratòria), per exemple al centre de la cara superior del material en brut. La comprovació d'indexació del mateix CamCraft suposa que les línies A i B passen per l'origen. La sortida `G43.4` no en depèn: el joc manté la punta respecte del decalatge d'origen que fixeu.

## Postprocessador

Executeu el postprocessador com és habitual i deseu el programa com a fitxer `.nc`. El programa:

- comença amb `%` i un número `O`, i escriu `G21` (mm);
- activa `G43.4` abans del primer moviment inclinat, i escriu A i B als blocs `G00`/`G01`; l'avanç és en mm/min (`G94`);
- escriu els angles A i B de la màquina (A positiu gira la cara de la taula cap al capçal, vegeu «Preguntes obertes»);
- deixa que B passi de 360 deg: B pren el camí més curt des de l'últim angle, de manera que una passada que travessa B 180 continua fins a 190, no torna a -170;
- entre operacions, aixeca Z amb `G91 G28 Z0` i torna A i B a zero. Si en aquest punt B és a 270 o 360, torna enrere aquest mateix angle amb Z aixecada.

El postprocessador de CamCraft rebutja els casos següents, i indica el nom de cadascun:

- un angle A fora de -45..225 deg;
- un tall que faria girar A o B molt més del que canvia el seu eix de l'eina. Això passa a prop de A90, on B no té sentit: si una trajectòria passa per sobre de la línia central de la taula amb l'eina alineada amb aquesta línia, B hi ha de fer mitja volta. Dividiu la trajectòria o inclineu l'eina perquè s'allunyi de la vertical;
- un cicle fix inclinat (`G81`-`G89` amb `G43.4`).

## Carregar-lo al joc

Copieu el fitxer `.nc` a la carpeta d'on el joc llegeix els programes i obriu-lo a la fresadora de cinc eixos. El joc mostra els blocs a la seva pantalla.

## La primera prova segura: el kit de tall en buit

Feu servir primer els programes de `docs/tester-kits/horizontal-ab-5axis-mms2/`. Mantenen la punta com a mínim a 10 mm d'un cub de 100 mm i no fan mai cap tall. Llegiu el README d'aquesta carpeta per saber què fa cada programa.

1. Poseu un cub de 100 mm sobre la taula, centrat sobre l'eix B. Feu servir una eina de 10 mm de diàmetre i 80 mm de longitud com a màxim.
2. En A0 B0, fixeu G54 al centre de la cara superior del cub. **Per a la primera execució, fixeu la Y de G54 100 mm més amunt que la cara.** Així tot s'executa 100 mm per sobre del cub.
3. Executeu `indexed_faces.nc` en **single block** amb un **low feed and rapid override** (regulació baixa de l'avanç i de l'avanç ràpid), si el joc els té. Observeu cada bloc abans d'iniciar el següent.
4. Quan la primera execució vagi bé, torneu a posar la Y de G54 sobre la cara i torneu-lo a executar. Després executeu `tcp_cone.nc` de la mateixa manera.

## Què cal comprovar

- **El programa es carrega.** Digueu-nos si el joc rebutja `%`, la línia `O0001`, `G43 Z200.` sense `H` o qualsevol altre bloc. Indiqueu la línia.
- **Sentit de +A.** Al primer bloc `A90.`, la cara de la taula ha de girar cap al capçal. Si se n'allunya, atureu-vos: el signe de A del fitxer de màquina és erroni per al joc.
- **Sentit de +B.** A `indexed_faces.nc`, el bloc `B90.` porta cap al capçal la cara del cub que era a +X (en A0 B0). Si hi arriba la cara -X, el signe de B és erroni.
- **Control del punt central de l'eina.** A `tcp_cone.nc`, la punta s'ha de mantenir en un punt mentre A i B giren. A `indexed_faces.nc`, els quatre quadrats per sobre de la cara superior (B0, B90, B180, B-90) han de quedar al mateix lloc del cub.
- **B continua endavant.** B puja fins a 270 als costats i fins a 360 al con. No ha de tornar enrere a 180.
- **Cap col·lisió.** CamCraft només ha comprovat el cos de l'eina contra el cub. No coneix la forma del braç basculant, de la taula ni de la carcassa del capçal. Vigileu-los quan A s'inclina cap a -45 i cap a 90.

## Què no comprova CamCraft aquí

- `camcraft-sim` no pot llegir programes amb paraules A i B, de manera que la simulació del material en brut no s'hi executa. Les proves del kit de verificació comproven el cos de l'eina contra el cub amb el seu propi model.
- La comprovació de màquina de CamCraft avalua el recorregut de A, la branca articular de cada moviment, i X, Y i Z tal com les indica el programa (la punta en el decalatge d'origen). No avalua les posicions de les corredores amb `G43.4`: el joc converteix la punta en posicions de les corredores, i CamCraft no sap on són els centres dels eixos rotatius. Un programa que supera la comprovació encara pot arribar a un límit d'una corredora al joc.

## Preguntes obertes

Responeu-les a #7522. Cada resposta canvia el fitxer de màquina, i algunes canvien el programa.

1. On és la línia de l'eix A respecte del zero màquina, i on és el centre de la taula B? A quina alçada per sobre del centre de B és la part superior de la taula?
2. En quin sentit gira la taula per a +A i per a +B?
3. Quines són les velocitats d'avanç ràpid i l'avanç màxim de X, Y, Z (mm/min) i de A i B (deg/min)?
4. On es fa el canvi d'eina? On és Z0 màquina: és la posició de reculada, allunyada de la taula?
5. El joc rebutja o ignora una paraula `H` a `G43`/`G43.4` i una paraula `D` a `G41`/`G42`?
6. La visualització de B torna a començar a 360 deg, o conserva un valor de diverses voltes (per exemple 720)?
7. Quina és la velocitat de gir màxima del capçal, i quantes posicions d'eina té el magatzem?
8. El joc accepta `%` i la línia del número `O` al començament del programa?

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
