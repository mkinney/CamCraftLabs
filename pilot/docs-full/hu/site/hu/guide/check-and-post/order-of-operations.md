+++
title = "A műveletek sorrendje"
description = "Hogyan állítsa sorrendbe egy munka műveleteit, és hogyan segít a CamCraft a sorrend ellenőrzésében."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A program sorrendje megmunkálási döntés, és a CAM egyik fő szakmai készsége. Ugyanazok a műveletek más sorrendben gyorsabb fogást vagy stabilabb befogást adhatnak, szebb felületet hagyhatnak, vagy szerszámtörést okozhatnak. A CamCraft abban a sorrendben posztolja a műveleteket, ahogyan a böngésző mutatja őket, tehát az Ön által választott sorrendben fut a gép.

## Alapelvek és indoklásuk

- **Először síkmarás.** A síkmarás egy sík bázist és egy ismert Z-t hoz létre. Minden ezután következő mélységet az Ön által vett fogással kialakított felülettől mér, nem egy durva fűrészvágástól.
- **Nagyolás a simítás előtt.** A nagyolás eltávolítja az anyag nagy részét, és egyenletes ráhagyást hagy. A simító fogás ezután kis, állandó terheléssel forgácsol, ami egyenletesen tartja a kihajlást és a szerszám kopását, a felületet pedig egyöntetűvé teszi.
- **Nagy fogások, amíg az alkatrész merev.** A nagy anyagmennyiséget addig távolítsa el, amíg az előgyártmány még tömör tömb. A vékony falak, a magas bordák és a kis dudorok maradjanak a végére, mert ha már szabadon állnak, kihajlanak, berezegnek, és a fogás alatt el is mozdulhatnak.
- **Először a nagy szerszámok, majd a kisebbek arra, amit azok meghagytak.** A nagy maró gyorsan kitakarít, de a szűk sarkokba nem fér be. Egy kisebb ezután csak a maradékot munkálja le, így keveset forgácsol, és kisebb a kopása.
- **Furatok több lépésben.** Először pontfúrás vagy központfúrás, hogy a fúró pontosan induljon, majd fúrás, ezután dörzsárazás, furatkiesztergálás, menetfúrás vagy menetmarás. Az, hogy egy ugyanazon a helyen lévő zseb előtt vagy után fúrjon, a forgácseltávolítástól és az áttöréstől függ: ha előbb fúr, a zsebmaró kap egy kezdőfuratot; ha utána fúr, a fúró sík fenékkel találkozik, nem pedig megszakítottal.
- **Letörések és sorjázás a végén.** Egy élt csak azután törjön le, hogy az azt alkotó lapok elkészültek, különben a következő fogás új sorját hagy, vagy eltávolítja a letörést.
- **Szerszámcserék kontra elemek szerinti csoportosítás.** Ha egy szerszám minden műveletét egyben végzi el, szerszámcseréket takarít meg. Ha egy elem minden műveletét egyben végzi el, megtakaríthatja az újrapozicionálást, és az elem nagyolása és simítása időben közel marad egymáshoz. Egyik sem mindig jobb: a kevesebb cserét részesítse előnyben, hacsak az alkatrész el nem mozdul vagy le nem hűl azok között a fogások között, amelyeknek egyezniük kell.
- **Csoportosítás felfogás szerint.** Az első felfogásban végezzen el mindent, amire a másodiknak az alkatrész befogásához és helyzetmeghatározásához szüksége van: tiszta bázisfelület, derékszögbe munkált él, tájoló furat. Lásd: [Felfogások](@/guide/set-up/setups.md).
- **Esztergálás.** Oldalazza a homlokfelületet, nagyolja a külsőt, simítsa a külsőt, készítse el a hornyot, vágja a menetet, majd szúrja le a darabot. A belső megmunkálást (fúrás és furatkiesztergálás) még azelőtt végezze el, hogy mély hornyok vagy nagy kinyúlás meggyengítené az alkatrészt.
- **Többtengelyes megmunkálás.** Csoportosítsa az azonos billentési vagy osztási szöget használó fogásokat, és úgy rendezze sorba az osztásokat, hogy a forgótengely a lehető legkevesebbet mozogjon.

Ezek szokások, nem törvények. Egy vékony, hosszú alkatrészt jobb lehet a program közepén simítani, hogy merev maradjon, egy lágy anyagnál pedig talán egyáltalán nincs szükség külön simításra. Az éppen Ön előtt lévő alkatrészhez válasszon.

## Hogyan támogatja a CamCraft a sorrendet

### Átrendezés

Húzza a műveletet a böngészőben az áthelyezéséhez, vagy hívja meg a `reorder_operation` MCP-eszközt, hogy egy műveletet ugyanazon felfogás egy másik művelete elé vagy mögé helyezzen. Mindkettő ugyanazt a visszavonható parancsot futtatja, így egyetlen visszavonás érvényteleníti az áthelyezést. Egy művelet másik felfogásba helyezését a program elutasítja: a művelet egyetlen felfogáshoz tartozik, ezért áthelyezés helyett hozza létre a műveletet a másik felfogásban.

A sorrend a projekttel együtt mentődik, és ez az egyetlen programsorrend. A posztolás ezt olvassa, ahogyan a szimuláció és a maradékanyag-számítás is, tehát amit a böngészőben lát, azt posztolja és szimulálja a program. Lásd: [Posztolás](@/guide/check-and-post/posting.md).

### A későbbi műveletek látják a korábbiakat

Magukról a művelettípusokról lásd: [Műveletek](@/guide/operations/_index.md).

A CamCraft program szerinti sorrendben, előrehaladva veszi a fogásokat az előgyártmányból, így egy művelet azt az anyagot látja, amelyet a korábbiak meghagytak:

- A **3D Pocket** rendelkezik egy **Rest roughing** opcióval: ez egy záró lépcsősor, amely feleakkora lépéssel vesz fogást abból, amit a szintenkénti fogások meghagytak.
- A **Drill** elérés- és szerszámtartó-ellenőrzései azt a felületet olvassák, amelyet a felfogás korábbi műveletei hagynak. A zseb utáni fúrást a zseb fenekéhez képest ítéli meg a program, nem az előgyártmány eredeti tetejéhez képest.
- Egy új felfogás az előgyártmányát abból veheti, amit az előtte lévő felfogás hagy maga után, így annak a felfogásnak az ellenőrzése, maradékanyag-megmunkálása és befogókészülék-vizsgálatai a megmunkált alkatrészt látják. Lásd: [Az előgyártmány átvitele a következő felfogásba](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Emiatt egy művelet áthelyezése megváltoztathatja, hogy egy másik mit csinál. Átrendezés után generálja újra az utána következő műveleteket, és ellenőrizze az eredményt.

### A sorrendtől függő elutasítások

A CamCraft inkább elutasít, mintsem hogy rossz programmal vegyen fogást (lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md)). Egyes elutasítások a sorrendből következnek, mert a szerszámot az adott ponton még álló anyaghoz képest ítélik meg:

- Azt a fúrót, amelynek horonyhossza nem ér le a furat aljáig, a program például a következő üzenettel utasítja el: "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (a szerszám hornya ... mm-ig ér, ezen túl a szár előtolással a meg nem munkált előgyártmányba hatol, ami ütközés). Mivel az ellenőrzés a korábbi műveletek utáni előgyártmányt olvassa, ha a fúrót egy olyan zseb utánra helyezi, amely lejjebb vitte a felületet, az elutasítás megszűnhet, ha pedig a zseb elé helyezi, visszatérhet.
- Azt a szárat vagy szerszámtartót, amely szabad térben van, mert a felfogás egy korábbi művelete ott eltávolította az anyagot, a program nem marasztalja el. A CamCraft minden szárra vagy szerszámtartóra vonatkozó kifogást újra megvizsgál aszerint, hogy mit hagytak állva a korábbi műveletek, ugyanúgy, ahogyan a gyorsmeneteknél és a bemerüléseknél. A kifogás érvényben marad gyorsmenetnél, döntött helyzetű mozgásnál és egy ciklus első mozgásánál, valamint mindenhol, ahol a korábbi anyag nem olvasható ki. A még álló anyag fölött lévő szerszámtartót továbbra is elutasítja.
- A menetfúrót a menet magjánál ítéli meg a program. Azt a menetfúrót, amelynek menetemelkedése túl nagy ahhoz, hogy magot hagyjon, olyan üzenettel utasítja el, amely megnevezi azt ("tap leaves no thread core").

A sorrendet is megítéli a program. A menetfúrót vagy a menetmarót ahhoz az előgyártmányhoz képest vizsgálja, amelyet a program előtte lévő része hagy: az olyan furatot, amelyet a felfogás egyetlen korábbi művelete sem nyitott meg elég mélyen, olyan üzenettel utasítja el, amely megnevezi azt ("the hole at (x, y) is not drilled yet"). A sorrend legyen: pontfúró, fúró, majd menetmaró vagy menetfúró, és a szimulációval ellenőrizze.

Egy átmenő furat az alkatrész alatt a szabad térbe futhat ki. Ha a fúró egy fülön át egy résbe jutott, például egy villa két füle közötti résbe vagy egy túlnyúlás alatti szabad térbe, a menetfúró vagy a menetmaró lefuthat ebbe a résbe. Az ellenőrzés nemcsak a felső felületet olvassa, hanem azt az anyagot, amelyet a korábbi műveletek ténylegesen a furat fölött hagytak. Azt az előgyártmányt, amelyet egyetlen fúró sem nyitott meg, továbbra is elutasítja.

### A szimuláció mint ellenőrzés

Posztolás előtt léptesse végig a **Simulate** funkciót program szerinti sorrendben, és a **Deviate** segítségével nézze meg, hol maradt anyag, vagy hol vett fogást a program az alkatrészbe. A rossz sorrend gyakran itt mutatkozik meg először: üresjáratban forgácsoló szerszám, vastag vállal találkozó simító fogás, meg nem munkált előgyártmányba hatoló fúró.

## Kidolgozott példa

Egy kis lemez, 80 x 50 x 20 mm, egy zsebbel, négy átmenő furattal és letört külső éllel. Első változat, a műveletek elkészítésének sorrendjében:

| # | Művelet | Eszköz |
|---|---|---|
| 1 | Külső él letörése | 90 fokos élletörő maró |
| 2 | Zseb (simítás, teljes mélység) | 6 mm szármaró |
| 3 | Négy furat fúróval | 8 mm fúró |
| 4 | Felső lap síkmarása | 50 mm-es marófej síkmaráshoz |
| 5 | Zseb (nagyolás) | 12 mm-es szármaró |

Átrendezés után a böngészővel (vagy a következővel: `reorder_operation`):

| # | Művelet | Eszköz |
|---|---|---|
| 1 | Felső lap síkmarása | 50 mm-es marófej síkmaráshoz |
| 2 | Zseb (nagyolás) | 12 mm-es szármaró |
| 3 | Zseb (simítás) | 6 mm szármaró |
| 4 | Négy furat fúróval | 8 mm fúró |
| 5 | Külső él letörése | 90 fokos élletörő maró |

Miért jobb a második sorrend:

- A síkmarás a sor elejére kerül, így minden későbbi mélység a már megmunkált felső laptól mérődik.
- A zseb megmunkálása nagyolásra, majd simításra oszlik. A nagy maró végzi az anyagleválasztás zömét, a kicsi pedig csak kitakarít és simít, ahelyett hogy a kis maró végezne el mindent.
- A furatok a zseb után következnek, így a fúrót nem akadályozza egy nagyolt zsebfal, és az elérése az ekkor meglévő felülethez képest kerül ellenőrzésre.
- A letörés kerül utoljára, miután elkészült a felső lap és a zseb azon éleinek simítása, amelyeket letör, így egyetlen későbbi fogás sem hagy rajta sorját.
- A nagy szerszámok futnak elsőként, a kényes simítás pedig utoljára.

Az első listából úgy kapja meg a másodikat, hogy a "Face top" (felső lap síkmarása) műveletet és a nagyoló zsebet a lista elejére helyezi, utánuk a simító zsebet és a fúrót, a "Chamfer outer edge" (külső él letörése) műveletet pedig a végére. Ezután a posztolás előtt szimulálja és ellenőrizze az eredményt.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
