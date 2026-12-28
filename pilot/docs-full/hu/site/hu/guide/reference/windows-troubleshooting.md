+++
title = "Windows hibaelhárítás"
description = "Próbáljon ki másik grafikus háttérrendszert, ellenőrizze a lefagyó PC-t, és állítson össze hasznos hibajelentést."
weight = 6
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Az alkalmazás nem indul el, vagy azonnal bezárul

Próbáljon ki másik grafikus háttérrendszert (backendet): ez az az út, amelyen a CamCraft az ablakát kirajzolja. Zárja be a CamCraftot, kattintson a jobb gombbal a Windows-parancsikonjára, válassza a **Properties** elemet, és szerkessze a **Target** mezőt. A végrehajtható fájl elérési útját hagyja idézőjelek között, és a kapcsolót a záró idézőjel után írja. Például, az elérési utat a saját telepítésére cserélve:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Kattintson a **Apply** gombra, és indítsa el azt a parancsikont. Egyszerre egy háttérrendszert próbáljon ki:

- A `--gpu-backend vulkan` a Vulkan grafikus felületet használja. Integrált AMD adapteren a CamCraft már eleve a Direct3D 12 előtt próbálja ki a Vulkant. Ha automatikus kiválasztásnál a képernyő elsötétül, kezdje ezzel a kapcsolóval.
- A `--gpu-backend dx12` a Direct3D 12-t használja, a Windows natív grafikus felületét. A dedikált videokártya és a hibrid laptop továbbra is először ezt a háttérrendszert próbálja ki.
- A `--gpu-backend gl` az OpenGL-t használja, egy további grafikus felületet, amely segíthet, ha az illesztőprogramnak gondja van a többi háttérrendszerrel.

Ezek a kapcsolók nem javítják meg az illesztőprogramot, és nem garantálják, hogy egy háttérrendszer működik az Ön PC-jén. Jegyezze fel, melyek indulnak el sikeresen. Az automatikus választáshoz való visszatéréshez távolítsa el a kapcsolót. Ha megnevezett hibaüzenetet kap, lásd: [Hibaelhárítás](@/guide/reference/troubleshooting.md).

## Az egész PC lefagy, vagy a képernyőn „hó” látható

A lefagyott asztal vagy a torz kép a grafikus illesztőprogram vagy a hardver olyan lefagyására utalhat, amely akkor következik be, amikor a CamCraft a 3D nézetét rajzolja. Ez eltér attól, amikor csak a CamCraft ablaka záródik be. A tünet alapján önmagában nem azonosítható a hibás alkatrész. Az egyik bejelentés egy alaplapra integrált Radeon grafikával rendelkező asztali Ryzen 5 gépre vonatkozott; ez nem bizonyítja, hogy minden hasonló PC-n ugyanez a probléma.

A tesztelés előtt mentse a munkáját. Végezze el ezeket az ellenőrzéseket sorrendben, egyszerre csak egy dolgot változtatva:

1. Telepítse a legfrissebb megfelelő grafikus illesztőprogramot innen: [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) vagy [NVIDIA](https://www.nvidia.com/en-us/drivers/), a grafikus hardverének és a Windows verziójának megfelelően. Indítsa újra a gépet, és próbálja meg ismét.
2. Az integrált grafika a PC fő RAM-ját használja. Ha a BIOS-ban be van kapcsolva egy **XMP** vagy **EXPO** memóriaprofil, próbálja meg kikapcsolni, hogy a szabványos RAM-beállításokkal tesztelhessen. Jegyezze fel az eredeti beállítást, hogy vissza tudja állítani. Ha az alaplap kínál **UMA Frame Buffer Size** beállítást, a szokásos **Auto** érték a kiindulópont. Kézi 2–4 GB-os lefoglalást csak akkor próbáljon, ha az alaplap gyártója támogatja, és elegendő RAM-mal rendelkezik; a választható lehetőségek és a megfelelő méretek a beépített RAM-tól függenek. Ez diagnosztikai próba, nem a lefagyás bizonyított megoldása. RAM-ot foglal le a grafika számára, és kevesebbet hagy a Windowsnak. Lásd az [AMD UMA-útmutatóját](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Keressen BIOS-frissítést a PC vagy az alaplap gyártójának támogatási oldalán. Kövesse a gyártónak az Ön pontos modelljére vonatkozó utasításait, és a frissítés teljes ideje alatt biztosítsa a tápellátást.
4. Ellenőrizze a CPU és a grafika hőmérsékletét a hardver gyártója által megadott határértékekhez képest. Hagyja abba a tesztelést, ha a hőmérséklet ezek fölé emelkedik. Ellenőrizze a hűtést, és ha a PC továbbra is instabil, kérjen hardvertámogatást.

## Magának a PC-nek a tesztelése

Először mentse a munkáját, és zárja be a többi alkalmazást. A terheléses tesztek lefagyaszthatják vagy újraindíthatják az instabil PC-t. Ezeknek a programoknak személyes használatra ingyenes változatuk is van; diagnosztikai lehetőségként nevezzük meg őket, a CamCraft nem ajánlja hivatalosan egyiket sem:

| Eszköz | Mit ellenőriz |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | USB-meghajtóról indítva teszteli a RAM-ot. Kövesse az USB előkészítésére vonatkozó utasításait; a tesztlemezkép kiírása törli a kiválasztott USB-meghajtót. |
| [OCCT](https://www.ocbase.com/occt) | A CPU, a RAM és a grafika stabilitását teszteli, hőmérséklet-felügyelettel. Egyszerre csak egy tesztet futtasson. |
| [HWiNFO64](https://www.hwinfo.com/) | Megjeleníti a hardverérzékelők adatait, köztük a CPU és a grafika hőmérsékletét; maga nem végez rajtuk terheléses tesztet. |

A sikeres teszt nem bizonyítja, hogy minden alkatrész vagy illesztőprogram hibátlan. Jegyezze fel a hibákat és a hőmérsékleteket, ahelyett hogy a lefagyó PC-t ismételten ugyanazon a teszten erőltetné végig.

## Mit küldjön el nekünk

Adja meg a CamCraft **version** adatát, a Windows verzióját, a kipróbált grafikus háttérrendszert és pontosan azt a lépést, amelynél a hiba jelentkezett. Írja meg, hogy csak a CamCraft záródott be, vagy az egész PC nem reagált tovább. Mellékelje a hibaüzenet szövegét és egy kis projektet, amely előidézi a hibát, ha meg tud osztani ilyet.

Nyomja meg a **Windows+R** billentyűket, írja be: `dxdiag`, nyomja meg az **Enter** billentyűt, majd válassza a **Save All Information** lehetőséget. A jelentés leírja a grafikus hardvert és az illesztőprogramokat. Tartalmazza a **PC name** adatot is. Megosztás előtt olvassa el a jelentést, és távolítsa el azokat a személyes adatokat, amelyeket nem akar nyilvánosságra hozni.

A CamCraft naplófájlt vezet (`%APPDATA%\camcraft\camcraft.log`), és ugyanezeket a diagnosztikai adatokat kiírja az indító terminálba is. Minden indítás hozzáfűz a fájlhoz. A megkereséséhez nyomja meg a **Windows+R** billentyűket, írja be: `%APPDATA%\camcraft`, majd nyomja meg az **Enter** billentyűt.

Másik grafikus háttérrendszer kipróbálásához nyissa meg a **Command Prompt** ablakot (`cmd.exe`), és futtassa a következőt a saját végrehajtható fájljának elérési útjával:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Idézze elő újra a problémát, majd zárja be a CamCraftot. Megosztás előtt nézze át a naplót, nincs-e benne személyes adat. Az egész PC lefagyása megakadályozhatja az utolsó üzenetek kiírását.

A jelentést és a rendelkezésre álló naplót [GitHub-hibajegyben](https://github.com/NeoTech/Camcraft/issues) vagy a [CamCraft Discordon](https://discord.gg/bBWjkAgX5) küldje el. Az ott közzétett jelentések nyilvánosak lehetnek.

## Windows ARM-on és virtuális gépeken

A Windows-kiadás x64-es fordítás. Az ARM-alapú Windows 11 x64-emulációval futtatja, ami többletterhelést okoz. A virtuális gépek esetében az is számít, hogy milyen grafikus adaptereket és illesztőprogramokat tesznek elérhetővé a Windows számára.

Egy bejelentett Parallels ARM virtuális gépen a CamCraft szoftveres megjelenítővel futott, amely a CPU-n rajzol, és lassabb volt. Ez az adott konfigurációból származó bejelentett eredmény, nem kompatibilitási garancia más virtuális gépekre vagy ARM-alapú PC-kre. A jelentésben adja meg a virtuálisgép-terméket, a Windows verzióját és a grafikus adaptert.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
