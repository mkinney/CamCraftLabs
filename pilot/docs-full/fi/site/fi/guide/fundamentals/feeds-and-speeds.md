+++
title = "Syöttöarvot ja pyörimisnopeudet"
description = "Lastuamisnopeus, hammassyöttö, työkalun kosketus ja lastun oheneminen sekä se, mihin CamCraft tallentaa ne ja miten se rajoittaa niitä."
weight = 1
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Syöttöarvo ja pyörimisnopeus ovat ne kaksi lukua, jotka ratkaisevat, onko lastuaminen nopeaa ja puhdasta ja kestetäänkö se: kuinka nopeasti työkalu pyörii ja kuinka nopeasti se liikkuu.

## Periaatteet

**Surface speed** kertoo, kuinka nopeasti leikkuusärmä kulkee materiaalin läpi työkalun ulkohalkaisijalla. Se riippuu työkappaleen materiaalista ja työkalun materiaalista, ei työkalun koosta. **Hammaskohtainen lastu** (syöttö hammasta kohti, `fz`) on se materiaalimäärä, jonka kukin lastu-ura ottaa kierrosta kohti. Liian pieni arvo saa särmän hankaamaan lastuamisen sijaan ja kuluttaa sitä; liian suuri ylikuormittaa sen.

Kaksi kaavaa, joilla nämä muunnetaan koneen asetuksiksi:

- karan pyörimisnopeus: `n = Vc x 1000 / (pi x D)`, jossa `Vc` on yksikössä m/min, `D` yksikössä mm ja `n` yksikössä rpm (tuumayksiköissä `n = Vc x 12 / (pi x D)`, jossa `Vc` on jalkoina minuutissa ja `D` tuumina);
- syöttönopeus: `vf = fz x z x n`, jossa `z` on lastu-urien lukumäärä.

**Työkalun kosketus.** Säteittäinen kosketus (`ae`, sivuttaissiirto) kertoo, kuinka suuri osa halkaisijasta on sivusuunnassa lastuamassa; aksiaalinen kosketus (`ap`, lastuamissyvyys) kertoo, kuinka syvällä työkalu on. Suuri aksiaalinen syvyys yhdessä pienen säteittäisen kosketuksen kanssa on tavallinen tapa hyödyntää koko kierukkauran pituus.

**Lastun oheneminen.** Kun säteittäinen kosketus on alle puolet halkaisijasta, kukin lastu-ura poistuu lastuamisesta ennen kuin se on ottanut täysipaksuisen lastun. Todellinen lastu on ohuempi kuin `fz`. Suorakulmaisen olakkeen lastuamisessa suhde on `2 x sqrt(r - r^2)`, jossa `r = ae / D`. Jotta aiottu lastun paksuus säilyy pienillä sivuttaissiirroilla, suurenna ohjelmoitua syöttöarvoa tämän suhteen käänteisluvulla. Korjauksella on raja: hyvin pienillä sivuttaissiirroilla kerroin karkaa hyvin suureksi, joten sitä rajoitetaan.

**Sisäänpiston ja rampin syötöt.** Sisäänpisto kuormittaa työkalua aksiaalisesti, missä varsijyrsin on heikoimmillaan ja lastut eivät pääse poistumaan, joten sisäänpiston syöttö on paljon lastuamissyöttöä pienempi. Ramppi- tai kierukkasisäänajo jakaa laskeutumisen pidemmälle radalle.

**Lastuamisen tulkinta.** Tasainen ja vakaa ääni on oikea. Kirskunta tai värinä tarkoittaa, että nopeus tai työkalun kosketus on väärä. Lastujen pitäisi irrota siisteinä, tasavärisinä kiehkuroina. Siniset tai tummat lastut teräksessä tai sulaneet, hitsautuneet lastut alumiinissa tarkoittavat, että lämpöä syntyy liikaa syöttöön nähden. Nämä ovat vihjeitä ensimmäisiä lastuamisia varten, eivät lukuarvoja.

**Vähemmän jäykkä kone** tarvitsee pienemmän työkalun kosketuksen ja pienemmän syötön ennen kuin se tarvitsee pienemmän nopeuden. Säteittäisen kosketuksen pienentäminen on yleensä ensimmäinen muutos.

## Mitä CamCraft tekee

Työvaiheen **Feeds**-välilehdellä:

- **Spindle speed** näytetään ja sitä voi muokata kierroksina minuutissa (rpm) tai lastuamisnopeutena työkalun halkaisijan avulla: m/min millimetridokumentissa, pintajalkoina minuutissa (SFM) tuumadokumentissa. Nopeus tallennetaan työkaluun.
- **Feed** ja **Plunge feed** ovat työvaiheessa erillisiä lukuja.
- **Climb milling** on valintaruutu (katso [Työkaluradan strategia](@/guide/fundamentals/toolpath-strategy.md)).
- **Cutting data**-ryhmässä ovat dokumentin työkappaleen materiaali, työkalun terämateriaali (HSS tai kovametalli) ja lastu-urien määrä. Kun kaikki kolme on ilmoitettu, **Suggested** näyttää yllä olevista kaavoista lasketut aloitusarvot kierrosluvulle (rpm) ja syötölle. Mikään ei muutu, ennen kuin napsautat **Apply suggestion**, ja käyttöönotto on yksi vaihe, jonka voi kumota.
- `camcraft-tools speeds` hylkää työkalun halkaisijan, joka on nolla, negatiivinen, ei äärellinen tai suurempi kuin 1000 mm, sekä halkaisijan, joka on niin pieni, että karan pyörimisnopeus tai syöttö aiheuttaa ylivuodon. Silloin se ei tulosta mitään lukua. Hylkäysilmoituksessa mainitaan työkalun materiaali ja halkaisija. Komento hyväksyy halkaisijan, joka on suurempi kuin 0 ja enintään 1000 mm. Myös työkalukirjaston **Suggest feeds and speeds** hylkää halkaisijan, joka ei ole nollaa suurempi.
- Ehdotuksen luvut ovat peräisin pienestä sisäänrakennetusta työkappalemateriaalien ryhmien taulukosta, johon kuuluu metalleja, muoveja ja yläjyrsimen puupohjaisia materiaaleja varovaisine aloitusarvoineen. Ne ovat lähtökohta, eivät raja. Ehdotus pysyy asetuksen koneen kararajan sisällä. Jos konetta ei ole liitetty, se pysyy oletuskonetiedoston rajan sisällä. Postprosessori tarkistaa asetuksen juuri tätä tiedostoa vasten, joten ehdotettu kierrosluku läpäisee postprosessoinnin. Huomautuksissa kerrotaan tällöin näin ("no machine is mounted on this setup: the post checks it against the default machine file" (tähän asetukseen ei ole liitetty konetta: postprosessori tarkistaa sen oletuskonetiedostoa vasten)). Taulukko ei kata kaikkia työkalutyyppejä: kun se ei voi antaa ehdotusta, se sanoo sen ja mainitsee työkalutyypin nimeltä.
- Lastun ohenemisen korjausta käytetään vain, kun työvaihe ilmoittaa optimaalisen työkalun kosketuskuorman. Adaptiivinen rouhinta ilmoittaa sen.
- Sorvin työkaluille voi ilmoittaa vakiolastuamisnopeuden ja syötön kierrosta kohti; postprosessori kirjoittaa tällöin vakiolastuamisnopeuden ja enimmäiskierrosluvun rajoituksen.

**CamCraftin valvomat rajat.** Ehdotus rajataan liitetyn koneen ilmoitetulle karan kierroslukualueelle ja syöttökattoon, ja jokainen rajaus mainitaan ehdotuksessa. Tästä riippumatta ohjelman tarkistusportti kieltäytyy postprosessoimasta työvaihetta, jonka työkalu pyörii koneen ilmoitettua kierroslukua (rpm) nopeammin tai hitaammin, sekä työvaihetta, jonka arvioitu karan teho ylittää koneen ilmoitetun tehon (vain kun kone, materiaali, lastu-urat ja työkalun kosketus on kaikki ilmoitettu; CamCraft ei väitä mitään ilmoittamattoman luvun perusteella).

Asetukselle, joka pyörittää työkappaletta, voi ilmoittaa myös **kappaleen kiinnityksen kierroslukurajan (rpm)** (istukan tai kiinnitysholkin luokitus). Vakiolastuamisnopeudella kierroslukukatoksi tulee pienin koneen, työkalun ja kappaleen kiinnityksen rajoista. Vakiokierrosluvulla rajan ylittävä työvaihe hylätään ja sen nimi mainitaan ilmoituksessa, eikä kierroslukua rajoiteta, koska lastuaminen suunniteltiin tuolle nopeudelle. Tämä koskee myös jyrsinkoneella tehtävää sorvausta, jossa kappale on karassa; se edellyttää kiinnitysholkin luokitusta. Tavallisessa jyrsinnässä työkappale ei pyöri. Katso [Asetukset](@/guide/set-up/setups.md) ja [Kappaleen kiinnitys](@/guide/set-up/workholding.md).

CamCraft ei mittaa ääntä eikä lastun väriä eikä mallinna koneen jäykkyyttä. Vasta ensimmäinen lastuaminen osoittaa, ovatko luvut sopivat.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
