+++
title = "Multieje"
description = "Trabajo multieje indexado y simultáneo: qué hace CamCraft para cada tipo, cómo configurarlo y qué se comprueba."
sort_by = "weight"
weight = 5
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

El mecanizado multieje añade ejes giratorios a los tres ejes lineales. Este apartado trata los cuatro tipos de trabajo multieje, qué hace CamCraft para cada uno, qué configura usted y qué comprueba antes del postprocesado de un programa. Describe el programa en `main` e indica claramente dónde una función todavía no existe.

| Tipo | Los ejes giratorios | Cómo lo llama CamCraft | Página |
|---|---|---|---|
| 4 ejes indexado (3+1) | Una mesa giratoria gira a un ángulo fijo y después se corta con 3 ejes | Un plano inclinado (3+2) solo con el ángulo A | [Trabajo indexado](@/guide/multi-axis/indexed.md) |
| 5 ejes indexado (3+2) | Dos ejes giratorios mantienen una orientación fija y después se corta con 3 ejes | Un plano inclinado (3+2) con A y B | [Trabajo indexado](@/guide/multi-axis/indexed.md) |
| 4 ejes continuo | Una mesa giratoria gira mientras se corta | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 ejes continuo](@/guide/multi-axis/continuous-4-axis.md) |
| 5 ejes simultáneos | Todos los ejes se mueven a la vez | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 ejes simultáneos](@/guide/multi-axis/simultaneous-5-axis.md) |

Lea primero [Máquinas, cinemática y TCP](@/guide/multi-axis/machines-and-tcp.md): el archivo de máquina que monte decide qué está permitido, y el postprocesado que elija decide si los movimientos inclinados se pueden postprocesar siquiera. La lista de [comprobaciones](@/guide/multi-axis/checks.md) indica qué se rechaza y qué solo genera una advertencia.

## Máquinas incluidas con un eje giratorio

De los archivos de máquina de `assets/machines/`, seis declaran un eje giratorio. Todas las demás máquinas incluidas son de 3 ejes (o un torno).

| Archivo de máquina | Ejes giratorios | Notas |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + mesa giratoria) | A alrededor de X, recorrido de -360000 a 360000 grados, sin `nose_to_axis` | Mesa A. Se usa con `doosan-dnm.cps`. El catálogo no da ninguna cifra de distancia de la punta del husillo al eje, por lo que todas las operaciones se rechazan hasta que el amarre declare la suya (`SetSetupNoseToAxis`). La máquina sencilla de 3 ejes es `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A alrededor de X, sin límite de recorrido declarado para A, `nose_to_axis` 10.6 pulgadas | Mesa A. Se usa con `tormach.cps`, que mueve A como cabezal divisor y genera en el postprocesado una A que gira dentro de una operación de mecanizado (`G93`). El archivo declara para A una velocidad de 360 grados por minuto. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A alrededor de X (`table_rh`), sin límite de recorrido declarado para A, `nose_to_axis` 457.6 mm | Mesa A. Se usa con `haas.cps`, que mueve A como cabezal divisor y genera en el postprocesado una A que gira dentro de una operación de mecanizado (`G93`). El archivo declara para A una velocidad de 4500 grados por minuto. La máquina sencilla de 3 ejes es `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 ejes con cabezal basculante) | A alrededor de X y B alrededor de Y, cada uno de -120 a 120 grados, que portan el cabezal | Basculación cabezal-cabezal. La máquina de 5 ejes del conjunto. |
| `ac-trunnion-mach4.mch` (cuna AC de 5 ejes (Mach4, ejemplo)) | A alrededor de X, de -120 a 30 grados, que porta C alrededor de Z, de -720 a 720 grados | Cuna mesa-mesa para `mach4.cps`, sin control de la punta de la herramienta. Es un ejemplo: todos los números son inventados, así que sustituya los recorridos, el pivote de A y el desfase de C por los valores medidos en su máquina. |
| `millturn.mch` (multitarea de 5 ejes) | C alrededor de Z, de -360 a 360 grados | Torno-fresado (herramienta motorizada); un eje C no inclina nada. |

Para añadir un eje giratorio a su propio archivo de máquina, siga [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): declare el componente giratorio con su dirección `axis`, su `travel` en grados y (para una mesa que gira la pieza) su `nose_to_axis`.

## Páginas relacionadas

- Un trabajo indexado completo en la Tormach 770MX y el microARC 4, desde el modelo hasta el programa postprocesado, está en [Su primera pieza de 4 ejes](@/guide/getting-started/first-4axis-part.md).
- Un trabajo continuo en la misma máquina, desde el modelo hasta el programa postprocesado y un corte en vacío, está en [Su primer programa continuo de 4 ejes](@/guide/getting-started/first-continuous-4axis-part.md).
- La referencia de cada operación de mecanizado multieje está en [Operaciones multieje](@/guide/multi-axis/operations-multiaxis.md).
- Lo que significa cada tipo de máquina para los amarres y las operaciones de mecanizado está en [Tipos de máquina](@/guide/check-and-post/machines.md).
- Si se rechaza un postprocesado, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
