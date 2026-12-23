+++
title = "Indeksoitu koneistus: 3+1 ja 3+2"
description = "Käännä kiertoakseli kiinteään kulmaan ja lastua sitten tavallisilla 3-akselisilla työvaiheilla."
weight = 2
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Indeksoidussa koneistuksessa kiertoakselit pysyvät paikallaan työkalun lastutessa. Työkalu tai kappale pidetään yhdessä asennossa koko työvaiheen ajan, joten itse lastuaminen on tavallista 3-akselista työtä. Käytä sitä yhden kappaleen usean pinnan koneistamiseen yhdessä asetuksessa, vinon pinnan tavoittamiseen ja lyhyempien työkalujen käyttämiseen syvissä piirteissä.

CamCraftissa on molemmille tyypeille yksi säädin: tasotyövaiheen ryhmä **Tilted plane (3+2)**. Se ei ole erillinen koneen tila.

## Käyttöönotto

1. Ota käyttöön konetiedosto, jossa on tarvitsemasi kiertoakseli (katso [toimitettujen luettelo](@/guide/multi-axis/_index.md)).
2. Lisää tasotyövaihe. Kallistuksen hyväksyvät Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer ja Circular. Poraus, 3D- ja moniakselikoneistuksen työvaiheet, sorvaus, Trochoidal Slot, Probe ja Plasma eivät sisällä kallistusta.
3. Valitse sen ominaisuuksista **Tilted plane (3+2)**. Aseta **Tool axis A** ja **Tool axis B** (asteina) sekä **Plane origin** -kentän X, Y ja Z (piste, johon lastuamistaso on ankkuroitu, maailmankoordinaatiston millimetreinä). Komentoa luotaessa A on rajoitettu välille -90..90 ja B välille -180..180; kaikki muu hylätään. C jätetään koneen päätettäväksi.
4. Työvaiheen jokainen liike pitää tämän yhden asennon. Työvaiheen valinnat, siirrot ja rajoituskäyrät luetaan kallistetussa tasossa, tason omien X- ja Y-akselien mukaan.

Jokaisella työvaiheella on oma kallistuksensa, joten yhdessä asetuksessa voi olla useita indeksointeja: aseta kullekin työvaiheelle eri kallistus. Kallistuksen muuttaminen on tavallinen parametrin muokkaus, jonka voi kumota.

**3+1** on kallistus, jossa A on asetettu ja B on nolla koneessa, jossa on yksi A-työpöytä (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** asettaa sekä A:n että B:n koneessa, jossa on kaksi kiertoakselia (`tilthead.mch`).

## Nollapisteen siirto kussakin indeksoinnissa

Koneessa, jossa on työpöydän kiertoakseli, nollapisteen siirto sijoitetaan asetuksen koordinaatistoon, ja indeksoiva postprosessori kääntää työpöytää kiertoakselin keskilinjan ympäri. `tormach.cps` ja `haas.cps` kirjoittavat kallistetun ratansa indeksoituun koordinaatistoon, joten nollapisteen siirron Y0:n ja Z0:n on oltava A-akselin keskilinjalla; kumpikin ilmoittaa tämän huomautuksessa ensimmäisen indeksoinnin kohdalla. Indeksoinnin heilahdustarkistus tekee saman oletuksen: WCS:n alkupiste on kiertoakselin linjalla. Asetus, jonka WCS:n alkupiste on muualla (ensimmäinen puoli, jonka työkappaleen nollapiste on aihion yläpinnalla), ilmoittaa, kuinka kaukana alkupiste on kääntökeskiöstä, ja tarkistus mittaa siitä ([Indeksoinnin heilahdus](@/guide/multi-axis/checks.md#index-swing)).

Se, miten indeksointi kirjoitetaan ohjelmaan, riippuu postprosessorista:

- `tormach.cps` kirjoittaa A-akselin yksinään muodossa `G0 A..` osion alussa sen jälkeen, kun on tehty vetäytyminen koneen turvalliseen Z-korkeuteen. Indeksoidulla pinnalla se ei kirjoita A-sanaa lastuavaan liikkeeseen. Se hylkää B- tai C-kallistuksen, ilmoitetun liikealueen ylittävän A-arvon, kaaren kallistettuna (kallistettu rata koostuu jänteistä), muun A-akselia kääntävän liikkeen kuin suoran `G0` / `G1` -liikkeen sekä kallistuksen koneella, jossa ei ole X:n ympäri kiertyvää A-akselia. Työvaiheen sisällä kääntyvä A kirjoitetaan tilassa `G93` (katso [Jatkuva 4-akselinen työstö](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` kirjoittaa A-akselin samalla tavalla: ensin `G53 G0 Z` koneen turvalliseen Z-korkeuteen ja sitten `G0 A..` yksinään, osion alussa. Kun kiertoakselin jarrukoodien valinta **Use rotary brake codes** on käytössä, se kirjoittaa ennen liikettä koodin `M11` ja sen jälkeen koodin `M10`. Se kääntää A-akselin takaisin asentoon 0 ohjelman lopussa. Se hylkää B- tai C-kallistuksen, ilmoitetun liikealueen ylittävän A-arvon, sellaisen kaaren, kiinteän työkierron tai kosketusjärjestelmän liikkeen, joka tehdään indeksoidulla A-akselilla tai joka kääntää A-akselia, työvaiheen sisällä kääntyvän A-akselin koneella, jolle ei ole ilmoitettu A-akselin nopeutta, sekä kallistuksen koneella, jossa ei ole X:n ympäri kiertyvää A-akselia. Työvaiheen sisällä kääntyvä A kirjoitetaan tilassa `G93` (katso [Jatkuva 4-akselinen työstö](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` ja `doosan-dnm.cps` aktivoivat koodin `G43.4` ja kirjoittavat kulmat, kun `machine.rtcp` on tosi (katso [Koneet, kinematiikka ja TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` tukee indeksoitua AC-akselista työpöytä–työpöytä-työstöä, kun kääntökeskiöiden tiedot on mitattu. Se hylkää kiertoakselien samanaikaisen liikkeen. Käytä esimerkkikehtoa vasta, kun olet korvannut sen keksityt mitat mitatuilla arvoilla.
- Muut postprosessorit hylkäävät kallistuksen.

## DXF 3+2-asetuksessa

Kun toinen asetus saa aihion mallista ja kääntää sitä kappaleen kohdistuksella (esimerkiksi A -90), aihion vanha yläpinta on pystyssä sivulla. Kun `import_dxf` tuo profiilin tähän asetukseen, se asettaa profiilin asetuksen omalle ylätasolle: korkeus on käännetyn aihion suurin Z asetuksen koordinaatistossa, eli se aihion yläpinta, jonka `get_job` näyttää. Tason on oltava asetuksen koordinaatistossa vaakasuora, joten kääntö voi tapahtua vain Z:n ympäri. XY-alkupiste ja kääntö Z:n ympäri ovat samat kuin aihiolla ennen kohdistusta, joten kohdistus ei siirrä profiilia. Mallista saatu aihio, joka on kallellaan ilman kallistuksen selittävää kohdistusta, sekä aihio, jolla ei ole äärellistä yläpintaa, hylätään, ja ilmoituksessa mainitaan kohde nimeltä. `import_svg`, `insert_text` ja `insert_outline_text` ilmoittavat saman syyn, kun aihiolla ei ole tasaista yläpintaa. Pystyssä olevalla aihiolla ja jokaisessa tavallisessa 3-akselisessa asetuksessa tuodun sisällön sijoittelu säilyy ennallaan.

## Mitä tarkistetaan

- Koneen tarkistus postprosessoria ajettaessa: kallistus koneella, jolle ei ole ilmoitettu kallistavaa kiertoakselia, kiertoakselin liikealueen ulkopuolinen kulma sekä asento, johon koneen ainoa kiertoakseli ei yllä, ilmoitetaan kukin nimeltä, ja ne estävät postprosessorin ajon.
- Ohjauksessa tehtävä terän sädekorjaus ei toimi kallistetussa 2D Contour -ääriviivatyövaiheessa: valitse **In computer**.
- Työkalun varsi ja työkalunpidin suhteessa kappaleeseen ja kappaleen kiinnitysvälineisiin kallistettujen liikkeiden aikana.
- Indeksoinnin heilahdus: katso [Tarkistukset](@/guide/multi-axis/checks.md).

![Vaarallinen CamCraftin indeksoidun tasojyrsinnän esimerkki, jossa näkyy ylileikkausvaroituksia suorakulmaisen työkappaleen päällä](../../../images/guide/op-indexed-3plus2.png)

**Vaarallinen esimerkki. Älä aja postprosessorilla äläkä koneista.** Kuvakaappaus näyttää kohteen `Indexed Face1` aiemman radan tiedostossa `examples/guide-multiaxis.camproj`. Siinä näkyy **30 ylileikkausvaroitusta** kohdissa, joissa terä tunkeutuu suojattuun viimeistelypintaan, ja **1 varoitus liian matalasta ensimmäisestä siirtoliikkeestä**. Työkalunvaihdon jälkeen ensimmäinen siirtoliike voi kulkea aihion minkä tahansa kohdan yli. Kuvakaappauksessa korkein kulma on kallistettua työkaluakselia pitkin mitattuna 11.114 mm:n päässä tason alkupisteestä, ja varmuusetäisyyden korkeus on samaa akselia pitkin vain 10 mm.

Tallennetussa työvaiheessa varmuusetäisyyden korkeus on nyt 34 mm ja Top Z 30 mm, ja lastuamissyvyys on 1.5 mm. Työvaiheen korkeuksien vertailutasosta mitattuna aihion korkein kulma on 31.114 mm:n korkeudella. Ensimmäinen lastu poistaa aihiosta enintään 1.114 mm, ja varmuusetäisyyden korkeus on tämän kulman yläpuolella. Uudelleen luodussa radassa on edelleen **51 ylileikkausvaroitusta** kohdissa, joissa se kulkee suojatun viimeistelypinnan poikki. Postprosessori hylkää projektin niin kauan kuin nämä varoitukset ovat voimassa.

Aseta koneistusta varten tehtävässä asetuksessa varmuusetäisyyden korkeus aihion ja kaikkien kappaleen kiinnitysvälineiden yläpuolelle. Kohdista kallistettu taso ja sen alkupiste aiottuun pintaan ja korjaa sitten lastuamissyvyys ja lastuamisalueen raja niin, että terä ei osu suojattuun valmiiseen malliin. Luo työstörata uudelleen ja varmista ennen postprosessorin ajoa tai koneistusta, ettei ylileikkaus- tai törmäysvaroituksia ole. Kallistetussa asennossa ajettava ohjelma, jonka aihion simulointi ilmoittaa tilaan "not judged" (ei arvioitu), ei ole läpäissyt turvallisuustarkistusta. Katso [Tarkistukset](@/guide/multi-axis/checks.md).

## Ohje: kolmelta sivulta työstettävä aihiopala, 3+1

Koneella, jossa on A-työpöytä (esimerkiksi Tormach microARC 4 -tiedosto).

1. Kiinnitä aihiopala kiertoakselille ja aseta työkappaleen nollapiste kiertoakselin keskilinjalle.
2. Op 1: 2D Pocket -taskutyövaihe tai Face yläpinnalle, ei kallistusta (A0).
3. Op 2: kopioi se, valitse **Tilted plane (3+2)**, A = 90, B = 0, ja aseta tason alkupiste (Plane origin) kyseisen pinnan pisteeseen.
4. Op 3: sama, mutta A = -90.
5. Suorita jokainen työvaihe ja aja sitten postprosessori.

Työpöydällä, jossa on vain yksi A-akseli, tämä kallistetun tason säädin yltää A-kulmiin -90–90 astetta. Jos haluat päästä vastakkaiselle pinnalle, käytä toista asetusta, jossa kappaleen kohdistuksena on **Flip over X**. Käytä tässä kohdistetussa asetuksessa tasotyövaiheita ilman kallistettua tasoa; asetuksen kohdistuksen yhdistäminen kallistettuun tasoon hylätään.

## Ohje: vino reikä, 3+2

CamCraftin Drill-työvaiheessa ei ole kallistusta, joten pystysuorasta poikkeava reikä lastutaan ympyränä: lisää koneella, jossa on kallistuva pää, **Circular**-työvaihe (ympyrätasku, jonka keskipiste ja säde ilmoitetaan), valitse **Tilted plane (3+2)**, aseta A ja B niin, että työkaluakseli on reiän suuntainen, aseta tason alkupiste (Plane origin) reiän sisäänajopisteeseen ja aseta syvyys. Poraustyökiertoa kulmassa ei ole toteutettu.

## Ei toteutettu

- Kallistetut poraustyökierrot.
- Kallistetun ohjelman arviointi aihion simuloinnissa: kallistetussa asennossa ajettava ohjelma ilmoitetaan nimeltä tilaan "not judged" (ei arvioitu) sen sijaan, että se arvioitaisiin ikään kuin työkalu olisi pystysuorassa. Edellä mainitut ulottuman ja työkalun varren tarkistukset tehdään silti.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
