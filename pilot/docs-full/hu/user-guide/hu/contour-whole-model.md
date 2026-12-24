> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour kontúrművelet a teljes modellen

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Az a **2D Contour**, amelyhez nincsenek lapok vagy élek kijelölve, az egész alkatrészt körbemarja. Ha az alkatrész a Top Z alatt kifelé szélesedik (váll, lépcső, letörés), a kontúr minden alacsonyabban lévő, szélesebb körvonalat követ a Bottom Z-ig.

## Az új körvonal a Top Z-től lefelé, lépésenként készül

A kontúr nem ismeri az előgyártmány körvonalát. Úgy veszi, hogy az alkatrészen kívüli anyag a Top Z-ig ér, illetve az előgyártmány tetejéig, ha az előgyártmány a Top Z fölé nyúlik. Azt a körvonalat, amely az előtte lemart minden fogáson kívülre nyúlik, a Top Z-től lefelé marja, egyszerre egy fogásmélységgel. Az új körvonal első fogása soha nem kerül mélyen az anyagba azon a szinten, ahol az a körvonal megjelenik.

## A lassan szélesedő letörés vékony csíkja

Azt a körvonalat, amely 0.05 mm-nél kevesebbel nyúlik az előtte lemart fogásokon kívülre, nem a Top Z-től lefelé lépésenként marja. Csak a saját szintjén marja. Ez a fogás a korábbi fogásokon kívüli vékony csíkot is lemarja a Top Z-től a fogásig terjedő teljes magasságban, egyetlen fogásban.

Ez lassan szélesedő letörésnél vagy enyhe oldaldőlésnél fordul elő: ilyenkor minden mélységsáv 0.05 mm-nél kevesebbel szélesedik. Egy mért eset: egy kör alakú letörés, amely a mélység minden mm-ére 0.02 mm-t szélesedik, 2 mm-es fogásmélység mellett 0.04 mm széles csíkokat hagy. Az utolsó sáv a saját csíkját 20 mm magasságban marja le, a Top Z-től a Bottom Z-ig.

Az ilyen fogás radiális szerszámkapcsolódása 0.05 mm alatt van, mint egy könnyű simító fogásnál, de a fogásban lévő teljes élhosszon. Ha a szerszáma vagy az anyag ezt nem bírja, használjon kisebb fogásmélységet, vagy marja a letörést külön művelettel.

## A kontúr megjegyzései

- "the outline changes between Z a and Z b but has no floor level there" (a körvonal Z a és Z b között változik, de ott nincs fenékszint): két mélységsáv közötti falnak nincs olyan szintje, ahol a szerszám az alkatrésztől szabadon állhatna. Ezt a falat nem marja meg. Használjon kisebb fogásmélységet.
- "the ring at (x, y) has no floor level between Z a and Z b" (az (x, y) helyen lévő gyűrűnek nincs fenékszintje Z a és Z b között): ugyanez, egy olyan sáv egyik körvonalára, amely más körvonalakat megmar.
- "stock stays near (x, y) between the sweeps of two outlines" (az (x, y) közelében anyag marad két körvonal bejárása között): a kontúr nem távolítja el az előgyártmánynak a két körvonal körüli fogások között maradó részét.
- "levels below skipped" (az alsó szintek kimaradtak): egy körvonal az alkatrész tömör anyagán ér véget, és egyetlen későbbi sáv sem marja az alatta lévő szinteket. Ahol viszont az alkatrészről nem készíthető metszet, ott a kontúr inkább leáll, és az üzenet ezt megnevezi. A lefelé szűkülő furat nem ad ilyen megjegyzést: a szűkebb furatot a következő sávban marja ki.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
