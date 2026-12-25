> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour en un model sencer

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Un **2D Contour** sense cap cara ni aresta seleccionada talla al voltant de tota la peça. Quan la peça s'eixampla cap enfora per sota de Top Z (un ressalt, un graó, un xamfrà), el contornejat segueix cada contorn inferior i més ample fins a Bottom Z.

## Un contorn nou es talla baixant des de Top Z

El contornejat no coneix el contorn de la peça en brut. Considera que el material de fora de la peça arriba fins a Top Z, o fins a la part superior de la peça en brut quan aquesta sobresurt per damunt de Top Z. Un contorn que s'estén més enfora que totes les passades tallades abans es talla des de Top Z cap avall, amb una profunditat de passada cada vegada. La primera passada del contorn nou no entra mai enterrada en el material al nivell on apareix aquest contorn.

## La franja prima d'un xamfrà que s'eixampla molt a poc a poc

Un contorn que s'estén menys de 0.05 mm enfora de les passades tallades abans no es talla baixant des de Top Z. Es talla només al seu propi nivell. Aquesta passada també talla, en un sol tall, la franja prima que queda fora de les passades anteriors, en tota l'alçària des de Top Z fins a la passada.

Això passa en un xamfrà que s'eixampla molt a poc a poc o amb un angle de desemmotllament lleuger: aleshores cada banda de profunditat s'eixampla menys de 0.05 mm. Un cas mesurat: un xamfrà rodó que s'eixampla 0.02 mm per cada mm de profunditat, amb una profunditat de passada de 2 mm, deixa franges de 0.04 mm d'amplada. L'última banda talla la seva franja amb 20 mm d'alçària, des de Top Z fins a Bottom Z.

El contacte radial d'un tall així és inferior a 0.05 mm, com en una passada d'acabat lleugera, però en tota la longitud tallant que és dins del tall. Si la vostra eina o el vostre material no ho poden suportar, feu servir una profunditat de passada més petita, o talleu el xamfrà amb una operació pròpia.

## Notes que dona el contornejat

- "the outline changes between Z a and Z b but has no floor level there" (el contorn canvia entre Z a i Z b però no hi té cap nivell de fons): una paret entre dues bandes de profunditat no té cap nivell on l'eina pugui situar-se sense tocar la peça. Aquesta paret no es talla. Feu servir una profunditat de passada més petita.
- "the ring at (x, y) has no floor level between Z a and Z b" (l'anell a (x, y) no té cap nivell de fons entre Z a i Z b): el mateix per a un contorn d'una banda que talla altres contorns.
- "stock stays near (x, y) between the sweeps of two outlines" (queda material en brut a prop de (x, y) entre els escombrats de dos contorns): el contornejat no elimina el material en brut entre les passades al voltant de dos contorns.
- "levels below skipped" (s'han omès els nivells inferiors): un contorn acaba sobre material sòlid de la peça, i cap banda posterior no talla els nivells que té a sota. En canvi, quan no es pot seccionar la peça, el contornejat s'atura allà i ho indica expressament. Un forat que s'estreny més avall no genera aquesta nota: el forat més estret es talla a la banda següent.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
