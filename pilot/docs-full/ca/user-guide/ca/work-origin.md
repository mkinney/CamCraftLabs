> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# On és l'origen de treball i com canviar-lo

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Cada estacada té un sol origen de treball (WCS). És el punt que el programa anomena X0 Y0 Z0, i el punt que palpeu a la màquina per fer el zero. Si el zero de la màquina i l'origen de CamCraft no són el mateix punt, el programa talla al lloc equivocat, per exemple en buit per sobre de la peça. Comproveu-ho abans del primer tall.

## On diu CamCraft que és l'origen

- **La pàgina WCS** (feu clic a la fila **WCS** de l'estacada al navegador). La línia de sota l'encapçalament diu amb paraules on és l'origen, per exemple `G54 origin: top of stock, front-left corner - the program's zero point`.
- **El full de fase** té el mateix text a la línia `origin:`, sota els números del WCS.
- **La finestra gràfica** dibuixa l'origen com el trièdre d'eixos del WCS.

El text descriu l'origen respecte a la caixa del material en brut, o respecte als límits del model quan no hi ha material en brut. Esquerra i dreta van al llarg de X, davant i darrere al llarg de Y (us situeu al davant, a -Y), i inferior i superior al llarg de Z. En canvi, un origen que no és en una cantonada, al centre d'una aresta ni al centre de la caixa s'indica com a distàncies des del costat esquerre, el davant i la part superior de la caixa.

El text sempre anomena el material en brut tal com està col·locat a la taula de la màquina, vist des del davant de la màquina. Això es compleix en una estacada amb la peça alineada o tornada a subjectar (capgirada o girada), i amb un origen de treball girat: la caixa del material en brut es col·loca a la taula, i girar l'origen canvia els eixos del programa, no la cantonada on és el punt zero.

L'origen d'una estacada nova és a l'origen global fins que el col·loqueu.

## Com canviar-lo

A la pàgina WCS, podeu fer una d'aquestes dues coses:

- fer clic en un dels nou punts **Anchor on** (després de triar-ne el nivell Z), cosa que col·loca l'origen a l'instant; o bé
- escriure l'**X / Y / Z origin** i els angles, i després fer clic a **Set origin** al peu de la pàgina, al costat de **Close**. El botó es mostra atenuat mentre no hi ha res escrit pendent d'aplicar.

Mentre els valors escrits encara no s'han aplicat, el peu de la pàgina mostra **Origin not applied**. Tancar la pàgina no els aplica. Els girs d'un quart de volta i **Level** s'apliquen a l'instant.

La llista desplegable de decalatges d'origen (G54-G59) de sota la pàgina només tria la paraula que escriu el postprocessador. No mou l'origen.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
