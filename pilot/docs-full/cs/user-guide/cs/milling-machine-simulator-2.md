> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testování v Milling Machine Simulator 2

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Hra Milling Machine Simulator 2 obsahuje "Five-axis CNC mill" (pětiosou CNC frézku): horizontální frézku v uspořádání stroje Grob G550. CamCraft pro ni má soubor stroje a její programy zpracovává postprocesorem Fanuc. Tento návod vám říká, jak vytvořit program postprocesorem, jak jej poprvé spustit ve hře a co zkontrolovat. Tato práce je vedena jako issue #7522. Napište nám tam, co vidíte.

CamCraft zatím nebyl vyzkoušen se hrou. Každý program považujte za neotestovaný, dokud nespustíte níže uvedenou sadu pro řez naprázdno.

## Stroj

- **Soubor stroje:** `Horizontal 5-axis A/B (G550-style, MMS2)` v knihovně strojů (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Osy:** vřeteno je vodorovné, ve směru Z. X je vodorovná, Y směřuje nahoru. Stůl sedí na výkyvném rameni (A, kolem X, -45 až +225 deg). Otočný stůl rotační osy (B) je nesen ramenem a otáčí se bez omezení.
- **Při A0 B0 směřuje stůl nahoru.** B se pak otáčí kolem svislé přímky (Y). Při A90 směřuje plocha stolu k vřetenu.
- **Pojezdy:** X 510, Y 825, Z 1350 mm (čísla, která zobrazuje hra).
- **Řídicí systém:** G-kód ve stylu Fanuc s 5osým řízením středového bodu nástroje (`G43.4`). Program udává špičku nástroje v posunutí počátku a řídicí systém otáčí osami A a B a pohybuje osami X, Y a Z tak, aby špička zůstala na dráze. Hra nastavuje posunutí počátku při A0 B0.

Hodnoty, které nejsou známy, jsou v souboru stroje označeny EXAMPLE nebo nejsou uvedeny (viz „Otevřené otázky“).

## Nastavení úlohy v CamCraft

1. **Stroj:** pro upnutí vyberte `Horizontal 5-axis A/B (G550-style, MMS2)`. Jeho postprocesor je `Fanuc`.
2. **Volba postprocesoru:** ve volbách postprocesoru Fanuc (skupina "Behavior") nastavte **Tool offset words** na **Mounted tool**. Hra přebírá délku a poloměr nástroje ve vřetenu, takže postprocesor pak zapisuje `G43`, `G43.4` a `G41`/`G42` bez slova `H` a bez slova `D`. S touto volbou postprocesor odmítne korekci na opotřebení: hra uplatňuje plný poloměr nástroje. Z příkazového řádku: `--option toolOffsetWords=mounted`.
3. **Posunutí počátku (souřadný systém obrobku, WCS):** X, Y a Z programu musí při A0 B0 odpovídat X, Y a Z hry. Natočte souřadný systém obrobku (WCS) daného upnutí tak, aby:
   - osa X souřadného systému obrobku (WCS) vedla podél osy X stroje (zleva doprava, když stojíte čelem ke stolu);
   - osa Y souřadného systému obrobku (WCS) směřovala nahoru, ven z plochy stolu (u součásti modelované se Z nahoru je osa Y systému WCS osou +Z modelu);
   - osa Z souřadného systému obrobku (WCS) směřovala od součásti k vřetenu (vodorovně).

   Před zpracováním postprocesorem zkontrolujte ve výřezu zobrazení trojici os souřadného systému obrobku (WCS). Horní plocha součásti je pak dosažitelná při A90. 3osá operace při A0 B0 provádí řez na té ploše součásti, která směřuje k vřetenu.
4. **Počátek:** pokud to jde, umístěte počátek souřadného systému obrobku (WCS) na osu B (střed otočného stolu rotační osy), například do středu horní plochy polotovaru. Vlastní kontrola indexování v CamCraft předpokládá, že přímky os A a B procházejí počátkem. Výstup `G43.4` na tom nezávisí: hra drží špičku vzhledem k posunutí počátku, které nastavíte.

## Postprocesor

Zpracujte postprocesorem jako obvykle a uložte program jako soubor `.nc`. Program:

- začíná znakem `%` a číslem `O` a zapisuje `G21` (mm);
- zapíná `G43.4` před prvním naklopeným pohybem a zapisuje A a B do bloků `G00`/`G01`; posuvová rychlost je v mm/min (`G94`);
- zapisuje úhly A a B stroje (kladná hodnota A otáčí plochu stolu směrem k vřetenu, viz „Otevřené otázky“);
- nechá osu B přejet přes 360 deg: B jde od posledního úhlu nejkratší cestou, takže průchod přes B 180 pokračuje na 190, ne zpět na -170;
- mezi operacemi zdvihne osu Z pomocí `G91 G28 Z0` a otočí A a B zpět na nulu. Pokud B v tu chvíli stojí na 270 nebo 360, otočí se o tuto hodnotu zpět při zdvižené ose Z.

CamCraft odmítne zpracovat postprocesorem následující případy a v hlášení je jmenovitě uvede:

- A mimo rozsah -45..225 deg;
- řez, při kterém by se A nebo B otočila o mnohem víc, než o kolik se změní jeho osa nástroje. To se stává poblíž A90, kde B nemá žádný význam: pokud dráha prochází přes středovou přímku stolu a nástroj leží podél ní, B se tam musí otočit o půl otáčky. Rozdělte dráhu nebo nástroj odkloňte od svislice;
- naklopený pevný cyklus (`G81`-`G89` při `G43.4`).

## Načtení do hry

Zkopírujte soubor `.nc` do složky, ze které hra čte své programy, a otevřete jej na pětiosé frézce. Hra zobrazuje bloky na své obrazovce.

## První bezpečný test: sada pro řez naprázdno

Nejprve použijte programy ve složce `docs/tester-kits/horizontal-ab-5axis-mms2/`. Udržují špičku alespoň 10 mm od krychle o hraně 100 mm a nikdy neprovádějí řez. Co dělá každý program, si přečtěte v souboru README této složky.

1. Položte na stůl krychli o hraně 100 mm, vystředěnou na ose B. Použijte nástroj o průměru nejvýše 10 mm a délce nejvýše 80 mm.
2. Při A0 B0 nastavte G54 do středu horní plochy krychle. **Pro první spuštění nastavte G54 Y o 100 mm výš, než je tato plocha.** Všechno pak probíhá 100 mm nad krychlí.
3. Spusťte `indexed_faces.nc` v režimu **single block** (blok po bloku) se **sníženým override posuvové rychlosti a rychloposuvu**, pokud je hra má. Před spuštěním dalšího bloku každý blok sledujte.
4. Když první spuštění proběhne dobře, nastavte G54 Y zpět na plochu a spusťte program znovu. Potom stejným způsobem spusťte `tcp_cone.nc`.

## Co zkontrolovat

- **Program se načte.** Dejte nám vědět, pokud hra odmítne `%`, řádek `O0001`, `G43 Z200.` bez `H` nebo jakýkoli jiný blok. Uveďte ten řádek.
- **Směr +A.** U prvního bloku `A90.` se musí plocha stolu otočit směrem k vřetenu. Pokud se otočí od něj, zastavte: znaménko osy A v souboru stroje je pro tuto hru špatně.
- **Směr +B.** V souboru `indexed_faces.nc` přivede blok `B90.` k vřetenu tu plochu krychle, která byla na +X (při A0 B0). Pokud přijde plocha -X, znaménko osy B je špatně.
- **Řízení středového bodu nástroje.** V souboru `tcp_cone.nc` musí špička zůstat v jednom bodě, zatímco se A a B otáčejí. V souboru `indexed_faces.nc` musí čtyři čtverce nad horní plochou (B0, B90, B180, B-90) ležet na stejném místě krychle.
- **B pokračuje dál.** B stoupá na 270 na bocích a na 360 u kužele. Nesmí se na 180 otočit zpět.
- **Žádná kolize.** CamCraft zkontroloval těleso nástroje pouze vůči krychli. Nezná tvar výkyvného ramene, stolu ani skříně vřetena. Sledujte je, když se A naklápí směrem k -45 a směrem k 90.

## Co zde CamCraft nekontroluje

- `camcraft-sim` neumí číst programy se slovy A a B, takže simulace polotovaru se na nich nespustí. Testy v sadě pro testery kontrolují těleso nástroje vůči krychli vlastním modelem.
- Kontrola stroje v CamCraft posuzuje pojezd osy A, větev rotační dvojice u každého pohybu a X, Y a Z tak, jak je udává program (špička v posunutí počátku). Neposuzuje polohy saní při `G43.4`: hra přepočítává špičku na polohy saní a CamCraft neví, kde leží středy rotačních os. Program, který kontrolou projde, může ve hře přesto narazit na mez pojezdu saní.

## Otevřené otázky

Odpovězte na ně v #7522. Každá odpověď změní soubor stroje a některé změní i program.

1. Kde leží přímka osy A vzhledem k počátku stroje a kde je střed stolu B? Jak vysoko je horní plocha stolu nad středem B?
2. Kterým směrem se stůl otáčí pro +A a pro +B?
3. Jaké jsou rychlosti rychloposuvu a nejvyšší posuvová rychlost os X, Y, Z (mm/min) a os A a B (deg/min)?
4. Kde probíhá výměna nástroje? Kde je Z0 stroje: je to poloha odskoku, dál od stolu?
5. Odmítá nebo ignoruje hra slovo `H` u `G43`/`G43.4` a slovo `D` u `G41`/`G42`?
6. Vrací se zobrazení B po 360 deg na začátek, nebo uchovává hodnotu přes více otáček (například 720)?
7. Jaké jsou nejvyšší otáčky vřetena a kolik je kapes pro nástroje?
8. Přijímá hra na začátku programu `%` a řádek s číslem `O`?

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
