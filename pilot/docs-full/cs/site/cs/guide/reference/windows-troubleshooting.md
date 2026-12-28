+++
title = "Řešení potíží ve Windows"
description = "Vyzkoušejte jiný grafický backend, zkontrolujte zamrzající počítač a shromážděte užitečné hlášení o problému."
weight = 6
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Aplikace se nespustí nebo se hned zavře

Vyzkoušejte jiný grafický backend: způsob, jakým CamCraft vykresluje své okno. Zavřete CamCraft, klikněte pravým tlačítkem na jeho zástupce ve Windows, vyberte **Properties** a upravte pole **Target**. Cestu ke spustitelnému souboru ponechte v uvozovkách a volbu přidejte za koncové uvozovky. Například takto, přičemž cestu nahraďte cestou ke své instalaci:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Klikněte na **Apply** a spusťte tohoto zástupce. Zkoušejte vždy jen jeden backend:

- `--gpu-backend vulkan` používá Vulkan. U integrovaného adaptéru AMD CamCraft už zkouší Vulkan před Direct3D 12. Pokud při automatickém výběru obrazovka zčerná, spusťte aplikaci s touto volbou.
- `--gpu-backend dx12` používá Direct3D 12, nativní grafické rozhraní systému Windows. Samostatná grafická karta a hybridní notebook stále zkoušejí toto rozhraní jako první.
- `--gpu-backend gl` používá OpenGL, další grafické rozhraní, které může pomoci, když má ovladač potíže s ostatními backendy.

Tyto volby neopraví ovladač ani nezaručují, že backend bude na vašem počítači fungovat. Zaznamenejte si, se kterými se aplikace úspěšně spustí. Chcete-li se vrátit k automatickému výběru, volbu odstraňte. Pokud se zobrazí konkrétní chybové hlášení, viz [Řešení potíží](@/guide/reference/troubleshooting.md).

## Celý počítač zamrzá nebo se na obrazovce objevuje „sníh“

Zamrzlá plocha nebo poškozený obraz mohou znamenat zaseknutí grafického ovladače nebo hardwaru, k němuž došlo ve chvíli, kdy CamCraft vykresluje svůj 3D pohled. To se liší od situace, kdy se zavře pouze okno CamCraft. Ze samotného příznaku nelze určit vadnou komponentu. Jedno hlášení se týkalo stolního počítače s procesorem Ryzen 5 a integrovanou grafikou Radeon; to nedokazuje, že každý podobný počítač má stejný problém.

Před testováním si uložte práci. Tyto kontroly provádějte v uvedeném pořadí a vždy měňte jen jednu věc:

1. Nainstalujte nejnovější vhodný grafický ovladač od společnosti [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) nebo [NVIDIA](https://www.nvidia.com/en-us/drivers/) odpovídající vašemu grafickému hardwaru a verzi Windows. Restartujte počítač a zkuste to znovu.
2. Integrovaná grafika sdílí hlavní paměť RAM počítače. Pokud máte v systému BIOS zapnutý paměťový profil **XMP** nebo **EXPO**, zkuste jej vypnout a testovat se standardním nastavením RAM. Zaznamenejte si původní nastavení, abyste ho mohli obnovit. Pokud základní deska nabízí volbu **UMA Frame Buffer Size**, výchozím bodem je její obvyklé nastavení **Auto**. Ruční přidělení 2–4 GB zkoušejte pouze tehdy, pokud to výrobce desky podporuje a máte dostatek RAM; dostupné možnosti a vhodné velikosti závisejí na nainstalované RAM. Jde o diagnostický pokus, nikoli o ověřenou opravu zamrzání. Vyhradí paměť RAM pro grafiku a pro Windows jí zůstane méně. Viz [pokyny společnosti AMD k UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Na stránce podpory výrobce počítače nebo základní desky zjistěte, zda je k dispozici aktualizace systému BIOS. Postupujte podle pokynů tohoto výrobce pro svůj přesný model a po celou dobu aktualizace zajistěte nepřerušené napájení.
4. Porovnejte teploty procesoru a grafiky s mezními hodnotami výrobce hardwaru. Pokud teploty stoupnou nad tyto meze, testování ukončete. Zkontrolujte chlazení, a pokud počítač zůstává nestabilní, vyhledejte hardwarovou podporu.

## Testování samotného počítače

Nejprve si uložte práci a zavřete ostatní aplikace. Zátěžové testy mohou nestabilní počítač nechat zamrznout nebo ho restartovat. Tyto nástroje mají bezplatné verze pro osobní použití; uvádíme je pouze jako diagnostické možnosti, CamCraft se za ně nezaručuje:

| Nástroj | Co kontroluje |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testuje RAM po spuštění počítače z jednotky USB. Postupujte podle jeho pokynů k přípravě USB; zápis testovacího obrazu vymaže vybranou jednotku USB. |
| [OCCT](https://www.ocbase.com/occt) | Testuje stabilitu procesoru, RAM a grafiky a přitom sleduje teploty. Spouštějte vždy jen jeden test. |
| [HWiNFO64](https://www.hwinfo.com/) | Zobrazuje údaje hardwarových snímačů včetně teplot procesoru a grafiky; sám o sobě je zátěžově netestuje. |

Úspěšný test nedokazuje, že je každá komponenta nebo ovladač v pořádku. Raději zaznamenávejte chyby a teploty, než abyste zamrzající počítač opakovaně nutili procházet stejným testem.

## Co nám poslat

Uveďte **verzi** CamCraft, svou verzi Windows, který backend jste vyzkoušeli a přesný krok, ve kterém došlo k selhání. Napište, zda se zavřel pouze CamCraft, nebo přestal reagovat celý počítač. Přiložte text chyby a malý projekt, který ji vyvolá, pokud jej můžete sdílet.

Stiskněte **Windows+R**, napište `dxdiag`, stiskněte **Enter** a poté zvolte **Save All Information**. Zpráva popisuje váš grafický hardware a ovladače. Obsahuje položku **PC name**. Před sdílením si zprávu přečtěte a odstraňte osobní údaje, které nechcete zveřejnit.

CamCraft vede soubor protokolu `%APPDATA%\camcraft\camcraft.log` a stejnou diagnostiku vypisuje do terminálu, ze kterého byl spuštěn. Každé spuštění do souboru přidává další záznamy. Chcete-li jej najít, stiskněte **Windows+R**, napište `%APPDATA%\camcraft` a stiskněte **Enter**.

Chcete-li vyzkoušet jiný grafický backend, otevřete **Command Prompt** (`cmd.exe`) a spusťte následující příkaz s cestou ke svému spustitelnému souboru:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Vyvolejte problém znovu a zavřete CamCraft. Před sdílením protokolu zkontrolujte, zda neobsahuje osobní údaje. Zamrznutí celého počítače může zabránit zápisu posledních zpráv.

Zprávu a dostupný protokol pošlete formou [hlášení na GitHubu](https://github.com/NeoTech/Camcraft/issues) nebo na [Discord CamCraft](https://discord.gg/bBWjkAgX5). Hlášení tam mohou být veřejná.

## Windows na platformě ARM a virtuální počítače

Vydání pro Windows je sestavení x64. Windows 11 na ARM ho spouští pomocí emulace x64, což přidává režii. Virtuální stroje také závisejí na grafických adaptérech a ovladačích, které zpřístupňují systému Windows.

U jednoho nahlášeného virtuálního stroje Parallels ARM běžel CamCraft se softwarovým vykreslováním, které kreslí na CPU a bylo pomalejší. Jde o nahlášený výsledek z dané konfigurace, ne o záruku kompatibility pro jiné virtuální stroje nebo počítače s ARM. V hlášení uveďte virtualizační produkt, verzi Windows a grafický adaptér.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
