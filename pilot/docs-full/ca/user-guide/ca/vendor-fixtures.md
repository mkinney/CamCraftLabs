> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Ús d'un utillatge o d'una mordassa en STEP d'un proveïdor

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Els proveïdors de plaques amb forats per a utillatges, de plaques base muntades sobre la taula i de mordasses modulars publiquen models STEP dels seus productes. Aquesta pàgina explica com portar-ne un a CamCraft com a utillatge, girar-lo a l'orientació correcta, col·locar-lo a la màquina i desar-lo a la biblioteca d'utillatges. Les etiquetes següents són les que mostra l'aplicació.

## 1. Obriu el model: unitats i escala

1. Trieu **File > Model** (Ctrl+O) i seleccioneu el fitxer `.step` (o `.stp`).
2. Un fitxer STEP que declara polzades es llegeix en polzades i es mostra en mil·límetres. Comproveu una cota coneguda amb el plànol del proveïdor (per exemple, la longitud total d'una placa). Si difereix en 25.4 vegades, la unitat del fitxer no és la que diu el plànol; demaneu al proveïdor un model mètric o corregit abans de continuar.
3. La pàgina **Post** de l'estacada té una opció **Program units**, **Millimeters** o **Inches**. Canvia com es mostren i s'escriuen els números, i la unitat del programa generat pel postprocessador. El model en si sempre es desa en mil·límetres.
4. Un conjunt STEP que mou, gira o repeteix una peça mitjançant les seves ocurrències es rebutja, i el missatge indica el nom del cos. CamCraft encara no aplica les col·locacions de conjunt (#6707). Abans de #6707, una peça així s'importava en un lloc equivocat, o només se n'importava una còpia. Demaneu al proveïdor el model com una sola peça, o exporteu-lo des d'un programa de CAD com una sola peça sense l'estructura de conjunt.

## 2. Orienteu-lo perquè s'assenti a la taula

El model s'ha d'assentar amb la cara de muntatge cap avall, sobre la taula de la màquina.

1. Seleccioneu el model importat a l'arbre del navegador per obrir la seva pàgina **Model**. Els botons **Turn X+ / X- / Y+ / Y- / Z+ / Z-** giren el model un quart de volta al voltant dels eixos globals i s'apliquen immediatament.
2. Per a qualsevol altre angle, escriviu **Tilt about X (roll)**, **Tilt about Y (pitch)** i **Turn about Z (yaw)** en graus (i **X**, **Y**, **Z** per moure'l), i després premeu **Apply**. Cada canvi és un sol pas de desfer. (Els controls de gir i **Align WCS (3-2-1)** de **Setup > Origin** mouen el sistema de coordenades de treball de l'estacada, no el model. No els feu servir per posar dret un utillatge.)
3. Mireu el model des de dalt abans de continuar: la peça ha d'estar tal com s'assentarà a la màquina.

## 3. Marqueu-lo com a utillatge

1. A l'arbre del navegador, obriu el menú del model i trieu **Use as fixture** (o **Stop using as fixture** per desfer-ho).
2. En un utillatge es comproven les col·lisions amb les trajectòries de l'eina. No es mecanitza: CamCraft rebutja una operació la font de la qual sigui un utillatge.
3. Per afegir un utillatge directament des d'un fitxer, obriu el node **Fixtures** de l'estacada i trieu **Import fixture…**.

## 4. Col·loqueu-lo a la màquina

1. Obriu **Setup > Setups**, busqueu l'utillatge a la secció **Fixtures** i trieu **Locate part…** a la seva fila.
2. Trieu d'una a tres relacions de posició: una cara o un vèrtex de la peça, i després la cara o el vèrtex de l'utillatge on s'assenta. Les relacions habituals són un fons, una galtera fixa i un topall (tres punts, 3-2-1).
3. Si cal, definiu un desplaçament en mil·límetres o un gir en graus, i després trieu **Apply locate**. CamCraft rebutja una col·locació que posi la peça dins de l'utillatge i n'explica el motiu.
4. La mateixa col·locació es pot iniciar des de la fila **Locate in fixture** de la peça, a la pàgina del model.

## 5. Deseu-lo a la biblioteca i torneu-lo a fer servir

1. Al node **Fixtures** de l'estacada, trieu **Save fixture to library…**. CamCraft demana confirmació abans de substituir una entrada amb el mateix nom.
2. En una altra estacada o en un altre document, obriu el node **Fixtures**, trieu **Insert from library…** i després seleccioneu l'entrada.

## 6. Limitacions que cal conèixer

- **Obertura de galteres invariable.** Un model de mordassa d'un proveïdor té una sola obertura de galteres. Modeleu-lo amb l'obertura que fareu servir, o feu servir les mordasses paramètriques integrades (incorporades a la PR #802, #788).
- **Quadrícula de forats de la placa d'utillatges.** Les plaques amb forats integrades col·loquen els utillatges en una quadrícula de forats en un sol pas (incorporat a la PR #823, #819). Feu servir **Locate part…** per col·locar un utillatge que no és en una quadrícula de placa.
- **Comproveu els espais lliures.** El model només és tan precís com el fitxer del proveïdor. Comproveu l'espai lliure respecte a l'element real abans d'un primer tall.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ca&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ca&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2).
