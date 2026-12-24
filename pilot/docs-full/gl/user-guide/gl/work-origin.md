> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Onde está a orixe de traballo e como cambiala

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Cada amarre ten unha orixe de traballo (WCS). É o punto que o programa chama X0 Y0 Z0, e o punto que vostede toca na máquina para fixar o cero. Se o cero da máquina e a orixe de CamCraft non son o mesmo punto, o programa corta no lugar equivocado, por exemplo no baleiro por riba da peza. Compróbeo antes do primeiro corte.

## Onde indica CamCraft que está a orixe

- **A páxina WCS** (prema na fila **WCS** do amarre no navegador). A liña que está baixo o título di con palabras onde está a orixe, por exemplo `G54 origin: top of stock, front-left corner - the program's zero point`.
- **A folla de procesos** ten as mesmas palabras na súa liña `origin:`, baixo os números do WCS.
- **A vista gráfica** debuxa a orixe como o triedro de eixes do WCS.

As palabras describen a orixe con respecto á caixa da peza en bruto, ou con respecto aos límites do modelo cando non hai peza en bruto. Esquerda e dereita van ao longo de X, diante e detrás ao longo de Y (vostede está de pé na parte dianteira, en -Y), e abaixo e arriba ao longo de Z. Unha orixe que non está nunha esquina, no centro dunha aresta nin no centro da caixa indícase, en cambio, como distancias desde o lado esquerdo, a parte dianteira e a parte superior da caixa.

As palabras sempre nomean a peza en bruto tal como está colocada na mesa da máquina, vista desde a parte dianteira da máquina. Isto cúmprese nun amarre cuxa peza está aliñada ou se volveu amarrar (volteada ou xirada), e cunha orixe de traballo xirada: a caixa da peza en bruto colócase na mesa, e ao xirar a orixe cambian os eixes do programa, non a esquina na que está o punto cero.

A orixe dun amarre novo está na orixe global ata que vostede a coloque.

## Como cambiala

Na páxina WCS, pode facer unha destas dúas cousas:

- prema nun dos nove puntos **Anchor on** (despois de escoller o seu nivel en Z), o que coloca a orixe de inmediato; ou
- escriba o **X / Y / Z origin** e os ángulos, e despois prema en **Set origin** ao pé da páxina, a carón de **Close**. O botón está en gris mentres non haxa nada escrito pendente de aplicar.

Mentres os valores escritos aínda non estean aplicados, o pé da páxina mostra **Origin not applied**. Pechar a páxina non os aplica. Os xiros de cuarto de volta e **Level** aplícanse de inmediato.

A lista despregable de traslado de orixe (G54-G59) que hai baixo a páxina só escolle a palabra que escribe o posprocesador. Non move a orixe.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
