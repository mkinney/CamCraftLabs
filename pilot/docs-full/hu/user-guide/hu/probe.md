> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Tapintó művelet: hol tárolják az egyes posztprocesszorok az eredményt

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A tapintó művelet egy mérőtapintóval megérinti az alkatrészt, és megméri azt. **Bore** és **Boss** módban megméri az elem középpontját X és Y irányban, valamint az X és Y átmérőhibát is: a mért szélesség mínusz a névleges átmérő, a program mértékegységében (mm vagy inch). A pozitív hiba azt jelenti, hogy az elem a névlegesnél nagyobb, a negatív hiba azt, hogy kisebb.

A program minden értéket a vezérlő egy-egy paraméterében tárol. A táblázat posztprocesszoronként megnevezi a paramétereket. Furatnál vagy csapnál a középeltérések az első két paraméter (X, majd Y), az átmérőhibák pedig a következő kettő.

| Poszt | Középeltérés X, Y | Átmérőhiba X, Y | Hol olvashatók le az értékek |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Minden értékhez egy `DEBUG` sor, megállás nélkül |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Minden értékhez egy `DEBUG` sor, megállás nélkül |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Ha a művelet csak mér: a `#3006` megállás nevezi meg őket |
| Haas | `#190`, `#191` | `#192`, `#193` | Ha a művelet csak mér: a `#3006` megállás nevezi meg őket |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Ha a művelet csak mér: a `#3006` megállás nevezi meg őket |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Ha a művelet csak mér: a `#3006` megállás nevezi meg őket |
| Mazak | `#190`, `#191` | `#192`, `#193` | Ha a művelet csak mér: az `M00` előtti, a megálláshoz tartozó megjegyzés nevezi meg őket |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Ha a művelet csak mér: az `M0` előtti `MSG` nevezi meg őket |

- A Haas posztprocesszornál az első paraméter a `probeResultVar` posztprocesszor-beállítás (ha nincs megadva, akkor 190). Az átmérőhibák az eltérések után következnek: ha `probeResultVar` értéke 500, akkor ezek `#502` és `#503`. Ha egy érték a közös változók (`#100`-`#199`, `#500`-`#999`) tartományán kívülre vagy egy tapintási (trip) változóra kerülne, a posztoláskor elutasításra kerül.
- A Fanuc-stílusú vezérlők (Fanuc, Haas, Doosan DNM, Mach4, Mazak) és a Siemens 840D csak megállással együtt jelenítenek meg üzenetet. Ha a művelet nullponteltolást állít be, a program nem áll meg az értékek miatt: olvassa ki a paramétereket a vezérlő változóoldalán.
- Az átmérőhibát a program csak kijelzi. Nincs hozzá tűrésvizsgálat, és nem módosít sem nullponteltolást, sem szerszámeltolást.
- A csak egy tengelyen mért horonynak vagy téglalapnak egy eltérése és egy átmérőhibája van: Y irányú horony esetén ezek `#190` és `#191`.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
