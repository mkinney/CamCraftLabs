+++
title = "Odvod třísek a chladicí kapalina"
description = "Jak dostat třísky z hlubokých řezů a jaká nastavení chladicí kapaliny CamCraft zapisuje."
weight = 5
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Zásady

**Třísky musí z řezu odejít.** Tříska, která zůstane v hluboké kapse nebo drážce, se řeže znovu. To zahřívá břit, poškrábe povrch a může způsobit zaseknutí nástroje. Riziko roste s hloubkou, u úzkých drážek (kde třísky nemají kam odcházet) a u lepivých materiálů.

**Hluboké kapsy a drážky.** Řežte po krocích s omezenou hloubkou, ne na celou délku břitu. V drážce mohou třísky odcházet jen zubovou mezerou nástroje, proto použijte lehčí řez, menší hloubku řezu nebo nástroj s menším počtem břitů.

**Přerušované vrtání.** V hluboké díře provádí vrták mezi jednotlivými záběry částečný nebo úplný odskok, aby se odstranily třísky a chladicí kapalina se dostala ke špičce. Díra hlubší než několik průměrů to obvykle vyžaduje.

**Vzduch, mlha nebo zaplavení.** Zaplavovací chladicí kapalina chladí a vyplachuje třísky a hodí se na ocel a hluboké řezy. Mlha je mírnější. Proud vzduchu odstraňuje třísky a nezpůsobuje tepelné šoky, které u slinutého karbidu vyvolává přerušované chlazení kapalinou; je to běžná volba pro hliník a plasty. Chlazení středem nástroje přivádí kapalinu ke špičce v hluboké díře.

## Co dělá CamCraft

- **Přerušované vrtání.** Volba **Cycle** u operace pro vrták nabízí **Peck** pro lámání třísky a **Deep peck (full retract)** pro úplný odskok mezi záběry, vedle cyklů vrtání, řezání závitů a vyvrtávání. **Peck depth** nastavuje přírůstek. **Dwell at bottom** platí pro cykly, které to podporují.
- **Stepdown** omezuje hloubku jedné úrovně v kapsách a drážkách.
- **Coolant** se volí pro každou operaci zvlášť: **Off**, **Flood**, **Mist**, **Air** nebo **Through tool**. Postprocesor pro danou operaci zapne vlastní kód stroje. **Air** je ofuk vzduchem, který odstraňuje třísky bez kapaliny. Volba, pro kterou stroj neuvádí žádný kód, například vzduch na stroji bez položky pro vzduch nebo chlazení středem nástroje na stroji, který ho nemá, zablokuje postprocesing a hlášení ji jmenuje; kód se nezapisuje odhadem. Režimy chladicí kapaliny deklaruje soubor stroje; viz [Typy strojů](@/guide/check-and-post/machines.md). Stroj, jehož jediným chlazením je vzduch, zahajuje nové operace s volbou **Air**.
- **Výchozí hodnota pochází ze stroje.** Nová operace začíná s chladicí kapalinou, kterou soubor stroje uvádí jako výchozí. Frézky (routery) Grbl, grblHAL, TinyG a Sienci AltMill zahajují nové operace s volbou **Off**: většina hobby routerů nemá zaplavovací chladicí kapalinu a jejich pin M8 často není zapojený nebo ovládá něco jiného. Volby Flood a Mist zůstávají k dispozici pro router, který je má. Soubor stroje, který neuvádí výchozí hodnotu, zahajuje nové operace s volbou **Flood**, nebo se svou první chladicí kapalinou, pokud zaplavování neuvádí. Operace si ponechává chladicí kapalinu, kterou má uloženou, takže u existujícího dokumentu je výstup postprocesoru stejný jako dřív.
- **Dokument si uchovává vlastní kopii stroje.** Dokument uložený dříve, než tato výchozí hodnota existovala, stále zahajuje nové operace s volbou **Flood**. Chcete-li získat výchozí hodnotu stroje, vyberte stroj znovu ve výběru strojů.

CamCraft třísky nemodeluje, takže vám nemůže říct, že se drážka zanese třískami. Sledujte první řez.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
