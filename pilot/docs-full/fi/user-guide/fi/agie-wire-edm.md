> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Agie Classic Cut 2S -työn ajaminen postprosessorilla

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

CamCraft kirjoittaa nimellisen ääriviivan, resurssiluettelon ja kappaleen komentosarjan suoraan. Työ avautuu niin, että kipinätyöstövaiheita on nolla. Se pyytää kylmätyöterästä (materiaali 0001), Berco Cut 0.25 mm -lankaa ja pinnanlaadun tavoitearvoa Ra 0.30 µm. Tarkista voimassa oleva työn teknologia asennetusta ohjauksesta ennen kuin määrität yhtään lastuamisvaihetta. Ohjaus laskee siirrot ja viimeistelykerrat. CamCraftin langan keskilinjan esikatselu käyttää edustavaa 0.005 mm:n silitysrakoa.

## Ajaminen postprosessorilla Wire EDM -työtilasta

1. Ota **AGIECUT Classic 2S (template)** käyttöön asetuksen koneeksi. Avaa koneen muokkaimessa **EDM** ja lisää ehto, jonka tunnus on **AGIE_QN2**, rooli **rough**, langan halkaisija **0.25 mm** ja esikatselurako **0.005 mm**. Tee tämä muutos käyttöön otettuun koneeseen. Valitse postprosessorin valitsimessa **Agie Wire EDM (AgieVision)**.
2. Määritä akselien suuntainen suorakulmainen aihio, jonka koko ylhäältä katsottuna on enintään 350 × 250 mm. Valitse aihion paksuudeksi 15, 20, 40 tai 80 mm. Aihion ja työkappaleen alkupisteen on yhdessä mahduttava tälle alueelle. Varmista Agie Control -ohjauksessa asetettu työkappaleen nollapiste ja käytettävissä oleva akselien liikealue. CamCraft hylkää profiilit, joissa on ilmoitettu X- tai Y-liikeraja, koska sen esikatselu ei pysty tarkistamaan koko ohjauksessa olevaa rataa tätä rajaa vasten. Aseta ensimmäinen, kiertämätön työkappaleen alkupiste aihion yläpinnalle. Sen XY-sijainti määrää työn koordinaatit.
3. Käytä yhtä mallinnettua työkappaletta ja luo yksi **Wire Contour**. Jos samassa aihiossa on kahdesta yhdeksään pistintä, noudata alla olevaa kohtaa **Tuettujen pistinten ryhmittely**. Jos kyseessä on matriisin aukko, noudata alla olevaa kohtaa **Valitse matriisin aukko**. Jos yhdessä levyssä on kaksi aukkoa, noudata alla olevaa kohtaa **Ryhmittele kaksi matriisin aukkoa yhdessä levyssä**. Jos kyseessä on pistin, valitse koko pistimen malli. Käytä pistintä, jossa on suorat sivut, pystysuorat seinät ja tasaiset päädyt aihion tasoissa. Vinot pinnat ovat tuettuja. Jätä nimellismonikulmion ympärille vähintään 0.4 mm aihiota. Terävät nurkat voivat vaatia enemmän aihiota: postprosessori tarkistaa myös kahden pinnan siirtoviivan leikkauspisteen ja langan pyyhkäisemän alueen kyseisessä nurkassa. CamCraft tarkistaa jokaisen nurkan valitun aihion paksuuden mitatulla rouhintasiirrolla. Aihion vara sisältää langan 0.125 mm:n säteen. Joitakin sisäänpäin taittuvia muotoja tuetaan. Ahdas sisänurkka ei läpäise tarkistusta, jos valitun aihion paksuuden rouhintasiirto jättää nimelliskärkeen yli 0.002 mm. Lyhyet segmentit ja lähekkäiset pinnat eivät läpäise tarkistusta, jos vierekkäiset rouhintaradat voisivat kohdata. Pistimessä on oltava suora ulkopinta, jonka ansiosta tuloliike pysyy kokonaan hukkapalan puolella. Lisäkappaleet, valitut aliprofiilit, reiät ja portaat hylätään. Valitse 0.25 mm:n lanka ja ehto **AGIE_QN2**. Aseta työtasot aihion ylä- ja alapintaan ja määritä, miten pistin tuetaan. Tuentaa koskeva asetus vahvistaa, että pistin on tuettu, kun se irtoaa. Pidä lanka pystysuorassa. Kartiokkuutta, neliakselista työstöä, täyttä poistoerosointia, erikseen määritettyjä viimeistelyajoja, kiinnityskannaksia ja kappaleen kiinnitysvälineiden malleja ei tueta.
4. Sijoita esiporatun 2 mm:n langanpujotusreiän keskipiste hukkapalaan. Koko reiän on oltava aihion sisällä. Varmista, että suoran pinnan sisäosaa voidaan lähestyä kohtisuorasti niin, että tuloliikkeen pituus on vähintään 3 mm ja suoraa pintaa on vähintään 3 mm sisäänajon kummallakin puolella. Luo työvaihe.
5. Avaa **Post**, valitse **One program** ja pidä postprosessorin yleiset asetukset oletusarvoissaan. Aseta kohdassa **Wire EDM technology** kentän **Separation cut length (mm)** arvoksi **1.0**. Suljetussa muodossa arvo nolla jättää irrotuksen määrittämättä ja estää postprosessorin ajon. Avoimesta katkaisusta kerrotaan kohdassa **Suoran avoimen katkaisun ajaminen postprosessorilla**. Tämä pituus koskee irrotusosuutta, jonka Agie Control -ohjaus luo. Tarkista sen sijainti, viimeistelykerrat ja vapautusjärjestys ohjauksen työn esikatselusta. Anna yläkansio ja uusi **Job folder name**, esimerkiksi `PUNCH40`. Käytä enintään kahdeksaa isoa kirjainta tai numeroa, ja aloita kirjaimella. Postprosessori julkaisee koko hakemiston tarkistuksen jälkeen. Jos haluat säilyttää aiemman työn, anna uudelle työlle eri nimi.

### Valitse matriisin aukko

Käytä 20 mm paksua säilytettävää levyä, jossa on yksi läpimenevä aukko, tasomaiset päätypinnat ja pystysuorat seinät. Muut levyn paksuudet hylätään: ohjaus on tarkistanut matriisin työkierron vain paksuudella 20 mm. Valitse Wire Contour -työvaiheen välilehdellä **Geometry** kohta **Edges** ja ota koko reuna kaksoisnapsauttamalla yhtä aukon yläreunan särmää, tai valitse siihen liittyvät särmät yksitellen Ctrl+napsautuksella tai Shift+napsautuksella. Aseta langan puoleksi **Die** ja ota käyttöön **Freed piece captured**, kun koneeseen tehty kiinnitys pitää irronneen hukkapalan paikallaan. CamCraft vertaa valittua reunaa levyn koko korkeuden läpi ulottuvaan aukkoon. Ei-läpimenevä tasku, ulkosärmä tai epätäydellinen reuna hylätään.

Solidin (STEP-mallin) pyöreät kulmat kirjoitetaan kaarina. CamCraft lukee jokaisen kaaren takaisin mallin hilaverkosta, niin kuin Wire Contour tekee, ja ISO-objektissa on samat `G03`-lauseet kuin aukon piirroksessa. Silloin pätevät kohdan **Tyynyaukko viivojen ja kaarten DXF-ketjusta** ehdot. Jos kaaria ei voi kirjoittaa, CamCraft käyttää fasetteja suorina seininä, ja hylkäys kertoo myös, miksi kaaria ei kirjoitettu.

Suorien seinien aukon on oltava kupera. Ohjaus tekee matriisissa siirron aukon sisäpuolelle, joten jokainen aukon nurkka on levyn sisänurkka. Nurkka ei läpäise tarkistusta, jos 20 mm:n rivin rouhintasiirto (0.245 mm) jättää nimelliskärkeen yli 0.002 mm. Suorakulmainen nurkka ei läpäise tarkistusta. Hilaverkon fasetit, kuten esimerkin fasetoiduissa päissä, läpäisevät sen, kun ne ovat tarpeeksi pitkiä, jotta niiden rouhintanurkat pysyvät erillään. Jätä jokaisen seinän ja aihion reunan väliin vähintään 0.4 mm levyä ja aihiota.

Sijoita 2 mm:n langanpujotusreikä kokonaan aukon sisään. CamCraft tekee sisäänajon lähimpään suoraan seinään, johon on reiästä vähintään 3 mm:n tuloliike ja jossa on vähintään 3 mm suoraa seinää kohtisuoran sisäänajon kummallakin puolella. Sisäänajopiste pysyy vähintään 0.4 mm:n etäisyydellä jokaisesta muusta seinästä. ISO-objekti luettelee nimellisen aukon vastapäivään sisäänajosta alkaen, ja asetuksen komentosarja ilmoittaa matriisipuolen (`c_die`).

### Ryhmittele kaksi matriisin aukkoa yhdessä levyssä

Käytä yhtä säilytettävää levyä, jossa on täsmälleen kaksi läpimenevää aukkoa, yhtä asetusta, 20 mm:n aihiota ja samaa **AGIE_QN2**-lankaehtoa molemmissa työvaiheissa. Levyn on oltava ainoa malli, eikä sijoitettua piirrosta saa olla. Luo yksi **Wire Contour** kumpaakin aukkoa varten. Valitse kummankin aukon yläreuna, anna sille oma langanpujotusreikä kyseisen aukon sisällä ja vahvista sen hukkapalan tuenta. Kummankin aukon on täytettävä edellä olevan kohdan **Valitse matriisin aukko** säännöt. Jätä kahden lastuamisalueen väliin X- tai Y-suunnassa vapaa kaistale levyä. Kunkin työn lastuamisalueeseen kuuluvat aukko, sen langanpujotusreikä, 3 mm:n tuloliike, kauimmainen rouhintanurkka ja langan 0.125 mm:n säde. Luo molemmat työvaiheet ja aja ne postprosessorilla uuteen työkansioon, jonka nimessä on enintään seitsemän merkkiä. CamCraft hylkää pistimen ja matriisin samassa ryhmässä, saman aukon valitsemisen kahdesti, levyn, jossa on muu määrä aukkoja, sekä ehdon AGIE_BERCO_RA035.

Suorita alkuperäinen kahden aukon esimerkki projektin juurihakemistosta.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Kansiossa `DUODI20` on kaksi ISO-tiedostoa, yksi SBR-tiedosto ja yksi SBL-tiedosto. Vasen työ `CUT1` pujottaa langan kohdassa X−35.5 Y0. Oikea työ `CUT2` pujottaa langan kohdassa X24.5 Y0. Molemmat työt ilmoittavat matriisipuolen (`c_die`) ja viittaavat samaan CCB030-laatuun. Määritä TECCUT-rivi kummallekin työlle.

Ohjauksen offline-tarkistuksessa kumpikin työ näytti TECCUTin jälkeen **Matrijs** ja `CCB030[4]`, ja siirrot olivat 0.245, 0.155, 0.140 ja 0.134 mm työn oman aukon sisäpuolelle. Muodollinen tarkistus ei ilmoittanut virheitä. Piirtoesityksessä leikattiin ensin molempien aukkojen pääleikkaus, sitten kaksi 1 mm:n irrotusta, sitten työn `CUT1` kolme viimeistelykertaa ja työn `CUT2` kolme viimeistelykertaa. Mikään lastuamisliike ei ylittänyt levyä aukkojen välillä. Tue molemmat hukkapalat ennen kuin ohjaus vapauttaa kunkin irrotusosuuden. Tarkista ohjauksen esikatselusta jokainen sisäänpäin tehty siirto ja molempien hukkapalojen irtoaminen ennen työn ajamista.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2-siirrot aihion paksuuden mukaan

Agie Control -ohjaus laski nämä langan keskilinjan siirrot synteettisen suorakulmaisen pistimen suorille ulkopinnoille. Kaikki mitat ovat millimetreinä. AgieVision-työ lähettää nimellisgeometrian. Ohjauksessa oleva teknologia tekee kunkin siirron. Postprosessorin tarkastusyhteenveto nimeää valitun paksuuden siirrot. Tarkista ne ohjauksessa ennen GRAFICHECK- ja FORMALCHECK-tarkistuksia.

| Aihion paksuus | Rouhinta | Viimeistelykerta 1 | Viimeistelykerta 2 | Viimeistelykerta 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Varmuusetäisyyden tarkistus pyöristää rouhintasiirron ja langan säteen summan ylöspäin seuraavaan millimetrin kymmenykseen. Näillä neljällä paksuudella tulos on suoralla pinnalla 0.4 mm. Terävässä nurkassa postprosessori tarkistaa kyseisen paksuuden jiirikohdan erikseen. Muut paksuudet hylätään. Ne vaativat omat mittauksensa ohjauksessa.

### Pyydä Ra 0.35 µm yhdelle 20 mm:n pistimelle

Kun kyseessä on yksi suljettu monikulmiopistin 20 mm:n kylmätyöteräksessä, voit pyytää laadun **CCB035** laadun CCB030 sijaan. Lisää asennettu koneen työstöehto, jonka tunnus on **AGIE_BERCO_RA035**, rooli **rough**, langan halkaisija **0.25 mm** ja esikatselurako **0.005 mm**. Valitse **AGIE_BERCO_RA035** Wire Contour -muototoiminnon työstöehtokentässä. Projektitiedosto säilyttää valinnan. Työ pyytää arvot **Ra 0.35**, **Te 1.50** ja **Tkm 1.00** siten, että nopeusvaihtoehto (ohjauksessa **Snelheid**) on valittuna ja kaksi muuta vaihtoehtoa ovat pois käytöstä. Työ ei ota käyttöön mitään teknologiaa: tuonnin jälkeen osatyössä näkyy **CCB035[0]**. Työn kaikki muut tiedostot ovat samat kuin laadulla CCB030.

Offline-ohjauksessa tämän pyynnön TECCUT-otsikossa näkyy **TYPE:VS**, ja TECCUT esivalitsee Ra 0.35 -teknologian **`estbca25nsn060b035020`**. Tunnista teknologia tästä nimestä. TECCUTin ensimmäisen sarakkeen luku on vastaavuusetäisyys, joka muuttuu pyynnön mukana; se ei ole rivinumero. Kun tämä teknologia on määritetty, osatyössä on **5 työstökertaa** (pääleikkaus ja neljä viimeistelykertaa) näillä siirroilla: **0.234, 0.189, 0.154, 0.139 ja 0.129 mm**. Viimeinen viimeistelykerta kulkee pääleikkauksen suuntaan ja päättyy muotopinnalle. Jos otsikko, esivalittu teknologia, työstökertojen määrä tai siirrot poikkeavat näistä, pysäytä äläkä lastua. Ra on pyydetty arvo; vain fyysisellä lastuamisella pinta voidaan mitata.

CamCraft hylkää ehdon AGIE_BERCO_RA035 muille aihion paksuuksille, tyynyaukolle, avoimelle katkaisulle, pistinryhmälle sekä DXF-ympyrälle tai -stadionmuodolle. Tiedostoa ei kirjoiteta. Käytä näissä töissä ehtoa AGIE_QN2.

Suorita `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` uuteen `FINE20`-hakemistoon.

### Cobra Cut D 0.25 mm -langan pyytäminen yhdelle 40 mm:n pistimelle

Kun kyseessä on yksi suljettu monikulmiopistin 40 mm:n kylmätyöteräksessä, voit käyttää Cobra Cut D 0.25 mm -lankaa. Lisää asennettu koneen työstöehto, jonka rooli on **rough**, langan halkaisija **0.25 mm** ja esikatselurako **0.005 mm**, ja valitse se Wire Contour -muototoiminnon työstöehtokentässä. Kukin työstöehto pyytää oman laatunimensä:

| Työstöehto | Laatu | Pyyntö | Työstökerrat | Siirrot (mm) |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, kolme vaihtoehtoa pois käytöstä | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, kolme vaihtoehtoa pois käytöstä | 3 | 0.245, 0.165, 0.140 |

Sekä kappale että osatyö asettavat langaksi **Cobra Cut D 0.25**. Työ säilyttää 1 mm:n irrotusosuuden. CamCraft käyttää laadun ensimmäistä siirtoa rouhinnan varmuusetäisyystarkistuksissaan. Siirrot ovat peräisin kahdesta synteettisestä offline-työstä. Ne ovat liikearvoja; vain fyysisestä kappaleesta voidaan mitata pinta. Ennen kuin määrität TECCUTin, tarkista, että ohjaus näyttää langan Cobra Cut D 0.25, pyydetyn laadun ja työstökertojen määrän. Jos jokin näistä poikkeaa, pysäytä äläkä lastua.

CamCraft hylkää ehdot AGIE_COBRA_RA030 ja AGIE_COBRA_RA070 muille aihion paksuuksille, tyynyaukolle, avoimelle katkaisulle, pistinryhmälle sekä DXF-ympyrälle tai -stadionmuodolle. Tiedostoa ei kirjoiteta.

## Kokeile synteettistä pistintä

Suorita projektin juuresta mukana toimitettu skripti paikallisella CamCraft-työpöytäsovelluksen CLI-käännöksellä.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skripti tuo alkuperäisen 40 × 20 × 20 mm:n suorakulmaisen pistimen, sijoittaa sen 80 × 60 × 20 mm:n aihioon ja asettaa pujotuspisteen kohtaan X−30 Y0. Sen postprosessorikutsu valitsee irrotusleikkauksen asetuksella `options: {separationLengthMm: 1.0}`. Aihion yläpinta on työssä Z0. Hakemisto `PUNCH40` sisältää nimellisen muodon tiedostossa `PUNCH40.ISO`, sen tuontiviittauksen tiedostossa `PUNCH40.SBR` sekä kappaleen, aloituspisteen ja pyydetyn laadun tiedostossa `PUNCH40.SBL`. Jo olemassa olevat kohteet hylätään. Voit tehdä toisen työn muokkaamalla skriptin tulosteen nimeä.

Jos haluat vinon sisäänajon, suorita `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` uuteen `POLY20`-kohteeseen. Tässä viisikulmaisessa pistimessä on vino sisäänajopinta suhteessa 3:4. Sen pujotusreiästä kohdassa X−20.5 Y6 lähestytään pistettä X−12.5 Y0 kohtisuorasti kyseisen pinnan keskikohtaan.

Suorita `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript`, kun haluat sisäänajopinnan suhteessa 7:10. Työ `SLOPE20` pitää poratun reiän kohdassa X−20.5 Y6. Sen kohtisuora sisäänajo osuu viisidesimaalisten ISO-koordinaattien väliin. CamCraft voi siirtää sisäänajoa enintään 0.00001 mm hukkaosaa kohti säilyttäen sisäänajoliikkeen, irrotustilan ja rouhintakerran varmuusetäisyyden. Kummassakin työssä on avattaessa nolla erodointiaskelta, kuten suorakulmaisessa työssä.

Suorita `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript`, kun haluat 20 mm leveän ja 1 mm syvän sisäänpäin suuntautuvan loven. Työ `NOTCH20` ajaa sisään kohdassa X−20 Y0 reiästä, joka on kohdassa X−30 Y0. Loven nimellinen kärki on kohdassa X0 Y9. Työssä on avattaessa nolla erodointiaskelta, kuten muissakin töissä.

Suorita `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript`, kun haluat tyynyaukon. Skripti valitsee 60 × 60 × 20 mm:n levyn koko yläreunan 70 × 70 × 20 mm:n aihiossa. 38-sivuisessa aukossa on suorat seinät kohdissa X±12.5 ja särmikkäät puoliympyrän muotoiset päät. Työ `DIE20` ajaa sisään seinään kohdassa X−12.5 Y0 reiästä, joka on kohdassa X−5.5 Y0. Siinä on avattaessa nolla erodointiaskelta. Sen asetusskripti on pistimen asetus, jossa on tyynypuoli.

## Tuettujen pistinten ryhmittely

Käytä yhtä asetusta, jossa on 20 mm:n aihio ja kahdesta yhdeksään kokonaista mallinnettua pistintä. Luo **Wire Contour** jokaiselle pistimelle. Valitse pistimen malli, langan puoleksi **Punch** sekä kaikille sama lankatyökalu ja työstöehto **AGIE_QN2**. Anna jokaiselle operaatiolle oma pujotusreikä ja vahvista irtoavan kappaleen tuenta erikseen jokaiselle pistimelle. Jokaisen mallin täytyy olla yhden operaation pistin. Muu malli, sijoitettu piirros, tyynyaukko, avoin katkaisu tai kymmenes operaatio hylätään.

Jätä X:n tai Y:n suunnassa vapaa kaista jokaisen pistinparin kokonaisten lastuamisalueiden väliin, myös sellaisten kahden pistimen väliin, jotka eivät ole ohjelmassa peräkkäin. Kunkin pistimen alueeseen kuuluvat solidi, pujotusreikä, 3 mm:n sisäänajoliike, 20 mm:n rivin uloin rouhintakulma ja 0.125 mm:n langan säde. CamCraft hylkää työn, kun kaksi aluetta eivät ole erillään, ja ilmoituksessa mainitaan näiden kahden osatyön nimet. Tämä tarkistus voi hylätä joitakin turvallisia sisäkkäisiä tai vinottaisia sijoitteluja.

Valitse työlle uusi nimi, jossa on enintään seitsemän kirjainta ja numeroa. Postprosessori lisää nimeen yhden numeron kutakin ISO-objektia varten, esimerkiksi `PAIR201.ISO` ja `PAIR202.ISO`. Yhdessä SBR-tiedostossa luetellaan kaikki ISO-objektit, ja yhdessä SBL-tiedostossa on yksi ryhmä, jossa osatyöt `CUT1`, `CUT2` ja niin edelleen ovat ohjelman järjestyksessä. Kaikki osatyöt käyttävät aihion alkupistettä ja yhtä pyydettyä laatua. Kussakin osatyössä on avattaessa nolla erodointiaskelta. Määritä TECCUT jokaiselle osatyölle. Tarkista ohjauksen esikatselussa kunkin osatyön profiili- ja irrotusjärjestys sekä pujotusreikä. Ohjaus voi tehdä kaikkien pistimien profiilin työstökerrat loppuun ennen kuin se aloittaa niiden irrotusleikkaukset.

Suorita alkuperäinen esimerkki repositorion juuresta:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Vasen suorakulmainen pistin alkaa kohdasta X-30 Y0. Oikea viisisivuinen pistin alkaa kohdasta X1 Y0. Kopioi hakemiston `PAIR20` kaikki neljä tiedostoa yhdessä.

Kolmen pistimen esimerkki kirjoittaa viiden tiedoston työn `TRIO20`. Ruudukkoesimerkki sijoittaa yhdeksän suorakulmaista pistintä 32 mm:n jaolla 120 × 100 × 20 mm:n aihioon ja kirjoittaa yksitoista tiedostoa hakemistoon `NINE20`. Kukin pistin alkaa 13 mm keskipisteensä vasemmalta puolelta.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Suoran avoimen katkaisun ajaminen postprosessorilla

Käytä 20 mm:n kylmätyöterästä, Berco Cut 0.25 mm -lankaa ja ehtoa AGIE_QN2. Mallinna säilytettävä solidi yhtenä täyskorkeana prismana. Valitse suora X- tai Y-akselin suuntainen seinän reuna, joka ulottuu suorakulmaisen aihion vastakkaisille sivupinnoille. Valitse kohdassa **Geometry** joko **Left** tai **Right** niin, että leikkausura on hukkapuolella, kun valittu ketju kuljetaan läpi. Poista valinta **Start hole stated**. AgieVision-postprosessori jatkaa nimellisen leikkauksen kumpaakin päätä 4 mm tyhjään tilaan materiaalin ulkopuolelle. Se käyttää kummassakin päässä erillistä kohtisuoraa lähestymistä.

Kiinnitä molemmat syntyvät kappaleet toisistaan riippumatta. Pidä kiinnittimet irti koko langan radasta, 4 mm:n häntäosuuksista ja molemmista 3 mm:n lähestymisistä. Rouhintakerta irrottaa irtopalan ennen kolmea seuraavaa viimeistelykertaa. Pelkkää vastaanotinta käytettäessä irtopala pääsee liikkumaan. Keskitä aihio koneeseen asennettujen X- ja Y-liikepituuksien keskikohtiin. Vahvista kohdassa **Passes** valinnat **Both pieces clamped through all passes** ja **Stock centered in installed XY travel**. Postprosessori tarkistaa materiaalin ulkopuoliset häntäosuudet, lähestymispisteet, työkappaleen alkupisteen ja langan verhokäyrän keskitettyä 350 × 250 mm:n liikealuetta vasten. Se käyttää 20 mm:n rivin rouhintasiirtoa (0.245 mm) lisättynä 0.125 mm:n langan säteellä. Käytä ulosmenon varmuusetäisyyttä, joka on enintään 3.6 mm.

Valitse **Agie Wire EDM (AgieVision)**, aseta **Separation cut length (mm)** nollaksi ja valitse uusi tulostehakemisto. Ohjaus vaihtelee kulkusuuntaa kappaleen poikki peräkkäisillä työstökerroilla. TECCUTin jälkeen 20 mm:n rivin neljän työstökerran siirrot hukkaosaa kohti ovat 0.245, 0.155, 0.140 ja 0.134 mm. Tarkasta muodollinen tarkistus ja piirretyt neljä lastuamiskertaa ennen työstöä.

Suorita kumpi tahansa alkuperäinen esimerkki repositorion juuresta:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Esimerkit valitsevat synteettisen 80 × 60 × 20 mm:n aihion vastakkaiset puolet. Kumpikin kirjoittaa yhden AgieVision-työn, jonka nimi on `LOWER20` tai `UPPER20`. Kummassakin työssä on avattaessa nolla erodointiaskelta eikä irrotusleikkausta. Vasemmassa työssä puoli on `c_left` ja oikeassa työssä `c_right`. Sisäänajopiste `stp1` ja ulosajopiste `stp2` ovat 4 mm aihion vastakkaisten sivupintojen ulkopuolella ja 3 mm viivasta hukkapuolelle. Määritä vastaava TECCUT-rivi ohjauksessa ennen muodollista tarkistusta.

## Pistin DXF-ympyrästä tai -stadionmuodosta

Luo 20 mm:n paksuinen laatikkoaihio, tuo yksi DXF-profiili ja sijoita se aihion yläpintaan. Luo pystysuora **Wire Contour** -pistin, jossa irtoava kappale otetaan talteen. Valitse kohdassa **Geometry** pistimen ääriviivan suljettu ketju. Ketjun on oltava yksi DXF:n `CIRCLE` tai stadionmuoto, jossa on kaksi suoraa viivaa ja kaksi tangentiaalista, puoliympyrän muotoista ja samansäteistä `ARC`-elementtiä. Suorien sivujen on oltava vähintään 6 mm pitkiä. Piirroksen muun geometrian on pysyttävä erillään leikkauksesta.

Generaattori ja lankaa koskevat lait käyttävät monikulmiota, joka ympäröi jokaisen todellisen kaaren enintään 0.000025 mm:n poikkeamalla. AgieVisionin ISO-objektissa on nimelliset kaaret: `G03`-lauseet, joissa kaarten tarkat keskipisteet ovat inkrementaalisina `I`- ja `J`-arvoina. Ohjaus käyttää omaa langan siirtoaan. Asetusskripti on sama kuin mallinnetulla pistimellä.

AgieVision-työllä on seuraavat rajoitukset:

- Stadionmuodon suorat sivut ovat X- tai Y-akselin suuntaisia. Sijoita pujotusreikä suoran sivun ulkopuolelle vähintään 3 mm:n päähän siitä niin, että kyseistä sivua on vähintään 3 mm kohtisuoran sisäänajon kummallakin puolella.
- Ympyrän säde on 6–15 mm. Sijoita pujotusreikä vaaka- tai pystysuoralle säteelle vähintään 3 mm ympyrän ulkopuolelle. ISO-objekti alkaa tästä ympyrän pisteestä, ja siinä on kaksi puoliympyrää. Ohjaus tekee 1 mm:n irrotusosuuden ympyrää pitkin.
- Keskipisteiden, säteen ja kaarten päätepisteiden on oltava viiden desimaalin ISO-ruudukossa.
- Aihiota on oltava vähintään 0.4 mm jokaisen kaaren ääripisteen ulkopuolella, ja koko reiän on oltava aihion sisällä. Piirroksen muiden osien on pysyttävä saman alueen ulkopuolella.

Kaaria sisältävät tyynyaukot, muut aihion korkeudet ja ryhmät hylätään. Aja alkuperäiset esimerkit tietovaraston juuresta, kukin uuteen kohteeseen:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Työssä `RACE20` on R10-stadionmuoto, jota on siirretty ja käännetty 90 astetta ja jonka päätykaarten keskipisteet ovat kohdissa X−6 Y1 ja X10 Y1. Työssä `CIRCLE20` on R10-ympyrä, jonka reikä on kohdassa X−17 Y0. Työssä `NORTH15` on R15-ympyrä, jonka reikä on kohdassa X0 Y22.

## Pistin tangentiaalisten viivojen ja kaarten muodostamasta kuperasta DXF-silmukasta

Myös `LINE`- ja `ARC`-elementtien suljettu DXF-ketju, joka ei ole ympyrä eikä stadionmuoto, voi olla pistin. Valitse ketju kuten stadionmuodolle. Seuraavat ehdot ovat voimassa:

- Jokaisen liitoskohdan on oltava tangentiaalinen ja silmukan kupera: jokainen kaari kääntyy pistimen ympäri vastapäivään enintään 180 astetta. Kaarilla voi olla eri säteet väliltä 0.5–20 mm.
- Silmukassa on vähintään yksi suora sivu ja enintään 128 segmenttiä.
- Vähintään yksi suora sivu on X- tai Y-akselin suuntainen. Sijoita pujotusreikä kyseisen sivun ulkopuolelle vähintään 3 mm:n päähän siitä niin, että kyseistä sivua on vähintään 3 mm kohtisuoran sisäänajon kummallakin puolella. Muut sivut voivat olla vinoja.
- Kaikkien liitoskohtien ja kaarten keskipisteiden on oltava viiden desimaalin ISO-ruudukossa. Postprosessori tarkistaa ruudukon yksiköissä säteen tarkan neliön kunkin kaaren molemmissa päissä ja tangentin suunnan jokaisessa liitoskohdassa.
- Aihiota on oltava vähintään 0.4 mm silmukan jokaisen ääripisteen ulkopuolella, ja koko reiän on oltava aihion sisällä. Piirroksen muiden osien on pysyttävä saman alueen ulkopuolella.

Generaattori ja lankaa koskevat lait käyttävät monikulmiota, jossa on enintään 2,048 (kaksituhatta neljäkymmentäkahdeksan) kärkipistettä ja joka ympäröi jokaisen todellisen kaaren enintään 0.000025 mm:n poikkeamalla. AgieVisionin ISO-objekti säilyttää jokaisen nimellisen päätepisteen ja kaaren keskipisteen. Ohjaus käyttää omaa langan siirtoaan jokaiseen kaareen ja suoraan.

Aja alkuperäiset esimerkit tietovaraston juuresta, kukin uuteen kohteeseen:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Työssä `ROUND20` on neljä nurkkakaarta, joiden säteet ovat vuorotellen 6 ja 4 mm, ja reikä kohdassa X0 Y−21. Työssä `THREEARC` on kolme R5-kaarta, joiden keskuskulmat ovat noin 143.13, 126.87 ja 90 astetta, vino suora sivu ja reikä kohdassa X12 Y−12.

## Tyynyaukko viivojen ja kaarten DXF-ketjusta

`LINE`- ja `ARC`-elementtien suljettu DXF-ketju voi olla yksi tyynyaukko 20 mm:n levyssä. Aukossa voi olla sisäänpäin työntyviä kohtia: levyn osat voivat ulottua aukkoon. Aseta langan puoleksi **Die**, valitse ketju kuten pistimelle, sijoita pujotusreikä aukon sisään ja ota käyttöön **Freed piece captured**. Seuraavat ehdot ovat voimassa:

- Jokainen kaari liittyy viereisiin elementteihin tangentiaalisesti. Vain kaksi suoraa seinää voi kohdata terävässä nurkassa.
- Terävä nurkka, jossa levy työntyy aukkoon, hyväksytään: ohjaus kääntää langan sen ympäri. Levyn terävä sisänurkka ei kelpaa, jos rouhintasiirto (0.245 mm) jättää kärkipisteeseen yli 0.002 mm. Käytä siinä pyöristystä.
- Vastapäivään kiertävässä aukossa vastapäivään kääntyvän kaaren (levyn sisäpyöristyksen) säteen on oltava suurempi kuin rouhintasiirto, 0.245 mm. Ohjaus ei hylkää pienempää kaarta: se jättää kaaren pois jokaiselta työstökerralta, jonka siirto on sädettä suurempi, ja leikkaa terävän nurkan. CamCraft hylkää tällaisen kaaren. Kaikkien kaarten säteet ovat 0.5–20 mm.
- Seinät, jotka eivät ole vierekkäisiä, ovat toisistaan kauempana kuin kaksi rouhintasiirtoa plus pisin rouhintanurkka, noin 1–1.2 mm.
- Vähintään yksi suora seinä on X- tai Y-akselin suuntainen. Sijoita reikä aukon sisäpuolelle vähintään 3 mm:n päähän kyseisestä seinästä niin, että seinää on vähintään 3 mm kohtisuoran sisäänajon kummallakin puolella. Koko 2 mm:n reikä on yli 1 mm:n päässä jokaisesta seinästä, ja suora sisäänajoliike pysyy yli 0.4 mm:n päässä jokaisesta muusta seinästä. CamCraft tekee sisäänajon lähimpään tällaiseen seinään.
- Kaikkien liitoskohtien ja kaarten keskipisteiden on oltava viiden desimaalin ISO-ruudukossa, ja säteiden neliöiden on oltava yhtä suuret kunkin kaaren molemmissa päissä. Ohjaus siirtää sellaisen kaaren keskipistettä, jonka säteet eroavat hieman, eikä piirrä rataa lainkaan, jos ne eroavat enemmän.
- Jätä levyä vähintään 0.4 mm aukon jokaisen seinän ja kaaren ääripisteen sekä aihion reunan väliin. Muu piirroksen geometria ei saa koskettaa aukkoa eikä ulottua sen sisään.

ISO-objektissa nimellinen aukko on lueteltu vastapäivään sisäänajosta alkaen `G01`-, `G02`- ja `G03`-lauseina, joissa on inkrementaaliset `I`/`J`-keskipisteet. Asetusskripti on tyynyn asetus (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Työssä `REENT20` on R2-nurkat, oikeassa seinässä hammas, jossa on kaksi terävää kärkeä, yläseinässä kieleke, jossa on R4-pyöristetty pää, ja reikä kohdassa X0 Y−7. Ohjausohjelmiston offline-kopiossa työ tuotiin nollalla vaiheella, se otti vastaan 20 mm:n TECCUT-rivin ja läpäisi FORMALCHECK-tarkistuksen. Piirros näytti rouhintakerran aukon sisällä, samankeskisen kaaren jokaisessa pyöristyksessä, pyöreän käännöksen jokaisessa hampaan kärjessä ja 1 mm:n irrotusosuuden ennen sisäänajoa.

## Avaa työ Agie-ohjauksessa

Pidä kaikki työhakemiston tiedostot yhdessä. Pistinryhmässä on yksi ISO-objekti jokaista työtä kohti: tuo ne kaikki. Avaa ohjauksen tiedostonhallinnassa **Imp/exp** ja tuo ISO-objekti kohteeseen **ISO Sys**. Tuo sitten SBL kohteeseen **SBL Sys** ja pidä vastaava SBR SBL:n vieressä. Valitse työkappaleluettelossa **New workpiece → Script Files**, valitse tuotu SBL ja vahvista painamalla **OK**.

Valitse juuri luotu kappale. Toistetun tuonnin jälkeen aiemmassa kappaleessa voivat säilyä sen työstövaiheet. Varmista, että uuden työn ISO-geometria ja pujotusreikä vastaavat asetusta. Tarkista, että uudessa työssä näkyy **[0]**. Tässä vaiheessa **FORMALCHECK**-tarkistuksen pitäisi ilmoittaa, että teknologiaa ei ole määritetty.

1. Avaa uudessa työssä **Work Details**. Varmista teräs **0001**, lanka **Berco Cut 0.25**, valitsemasi aihion korkeus (pistimelle **15**, **20**, **40** tai **80 mm**, tyynylle **20 mm**) ja voimassa oleva työlaatu. Pyydetyt **CCB030**-arvot ovat **Ra 0.30**, **Te 1.50** ja **Tkm 1.00**, ja kolme valintaa on pois käytöstä. **CCB035**-laadulla pyydetty Ra on **0.35** ja nopeusvalinta on käytössä. Tarkista ohjauksen näyttämät kaksi valintaa. Ohjaukseen tallennetussa samannimisessä laadussa voi olla eri arvot.
2. Jos jokin näkyvä arvo poikkeaa, valitse pyydetyt arvot tälle työlle toiminnolla **Quality → Define**. Vahvista voimassa olevat asetukset ennen kuin jatkat.
3. Avaa **Technology**, valitse **TECCUT** ja valitse vastaavalla rivillä **Assign**. Tarkasta luodut vaiheet. Rouhintasiirron ja viimeistelysiirtojen on vastattava valitun aihion paksuuden riviä taulukossa [QN2-siirrot aihion paksuuden mukaan](#qn2-offsets-by-stock-thickness), samassa järjestyksessä. Postprosessorin tarkastusyhteenvedossa mainitaan samat neljä siirtoa. **CCB035**-laadulla tarkista sen sijaan teknologian nimi ja viisi siirtoa kohdasta **Pyydä Ra 0.35 µm yhdelle 20 mm:n pistimelle**. Tyynylevy ja avoin katkaisu ovat aina 20 mm paksuja, joten niissä käytetään 20 mm:n riviä. 20 mm:n aihiolla siirrot ovat **0.245, 0.155, 0.140 ja 0.134 mm**.
4. Suorita **FORMALCHECK**. Tarkasta virheet ja varoitukset. Tallenna kappale ja suorita **GRAFICHECK**. Tarkista koneelle asetettu XY-nollapiste ja liikealue, lähestyminen reiästä sekä korjaus: meistin ulkopuolella, tyynyn aukon sisäpuolella. Varmista 1 mm irrotusosuus, viimeistelyjärjestys sekä tuenta meistin tai irtopalan irrotessa. CamCraft ei käske manuaalista taukoa ennen kappaleen irrottavaa lastuamista.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=fi&commit=485ba2026fa8702e87091060be95f53cab10e857) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=fi&commit=485ba2026fa8702e87091060be95f53cab10e857).
