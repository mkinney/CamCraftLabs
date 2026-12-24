+++
title = "Comprobacións no traballo multieixe"
description = "Alcance e percorrido, a tolerancia de inclinación, a colisión da ferramenta e do portaferramentas, o xiro de indexación e o que se rexeita ou só produce un aviso."
weight = 5
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Todo o que unha comprobación marque como inseguro bloquea o posprocesado. As comprobacións seguintes execútanse para o traballo multieixe. Cada unha di o que abrangue e o que non.

## Comprobación da máquina: alcance e percorrido por eixe

Antes de posprocesar un programa, a comprobación da máquina avalía os movementos en caché de cada operación contra o ficheiro da máquina montada, cunha frase por problema. Para os movementos inclinados e xiratorios di:

- o movemento inclina a ferramenta pero a máquina non declara ningún eixe xiratorio basculante;
- o movemento ordena unha letra de rotación para a que a máquina non declara ningún eixe;
- o ángulo ordenado está fóra do percorrido dese eixe xiratorio (imprime o rango);
- un único eixe xiratorio arredor de X non pode alcanzar a orientación, avaliada mediante o eixe da ferramenta;
- un xiro C do fuso nunha máquina sen eixe C, ou fóra do seu percorrido.

Se unha máquina non declara o percorrido dun eixe, ese eixe non se comproba ("the unstated-limit law", a lei do límite non declarado). Compare os números do ficheiro de datos da máquina co manual da máquina. Se o número de problemas supera o límite do informe, o resto cóntase.

Un rexeitamento por percorrido nunha máquina AC nomea o movemento orixinal do programa, para que poida atopalo na traxectoria da ferramenta.

## Tolerancia de inclinación

As regras de alcance tratan unha ferramenta como vertical cando a súa inclinación respecto de +Z está dentro de 1e-9 radiáns (`UPRIGHT_TILT_RAD`), de modo que un movemento inclinado só polo ruído de coma flotante (uns 1e-10 graos, como pode producir un amarre rotado) se avalía como vertical e non provoca unha falsa colisión do portaferramentas. Unha inclinación real maior ca esa segue a traxectoria de cálculo para ferramenta inclinada.

## Colisión do mango, do portaferramentas e do útil de suxeición

Ao longo dos movementos inclinados, o verificador contrasta o mango e o portaferramentas da ferramenta co material sen cortar e coa peza, e as bandas do útil de suxeición coa ferramenta, na pose de cada movemento. Un impacto notifícase como impacto do mango (unha vez por movemento). A función Shank avoid das operacións de 5 eixes aparta a pose dese impacto dentro do cono de inclinación Max tilt antes de que se notifique.

Unha operación Rotary Flow cun eixe A que xira xa non recibe un falso rexeitamento "spindle housing strikes a fixture" (a carcasa do fuso golpea un útil de suxeición) cando a pose radial cruza o ecuador da liña de A.

## Reprodución cun eixe xiratorio que xira a peza

Nunha máquina cun eixe xiratorio que xira a peza (por exemplo, unha mesa A), a reprodución da simulación debuxa a cinemática real. A peza, o material en bruto e a suxeición de pezas xiran arredor da liña declarada do eixe xiratorio. A ferramenta permanece vertical. As versións anteriores debuxaban a ferramenta abaneada arredor da súa propia punta. Este é só un cambio de visualización: ningunha comprobación o le. O material en bruto trazado que a reprodución mostra en lugar da simple caixa da peza en bruto tamén xira coa peza, de modo que a caixa, a peza e o material trazado cos cortes están nun mesmo sistema de referencia, en vez de quedar o material en bruto onde estaba mentres a peza xira.

## Reprodución nunha máquina de cabezal inclinable

Nunha máquina de cabezal inclinable na que un eixe xiratorio leva o outro, o posprocesador escribe e a comprobación de percorrido avalía os ángulos das articulacións que resolve a cadea de inclinación. A reprodución da simulación le a mesma solución: a banda xiratoria e os tempos dos tramos usan os ángulos das articulacións, e a lectura dos controis de reprodución indica eses ángulos, non as letras A e B do fluxo de movementos. Unha máquina sen cadea de inclinación non cambia. Isto é só unha visualización e unha estimación de tempo; as palabras posprocesadas non cambian.

<a id="index-swing"></a>

## Xiro de indexación

Antes de que un eixe xiratorio que xira a peza (unha mesa A ou B) se sitúe no seu ángulo, o posprocesador retrae a ferramenta á Z segura da máquina. A continuación, o filtro do posprocesador comproba que a punta da ferramenta a esa altura salve, cunha marxe de 5 mm, o raio que varren arredor da liña do eixe xiratorio o material en bruto, as pezas e a suxeición de pezas que xiran con el. Se a folga é insuficiente, o posprocesado rexéitase cunha mensaxe que nomea a causa.

- Precisa o valor `nose_to_axis` do eixe xiratorio (a distancia desde a punta do fuso ata a liña central na Z segura) no ficheiro de datos da máquina. Un valor non declarado ou non válido provoca o rexeitamento, porque o filtro non pode demostrar que o xiro queda libre.
- Mide o varrido desde o pivote do amarre: un punto da liña do eixe xiratorio (para dous eixes xiratorios que xiran a peza, o punto onde se cortan as súas liñas). O amarre declara onde está a orixe do seu WCS respecto dese pivote: a orixe do WCS menos o pivote, en mm ao longo dos eixes do documento. `[0, 0, 0]` declara que a orixe está no pivote.
  - **Na páxina do amarre.** Prema a fila **Machine** do amarre. Debaixo das filas da liña central do eixe xiratorio, **WCS origin from the rotary pivot** mostra `not stated` ata que o amarre declare o valor. Marque **This setup states its WCS origin from the rotary pivot**: o valor comeza en X 0, Y 0, Z 0 (a orixe no pivote), e a páxina indícao. Escriba outra X, Y ou Z nos campos, na unidade do documento. Cada cambio é un paso de desfacer, e ao desmarcar a caixa bórrase o valor. Un campo rexeita un texto que non sexa un número finito e un valor superior a 100000 mm, e di por que; o valor queda como estaba.
  - **Over MCP.** `set_setup_wcs_from_pivot` recibe `[x, y, z]`, e `null` borra o valor. Rexéitanse unha coordenada que non sexa finita ou que supere 100000 mm, e unha chamada que non cambie nada. `get_rotary_stack` devolve o valor como `stated_wcs_from_pivot`.

  A comprobación da peza varrida fronte á cara de montaxe e aos útiles de suxeición fixos (máis abaixo) usa o mesmo pivote. O posprocesador rexeita un amarre que non declare nada (`rotary pivot not stated`): unha lectura respecto da orixe do WCS pode ser demasiado alta ou demasiado baixa cando o cero peza está na parte superior do material en bruto ou nunha placa.
- Avalía unha liña horizontal do eixe xiratorio (A arredor de X, B arredor de Y). Unha vertical (C) conserva todas as alturas. Unha liña inclinada rexéitase cunha mensaxe que a nomea.
- Non se aplica a un eixe xiratorio que leva o cabezal (un cabezal inclinable).

O filtro tamén comproba a peza varrida fronte á cara de montaxe do eixe xiratorio e aos útiles de suxeición fixos. O valor `axis_to_table` da máquina declara a distancia desde a liña central do eixe xiratorio ata a súa cara de montaxe. Unha colisión fai que se rexeite o posprocesado. Unha altura da cara de montaxe non declarada, ou un elemento fixo de aceiro que a comprobación do raio non pode avaliar, dá un resultado "not judged" (non avaliado) que nomea a causa. Comprobe vostede esas folgas; "not judged" non significa que se superase a comprobación de seguridade.

## Rexeitado ou só advertido

| Condición | Resultado |
|---|---|
| Inclinación nunha máquina sen eixe xiratorio de inclinación | Rexeitado pola comprobación da máquina e polo posprocesador |
| Ángulo do eixe xiratorio fóra do percorrido da máquina | Rexeitado |
| Inclinación fóra dos modos indexados ou simultáneos que admite o posprocesador seleccionado | Rexeitado polo posprocesador; unha advertencia contabilizada bloquea o posprocesado |
| Folga insuficiente no xiro de indexación, ou `nose_to_axis` non declarado | Rexeitado cunha mensaxe que nomea a causa |
| Mango ou portaferramentas dentro da peza ou do material en bruto | Advertencia que bloquea o posprocesado |
| Simulación do material en bruto dun programa con poses | "Not judged" (non avaliado), coa causa nomeada: o motor de columnas non pode avaliar unha ferramenta inclinada, polo que non se afirma que superase a comprobación |
| Peza varrida fronte a unha cara de montaxe declarada ou a un útil de suxeición fixo que o filtro pode avaliar | Unha colisión fai que se rexeite o posprocesado; unha xeometría descoñecida dá "not judged" (non avaliado) |
| Corpo do fuso declarado fronte á xeometría do útil de suxeición | Unha colisión detectada bloquea o posprocesado |
| Fuso ou corpo completo da máquina fronte á peza e ao material en bruto | Non o comproba a comprobación do fuso fronte ao útil de suxeición |

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
