+++
title = "Indexované obrábění: 3+1 a 3+2"
description = "Natočte rotační osu na pevný úhel a potom proveďte řez běžnými 3osými operacemi."
weight = 2
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Při indexovaném obrábění zůstávají rotační osy během řezání nástrojem v klidu. Nástroj nebo součást se po celou operaci drží v jedné orientaci, takže samotný řez je běžné 3osé obrábění. Použijte je pro několik ploch jedné součásti v jednom upnutí, pro přístup k šikmé ploše a pro kratší nástroje u hlubokých prvků.

CamCraft má pro oba druhy jeden ovládací prvek: skupinu **Tilted plane (3+2)** u rovinné operace. Nejde o samostatný režim stroje.

## Nastavení

1. Připojte soubor stroje s rotační osou, kterou potřebujete (viz [seznam dodávaných strojů](@/guide/multi-axis/_index.md)).
2. Přidejte rovinnou operaci. Naklopení přijímají: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer a Circular. Vrtání, 3D operace a operace víceosového obrábění, soustružení, Trochoidal Slot, Probe a Plasma naklopení nemají.
3. V jejích vlastnostech zaškrtněte **Tilted plane (3+2)**. Nastavte **Tool axis A** a **Tool axis B** (ve stupních) a **Plane origin** X, Y a Z (bod, ve kterém je ukotvena rovina řezu, ve světových souřadnicích v mm). A je při vytvoření příkazu omezena na -90..90 a B na -180..180; vše ostatní je odmítnuto. C se ponechává na stroji.
4. Každý pohyb operace drží tuto jednu polohu. Výběry, ofsety a hranice operace se čtou v naklopené rovině s vlastními osami X a Y této roviny.

Každá operace má vlastní naklopení, takže jedno upnutí může obsahovat několik indexací: nastavte u každé operace jiné naklopení. Změna naklopení je běžná úprava parametru, kterou lze vrátit zpět.

**3+1** je naklopení s nastavenou A a s B na nule na stroji s jedním stolem A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** nastavuje A i B na stroji se dvěma rotačními osami (`tilthead.mch`).

## Posunutí počátku při každé indexaci

Na stroji s rotační osou ve stole se posunutí počátku umisťuje v souřadné soustavě upnutí a postprocesor při indexování natáčí stůl kolem osy otáčení rotační osy. `tormach.cps` a `haas.cps` zapisují naklopenou dráhu v natočené soustavě, takže Y0 a Z0 posunutí počátku musí ležet na ose rotace A; každý z nich to uvádí v poznámce u první indexace. Kontrola vykývnutí při indexaci vychází ze stejného předpokladu: počátek souřadného systému obrobku (WCS) leží na přímce rotační osy. Upnutí, jehož počátek WCS je jinde (první strana s počátkem obrobku na horní ploše polotovaru), udává, jak daleko je počátek od osy otáčení, a kontrola měří odtud ([Vykývnutí při indexaci](@/guide/multi-axis/checks.md#index-swing)).

Jak se indexace zapíše na výstup, závisí na postprocesoru:

- `tormach.cps` zapisuje samotnou osu A jako `G0 A..` po odskoku na bezpečnou polohu Z stroje, a to na začátku sekce. Na indexované ploše nezapisuje do řezného pohybu žádné slovo A. Odmítá naklopení B nebo C, úhel A za uvedeným pojezdem, oblouk při naklopení (nakloněná dráha se skládá z tětiv), pohyb otáčející osou A, který není přímkovým `G0` / `G1`, a naklopení na stroji bez osy A kolem X. Osa A, která se otáčí uvnitř operace, se zapisuje v režimu `G93` (viz [Plynulé 4osé obrábění](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` zapisuje osu A stejným způsobem, jako `G53 G0 Z` na bezpečnou polohu Z stroje a potom samotné `G0 A..`, na začátku sekce, s `M11` před ním a `M10` za ním, pokud je zapnutá volba **Use rotary brake codes**. Na konci programu otočí osu A zpět na 0. Odmítá naklopení B nebo C, úhel A za uvedeným pojezdem, oblouk, pevný cyklus nebo pohyb dotykové sondy při indexované ose A nebo takový, který osou A otáčí, osu A otáčející se uvnitř operace na stroji, který neuvádí rychlost osy A, a naklopení na stroji bez osy A kolem X. Osa A, která se otáčí uvnitř operace, se zapisuje v režimu `G93` (viz [Plynulé 4osé obrábění](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` a `doosan-dnm.cps` s `machine.rtcp` nastaveným na true aktivují `G43.4` a zapisují úhly (viz [Stroje, kinematika a TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` podporuje indexované obrábění na stroji AC typu stůl-stůl s naměřenými údaji o středech otáčení. Odmítá souběžný pohyb rotačních os. Vzorovou kolébku použijte až po nahrazení jejích vymyšlených rozměrů naměřenými hodnotami.
- Ostatní postprocesory naklopení odmítají.

## DXF v upnutí 3+2

Když druhé upnutí přebírá polotovar z modelu a otočí ho vyrovnáním součásti (například A -90), původní horní plocha polotovaru stojí na boku. `import_dxf` do takového upnutí položí profil do vlastní horní roviny upnutí: výška je nejvyšší Z otočeného polotovaru v souřadném systému upnutí, což je horní strana polotovaru, kterou ukazuje `get_job`. Rovina musí být v souřadném systému upnutí vodorovná, takže otočení je pouze kolem Z. Počátek XY a otočení kolem Z jsou ty, které měl polotovar před vyrovnáním, takže vyrovnání profil neposune. Polotovar z modelu, který je nakloněný bez vyrovnání, jež by naklopení vysvětlovalo, a polotovar bez konečné horní strany jsou odmítnuty a hlášení důvod jmenovitě uvede. `import_svg`, `insert_text` a `insert_outline_text` uvádějí stejný důvod, když polotovar nemá rovnou horní stranu. Polotovar stojící zpříma a každé obyčejné 3osé upnutí si zachovávají své umístění.

## Co se kontroluje

- Kontrola stroje při postprocesingu: naklopení na stroji, který neuvádí žádnou naklápěcí rotační osu, úhel mimo pojezd rotační osy a poloha, kterou jediná rotační osa stroje nemůže dosáhnout, se vždy jmenovitě nahlásí a zablokují postprocesing.
- Korekce frézy v řídicím systému se u nakloněné obrysové operace 2D Contour neuplatní: zvolte **In computer**.
- Stopka nástroje a držák vůči součásti a upínacím přípravkům při nakloněných pohybech.
- Otočení při indexaci: viz [Kontroly](@/guide/multi-axis/checks.md).

![Nebezpečný příklad indexovaného čelního frézování v CamCraft s varováními o zaříznutí nad obdélníkovým obrobkem](../../../images/guide/op-indexed-3plus2.png)

**Nebezpečný příklad. Neprovádějte postprocesing ani neobrábějte.** Snímek obrazovky ukazuje dřívější dráhu pro `Indexed Face1` v `examples/guide-multiaxis.camproj`. Ukazuje **30 varování o zaříznutí**, kde fréza vniká do chráněného dokončeného povrchu, a **1 varování o příliš nízkém prvním přejezdu**. Po výměně nástroje může první přejezd protnout kteroukoli část polotovaru. Na snímku leží nejvyšší roh 11.114 mm od počátku roviny ve směru nakloněné osy nástroje a výška bezpečné vzdálenosti je podél této osy pouze 10 mm.

Uložená operace nyní nastavuje výšku bezpečné vzdálenosti na 34 mm a Top Z na 30 mm, s hloubkou řezu 1.5 mm. Ve výškové referenci operace je nejvyšší roh polotovaru na 31.114 mm. První řez odebere nejvýše 1.114 mm polotovaru a výška bezpečné vzdálenosti je nad tímto rohem. Znovu vygenerovaná dráha má stále **51 varování o zaříznutí** tam, kde kříží chráněný dokončený povrch. Postprocesor projekt odmítá, dokud tato varování trvají.

Pro upnutí určené k obrábění nastavte výšku bezpečné vzdálenosti nad polotovar a všechny upínací přípravky. Zarovnejte nakloněnou rovinu a její počátek se zamýšlenou plochou, potom opravte hloubku řezu a hranici obrábění tak, aby se fréza vyhnula chráněnému hotovému modelu. Znovu vygenerujte dráhu nástroje a před postprocesingem nebo obráběním ověřte, že nejsou žádná varování o zaříznutí ani o kolizi. Program s naklopenou polohou, který simulace polotovaru hlásí jako "not judged" (neposouzeno), bezpečnostní kontrolou neprošel. Viz [Kontroly](@/guide/multi-axis/checks.md).

## Postup: blok obráběný ze tří stran, 3+1

Na stroji se stolem A (například soubor Tormach microARC 4).

1. Upněte blok na rotační osu a umístěte posunutí počátku na její středovou přímku.
2. Op 1: 2D Pocket nebo Face (čelní frézování) nahoře, bez naklopení (A0).
3. Op 2: zkopírujte ji, zaškrtněte **Tilted plane (3+2)**, A = 90, B = 0 a nastavte počátek roviny (Plane origin) do bodu na této ploše.
4. Op 3: totéž s A = -90.
5. Spusťte každou operaci a potom Post.

Na stole s jedinou osou A dosáhne tento ovládací prvek nakloněné roviny úhlů A od -90 do 90 stupňů. Chcete-li se dostat na protilehlou plochu, použijte druhé upnutí s vyrovnáním součásti **Flip over X**. V takto vyrovnaném upnutí používejte rovinné operace bez nakloněné roviny; kombinace vyrovnání upnutí s nakloněnou rovinou se odmítne.

## Postup: šikmý otvor, 3+2

Operace Drill (vrtání) v CamCraft naklopení nepodporuje, takže otvor odchýlený od svislice se obrábí jako kruh: na stroji s naklápěcí hlavou přidejte operaci **Circular** (kruhovou kapsu se zadaným středem a poloměrem), zaškrtněte **Tilted plane (3+2)**, nastavte A a B tak, aby osa nástroje vedla podél otvoru, umístěte počátek roviny (Plane origin) do vstupního bodu otvoru a nastavte hloubku. Vrtací cyklus pod úhlem není implementován.

## Neimplementováno

- Nakloněné vrtací cykly.
- Posouzení nakloněného programu v simulaci polotovaru: program s naklopenou polohou se jmenovitě hlásí jako "not judged" (neposouzeno), místo aby se posuzoval, jako by nástroj stál svisle. Výše uvedené kontroly dosahu a stopky se provádějí dál.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
