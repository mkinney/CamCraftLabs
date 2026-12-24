> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testování postprocesoru Brother HS-70A

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Postprocesor `brother-hs-wire.cps` ("Brother HS Wire EDM") a soubor stroje `brother-hs70a.mch` ("Brother HS-70A") jsou napsány podle manuálů Brother, ne podle běžícího řídicího systému (#7518). Jejich výstup zatím nikdo na stroji HS-70A nespustil. Tato stránka prvnímu testerovi krok za krokem říká, jak program bezpečně zkontrolovat a co nahlásit.

Zdroje a stránka, na které se každý údaj nachází, jsou uvedeny v `docs/decisions/7518-brother-hs-wire-post.md`.

## Co postprocesor zapisuje

Čtvercový razník 20 x 20 mm, zpracovaný postprocesorem s výchozími volbami, je tento program (referenční soubor `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

Ofset 0.165 mm odpovídá ukázkové technologické podmínce (drát 0.25 mm, mezera 0.04 mm).

- `G92 X Y` znamená „drát teď stojí v tomto bodě“. Drát tam umístíte před startem cyklu (ručním pojezdem, vyhledáním hrany nebo vystředěním v otvoru, drát svisle), jak pro počáteční bod obrábění popisuje návod k obsluze HS-70A.
- Program se zastaví (`M00`), abyste mohli navléknout drát a načíst technologickou podmínku, a pak znovu, abyste mohli přestřihnout drát a odstranit jádro.
- Žádné slovo `F`: rychlost řezání určuje technologická podmínka.
- Žádné `G41` / `G42`: ofset drátu (poloměr drátu plus jiskrová mezera) je už zahrnut v dráze. Nastavte ofset v řídicím systému na nulu, nebo nevolejte ofsetový registr.
- Oblouky jsou `G2` / `G3`, přičemž `I J` se měří od počátku oblouku.

## Před prvním testem

1. Otevřete editor stroje na "Brother HS-70A". Zadejte pojezdy X, Y, U a V svého stroje. Manuály je neuvádějí, takže soubor žádné neobsahuje.
2. Nahraďte ukázkové technologické podmínky `1` a `2`: nastavte průměr drátu a jiskrovou mezeru té podmínky, kterou načtete v řídicím systému. Ofset dráhy je polovina průměru drátu plus mezera. S ukázkovými čísly je rozměr součásti špatný.
3. Zpracujte postprocesorem čtvercový razník 20 x 20 mm (Wire Contour, strana Punch, počáteční bod 10 mm vně čtverce) na ploché odpadní desce o tloušťce přibližně 10 mm.

## Krok 1 - zkontrolujte program na obrazovce řídicího systému (bez pohybu)

1. Nahrajte soubor do řídicího systému (jak na to, viz otázky níže). Pro nahrání nebo úpravu programu musí být klíč ochrany dat v poloze OFF.
2. Přečtěte si program na obrazovce PROGRAM. Sledujte, zda se při jeho čtení řídicím systémem neobjeví alarmy. Zapište si číslo a text každého z nich.
3. Zapněte zámek stroje ([M.LCK]) a spusťte program v režimu MEM. Osy se nepohybují. Na grafické obrazovce nebo na obrazovce polohy zkontrolujte, že:
   - dráha je čtverec 20 x 20, ne 20 x 20 µm a ne 1000krát příliš velká (otázka desetinné tečky);
   - počáteční bod je tam, kde uvádí komentář v programu;
   - program se zastaví na každém `M00`;
   - běh skončí na `M02` bez alarmu.
4. Vypněte zámek stroje.

## Krok 2 - chod nasucho s nenavlečeným drátem

1. Zvedněte Z tak, aby byla horní tryska v bezpečné vzdálenosti od desky.
2. Nenavlékejte drát. Ponechte vypnutý obráběcí výkon ([ELEC]) i vodu.
3. Najeďte vodítky na počáteční bod.
4. Spusťte program v režimu MEM s nízkou posuvovou rychlostí (režim chodu nasucho nebo nejnižší rychlost stolu). Na každém `M00` znovu stiskněte [START].
5. Sledujte, jak vodítka objíždějí čtverec. Pokud se tryska přiblíží k upínce, zastavte tlačítkem [HOLD].

## Krok 3 - vyřezání čtverce v odpadním materiálu

1. Použijte šetrnou technologickou podmínku z vlastní tabulky podmínek (nízký výkon).
2. Navlékněte drát v počátečním bodě, drát svisle.
3. Spusťte program. Na prvním `M00` načtěte technologickou podmínku a potom stiskněte [START].
4. Po řezu, na druhém `M00`, přestřihněte drát a odstraňte jádro.
5. Změřte čtverec. Nahlaste naměřený rozměr a také drát, mezeru a ofset, které jste použili.

## Volby postprocesoru k vyzkoušení, když řídicí systém odmítne některé slovo

| Volba | Výchozí hodnota | Vyzkoušejte, když |
|---|---|---|
| Formát čísel | Desetinná tečka (`X12.5`) | Čtverec je 1000krát příliš malý nebo řídicí systém odmítne tečku: zvolte Integer um (`X12500`) |
| Počáteční bod | `G92 X Y` | Řídicí systém odmítne `G92`: zvolte Work offset (posunutí počátku) a nastavte počátek obrobku v řídicím systému |
| Zapisovat G21 / G20 | zapnuto | Řídicí systém odmítne `G21` |
| Zapisovat řádek O | zapnuto | Řídicí systém odmítne řádek `O` v souboru |
| Volání technologické podmínky | Zastavení `M00` a poznámka | Potvrdíte, že `G210 U<n>` volá uloženou technologickou podmínku |
| Zakončení řádků | LF | Přenos vyžaduje CR LF |

## Otevřené otázky

Odpovězte prosím na každou z nich v issue nebo v PR a uveďte text alarmu, pokud se nějaký objeví.

1. Čte HS-70A desetinnou tečku (`X12.5`), nebo celočíselné µm (`X12500`)?
2. Přijímá `G21` a `G20`?
3. Přijímá `G92 X Y`? Pokud ne, který kód nastavuje počáteční bod?
4. Přijímá v souboru `%` a řádek `O`?
5. Který kód volá uloženou technologickou podmínku (`G210 U<n>`)? Nebo podmínky nastavujete jen na obrazovce?
6. S AWT: který M kód navléká drát (M522?) a který M kód ho přestřihne?
7. Který kód zapíná úkos a kterým slovem se zadává úhel? (Dokud to není známo, postprocesor úkos odmítá.)
8. Používá vaše dílna `G41` / `G42 H<n>` (ofset drátu v řídicím systému)?
9. Přijímá řídicí systém `M01`? (Postprocesor zapisuje pro každé zastavení `M00`.)
10. Jak se programy dostávají do řídicího systému (Ethernet, RS-232C, disketa, USB)? Jaké zakončení řádků, přenosová rychlost a parita?
11. Jaké jsou zdvihy X, Y, U, V a Z a maximální úhel úkosu?
12. Je funkce zkosení/zaoblení rohů ve výchozím nastavení zapnutá?

Po dokončení testu jej nahlaste pomocí formuláře issue "Machine support report".

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
