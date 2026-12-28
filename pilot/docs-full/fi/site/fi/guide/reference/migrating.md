+++
title = "Siirtyminen toisesta CAM-järjestelmästä"
description = "Mitä voit tuoda CamCraftiin nykyisestä CAM-järjestelmästäsi, miten tuot sen ja mitä teet uudelleen."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

CamCraft lukee omia tiedostomuotojaan ja neutraaleja muotoja. Se ei lue minkään muun CAM-järjestelmän työkalukirjastotiedostoja, projektitiedostoja eikä postprosessoreita, eikä mikään tässä ohjeessa edellytä sitä. Siirrät kappaleen ja työkaluluettelon tavallisissa tiedostomuodoissa, ja loput luot uudelleen. Tämä sivu käy sen läpi, työkalut ensin.

## Päivitys versioon 0.26.0

CamCraft 0.26.0 tallentaa projektimuodossa **78**. Se avaa tuetut vanhemmat projektit ja muuntaa ne latauksen yhteydessä. Vanhemmat versiot, myös 0.25.0, eivät avaa versiolla 0.26.0 tallennettua projektia. Säilytä vanhempi kopio, jos joku toinen tarvitsee vielä vanhempaa versiota. Tähän tiedostomuodon muutokseen sisältyvät jäysteenpoiston jänteen leveyden merkitys, asetusten luontijärjestys ja tallennetut työkaluvaraukset.

Generoi jokainen **kappaleen katkaisu** -työvaihe uudelleen ennen kuin ajat vanhemman projektin postprosessorin läpi. Leikkausura on nyt kokonaan katkaisutason tangon puoleisella puolella; aiemmin välimuistiin tallennettua rataa ei voi ajaa postprosessorin läpi ennen kuin se on generoitu uudelleen.

Myöhemmät julkaisut muuttivat projektimuotoa uudelleen. Julkaisutiedoissa luetellaan jokainen muutos, ja vanhempi CamCraft ei avaa uudempaa projektia.

Kun **STEP**-tiedostossa ei ole pituusyksikköä, työpöytäsovellus kysyy, onko malli piirretty **millimetreinä** vai **tuumina**. Valitse tarkoitettu yksikkö; Cancel-painike ei tuo mitään. CamCraft ei enää oleta yksiköksi millimetriä. MCP- ja komentosarjatuonneissa on ilmoitettava `units` (`"mm"` tai `"in"`). Katso nykyiset yksikkösäännöt sekä työkalunpitimien ja kappaleen kiinnitysvälineiden rajoitukset sivulta [Yksiköt ja koordinaatit](@/guide/reference/units-and-coordinates.md#imported-models).

## Työkalut

Reitti on tämä: vie työkaluluettelo nykyisestä CAM-järjestelmästäsi neutraalissa muodossa (useimmat järjestelmät voivat kirjoittaa CSV- tai taulukkolaskentamuotoisen työkaluluettelon), yhdistä sen sarakkeet CamCraftin työkalukenttiin, kirjoita CamCraftin työkalukirjastotiedosto ja tuo se.

Tormach PathPilot -työkalutaulukko (`.csv`) tai Hurco WinMax -taulukko (`.TCM`) ei tarvitse tällaista tiedostoa: CamCraft tuo sen suoraan. Katso [Koneen työkalutaulukot](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Työkalukirjastotiedosto

Työkalukirjasto on JSON-tiedosto CamCraftin omassa `camcraft-tools`-muodossa, versio 1. Sovellus ehdottaa tiedostopäätettä `.camtools`; myös `.json`-päätteinen nimi kelpaa. Se näyttää tältä:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- Kentän `format` on oltava täsmälleen kuten esitetty. `version` on tässä yksinkertaisessa muodossa 1; CamCraft lukee versiot 1–11 (työkalu, jolle on ilmoitettu `max_chip_load`, tekee tiedostosta version 11). `units` on valinnainen, ja jos se on mukana, sen on oltava `"mm"`: kaikki tiedoston pituudet ovat millimetreinä riippumatta siitä, mitä yksiköitä sovellus näyttää. Muunna tuumamittaiset työkalukortit millimetreiksi ennen tiedoston kirjoittamista.
- Jokaisella työkalulla on oltava yksilöllinen `name`, joka ei ole tyhjä. Toistuva nimi, puuttuva määrittely tai määrittely, joka ei läpäise CamCraftin järkevyystarkistusta, johtaa koko tiedoston hylkäämiseen, ja ilmoituksessa mainitaan virheellinen kohde nimeltä; mitään ei tuoda puolittain.
- Myös pelkkä `{name, definition}`-objektien luettelo ilman ulompaa kehysrakennetta hyväksytään.

Työkalun `definition` sisältää nämä kentät. Jokainen kenttä on pakollinen, ellei sitä ole merkitty valinnaiseksi; käytä arvoa `0`, kun kenttä ei koske kyseistä työkalutyyppiä:

| Kenttä | Merkitys |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, sorvaustyypit `turning`, `groove`, `thread` ja `form` sekä muita; jos tyyppiä ei ole lueteltu tässä, kopioi sana kyseisen tyypin työkalun vientitiedostosta (katso alla). |
| `diameter` | Lastuava halkaisija, mm. On oltava suurempi kuin 0 ja enintään 500. |
| `corner_r` | Kulman pyöristyssäde, mm. Tasapäisellä varsijyrsimellä `0`; enintään puolet halkaisijasta. |
| `tip_angle` | Kärjen kokonaiskulma asteina, porat käyttävät tätä (esimerkiksi `118`). Valinnainen, oletusarvo `0`. |
| `pitch` | Kierteen nousu, mm kierrosta kohti, kierretapit käyttävät tätä. Valinnainen, oletusarvo `0`. |
| `flute_len` | Lastuavien kierukkaurien pituus, mm. |
| `shank_d`, `shank_len` | Työkalun varren halkaisija ja pituus, mm. |
| `holder_d`, `holder_len` | Työkalunpitimen lieriön halkaisija ja pituus, mm: yksinkertainen pidinkappale, jota törmäystarkistukset käyttävät. |
| `material_group` | Tekstimerkintä materiaalista, jolle ehdotetut lastuamisarvot on tarkoitettu. |
| `rpm`, `feed` | Ehdotettu karan pyörimisnopeus (rpm) ja syöttö (mm/min). |

Valinnaisia kenttiä ovat muun muassa `flutes` (lastuavien särmien määrä, jota hammaskohtaisen syötön ehdotus käyttää) ja `number` (ohjauksen työkalun numero; ilman sitä postprosessori antaa työkalulle numeroksi sen sijainnin luettelossa).

Nopein tapa nähdä tarvitsemasi tyypin kaikki kentät on lisätä sovelluksessa yksi sellainen työkalu, suorittaa **Export library...** sivulla **Tool library** ja avata tiedosto; vientitiedosto on sisennetysti muotoiltua JSONia, jota voit lukea ja muokata käsin.

### Esimerkki: CSV-tiedostosta `camcraft-tools`-muotoon

Oletetaan, että työkaluluettelosi vientitiedosto näyttää tältä (pituudet millimetreinä; sarakkeiden nimet ovat mitä järjestelmäsi kirjoittaakin, yhdistät ne vain kerran):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Vastaava CamCraft-tiedosto sisältää samat kolme työkalua:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Huomaa, mitä muunnoksessa piti päättää. Sarakkeesta `stick_out` tuli `shank_len`; työkalunpitimen kokoa ei ole CSV-tiedostossa, joten komentosarja lisää yhden oletuspidinlieriön (tässä 40 mm x 50 mm), jonka korvaat myöhemmin todellisilla pitimilläsi; `tip_angle` on poran kärkikulma, jota CSV-tiedostossa ei ollut, joten komentosarja ilmoittaa arvoksi 118 astetta. Tarkista jokainen näistä työkalukortistasi.

Lyhyt komentosarja tekee muunnoksen. Tämä on Python 3 -koodia ilman lisäpaketteja:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Suorita se komennolla `python convert.py tools.csv shop.camtools`. Jos työkalukorttisi on tuumamittainen, kerro komentosarjassa pituudet luvulla 25.4 ja syötöt (tuumaa minuutissa) luvulla 25.4. Tarkista komentosarjan tuloste tuomalla se: CamCraft hylkää tiedoston, jota se ei ymmärrä, ja nimeää virheellisen työkalun ja kentän.

### Kirjaston tuonti

Valitse sivulla **Tool library** **Import library...** ja valitse tiedosto. Painikkeen vieressä oleva tilavalinta määrää, mitä tehdään nimille, jotka asiakirjassa jo on:

- **Add (rename duplicates)**: ei koskaan korvaa mitään. Työkalu, joka on identtinen jo olemassa olevan kanssa, ohitetaan; samanniminen mutta erilainen työkalu tuodaan uudella nimellä, kuten `Name (2)`.
- **Update same-named**: samanniminen työkalu saa paikallaan tiedoston määrittelyn ja säilyttää työkalun numeron, joten sitä käyttävät työvaiheet pysyvät liitettyinä siihen ja näkyvät vanhentuneina, kunnes generoit ne uudelleen. Asiakirjasta puuttuvat nimet lisätään.
- **Replace library**: tiedostosta tulee asiakirjan koko työkaluvalikoima. Työkalut, joita tiedostossa ei ole, poistetaan; jos jokin työvaihe käyttää yhtä niistä, koko tuonti hylätään eikä mikään muutu.

Tuonti raportoi, mitä se teki (lisätyt, uudelleen nimetyt, ohitetut, päivitetyt sekä Replace-tilassa poistetut), ja jokainen tuonti on yksi kumottava vaihe. Sama tuonti on käytettävissä komentosarjasta kutsulla `cam.importTools(path, "add" | "update" | "replace")`, ja `cam.exportTools(path)` kirjoittaa asiakirjan työkalut takaisin kirjastotiedostoksi, joka toimii myös kätevänä varmuuskopiona. Suorita komentosarja komennolla `camcraft-cli script`; komennot on lueteltu tiedostossa `assets/scripts/cam.d.ts`.

### Työkalunpitimet

Työkalulla on aluksi pelkkä pidinlieriö kenttien `holder_d` ja `holder_len` mukaan. Työkalulla voi olla myös piirretty pitimen profiili tai sijoitettu pidinmalli, jotka asetetaan työkalueditorin Body-osiossa (**Import body...**). Kirjastotiedosto sisältää tällaiset kappaleet avaimen `body` alla ja tuo ne oletusarvoisesti (`holders` on tosi kutsussa `cam.importTools`; anna arvo `false`, jos haluat jättää ne pois, jolloin yhteenveto laskee pois jätetyt pitimet). Toimittajan STEP-tiedostosta tuotuun pidinmalliin tehdään samat yksikön ja sijoituksen tarkistukset, jotka on kuvattu [toimittajan kappaleen kiinnitysvälineiden oppaassa](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Tarkista ennen lastuamista

Vertaa tuonnin jälkeen muutamaa työkalua työkalukorttiisi: halkaisija, kierukkauran pituus, ulkonema ja työkalun numero. Työkalujen numerot ovat tärkeimpiä. Työkalu, jolla ei ole `number`-kenttää, saa postprosessorissa numerokseen sijaintinsa luettelossa, ja CamCraft kieltäytyy ajamasta postprosessorin läpi ohjelmaa, jossa kaksi työkalua saisi saman numeron.

## Mallit

Tuo kappale valinnalla **File > Model**. STEP on suositeltu tiedostomuoto; myös STL- ja OBJ-hilaverkot hyväksytään. Malli tallennetaan millimetreinä. STEP-tiedosto, joka ilmoittaa yksiköksi tuuman, luetaan tuumina ja näytetään millimetreinä, joten tarkista yksi tunnettu mitta piirroksestasi: jos se poikkeaa 25.4-kertaisesti, korjaa tiedosto ennen kuin jatkat.

STEP-malli muunnetaan kolmiohilaverkoksi. Tämän hilaverkon raja on STEP-fasettibudjetti, oletuksena 30 miljoonaa kolmiota. Budjettiin nähden liian suuri malli tuodaan harvennettuna, ja CamCraft ilmoittaa, kuinka tarkasti sen pinnat on approksimoitu: tarkistukset sitä vasten ovat tiukempia, ja jos malli on liian karkea tarkistettavaksi, sen työvaiheet hylätään postprosessorissa. Voit korjata tämän tuomalla mallin uudelleen suuremmalla budjetilla: aseta **STEP facet budget (next import)** mallin sivulla ennen tuontia tai välitä se komentosarjasta, `cam.import(path, name, facetBudget)`. Kummallakin tavalla hyväksytään arvot 1 000 - 60 000 000.

## Koneet ja postprosessorit

Valitse kohdassa **Setup** sisäänrakennettu kone ja postprosessori, jotka ovat lähimpänä omaa konettasi; katso [Asetukset](@/guide/set-up/setups.md) ja [Postprosessointi](@/guide/check-and-post/posting.md). CamCraftin mukana toimitetaan konetiedostot (`.mch`) yleisille jyrsinkoneille, sorville ja jyrsinsorville (sorvi, jossa on pyörivät työkalut) sekä useille Tormach- ja muille koneille, ja postprosessorit (`.cps`-komentosarjat) seuraaville: Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera ja Fanuc Lathe. Jos koneelle ei ole tällaista, kehittäjäopas [Koneen käyttöönotto](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) kertoo, mitä konetiedostoon kirjataan ja mistä sen tiedot saadaan.

Nykyisen järjestelmäsi postprosessori ei siirry mukana, eikä sen tulostetta pidä kopioida. Luo kone uudelleen `.mch`-tiedostoon koneesi oman käyttöohjeen perusteella ja käytä CamCraftin postprosessoria tai kirjoita sellainen. Toisen järjestelmän kone- tai postprosessoritiedostoista ei tuoda mitään.

Ensimmäinen ohjelma, jonka CamCraft tuottaa postprosessorilla koneelle, varmennetaan kuten mikä tahansa uusi postprosessori: lue G-koodi, tee kuiva-ajo kara pysäytettynä ja Z nostettuna ja aja ohjelma lause kerrallaan ennen kuin sillä lastutaan mitään. CamCraftin tarkistusten läpäiseminen ei ole todistus siitä, että koneesi on turvallinen.

## Käsitteet

Nykyisessä järjestelmässäsi näillä on omat nimensä; CamCraftin nimet ovat:

| Käsite | CamCraftissa |
|---|---|
| Kappaleen kiinnitys ja suuntaus | **Asetus**, jolla on halutessasi oma kone ja postprosessori |
| Työkappaleen koordinaatisto | Asetuksen **nollapisteen siirto**, joka asetetaan kohdasta **Setup > Origin** |
| Raakamateriaali | **Stock**, joka voi jatkua aiemmasta asetuksesta |
| Lastuava työvaihe | **operation** asetuksen luettelossa |
| Lastuava terä | **tool** työkalukirjastossa; työkalulla on ohjauksessa käytettävä numero |
| NC-tiedoston kirjoittaja | **Postprosessori** (`.cps`), joka ajetaan koneen `.mch`-tiedoston tiedoilla |

CamCraft kieltäytyy ajamasta ohjelmaa postprosessorilla, kun se ei pysty osoittamaan ohjelmaa turvalliseksi tuntemiinsa malliin, aihioon, kappaleen kiinnitysvälineisiin ja koneen tietoihin nähden. Se voi tuntua tiukemmalta kuin mihin olet tottunut; katso [Kun CamCraft kieltäytyy](@/guide/reference/refusals.md).

## Mitä ei siirretä

Olemassa olevia työstöratoja ja NC-ohjelmia ei tuoda. Työvaiheet luodaan CamCraftissa uudelleen kappaleesta, ja ohjelma ajetaan uudelleen postprosessorilla. Syöttöarvot, lastuamisnopeudet ja kaikki työvaiheiden parametrit syötetään uudelleen; pidä vanha asetuslehtesi näytön vieressä, kun teet sen. Koneet ja postprosessorit luodaan uudelleen edellä kuvatulla tavalla.

## Ensimmäisen työn tarkistuslista

1. Asenna sovellus ja tarkista se ([Asennus](@/guide/getting-started/install.md), [Ensimmäinen käynnistys](@/guide/getting-started/first-run.md)).
2. Tuo työkaluluettelosi ja vertaa sitä työkalutietolomakkeeseesi.
3. Tuo kappale ja tarkista yksi mitta yksikköineen.
4. Aseta kone, postprosessori, aihio ja nollapisteen siirto ([Asetukset](@/guide/set-up/setups.md)).
5. Lisää työvaiheet ja generoi ne; lue diagnostiikkaviestit.
6. Aja postprosessorilla ([Postprosessointi](@/guide/check-and-post/posting.md)). Hylkäys on tulos, ei vika: lue se ([Hylkäykset](@/guide/reference/refusals.md)).
7. Lue G-koodi. Tee kuiva-ajo kara pysäytettynä ja Z nostettuna, ja aja sitten ohjauksessa lause kerrallaan ennen materiaalin lastuamista.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
