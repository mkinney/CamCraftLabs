+++
title = "Máquinas, cinemática e TCP"
description = "Máquinas mesa-mesa, cabezal-cabezal e de cabezal de inclinación, que límites dos eixes se aplican e que fai cada posprocesador cos movementos inclinados."
weight = 1
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## O que un ficheiro de máquina indica a CamCraft

A árbore `parts` do ficheiro de máquina declara cada eixe na orde en que se move. Un compoñente rotativo leva unha dirección `axis` (a liña arredor da cal xira), un `travel` en graos e os compoñentes que están por debaixo del. Diso derívanse tres cousas:

- **A máquina inclina a ferramenta?** CamCraft responde a isto xeometricamente. Unha máquina pode inclinar se algún eixe rotativo declara unha dirección que non é a columna Z. Unha mesa C (eixe ao longo de Z) non inclina nada. Un eixe rotativo sen dirección declarada considérase que non inclina nada: a capacidade ten que declararse, nunca se dá por suposta.
- **O eixe rotativo xira a peza ou a ferramenta?** Un eixe rotativo que ten o cabezal por debaixo na árbore xira a ferramenta; un que non o ten xira a peza. A [comprobación do xiro de indexación](@/guide/multi-axis/checks.md) só se aplica aos eixes rotativos que xiran a peza.
- **Que límites se aplican?** O percorrido de cada eixe rotativo avalíase en cada movemento, e os eixes lineais avalíanse fronte ás súas propias carreiras.

## Máquinas de mesa, de cabezal e de cabezal de inclinación

- **Mesa-mesa ou só mesa (unha mesa xiratoria basculante con dous apoios ou unha mesa de 4.º eixe).** O eixe rotativo xira a peza. Os ficheiros incluídos `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` e `haas-vf2-hrt210.mch` teñen cada un unha mesa A arredor de X. O exemplo de mesa basculante con dous apoios `ac-trunnion-mach4.mch` ten un eixe A arredor de X que leva un prato C; os seus números son inventados. A peza asenta sobre o eixe rotativo, polo que o cero peza debe estar na liña central do eixe rotativo (véxase [Traballo indexado](@/guide/multi-axis/indexed.md)).
- **Cabezal-cabezal ou cabezal de inclinación.** Os eixes rotativos levan o fuso, polo que a peza permanece quieta. `tilthead.mch` é este caso: A arredor de X, despois B arredor de Y e despois o cabezal, cada un limitado a -120..120 graos.
- **Fresado-torneado (ferramentas motorizadas).** `millturn.mch` ten un eixe C arredor de Z. É un eixe rotativo do fuso para traballos con ferramenta motorizada e traballos rotativos, non unha inclinación.

Por que importa:

- **Alcance.** A comprobación da máquina avalía os ángulos resoltos dos eixes rotativos fronte aos seus percorridos e os movementos lineais fronte ás súas carreiras.
- **Que límites se aplican.** Unha máquina cuxo único eixe rotativo xira arredor de X avalíase a través do eixe da ferramenta: unha orientación indicada como A0 B180 lese como o seu A180. Para unha cadea admitida de A arredor de X e B arredor de Y, CamCraft resolve os ángulos das articulacións na orde que declara o ficheiro de máquina. O posprocesador, a comprobación do percorrido e a reprodución usan esa mesma solución.
- **Singularidades e cambios de rama.** O solucionador A/B admitido conserva o estado anterior das articulacións e rexeita un movemento de corte que requira un salto de rama. Isto non é un modelo da dinámica dos eixes rotativos de todos os controis. Probe o programa na simulación do control e comprobe os límites reais da máquina.

## TCP, RTCP e sen TCP

TCP (tamén chamado RTCP ou TCPM) é o modo do control no que o punto programado é a punta da ferramenta, e o control move os eixes lineais para manter a punta na traxectoria mentres xiran os eixes rotativos. Sen el, o programa ten que conter os movementos lineais de compensación. `tormach.cps` e `haas.cps` calculan eses movementos para unha mesa A arredor de X. `mach4.cps` admite traballo indexado en mesa basculante AC con dous apoios; rexeita o movemento rotativo simultáneo.

O posprocesador le `machine.rtcp` do ficheiro de máquina (verdadeiro cando un eixe rotativo declara unha dirección distinta de Z) e fai o seguinte:

| Posprocesar | Movementos inclinados |
|---|---|
| `fanuc.cps` | Con `machine.rtcp` verdadeiro, activa `G43.4 H<tool>` unha vez por ferramenta e escribe as palabras dos eixes rotativos de forma modal. Rexeita (aviso contabilizado, posprocesado bloqueado) unha inclinación nunha máquina sen eixe rotativo basculante, unha letra para a que a máquina non declara ningún eixe rotativo, unha inclinación dentro dun grupo de ciclo fixo e un único eixe rotativo declarado ao longo de -X. |
| `doosan-dnm.cps` | A mesma vía `G43.4` cando `machine.rtcp` é verdadeiro. Cando é falso, unha vía sen TCP só indexa unha mesa A: necesita códigos de bloqueo e desbloqueo do eixe rotativo declarados pola máquina ou polas opcións do posprocesador, e rexeita as palabras B ou C. |
| `tormach.cps` | Sen TCP. Unha mesa arredor de X indéxase entre operacións; un eixe A que xira dentro dunha operación escríbese en `G93` cos movementos X Y Z que calcula o posprocesador. Véxanse [Traballo indexado](@/guide/multi-axis/indexed.md) e [4 eixes en continuo](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Sen TCP. Unha mesa A arredor de X indéxase entre operacións; un eixe A que xira dentro dunha operación escríbese en `G93` cos movementos X Y Z que calcula o posprocesador; calquera outra inclinación rexéitase. Véxanse [Traballo indexado](@/guide/multi-axis/indexed.md) e [4 eixes en continuo](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Sen TCP. Indexa unha mesa xiratoria basculante AC mesa-mesa con dous apoios cos datos de pivote medidos. Rexeita o movemento rotativo simultáneo. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Rexeitan todos os movementos inclinados: estes posprocesadores non teñen saída RTCP. |
| `carvera.cps` | Rexeita todos os movementos inclinados: o posprocesador é de 3 eixes. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Posprocesadores de torno; `fanuc-lathe.cps` xestiona as seccións de ferramenta motorizada no eixe C e rexeita as palabras A/B. |

Unha inclinación rexeitada é un aviso contabilizado que bloquea o posprocesado, polo que non pode colarse nun ficheiro sen que se note.

### Cando o seu control non ten TCP

Use un posprocesador que admita a configuración real da máquina. Sen TCP, `tormach.cps` e `haas.cps` admiten traballo continuo con A arredor de X, mentres que `mach4.cps` só admite traballo AC indexado. Non estenda eses modos a outra disposición de eixes rotativos.

Na vía sen TCP de `doosan-dnm.cps`, a primeira indexación é explícita mesmo cando é A0, tamén despois dun cambio de ferramenta. O posprocesador necesita que estean declarados os códigos de bloqueo e desbloqueo do eixe rotativo. Comprobe os requisitos do posprocesador seleccionado antes de usar a súa saída.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
