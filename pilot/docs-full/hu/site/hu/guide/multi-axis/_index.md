+++
title = "Többtengelyes"
description = "Indexelt és szimultán többtengelyes megmunkálás: mit tesz a CamCraft az egyes fajtáknál, hogyan kell beállítani, és mit ellenőriz."
sort_by = "weight"
weight = 5
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A többtengelyes megmunkálás a három lineáris tengelyhez forgótengelyeket ad. Ez a fejezet a többtengelyes megmunkálás négy fajtáját tárgyalja: mit tesz a CamCraft mindegyiknél, mit kell Önnek beállítania, és mit ellenőriz a CamCraft, mielőtt egy programot posztolna. A `main` ágon lévő programot írja le, és egyértelműen megmondja, ha egy funkció még nem létezik.

| Típus | A forgótengelyek | Hogyan nevezi a CamCraft | Oldal |
|---|---|---|---|
| 4 tengelyes indexelt (3+1) | Egy forgótengely rögzített szögbe fordul, majd 3 tengelyes forgácsolás következik | Billentett sík (3+2), csak az A szöggel | [Indexelt megmunkálás](@/guide/multi-axis/indexed.md) |
| 5 tengelyes indexelt (3+2) | Két forgótengely rögzített helyzetet tart, majd 3 tengelyes forgácsolás következik | Billentett sík (3+2) A-val és B-vel | [Indexelt megmunkálás](@/guide/multi-axis/indexed.md) |
| 4 tengelyes folyamatos | Egy forgótengely forgácsolás közben forog | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Folyamatos 4 tengelyes](@/guide/multi-axis/continuous-4-axis.md) |
| 5 tengelyes szimultán | Minden tengely együtt mozog | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Szimultán 5 tengelyes](@/guide/multi-axis/simultaneous-5-axis.md) |

Először ezt olvassa el: [Gépek, kinematika és TCP](@/guide/multi-axis/machines-and-tcp.md). A felcsatolt gépfájl dönti el, mi engedélyezett, a kiválasztott poszt pedig azt, hogy a billentett mozgások egyáltalán posztolhatók-e. Az [ellenőrzések](@/guide/multi-axis/checks.md) listája megmondja, mi kerül elutasításra, és mi vált ki csak figyelmeztetést.

## Forgótengellyel mellékelt gépek

Az `assets/machines/` mappa gépfájljai közül hat ad meg forgótengelyt. Az összes többi mellékelt gép 3 tengelyes (vagy eszterga).

| Gépfájl | Forgótengelyek | Megjegyzések |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + forgótengelyes asztal) | A tengely az X körül, mozgástartomány -360000 és 360000 fok között, nincs `nose_to_axis` | A-tengelyes asztal. Párja a `doosan-dnm.cps`. A katalógus nem ad meg orr–tengely távolságot, ezért minden művelet elutasításra kerül, amíg a felfogás meg nem adja a saját értékét (`SetSetupNoseToAxis`). A sima 3 tengelyes gép a `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A tengely az X körül, nincs megadott A mozgástartomány-határ, `nose_to_axis` 10.6 hüvelyk | A-tengelyes asztal. Párja a `tormach.cps`, amely az A tengelyt indexeli, és a művelet közben forgó A tengelyt is posztolja (`G93`). A fájl 360 fok/perc A sebességet ad meg. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A tengely az X körül (`table_rh`), nincs megadott A mozgástartomány-határ, `nose_to_axis` 457.6 mm | A-tengelyes asztal. Párja a `haas.cps`, amely az A tengelyt indexeli, és a művelet közben forgó A tengelyt is posztolja (`G93`). A fájl 4500 fok/perc A sebességet ad meg. A sima 3 tengelyes gép a `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (billenőfejes 5 tengelyes) | A tengely az X körül és B tengely az Y körül, mindkettő -120 és 120 fok között; ezek hordozzák a fejet | Fej–fej billentés. A készlet 5 tengelyes gépe. |
| `ac-trunnion-mach4.mch` (AC bölcsős 5 tengelyes (Mach4, példa)) | A tengely az X körül, -120 és 30 fok között, amely a Z körüli C tengelyt hordozza, -720 és 720 fok között | Asztal–asztal elrendezésű bölcső a `mach4.cps` posztprocesszorhoz, szerszámcsúcs-vezérlő funkció nélkül. Ez egy példa: minden szám kitalált, ezért a mozgástartományokat, az A forgáspontot és a C-eltolást cserélje ki a saját gépén mért értékekre. |
| `millturn.mch` (többfunkciós 5 tengelyes) | C tengely a Z körül, -360 és 360 fok között | Maró-esztergaközpont (hajtott szerszámok); a C tengely semmit sem billent. |

Ha forgótengelyt szeretne hozzáadni a saját gépfájljához, kövesse a [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) leírást: adja meg a forgótengely-elemet az `axis` irányával, a `travel` értékét fokban, valamint (a munkadarabot forgató asztalnál) a `nose_to_axis` értékét.

## Kapcsolódó oldalak

- Egy teljes indexelt munka a Tormach 770MX gépen és a microARC 4 egységen, a modelltől a posztolt programig, itt található: [Az első 4 tengelyes alkatrésze](@/guide/getting-started/first-4axis-part.md).
- Egy folyamatos munka ugyanezen a gépen, a modelltől a posztolt programig és egy üresjárati fogásig, itt található: [Az első folyamatos 4 tengelyes programja](@/guide/getting-started/first-continuous-4axis-part.md).
- A többtengelyes műveletek műveletenkénti referenciája itt található: [Többtengelyes műveletek](@/guide/multi-axis/operations-multiaxis.md).
- Hogy az egyes géptípusok mit jelentenek a felfogások és a műveletek szempontjából, az itt olvasható: [Géptípusok](@/guide/check-and-post/machines.md).
- Ha egy posztolás elutasításra kerül, lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
