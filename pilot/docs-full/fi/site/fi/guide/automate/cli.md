+++
title = "Komentorivi"
description = "Käsittele projekteja ja komentosarjoja ilman ikkunaa tai lähetä MCP-kutsuja käynnissä olevaan ikkunaan."
weight = 1
aliases = ["guide/cli/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

`camcraft-cli` toimii tavallisesti ikkunattomana: samat komennot ja sama postprosessorin portti kuin ikkunassa, mutta ilman käyttöliittymää. Valitsimella `--ui` se ohjaa sen sijaan olemassa olevaa ikkunaa. Käännä se kohdan [Asennus](@/guide/getting-started/install.md) ohjeiden mukaan (debug-käännös on `target/debug/camcraft-cli`; release-käännös on `target/release/camcraft-cli`). Alla olevat ikkunattoman tilan tulostusesimerkit ajettiin tämän tietovaraston 0.18.0-käännöksellä tietovaraston juurihakemistosta, ja tulostetta on lyhennetty merkityissä kohdissa. Lokiriveistä (aikaleimat) on jätetty jäljelle vain viesti.

<a id="open-a-file-in-the-window"></a>

## Avaa tiedosto ikkunassa

Avaa yksi tiedosto komentoriviltä työpöytäohjelmalla `camcraft-ui`. Tämä käynnistää uuden ikkunan; se on eri asia kuin alla kuvattu `--ui`-yhteys olemassa olevaan ikkunaan.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Ikkuna hyväksyy `.stl`-, `.obj`-, `.step`- ja `.stp`-tiedostot, natiivit `.sc`- ja `.solidcraft`-muotoiset Solidcraft-mallit sekä projektit (`.cc` tai vanhempi `.camproj`-tiedosto). Malli tuodaan tavallisella tuontikomennolla; projekti avataan tavallisella avauskomennolla. Valitsimen arvoa ei käsitellä tiedostopolkuna.

Useampi kuin yksi tiedosto, tuntematon tiedostotunniste tai polku, joka ei ole tiedosto, hylätään viestillä (`open refused: ...`), jossa hylätty kohde mainitaan nimeltä. Ikkuna käynnistyy silti tyhjällä projektilla. Tämä ei välitä tiedostoja jo käynnissä olevaan ikkunaan. macOS:ssä polun antaminen binäärille toimii; tämä käynnistysargumenttia käyttävä tapa ei tue `open -a`-tiedostotapahtumia.

`camcraft-ui --read-only job.cc` avaa projektin vain luku -tilassa. Käytä sitä mukana toimitettuun esimerkkiin, julkaistuun työhön tai jaetussa kansiossa olevaan viitekopioon. Voit tehdä muutoksia. Save ei kirjoita avatun tiedoston päälle, vaan avaa Save As -toiminnon. Valitse eri polku, niin voit kirjoittaa oman kopion ja jatkaa sen muokkaamista. Avatun tiedoston valitseminen Save As -toiminnossa hylätään. Otsikkopalkissa lukee **(read-only)**, kunnes tallennat eri tiedostoon. Mallitiedosto tuodaan tavalliseen tapaan, koska tuonti luo uuden projektin. Agentti saa saman tuloksen MCP-työkalulla `open_project` ja asetuksella `read_only: true`.

## Käynnissä olevan ikkunan ohjaus

Käynnistä ensin CamCraft. `--ui`-väylä lähettää samat [MCP-työkalut](@/guide/automate/mcp.md) kyseiseen ikkunaan. Jokainen kutsu kohdistuu ikkunan omaan dokumenttiin ja kumoamishistoriaan: muutokset näkyvät siellä, ja **Ctrl+Z** kumoaa ne. Se ei koskaan siirry käyttämään erillistä dokumenttia ilman käyttöliittymää.

Käytä näitä komentomuotoja (ei kaapattua tulostetta):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` luettelee prosessitunnukset, versiot ja avoinna olevien projektien polut löytämistiedostoista. Kaatunut ikkuna voi jättää jälkeensä vanhentuneen tiedoston. Jos ikkunoita on useita, valitse yksi valitsimella `--window` ja sen prosessitunnuksella tai avoimen projektin polulla. `call` ottaa MCP-työkalun nimen ja valinnaisen JSON-objektin. Se tulostaa työkalun vastauksen. `mcp` yhdistää agentin stdio-MCP-istunnon ikkunaan; se ei käynnistä toista dokumenttia. `script` ja `process` eivät hyväksy valitsinta `--ui`.

- Ei käynnissä olevaa ikkunaa (tai vain vanhentuneita tai todentamattomia linkkitiedostoja): lopetuskoodi 3, eikä mitään suoriteta.
- Useita ikkunoita ilman valintaa tai virheelliset argumentit: lopetuskoodi 2.
- Hylätty työkalukutsu: lopetuskoodi 1.
- Ikkuna on varattu toisen komennon takia: lopetuskoodi 4. Linkki palvelee yhtä asiakasta kerrallaan. Kun käynnissä oleva komento (kuten pitkä `generate`) tai avoin `--ui mcp`-istunto pitää linkkiä varattuna, toinen `call`- tai `mcp`-yhteys odottaa kättelyä enintään 5 sekuntia, tulostaa viestin `is busy with another call (nothing ran)` sekä ikkunan prosessitunnuksen ja projektin (tai `an unsaved document`) ja päättyy lopetuskoodilla 4. Odota, että käynnissä oleva kutsu valmistuu, ja yritä uudelleen sen sijaan, että käynnistäisit ikkunan uudelleen tai poistaisit linkkitiedostoja.
- Onnistunut kutsu: lopetuskoodi 0.

Löytäminen käyttää nykyisen käyttäjän paikallista linkkikansiota. Älä jaa sen tiedostoja: ne sisältävät yhteystunnisteen. `CAMCRAFT_UI_LINK_DIR` ohittaa kyseisen kansion. Ikkunalla, joka on käynnistetty asetuksella `CAMCRAFT_UI_LINK=off`, ei ole linkkiä.

## Ohje ja versio

Saat komentoluettelon komennolla `camcraft-cli help`, tai lisää komentoon `--help`, niin voit lukea sen valitsimet suorittamatta sitä. `camcraft-cli --ui --help` kuvaa avoimen ikkunan väylän. Alla oleva vanhempi, ilman käyttöliittymää kaapattu tuloste näyttää version 0.18.0 käyttöohjenäytön, ei täydellistä nykyistä komentoluetteloa.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Projektin ratojen luonti ja ajo postprosessorin läpi

`process` lataa projektin (`.cc` tai vanhempi `.camproj`), luo sen työstöradat, suorittaa samat tarkistukset kuin Post ja kirjoittaa valitsimella `-o` NC-ohjelman. Valitsimen `-o` kanssa `--post-option <key=value>` ohittaa yhden postprosessorin skriptin asetuksen; toista se, jos haluat ohittaa useampia asetuksia.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Ilman valitsinta `-o` se vain luo radat ja verifioi ne eikä kirjoita mitään (lopetuskoodi on tässäkin 0).

Valitse postprosessori valitsimella `--cps`: sisäänrakennettu nimi (kirjainkoko merkitsee; nimet luetellaan alla olevassa virheilmoituksessa) tai `.cps`-tiedoston polku.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Simulointityön vienti

Simulointityö sisältää sen, mitä simulointi tarvitsee yhtä asetusta varten: kappaleen, aihion, kappaleen kiinnityksen, työkalut ja kunkin työvaiheen suunnitellun työstöradan. Se on `camcraft.sim-bundle.v1`-hakemisto.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` nimeää asetuksen, ja se tarvitaan, kun projektissa on useampi kuin yksi asetus. Hakemiston on oltava uusi tai tyhjä. Työstöratojen on oltava luotuja ja ajan tasalla: `sim-job` ei luo niitä. Lopetuskoodi: 0 kirjoitettu, 1 hylätty, 2 käyttövirhe.

| Tiedosto | Sisältö |
|---|---|
| `setup.json` | manifesti, nollapisteen siirron alkupiste ja, jos aihio on särmiö tai lieriö, analyyttinen aihio |
| `tools.json` | työvaiheiden työkalut: tyyppi, terä, varsi ja pidin sekä poran kärkikulma (`tip_angle_deg`) |
| `part.stl` | kappale käännettynä siihen asentoon, jossa se on asetuksessa kiinnitettynä |
| `stock.stl` | aihio, kun se ei ole akselien suuntainen särmiö tai pystyssä oleva lieriö |
| `workholding/NN.stl` | asetuksen kappaleen kiinnitysvälineet ja koneen työpöytä |
| `plan/NN.cl` | kunkin työvaiheen terän keskipisteen rata ohjelman järjestyksessä |

Kaikki pituudet ovat millimetreinä asetuksen koordinaatistossa, myös suunnitelman Z-korkeudet. Ohjelman koordinaatti on asetuksen koordinaatti, josta on vähennetty nollapisteen siirron alkupiste.

`sim-job` ei kirjoita mitään ja ilmoittaa syyn, kun työ ei voi kuvata todellista tilannetta: työstörata on vanhentunut tai puuttuu, aihio tai kappale puuttuu, aihiona on aiemmasta asetuksesta jäljelle jäänyt aihio, työkalu on muu kuin varsijyrsin, pallojyrsin, nurkkapyöristetty jyrsin tai teräväkärkinen pora (NC-pora, tasapohjapora, kierretappi ja muut reikätyökalut hylätään), työvaihe on sorvaus-, levy-, lanka-, kallistettu tai kiertoakselia käyttävä työvaihe, mukana on postprosessoriin viety kuvio tai nollapisteen siirto on kierretty tai käännetty ympäri. Työ ilmoittaa geometrian ja radat. Se ei todista, että ohjelmassa ei ole törmäyksiä.

<a id="run-a-script"></a>

## Skriptin suorittaminen

`script` suorittaa JavaScript-työn (`.js`- tai `.camscript`-tiedoston) `cam`-verbien avulla (tyypit määritelty tiedostossa `assets/scripts/cam.d.ts`; suorituskelpoinen malli on `assets/scripts/example-batch.js`). Jokainen mallimaailman muutos kulkee samojen kumottavien komentojen kautta kuin ikkunassa. `cam.log` kirjoittaa lokiin, ja skriptin viimeisen verbin vastaus tulostetaan JSON-muodossa stdout-virtaan.

Tuo malli ja työkalukirjasto (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` tulostaa jokaisen argumentin omalle rivilleen.) `importTools` ottaa tilan `"add"`, `"update"` tai `"replace"`, valinnaisen `holders`-argumentin, valinnaisen `format`-argumentin (`"auto"`, `"camtools"`, `"pathpilot"` tai `"hurco"`) ja valinnaisen `units`-argumentin (`"mm"` tai `"inch"`). Myös `exportTools` ottaa valinnaiset `format`- ja `units`-argumentit (tai tunnistaa PathPilotin `.csv`-tiedoston ja Hurcon `.TCM`-tiedoston polun tiedostopäätteestä). Hurcon `.TCM`-vienti hylkää työkalun, jonka pidin ei ilmoita mittapituutta (vie tällainen työkalu `.camtools`-tiedostoon). Lue [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md) ennen kirjaston korvaamista. Sivulla kerrotaan tuetut tiedostomuodot, työkalujen numerot ja tuonnin hylkäykset. Vie kopio ennen korvaamista, jos haluat säilyttää nykyisen kirjaston.

Luo projektin radat ja aja se postprosessorin läpi (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` ilman polkua tallentaa sen tiedoston päälle, jonka `cam.load` avasi. Se kieltäytyy ja nimeää tiedoston, jos levyllä oleva tiedosto on muuttunut latauksen tai viimeisimmän tallennuksen jälkeen. Sen on voinut kirjoittaa esimerkiksi toinen CamCraft-ikkuna, `git pull` tai työtoveri jaetussa kansiossa. Tallenna eri polkuun tai korvaa tiedosto komennolla `cam.save(null, { overwrite: true })`.

## Lopetuskoodit

| Koodi | Merkitys | Havaittu |
|---|---|---|
| 0 | onnistui: ajo valmistui ja, komennon `process` tapauksessa, verifiointi läpäistiin | kaikki yllä olevat ajot |
| 1 | hylätty tai epäonnistunut: hylätty postprosessointi, puuttuva tiedosto, tuntematon postprosessorin nimi, skriptivirhe | alla |
| 2 | käyttövirhe: komento puuttuu tai on tuntematon, argumentti puuttuu, skriptitiedostoa ei voi lukea, tai `--ui`, kun ikkunoita on useita eikä `--window`-valitsinta ole annettu | alla |
| 3 | vain `--ui`: yksikään käynnissä oleva ikkuna ei vastannut (tai linkkitiedostot ovat vanhentuneita tai todentamattomia); mitään ei suoritettu | avoimen ikkunan väylä |
| 4 | vain `--ui`: ikkuna on varattu toisen kutsun takia; mitään ei suoritettu | avoimen ikkunan väylä |

Hylkäykset tulostuvat stderr-virtaan, eikä hylätty postprosessorin ajo kirjoita tiedostoa. Kun ohjelman portti tai varoitus hylkää postprosessorin ajon, stdout-virtaan tulee lisäksi yksi JSON-rivi: `reason` (stderr-virran teksti) ja `findings`. Jokaisessa havainnossa on `op`, `move`, `kind`, `message` ja `blocks_post` samoin kuin työkalu `verify` ne antaa; portin ongelmassa on myös `gate_kind`. Postprosessorin skriptin tekstissä `kind` on `null`. Hylkäys, jossa on pelkkä teksti, kuten alla olevat, ei tulosta JSON-riviä.

Valinnalla `-o` komennon `process` JSON-vastauksessa on `post_findings`: kirjoitetun postprosessorin ajon varoitukset, jotka eivät estä mitään. Työn komentosarjassa `cam.post` palauttaa ne nimellä `findings`, ja myös hylätyn `cam.post`-kutsun virheessä on `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

Yllä oleva `script`-komennon argumenttirivi näyttää nykyisen tekstin.

Testaa komentotulkin skriptissä koodi, älä tekstiä: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Agentin taidon asentaminen

`camcraft-cli --skill <folder|claude|copilot> install` kirjoittaa tekoälyagentin taidon, joka opettaa tämän komentorivin: väylät, lopetuskoodit, esimerkit ja koko ohjetekstin. `folder` kirjoittaa tiedoston `SKILL.md` kansioon, jonka `--dir` nimeää; `claude` kirjoittaa tiedoston `.claude/skills/camcraft-cli/SKILL.md` nykyiseen kansioon tai valitsimella `--user` kotikansioon; `copilot` kirjoittaa `.github/instructions/camcraft-cli.instructions.md`-tiedoston. `--force` korvaa jo olemassa olevan taitotiedoston.

Asennus kieltäytyy, jos nimeämäsi kansio on itse symbolinen linkki tai jos missä tahansa sen alla on symbolinen linkki, mukaan lukien rikkinäinen linkki ja Windowsin liitoskohta (junction), vaikka käyttäisit valitsinta `--force`. Diagnostiikkaviesti antaa linkin polun. Nimetyn kansion yläpuolella oleva symbolinen linkki on sallittu, kuten `/tmp` macOS:ssä. `--force` korvaa silti tavallisen tiedoston.

## Postprosessorin tuottaman ohjelman tarkistaminen camcraft-sim-ohjelmalla

`camcraft-sim` on itsenäinen ohjelma. `camcraft-sim check` lukee postprosessorin tuottaman G-kooditiedoston takaisin ja arvioi sen aihion, työkalujen, konetiedoston ja kappaleen kiinnitysvälineiden perusteella ilman ikkunaa. Sen lopetuskoodi on 0, kun jokainen tarkistus suoritettiin ja läpäistiin (tähän tarvitaan `--start`), 1 virheellisen syötteen yhteydessä, 2, kun jokin tarkistus ei läpäissyt (jokainen havainto nimeää NC-rivinsä), ja 3, kun jotakin tarkistusta ei arvioitu.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` ja jokainen `--fixture` ottavat särmiön `x0,y0,z0,x1,y1,z1` millimetreinä (mm) ohjelman ensimmäisen työkappaleen nollapisteen koordinaatistossa. `--tools` liittää kuhunkin työkalun numeroon sen halkaisijan millimetreinä sekä valinnaiset sanat: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` ja `holder=<diameter>x<length>`, esimerkiksi `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Karan tarkistus hylkää jokaisen syöttö-, kaari- tai työkiertoliikkeen, joka lastuaa aihiota karan ollessa pysähdyksissä (ei komentoa `M3` tai `M4` ohjelman alun, komennon `M5` tai työkalunvaihdon jälkeen); valinnalla `--dialect haas` kierteitystyökierto `G84`, jonka pyörimisnopeus on suurempi kuin nolla, käynnistää karan itse, joten sen liikkeet pyörittävät karaa, ja kara on työkierron jälkeen taas pysähdyksissä (`G84` ilman `S`-sanaa tai sanalla `S0` sekä `G74` lasketaan edelleen lastuamiseksi karan ollessa pysähdyksissä); `probe` merkitsee koskettavan kosketusjärjestelmän, joka ei poista aihiota, ja vapauttaa kyseisen työkalun tarkistuksesta. Jos liike kara pysähdyksissä kulkee enintään noin kahden aihion ruudun etäisyydellä materiaalista ilman sellaista lastuamista, jonka aihion ruudukko voi näyttää, se ilmoitetaan arvioimattomaksi. `--wcs G54=x,y,z` antaa työkappaleen nollapisteen koneaseman, yhden kullekin nollapisteen siirrolle välillä G54–G59. Tarkistus, joka tarvitsee sellaisen siirron koneaseman, jota mikään `--wcs` ei anna, ilmoitetaan arvioimattomaksi. Asema on karan nokan paikka, kun se on siirron nollapisteessä: tarkistus lisää jokaisen työkalun koko pituuden (lastu-urat, varsi ja pidin). Työkalu, jolta puuttuu `flute=` tai `holder=`, ilmoitetaan arvioimattomaksi konemallia vasten ja Z-rajan osalta silloin, kun sen kärki ei ole ylärajan ohi. Konetiedostossa, jossa ei ole URDF-mallia, jokainen rivi, jolla G28, G30 tai G53 ilmoittaa Z-arvon, ilmoitetaan arvioimattomaksi: tiedosto ei anna Z-kelkan rajaa. `--cell <mm>` asettaa aihion ruudukon ruudun; ilman sitä ruutu määräytyy pienimmän työkalun mukaan. `--passive-m 10,11` (tai `M10,M11`) nimeää koneen M-koodit, jotka eivät liikuta yhtäkään akselia, kuten kiinnittimen tai oven koodit: jokainen niistä säilytetään, eikä se liikuta mitään. Koodi, jonka lukija jo tuntee (M0–M9, M30, M88, M89), sekä M98 tai M99 hylätään.

**Suorat pistot.** `entry`-tarkistus lukee jokaisen suoran syöttöliikkeen alas aihioon. Se hylkää liikkeen NC-rivin mukaan, kun työkalulla ei ole terää keskellään tai kun reikä on syvempi kuin lastu-ura. Ilmoita työkalu sanalla `center-cut` tai `no-center-cut` sekä sanalla `flute=` valinnassa `--tools`, esimerkiksi `T1=10:flute=20:no-center-cut`; `ball`-työkalu ei tarvitse sanaa. Jos työkalu ei ilmoita näitä, sen pisto ilmoitetaan arvioimattomaksi. Samoin ilmoitetaan pisto ohueen pohjaan, reunaan tai seinään, jota aihion ruudukko ei erota ilmasta, kun työkalu ei pystyisi tekemään sitä; pienempi `--cell` lukee tarkemmin. Myöskään pistoa indeksoidussa A-asennossa tai sellaisessa asennossa tehdyn lastuamisen jälkeen ei arvioida.

Syöttöliike alas, joka ei ole suora, luetaan vain yhdessä tapauksessa: se on jyrkempi kuin 30 astetta vaakatasosta, ja sen työkalu ilmoittaa sanan `no-center-cut` tai ei kumpaakaan sanaa. Tällaiselle työkalulle se ei ole ramppi, eikä se ole suora pisto. Kun se menee materiaaliin tai liian lähelle sitä aihion ruudukkoon nähden, se ilmoitetaan arvioimattomaksi NC-rivin mukaan. Muutaman asteen ramppia ja G2- tai G3-kierukkaa ei lueta, ja tarkistuksen PASS-rivi kertoo tämän.

Tarkistuksen on tiedettävä asema, josta Z-suuntainen syöttöliike alkaa: X, Y ja Z. Se ei tiedä näistä yhtäkään ennen ensimmäistä liikettä ilman valintaa `--start` eikä sellaisen G28-, G30- tai G53-liikkeen jälkeen, joka tehdään työkappaleen nollapisteessä, jolle ei ole annettu valintaa `--wcs`. Akseli tunnetaan taas sellaisen G90-tilassa olevan G0- tai G1-rivin jälkeen, joka ilmoittaa sen, ja asema tunnetaan, kun kaikki kolme tunnetaan. Z-suuntainen syöttöliike ennen sitä ilmoitetaan arvioimattomaksi NC-rivin mukaan; anna `--wcs` ja `--start` tai ilmoita X, Y ja Z pikaliikkeissä ennen pistoa. Myös kosketusjärjestelmä (`probe`), joka ajaa syötöllä suoraan materiaaliin, ilmoitetaan arvioimattomaksi, eikä se tarvitse sanaa `center-cut` tai `flute=`.

### Tarkistus sim-työtä vasten

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Valinnalla `--job` aihio, työkalut, kiinnitysvälineet ja työkappaleen nollapiste tulevat yhden asetuksen sim-työstä, joten `--stock`, `--tools` ja `--fixture` hylätään. `--job` ottaa myös itse `.cc`- tai `.camproj`-projektin ja valinnan `--setup`, kun projektissa on useita asetuksia: samassa kansiossa kuin `camcraft-sim` oleva `camcraft-cli` kirjoittaa työn väliaikaiseen kansioon, joka poistetaan.

Tarkistus hylkää ohjelman, joka käyttää muuta työkappaleen nollapistettä kuin työ tai joka käyttää koodia `G10`, `G52` tai `G92`. Se ei arvioi sitä, mitä työ ei ilmoita tarkasti, ja sanoo sen: hilaverkkona annettua aihiota, työkalua, jolla ei ole täydellistä pidintä, eikä työtä, jossa ei ole kiinnitysvälineitä tai jonka kiinnitysvälineluettelo ei ole täydellinen (työpöytä, jolla ei ole kiinnitysvälineen mallia, on tällainen luettelo). Kiinnitysväline, jonka hilaverkko ei ole suljettu, arvioidaan sen rajaavana särmiönä.

Pora lastuaa kärkikartiollaan työkiertonsa jokaisen pistoaskeleen läpi. Suoraan ylöspäin menevä pikaliike lukee poran tämän kartion kanssa, joten vetäytyminen reiästä on vapaa. Kaikki muut pikaliikkeet lukevat poran koko halkaisijan sen kärkeen asti, joten ne voivat ilmoittaa materiaalista, johon kärki ei osuisi, esimerkiksi pikaliike takaisin alas porattuun reikään. Pysähtynyttä karaa, joka vain koskettaa porattua reikää, ei arvioida. Työkalu, jonka tyyppiä ei ole ilmoitettu tiedostossa `tools.json`, arvioidaan varsijyrsimenä, pallojyrsimenä tai nurkkapyöristettynä jyrsimenä, ja huomautus nimeää sen.

`entry`-tarkistus ajetaan myös työlle. Työn pora lastuaa keskeltään. Työ ei ilmoita tätä muuntyyppisestä työkalusta, joten sen suora pisto materiaaliin ilmoitetaan arvioimattomaksi.

Hyväksytty tulos **ei** kerro, että ohjelma vastaa työn suunniteltuja työstöratoja tai että se säästää kappaleen: kumpaakaan ei verrata.

Vanhempi CLFile-tiedoston aihiosimulointi ilman käyttöliittymää on nyt `camcraft-sim cl`. `camcraft-sim cl --help` ja `camcraft-sim check --help` tulostavat kummankin valitsimet.

**Murteet.** `--dialect` on jokin näistä: `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` tai `carvera`, tai `--post` ottaa sen postprosessorista. Seuraavat lukijan säännöt lisättiin:

- Koodin `G84` sana `P` on odotusaika kierteitetyn reiän pohjalla FANUC-murteessa (sen työkierron P-yksikön millisekunteina), Tormach-murteessa ja LinuxCNC-murteessa (sekunteina). Odotusaika pysyy voimassa koko reikäsarjan ajan, kuten muiden työkiertojen odotusaika, eikä kierteitysliike muutu. Kaikki muut murteet hylkäävät edelleen sanan `P` koodissa `G84` ja ilmoittavat rivin. Nimi `linuxcnc` ohjautui aiemmin tavalliseen `rs274`-lukijaan. LinuxCNC-murre lukee siis kierteitystyökierron, jonka `linuxcnc.cps` kirjoittaa, ja Tormach-murre lukee takaisin tiedoston `tormach.cps` kierteitystulosteen.
- `G97` luetaan LinuxCNC-, Tormach- ja FANUC-murteissa, joissa `S` pysyy kierroksina minuutissa (rpm), ja muissa se hylätään niin, että virheilmoitus nimeää sen. `G92.1` luetaan RS-274/NGC-, LinuxCNC-, Tormach-, grblHAL-, TinyG- ja Carvera-murteissa ja hylätään FANUC- ja Haas-murteissa. Lukija tarkastaa koodin `G92.1` muihin ryhmän 0 sanoihin nähden sekä lauseen, jossa on kaksi karan tilan sanaa. `G96`, `G92`, `G92.2` ja `G92.3` hylätään niin, että virheilmoitus nimeää ne. Carverassa nollauslauseen akselisanat eivät aiheuta liikettä, ja nollauslause, jossa on nimenomainen liikekoodi, hylätään. LinuxCNC-postprosessorin kirjoittama alkuosa luetaan siksi takaisin kokonaan.

**Indeksoitu A-akseli.** `--indexed-a +X` (tai `-X` vastakkaiselle kiertosuunnalle) ilmoittaa, että koneessa on X-akselin ympäri kiertävä A-akseli, joka kulkee nollapisteen siirron Y0 Z0 kautta, kuten CamCraftin 4. akselin työvaiheissa. Lauseessa yksin oleva A-sana (G0, G1 tai ei liikekoodia) kääntää kappaletta eikä liikuta mitään työkalun pistettä; G91 lisää indeksiin. Uusi indeksi aloittaa uuden osion. `--stock` ilmoittaa aihion asennossa A0. Muulla A-indeksillä kuin 0 tapahtuvan lastuamisen liikkeet arvioidaan aihion ja työkalunpitimen säännön osalta kappaleen koordinaatistossa (havainnossa lukee esimerkiksi "part frame, A90") sekä X-, Y- ja Z-liikealueen osalta niiden ohjelmasanojen mukaisilla arvoilla. Kappaleen kiinnitysvälineitä ja konemallia ei arvioida näiden liikkeiden osalta, ja indeksoitu osio, jonka nollapisteen siirto poikkeaa aihion nollapisteen siirrosta Y- tai Z-suunnassa, ilmoitetaan aihiotarkastuksessa arvioimattomaksi. Lause hylätään ja sen rivi ilmoitetaan, jos siinä on A-sana yhdessä X-, Y- tai Z-sanan, kaarisanan, työkalunvaihdon tai tason, yksiköiden tai terän sädekorjauksen sanan kanssa, kaari tai kiinteä työkierto muulla indeksillä kuin 0 tai mikä tahansa B- tai C-sana.

**URDF-konemalli.** `--machine <file.mch>` lukee konetiedoston. Kun tiedostossa ilmoitetaan `kinematics.default.urdf`, konemalli rakennetaan URDF-tiedostosta, joka luetaan `.mch`-tiedoston kansiosta, ja sen hilaverkot luetaan URDF-tiedoston kansiosta. Lataaja hyväksyy laatikko-, lieriö-, pallo- ja STL- tai OBJ-hilaverkkolinkit, muuntaa metrit millimetreiksi (mm) ja radiaanit asteiksi sekä asettaa mallin asentoon akselikirjainten mukaan. Puuttuva, lukukelvoton tai virheellinen URDF-tiedosto tai hilaverkko aiheuttaa hylkäyksen poistumiskoodilla 1, eikä koskaan siirrytä käyttämään generoitua mallia; `.mch`-tiedosto, jossa ei ole kohtaa `urdf`, säilyttää generoidun mallin. Koneen omien osien törmäystarkastus suoritetaan URDF-kappaleille ja arvioi jokaisen liikkeen pyyhkäisynä, ja havainto nimeää ensimmäisen kosketuspisteen. Konetiedoston `travel` pysyy ohjelman rajana. Liike, joka ylittää URDF-nivelen pysäyttimen, epäonnistuu mekaanisena rajana ja rivi ilmoitetaan, eikä mitään arvoa rajoiteta rajalle. Konetiedoston kanssa ristiriidassa oleva URDF-raja antaa huomautuksen.

## Agenttipalvelin

`camcraft-cli mcp` käynnistää Model Context Protocol -palvelimen stdio-yhteydellä tekoälyagenttia varten; `--connect <host:port>` muodostaa sillan käynnissä olevaan ikkunaan, joka on käynnistetty valinnalla `--mcp-port`. Yllä olevat esimerkit eivät kata sitä.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
