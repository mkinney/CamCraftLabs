+++
title = "Selecció d'eines i abast"
description = "Com triar l'eina més curta que arribi, i com CamCraft comprova l'abast i els portaeines."
weight = 2
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Els principis

**L'eina més curta que arribi.** La rigidesa d'una eina disminueix amb el cub de la seva longitud sense suport. Feu servir l'eina més curta i el voladís mínim (la longitud des de la cara del portaeines fins a la punta) que arribi a l'element més profund amb espai lliure per al portaeines. Vegeu [Rigidesa](@/guide/fundamentals/rigidity.md).

**Diàmetre en relació amb la peça.** Una eina no pot tallar una cantonada interior més viva que el seu propi radi, de manera que el radi de cantonada interior més petit limita l'eina més gran per a l'acabat d'aquella cantonada. El desbast pot fer servir una eina més gran; després, una de més petita neteja el que queda (mecanitzat del material restant, vegeu [Estratègia de trajectòria de l'eina](@/guide/fundamentals/toolpath-strategy.md)). En una caixera estreta, l'eina també ha de cabre a l'amplada més estreta amb espai per moure's.

**Llavis i material.** Menys llavis deixen més espai per als encenalls, cosa que convé al material tou i enganxós i a les ranures profundes. Més llavis permeten un avanç més alt amb el mateix avanç per dent i donen un acabat més fi en material més dur. El metall dur treballa més ràpid i és més rígid que l'HSS, però s'escantella més fàcilment amb els cops.

**Espai lliure per al portaeines.** El portaeines és més ample que l'eina de tall. En baixar per una paret o dins d'una caixera, el portaeines o el mànec poden topar amb la peça o amb una brida abans que ho faci la punta.

## Què fa CamCraft

Una eina desa el seu diàmetre, la longitud de la part tallant, el diàmetre i la longitud del mànec, el diàmetre i la longitud del portaeines, el nombre de llavis, el material del tall i si talla al centre. Un portaeines també pot ser un cos modelat, una malla o un perfil dibuixat, i llavors les comprovacions llegeixen el cos en lloc d'un simple cilindre.

- **L'abast es comprova en el moment de generar el trepatge.** Una broca no pot entrar en el material més enllà de la seva part tallant útil, i el seu portaeines s'ha de mantenir separat del material en brut en tots els moviments. Totes dues comprovacions ho rebutgen amb un missatge que n'indica el nom, abans que la trajectòria pugui arribar al postprocessador.
- **Les notes d'abast en fresatge** identifiquen una caixera, una operació Adaptive, Offset o un contornejat 2D que talla a més profunditat que la longitud de la part tallant de l'eina. La nota no bloqueja per si sola el postprocessador; això ho decideixen les comprovacions de col·lisió del mànec i del portaeines.
- **Les col·lisions es comproven sobre el programa simulat.** La simulació marca els moviments en què el mànec o el portaeines travessa material, en què un moviment fa passar l'eina a través d'un utillatge i en què un moviment ràpid travessa el material en brut. Els moviments marcats es destaquen a la finestra gràfica, i un programa marcat no passa pel postprocessador. Un moviment es llegeix a l'alçada de cadascun dels seus punts, arcs i hèlixs inclosos: una reculada helicoïdal o una fresa per a fer rosques que puja des del fons d'un forat s'indica allà on el seu mànec o portaeines passa pel costat d'una paret per sota de la part superior de la paret, i un arc que baixa més enllà d'una paret només després d'haver-la superada no s'indica.
- **Els límits d'eina de la màquina** (la longitud i el diàmetre d'eina que accepta el magatzem) es comproven amb la màquina muntada quan aquesta els indica.

El que CamCraft no té és un informe separat del «radi interior més petit d'aquesta peça en comparació amb la vostra eina». Una eina massa gran per a una cantonada simplement hi deixa material; **Deviate** mostra el material que queda, i el mecanitzat del material restant amb una eina més petita el pot treure.

Vegeu [Operacions](@/guide/operations/_index.md) i el [glossari](@/guide/reference/glossary.md) per als termes relatius al portaeines i al voladís.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
