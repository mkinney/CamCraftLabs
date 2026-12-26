> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Kosketusjärjestelmän työvaihe: mihin kukin postprosessori tallentaa tuloksen

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Kosketusjärjestelmän työvaihe koskettaa kappaletta kosketusjärjestelmällä ja mittaa sen. **Bore**- ja **Boss**-tilassa se mittaa piirteen keskipisteen X- ja Y-suunnassa sekä myös X- ja Y-halkaisijavirheen: mitattu leveys miinus nimellishalkaisija ohjelman yksikössä (mm tai tuuma). Positiivinen virhe tarkoittaa, että piirre on nimellismittaa suurempi, ja negatiivinen virhe, että se on pienempi.

Ohjelma säilyttää jokaisen arvon ohjauksen parametrissa. Taulukossa nimetään kunkin postprosessorin parametrit. Reiässä tai tapissa keskipisteen poikkeamat ovat kaksi ensimmäistä parametria (X, sitten Y), ja halkaisijavirheet ovat kaksi seuraavaa.

| Postprosessorin ajo | Keskipisteen poikkeama X, Y | Halkaisijavirhe X, Y | Mistä arvot luetaan |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | `DEBUG`-rivi jokaisesta arvosta, ilman pysäytystä |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | `DEBUG`-rivi jokaisesta arvosta, ilman pysäytystä |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Vain mittaus: `#3006`-pysäytys nimeää ne |
| Haas | `#190`, `#191` | `#192`, `#193` | Vain mittaus: `#3006`-pysäytys nimeää ne |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Vain mittaus: `#3006`-pysäytys nimeää ne |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Vain mittaus: `#3006`-pysäytys nimeää ne |
| Mazak | `#190`, `#191` | `#192`, `#193` | Vain mittaus: pysäytyksen kommentti ennen koodia `M00` nimeää ne |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Vain mittaus: `MSG` ennen koodia `M0` nimeää ne |

- Haas-postprosessorissa ensimmäinen parametri on postprosessorin asetus `probeResultVar` (190, kun sitä ei ole asetettu). Halkaisijavirheet tulevat poikkeamien jälkeen: kun `probeResultVar` on 500, ne ovat `#502` ja `#503`. Arvo, joka joutuisi yleisten muuttujien (`#100`-`#199`, `#500`-`#999`) ulkopuolelle tai laukaisumuuttujaan, hylätään, kun ajat postprosessorin.
- Fanuc-tyyliset ohjaukset (Fanuc, Haas, Doosan DNM, Mach4, Mazak) ja Siemens 840D näyttävät viestin vain pysäytyksen yhteydessä. Kun työvaihe asettaa nollapisteen siirron, ohjelma ei pysähdy arvoja varten: lue parametrit ohjauksen muuttujasivulta.
- Halkaisijavirhe ainoastaan raportoidaan. Sille ei tehdä toleranssitarkistusta, eikä se muuta nollapisteen siirtoa tai työkalukorjausta.
- Uralla tai suorakulmiolla, joka mitataan vain yhdellä akselilla, on yksi poikkeama ja yksi halkaisijavirhe: Y-suuntaisella uralla ne ovat `#190` ja `#191`.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
