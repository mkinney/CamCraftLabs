+++
title = "Evacuación das labras e refrixerante"
description = "Como sacar as labras dos cortes profundos, e os axustes de refrixerante que escribe CamCraft."
weight = 5
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Os principios

**As labras deben saír do corte.** Unha labra que queda nun caixeado profundo ou nunha rañura sofre un novo corte. Iso quenta o fío, marca a superficie e pode atascar a ferramenta. O risco medra coa profundidade, coas rañuras estreitas (onde as labras non teñen por onde saír) e cos materiais pegañentos.

**Caixeados profundos e rañuras.** Corte en pasos de profundidade limitada en vez de usar toda a lonxitude de corte. Nunha rañura, as labras só poden escapar pola canle helicoidal da ferramenta, así que use un corte máis lixeiro, unha menor profundidade de pasada ou unha ferramenta con menos dentes.

**Tradeado por pasos con retroceso.** Nun furado profundo, a broca retírase parcialmente, ou por completo, entre un paso e o seguinte para que se evacúen as labras e o refrixerante poida chegar á punta. Un furado cunha profundidade de máis duns poucos diámetros adoita necesitalo.

**Aire, néboa ou inundación.** O refrixerante por inundación arrefría e arrastra as labras, e é axeitado para o aceiro e os cortes profundos. A néboa é máis lixeira. Un chorro de aire limpa as labras e evita o choque térmico que un refrixerante intermitente provoca no metal duro; é unha opción habitual para o aluminio e os plásticos. O refrixerante a través da ferramenta leva o fluído á punta nun furado profundo.

## Que fai CamCraft

- **Tradeado por pasos con retroceso.** O **Cycle** da operación de tradeado ofrece **Peck** para romper a labra e **Deep peck (full retract)** para retirar a broca por completo entre pasos, ademais dos ciclos de tradeado, roscado e mandrinado. **Peck depth** define o incremento. **Dwell at bottom** aplícase aos ciclos que o admiten.
- **Stepdown** limita a profundidade por nivel en caixeados e rañuras.
- **Coolant** escóllese en cada operación: **Off**, **Flood**, **Mist**, **Air** ou **Through tool**. O posprocesador activa o código propio da máquina para a operación. **Air** é un chorro de aire que limpa as labras sen ningún líquido. Unha opción para a que a máquina non declara ningún código, como o aire nunha máquina cuxo ficheiro de datos non o declara, ou o refrixerante a través da ferramenta nunha máquina que non o ten, bloquea o posprocesado cunha mensaxe que nomea esa opción, en lugar de escribirse por suposición. Os modos de refrixerante decláraos o ficheiro de datos da máquina; consulte [Tipos de máquina](@/guide/check-and-post/machines.md). Unha máquina cuxo único refrixerante é o aire comeza as operacións novas con **Air**.
- **O valor predeterminado vén da máquina.** Unha operación nova comeza co refrixerante que o ficheiro de datos da súa máquina declara como predeterminado. As fresadoras tipo router Grbl, grblHAL, TinyG e Sienci AltMill comezan as operacións novas con **Off**: a maioría dos routers de afeccionado non teñen refrixerante por inundación, e o seu pin M8 adoita estar sen cablear ou acciona outra cousa. Flood e Mist seguen dispoñibles para un router que os teña. Un ficheiro de máquina que non declara ningún valor predeterminado comeza as operacións novas con **Flood**, ou co seu primeiro refrixerante se non declara inundación. Unha operación conserva o refrixerante que ten gardado, polo que un documento existente se posprocesa como antes.
- **Un documento conserva a súa propia copia da máquina.** Un documento gardado antes de que existise este valor predeterminado aínda comeza as operacións novas con **Flood**. Escolla de novo a máquina no selector de máquinas para obter o seu valor predeterminado.

CamCraft non modela as labras, polo que non pode avisalo de que unha rañura se vai atascar con elas. Observe o primeiro corte.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
