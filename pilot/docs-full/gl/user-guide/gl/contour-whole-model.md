> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour nun modelo enteiro

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Un **2D Contour** sen caras nin arestas seleccionadas corta arredor de toda a peza. Cando a peza medra cara a fóra por debaixo de Top Z (un resalte, un chanzo, un chafrán), o contorneado segue cada contorno inferior e máis ancho ata Bottom Z.

## Un contorno novo baixa por pasadas desde Top Z

O contorneado non coñece o contorno da peza en bruto. Considera que o material de fóra da peza chega ata Top Z, ou ata a parte superior da peza en bruto cando esta sobresae por riba de Top Z. Un contorno que se estende por fóra de todas as pasadas cortadas antes del córtase desde Top Z cara abaixo, unha profundidade de pasada cada vez. A primeira pasada do novo contorno nunca queda enterrada no nivel onde aparece ese contorno.

## A tira delgada dun chafrán que se ensancha moi pouco

Un contorno que se estende menos de 0.05 mm por fóra das pasadas cortadas antes del non se baixa por pasadas desde Top Z. Córtase só no seu propio nivel. Esa pasada tamén corta, nun só corte, a tira delgada que queda por fóra das pasadas anteriores, en toda a altura desde Top Z ata a pasada.

Isto ocorre nun chafrán que se ensancha moi pouco ou cun lixeiro ángulo de desmoldaxe: entón cada banda de profundidade medra menos de 0.05 mm. Un caso medido: un chafrán redondo que medra 0.02 mm por cada mm de profundidade, cunha profundidade de pasada de 2 mm, deixa tiras de 0.04 mm de ancho. A última banda corta a súa tira de 20 mm de alto, desde Top Z ata Bottom Z.

A parte da fresa en contacto co material en sentido radial nun corte así é inferior a 0.05 mm, como nunha pasada de acabado lixeira, pero en toda a lonxitude de corte que está dentro do corte. Se a súa ferramenta ou o material non o soportan, use unha profundidade de pasada menor, ou corte o chafrán cunha operación propia.

## Notas que dá o contorneado

- "the outline changes between Z a and Z b but has no floor level there" (o contorno cambia entre Z a e Z b, pero non ten ningún nivel de fondo aí): unha parede entre dúas bandas de profundidade non ten ningún nivel onde a ferramenta poida situarse libre da peza. Esa parede non se corta. Use unha profundidade de pasada menor.
- "the ring at (x, y) has no floor level between Z a and Z b": o mesmo para un contorno dunha banda que corta outros contornos.
- "stock stays near (x, y) between the sweeps of two outlines": o contorneado non retira o material que queda entre as pasadas arredor de dous contornos.
- "levels below skipped": un contorno remata sobre material sólido da peza, e ningunha banda posterior corta os niveis que quedan por debaixo. Onde non se pode obter a sección da peza, o contorneado, en cambio, detense alí cunha mensaxe que o nomea. Un furado que se estreita máis abaixo non dá esta nota: o furado máis estreito córtase na banda seguinte.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
