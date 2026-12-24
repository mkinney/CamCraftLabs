+++
title = "Acabado da superficie e tolerancia"
description = "Distancia lateral entre pasadas e altura da crista, sobremedida de acabado, axustes de tolerancia e mantemento das cotas entre amarres."
weight = 6
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Os principios

**Altura da crista.** Unha ferramenta esférica ou de punta redondeada que avanza lateralmente sobre unha superficie curva deixa unha crista entre pasadas. Para unha esfera de raio `R` e unha distancia lateral entre pasadas `s`, a altura da crista é `h = R - sqrt(R^2 - (s/2)^2)`, aproximadamente `s^2 / (8R)`. Para acadar unha altura obxectivo, a distancia lateral entre pasadas é aproximadamente `sqrt(8 R h)`. Reducir á metade a distancia lateral entre pasadas reduce a crista á cuarta parte, co dobre de tempo de corte. Nun fondo plano cunha fresa cilíndrica de punta plana, a distancia lateral entre pasadas non deixa crista, pero as pasadas deben solaparse igualmente.

**Sobremedida de acabado.** Deixe unha capa pequena e uniforme para a pasada de acabado e córtea cunha carga lixeira e constante. Se é demasiado pequena, a ferramenta de acabado roza sobre un desbaste irregular; se é demasiado grande, a ferramenta flexiona.

**Tolerancia do modelo fronte á da traxectoria da ferramenta.** O modelo ten tolerancias dimensionais (o que permite o plano). A traxectoria da ferramenta ten a súa propia tolerancia: o maior erro ao aproximar curvas con movementos curtos. Manteña a tolerancia da traxectoria ben dentro da tolerancia da peza, por exemplo unha fracción dela. Un valor máis estrito produce programas máis grandes e un movemento máis lento na máquina.

**Manter a tolerancia entre amarres.** Cada vez que se volve suxeitar a peza engádese erro de posición. Os elementos que deben manter unha relación estreita é mellor cortalos no mesmo amarre, ou situalos a partir dunha referencia común, como un burato mandrilado ou unha cara mecanizada.

## Que fai CamCraft

- **Cusp height** é un axuste das operacións de fresado. Nos tipos de acabado 3D é o orzamento de acabado: as liñas e os niveis espázanse a partir del, de xeito que a crista queda aproximadamente coa altura de crista indicada (un pouco máis cando a altura de crista é grande). Cando a distancia lateral entre pasadas está en **Auto**, CamCraft calcúlaa a partir da altura de crista e da ferramenta segundo a lei da crista entre pasadas; unha distancia lateral indicada expresamente ten prioridade sobre ese cálculo.
- **Chord tolerance** está dispoñible nos patróns de acabado 3D que ofrecen liñas e arcos axustados. Limita o erro de corda cando eses movementos seguen o modelo. **Auto** usa un cuarto da altura de crista. Isto controla a aproximación das curvas, por separado da altura da crista entre pasadas.
- **Unha comprobación da crista** no acabado 3D informa dunha crista que sobresae da tolerancia. Móstrase e indícase na operación, pero é unha nota de calidade e nunca bloquea o posprocesado (non é nin un corte non desexado na peza nin unha colisión).
- **Stock to leave** é a sobremedida de acabado.
- **Setups** trasladan a peza en bruto e o cero peza entre amarres (**Carry stock and WCS over**), e un amarre posterior pode ver o material que deixou un anterior. Consulte [Amarres](@/guide/set-up/setups.md).

CamCraft non le as tolerancias do modelo, nin comproba unha cota programada contra un plano. O programa é unha traxectoria cara á xeometría do modelo; se a peza cumpre o plano decídese medíndoa. A precisión do amarre ao volver suxeitar a peza depende da súa suxeición de pezas e da súa toma de cero, non é algo que CamCraft poida verificar.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
