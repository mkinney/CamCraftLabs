+++
title = "Odzkoušení programu"
description = "Simulace, ověření a význam jeho odmítnutí, běh naprázdno, zpracování blok po bloku a kontrola prvního kusu."
weight = 7
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Zásady

Program je tvrzení, že dráha je bezpečná a odebírá správný materiál. Ověřte ho po etapách, z nichž každá je levnější než havárie:

1. **Simulate** řez polotovaru a porovnejte výsledek s modelem.
2. **Běh naprázdno** na stroji s vypnutým vřetenem a nástrojem dostatečně vysoko nad součástí (například se zvýšeným ofsetem Z), při kterém sledujete celou dráhu, zda se neděje něco neočekávaného.
3. **Blok po bloku** projeďte první řezy: vždy jeden řádek, s overridem posuvové rychlosti a rychloposuvu staženým na nízkou procentní hodnotu, s rukou na tlačítku stop a se sledováním zbývající dráhy.
4. **První kus.** Obrobte jednu součást, změřte ji a teprve potom spusťte sérii.

Software kontroluje údaje o modelu, polotovaru, nástroji a stroji, které dostal. Nemůže vidět upínku, kterou jste zapomněli zadat, ani chybnou délku nástroje.

## Co dělá CamCraft

- **Simulate** přehraje program proti polotovaru. **Deviate** barevně označí, kde zbývá materiál nebo kde program provedl řez do součásti, a **Frame rest** a **Frame gouge** přejdou na nejhorší místo v každém z obou případů. **Paths** zobrazí společně dráhy nástroje uložené v mezipaměti.
- **Verify** se spouští při **Post**. Program zapíše jen tehdy, když je každá operace vygenerovaná a aktuální, žádná nemá blokující varování a celý program projde kontrolou: žádné zaříznutí do součásti, žádný pohyb nenarazí do upínacího přípravku, žádný rychloposuv neprochází polotovarem a žádný pohyb nepřekračuje mez udanou nasazeným strojem. Viz [Postprocesing](@/guide/check-and-post/posting.md).
- **Co znamená odmítnutí.** Zpráva uvádí operaci a problém. Odmítnutí kvůli zaříznutí znamená, že simulovaný nástroj odebral materiál modelu; odmítnutí kvůli varování uvádí označené pohyby, které jsou vyznačeny v pohledu. Tabulka běžných zpráv je v částech [Jak číst odmítnutí](@/guide/reference/refusals.md) a [Řešení problémů](@/guide/reference/troubleshooting.md).
- **Proč odmítnout, a ne jen varovat.** Varování v dialogovém okně se odklikne a program se přesto vygeneruje. Pokud by výstup mohl zavést nástroj do součásti nebo do upínacího přípravku, CamCraft nezapíše nic a případný existující soubor ponechá beze změny. Informativní poznámky se zobrazují u operace a postprocesing neblokují. Patří mezi ně například kvalita hřebínků, vzdálenost hledání dotykové sondy, dosah břitů, volba nájezdu a záběr nástroje. Tyto poznámky si před obráběním přečtěte; poznámka nenahrazuje kontroly kolizí.
- **„Neposouzeno“ neznamená „v pořádku“.** Prohledávání skrytého materiálu, které vyčerpá svůj výpočetní limit, se hlásí jako neposouzené a zablokuje postprocesing. Nikdy se nepovažuje za nulový zbývající materiál. Pokud simulaci polotovaru pro program nelze dokončit, ohlásí se důvod. Postprocesing může pokračovat jen tehdy, když program pokrývají aktuální kontroly operací a ostatní požadované kontroly projdou; jinak je odmítnut. V režimu Envelope se u přímého řezu se svislou osou, provedeného čelně plochou stopkovou frézou nebo frézou s rohovým rádiusem, kontroluje zaříznutí do tělesa modelu; jakýkoli obloukový nebo nakloněný řez těmito nástroji je z bezpečnostních důvodů vyhodnocen jako zaříznutí. U 3D Finish Waterline s těmito frézami pak Envelope změří zbývající polotovar: stopy po stupních mezi úrovněmi se zobrazí jako poznámka o hřebíncích a polotovar v rohu těsnějším, než dovoluje fréza, je pojmenován (druh MCP `rest_unformed`) a zablokuje postprocesing. U žádného jiného řezu čelně plochou frézou nebo frézou s rohovým rádiusem Envelope zbývající polotovar neměří. Po dokončení kontroly geometrie se svislou osou ohlásí `flat or bull-nose rest unmeasured from move <n>` (druh MCP `rest_unjudged`) a zablokuje postprocesing, místo aby zbývající polotovar považoval za nulový. Obloukový nebo nakloněný řez, který nelze posoudit, ohlásí místo toho zaříznutí, bez tohoto varování o zbytkovém materiálu. (3D Finish přijímá čelně plochou stopkovou frézu nebo frézu s rohovým rádiusem pouze ve vzoru Waterline; ostatní operace frézování v režimu Envelope stále vyžadují kulový nástroj.)
- **Polotovar, na který kulový nástroj nedosáhne.** Při průchodu kulovým nástrojem se svislou osou je polotovar skrytý pod vlastním materiálem součásti (uzavřený příčný otvor, vybrání), kterého se nástroj v žádné poloze shora nemůže dotknout bez řezu do součásti nad ním, uveden se svou hloubkou a místem (druh MCP `beyond_reach`) a nezablokuje postprocesing: musí ho obrobit jiné upnutí nebo fréza na vybrání. Při nakloněném průchodu zůstává tento polotovar zbývajícím polotovarem daného průchodu a zablokuje postprocesing; u kulového nástroje se zúženým krčkem končí dosah u krčku, takže postprocesing zablokuje i polotovar pod přesahem, pod který by krček mohl projet.
- **Listy upnutí** uvádějí pro obsluhu nástroje každého upnutí v pořadí výměny spolu s odhadovaným časem.

Zelený výsledek kontrol není zárukou. U každého nového programu proveďte výše uvedené kroky: zkušební běh naprázdno, zpracování blok po bloku a kontrolu prvního kusu.

## Simulace polotovaru v aplikaci CamCraft

Tyto body popisují, co simulace polotovaru dělá v tomto vydání:

- Když je v Browser skrytý řádek Stock (polotovar) aktivního upnutí, na řádku pod ovládáním přehrávání simulace se zobrazí: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Polotovar je skrytý, takže úběr materiálu se nezobrazuje. Chcete-li ho vidět, zobrazte v Browser řádek Stock.)
- Když má program více než jedno upnutí, simulace zobrazuje neobrobený polotovar. Slouží to jen k zobrazení. Na kartě přehrávání je uvedeno "Uncut stock shown (display only)" (zobrazen neobrobený polotovar, pouze pro zobrazení) a řádek nad pohledem uvádí, který polotovar operace používají, například "the operations of Setup2 use what Setup1 leaves behind" (operace druhého upnutí používají to, co zůstane po prvním upnutí). Uvádí to také stránka nastavení takového upnutí.
- Jádro založené na poli provádí dlouhé průchody a hluboká zanoření širokého nástroje po částech. Řez provede i krátký pohyb širokého nástroje. Dříve jádro založené na poli odmítalo pohyby, které sloupcové jádro provedlo.
- Strana polotovaru, která je o několik kroků čísla s plovoucí řádovou čárkou delší než celý počet buněk, nedostane navíc žádný sloupec, vrstvu ani vyhodnocovací buňku.
- Dno řezu, které leží na vzorkovací mřížce, se metodou pochodujících čtyřstěnů převede na síť tvořící platné uzavřené těleso, a to i tehdy, když jeho vzorky mají nepatrné hodnoty obou znamének.
- Kontrola uzavřenosti sítě odmítne hranu, ke které přiléhají čtyři nebo více plošek, nejen lichý počet. Pro takovou síť se jako náhradní postup použije metoda pochodujících čtyřstěnů.
- Export polotovaru zapíše síť obrobeného polotovaru jako uzavřené těleso, a to i tam, kde jsou její rohy blíže u sebe, než je přesnost čísel s plovoucí řádovou čárkou v souboru STL. Před zápisem sloučí a zkontroluje rohy, které v souboru splývají.
- Svislý rychloposuv při frézování, který prochází hotovou součástí, je zablokován. Starší mezipaměti dokončovacích drah je nutné vygenerovat znovu.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
