> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operación de mecanizado con palpador: dónde guarda el resultado cada postprocesado

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

La operación de mecanizado con palpador toca la pieza con un palpador de contacto y la mide. En los modos **Bore** y **Boss** mide el centro del elemento en X e Y, y también el error de diámetro en X e Y: la anchura medida menos el diámetro nominal, en la unidad del programa (mm o pulgadas). Un error positivo significa que el elemento es mayor que el nominal; un error negativo, que es menor.

El programa guarda cada valor en un parámetro del control numérico. La tabla indica los parámetros de cada postprocesado. En un agujero o un saliente, las desviaciones del centro son los dos primeros parámetros (X y después Y), y los errores de diámetro son los dos siguientes.

| Postprocesado | Desviación del centro X, Y | Error de diámetro X, Y | Dónde se leen los valores |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Una línea `DEBUG` por cada valor, sin parada |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Una línea `DEBUG` por cada valor, sin parada |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Si la operación solo mide: la parada `#3006` los nombra |
| Haas | `#190`, `#191` | `#192`, `#193` | Si la operación solo mide: la parada `#3006` los nombra |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Si la operación solo mide: la parada `#3006` los nombra |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Si la operación solo mide: la parada `#3006` los nombra |
| Mazak | `#190`, `#191` | `#192`, `#193` | Si la operación solo mide: el comentario de parada antes de `M00` los nombra |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Si la operación solo mide: el `MSG` antes de `M0` los nombra |

- En el postprocesado Haas, el primer parámetro es la opción de postprocesado `probeResultVar` (190 si no está definida). Los errores de diámetro van a continuación de las desviaciones: con `probeResultVar` 500 son `#502` y `#503`. Un valor que fuera a quedar fuera de las variables comunes (`#100`-`#199`, `#500`-`#999`) o en una variable de disparo se rechaza durante el postprocesado.
- Los controles numéricos de tipo Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) y el Siemens 840D solo muestran un mensaje con una parada. Cuando la operación de mecanizado define un corrector de trabajo, el programa no se detiene para mostrar los valores: lea los parámetros en la página de variables del control numérico.
- El error de diámetro solo se notifica. No tiene ninguna comprobación de tolerancia, y no cambia ningún corrector de trabajo ni ningún corrector de herramienta.
- Una ranura o un rectángulo que se mide en un solo eje tiene una única desviación y un único error de diámetro: en una ranura en Y son `#190` y `#191`.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
