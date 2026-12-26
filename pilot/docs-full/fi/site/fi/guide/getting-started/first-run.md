+++
title = "Ensimmäinen käynnistys"
description = "Ikkuna, valintanauha ja ensimmäinen työkalurata."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Kokeile ensin selaimessa

Kun tämän sivuston julkaisussa on selainversio, [CamCraft selaimessa](@/app.md) avaa sen ilman mitään asennettavaa (se vaatii selaimen, jossa on WebGL2: ajantasaisen Chromen, Firefoxin, Edgen tai Safarin), joten voit tutustua alla kuvattuun ikkunaan. Jos selainversiota ei ole, kyseinen sivu kertoo sen, ja etusivu kertoo, kumpi tilanne on voimassa. Selainversio avaa mallin tai projektin selaimen tiedostovalitsimella. Save ja Save As lataavat projektin. Post lataa ohjelman, kun Output-asetuksena on yksi yhdistetty ohjelma; yksi tiedosto kutakin työvaihetta kohti hylätään. Myös asetuslomake, työkaluluettelo, koneistetun aihion STL ja työkalukirjaston vienti latautuvat tiedostoina. Tiedostokomennot, jotka tarvitsevat kansion tai sellaisen valitsimen, jota selaimessa ei vielä ole (viimeisimmät tiedostot, teematiedostot, kappaleen kiinnitysvälineiden tiedostot ja kirjasto sekä muutamat viennit, kuten Agie-tarkastustiedosto, profiilin DXF ja työkalunpidintiedostot), näkyvät harmaina, tai ne hylätään ja syy näytetään tilarivillä. Asenna todellista työtä varten [työpöytäversio](@/guide/getting-started/install.md).

## Ikkuna

Tämän sivun pikanäppäimet on kirjoitettu Ctrl-näppäimellä. Paina macOS:ssä sen sijaan Cmd-näppäintä (Cmd+N, Cmd+O ja niin edelleen): CamCraft sitoo ne siellä komentonäppäimeen.

- **Sovelluspalkki** on tumma kaistale aivan ylhäällä. Sen vasemmassa reunassa ovat CamCraft-nimi ja valikot **File**, **Edit**, **View**, **Operations**, **Window** ja **Help**, sitten pikatoiminnot **Save**, **Undo** ja **Redo**, **Home**-painike (aloitussivu, alempana) sekä avoimen asiakirjan välilehti sulkemispainikkeineen. Oikeassa reunassa ovat **Donate**, **Feedback**, **Help** ja **Settings**. Jokainen valikko muodostetaan samasta komentotaulukosta kuin valintanauha, joten komento on vain yhdessä valikossa, ja valintaikkunan avaava rivi päättyy merkkiin "…". **Operations** sisältää kohdat Setups, Stock ja Origin, yhden alivalikon kutakin työvaiheosiota kohti, kohdan Generate sekä kohdat Simulate, Paths ja Deviate. Valikossa **View** on alivalikko **Panels** (selain-, ominaisuus-, kone- ja AI Chat -ruutujen näyttäminen tai piilottaminen, paneeliasetukset, asettelun palautus) ja alivalikko **Theme** (teemat, **Browse…** ja värinäkötilat). Kun ikkuna on liian kapea, valikot, jotka eivät mahdu, siirtyvät **More**-valikon taakse.
- **Valintanauha** on sovelluspalkin alla oleva kortti. Sen välilehdet noudattavat työn järjestystä: **Setup**, yksi välilehti kutakin työvaiheosiota kohti, jonka kone pystyy ajamaan, **Simulate** ja **Post**. Jyrsintäkoneella on välilehdet Setup, 2D, 3D, Drill, Multi-axis, Simulate ja Post; sorvilla on Setup, Drill, Turn, Simulate ja Post. Työvaiheen avaaminen valitsee sen osion välilehden. Kunkin ryhmän nimi on sen painikkeiden alla (Setup-välilehdellä File, Setup, Edit ja View; osiovälilehdellä Create, Toolpath, Inspect ja Output; Simulate-välilehdellä Playback, Stock ja View; Post-välilehdellä Output ja File). Napsauta ryhmän nimeä, niin avautuu valikko, jossa ovat kaikki ryhmän komennot. Vähintään 800 pisteen korkuisessa ikkunassa painikkeissa on tekstit; matalammassa ikkunassa rivillä näkyvät vain kuvakkeet, ja kunkin painikkeen työkaluvihje kertoo sen komennon. Kapeassa ikkunassa painikkeet kapenevat, sitten ryhmä taittuu yhdeksi painikkeeksi ja sen jälkeen rivin lopussa olevaan **»**-valikkoon; yhtään komentoa ei jätetä pois. Left- ja Right-näppäimillä siirrytään välilehtien välillä.
  - **Setup:** File-ryhmässä ovat {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (mallin tuonti, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (projekti, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) ja **Save As** (Ctrl+Shift+S). Setup-ryhmässä ovat {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (nollapisteen siirto) ja {{ <icon name="tools" /> }} **Tools**. Edit-ryhmässä ovat **Undo** (Ctrl+Z) ja **Redo** (Ctrl+Y). View-ryhmässä ovat **Panels** ja **Theme**. **Panels** näyttää tai piilottaa ruudut Browser, Properties, Machines ja AI Chat. **Panel setups...** tallentaa paneelijärjestelyt; **Reset layout** palauttaa oletusasettelun.
  - **Konetila** (jyrsintä, sorvaus, jyrsintäsorvaus) on yksi painike välilehtirivin vasemmassa reunassa. Vaihda työtilaa napsauttamalla sitä ja sitten riviä.
  - **Työvaihevälilehdet** riippuvat konetilasta. Jyrsinnässä on **2D**, **3D**, **Drill** ja **Multi-axis**; sorvilla on **Turn**. Create-ryhmässä on työvaiheiden luettelo. Kiinnitä työvaihe napsauttamalla sitä hiiren oikealla painikkeella (enintään neljä kiinnitystä). Toolpath-ryhmässä ovat {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) ja **Delete**. Inspect-ryhmässä ovat {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) ja {{ <icon name="act-frame-all" /> }} **Frame** (F). Output-ryhmässä on **Post** (Ctrl+P).
  - Osiovälilehti näyttää työvaiheensa rivissä. Jos välilehti on liian kapea, viimeiset taittuvat **More**-painikkeen taakse, joka luettelee ne kaikki. Harmaana näkyvä työvaihe kertoo syyn työkaluvihjeessään.
  - **Simulate:** toista työstörata komennolla **Simulate**, vertaa koneistettua aihiota malliin komennolla **Deviate**, näytä **Paths** tai sovita kohtaus näkymään komennolla **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** kirjoittaa ohjelman; **Save** ja **Save As** tallentavat projektin.
  - **Search commands** on välilehtirivin oikeassa päässä oleva kenttä. Paina **S** (kun näppäimistö ei ole tekstikentän käytössä) tai napsauta kenttää, kirjoita osa nimestä, välilehdestä, ryhmästä tai valikkopolusta ja suorita komento painamalla Enter tai napsauttamalla riviä, olipa komento millä välilehdellä tahansa. Komento, jota ei voi juuri nyt suorittaa, näkyy luettelossa harmaana.
  - **Fold** taittaa valintanauhan pelkäksi välilehtiriviksi, jolloin näkymä saa komentorivin tilan; **Open** palauttaa sen. CamCraft säilyttää valinnan seuraavaan käynnistykseen.
- **Selain** luettelee asiakirjan sisällön: {{ <icon name="tree-part" /> }} mallit, {{ <icon name="tree-setup" /> }} asetukset ja niiden {{ <icon name="tree-stock" /> }} aihio, {{ <icon name="tree-machine" /> }} kone, {{ <icon name="act-post" /> }} postprosessori, {{ <icon name="tree-fixture" /> }} kappaleen kiinnitysvälineet ja {{ <icon name="tools" /> }} työkalut sekä {{ <icon name="tree-op-group" /> }} työvaiheet.
  - Jokaisella työvaiherivillä on tilasana: **current**, **never** (ei vielä luotu), **stale**, **review**, **refused** (postprosessori hylkää sen) tai **blocked**. Rivi, jolla ei ole huomautettavaa, tai varoituksen saanut rivi näyttää sanansa rivin lopussa; stale- tai review-rivillä tai rivillä, jolla on varoituksia, on lisäksi varoitusmerkki. Refused- tai blocked-rivillä tai rivillä, jonka luonti epäonnistui, on sanan tilalla virhemerkki ja painike "Show ... in Issues" (jossa on työvaiheen nimi). Painike avaa Issues-kortin kyseisen rivin kohdalta, jossa syy kerrotaan. Osoitinta vietäessä näkyvä teksti alkaa tilasanalla ja työvaiheen tyypillä ja sisältää rivin varoitukset.
  - Rivit taitetaan niiden nuolilla, ja rivin silmä piilottaa tai näyttää rivin. Asetusrivin valintanappi tekee siitä aktiivisen asetuksen. Muuta ohjelman järjestystä vetämällä työvaihetta: pudotus rivin ylimpään 30 prosenttiin sijoittaa sen kyseisen rivin eteen, ja pudotus muualle riville sijoittaa sen rivin jälkeen.
  - Näppäimistö toimii puussa: nuolinäppäimillä liikutaan riveillä, Left ja Right taittavat ja avaavat, Enter avaa rivin samoin kuin napsautus, ja F2 nimeää malliryhmän uudelleen.
  - Asiakirjan työkalut kuuluvat **Tool library**-ikkunaan, joka avataan valintanauhan Tools-solusta tai tämän selaimen View-valikosta: ikkuna luettelee kaikki työkalut, ja siinä voi avata, muokata ja poistaa työkalun. Asetuksen alla **Tools in this setup** luettelee työkalut, joita asetuksen työvaiheet käyttävät, sekä niiden työkalun numerot.
  - Machine-rivillä lukee **not set** ja näkyy varoitusmerkki, kun asetuksella ei ole konetta; napsautus avaa konesivun.
  - Kun ohjelmassa ei ole yhtään työvaihetta, selaimen alareunan vihjeessä lukee "Setup first: machine, stock and work zero, then the operations in program order." (Ensin asetus: kone, aihio ja työkappaleen nollapiste, sitten työvaiheet ohjelman järjestyksessä.)
  - Sama tila, varoitusten määrä ja postprosessorin hylkäysten määrä näkyvät Properties-kaistaleessa, pillereissä, selaimen rivillä ja tilarivillä. Työvaiheessa, jonka postprosessori hylkää, ei koskaan lue "OK" eikä "up to date".
- **Ominaisuusruutu** näyttää valitsemasi kohteen sivun. Työkalusta se näyttää kyseisen työkalun asetukset; työkalukirjaston selaaminen tapahtuu erillisessä **Tool library**-ikkunassa (katso [Työkalut](@/guide/set-up/tools.md)).
- **Näkymäalue** näyttää mallin, aihion, työstöradat ja simuloinnin. Se on tila, jonka selain- ja ominaisuuskortit jättävät vapaaksi, ja se piirretään niiden alle. Siinä ei ole välilehtipalkkia.
- **Viestit** näkyvät pieninä ilmoituksina näkymäalueen oikeassa alakulmassa. Tavallinen viesti poistuu muutaman sekunnin kuluttua; hylkäys tai varoitus pysyy, kunnes suljet sen. Postprosessorin hylkäys ja epäonnistunut tuonti jäävät näkyviin myös **Issues**-korttiin.
- Alareunan **tilakaistale** näyttää oikeassa reunassa kolme merkkiä: **yksiköt**, **nollapisteen siirron**, jota asetuksen postprosessori käyttää (esimerkiksi G54 tai Heidenhain-postprosessorissa `preset 1`), ja **postprosessorin**. Vie osoitin merkin päälle, niin näet, mikä se on. Kaistale ei näytä työvaiheiden määrää. **Regenerate all stale** toimii taustalla, jolloin näkyvissä on edistymiskortti ja **Cancel**, ja ikkuna pysyy käytettävänä.

### Kortit, taittaminen ja pillerit

Selain, ominaisuusruutu ja muut ruudut ovat kortteja, joissa on pyöristetyt kulmat, pieni väli toisiinsa ja pehmeä varjo. Työtila toimii SolidCraftin paneelialustalla: voit avata, sulkea ja taittaa kortin, muuttaa sen kokoa, pinota sen ja irrottaa sen kellumaan sekä tallentaa asettelun paneeliasetukseksi (**View > Panels**). Vanhemman koontiversion tallentamat paneeliasetukset muunnetaan ladattaessa. Asetus, jota ei voida muuntaa, hylätään niin, että viestissä mainitaan sen nimi, ja oletusasettelu säilyy; lataaminen ei koskaan kirjoita tallennettua tiedostoa uudelleen, joten vanhempi koontiversio pystyy edelleen lukemaan sen.

Kun taitat sivukortin, se jää paikalleen otsikkokaistaleeksi: tartuntakahva, otsikko ja sen tila tekstinä sekä laajennusnuoli sarakkeensa yläosassa avoimen kortin levyisenä. Muu osa sarakkeesta jää näkymälle. Yksi nuolen napsautus avaa kortin uudelleen samaan paikkaan ja samankokoisena. Taitetun kaistaleen napsautus tai veto ei valitse mitään näkymässä eikä kierrä näkymää. Taitto on näkymän tila: se ei ole komento eikä lisää mitään Undo-historiaan.

### Näkymäikkunassa

- **Display-pilleri** alhaalla keskellä on näkymäikkunan työkalupalkki. Siinä ovat **Display** ja oletuksena näkymän ohjauspainikkeet: etu-, ylä-, oikea ja isometrinen näkymä, näkymän kierto, panorointi, zoomaus ja kaiken sovittaminen näkymään. Työstöratojen ja rautalankanäkymän kytkimet eivät ole oletuspalkissa. Näytä työstöradat valintanauhan Inspect-ryhmän painikkeella **Paths** ja valitse rautalankaulkoasu Display-valikon kohdasta **Display mode**. Voit lisätä molemmat painikkeet takaisin palkkiin. Napsauta työkalupalkkia hiiren kakkospainikkeella tai avaa **Settings > Viewport toolbar**, kun haluat lisätä painikkeen (muut näkymät, projektio, työstöradat, rautalankamalli, Generate, Simulate, Post), poistaa painikkeen, siirtää sitä vasemmalle tai oikealle tai palauttaa oletuspainikkeet. Palkkiin mahtuu enintään 12 painiketta. Valinta tallennetaan käyttäjäkohtaisesti, ei projektiin. Muut työkalut (Move, Rotate, läpivalinta, Orbit, Pan, Zoom, maailmakoordinaatiston akselit, projektio) ovat Display-valikossa sen yläosan ryhmässä **Tools**. Kapeassa näkymässä pilleri kutistuu pelkäksi Display-painikkeeksi, ja sen valikko luettelee työkalupalkin painikkeet riveinä. Se pysyy näkyvissä, kunhan näkymä on vähintään 128 pistettä leveä ja 260 pistettä korkea; tätä pienemmässä näkymässä ei näytetä pilleriä eikä näkymäkompassia.
- **Measure features** (Display-valikon ryhmän **Look at** rivi, näppäin **I** tai **Measure** Search commands -haussa) avaa **Measure**-paneelin. Rivi on valittuna, kun työkalu on käytössä; sulje työkalu valitsemalla rivi tai painamalla **I** uudelleen. Napsauta kappaleen, kappaleen kiinnitysvälineen tai aihion pintaa, särmää tai pistettä: yksi valinta lukee sen piirteen (pinnan korkeus, pinta-ala ja normaali, reiän halkaisija ja syvyys, särmän pituus, pisteen X Y Z), ja toinen valinta lisää arvot dX, dY, dZ, suoran etäisyyden ja kahden yhdensuuntaisen tasopinnan tapauksessa niiden välin. Lukemat ilmoitetaan aktiivisen työkappaleen kiinnityksen WCS-koordinaatistossa (oletus) tai World-koordinaatistossa, ja niiden yhteydessä kerrotaan, kuinka tarkka mallin hilaverkko on. Mittaaminen ei muuta mitään eikä lisää kumoamisvaihetta. MCP:n kautta `measure` antaa samat lukemat.
- **Vihjerivi** pillerin alapuolella nimeää aktiivisen syöttötavan. Lepotilassa se luettelee hiiren toiminnot. Kosketusnäytön ele näyttää napautuksen, kierron yhdellä sormella, panoroinnin kahdella sormella ja nipistyszoomauksen. Tarkkuuskosketuslevyn ele näyttää panoroinnin ja nipistyszoomauksen. Vedon aikana rivi nimeää myös kameratilan.
- **Korkeuksien selite** vasemmassa yläkulmassa luettelee avoimen työvaiheen korkeudet, kunkin värin ja arvon kanssa. Z-korkeus näkyy näkymässä tasaisena tasona. Kiertoakselia käyttävässä työvaiheessa säteenä annettu korkeus näkyy läpikuultavana lieriönä pyörimisakselin ympärillä, ja sen arvo alkaa merkillä "R".
- **Move types -selite** vasemmassa yläkulmassa luettelee näkymässä näkyvien työstöratojen liiketyypit (syöttö, sisäänpisto, pikaliike), kunkin radan värin kanssa. Se näkyy, kun radat näkyvät, sekä Simulate-välilehdellä. Se väistyy korkeuksien selitteen tieltä, kun työvaiheen Heights-ryhmä on auki, joten nämä kaksi korttia eivät koskaan ole näkyvissä yhtä aikaa.
- **Suuntanuolet** radalla ovat pieniä täytettyjä nuolia toisella värillä (sinivihreä tummassa näkymäikkunassa). Niiden koko pysyy suunnilleen samana kaikilla zoomaustasoilla, ja pitkällä radalla on yksi nuoli pitkää syöttöliikkeen jaksoa kohti.
- **Näkymäkompassissa** näkymän oikeassa yläkulmassa on kuusi akselin kärkeä. Napsauta kärkeä, kun haluat katsoa kyseisen akselin suunnassa; napsauta sitä uudelleen, kun haluat katsoa vastakkaiselta puolelta. **Home** rajaa näkymään koko kohtauksen, ja kompassista vetäminen kiertää näkymää. Isometrinen näkymä on työkalupalkin **Iso**-painike. Kompassin alla oleva teksti nimeää aktiivisen työkappaleen nollapisteen ja näkymän.
- **Oletusnäkymä** katsoo käyttäjän puolelta, edestä ja ylhäältä (+X, -Y, +Z).
- **WCS page** kertoo harmaana näkyvän neljänneskierrospainikkeen vihjetekstissä, miksi painike on poissa käytöstä. Flip X-, Flip Y- ja Flip Z -rivit näyttävät painikkeilta.

### Ulkoasu ja kontrasti

Käyttöliittymä käyttää SolidCraftin väripalettia, IBM Plex -kirjasimia ja SolidCraftin kontrastisääntöä: sisäänrakennetuissa teemoissa leipätekstin kontrasti on vähintään 4.5:1 ja toissijaisten selitteiden vähintään 3:1. Avoin työvaihevälilehti ja käytössä olevat ensisijaiset painikkeet käyttävät tummempaa korostustäyttöä, jotta niiden tekstit täyttävät tämän säännön. **Donate**-pilleri on tavallinen sovelluspalkin ohjausobjekti palkin omassa sävyssä, jotta **Generate** pysyy ainoana ensisijaisena toimintona. Varoitukset, virheet ja onnistumisilmoitukset säilyttävät omat värinsä. Ikkunoilla, valintaikkunoilla ja valikoilla on hiuksenohut reunus, pyöreämmät kulmat ja varjo, ja lomakkeen ohjausobjektit (valintaruudut, painikkeet, pudotusvalikot, numerokentät) ovat käyttöliittymäkirjaston omia; numerokenttä, josta poistut kirjoittamatta mitään, säilyttää tarkan arvonsa.

Vie osoitin minkä tahansa valintanauhan painikkeen päälle, niin näet, mitä se tekee. Harmaana näkyvä työvaihe kertoo syyn työkaluvihjeessään, esimerkiksi "No tool yet - add one (Setup > Tools)" (ei vielä työkalua – lisää työkalu) tai "No stock yet - set up stock first (Setup > Stock)" (ei vielä aihiota – määritä ensin aihio).

Kaikki näppäinoikotiet ja hiirieleet Windowsille, Linuxille ja macOS:lle ovat sivulla [Näppäimistö ja hiiri](@/guide/getting-started/keyboard-and-mouse.md).

### Aloitussivu

Kun käynnistät CamCraftin nimeämättä tiedostoa, se avaa uudelleen projektin, joka oli auki viimeisimmän hallitun lopetuksen aikana, jos **Reopen the last project at start** on käytössä (Settings > Appearance). Muussa tapauksessa se näyttää aloitussivun paneelien tilalla. Sivulla luetellaan viimeisimmät projektisi uusimmasta alkaen. Avaa projekti napsauttamalla sitä. Projektitiedosto, jota ei enää ole paikallaan, näkyy harmaana ja merkinnällä **(missing)**; vie osoitin sen päälle, niin näet, missä se oli. Sivulla ovat myös **Open project…**, **New project** ja **Back to the project**.

Sovelluspalkin **Home**-painike näyttää sivun uudelleen milloin tahansa. Palaa asiakirjaasi painamalla painiketta uudelleen tai valitsemalla **Back to the project**. Sivu sulkeutuu itsestään, kun asiakirja vaihtuu, esimerkiksi kun projekti avataan. Projektin avaaminen sivulta kysyy ensin vahvistusta, jos sinulla on tallentamattomia muutoksia, kuten aina projektia avattaessa. Valintanauha näyttää versionumeron, kun siinä on tilaa.

### Avaa esimerkkiprojekti

Julkaisupaketin mukana tulee esimerkkiprojekteja ohjelman vieressä olevassa `examples`-kansiossa. Valitse **Setup**-välilehden File-ryhmästä {{ <icon name="file-import" /> }} **Open**, sitten **Open example**, ja valitse projekti. Luettelo näyttää kyseisen kansion projektitiedostot (`.cc` ja `.camproj`) nimen mukaan järjestettyinä. Jos kansiossa ei ole yhtään, kohdassa lukee **No example projects**. Kohta puuttuu, kun kansiota ei ole, ja selainversiossa. Esimerkin avaaminen kysyy ensin vahvistusta, jos sinulla on tallentamattomia muutoksia, kuten aina projektia avattaessa.

### Avaa tiedosto komentoriviltä

Työpöytäversion suoritettava tiedosto hyväksyy komentorivillä yhden tiedoston:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Mallitiedosto tuodaan; projektitiedosto avataan. Polun lisäksi voi antaa valitsimia. Lukukelvoton tiedosto, tuntematon tiedostotunniste tai useat tiedostopolut tuottavat tilaviestin `open refused` ja jättävät tyhjän projektin. Katso tuetut tiedostotunnisteet ja ero käyttöliittymättömään työkaluun sivulta [Komentorivi](@/guide/automate/cli.md#open-a-file-in-the-window). Kun projekti, jonka linkitetty mallitiedosto on muuttunut viimeisimmän tallennuksen jälkeen, avataan ilman käyttöliittymää, projekti avautuu silti: muuttunut tiedosto tuodaan uudelleen, eikä avaamista lasketa epäonnistuneeksi.

### Mitä näet asiakirjan avaamisen jälkeen

Asiakirjan avaaminen kohdistaa kameran avattuun kappaleeseen ja aihioon, joten näkymän kierto tapahtuu kappaleen ympäri eikä vanhan näkymän kohdepisteen ympäri. Kohdista uudelleen milloin tahansa painamalla F. Sorvissa näkymäikkuna asettaa karan akselin vasemmalta oikealle niin, että poikkiluisti on ylöspäin (jyrsintäsorvi eli pyörivillä työkaluilla varustettu sorvi säilyttää jyrsintänäkymän). Tämä muuttaa vain näkymää, ei työkappaleen nollapistettä eikä postprosessoitua ohjelmaa.

### Päivitysilmoitukset

Työpöytäsovellus tarkistaa GitHub Releases -julkaisut käynnistyksen yhteydessä, enintään kerran 24 tunnissa. Kun se löytää uudemman version, valintanauhaan ilmestyy **Update available: vX.Y.Z**. Avaa julkaisutiedot selaimeesi valitsemalla se. Jos haluat poistaa käynnistystarkistukset käytöstä, poista valinta **Check for updates** kohdassa **Settings**.

### Tietoja

**Settings** sisältää **Tietoja**-osion: mikä CamCraft on, ylläpitäjän ja koodivaraston linkit, koontiversion **Version**, **Build time** ja **Source commit**, linkit kolmansien osapuolten ilmoituksiin ja CamCraftin lisenssiin sekä **Contributors**-luettelon julkisista GitHub-käyttäjätunnuksista. Luettelo on tallennettu koontiversioon ja näkyy myös ilman verkkoyhteyttä; koontiversio, jossa sitä ei ole, ilmoittaa asiasta. Botteja, ylläpitäjää ja poisjättöluettelossa olevia käyttäjätunnuksia ei luetella. CamCraft on riippumaton Autodeskista, joka omistaa HSMWorks-tavaramerkin.

### Teemat ja ruudunlukuohjelmat

Valintanauha, sen ryhmäotsikot, työvaiheiden välilehdet ja selainpuu ottavat kokonsa ja värinsä teemasta, joten teksti ja kuvakkeet erottuvat selvästi sekä Horizon Day- että Teal Night -teemassa. Selaimen riveillä, niiden näkyvyyspainikkeilla (silmä) ja pikavalikon riveillä on saavutettavuusnimet, joten ruudunlukija tai automaattinen testi voi nimetä ne.

**Settings**-ikkunan **Appearance**-sivun teemaluettelossa ovat ensin **Dark** ja **Light** ja sitten SolidCraftin ulkoasun sisäänrakennetut teemat, kuten Nord, Gruvbox, Tokyo Night ja SolidCraft 95. Lyhyiden teemaluetteloiden (**View > Theme** ja valintanauhan teemapainike) lopussa on **More themes…**, joka avaa kyseisen sivun. Teema muuttaa ikkunat, valikot ja paneelit. 3D-näkymä säilyttää Dark- tai Light-teeman taustan, joten työstöradat, liikkeet ja varoitukset näkyvät samalla tavalla kaikissa teemoissa. **Browse…** lataa teematiedoston, joka on CamCraftin omassa muodossa tai SolidCraftin teemamuodossa. Teema, jota käytössä oleva värinäkötila ei pysty lukemaan, hylätään heti valittaessa, ja ilmoitus mainitsee teeman nimen ("theme not selected: ..." (teemaa ei valittu)), eikä mikään muutu.

### Viivan leveys ja reunanpehmennys

Avaa **Settings** sovelluspalkista ja valitse sitten **Graphics** määrittääksesi, miten näkymä piirretään:

- **Line width** (1, 1.5, 2 tai 3 pt; oletus on 1.5) määrittää työstöratojen, korkeustasojen, ääriviivojen ja akselien leveyden. Näiden viivojen reunat ovat aina pehmennetyt.
- **Anti-aliasing** (Off, 2x tai 4x; oletus on 4x) pehmentää mallien ja aihion reunat. 4x käyttää eniten näytönohjaimen muistia; pienennä asetusta, jos käytössä on hidas integroitu grafiikkapiiri. Arvo, jota grafiikkalaite ei tue, näytetään, mutta sitä ei voi valita.

Molemmat valinnat säilytetään seuraavaan käynnistykseen.

**Settings**-ikkunassa on vasemmalla sivuluettelo sekä hakukenttä, joka löytää asetuksen miltä tahansa sivulta. Valinta näkyy heti, mutta se tallennetaan vasta, kun napsautat **Apply** tai **OK**. **Cancel** tai Esc kumoaa kaikki muutokset. **Restore page defaults** palauttaa avoinna olevan sivun oletusarvot. Asetusten muutokset eivät ole kumoamishistoriassa.

## Issues-kortti

**Issues card** on näkymän alla oleva tieto- ja virheikkuna. Se on paneelialueen kortti muiden tapaan, joten voit telakoida sen, taittaa sen kokoon ja irrottaa sen kelluvaksi. Uudessa asettelussa se on aluksi suljettuna, ja suljettu kortti näkyy pillerinä. Sen välilehtirivillä on kolme välilehteä: **Issues**, jossa näkyy avoimien ongelmien määrä, **Jobs**, jossa näkyy käynnissä olevien ja odottavien luontien määrä, sekä **Checks**. Kortti avautuu Issues-välilehdelle.

### Issues

Issues-välilehdellä on yksi rivi jokaista avointa ongelmaa kohti. Jokainen rivi on raporttikortti: sen otsikko on syy yhtenä lauseena, alaotsikko ongelman tasoa kuvaava sana (failed, stale, review tai note), ja siinä on yksi korjauspainike. Avaa rivi nähdäksesi sen tiedot; **Copy details** kopioi koko syyn, ja syy näkyy myös rivin osoitinvihjeessä. Kortin **Report**-painike avaa ikkunan, jossa voit ilmoittaa ongelmasta. Sen **Delete**-painike ei poista mitään: ongelma poistuu, kun sen syy on korjattu, ja tilarivi kertoo tämän. Epäonnistuneet rivit ovat ensimmäisinä, ja välilehden numero laskee kaikki rivit.

| Syy | Painike | Mitä se tekee |
|---|---|---|
| Työkalu ei sovi työvaiheeseen | **Choose tool** | Avaa työvaiheen sivun työkalurivin (Tool) kohdalta |
| Postprosessori hylkää työvaiheen | **Show warnings** | Avaa työvaiheen sivun |
| Työvaiheen viimeisin luonti epäonnistui (tallennettu Failed-tila, katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md)) | **Regenerate** | Luo työvaiheen uudelleen, kuten sen Generate-painike |
| **Post refused**-ikkuna on avoinna | **Show refusal** | Tuo kyseisen ikkunan etualalle |
| Työstörata on vanhentunut | **Regenerate** | Luo työvaiheen uudelleen, kuten sen Generate-painike |
| Työvaiheessa on luettavia varoituksia | **Show warnings** | Avaa työvaiheen sivun |
| Työvaiheessa on vain sisäänajoa koskevia huomautuksia | **Show warnings** | Avaa työvaiheen sivun |
| Työkappaleen kiinnitykselle ei ole määritetty konetta | **Choose machine** | Avaa kyseisen työkappaleen kiinnityksen Machine-sivun |

Työvaiheella, jota ei ole koskaan luotu, ei ole riviä; selain näyttää sen tilassa **never**. Rivit lukevat saman työvaiheen tilan kuin selain, Properties-kaistale ja tilarivi, joten nämä neljä eivät koskaan ole ristiriidassa keskenään. Kortti on ainoa paikka, joka kertoo epäonnistumisen syyn: epäonnistunut luonti avaa kortin kyseisen rivin kohdalta, ja kaistale ja selaimen rivi viittaavat siihen. Hylkäysrivi säilyy, kun muokkaat dokumenttia, ja siihen lisätään "The document has changed since." (dokumentti on sen jälkeen muuttunut). Rivi poistuu, kun postprosessorin ajo menee läpi, kun suljet **Post refused**-ikkunan tai kun avaat tai aloitat toisen dokumentin.

### Jobs

Jobs-välilehdellä on yksi rivi käynnissä olevalle luonnille: työvaihe, kulunut aika, edistyminen (prosentteina tai vaiheena, kun generaattori ei ilmoita kokonaismäärää), edistymispalkki ja **Cancel**. Myös jokaisella odottavalla työllä on rivi, jossa on **Cancel**. Rivin Cancel pysäyttää vain kyseisen työn, ja jono jatkuu; näkymän päällä oleva **Cancel generation** pysäyttää edelleen käynnissä olevan työn ja hylkää jonon. Niiden alapuolella välilehti luettelee epäonnistuneet ja hylätyt työvaiheet (jokaisessa lukee "see Issues" (katso Issues)), epäonnistumisen, jota minkään työvaiheen tila ei tallenna, koko syineen sekä viimeisimmät loppuun luodut ja peruutetut ajot. Välilehden otsikko laskee epäonnistuneet ja hylätyt erikseen, esimerkiksi "Jobs 0 · 1 failed". Käynnissä oleva postprosessorin ajo on ensimmäisellä rivillä.

### Checks

Checks-välilehdellä on kolme riviä: **Collision**, **Machine travel** ja **Fixture**. Kussakin lukee passed (läpäisty), failed (hylätty) tai did not run (ei suoritettu). Tarkistus läpäistään vain, kun jokaisella työvaiheella on ajantasainen työstörata eikä mitään löytynyt; muuten sitä ei ole suoritettu, ja rivi kertoo, kuinka monta. Ilman konetta liikealueen ja kappaleen kiinnitysvälineen tarkistuksia ei suoriteta. Fixture-rivi laskee siihen kuuluvat kappaleet. Jos se ei löydä törmäystä ja ohittaa jonkin kappaleen, se näyttää **partly checked** ja "Not checked: ghost (no geometry to read)." (ei tarkistettu: ei luettavaa geometriaa). Hylätty tarkistus näkyy välilehden otsikossa ("Checks · 1 failed"). Postprosessorin portti on silti voimassa.

### Issues-pilleri

Taita kortti kokoon tai sulje se, niin siitä tulee **Issues pill** näkymän vasempaan alakulmaan. Pillerissä lukee "Issues" ja sen jälkeen kuvake ja lukumäärät tekstinä, esimerkiksi "1 failed · 1 note". Avoinna oleva **Post refused**-ikkuna lasketaan erikseen sanalla "refused", joten "failed"-lukumäärä on sama kuin epäonnistuneiden ja hylättyjen työvaiheiden määrä selaimen pillerissä. Yksi napsautus pilleriin avaa kortin uudelleen. Pillerin sulkupainike ei tyhjennä sitä ("Issues cannot be cleared" (ongelmia ei voi tyhjentää)): ongelmat poistuvat, kun niiden syyt on korjattu.

<a id="a-first-toolpath"></a>

## Ensimmäinen työstörata

1. **Tuo malli.** Napsauta {{ <icon name="folder-open" /> }} **Model** ja valitse STL-, OBJ- tai STEP-tiedosto. Jos tuodussa hilaverkossa on reikiä, mallin sivulla on **Repair mesh**, joka yhdistää kärkipisteet, täyttää reiät ja ilmoittaa, mitä se muutti. Suljetut STL- ja OBJ-kuoret, joiden kiertosuunta osoittaa sisäänpäin, käännetään tuonnissa ulospäin, joten niiden solidien tarkistukset käyttävät kappaleen ulkopuolta. Suljettu STEP-kuori, jonka hilaverkosta puuttuu seiniä, voi latautua tilassa **Incomplete** katselua ja työkappaleen kiinnityksen määrittämistä varten. Sen sivu nimeää reiän; postprosessori hylkää jokaisen sille tehdyn työvaiheen. Vie ehjä malli uudelleen tai tuo STL; pintakolmioiden enimmäismäärän kasvattaminen ei korjaa puuttuvia seiniä.
2. **Määritä aihio.** Napsauta {{ <icon name="tree-stock" /> }} **Stock**. Aihio on särmiö, lieriö tai mallin kopio.
3. **Aseta työkappaleen nollapiste.** Napsauta {{ <icon name="tree-wcs" /> }} **Origin** määrittääksesi työkappaleen koordinaatiston (WCS), jossa ohjelma kirjoitetaan.
4. **Lisää työkalu.** Napsauta {{ <icon name="tools" /> }} **Tools** ja sitten **New tool…**. Täytä terän tyyppi ja koko ja valitse sitten **Add tool**. Katso [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md): työkalunpitimet, työkalun numerot sekä `.camtools`-kirjastojen tuonti ja vienti.
5. **Lisää työvaihe.** Valitse se työvaiheryhmästä, esimerkiksi {{ <icon name="op-face" /> }} **Face** **2D**-välilehdeltä. Sen sivu avautuu välilehtineen: Geometry, Heights, Passes, Lead in / Lead out (lähestyminen / poistumisliike), Feeds (syöttöarvot) (ja joillakin työvaihetyypeillä Machine). Kukin tyyppi näyttää vain ne välilehdet, joille sillä on asetuksia.
6. **Luo työstörata.** Napsauta {{ <icon name="act-generate" /> }} **Generate** sivun alareunassa. **Apply** vahvistaa muokatut asetukset luomatta rataa; **Clear toolpath** poistaa radan mutta säilyttää työvaiheen.
7. **Tarkista se.** Toista ohjelma aihiota vasten toiminnolla {{ <icon name="act-simulate" /> }} **Simulate** ja vertaa työstettyä aihiota malliin toiminnolla {{ <icon name="tree-stock" /> }} **Deviate**.
8. Tallenna projekti (`.cc`) painikkeella {{ <icon name="device-floppy" /> }} **Save** ja {{ <icon name="act-post" /> }} [aja se postprosessorin läpi](@/guide/check-and-post/posting.md).

Lisää tehtäviä: [Yleiset työnkulut](@/guide/getting-started/workflows.md).

Kokonaiset ensimmäiset kappaleet, kukin yhdellä koneella: [Ensimmäinen kappaleesi yläjyrsimellä](@/guide/getting-started/first-router-part.md) (levymateriaalin jyrsintätyö yläjyrsimellä) ja [Ensimmäinen 4-akselinen kappaleesi](@/guide/getting-started/first-4axis-part.md) (indeksoitu 3+1-työstö Tormach 770MX -koneella, jossa on microARC 4). Samalla koneella [Ensimmäinen jatkuva 4-akselinen ohjelmasi](@/guide/getting-started/first-continuous-4axis-part.md) ajaa postprosessorin läpi ohjelman, joka kääntää A-akselia syöttöliikkeiden aikana, ja koeajaa sen ilmassa lastuamatta.

## Kumoaminen

Jokainen dokumentin muutos on komento, joten Ctrl+Z ja Ctrl+Y (macOS-järjestelmässä Cmd+Z ja Cmd+Y) siirtyvät askel kerrallaan tuontien, aihion, työkalujen, työvaiheiden asetusten ja työkappaleen kiinnitysten muutoksissa. Teeman vaihdot, näkymän siirtäminen, osoittimen vieminen kohteen päälle ja simuloinnin toistokohta eivät kuulu historiaan.

Ennen kuin tuot mallin, lue [Yksiköt ja koordinaatit](@/guide/reference/units-and-coordinates.md): STL- tai OBJ-tiedostossa ei ole yksikköä, ja 25.4-kertainen virhe jää helposti huomaamatta.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
