+++
title = "Od modelu ke stroji"
description = "Jak se součást dostane od 3D modelu k pohybujícímu se stroji: CAD, CAM, postprocesor, řídicí systém a stroj, a kam patří soubor stroje (.mch) a postprocesor (.cps)."
weight = 0
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka odpovídá na otázky, které noví uživatelé kladou nejdříve. Co je postprocesor? Čím se liší od souboru stroje? Který postprocesor se hodí k mému řídicímu systému? Který soubor si mám přinést ze svého CAD programu? Kam patří 3D tisk? Každý oddíl odkazuje na stránku s podrobnostmi.

<a id="the-five-steps"></a>

## Pět kroků

Součást prochází pěti kroky. Každý krok předává jednu věc dalšímu.

| Krok | Co dělá | Příklady | Předává dál |
|---|---|---|---|
| 1. **CAD** | Kreslí tvar. O nástrojích ani strojích nic neví. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Nastavuje polotovar, upínání obrobku, nástroje a operace. Generuje dráhu nástroje a potom ji zkontroluje na zaříznutí do dílu a kolize. | CamCraft | CL data (uvnitř projektu), uložená jako `.cc` |
| 3. **Post** | Převádí neutrální dráhu nástroje do dialektu G-kódu jednoho řídicího systému: slova, formát čísel, hlavička, výměna nástroje, chladicí kapalina. | Postprocesory `.cps` dodávané s CamCraft | G-kód (`.nc` a další přípony) |
| 4. **Řídicí systém** | Čte G-kód řádek po řádku a řídí motory. Každá značka používá vlastní dialekt a odmítá to, co nezná. | PathPilot, Mach3 a Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Běžící program s ofsety zadanými obsluhou |
| 5. **Machine** | Osy, vřeteno nebo drát, výměník nástrojů, stůl rotační osy. O tom, co je možné, rozhoduje velikost stroje a jeho meze. | Tormach, Sienci AltMill, Haas | Třísky (nebo jiskry) |

CamCraft pokrývá kroky 2 a 3. CAD program pokrývá krok 1. Kroky 4 a 5 patří dílně: řídicí systém se dodává se strojem.

Postprocesor je překladač a nic víc. Pokud je dráha nástroje chybná, postprocesor věrně zapíše chybný kód. Proto CamCraft program před postprocesováním zkontroluje. Viz [Postprocesování](@/guide/check-and-post/posting.md) a [Zvláštnosti postprocesorů a strojů](@/guide/fundamentals/post-and-machine.md).

## Dialogové programování: zkratka přímo u stroje

**Dialogové programování** přeskakuje kroky 1 až 3. Obsluha na řídicím systému vyplní formulář pro jednoduchou práci (čelní frézování bloku, obdélníková kapsa, vrtání roztečné kružnice, řezání závitu) a řídicí systém si G-kód napíše sám. Není tu žádný CAD model, žádný CAM ani postprocesor.

- **Hodí se pro:** rychlé jednorázové kusy a jednoduché tvary. U stroje je to rychlé a není potřeba žádný počítač.
- **CAD a CAM raději použijte pro:** skutečné 3D tvary, mnoho operací, opakované díly a všechno, co chcete před prvním řezem nasimulovat a zkontrolovat na zaříznutí do dílu.

Příklady dialogových řídicích systémů jsou PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS a dialogová část řídicího systému drátové řezačky Sodick. Mnoho dílen používá obojí: dialogové programování pro rychlé práce, CAM pro zbytek. CamCraft nenahrazuje dialogový řídicí systém.

## Druhy CNC strojů

Pět kroků je stejných pro každý druh stroje. Liší se to, jak stroj odebírá materiál, a tedy i to, které operace, soubor stroje a postprocesor potřebujete. Stránka [Typy strojů](@/guide/check-and-post/machines.md) uvádí, co který druh umožňuje.

| Typ | Materiál odebírá | Příklady strojů | V CamCraft |
|---|---|---|---|
| Frézka (3 osy) | rotující fréza, součást pevná | Tormach 770MX a 1100MX, Haas VF-2, Makera Carvera, frézky s LinuxCNC | Ano |
| Frézka se 4. nebo 5. osou | fréza a k tomu stůl rotační osy nebo naklápěcí hlava | Tormach s microARC 4 | Ano: 3+1, 4osé a 5osé (viz [Víceosové obrábění](@/guide/multi-axis/_index.md)) |
| Router | rychloběžné vřeteno nad velkým plochým stolem | Sienci AltMill, Tormach 24R | Ano |
| Soustruh | pevný nástroj, součást rotuje | Tormach 8L, 15L, 15LX | Ano: soustružení (viz [Soustružení](@/guide/operations/operations-turning.md)) |
| Plazma | elektrický oblouk procházející plechem | Tormach 1300PL | Ano (viz [Plazma](@/guide/operations/operations-plasma.md)) |
| Vodní paprsek | vysokotlaký paprsek vody s abrazivem | Soubory strojů s vodním paprskem, které si napíšete | Profilová operace Waterjet Profile a postprocesor `waterjet-iso.cps`. Žádný soubor stroje s vodním paprskem se nedodává. Viz [Vodní paprsek](@/guide/operations/operations-waterjet.md). |
| Drátová EDM | jiskry z tenkého drátu, součást ve vodě | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Ano: obrys drátem (Wire Contour). Postprocesory pro drát jsou uvedeny v části [Postprocesování](@/guide/check-and-post/posting.md#post-processors). Viz [EDM](@/guide/operations/operations-edm.md). |
| Hloubicí EDM | jiskry z tvarové elektrody | Jakákoli hloubička se slovy ve stylu ISO | Obecná šablona `sinker-edm.mch` a postprocesor `sinker-iso.cps`. EDM kódy v šabloně doplníte sami. |

## 3D tisk je jiná cesta

Chcete-li součást **vytisknout** místo jejího obrábění, řetězec je **CAD, potom STL (nebo 3MF), potom slicer, potom tiskárna**. Slicer rozřeže model na vrstvy a zapíše G-kód tiskárny. To je **mimo rozsah CamCraft**. CamCraft vytváří dráhy nástroje pro řezání, ne vrstvy pro tisk.

- **Slicery s otevřeným zdrojovým kódem:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Komerční slicery:** Simplify3D. Pro pryskyřicové tiskárny: Lychee Slicer a Chitubox.

Většina výrobců tiskáren vás odkáže na některý z nich. Použijte ten, který má profil pro vaši tiskárnu.

<a id="design-files-native-and-neutral"></a>

## Soubory návrhu: nativní a neutrální

Každý CAD program ukládá vlastní **nativní** soubor. Ten obsahuje úplnou historii prvků (náčrty, vysunutí a zaoblení, které můžete stále upravovat). **Neutrální** soubor, například STEP, obsahuje jen výsledný tvar, takže jej může číst jakýkoli program.

| Soubor | Odkud | Typ | Otevře se v CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Nativní | Ano, přímo |
| `.step`, `.stp` | Jakýkoli CAD program (export) | Neutrální, jen tvar | Ano, přímo |
| `.f3d` | Fusion | Nativní | Ne. CamCraft jej odmítne a v hlášení jej jmenuje. Exportujte STEP, nebo jej převeďte pomocí Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Nativní | Ne. Exportujte STEP, nebo jej převeďte pomocí Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Nativní | Ne. Exportujte STEP, nebo jej převeďte pomocí Dutchman. |
| `.stl`, `.obj` | 3D tisk, skeny | Jen trojúhelníky | Ano, ale nejsou v nich žádné skutečné křivky ani plochy. Viz [První spuštění](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D výkresy | 2D profily | Ano, jako profil na polotovaru. Viz [Umístění profilu DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, loga, cedule | 2D vektorová grafika | Ano, jako profil na polotovaru, prostřednictvím příkazů `import_svg` v MCP a ve skriptech. Okno desktopové aplikace zatím nemá pro SVG žádnou položku nabídky. |

Z CAD programu někoho jiného vedou dvě cesty:

- **Exportujte STEP.** Zachová pouze tvar a funguje všude.
- **Převeďte pomocí Dutchman.** Zachová upravitelnou historii v SolidCraft.

**Dutchman** je samostatný převodník z nativních CAD souborů na návrhy SolidCraft. Čte nativní soubory z několika CAD programů a zapisuje návrh SolidCraft (`.sc`). Upravitelné prvky zachová tam, kde je lze přiřadit, a tam, kde to nejde, zachová výsledný tvar. Potom SolidCraft návrh upraví a CamCraft ho obrobí. Dutchman je v rané fázi vývoje: zkontrolujte na jeho výsledku, co se přeneslo. Není součástí CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Kdo pokrývá které kroky

| Sada | CAD | CAM | Postprocesor | Řídicí systém | Stroj | Poznámka |
|---|---|---|---|---|---|---|
| SolidCraft a CamCraft | Ano | Ano | Ano | | | Dvě aplikace. CamCraft otevírá `.sc` a STEP přímo a dodává se s vlastními postprocesory. |
| Fusion | Ano | Ano | Ano | | | Jedna aplikace pro návrh, CAM a postprocesory. |
| SolidWorks a doplněk CAM | Ano | Ano | Ano | | | CAD ze SolidWorks. CAM a postprocesory z doplňku. |
| Tormach a PathPilot | | | | Ano | Ano | Řídicí systém dodává výrobce stroje. PathPilot je založen na LinuxCNC. |
| Mach3 nebo Mach4 | | | | Ano | | Řídicí systém ve formě programu pro PC pro mnoho hobby strojů a přestavěných strojů. Potřebuje desku pro řízení pohybu. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Soubor stroje a postprocesor: na co který odpovídá

Oba soubory popisují stranu stroje, ale pro různé čtenáře. **Soubor stroje** je pro CamCraft. **Postprocesor** je pro řídicí systém.

**Soubor stroje (`.mch`): „Co tento stroj fyzicky dokáže?“**

- Pojezdy a meze os (X, Y, Z, rotační osy A a B, osy drátu U a V).
- Kinematika: kde leží rotační osa a kterým směrem se otáčí.
- Rozsah otáček vřetena, výkon a meze posuvové rychlosti.
- Velikost výměníku nástrojů.
- Pro drátové EDM: jeho EDM kódy a údaje o drátu.
- Který postprocesor pro něj CamCraft nabízí, pokud jej soubor uvádí.

CamCraft jej používá k plánování a kontrole. Odmítne dráhu, na kterou stroj nedosáhne. **Show work envelope** vykreslí pojezdy stroje jako obrys v zobrazení. Příkladem je `assets/machines/tormach-770mx-microarc4.mch`. Viz [Typy strojů](@/guide/check-and-post/machines.md).

**Postprocesor (`.cps`): „Jak chce mít tento řídicí systém program zapsaný?“**

- Slova G, M a T a která z nich řídicí systém přijímá.
- Formát čísel (desetinná tečka, počet číslic, palce nebo mm).
- Hlavička programu, výměna nástroje, chladicí kapalina a konec programu.
- Oblouky (I/J nebo R), pevné cykly a posunutí počátku.
- Podrobnosti dialektu, například Heidenhain Klartext oproti DIN/ISO.

Příkladem je `assets/posts/tormach.cps`. Viz [Postprocesing](@/guide/check-and-post/posting.md#post-processors).

Jeden postprocesor může sloužit mnoha strojům. Například několik souborů strojů sdílí postprocesor Tormach PathPilot. Konkrétní stroj potřebuje ten postprocesor, jehož jazykem mluví jeho řídicí systém. Samotný soubor stroje neznamená, že odpovídající postprocesor existuje.

## Nástroje: třetí věc, kterou postprocesor potřebuje

Kromě součásti a stroje potřebuje CAM vaše **řezné nástroje**: průměr, břity, rádius rohu, délku a držák nástroje. Řídicí systém má vlastní **tabulku nástrojů**: čísla pozic a délky a průměry, které sám změřil. Obojí spojuje **číslo** nástroje. Postprocesor zapíše `T5 M6` a řídicí systém vyhledá nástroj 5.

| V CamCraft | Import a export |
|---|---|
| Vestavěný **katalog** běžných nástrojů, ze kterého lze vybírat | `.camtools`: vlastní knihovna CamCraft, včetně držáků |
| Vaše **knihovna**: ukládejte nástroje a používejte je opakovaně v různých projektech | `.csv`: tabulka nástrojů Tormach PathPilot |
| **Držáky**: vyberte z knihovny držáků, nebo nakreslete profil držáku | `.TCM`: knihovna nástrojů Hurco WinMax |
| **Čísla nástrojů**, která nastavíte tak, aby odpovídala pozicím ve vašem stroji | |

Import tabulky z řídicího systému přenese i její čísla nástrojů, takže vygenerované programy volají správné nástroje. Postup, režimy importu a omezení najdete v části [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md).

## Co do CamCraft vstupuje a co z něj vystupuje

| | Import | Export |
|---|---|---|
| **Model součásti** | STEP, `.sc`, STL, OBJ | Zůstává v projektu |
| **Profily** | DXF, SVG | Zůstává v projektu |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, modely těles nástrojů | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | Soubory strojů `.mch` | Upravuje se a ukládá v projektu |
| **Fixtures** | Modely svěráků a upínacích přípravků. Viz [Upínání obrobku](@/guide/set-up/workholding.md). | |
| **Program** | | G-kód přes zvolený postprocesor a seřizovací listy |
| **Projekt** | `.cc` (starší soubory: `.camproj`) | `.cc` (vše výše uvedené v jednom souboru; soubor `.camproj` lze stále otevřít) |

## Dvojice stroje a postprocesoru

Tyto soubory strojů a postprocesory se dodávají s CamCraft. Soubor stroje je výchozí bod: porovnejte jeho pojezdy, nástroje a bezpečnou vzdálenost se svým strojem. Úplný seznam najdete v části [Postprocesing](@/guide/check-and-post/posting.md#post-processors).

| Stroj | Řídicí systém | Soubor stroje | Postprocesor | Stav |
|---|---|---|---|---|
| Tormach 770MX s microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Dodává se |
| Plazma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Dodává se |
| Sienci AltMill 2x4, 4x4 a 4x8 | grblHAL | `sienci-altmill-4x4.mch` a další dvě velikosti | `grblhal.cps` | Dodává se |
| Frézky Haas | Haas | `haas-vf2.mch` a další | `haas.cps` | Dodává se |
| Frézka s řídicím systémem Heidenhain | Heidenhain TNC (DIN/ISO) | Žádný vyhrazený | `heidenhain.cps` | Dodává se |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Dodává se |
| Frézka s LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Dodává se |
| Frézka s Mach3 | Mach3 | Šablony z éry Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Dodává se. Postprocesor vyberte ručně a zkontrolujte nainstalovaný řídicí systém. |
| Frézka s Mach4 | Mach4 | Žádný vyhrazený | `mach4.cps` | Dodává se |
| Drátové EDM Sodick ALC400G | **Nepotvrzeno.** Postprocesor je napsán pro Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Dodává se. Postprocesor vyberte ručně. Nebylo potvrzeno, že řídicí systém ALC400G odpovídá postprocesoru pro Mark 21. |
| Drátové EDM Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Dodává se. Pouze milimetry. Před řezem nahraďte vzorové technologické hodnoty (řezné podmínky, výšky vedení) hodnotami pro váš řídicí systém. |
| Drátové EDM Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Návrh, neověřený na řídicím systému. Zadejte pojezdy a nahraďte vzorové řezné podmínky. Před prvním řezem si přečtěte `docs/user-guide/brother-hs70a-first-test.md`. |

## Který postprocesor mám vybrat?

1. **Zjistěte, jaký máte řídicí systém.** Výrobce a model najdete na úvodní obrazovce řídicího systému nebo na jeho typovém štítku: například Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL nebo Sodick LN2W. Značka stroje nestačí: jeden model routeru se může dodávat s různými řídicími systémy.
2. **Použijte přesnou shodu.** Pokud má CamCraft postprocesor pro daný řídicí systém, použijte ho. Pokud existuje odpovídající soubor stroje, použijte ho.
3. **Jinak vyberte nejbližší dialekt.** Většina frézek ve stylu Fanuc přečte výstup postprocesoru Fanuc. LinuxCNC a PathPilot jsou blízcí příbuzní. Siemens a Heidenhain mají vlastní postprocesory.
4. **Nejprve řez naprázdno.** Když postprocesor zkoušíte poprvé, proveďte řez naprázdno (vřeteno vypnuté, Z zvednuté). Poznamenejte si každý řádek, který řídicí systém odmítne nebo u kterého zobrazí varování.
5. **Stále nic nevyhovuje?** Zeptejte se na [CamCraft Discord](https://discord.gg/bBWjkAgX5) nebo založte issue. Uveďte model řídicího systému a jeho hlášení. Popište, co řídicí systém vyžaduje. Neposílejte programy vytvořené jiným CAM softwarem.

<a id="at-the-machine"></a>

## U stroje

Program je napsaný. Než uděláte první řez do kovu, musí se na řídicím systému udělat tři věci.

1. **Nahrajte program.** Použijte USB flash disk, síťovou složku nebo DNC. Některé stroje berou SD kartu. PathPilot, Mach4 a LinuxCNC otevřou soubor přímo. Průmyslové řídicí systémy mohou vyžadovat číslo programu nebo stanovený název souboru.
2. **Nastavte posunutí počátku a délky nástrojů.**
   - **Posunutí počátku** (`G54` a další) určuje, kde je počátek součásti. Najděte jej hledačem hran nebo dotykovou sondou.
   - **Délky nástrojů** se zjistí dotykem nebo změří nástrojovou sondou a uloží se v tabulce nástrojů řídicího systému pod jednotlivými čísly nástrojů.
   - Seřizovací list CamCraft uvádí, který počátek a které nástroje program očekává. Viz [Seřizovací listy](@/guide/set-up/setups.md#setup-sheets).
3. **Ověřte program.** Proveďte **řez naprázdno** nad součástí (běh naprázdno). Potom spusťte program v režimu **blok po bloku** s **overridem posuvové rychlosti** staženým na nízkou procentní hodnotu pro první pohyby a mějte ruku poblíž tlačítka pro zastavení posuvu (feed hold). Než necháte program běžet, zkontrolujte první zanoření a každou výměnu nástroje. Viz [Ověřování programu](@/guide/fundamentals/proving-out.md).

## Jak můžete CamCraft pomoci s podporou vašeho stroje

Většina nových strojů a postprocesorů vzniká díky majitelům, kteří nám sdělí, co jejich řídicí systém dělá. Zkoušky na skutečných strojích jsou nejlepší důkazy, jaké můžeme získat.

**Pošlete nám prosím:**

- **Váš stroj a řídicí systém:** výrobce, model, model řídicího systému a verzi softwaru z úvodní obrazovky nebo typového štítku.
- **Příručky výrobce:** programovací nebo provozní příručky a seznamy kódů G, M a T od výrobce stroje nebo řídicího systému, jako PDF nebo odkaz.
- **Co váš řídicí systém přijímá**, vlastními slovy. Například: „na G21 vyhlásí alarm“, „před řezáním závitu chce Z0“, „oblouky vyžadují R, ne I/J“.
- **Přesná znění alarmových hlášení** a řádek, který každé z nich způsobil.
- **Výsledky řezu naprázdno a běhu naprázdno** programů CamCraft, které vám pošleme.
- **Údaje o vašem stroji:** pojezdy, rozsah otáček vřetena, velikost výměníku nástrojů, uspořádání rotačních os, výšky vedení.

**Neposílejte prosím:**

- Programy vytvořené jiným CAM softwarem.
- Soubory postprocesorů z jiných CAM produktů.
- Snímky obrazovky nebo dokumenty jiného CAM softwaru.
- Cokoli, na co se vztahuje NDA, ani soubory, které nesmíte předávat dál.

CamCraft se vyvíjí metodou clean-room. Může se učit z dokumentů výrobce stroje a z toho, jak se chová váš stroj. Nikdy se neučí z kódu ani výstupů jiného CAM produktu.

Pošlete to na [CamCraft Discord](https://discord.gg/bBWjkAgX5) nebo založte issue na [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Slova, která uslyšíte

Tyto pojmy najdete také ve [slovníčku](@/guide/reference/glossary.md).

| Pojem | Význam |
|---|---|
| **STEP** (`.step`, `.stp`) | Neutrální formát 3D modelu, který čte většina CAD a CAM programů. |
| **Nativní soubor** (`.f3d`, `.sldprt`) | Vlastní soubor CAD programu s upravitelnou historií prvků. |
| **Dutchman** | Převodník z nativních CAD souborů na návrhy SolidCraft. |
| **`.sc`** | Soubor návrhu SolidCraft. CamCraft jej otevírá přímo. |
| **Data CL** | Cutter location (poloha nástroje): neutrální seznam poloh nástroje, který CAM vytvoří před jakýmkoli postprocesorem. |
| **G-kód** | Textový program, který řídicí systém provádí, jeden pohyb nebo příkaz na řádek. |
| **Dialekt** | Varianta G-kódu jednoho řídicího systému. Dva řídicí systémy se mohou u téhož slova lišit. |
| **Work offset** (`G54` a další) | Kde na stole leží počátek součásti; nastavuje ho obsluha na stroji. |
| **Ofset nástroje** (`H`, `D`) | Naměřená délka a poloměr nástroje, uložené v řídicím systému pod číslem nástroje. |
| **Číslo kapsy zásobníku nebo číslo nástroje** | Číslo `T`, které volá program. Musí odpovídat nástroji vloženému na daném místě stroje. |
| **Blok po bloku** | Řídicí systém provede jeden řádek a pak čeká. Je to bezpečný způsob, jak krokovat nový program. |
| **Běh naprázdno nebo řez naprázdno** | Spuštění programu bez obrábění, aby se bezpečně odhalily alarmy a chybné pohyby. |

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
