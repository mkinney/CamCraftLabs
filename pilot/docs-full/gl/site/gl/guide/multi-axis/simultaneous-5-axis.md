+++
title = "5 eixes simultáneos"
description = "Swarf, fluxo, contorneado e desbaste co eixe da ferramenta en movemento: adianto, inclinación lateral e límite de inclinación."
weight = 4
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

No traballo simultáneo en 5 eixes, o **eixe da ferramenta móvese con respecto á peza** mentres os eixes lineais o acompañan. A máquina pode xirar o cabezal, a peza ou ambos. CamCraft ten oito operacións para iso: Contorneado de 5 eixes, Paralelo de 5 eixes, Fluxo de 5 eixes, Swarf, Swarf avanzado, Desbaste multieixe, Contorneado multieixe e Rebarbado multieixe, todas no grupo **Multi-axis**. Os axustes, os valores predeterminados, o adianto, a inclinación lateral, a inclinación máxima, a evitación do mango e os rexeitamentos de cada operación están na referencia [Operacións multieixe](@/guide/multi-axis/operations-multiaxis.md). Esta páxina trata o que esa referencia non inclúe: o que deben ofrecer a máquina e o posprocesador, as comprobacións e unha receita.

## Que se precisa

- Unha máquina que inclina en dúas direccións: `tilthead.mch` é o único ficheiro incluído con dous eixes rotativos basculantes. A mesa xiratoria basculante de exemplo `ac-trunnion-mach4.mch` inclina con A e xira a peza con C, pero o seu posprocesador `mach4.cps` rexeita un movemento simultáneo. Os ficheiros Doosan e microARC 4 teñen unha soa mesa A, que só pode alcanzar unha pose no plano transversal a A; a comprobación da máquina rexeita unha pose que non pode alcanzar.
- Un posprocesador que escriba TCP: `fanuc.cps` ou `doosan-dnm.cps`. Todos os demais posprocesadores incluídos carecen deste modo simultáneo de 5 eixes. Os posprocesadores Tormach e Haas admiten o traballo continuo con A arredor de X, que é un modo diferente. O posprocesador Mach4 só admite traballo AC indexado. O posprocesador Haas tamén escribe unha sección simultánea nunha mesa xiratoria basculante A B sen TCP: resolve el mesmo as posicións das articulacións e escríbeas en tempo inverso G93 (véxase [Posprocesamento](@/guide/check-and-post/posting.md)).

## Checks

Véxase [Comprobacións](@/guide/multi-axis/checks.md). En resumo: a comprobación da máquina avalía os movementos con pose fronte ao percorrido dos eixes rotativos, as regras de alcance coa ferramenta inclinada avalían o mango e o portaferramentas fronte á peza e aos útiles de suxeición, e a simulación do material en bruto non avalía os programas con pose.

## Receita: acabado dunha parede regrada con Swarf

1. Monte `tilthead.mch` con `fanuc.cps` ou `doosan-dnm.cps`.
2. Importe unha peza cunha parede regrada (unha parede lateral de pa ou cónica).
3. Engada **Swarf** cunha ferramenta de punta esférica. Deixe o adianto e a inclinación lateral en cero, axuste Max tilt a 90 e deixe **Stepover** baleiro para que Cusp height o determine.
4. Execútea. Se o modelo ten dobre curvatura, o rexeitamento indícao; use **5-Axis Parallel** no seu lugar.
5. Posprocese e, a seguir, lea a comprobación da máquina e calquera aviso antes de cortar.

## Sen implementar

- Evitación xeral de singularidades para configuracións de máquina arbitrarias. O solucionador de articulacións A/B admitido conserva o seu estado anterior e rexeita os saltos de rama durante o corte, pero non modela a dinámica rotativa de cada control numérico.
- Unha simulación completa de colisións do corpo da máquina. Un corpo de fuso declarado participa nas comprobacións dos útiles de suxeición; iso non demostra que haxa folgura para todos os cabezais, mesas, cables ou outros compoñentes da máquina.
- A avaliación dun programa con pose na simulación do material en bruto.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
