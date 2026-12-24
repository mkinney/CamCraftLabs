+++
title = "Multieixe"
description = "Traballo multieixe indexado e simultáneo: o que fai CamCraft para cada tipo, como configuralo e que se comproba."
sort_by = "weight"
weight = 5
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

O mecanizado multieixe engade eixes xiratorios aos tres lineais. Esta sección abrangue os catro tipos de traballo multieixe, o que fai CamCraft para cada un, o que vostede configura e o que se comproba antes de posprocesar un programa. Describe o programa en `main` e di claramente onde unha función aínda non existe.

| Tipo | Os eixes xiratorios | Como o chama CamCraft | Páxina |
|---|---|---|---|
| 4 eixes indexado (3+1) | Un eixe xiratorio xira a un ángulo fixo e despois córtase en 3 eixes | Un plano inclinado (3+2) só co ángulo A | [Traballo indexado](@/guide/multi-axis/indexed.md) |
| 5 eixes indexado (3+2) | Dous eixes xiratorios manteñen unha orientación fixa e despois córtase en 3 eixes | Un plano inclinado (3+2) con A e B | [Traballo indexado](@/guide/multi-axis/indexed.md) |
| 4 eixes continuo | Un eixe xiratorio xira durante o corte | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 eixes continuo](@/guide/multi-axis/continuous-4-axis.md) |
| 5 eixes simultáneos | Todos os eixes móvense á vez | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 eixes simultáneos](@/guide/multi-axis/simultaneous-5-axis.md) |

Lea primeiro [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md): o ficheiro de datos da máquina que monte decide o que está permitido, e o posprocesador que escolla decide se os movementos inclinados chegan sequera a posprocesarse. A lista de [comprobacións](@/guide/multi-axis/checks.md) indica o que se rexeita e o que só produce un aviso.

## Máquinas incluídas cun eixe xiratorio

Dos ficheiros de datos da máquina en `assets/machines/`, seis declaran un eixe xiratorio. Todas as demais máquinas incluídas son de 3 eixes (ou un torno).

| Ficheiro de máquina | Eixes xiratorios | Notas |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + mesa xiratoria) | A arredor de X, percorrido de -360000 a 360000 graos, sen `nose_to_axis` | Unha mesa. Emparéllase con `doosan-dnm.cps`. O catálogo non dá ningunha cifra de distancia do nariz ao eixe, polo que todas as operacións se rexeitan ata que o amarre declare a súa propia (`SetSetupNoseToAxis`). A máquina simple de 3 eixes é `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A arredor de X, sen límite de percorrido de A declarado, `nose_to_axis` 10.6 inches | Unha mesa. Emparéllase con `tormach.cps`, que indexa A e xera un A que xira dentro dunha operación (`G93`). O ficheiro declara unha velocidade de A de 360 graos por minuto. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A arredor de X (`table_rh`), sen límite de percorrido de A declarado, `nose_to_axis` 457.6 mm | Unha mesa. Emparéllase con `haas.cps`, que indexa A e xera un A que xira dentro dunha operación (`G93`). O ficheiro declara unha velocidade de A de 4500 graos por minuto. A máquina simple de 3 eixes é `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 eixes con cabezal basculante) | A arredor de X e B arredor de Y, cada un de -120 a 120 graos, que levan o cabezal | Inclinación cabezal-cabezal. A máquina de 5 eixes do conxunto. |
| `ac-trunnion-mach4.mch` (5 eixes con mesa xiratoria basculante AC con dous apoios (Mach4, exemplo)) | A arredor de X, de -120 a 30 graos, que leva C arredor de Z, de -720 a 720 graos | Mesa xiratoria basculante con dous apoios, de tipo mesa-mesa, para `mach4.cps`, sen control da punta da ferramenta. É un exemplo: todos os números son inventados, así que substitúa os percorridos, o pivote de A e o desprazamento de C polos valores medidos na súa máquina. |
| `millturn.mch` (5 eixes multitarefa) | C arredor de Z, de -360 a 360 graos | Máquina que fresa e tornea (ferramentas rotativas con motor no torno); un eixe C non inclina nada. |

Para engadir un eixe xiratorio ao ficheiro de datos da súa propia máquina, siga [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): declare o compoñente xiratorio da máquina coa súa dirección `axis`, o seu `travel` en graos e (para unha mesa que xira a peza de traballo) o seu `nose_to_axis`.

## Páxinas relacionadas

- Un traballo indexado completo na Tormach 770MX e a microARC 4, desde o modelo ata o programa posprocesado, está en [A súa primeira peza de 4 eixes](@/guide/getting-started/first-4axis-part.md).
- Un traballo continuo na mesma máquina, desde o modelo ata o programa posprocesado e un corte en baleiro, está en [O seu primeiro programa continuo de 4 eixes](@/guide/getting-started/first-continuous-4axis-part.md).
- A referencia, operación por operación, das operacións multieixe está en [Operacións multieixe](@/guide/multi-axis/operations-multiaxis.md).
- O que significa cada tipo de máquina para os amarres e as operacións está en [Tipos de máquina](@/guide/check-and-post/machines.md).
- Se se rexeita un posprocesado, vexa [Como ler un rexeitamento](@/guide/reference/refusals.md).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
