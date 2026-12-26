+++
title = "Moniakselikoneistuksen tarkistukset"
description = "Ulottuma ja liikealue, kallistuksen toleranssi, työkalun ja pitimen törmäys, indeksoinnin kääntöliike sekä se, mikä hylätään ja mistä vain varoitetaan."
weight = 5
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Kaikki, minkä tarkistus merkitsee vaaralliseksi, estää postprosessorin ajon. Alla olevat tarkistukset tehdään moniakselikoneistukselle. Kustakin kerrotaan, mitä se kattaa ja mitä ei.

## Konetarkistus: ulottuma ja liikealue akseleittain

Ennen kuin postprosessori kirjoittaa ohjelman, konetarkistus arvioi jokaisen työvaiheen välimuistiin tallennetut liikkeet kiinnitetyn koneen tiedostoa vasten, yksi virke ongelmaa kohti. Kallistetuista ja kiertoakselin liikkeistä se ilmoittaa:

- liike kallistaa työkalua, mutta kone ei ilmoita kallistavaa kiertoakselia;
- liike käskee kiertoakselin kirjainta, jolle kone ei ilmoita akselia;
- käsketty kulma on kyseisen kiertoakselin liikealueen ulkopuolella (se tulostaa alueen);
- yksinäinen X-akselin ympäri pyörivä kiertoakseli ei yllä asentoon, työkaluakselin perusteella arvioituna;
- karan C-kääntö koneella, jossa ei ole C-akselia, tai sen liikealueen ulkopuolella.

Jos kone ei ilmoita akselille liikealuetta, sitä ei tarkisteta kyseisen akselin osalta ("the unstated-limit law", ilmoittamattoman rajan sääntö). Tarkista konetiedostosi luvut koneen käyttöohjeesta. Jos ongelmien määrä ylittää raportin enimmäismäärän, loput vain lasketaan.

AC-koneella liikealueesta johtuva hylkäys nimeää ohjelman alkuperäisen liikkeen, joten löydät sen työstöradasta.

## Kallistuksen toleranssi

Ulottumasäännöt pitävät työkalua pystysuorana, kun sen kallistus +Z-suunnasta on enintään 1e-9 radiaania (`UPRIGHT_TILT_RAD`). Siksi vain liukulukukohinan verran kallistettu liike (noin 1e-10 astetta, jollaisen kierretty asetus voi tuottaa) arvioidaan pystysuoraksi, eikä se aiheuta aiheetonta pitimen törmäystä. Tätä suurempi todellinen kallistus arvioidaan kallistetun työkalun tarkistustavalla.

## Työkalun varren, pitimen ja kappaleen kiinnitysvälineen törmäys

Kallistetuilla liikkeillä tarkistin vertaa kunkin liikkeen asennossa työkalun vartta ja pidintä lastuamattomaan aihioon ja kappaleeseen sekä kappaleen kiinnitysvälineen vyöhykkeitä työkaluun. Osuma raportoidaan varren osumana (kerran liikettä kohti). 5-akselisten työvaiheiden Shank avoid -toiminto siirtää asennon pois tällaisesta osumasta Max tilt -kartion sisällä ennen kuin osumasta raportoidaan.

Pyörivällä A-akselilla tehtävä Rotary Flow ei enää saa aiheetonta hylkäystä "spindle housing strikes a fixture" (karan runko osuu kappaleen kiinnitysvälineeseen), kun säteittäinen asento ylittää A-akselin linjan päiväntasaajan.

## Toisto koneella, jossa kiertoakseli pyörittää kappaletta

Koneella, jossa kiertoakseli pyörittää kappaletta (esimerkiksi A-työpöytä), simulaation toisto piirtää todellisen kinematiikan. Kappale, aihio ja kappaleen kiinnitys pyörivät ilmoitetun kiertoakselin linjan ympäri. Työkalu pysyy pystyssä. Aiemmat versiot piirsivät työkalun heilahtamaan oman kärkensä ympäri. Tämä on vain näyttöön liittyvä muutos: mikään tarkistus ei lue sitä. Myös jäljitetty aihio, jonka toisto näyttää pelkän aihiolaatikon tilalla, pyörii kappaleen mukana, joten laatikko, kappale ja jäljitetty lastuttu aihio pysyvät samassa koordinaatistossa sen sijaan, että aihio jäisi paikalleen kappaleen pyöriessä.

## Toisto kallistuvapäisellä koneella

Kallistuvapäisellä koneella, jossa yksi kiertoakseli kantaa toista, postprosessori kirjoittaa ja liikealueen tarkistus arvioi ne nivelkulmat, jotka kallistusketju ratkaisee. Simulaation uudelleentoisto lukee saman ratkaisun: kiertoakselin kaista ja liikeosuuksien ajat käyttävät nivelkulmia, ja toistosäätimien lukema ilmoittaa nämä kulmat, ei liikevirran A- ja B-kirjaimia. Kone, jossa ei ole kallistusketjua, toimii ennallaan. Tämä koskee vain näyttöä ja aika-arviota; postatut sanat eivät muutu.

<a id="index-swing"></a>

## Indeksoinnin kääntöliike

Ennen kuin kappaletta pyörittävä kiertoakseli (A- tai B-työpöytä) indeksoi, postprosessori tekee työkalun vetäytymisen koneen turvalliseen Z-korkeuteen. Sitten postprosessorin portti tarkistaa, että työkalun kärki on tällä korkeudella 5 mm:n marginaalilla vapaana siitä säteestä, jonka kiertoakselin mukana pyörivät aihio, kappaleet ja kappaleen kiinnitys pyyhkäisevät kiertoakselin linjan ympäri. Liian pieni varmuusetäisyys estää postprosessorin ajon, ja hylkäysviesti nimeää asian.

- Se tarvitsee konetiedostoon kiertoakselin `nose_to_axis`-arvon (etäisyys karan nenästä keskiviivaan turvallisessa Z-korkeudessa). Ilmoittamaton tai virheellinen arvo johtaa hylkäykseen, koska portti ei voi osoittaa, että kääntö mahtuu tapahtumaan vapaasti.
- Se mittaa pyyhkäisyn asetuksen kääntöpisteestä: se on kiertoakselin linjan piste (kahdella kappaletta pyörittävällä kiertoakselilla piste, jossa niiden linjat kohtaavat). Asetus ilmoittaa, missä sen WCS-alkupiste on tähän kääntöpisteeseen nähden: WCS-alkupiste miinus kääntöpiste, millimetreinä dokumentin akselien suunnassa. `[0, 0, 0]` ilmoittaa, että alkupiste on kääntöpisteessä.
  - **Asetussivulla.** Napsauta asetuksen riviä **Machine**. Kiertoakselin keskiviivan rivien alla kohdassa **WCS origin from the rotary pivot** näkyy `not stated`, kunnes asetus ilmoittaa arvon. Valitse **This setup states its WCS origin from the rotary pivot**: arvo on aluksi X 0, Y 0, Z 0 (alkupiste on kääntökeskipisteessä), ja sivu kertoo tämän. Kirjoita kenttiin muu X, Y tai Z dokumentin yksikössä. Jokainen muutos on yksi kumoamisvaihe, ja valintaruudun tyhjentäminen poistaa arvon. Kenttä hylkää tekstin, joka ei ole äärellinen luku, sekä arvon, joka on yli 100000 mm, ja kertoo syyn; arvo pysyy ennallaan.
  - **MCP:n kautta.** `set_setup_wcs_from_pivot` ottaa arvon `[x, y, z]`, ja `null` poistaa arvon. Koordinaatti, joka ei ole äärellinen tai on yli 100000 mm, sekä kutsu, joka ei muuta mitään, hylätään. `get_rotary_stack` lukee arvon takaisin nimellä `stated_wcs_from_pivot`.

  Pyyhkäisytilan tarkistus kiinnityspintaa ja kiinteitä kappaleen kiinnitysvälineitä vastaan (alla) käyttää samaa kääntökeskipistettä. Postprosessori hylkää asetuksen, joka ei ilmoita mitään (`rotary pivot not stated`): WCS-alkupisteen suhteen tehty laskenta voi antaa liian suuren tai liian pienen arvon, kun työkappaleen nollapiste on aihion yläpinnalla tai levyllä.
- Se arvioi vaakasuoran kiertoakselin linjan (A X:n ympäri, B Y:n ympäri). Pystysuora linja (C) säilyttää kaikki korkeudet. Kalteva linja hylätään, ja viesti mainitsee sen nimeltä.
- Se ei koske kiertoakselia, joka kantaa työstöpäätä (kallistuva pää).

Tarkistus vertaa myös kiertyvän kokonaisuuden pyyhkäisytilaa kiertoakselin kiinnityspintaan ja kiinteisiin kappaleen kiinnitysvälineisiin. Koneen `axis_to_table` ilmoittaa etäisyyden kiertoakselin keskiviivasta sen kiinnityspintaan. Törmäys saa postprosessorin hylkäämään ohjelman. Jos kiinnityspinnan korkeutta ei ole ilmoitettu tai on kiinteitä teräsrakenteita, joita sädetarkistus ei pysty arvioimaan, tulokseksi tulee nimetty "not judged" (ei arvioitu). Tarkista nämä varmuusetäisyydet itse; "not judged" ei tarkoita, että turvallisuustarkistus olisi läpäisty.

## Hylätty tai vain varoitus

| Työstöehto | Tulos |
|---|---|
| Kallistus koneella, jossa ei ole kallistavaa kiertoakselia | Konetarkistus ja postprosessori hylkäävät |
| Kiertoakselin kulma koneen liikealueen ulkopuolella | Hylätään |
| Kallistus valitun postprosessorin tukemien indeksoitujen tai samanaikaisten tilojen ulkopuolella | Postprosessori hylkää; laskettu varoitus estää postprosessoinnin (postprosessori ei tuota ohjelmaa) |
| Indeksointikäännön varmuusetäisyys liian pieni, tai `nose_to_axis` ilmoittamatta | Hylätään, ja viesti nimeää kohteen |
| Työkalun varsi tai työkalunpidin kappaleen tai aihion sisällä | Varoitus, joka estää postprosessorin ajon |
| Aihion simulointi asemoidulle ohjelmalle | "Not judged" (ei arvioitu), ja viesti nimeää kohteen: pylväsmoottori (column engine) ei pysty arvioimaan kallistettua työkalua, joten tarkistuksen läpäisyä ei väitetä |
| Pyyhkäisytila ilmoitettua kiinnityspintaa tai sellaista kiinteää kappaleen kiinnitysvälinettä vastaan, jonka tarkistus pystyy arvioimaan | Törmäys saa postprosessorin hylkäämään ohjelman; tuntematon geometria antaa tuloksen "not judged" (ei arvioitu) |
| Ilmoitettu karan runko kappaleen kiinnitysvälineen geometriaa vastaan | Havaittu törmäys estää postprosessorin ajon |
| Kara tai koneen koko runko kappaletta ja aihiota vastaan | Karan ja kiinnitysvälineen välinen tarkistus ei tarkista tätä |

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
