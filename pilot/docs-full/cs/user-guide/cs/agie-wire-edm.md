> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Postprocesing úlohy pro Agie Classic Cut 2S

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

CamCraft přímo zapisuje jmenovitý obrys, seznam zdrojů a skript dílu. Úloha se otevře s nulovým počtem erozních kroků. Požaduje nástrojovou ocel pro práci za studena (materiál 0001), drát Berco Cut 0.25 mm a cílovou kvalitu povrchu Ra 0.30 µm. Před přiřazením jakýchkoli řezných kroků zkontrolujte na nainstalovaném řídicím systému skutečnou technologii práce. Ofsety a dořezy počítá řídicí systém. Náhled středu drátu v CamCraft používá reprezentativní mezeru pro dokončování 0.005 mm.

## Postprocesing z pracovního prostoru Wire EDM

1. Jako stroj pro upnutí nasaďte **AGIECUT Classic 2S (template)**. V editoru stroje otevřete **EDM** a přidejte podmínku s ID **AGIE_QN2**, rolí **rough**, průměrem drátu **0.25 mm** a mezerou náhledu **0.005 mm**. Tuto změnu použijte na nasazený stroj. Ve výběru postprocesoru zvolte **Agie Wire EDM (AgieVision)**.
2. Definujte obdélníkový polotovar zarovnaný s osami o půdorysu nejvýše 350 × 250 mm. Zvolte tloušťku polotovaru 15, 20, 40 nebo 80 mm. Polotovar a počátek obrobku se musí do tohoto rozsahu vejít společně. Na řídicím systému Agie Control ověřte nainstalovanou základnu obrobku a dostupný pojezd os. CamCraft odmítne profily s uvedeným limitem pojezdu v X nebo Y, protože jeho náhled nedokáže vůči tomuto limitu zkontrolovat celou dráhu uloženou v řídicím systému. První, neotočený počátek obrobku umístěte na horní plochu polotovaru. Jeho poloha v XY určuje souřadnice úlohy.
3. Použijte jeden vymodelovaný obrobek a vytvořte jednu operaci **Wire Contour**. Pro dva až devět razníků na stejném polotovaru postupujte podle části **Seskupení zachycených razníků** níže. Pro otvor matrice postupujte podle části **Výběr otvoru matrice** níže. Pro dva otvory v jedné desce postupujte podle části **Seskupení dvou otvorů matrice v jedné desce** níže. U razníku vyberte celý model razníku. Použijte razník s rovnými stranami, svislými stěnami a rovnými konci v rovinách polotovaru. Šikmé plochy jsou podporovány. Kolem jmenovitého mnohoúhelníku ponechte alespoň 0.4 mm polotovaru. Rohy s ostrým úhlem mohou vyžadovat více polotovaru: postprocesor kontroluje také průsečík obou ofsetových přímek ploch a dráhu, kterou drát v tomto rohu opíše. CamCraft kontroluje každý roh s naměřeným hrubovacím ofsetem pro zvolenou tloušťku polotovaru. Tato rezerva polotovaru kolem obrysu již zahrnuje poloměr drátu 0.125 mm. Některé nekonvexní obrysy jsou podporovány. Těsný vnitřní roh neprojde, pokud hrubovací ofset pro zvolenou tloušťku polotovaru ponechá ve jmenovitém vrcholu více než 0.002 mm. Krátké úseky a blízko sebe ležící plochy neprojdou, pokud by se sousední hrubovací dráhy mohly setkat. Razník musí mít rovnou vnější plochu, která umožní, aby náběh zůstal celý na straně odpadu. Další tělesa, vybrané dílčí profily, díry a osazení jsou odmítnuty. Zvolte drát 0.25 mm a podmínku **AGIE_QN2**. Pracovní roviny nastavte na horní a spodní plochu polotovaru a určete, jak je razník zachycen. Nastavení zachycení potvrzuje, že razník je po uvolnění podepřen. Drát ponechte svislý. Úkos, čtyřosé obrábění, vypalování celého objemu, explicitní dokončovací řezy, přídržné můstky a modely upínacích přípravků nejsou podporovány.
4. Do odpadu umístěte střed předvrtaného 2 mm otvoru pro navlečení drátu. Celý otvor musí ležet uvnitř polotovaru. Umožněte kolmý přístup k vnitřní části rovné plochy (mimo její konce) s náběhem alespoň 3 mm a s alespoň 3 mm rovné plochy na každé straně nájezdu. Vygenerujte operaci.
5. Otevřete **Post**, zvolte **One program** a obecná nastavení postprocesoru ponechte na výchozích hodnotách. V části **Wire EDM technology** nastavte **Separation cut length (mm)** na **1.0**. U uzavřeného obrysu hodnota nula ponechá oddělení neurčené a zablokuje postprocesing. Pro otevřené odříznutí viz **Postprocesing přímého otevřeného odříznutí**. Tato délka platí pro oddělovací úsek, který generuje Agie Control. V náhledu úlohy v řídicím systému zkontrolujte jeho polohu, dořezy a pořadí uvolnění. Zadejte nadřazenou složku a nový **Job folder name**, například `PUNCH40`. Použijte nejvýše osm velkých písmen nebo číslic, přičemž první musí být písmeno. Postprocesor po ověření zveřejní celý adresář. Chcete-li zachovat dřívější úlohu, dejte nové úloze jiný název.

### Výběr otvoru matrice

Použijte 20 mm tlustou desku, která zůstává jako díl, s jedním průchozím otvorem, rovinnými koncovými plochami a svislými stěnami. Jiné tloušťky desky jsou odmítnuty: řídicí systém ověřil cyklus pro matrici pouze při 20 mm. V operaci Wire Contour na kartě **Geometry** zvolte **Edges** a dvojklikem na jednu hranu horního lemu otvoru vyberte celý lem, nebo pomocí Ctrl+kliknutí či Shift+kliknutí vyberte jeho navazující hrany jednu po druhé. Stranu drátu nastavte na **Die**, a pokud upnutí drží uvolněný výpadek, nastavte **Freed piece captured**. CamCraft porovnává vybraný lem s otvorem desky v plné výšce. Slepá kapsa, vnější hrana nebo neúplný lem jsou odmítnuty.

Zaoblené rohy tělesa (model STEP) se zapisují jako oblouky. CamCraft zpět načte každý oblouk ze sítě modelu, jako to dělá Wire Contour, a objekt ISO má stejné bloky `G03` jako pro výkres otvoru. Pak se uplatní podmínky z **Otvor matrice z DXF řetězce přímek a oblouků**. Pokud nelze oblouky zapsat, CamCraft použije fazety jako rovné stěny a odmítnutí také řekne, proč oblouky nebyly zapsány.

Otvor z rovných stěn musí být konvexní. Řídicí systém vede ofset matrice směrem dovnitř otvoru, takže každý roh otvoru je vnitřním rohem desky. Roh neprojde, pokud hrubovací ofset z řádku pro 20 mm (0.245 mm) ponechá ve jmenovitém vrcholu více než 0.002 mm. Pravoúhlý roh neprojde. Fazety sítě, jako na fazetovaných koncích v příkladu, projdou, jsou-li dostatečně dlouhé na to, aby udržely své hrubovací rohy oddělené. Mezi každou stěnou a okrajem polotovaru ponechte alespoň 0.4 mm desky a polotovaru.

Celý 2 mm otvor pro navlečení drátu umístěte dovnitř otvoru. CamCraft najíždí do nejbližší rovné stěny, která má od otvoru pro navlečení náběh alespoň 3 mm a alespoň 3 mm rovné stěny na každé straně kolmého nájezdu. Bod nájezdu zůstává alespoň 0.4 mm od každé z ostatních stěn. Objekt ISO uvádí jmenovitý otvor proti směru hodinových ručiček od nájezdu a skript pro upnutí uvádí stranu matrice (`c_die`).

### Seskupení dvou otvorů matrice v jedné desce

Použijte jednu desku, která zůstává jako díl, s přesně dvěma průchozími otvory, jedno upnutí, 20 mm polotovar a pro obě operace stejnou podmínku drátu **AGIE_QN2**. Deska musí být jediným modelem a nesmí být umístěn žádný výkres. Pro každý otvor vytvořte jednu operaci **Wire Contour**. Vyberte horní lem každého otvoru, zadejte jeho vlastní otvor pro navlečení drátu uvnitř tohoto otvoru a potvrďte zachycení jeho výpadku. Každý otvor musí splňovat pravidla části **Výběr otvoru matrice** výše. Mezi oběma řeznými oblastmi ponechte podél X nebo Y volný pruh desky. Řezná oblast každé práce zahrnuje otvor, jeho otvor pro navlečení drátu, náběh 3 mm, nejvzdálenější hrubovací roh a poloměr drátu 0.125 mm. Vygenerujte obě operace a proveďte postprocesing do nové složky úlohy s názvem o nejvýše sedmi znacích. CamCraft odmítne razník a matrici v jedné skupině, stejný otvor vybraný dvakrát, desku s jiným počtem otvorů a AGIE_BERCO_RA035.

Spusťte původní příklad se dvěma otvory z kořenového adresáře projektu.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Složka `DUODI20` obsahuje dva soubory ISO, jeden SBR a jeden SBL. V levé práci `CUT1` se drát navléká na X−35.5 Y0. V pravé práci `CUT2` se drát navléká na X24.5 Y0. Obě práce uvádějí stranu matrice (`c_die`) a odkazují na jednu kvalitu CCB030. Každé práci přiřaďte řádek TECCUT.

Při offline kontrole v řídicím systému zobrazila každá práce po TECCUT **Matrijs** a `CCB030[4]` s ofsety 0.245, 0.155, 0.140 a 0.134 mm směrem dovnitř svého otvoru. Formální kontrola nehlásila žádné chyby. Grafické vykreslení řezalo nejprve hlavní průchod obou otvorů, potom dvě 1 mm oddělení, pak tři dořezy práce `CUT1` a tři dořezy práce `CUT2`. Žádný řezný pohyb nepřešel přes desku mezi otvory. Oba výpadky podepřete dříve, než řídicí systém uvolní jednotlivé oddělovací úseky. Před spuštěním úlohy zkontrolujte v náhledu řídicího systému každý ofset směrem dovnitř a uvolnění obou výpadků.

<a id="qn2-offsets-by-stock-thickness"></a>

### Ofsety QN2 podle tloušťky polotovaru

Agie Control vypočítal tyto ofsety středu drátu na rovných vnějších plochách zkušebního obdélníkového razníku. Všechny rozměry jsou v milimetrech. Úloha AgieVision posílá jmenovitou geometrii. Jednotlivé ofsety uplatňuje technologie uložená v řídicím systému. Kontrolní přehled postprocesoru uvádí ofsety pro zvolenou tloušťku. Před GRAFICHECK a FORMALCHECK je zkontrolujte v řídicím systému.

| Tloušťka polotovaru | Hrubování | Dořez 1 | Dořez 2 | Dořez 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Kontrola bezpečné vzdálenosti zaokrouhluje součet hrubovacího ofsetu a poloměru drátu nahoru na nejbližší desetinu milimetru. Pro tyto čtyři tloušťky to na rovné ploše dává 0.4 mm. Ve špičatém rohu postprocesor kontroluje pro danou tloušťku zvlášť špičku vzniklou protnutím ofsetů. Jiné tloušťky jsou odmítnuty. Vyžadují vlastní měření na řídicím systému.

### Požadavek na Ra 0.35 µm pro jeden 20 mm razník

Pro jeden razník s uzavřeným polygonem z 20 mm nástrojové oceli pro práci za studena můžete místo CCB030 vyžádat kvalitu **CCB035**. Přidejte namontovanou strojní podmínku s ID **AGIE_BERCO_RA035**, rolí **rough**, průměrem drátu **0.25 mm** a mezerou náhledu **0.005 mm**. V poli podmínky operace Wire Contour vyberte **AGIE_BERCO_RA035**. Soubor projektu tento výběr uchová. Úloha vyžaduje **Ra 0.35**, **Te 1.50** a **Tkm 1.00**, se zapnutou volbou rychlosti (**Snelheid** na řídicím systému) a s ostatními dvěma volbami vypnutými. Úloha neaktivuje žádnou technologii: po importu práce zobrazuje **CCB035[0]**. Všechny ostatní soubory úlohy jsou stejné jako pro CCB030.

Na offline řídicím systému hlavička TECCUT pro tento požadavek zobrazuje **TYPE:VS** a TECCUT předvybere technologii pro Ra 0.35 **`estbca25nsn060b035020`**. Technologii identifikujte podle tohoto názvu. Číslo v prvním sloupci TECCUT je vzdálenost shody, která se mění s požadavkem; není to číslo řádku. S přiřazenou touto technologií má práce **5 průchodů** (hlavní řez a čtyři dokončovací řezy) s těmito ofsety: **0.234, 0.189, 0.154, 0.139 a 0.129 mm**. Poslední dokončovací řez probíhá ve směru hlavního řezu a končí na ploše obrysu. Pokud se hlavička, předvybraná technologie, počet průchodů nebo ofsety liší, zastavte a řez neprovádějte. Ra je požadovaná hodnota; povrch lze změřit jen po skutečném řezu.

CamCraft odmítne AGIE_BERCO_RA035 pro jiné tloušťky polotovaru, otvor matrice, otevřené odříznutí, skupinu razníků a kružnici nebo ovál z DXF. Nezapíše se žádný soubor. Pro tyto úlohy použijte AGIE_QN2.

Spusťte `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` do nového adresáře `FINE20`.

### Vyžádání drátu Cobra Cut D 0.25 mm pro jeden 40 mm razník

Pro jeden razník s uzavřeným polygonem z 40 mm nástrojové oceli pro práci za studena můžete použít drát Cobra Cut D 0.25 mm. Přidejte namontovanou strojní podmínku s rolí **rough**, průměrem drátu **0.25 mm** a mezerou náhledu **0.005 mm** a vyberte ji v poli podmínky operace Wire Contour. Každá podmínka vyžaduje vlastní název kvality:

| Podmínka | Kvalita | Požadavek | Průchody | Ofsety v mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tři volby vypnuté | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tři volby vypnuté | 3 | 0.245, 0.165, 0.140 |

Kus i práce mají nastavený drát **Cobra Cut D 0.25**. Úloha zachovává oddělovací úsek 1 mm. CamCraft používá první ofset dané kvality pro své kontroly bezpečné vzdálenosti při hrubování. Ofsety pocházejí ze dvou syntetických offline úloh. Jsou to hodnoty pohybu; povrch lze změřit jen na skutečné součásti. Před přiřazením TECCUT zkontrolujte, že řídicí systém zobrazuje Cobra Cut D 0.25, požadovanou kvalitu a počet průchodů. Pokud se něco z toho liší, zastavte a řez neprovádějte.

CamCraft odmítne AGIE_COBRA_RA030 a AGIE_COBRA_RA070 pro jiné tloušťky polotovaru, otvor matrice, otevřené odříznutí, skupinu razníků a kružnici nebo ovál z DXF. Nezapíše se žádný soubor.

## Vyzkoušejte syntetický razník

Z kořenového adresáře projektu spusťte dodaný skript s lokálním sestavením desktopového CLI programu CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skript importuje původní obdélníkový razník 40 × 20 × 20 mm, umístí jej do polotovaru 80 × 60 × 20 mm a nastaví bod navlečení drátu na X−30 Y0. Jeho volání postprocesoru volí oddělovací řez pomocí `options: {separationLengthMm: 1.0}`. Horní plocha polotovaru je v úloze Z0. Adresář `PUNCH40` obsahuje jmenovitý obrys v `PUNCH40.ISO`, jeho importní referenci v `PUNCH40.SBR` a kus, počáteční bod a požadovanou kvalitu v `PUNCH40.SBL`. Existující cílová umístění jsou odmítnuta. Chcete-li vytvořit další úlohu, upravte výstupní název ve skriptu.

Pro šikmý nájezd spusťte `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` s novým cílovým umístěním `POLY20`. Tento pětiúhelníkový razník má šikmou nájezdovou plochu se sklonem 3:4. Od jeho otvoru pro navlečení drátu na X−20.5 Y6 se k bodu X−12.5 Y0 najíždí kolmo na střed této plochy.

Spusťte `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` pro nájezdovou plochu se sklonem 7:10. Úloha `SLOPE20` ponechává vrtaný otvor na X−20.5 Y6. Její kolmý nájezd vychází mezi souřadnice ISO s pěti desetinnými místy. CamCraft může posunout nájezd až o 0.00001 mm směrem k odpadu a přitom zachová náběh, místo pro oddělení a bezpečnou vzdálenost hrubovacího průchodu. Obě úlohy se otevřou s nulovým počtem erozních kroků, stejně jako obdélníková úloha.

Spusťte `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` pro vnitřní zářez široký 20 mm a hluboký 1 mm. Úloha `NOTCH20` najíždí v bodě X−20 Y0 z otvoru na X−30 Y0. Jmenovitý hrot zářezu je na X0 Y9. Úloha se otevře s nulovým počtem erozních kroků, stejně jako ostatní úlohy.

Spusťte `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` pro otvor matrice. Skript vybere celý horní okraj desky 60 × 60 × 20 mm v polotovaru 70 × 70 × 20 mm. Otvor s 38 stranami má rovné stěny na X±12.5 a půlkruhové konce složené z rovných plošek. Úloha `DIE20` najíždí do stěny v bodě X−12.5 Y0 z otvoru na X−5.5 Y0. Otevře se s nulovým počtem erozních kroků. Její skript upnutí odpovídá upnutí pro razník, jen se stranou matrice.

## Seskupení zachycených razníků

Použijte jedno upnutí s 20 mm polotovarem a dvěma až devíti kompletně vymodelovanými razníky. Pro každý razník vytvořte operaci **Wire Contour**. U všech vyberte model razníku, stranu drátu **Punch** a stejný drátový nástroj a podmínku **AGIE_QN2**. Každé operaci přiřaďte vlastní otvor pro navlečení drátu a zachycení potvrďte pro každý razník zvlášť. Každý model musí být razníkem jedné operace. Další model, umístěný výkres, otvor matrice, otevřené odříznutí nebo desátá operace jsou odmítnuty.

Mezi kompletními oblastmi řezání každé dvojice razníků ponechte volný pás podél X nebo Y, a to i mezi dvěma razníky, které v programu nenásledují po sobě. Oblast každého razníku zahrnuje těleso, otvor pro navlečení drátu, 3 mm náběh, nejvzdálenější hrubovací roh z řádku pro 20 mm a poloměr drátu 0.125 mm. CamCraft úlohu odmítne, když dvě oblasti nejsou oddělené, a hlášení uvede názvy obou prací. Tato kontrola může odmítnout i některá bezpečná vnořená nebo diagonální uspořádání.

Zvolte nový název úlohy o délce nejvýše sedmi písmen a číslic. Postprocesor přidá k názvu pro každý objekt ISO jednu číslici, například `PAIR201.ISO` a `PAIR202.ISO`. Jediný soubor SBR uvádí všechny objekty ISO a jediný soubor SBL obsahuje jednu skupinu s pracemi `CUT1`, `CUT2` a tak dále v pořadí programu. Všechny práce používají počátek polotovaru a jednu požadovanou kvalitu. Každá práce se otevře s nulovým počtem erozních kroků. Každé práci přiřaďte TECCUT. V náhledu na řídicím systému zkontrolujte pořadí řezů profilu a oddělovacích řezů a otvor pro navlečení drátu u každé práce. Řídicí systém může dokončit průchody profilu všech razníků dříve, než začne jejich oddělovací řezy.

Spusťte původní příklad z kořenového adresáře repozitáře:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Levý obdélníkový razník začíná na X-30 Y0. Pravý pětistranný razník začíná na X1 Y0. Všechny čtyři soubory adresáře `PAIR20` zkopírujte společně.

Příklad se třemi razníky zapíše úlohu `TRIO20` o pěti souborech. Mřížkový příklad umístí devět obdélníkových razníků s roztečí 32 mm na polotovar 120 × 100 × 20 mm a zapíše jedenáct souborů do adresáře `NINE20`. Každý razník začíná 13 mm vlevo od svého středu.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprocesing přímého otevřeného odříznutí

Použijte 20 mm nástrojovou ocel pro práci za studena, drát Berco Cut 0.25 mm a AGIE_QN2. Zachovávané těleso vymodelujte jako jeden hranol v plné výšce. Vyberte přímou hranu stěny rovnoběžnou s X nebo Y, která sahá k protilehlým plochám obdélníkového polotovaru. V **Geometry** zvolte **Left** nebo **Right** tak, aby při průchodu vybraným řetězcem ležela řezná spára na straně odpadu. Zrušte zaškrtnutí **Start hole stated**. Postprocesor pro AgieVision prodlouží každý konec jmenovitého řezu o 4 mm mimo materiál. Na každém konci používá samostatný kolmý příjezd.

Oba vzniklé kusy upněte nezávisle na sobě. Upínky udržujte mimo celou dráhu drátu, 4 mm přesahy i oba 3 mm příjezdy. Hrubovací průchod oddělí odřezek ještě před dalšími třemi dokončovacími řezy. Samotný zachycovač dovolí, aby se odřezek pohyboval. Polotovar vystřeďte na středy instalovaných zdvihů os X a Y. V **Passes** potvrďte **Both pieces clamped through all passes** a **Stock centered in installed XY travel**. Postprocesor zkontroluje přesahy mimo materiál, body příjezdu, počátek souřadnic obrobku a obálku drátu vůči vystředěnému pojezdu 350 × 250 mm. Používá hrubovací ofset z řádku pro 20 mm (0.245 mm) plus poloměr drátu 0.125 mm. Použijte bezpečnou vzdálenost výběhu 3.6 mm nebo menší.

Zvolte **Agie Wire EDM (AgieVision)**, nastavte **Separation cut length (mm)** na nulu a zvolte nový výstupní adresář. Řídicí systém v po sobě jdoucích průchodech střídá směr pojezdu přes součást. Po TECCUT mají čtyři průchody z řádku pro 20 mm ofsety 0.245, 0.155, 0.140 a 0.134 mm směrem k odpadu. Před obráběním prověřte formální kontrolu a vykreslené čtyři řezné průchody.

Kterýkoli z obou původních příkladů spusťte z kořenového adresáře repozitáře:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Příklady vybírají protilehlé strany syntetického polotovaru 80 × 60 × 20 mm. Každý zapíše jednu úlohu pro AgieVision s názvem `LOWER20` nebo `UPPER20`. Každá úloha se otevře s nulovým počtem erozních kroků a bez oddělovacího řezu. Levá úloha má stranu `c_left` a pravá úloha má `c_right`. Bod nájezdu `stp1` a bod výjezdu `stp2` leží 4 mm za protilehlými plochami polotovaru a 3 mm od čáry na straně odpadu. Před formální kontrolou přiřaďte na řídicím systému odpovídající řádek TECCUT.

## Razník z kružnice nebo oválu z DXF

Vytvořte kvádrový polotovar o tloušťce 20 mm, importujte jeden DXF profil a umístěte jej na horní plochu polotovaru. Vytvořte svislý razník **Wire Contour** se zachycením. V **Geometry** vyberte uzavřený řetězec obrysu razníku. Řetězec musí být jedna DXF entita `CIRCLE`, nebo ovál ze dvou přímek a dvou tečných půlkruhových entit `ARC` se stejným poloměrem. Přímé strany musí být dlouhé alespoň 6 mm. Ostatní geometrie výkresu nesmí zasahovat do řezu.

Generátor a zákony pohybu drátu používají mnohoúhelník, který obklopuje každý skutečný oblouk s odchylkou do 0.000025 mm. ISO objekt pro AgieVision obsahuje jmenovité oblouky: bloky `G03` s přesnými středy oblouků jako přírůstkovými hodnotami `I` a `J`. Řídicí systém uplatňuje vlastní ofset drátu. Skript upnutí je stejný jako u modelovaného razníku.

Úloha pro AgieVision má tato omezení:

- Ovál má přímé strany rovnoběžné s X nebo Y. Otvor pro navlečení drátu umístěte alespoň 3 mm vně přímé strany tak, aby na každé straně kolmého nájezdu zůstaly alespoň 3 mm této strany.
- Kružnice má poloměr od 6 do 15 mm. Otvor pro navlečení drátu umístěte na vodorovném nebo svislém poloměru, alespoň 3 mm za kružnicí. ISO objekt začíná v tomto bodě kružnice a má dva půlkruhy. Řídicí systém provede 1 mm oddělení po kružnici.
- Středy, poloměr a konce oblouků musí ležet v ISO rastru s pěti desetinnými místy.
- Polotovar musí za každým extrémem oblouku přesahovat alespoň o 0.4 mm a celý otvor musí ležet uvnitř polotovaru. Zbytek výkresu musí zůstat mimo tuto oblast.

Otvory matric s oblouky, jiné výšky polotovaru a skupiny jsou odmítnuty. Spusťte původní příklady z kořenového adresáře repozitáře, každý s novým cílovým umístěním:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Úloha `RACE20` obsahuje ovál R10, posunutý a otočený o 90 stupňů, se středy koncových oblouků v X−6 Y1 a X10 Y1. Úloha `CIRCLE20` obsahuje kružnici R10 s otvorem v X−17 Y0. Úloha `NORTH15` obsahuje kružnici R15 s otvorem v X0 Y22.

## Razník z konvexní DXF smyčky tečně navazujících přímek a oblouků

Razníkem může být také uzavřený DXF řetězec entit `LINE` a `ARC`, který není kružnicí ani oválem. Řetězec vyberte stejně jako u oválu. Platí tyto podmínky:

- Každý spoj musí být tečný a smyčka musí být konvexní: každý oblouk se kolem razníku stáčí proti směru hodinových ručiček, nejvýše o 180 stupňů. Oblouky mohou mít různé poloměry od 0.5 do 20 mm.
- Smyčka má alespoň jednu přímou stranu a nejvýše 128 segmentů.
- Alespoň jedna přímá strana je rovnoběžná s X nebo Y. Otvor pro navlečení drátu umístěte alespoň 3 mm vně této strany tak, aby na každé straně kolmého nájezdu zůstaly alespoň 3 mm této strany. Ostatní strany mohou být šikmé.
- Všechny spoje a středy oblouků musí ležet v ISO rastru s pěti desetinnými místy. Postprocesor kontroluje v jednotkách rastru přesný čtverec poloměru na obou koncích každého oblouku a směr tečny v každém spoji.
- Polotovar musí za každým extrémem smyčky přesahovat alespoň o 0.4 mm a celý otvor musí ležet uvnitř polotovaru. Zbytek výkresu musí zůstat mimo tuto oblast.

Generátor a zákony pohybu drátu používají mnohoúhelník s nejvýše 2,048 (dva tisíce čtyřicet osm) vrcholy, který obklopuje každý skutečný oblouk s odchylkou do 0.000025 mm. ISO objekt pro AgieVision zachovává každý jmenovitý koncový bod a střed oblouku. Řídicí systém uplatňuje vlastní ofset drátu na každý oblouk a každý přímý úsek.

Spusťte původní příklady z kořenového adresáře repozitáře, každý s novým cílovým umístěním:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Úloha `ROUND20` obsahuje čtyři rohové oblouky se střídavými poloměry 6 a 4 mm a otvor v X0 Y−21. Úloha `THREEARC` obsahuje tři oblouky R5 s úhlovým rozsahem přibližně 143.13, 126.87 a 90 stupňů, šikmou přímou stranu a otvor v X12 Y−12.

## Otvor matrice z DXF řetězce přímek a oblouků

Uzavřený DXF řetězec entit `LINE` a `ARC` může tvořit jeden otvor matrice v 20 mm desce. Otvor může mít zpětné tvary: části desky do něj mohou vyčnívat. Stranu drátu nastavte na **Die**, řetězec vyberte stejně jako u razníku, otvor pro navlečení drátu umístěte dovnitř otvoru matrice a nastavte **Freed piece captured**. Platí tyto podmínky:

- Každý oblouk navazuje na sousední prvky tečně. V ostrém rohu se mohou stýkat pouze dvě přímé stěny.
- Ostrý roh v místě, kde deska vyčnívá do otvoru, je přípustný: řídicí systém vede drát kolem něj. Ostrý vnitřní roh desky nevyhoví, pokud hrubovací ofset (0.245 mm) ponechá ve vrcholu více než 0.002 mm. Použijte tam zaoblení.
- Oblouk, který se v otvoru orientovaném proti směru hodinových ručiček stáčí proti směru hodinových ručiček (vnitřní zaoblení desky), musí mít poloměr větší než hrubovací ofset 0.245 mm. Řídicí systém menší oblouk neodmítne: vynechá jej z každého průchodu s větším ofsetem a vyřízne ostrý roh. CamCraft jej odmítne. Všechny oblouky mají poloměry od 0.5 do 20 mm.
- Stěny, které spolu nesousedí, jsou od sebe vzdáleny o více než dva hrubovací ofsety plus nejdelší hrubovací roh, tedy přibližně o 1 až 1.2 mm.
- Alespoň jedna přímá stěna je rovnoběžná s X nebo Y. Otvor pro navlečení drátu umístěte dovnitř otvoru matrice, alespoň 3 mm od této stěny, tak, aby na každé straně kolmého nájezdu zůstaly alespoň 3 mm stěny. Celý 2 mm otvor pro navlečení je od každé stěny vzdálen více než 1 mm a přímý nájezdový úsek zůstává od každé jiné stěny vzdálen více než 0.4 mm. CamCraft najíždí na nejbližší takovou stěnu.
- Všechny spoje a středy oblouků musí ležet v ISO rastru s pěti desetinnými místy a čtverce poloměrů na obou koncích každého oblouku musí být stejné. Řídicí systém posune střed oblouku, jehož poloměry se liší nepatrně, a pokud se liší více, nevykreslí žádnou dráhu.
- Mezi každou stěnou i extrémem oblouku otvoru a hranou polotovaru ponechte alespoň 0.4 mm desky. Ostatní geometrie výkresu se nesmí otvoru dotýkat ani do něj zasahovat.

ISO objekt uvádí jmenovitý otvor proti směru hodinových ručiček od nájezdu pomocí bloků `G01`, `G02` a `G03` a přírůstkových středů `I`/`J`. Skript upnutí je upnutí matrice (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Úloha `REENT20` obsahuje rohy R2, zub se dvěma ostrými špičkami na pravé stěně, jazýček s kulatou špičkou R4 na horní stěně a otvor pro navlečení v X0 Y−7. Na offline kopii softwaru řídicího systému se úloha importovala s nulovým počtem kroků, převzala řádek TECCUT pro 20 mm a prošla kontrolou FORMALCHECK. Vykreslení ukázalo hrubovací průchod uvnitř otvoru matrice, soustředný oblouk pro každé zaoblení, kruhový obrat u každé špičky zubu a 1 mm oddělení před nájezdem.

## Otevření úlohy v řídicím systému Agie Control

Všechny soubory z adresáře úlohy uchovávejte pohromadě. Skupina razníků má pro každou práci jeden ISO objekt: importujte každý z nich. Ve správci souborů řídicího systému otevřete **Imp/exp** a importujte ISO objekt do **ISO Sys**. Potom importujte SBL do **SBL Sys** a odpovídající SBR ponechte vedle SBL. V seznamu obrobků zvolte **New workpiece → Script Files**, vyberte importovaný SBL a potvrďte tlačítkem **OK**.

Vyberte nově vytvořený kus. Po opakovaném importu si může dřívější kus ponechat své obráběcí kroky. Porovnejte ISO geometrii a otvor pro navlečení drátu nové práce s upnutím. Zkontrolujte, že nová práce zobrazuje **[0]**. V tomto okamžiku by **FORMALCHECK** měl hlásit nedefinovanou technologii.

1. U nové práce otevřete **Work Details**. Ověřte ocel **0001**, drát **Berco Cut 0.25**, zvolenou výšku polotovaru (**15**, **20**, **40** nebo **80 mm** pro razník, **20 mm** pro matrici) a platnou kvalitu práce. Požadované hodnoty **CCB030** jsou **Ra 0.30**, **Te 1.50** a **Tkm 1.00**, přičemž tři volby jsou vypnuté. Pro **CCB035** je požadovaná hodnota Ra **0.35** a volba rychlosti je nastavena. Zkontrolujte dvě volby, které zobrazuje řídicí systém. Rezidentní kvalita se stejným názvem může obsahovat jiné hodnoty.
2. Pokud se některá zobrazená hodnota liší, použijte u této práce **Quality → Define** a vyberte požadované hodnoty. Před pokračováním potvrďte platná nastavení.
3. Otevřete **Technology**, vyberte **TECCUT** a na odpovídajícím řádku zvolte **Assign**. Zkontrolujte vygenerované kroky. Hrubovací a dokončovací ofsety se musí shodovat s řádkem zvolené tloušťky polotovaru v části [Ofsety QN2 podle tloušťky polotovaru](#qn2-offsets-by-stock-thickness), a to v tomto pořadí. Přehled postprocesoru uvádí tytéž čtyři ofsety. Pro **CCB035** místo toho zkontrolujte název technologie a pět ofsetů v části **Požadavek na Ra 0.35 µm pro jeden 20 mm razník**. Deska matrice a otevřené odříznutí mají vždy tloušťku 20 mm, takže používají řádek pro 20 mm. Pro 20 mm polotovar jsou ofsety **0.245, 0.155, 0.140 a 0.134 mm**.
4. Spusťte **FORMALCHECK**. Zkontrolujte chyby a varování. Uložte díl a spusťte **GRAFICHECK**. Zkontrolujte nastavený vztažný bod XY a pojezd osy, najetí od otvoru a korekci: vně u razníku, uvnitř u otvoru matrice. Ověřte oddělovací úsek 1 mm, pořadí dokončovacích řezů a podepření pro uvolnění razníku nebo jádra. CamCraft nepřikazuje ruční pauzu před oddělovacím řezem.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=cs&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=cs&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).
