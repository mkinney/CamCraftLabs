+++
title = "Resolución de problemas en Windows"
description = "Probe outro backend gráfico, comprobe un PC que se conxela e recompile un informe de problema útil."
weight = 6
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## A aplicación non arranca ou péchase de inmediato

Probe outro backend gráfico: a vía que CamCraft usa para debuxar a súa xanela. Peche CamCraft, faga clic co botón dereito no seu atallo de Windows, seleccione **Properties** e edite **Target**. Manteña a ruta do executable entre comiñas e engada a opción despois das comiñas de peche. Por exemplo, substituíndo a ruta pola da súa instalación:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Faga clic en **Apply** e inicie ese atallo. Probe os backends un por un:

- `--gpu-backend vulkan` usa Vulkan. Nun adaptador AMD integrado, CamCraft xa proba Vulkan antes que Direct3D 12. Se a pantalla queda en negro coa selección automática, comece por esta opción.
- `--gpu-backend dx12` usa Direct3D 12, a interface gráfica nativa de Windows. Unha tarxeta dedicada, e un portátil híbrido, aínda proban primeiro este backend.
- `--gpu-backend gl` usa OpenGL, outra interface gráfica que pode axudar cando un controlador ten problemas cos outros backends.

Estas opcións non reparan un controlador nin garanten que un backend funcione no seu PC. Anote cales arrancan correctamente. Quite a opción para volver á selección automática. Para unha mensaxe de erro concreta, consulte [Resolución de problemas](@/guide/reference/troubleshooting.md).

## Todo o PC se conxela ou a pantalla mostra “neve”

Un escritorio conxelado ou unha imaxe corrupta na pantalla poden indicar un bloqueo do controlador gráfico ou do hardware provocado mentres CamCraft debuxa a súa vista 3D. Isto é distinto de que se peche só a xanela de CamCraft. O síntoma por si só non permite identificar o compoñente defectuoso. Un informe referíase a un Ryzen 5 de sobremesa con gráficos Radeon integrados; iso non demostra que todos os PC similares teñan o mesmo problema.

Garde o seu traballo antes de facer probas. Probe estas comprobacións en orde, cambiando unha soa cousa cada vez:

1. Instale o controlador gráfico axeitado máis recente de [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) ou [NVIDIA](https://www.nvidia.com/en-us/drivers/), que corresponda ao seu hardware gráfico e á súa versión de Windows. Reinicie e probe de novo.
2. Os gráficos integrados comparten a memoria RAM principal do PC. Se a BIOS ten activado un perfil de memoria **XMP** ou **EXPO**, probe a desactivalo para facer a proba cos axustes estándar da RAM. Anote o axuste orixinal para poder restauralo. Se a placa base ofrece **UMA Frame Buffer Size**, o punto de partida é o seu axuste habitual **Auto**. Probe unha asignación manual de 2–4 GB só se o fabricante da placa a admite e vostede ten RAM suficiente; as opcións dispoñibles e os tamaños axeitados dependen da RAM instalada. Esta é unha proba de diagnóstico, non unha solución demostrada para os bloqueos. Reserva RAM para os gráficos e deixa menos para Windows. Consulte a [guía de AMD sobre UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Consulte a páxina de asistencia do fabricante do PC ou da placa base para ver se hai unha actualización da BIOS. Siga as instrucións dese fabricante para o seu modelo exacto e manteña a alimentación conectada durante toda a actualización.
4. Comprobe as temperaturas da CPU e dos gráficos fronte aos límites do fabricante do hardware. Deteña as probas se as temperaturas superan eses límites. Comprobe a refrixeración e busque asistencia para o hardware se o PC segue inestable.

## Probar o propio PC

Primeiro garde o traballo e peche as outras aplicacións. As probas de esforzo poden bloquear ou reiniciar un PC inestable. Estas ferramentas teñen edicións gratuítas para uso persoal; cítanse como opcións de diagnóstico, sen que CamCraft as avale:

| Ferramenta | Que comproba |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Proba a RAM despois de arrancar desde unha unidade USB. Siga as súas instrucións de preparación da USB; ao gravar a imaxe de proba bórrase a unidade USB seleccionada. |
| [OCCT](https://www.ocbase.com/occt) | Proba a estabilidade da CPU, da RAM e dos gráficos, con monitorización da temperatura. Execute as probas dunha en unha. |
| [HWiNFO64](https://www.hwinfo.com/) | Mostra os sensores do hardware, incluídas as temperaturas da CPU e dos gráficos; por si mesmo non os somete a probas de esforzo. |

Superar unha proba non demostra que todos os compoñentes ou controladores estean en bo estado. Anote os erros e as temperaturas en vez de forzar repetidamente a mesma proba nun PC que se bloquea.

## Que enviarnos

Inclúa a **versión** de CamCraft, a súa versión de Windows, o backend que probou e o paso exacto no que fallou. Indique se só se pechou CamCraft ou se todo o PC deixou de responder. Inclúa o texto do erro e un proxecto pequeno que o reproduza, se pode compartilo.

Prema **Windows+R**, escriba `dxdiag`, prema **Enter** e despois escolla **Save All Information**. O informe describe o seu hardware gráfico e os controladores. Inclúe o **nome do PC**. Lea o informe antes de compartilo e elimine a información persoal que non queira publicar.

CamCraft mantén un ficheiro de rexistro, `%APPDATA%\camcraft\camcraft.log`, e escribe os mesmos diagnósticos no terminal desde o que se inicia. Cada inicio engade contido ao ficheiro. Para atopalo, prema **Windows+R**, escriba `%APPDATA%\camcraft` e prema **Enter**.

Para probar outro backend gráfico, abra **Command Prompt** (`cmd.exe`) e execute o seguinte, usando a ruta do seu executable:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduza o problema e peche CamCraft. Revise o rexistro na procura de información persoal antes de compartilo. Un bloqueo de todo o PC pode impedir que se escriban as últimas mensaxes.

Envíe o informe e o rexistro dispoñible nunha [incidencia de GitHub](https://github.com/NeoTech/Camcraft/issues) ou no [Discord de CamCraft](https://discord.gg/bBWjkAgX5). Os informes enviados alí poden ser públicos.

## Windows en ARM e máquinas virtuais

A versión publicada para Windows é unha compilación x64. Windows 11 en ARM execútaa mediante emulación x64, o que engade sobrecarga. As máquinas virtuais tamén dependen dos adaptadores gráficos e dos controladores que ofrecen a Windows.

Nun caso comunicado, unha máquina virtual ARM de Parallels executou CamCraft cun renderizador por software, que debuxa na CPU e era máis lento. Este é un resultado comunicado desa configuración, non unha garantía de compatibilidade para outras máquinas virtuais ou PC con ARM. Inclúa no seu informe o produto de máquina virtual, a versión de Windows e o adaptador gráfico.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
