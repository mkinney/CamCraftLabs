+++
title = "Resolució de problemes al Windows"
description = "Proveu un altre backend gràfic, comproveu un PC que es penja i recopileu un informe de problema útil."
weight = 6
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## L'aplicació no s'inicia o es tanca de seguida

Proveu un altre backend gràfic: la via que CamCraft fa servir per dibuixar la seva finestra. Tanqueu CamCraft, feu clic amb el botó dret a la seva drecera del Windows, seleccioneu **Properties** i editeu **Target**. Deixeu el camí de l'executable entre cometes i afegiu l'opció després de les cometes de tancament. Per exemple, substituint el camí pel de la vostra instal·lació:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Feu clic a **Apply** i inicieu aquesta drecera. Proveu els backends d'un en un:

- `--gpu-backend vulkan` fa servir Vulkan. En un adaptador AMD integrat, CamCraft ja prova Vulkan abans que Direct3D 12. Si la pantalla es queda negra amb la selecció automàtica, inicieu amb aquesta opció.
- `--gpu-backend dx12` fa servir Direct3D 12, la interfície gràfica nativa del Windows. Una targeta dedicada, i un portàtil híbrid, encara proven primer aquest motor gràfic.
- `--gpu-backend gl` fa servir OpenGL, una altra interfície gràfica que pot ajudar quan un controlador té problemes amb els altres backends.

Aquestes opcions no reparen cap controlador ni garanteixen que un backend funcioni al vostre PC. Apunteu quins s'inicien correctament. Traieu l'opció per tornar a la selecció automàtica. Si apareix un missatge d'error concret, vegeu [Resolució de problemes](@/guide/reference/troubleshooting.md).

## Tot el PC es penja o la pantalla mostra «neu»

Un escriptori congelat o una imatge corrompuda a la pantalla poden indicar que el controlador gràfic o el maquinari s'han penjat mentre CamCraft dibuixava la seva vista 3D. Això és diferent del cas en què només es tanca la finestra de CamCraft. El símptoma per si sol no permet identificar el component defectuós. Un dels informes era d'un Ryzen 5 de sobretaula amb gràfics Radeon integrats; això no demostra que tots els PC semblants tinguin el mateix problema.

Deseu la feina abans de fer proves. Proveu aquestes comprovacions en ordre, canviant una sola cosa cada vegada:

1. Instal·leu el controlador gràfic adequat més recent d'[AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) o [NVIDIA](https://www.nvidia.com/en-us/drivers/), que correspongui al vostre maquinari gràfic i a la versió del Windows. Reinicieu i torneu-ho a provar.
2. Els gràfics integrats comparteixen la memòria RAM principal del PC. Si la BIOS té activat un perfil de memòria **XMP** o **EXPO**, proveu de desactivar-lo per fer la prova amb els ajustos estàndard de la RAM. Anoteu l'ajust original perquè el pugueu restaurar. Si la placa base ofereix **UMA Frame Buffer Size**, el seu ajust habitual **Auto** és el punt de partida. Proveu una assignació manual de 2–4 GB només si el fabricant de la placa l'admet i teniu prou RAM; les opcions disponibles i les mides adequades depenen de la RAM instal·lada. Això és una prova de diagnòstic, no una solució demostrada de les congelacions. Reserva RAM per als gràfics i en deixa menys per al Windows. Consulteu [les indicacions d'AMD sobre UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Consulteu la pàgina d'assistència del fabricant del PC o de la placa base per veure si hi ha una actualització de la BIOS. Seguiu les instruccions d'aquest fabricant per al vostre model exacte i mantingueu l'alimentació connectada durant tota l'actualització.
4. Comproveu les temperatures de la CPU i dels gràfics respecte als límits del fabricant del maquinari. Atureu les proves si les temperatures superen aquests límits. Comproveu la refrigeració i busqueu assistència tècnica de maquinari si el PC continua inestable.

## Proves del mateix PC

Primer deseu la feina i tanqueu les altres aplicacions. Les proves d'estrès poden congelar o reiniciar un PC inestable. Aquestes eines tenen edicions gratuïtes per a ús personal; s'esmenten com a opcions de diagnòstic, sense que CamCraft les avali:

| Eina | Què comprova |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Prova la RAM després d'arrencar des d'una unitat USB. Seguiu les seves instruccions per preparar l'USB; en escriure la imatge de prova s'esborra la unitat USB seleccionada. |
| [OCCT](https://www.ocbase.com/occt) | Prova l'estabilitat de la CPU, la RAM i els gràfics, amb control de la temperatura. Executeu les proves d'una en una. |
| [HWiNFO64](https://www.hwinfo.com/) | Mostra els sensors del maquinari, incloses les temperatures de la CPU i dels gràfics; per si mateix no els sotmet a proves d'estrès. |

Superar una prova no demostra que tots els components o controladors estiguin en bon estat. Anoteu els errors i les temperatures en lloc de forçar repetidament un PC que es congela a fer la mateixa prova.

## Què ens heu d'enviar

Indiqueu la **versió** de CamCraft, la vostra versió del Windows, quin motor gràfic heu provat i el pas exacte en què ha fallat. Digueu si només s'ha tancat CamCraft o si tot el PC ha deixat de respondre. Incloeu el text de l'error i un projecte petit que el reprodueixi, si en podeu compartir un.

Premeu **Windows+R**, escriviu `dxdiag`, premeu **Enter** i, tot seguit, trieu **Save All Information**. L'informe descriu el maquinari gràfic i els controladors. Inclou el **PC name**. Llegiu l'informe abans de compartir-lo i traieu-ne la informació personal que no vulgueu publicar.

CamCraft manté un fitxer de registre, `%APPDATA%\camcraft\camcraft.log`, i escriu els mateixos diagnòstics al terminal des del qual s'inicia. Cada inici afegeix contingut al fitxer. Per trobar-lo, premeu **Windows+R**, escriviu `%APPDATA%\camcraft` i premeu **Enter**.

Per provar un altre motor gràfic, obriu **Command Prompt** (`cmd.exe`) i executeu l'ordre següent amb el camí del vostre executable:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduïu el problema i tanqueu CamCraft. Reviseu el registre per si conté informació personal abans de compartir-lo. Una congelació de tot el PC pot impedir que s'escriguin els darrers missatges.

Envieu l'informe i el registre disponible en una [incidència de GitHub](https://github.com/NeoTech/Camcraft/issues) o al [Discord de CamCraft](https://discord.gg/bBWjkAgX5). Els informes que s'hi envien poden ser públics.

## Windows on ARM i màquines virtuals

La versió per al Windows és una compilació x64. El Windows 11 on ARM l'executa mitjançant emulació x64, cosa que afegeix una sobrecàrrega. Les màquines virtuals també depenen dels adaptadors gràfics i dels controladors que exposen al Windows.

En un cas comunicat, una màquina virtual ARM de Parallels va executar CamCraft amb un renderitzador per programari, que dibuixa amb la CPU i era més lent. Aquest és un resultat comunicat d'aquella configuració, no una garantia de compatibilitat per a altres màquines virtuals o PC ARM. Incloeu a l'informe el producte de màquina virtual, la versió del Windows i l'adaptador gràfic.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
