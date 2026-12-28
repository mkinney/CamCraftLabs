+++
title = "Solución de problemas en Windows"
description = "Pruebe otro backend gráfico, compruebe un PC que se bloquea y reúna un informe de problema útil."
weight = 6
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## La aplicación no arranca o se cierra enseguida

Pruebe otro backend gráfico: la vía que CamCraft usa para dibujar su ventana. Cierre CamCraft, haga clic con el botón derecho en su acceso directo de Windows, seleccione **Properties** y edite **Target**. Mantenga la ruta del ejecutable entre comillas y añada la opción después de las comillas de cierre. Por ejemplo, sustituyendo la ruta por la de su instalación:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Haga clic en **Apply** e inicie ese acceso directo. Pruebe los backends de uno en uno:

- `--gpu-backend vulkan` usa Vulkan. En un adaptador AMD integrado, CamCraft ya prueba Vulkan antes que Direct3D 12. Si la pantalla se queda en negro con la selección automática, arranque con esta opción.
- `--gpu-backend dx12` usa Direct3D 12, la interfaz gráfica nativa de Windows. Una tarjeta gráfica dedicada, y un portátil con gráficos híbridos, siguen probando primero este backend.
- `--gpu-backend gl` usa OpenGL, otra interfaz gráfica que puede ayudar cuando un controlador tiene problemas con los demás backends.

Estas opciones no reparan un controlador ni garantizan que un backend funcione en su PC. Anote cuáles arrancan correctamente. Quite la opción para volver a la selección automática. Si aparece un mensaje de error concreto, consulte [Solución de problemas](@/guide/reference/troubleshooting.md).

## Todo el PC se bloquea o la pantalla muestra «nieve»

Un escritorio bloqueado o una imagen corrupta en pantalla pueden indicar un bloqueo del controlador gráfico o del hardware provocado mientras CamCraft dibuja su vista 3D. Esto es distinto de que se cierre solo la ventana de CamCraft. El síntoma por sí solo no permite identificar el componente defectuoso. En un caso notificado se trataba de un PC de sobremesa con Ryzen 5 y gráficos Radeon integrados; eso no demuestra que todos los PC similares tengan el mismo problema.

Guarde su trabajo antes de hacer pruebas. Haga estas comprobaciones en orden, cambiando una sola cosa cada vez:

1. Instale el controlador gráfico adecuado más reciente de [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) o [NVIDIA](https://www.nvidia.com/en-us/drivers/), según su hardware gráfico y su versión de Windows. Reinicie y vuelva a probar.
2. Los gráficos integrados comparten la RAM principal del PC. Si su BIOS tiene activado un perfil de memoria **XMP** o **EXPO**, pruebe a desactivarlo para hacer pruebas con los ajustes estándar de la RAM. Anote el ajuste original para poder restaurarlo. Si la placa base ofrece **UMA Frame Buffer Size**, su ajuste habitual **Auto** es el punto de partida. Pruebe una asignación manual de 2–4 GB solo si el fabricante de la placa lo admite y tiene suficiente RAM; las opciones disponibles y los tamaños adecuados dependen de la RAM instalada. Es una prueba de diagnóstico, no una solución demostrada para los bloqueos. Reserva RAM para los gráficos y deja menos para Windows. Consulte la [guía de AMD sobre UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Busque una actualización de la BIOS en la página de soporte del fabricante del PC o de la placa base. Siga las instrucciones de ese fabricante para su modelo exacto y mantenga la alimentación conectada durante toda la actualización.
4. Compare las temperaturas de la CPU y de los gráficos con los límites del fabricante del hardware. Detenga las pruebas si las temperaturas suben por encima de esos límites. Revise la refrigeración y acuda al soporte de hardware si el PC sigue siendo inestable.

## Probar el propio PC

Antes, guarde su trabajo y cierre las demás aplicaciones. Las pruebas de estrés pueden bloquear o reiniciar un PC inestable. Estas herramientas tienen ediciones gratuitas para uso personal; se mencionan como opciones de diagnóstico, sin que CamCraft las respalde:

| Herramienta | Qué comprueba |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Prueba la RAM tras arrancar desde una unidad USB. Siga sus instrucciones para preparar el USB; al grabar la imagen de prueba se borra la unidad USB seleccionada. |
| [OCCT](https://www.ocbase.com/occt) | Prueba la estabilidad de la CPU, la RAM y los gráficos, con supervisión de la temperatura. Ejecute las pruebas de una en una. |
| [HWiNFO64](https://www.hwinfo.com/) | Muestra los sensores del hardware, incluidas las temperaturas de la CPU y de los gráficos; no los somete por sí mismo a pruebas de estrés. |

Superar una prueba no demuestra que todos los componentes o controladores estén en buen estado. Anote los errores y las temperaturas en lugar de forzar repetidamente un PC que se bloquea con la misma prueba.

## Qué debe enviarnos

Incluya la **versión** de CamCraft, su versión de Windows, qué backend probó y el paso exacto en el que falló. Indique si solo se cerró CamCraft o si todo el PC dejó de responder. Incluya el texto del error y un proyecto pequeño que lo reproduzca, si puede compartir uno.

Pulse **Windows+R**, escriba `dxdiag`, pulse **Enter** y, a continuación, elija **Save All Information**. El informe describe su hardware gráfico y sus controladores. Incluye el **PC name**. Lea el informe antes de compartirlo y elimine la información personal que no quiera publicar.

CamCraft mantiene un archivo de registro, `%APPDATA%\camcraft\camcraft.log`, y escribe los mismos diagnósticos en el terminal desde el que se inicia. Cada arranque añade contenido al archivo. Para encontrarlo, pulse **Windows+R**, escriba `%APPDATA%\camcraft` y pulse **Enter**.

Para probar un backend gráfico diferente, abra **Command Prompt** (`cmd.exe`) y ejecute lo siguiente, usando la ruta de su ejecutable:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduzca el problema y cierre CamCraft. Revise el registro en busca de información personal antes de compartirlo. Un bloqueo de todo el PC puede impedir que se escriban los últimos mensajes.

Envíe el informe y el registro disponible en una [incidencia de GitHub](https://github.com/NeoTech/Camcraft/issues) o en el [Discord de CamCraft](https://discord.gg/bBWjkAgX5). Los informes publicados allí pueden ser públicos.

## Windows en ARM y máquinas virtuales

La versión para Windows es una compilación x64. Windows 11 en ARM la ejecuta mediante emulación x64, lo que añade sobrecarga. Las máquinas virtuales también dependen de los adaptadores gráficos y controladores que exponen a Windows.

Según un informe, una máquina virtual ARM de Parallels ejecutó CamCraft con un renderizador por software, que dibuja con la CPU y fue más lento. Es un resultado comunicado de esa configuración, no una garantía de compatibilidad para otras máquinas virtuales o PC con ARM. Incluya en su informe el producto de máquina virtual, la versión de Windows y el adaptador gráfico.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
