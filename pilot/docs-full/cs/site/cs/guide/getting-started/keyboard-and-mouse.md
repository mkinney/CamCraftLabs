+++
title = "Klávesnice a myš"
description = "Všechny klávesové zkratky a gesta ukazatele pro Windows, Linux a macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka uvádí klávesy a gesta ukazatele, které má CamCraft dnes přiřazené. Každý řádek byl ověřen podle kódu. Klávesy používají příkazovou klávesu dané platformy: Ctrl ve Windows a Linuxu, Cmd v macOS. Kde je v řádku **Control**, jde na každé platformě o fyzickou klávesu Control, ne o Cmd. Co není v žádné tabulce, je v části [Zatím nepřiřazeno](#not-bound-yet).

## Soubor a úpravy

| Akce | Windows/Linux | macOS |
|---|---|---|
| Nový dokument | Ctrl+N | Cmd+N |
| Otevřít model | Ctrl+I | Cmd+I |
| Otevřít projekt | Ctrl+O | Cmd+O |
| Uložit | Ctrl+S | Cmd+S |
| Uložit jako | Ctrl+Shift+S | Cmd+Shift+S |
| Postprocesing programu | Ctrl+P | Cmd+P |
| Ukončit | Ctrl+Q | Cmd+Q (položka Quit v nabídce aplikace udělá totéž) |
| Zpět | Ctrl+Z | Cmd+Z |
| Znovu | Ctrl+Y nebo Ctrl+Shift+Y | Cmd+Y nebo Cmd+Shift+Y |
| Kopírovat vybranou operaci | Ctrl+C | Cmd+C |
| Vložit zkopírovanou operaci | Ctrl+V | Cmd+V |
| Odstranit vybranou položku | Delete | Fn+Delete (klávesa pro mazání vpřed; na hardwaru neověřeno) |
| Potvrdit zapsanou hodnotu (pole parametrů a limitu plošek) | Enter | Enter (Return) |

Nový dokument, otevření, uložení, postprocesování, ukončení, kopírování, vložení a odstranění nedělají nic, dokud klávesnici používá textové pole, takže napsané písmeno nikdy neotevře dialog. Zpět a Znovu fungují všude.

Klávesy, které mění dokument za oknem (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P a I), také nedělají nic, dokud je otevřené okno knihovny, editoru, nastavení nebo výzvy, například knihovna nástrojů, a stavový řádek uvádí, které okno klávesu drží; klávesy nabídky File (New, Open, Save, Post, Quit) fungují dál.

## Okna a dotazy

Escape zavře horní okno z překrývajících se oken: **Tips**, **Keyboard shortcuts**, **Panel setups**, zadání **Set API key** a podobná okna. Jedno stisknutí zavře jedno okno, nikdy to pod ním, a dokud je otevřený dotaz, Escape čeká. Zavřením zadání **Set API key** se nic neuloží.

Enter nikdy neodpoví na dotaz, který vyžaduje rozhodnutí. V dotazu **Unsaved changes** klikněte na **Save**, **Don't Save** nebo **Cancel**; v dotazu na přepsání klikněte na **Save As**, **Overwrite** nebo **Cancel**. Escape a zavírací tlačítko znamenají **Cancel**.

## Operace

| Akce | Windows/Linux | macOS |
|---|---|---|
| Vygenerovat vybranou operaci | Ctrl+G | Cmd+G |
| Simulovat | Ctrl+M | Cmd+M |
| Hledat příkazy (mimo textové pole) | S | S |

## Zobrazení

| Akce | Windows/Linux | macOS |
|---|---|---|
| Zobrazit celou scénu | F | F |
| Přepnout perspektivní a ortografické zobrazení | P | P |
| Otočit pohled o 15 stupňů | Šipky: vlevo, vpravo, nahoru nebo dolů | Stejně |
| Otočit pohled o 90 stupňů | Shift se šipkou | Stejně |
| Přiblížit nebo oddálit s faktorem 1.25 kolem středu pohledu | PageUp nebo PageDown | Stejně |
| Měření prvků: zapnout nebo zavřít (mimo textové pole) | I | I |
| Zvětšit měřítko rozhraní | Ctrl+Plus nebo Ctrl+Equals | Cmd+Plus nebo Cmd+Equals |
| Zmenšit měřítko rozhraní | Ctrl+Minus | Cmd+Minus |
| Obnovit výchozí měřítko rozhraní | Ctrl+0 | Cmd+0 |

## Myš ve výřezu

| Akce | Windows/Linux | macOS |
|---|---|---|
| Otáčení | Táhněte levým tlačítkem (po posunutí o více než 4 px), nebo táhněte prostředním tlačítkem | Stejně. Tažení prostředním tlačítkem vyžaduje prostřední tlačítko |
| Posun | Táhněte pravým tlačítkem | Stejně |
| Přiblížení | Kolečko myši s posunem po řádcích nebo stránkách, směrem ke kurzoru (viz nastavení kolečka níže) | Stejně |
| Výběr (vyberte model, nebo v příslušných režimech plochu, hranu či vrchol) | Klikněte levým tlačítkem bez tažení | Klikněte levým tlačítkem bez tažení |
| Přejít na standardní pohled pomocí pohledového kompasu | Klikněte levým tlačítkem na hrot osy (dalším kliknutím přejdete na opačnou stranu) | Stejně |
| Zobrazit vše pomocí pohledového kompasu | Klikněte levým tlačítkem na **Home** | Stejně |
| Otáčení pomocí pohledového kompasu | Táhněte po kompasu | Stejně |

Nastavení kolečka jsou v **Settings > Navigation**, pod mapováním myši:

- **Reverse zoom direction**: ve výchozím stavu vypnuto. Obrací směr přibližování kolečkem, sevřením prstů a tažením. **SolidWorks** tuto volbu zapne, když vyberete toto mapování.
- **Zoom to the cursor**: ve výchozím stavu zapnuto. Při vypnutí se přibližuje kolem středu pohledu.
- **Mouse wheel zoom speed**: výchozí hodnota 1.00x, rozsah od 0.25x do 4.00x. Mění měřítko každého kroku kolečka.
- **Smooth wheel zoom**: ve výchozím stavu zapnuto. Při vypnutí se každý krok kolečka provede v jednom snímku.

Šipky a klávesy PageUp a PageDown fungují pouze tehdy, když je ukazatel nad pohledem, fokus klávesnice nemá žádné pole ani ovládací prvek a není otevřená žádná nabídka ani vyskakovací okno. Přehrávaná simulace si ponechává šipky. Otevřená simulace si ponechává PageUp a PageDown.

Řádky Otáčení a Posun popisují vlastní mapování myši CamCraft, které je výchozí. Chcete-li změnit funkci prostředního a pravého tlačítka, otevřete **Settings > Navigation** a vyberte **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD nebo HFSS. Seznam je stejný jako v SolidCraft, takže oba programy mohou používat jedno mapování. Řádek pod seznamem říká, co myš dělá, a řádek s nápovědou v pohledu se řídí zvoleným mapováním. Tažení levým tlačítkem v každém mapování otáčí pohled, pokud mapování tomuto tažení nepřiřazuje jinou akci při stisknuté klávese Shift nebo Alt. Volba se ukládá pro vás, ne do projektu.

Tlačítka Orbit, Pan a Zoom zaaretují nástroj pro **fyzickou myš**. Nástroj přebírá tažení kterýmkoli tlačítkem myši. Přímý dotyk a gesta přesného touchpadu tento zaaretovaný nástroj myši nepoužívají.

Prosté kliknutí do prázdného místa v režimu modelu zruší výběr. Kliknutí pravým tlačítkem ve výřezu neotevře nabídku; zahájí tažení pravým tlačítkem podle mapování myši (ve výchozím stavu posun), takže kliknutí pravým tlačítkem bez pohybu neudělá nic.

## Dotyková obrazovka a touchpad

Na dotykové obrazovce klepnutí vybírá a tažení jedním prstem otáčí pohled, stejně jako levé tlačítko. Dva prsty posouvají pohled a sevření nebo roztažení prstů mění přiblížení kolem středu gesta. Dotykové gesto si ponechává pohled, dokud se nezvedne poslední prst, takže zvednutí jednoho prstu nikdy omylem nespustí otáčení ani výběr.

Na přesném touchpadu ve Windows posouvá pohyb dvou prstů pohled a sevření nebo roztažení prstů mění přiblížení vzhledem k poloze ukazatele. Kolečko myši mění přiblížení i nadále jako dříve.

Během gesta zobrazuje řádek s nápovědou v pohledu místo ovládání myší ovládání dotykem nebo touchpadem ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom") (Dotyk: klepnutí vybírá · jeden prst otáčí · dva prsty posouvají · sevření nebo roztažení mění přiblížení). Tyto pohyby mění pouze pohled: nejsou to kroky, které lze vrátit zpět.

Aretovaný nástroj myši tyto akce dotyku a touchpadu nemění. Kolečko myši, jehož pohyb přichází jako posouvání po řádcích nebo stránkách, si zachovává funkci Zoom myši. Dokud jsou prsty na obrazovce, vstup patří přímému dotyku, takže syntetizované posouvání nemůže přidat druhý posun pohledu ani druhý zoom.

## Posun a otáčení na liště výřezu

Když jsou aktivní úchyty Move nebo Rotate, podržte při tažení úchytu **Shift**, aby se pohyb přichytával po kroku **Snap** z lišty. Počáteční krok posunu je 1 mm; počáteční krok otočení je 90 stupňů. Hodnotu Snap upravte podle zakázky. Vzdálenosti posunu se řídí zobrazovanými jednotkami dokumentu; úhly se zadávají ve stupních.

Chcete-li hodnotu zapsat, zvolte na liště výřezu X, Y nebo Z, zadejte vzdálenost nebo úhel se znaménkem a potom stiskněte **Enter** nebo zvolte **Set**. Jsou-li zobrazeny obě sady úchytů, zvolte nejprve **Move value** nebo **Rotate value**. Hodnota je relativní posun nebo otočení, nikoli absolutní souřadnice. Platné zadání použije stejný příkaz s možností vrácení zpět jako tažení úchytu. Neplatné nebo nekonečné zadání je odmítnuto a součást se nepohne.

## Modifikační klávesy pro výběr

Výběry ve výřezu se v režimech Face, Edge a Vertex přidávají do geometrie otevřené operace. Prosté kliknutí výběr nahradí.

| Akce | Windows/Linux | macOS |
|---|---|---|
| Nahradit výběr tímto prvkem | Kliknutí | Kliknutí |
| Přidat do výběru plochu, vrchol nebo hranu | Ctrl+kliknutí nebo Shift+kliknutí | Cmd+kliknutí nebo Shift+kliknutí |
| Přidat jednu hranu, nebo ji odebrat, pokud je již vybrána (režim Edge) | Ctrl+kliknutí nebo Shift+kliknutí | Cmd+kliknutí nebo Shift+kliknutí |
| Vybrat celou smyčku plochy, na které hrana leží (režim Edge) | Dvojklik na hranu | Dvojklik na hranu |
| Vybrat jeden segment sítě místo celého řetězce (režim Edge, hranice) | Alt+kliknutí | Option+kliknutí |
| Odebrat hranu z výběru | Ctrl+kliknutí nebo Shift+kliknutí na vybranou hranu | Cmd+kliknutí nebo Shift+kliknutí na vybranou hranu |

Toto jsou gesta výběru z aplikace SolidCraft.

U hranice přepíná Ctrl nebo Shift (v macOS Cmd nebo Shift) vybrání prvku, dvojklik na hranu uzavře výběr po smyčce její plochy a Alt vezme jeden segment; jde o stejné klávesy jako výše. Dvojklik na plochu vybere tečné plochy. Kliknutí s klávesou Ctrl, Cmd nebo Shift na již vybranou plochu nebo vrchol je z výběru zase odebere, stejně jako u hrany.

V macOS je modifikační klávesou pro výběr Cmd (příkazová klávesa platformy), takže klávesa Control zůstává volná pro svůj význam sekundárního kliknutí.

## Výběr ploch nebo hran rámečkem

Otevřete operaci a zvolte režim výběru Face nebo Edge. Podržte Ctrl nebo Shift (v macOS Cmd nebo Shift) a tažením levým tlačítkem přidejte prvky do její geometrie. V mapování myši sdíleném s aplikací SolidCraft (každé kromě vlastního mapování CamCraft a OpenSCAD) kreslí rámeček i prosté tažení levým tlačítkem po prázdném místě a levé tlačítko nepohybuje kamerou, stejně jako v SolidCraft. Ve vlastním mapování CamCraft prosté tažení levým tlačítkem otáčí pohled. Toto gesto není dostupné, když je aktivní jiný nástroj pro výběr geometrie: dokud probíhá výběr bodu Start/Exit (začátek/výjezd) nebo jakýkoli jiný výběr, tažení nekreslí rámeček a nikdy nenahradí obráběnou geometrii operace.

Tažením doprava vyberete prvky, které leží celé uvnitř rámečku. Tažením doleva vyberete prvky uvnitř rámečku nebo ty, které se ho dotýkají. Skryté prvky se nevybírají, pokud není zapnuto **Pick through**. Výběr přidá jeden krok pro vrácení zpět.

## Nabídky po kliknutí pravým tlačítkem

| Akce | Windows/Linux | macOS |
|---|---|---|
| Operace v prohlížeči: její nabídka (příkazy a seznam pro změnu typu) | Kliknutí pravým tlačítkem na řádek | Kliknutí s klávesou Control nebo kliknutí dvěma prsty |
| Model v prohlížeči: začít nebo přestat jej používat jako upínací přípravek | Kliknutí pravým tlačítkem na řádek | Stejně |
| Řádek operací (Operations) u upnutí: Vložit (Paste) | Kliknutí pravým tlačítkem na řádek | Stejně |
| Tlačítko operace na pásu karet: připnutí nebo odepnutí | Kliknutí pravým tlačítkem na tlačítko | Stejně |
| Řádek chybové zprávy na stránce nebo v dialogu: Kopírovat zprávu (Copy message) | Kliknutí pravým tlačítkem na řádek zprávy | Stejně |

## Čtečky obrazovky a pořadí polí

Každé vstupní pole na stránkách operací má přístupný název pro čtečky obrazovky: popisek svého řádku. Pole na stránce operace dodržují pořadí procházení klávesami Tab a Enter. To zahrnuje počet můstků a úhel náklonu drátu u drátového řezání, vektory a počet oběhů orbitálního pohybu u hloubení, technologickou podmínku EDM, počet průchodů při odjehlování a optimální zatížení.

V úzkém panelu Properties, například při rozlišení 1280 x 720, zůstávají dosažitelná tlačítka **Set** u rozpočtu faset STEP a **Edit** u seznamu nástrojů upnutí.

<a id="not-bound-yet"></a>

## Zatím nepřiřazeno

Tyto akce dnes v aplikaci nemají žádné přiřazení na klávesnici ani myši:

- Ctrl se šipkami pro posun pohledu.
- Klávesová zkratka pro Paths a Deviate nebo pro příkazy skupiny Setup (Setup, Stock, Origin, Tools).
- Výběr všeho (Cmd+A nebo Ctrl+A) mimo textové pole.
- Ve výchozím mapování myši: posun pohledu tažením s klávesou Ctrl, Shift nebo Alt, nebo samotným prostředním tlačítkem. Jiná mapování tyto možnosti mají.
- Escape nebo Enter v editoru stroje a v editoru tvaru nástroje. Oba uchovávají rozpracovaný koncept, který zapisujete, takže žádná klávesa jej nepoužije ani nezahodí: použijte **Apply**, **Revert to mounted** nebo tlačítko pro zavření.
- Kliknutí prostředním tlačítkem bez tažení (nedělá nic).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
