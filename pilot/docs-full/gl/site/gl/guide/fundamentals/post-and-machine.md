+++
title = "Particularidades do posprocesador e da máquina"
description = "O bloque inicial, as unidades, a saída por punto central da ferramenta e a comprobación do primeiro programa nunha máquina nova."
weight = 8
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Os principios

**Un posprocesador é un dialecto.** A mesma traxectoria da ferramenta escríbese de forma distinta para controis numéricos distintos: como se chama un cambio de ferramenta, como se escribe un ciclo fixo, que palabras acepta un control numérico nunha mesma liña.

**Un bloque inicial seguro.** Un programa non debe depender do que deixou o anterior. O primeiro bloque declara os modos de forma explícita: posicionamento absoluto (G90), compensación de radio da ferramenta desactivada (G40), compensación de lonxitude da ferramenta cancelada (G49), ciclos fixos cancelados (G80), o desprazamento de orixe (G54 e os relacionados) e o plano. Despois, o cambio de ferramenta e o corrector de lonxitude.

**Polgadas ou milímetros.** Un control numérico que o último programa deixou en polgadas le os números en milímetros como polgadas, un erro de 25 veces. A unidade indícase con G20 (polgadas) ou G21 (milímetros), nun bloque propio antes de calquera movemento, segundo RS-274.

**Punto central da ferramenta (TCP) ou non.** Nunha máquina con eixes basculantes, o control numérico pode manter a punta da ferramenta no punto programado mentres os eixes se inclinan (TCP, tamén chamado RTCP ou TCPM, cunha palabra como G43.4), ou ben o programa pode escribirse en función das posicións dos eixes. Unha máquina de tres eixes non ten ningunha das dúas cousas.

**O primeiro programa dunha máquina nova.** Primeiro execute o programa en baleiro, sen corte de material. Comprobe as unidades, os valores do desprazamento de orixe e das lonxitudes de ferramenta fronte aos que ten gardados a máquina, o sentido de xiro do fuso e como xestiona un cambio de ferramenta. Despois pase á [posta a punto do programa](@/guide/fundamentals/proving-out.md).

## Que fai CamCraft

- **Os posprocesadores integrados** son scripts. Algúns exemplos son Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera e Fanuc Lathe. Tamén pode cargar o seu propio. O amarre escolle o seu posprocesador e a súa máquina; consulte [Amarres](@/guide/set-up/setups.md) e [Tipos de máquina](@/guide/check-and-post/machines.md).
- **Bloques de inicio.** En cada operación, o posprocesador da familia Fanuc escribe o modo absoluto, o cero peza, a compensación de radio da ferramenta desactivada, o corrector de lonxitude cancelado e os ciclos fixos cancelados, e despois o cambio de ferramenta e o corrector de lonxitude. Os posprocesadores de Fanuc e de Haas indican o plano XY.
- **Unidades.** O axuste **Units** do documento escolle milímetros ou polgadas para a visualización e para o programa posprocesado. O ficheiro de datos da máquina non o escolle. Os posprocesadores de Fanuc e de Haas escriben G21 (milímetros) ou G20 (polgadas) nun bloque propio antes de calquera movemento. O posprocesador de Carvera rexeita un documento en polgadas porque o seu firmware só acepta milímetros. Comprobe o primeiro bloque fronte ás unidades que espera o seu control numérico.
- **Saída inclinada.** O posprocesador de Fanuc activa o seu modo de punto central da ferramenta (G43.4) cando a traxectoria inclina a ferramenta. O fluxo intermedio está especificado de modo que un posprocesador que mantén a máquina en mecanizado prismático rexeite un rexistro inclinado en lugar de reinterpretalo ([a especificación do fluxo](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Consulte [Tipos de máquina](@/guide/check-and-post/machines.md) e [Operacións multieixe](@/guide/multi-axis/operations-multiaxis.md).
- **Os ficheiros de datos da máquina** declaran datos (percorrido dos eixes, rango do fuso, cambiador de ferramentas, roscado ríxido, códigos de refrixerante), e o programa compróbase fronte aos datos declarados. Un ficheiro de datos da máquina non é unha garantía de que unha máquina real sexa segura: comprobe os seus valores co manual. A forma de documentar unha máquina nova explícase na [guía de incorporación de máquinas](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

A saída do posprocesador é sempre un primeiro borrador. Lea o primeiro programa liña por liña co manual do seu control numérico antes de executalo. Consulte [Posprocesado](@/guide/check-and-post/posting.md).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
