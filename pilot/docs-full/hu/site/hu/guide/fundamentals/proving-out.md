+++
title = "A program bejáratása"
description = "Szimuláció, az ellenőrzés és elutasításainak jelentése, próbafutás, mondatonkénti üzem és az első darab ellenőrzése."
weight = 7
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Az elvek

A program azt állítja, hogy egy pálya biztonságos, és a megfelelő anyagot távolítja el. Bizonyítsa ezt szakaszokban, amelyek mindegyike olcsóbb, mint egy ütközés:

1. **Simulate**: szimulálja az előgyártmány forgácsolását, és hasonlítsa össze az eredményt a modellel.
2. **Próbafutás** a gépen, álló orsóval és jóval az alkatrész fölött lévő szerszámmal (például megemelt Z eltolással), miközben a teljes pályát figyeli, hogy nincs-e benne valami váratlan.
3. **Mondatonkénti üzem** az első fogásoknál: egyszerre egy sor, visszavett előtolás- és gyorsmenet-override, kéz a stopgombon, a hátralévő út figyelése.
4. **Első darab.** Gyártson le egy alkatrészt, mérje meg, és csak ezután futtassa a sorozatot.

A szoftver a modellre, az előgyártmányra, a szerszámra és a gépre vonatkozó, neki megadott adatokat ellenőrzi. Nem látja azt a leszorítót, amelyet elfelejtett bevinni, sem a hibás szerszámhosszt.

## Mit tesz a CamCraft

- A **Simulate** lejátssza a programot az előgyártmányon. A **Deviate** kiszínezi, hol maradt anyag, illetve hol hatolt a program fogása az alkatrészbe, a **Frame rest** és a **Frame gouge** pedig a kettő közül a megfelelőnek a legrosszabb helyére ugrik. A **Paths** együtt jeleníti meg a gyorsítótárazott szerszámpályákat.
- A **Verify** a **Post** során fut le. Csak akkor írja ki a programot, ha minden művelet le van generálva és naprakész, egyiken sincs blokkoló figyelmeztetés, és a teljes program megfelel: nincs belemarás az alkatrészbe, egyetlen mozgás sem ütközik befogókészülékbe, egyetlen gyorsmenet sem halad át az előgyártmányon, és egyetlen mozgás sem lép túl a csatolt gép által megadott határon. Lásd: [Posztprocesszálás](@/guide/check-and-post/posting.md).
- **Mit jelent az elutasítás.** Az üzenet megnevezi a műveletet és a problémát. A belemarás miatti elutasítás azt jelenti, hogy a szimulált maró a modell anyagából távolított el; a figyelmeztetés miatti elutasítás megnevezi a megjelölt mozgásokat, amelyek a nézetablakban is ki vannak jelölve. A gyakori üzenetek táblázata itt található: [Az elutasítás értelmezése](@/guide/reference/refusals.md) és [Hibaelhárítás](@/guide/reference/troubleshooting.md).
- **Miért utasít el a figyelmeztetés helyett.** A párbeszédablak figyelmeztetését átkattintják, és a programot mégis posztolják. Ahol a kimenet a szerszámot az alkatrészbe vagy egy befogókészülékbe vezethetné, a CamCraft semmit sem ír ki, és a meglévő fájlt érintetlenül hagyja. A tájékoztató megjegyzések a műveletnél jelennek meg, és nem tartják vissza a posztolást. Ilyen például a barázdacsúcs minősége, a tapintó keresési távolsága, a forgácshornyok elérése, a belépés módjának megválasztása és a szerszámkapcsolódás. Forgácsolás előtt olvassa el ezeket a megjegyzéseket; a megjegyzés nem helyettesíti az ütközésellenőrzéseket.
- **A "Not judged" (nincs elbírálva) nem azt jelenti, hogy "fine" (rendben).** Ha a rejtett anyag keresése eléri a számítási keretét, az eredmény „nincs elbírálva”, és ez visszatartja a posztolást. Ez soha nem számít nulla maradék anyagnak. Ha a program előgyártmány-szimulációja nem tud befejeződni, a szimuláció közli az okot. A posztolás csak akkor folytatódhat, ha az aktuális műveletellenőrzések lefedik a programot, és a többi kötelező ellenőrzés is sikeres; ellenkező esetben a program elutasításra kerül. Envelope módban az egyenes, függőleges tengelyű lapos végű szármaróval vagy tóruszmaróval végzett fogást a rendszer a modell szilárd testéhez képest ellenőrzi belemarásra; ezekkel a szerszámokkal minden íves vagy döntött fogás biztonsági okból belemarásként bukik el. Az ezekkel a marókkal végzett 3D Finish Waterline esetén az Envelope ezután a maradék előgyártmány-anyagot is méri: a szintek közötti lépcsőnyomok barázdacsúcs-megjegyzésként jelennek meg, a szerszámnál szűkebb sarokban maradt anyagot pedig a rendszer megnevezi (MCP-típus: `rest_unformed`), és ez visszatartja a posztolást. Minden más lapos végű vagy tóruszmarós fogásnál az Envelope nem méri a maradék előgyártmány-anyagot. A függőleges tengelyű fogás geometriai ellenőrzésének befejezése után a következőt jelenti: `flat or bull-nose rest unmeasured from move <n>` (MCP-típus: `rest_unjudged`), és visszatartja a posztolást, ahelyett hogy a maradék anyagot nullának tekintené. Az az íves vagy döntött fogás, amelyet nem lehet elbírálni, ehelyett belemarást jelent, e maradékanyag-figyelmeztetés nélkül. (A 3D Finish lapos végű szármarót vagy tóruszmarót csak a Waterline mintájában fogad el; a többi Envelope marási művelethez továbbra is gömbvégű maró szükséges.)
- **Gömbvégű szerszámmal el nem érhető anyag.** Függőleges tengelyű gömbmarós fogásnál az alkatrész saját anyaga alatt rejtett előgyártmány-anyagot – például zárt keresztfuratot vagy alászúrást –, amelyet a gömb egyetlen felülről lefelé irányuló helyzetben sem érhet el a fölötte lévő alkatrész megvágása nélkül, a rendszer a mélységével és helyével együtt megnevezi (MCP-típus: `beyond_reach`), és ez nem tartja vissza a posztolást: ezt egy másik felfogásban vagy alászúráshoz való maróval kell leforgácsolni. Döntött fogásnál ez az anyag a fogás maradék anyaga marad, és visszatartja a posztolást; nyakazott gömbmarónál az elérés a nyaknál ér véget, ezért az olyan tető alatti anyag, amely alá a nyak beférne, szintén visszatartja a posztolást.
- A **felfogási lapok** a kezelő számára felsorolják az egyes felfogások szerszámait a cserék sorrendjében, a becsült idővel együtt.

A sikeres ellenőrzés nem garancia. Minden új programnál hajtsa végre a fenti üresjárati, mondatonkénti és első darabos lépéseket.

## Előgyártmány-szimuláció a CamCraftban

Az alábbi pontok leírják, mit csinál az előgyártmány-szimuláció ebben a kiadásban:

- Ha az aktív felfogás Stock (előgyártmány) sora el van rejtve a Browser panelen, a szimuláció lejátszósávja alatti sor a következőt írja ki: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Az előgyártmány rejtve van, ezért az anyagleválasztás nem látható. A megtekintéséhez jelenítse meg a Stock sort a Browser panelen.)
- Ha a programban egynél több felfogás van, a szimuláció a megmunkálatlan előgyártmányt mutatja. Ez csak a megjelenítést szolgálja. A lejátszási kártyán ez olvasható: "Uncut stock shown (display only)" (megmunkálatlan előgyártmány látható, csak megjelenítés), a nézet fölötti sor pedig megnevezi a műveletek által használt előgyártmányt, például: "the operations of Setup2 use what Setup1 leaves behind" (az egyik felfogás műveletei azt használják, amit a másik hátrahagy). Az ilyen felfogás beállítási oldala is kiírja ezt.
- A mezőalapú motor a széles szerszám hosszú fogásait és mély bemerüléseit darabokban forgácsolja le. A széles szerszám rövid mozgása is forgácsol. Korábban a mezőalapú motor elutasított olyan mozgásokat, amelyeket az oszlopalapú motor leforgácsolt.
- Az előgyártmánynak az egész számú cellánál néhány lebegőpontos lépéssel hosszabb oldala nem kap külön oszlopot, réteget vagy kiértékelő cellát.
- A mintavételi rácsra eső megmunkált fenékből a marching tetrahedra (menetelő tetraéderek) eljárás érvényes, zárt szilárd testet alkotó rácshálót hoz létre akkor is, ha a mintái mindkét előjelű, apró értékeket adnak.
- A zárt rácsháló ellenőrzése elutasítja a négy vagy több háromszöglaphoz tartozó élt, nem csak a páratlan darabszámot. Az ilyen rácsháló esetén a rendszer a marching tetrahedra eljárásra tér vissza.
- Az előgyártmány exportálása a megmunkált előgyártmány rácshálóját zárt szilárd testként írja ki, akkor is, ha a sarokpontjai közelebb vannak egymáshoz, mint az STL-fájl lebegőpontos pontossága. A fájlban egybeeső sarokpontokat kiírás előtt összevonja és ellenőrzi.
- A kész alkatrészen áthaladó függőleges marási gyorsmenet tiltott. A régebbi simítási gyorsítótárakat újra kell generálni.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
