> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Hol van a munkadarab origója, és hogyan módosítható

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Minden felfogásnak egy munkadarab-origója (MKR) van. Ez az a pont, amelyet a program X0 Y0 Z0-nak nevez, és az a pont, amelyet a gépen betapint. Ha a gép nullapontja és a CamCraft origója nem ugyanaz a pont, a program rossz helyen forgácsol, például az alkatrész fölött, a levegőben. Ellenőrizze az első fogás előtt.

## Hol jelzi a CamCraft az origó helyét

- **Az MKR oldal** (kattintson a böngészőben a felfogás **WCS** sorára). A címsor alatti sor szavakkal megadja, hol van az origó, például: `G54 origin: top of stock, front-left corner - the program's zero point`.
- **A beállítólap** ugyanezt a szöveget tartalmazza a `origin:` sorában, az MKR számértékei alatt.
- **A nézetablak** az origót az MKR tengelyhármasaként rajzolja ki.

A szöveg az origó helyét az előgyártmány befoglaló hasábjához viszonyítva adja meg, vagy ha nincs előgyártmány, a modell határaihoz viszonyítva. A bal és a jobb az X mentén, az eleje és a hátulja az Y mentén (Ön elöl áll, a -Y oldalon), az alja és a teteje pedig a Z mentén értendő. Ha az origó nem a hasáb sarkán, élfelező pontján vagy középpontjában van, a szöveg ehelyett a hasáb bal oldalától, elejétől és tetejétől mért távolságokkal adja meg.

A szöveg mindig úgy nevezi meg az előgyártmány helyeit, ahogyan az a gépasztalon fekszik, a gép eleje felől nézve. Ez érvényes az olyan felfogásnál is, amelyben az alkatrész be van igazítva vagy át van fogva (átfordítva vagy elforgatva), valamint elforgatott munkadarab-origó esetén is: az előgyártmány befoglaló hasábja a gépasztalra kerül, és az origó elforgatása a program tengelyeit változtatja meg, nem pedig azt a sarkot, amelyen a nullapont van.

Egy új felfogás origója a világ-koordinátarendszer origójában van, amíg Ön el nem helyezi.

## Hogyan módosítható

Az MKR oldalon vagy:

- kattintson a kilenc **Anchor on** pont egyikére (miután kiválasztotta a Z-szintjét), ami azonnal elhelyezi az origót; vagy
- írja be az **X / Y / Z origin** értékeit és a szögeket, majd kattintson az oldal alján, a **Close** mellett található **Set origin** gombra. A gomb szürke, amíg nincs olyan beírt érték, amely alkalmazásra vár.

Amíg a beírt értékek nincsenek alkalmazva, a láblécben ez látható: **Origin not applied**. Az oldal bezárása nem alkalmazza őket. A negyedfordulatok és a **Level** azonnal érvénybe lépnek.

Az oldal alatti nullponteltolás-legördülő lista (G54-G59) csak azt a szót választja ki, amelyet a posztprocesszor kiír. Az origót nem mozgatja el.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
