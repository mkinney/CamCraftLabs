+++
title = "Ohjelman koeajo"
description = "Simulointi, verify-tarkistus ja sen hylkäysten merkitys, kuivaharjoitus, ajo lause kerrallaan ja ensimmäisen kappaleen tarkastus."
weight = 7
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Periaatteet

Ohjelma on väite, että rata on turvallinen ja poistaa oikean materiaalin. Todista se vaiheittain, joista jokainen on törmäystä halvempi:

1. **Simulate** aihion lastuaminen ja vertaa tulosta malliin.
2. **Kuivaharjoitus** koneella kara pysäytettynä ja työkalu selvästi kappaleen yläpuolella (esimerkiksi Z-siirtoa nostamalla), samalla kun tarkkailet koko rataa odottamattomien tapahtumien varalta.
3. **Aja lause kerrallaan** ensimmäiset lastuamiset: yksi rivi kerrallaan, syötön ja pikaliikkeen säätimet pienennettyinä, käsi pysäytyspainikkeella ja jäljellä olevaa matkaa seuraten.
4. **Ensimmäinen kappale.** Tee yhden kappaleen lastuaminen, mittaa se ja aja sarja vasta sen jälkeen.

Ohjelmisto tarkistaa ne mallin, aihion, työkalun ja koneen tiedot, jotka sille annettiin. Se ei voi nähdä kiinnitintä, jonka unohdit syöttää, eikä väärää työkalun pituutta.

## Mitä CamCraft tekee

- **Simulate** toistaa ohjelman aihiota vasten. **Deviate** värittää kohdat, joihin on jäänyt materiaalia tai joissa ohjelman lastuaminen on ulottunut kappaleeseen, ja **Frame rest** ja **Frame gouge** siirtyvät kummankin pahimpaan kohtaan. **Paths** näyttää välimuistissa olevat työkaluradat yhdessä.
- **Verify** suoritetaan **Post**-vaiheessa. Se kirjoittaa ohjelman vain, kun jokainen työvaihe on luotu ja ajan tasalla, yhdessäkään ei ole estävää varoitusta ja koko ohjelma läpäisee tarkistuksen: ei ylileikkausta kappaleeseen, mikään liike ei osu kappaleen kiinnitysvälineeseen, mikään pikaliike ei kulje aihion läpi eikä mikään liike ylitä liitetyn koneen ilmoittamaa rajaa. Katso [Postprosessointi](@/guide/check-and-post/posting.md).
- **Mitä hylkäys tarkoittaa.** Ilmoituksessa mainitaan työvaihe ja ongelma. Ylileikkaushylkäys tarkoittaa, että simuloitu jyrsin poisti mallin materiaalia; varoitushylkäyksessä mainitaan merkityt liikkeet, jotka on merkitty näkymään. Yleisten ilmoitusten taulukko on sivuilla [Hylkäyksen lukeminen](@/guide/reference/refusals.md) ja [Vianetsintä](@/guide/reference/troubleshooting.md).
- **Miksi hylätä eikä vain varoittaa.** Valintaikkunan varoitus klikataan ohi, ja ohjelma ajetaan silti postprosessorin läpi. Kun tuloste voisi ajaa työkalun kappaleeseen tai kappaleen kiinnitysvälineeseen, CamCraft ei kirjoita mitään ja jättää olemassa olevan tiedoston koskemattomaksi. Ohjeelliset huomautukset näkyvät työvaiheessa estämättä postprosessorin ajoa. Esimerkkejä ovat harjanteiden laatu, kosketusjärjestelmän hakumatka, lastu-uran ulottuma, sisäänajon valinta ja työkalun kosketus. Lue nämä huomautukset ennen lastuamista; huomautus ei korvaa törmäystarkistuksia.
- **"Not judged" (ei arvioitu) ei ole "fine" (kunnossa).** Piilossa olevan materiaalin haku, joka saavuttaa laskentabudjettinsa, ilmoitetaan arvioimattomaksi, ja se estää postprosessorin ajon. Sitä ei koskaan lasketa nollaksi jäljellä olevaksi materiaaliksi. Jos ohjelman aihiosimulointia ei voida suorittaa loppuun, syy ilmoitetaan. Postprosessorin ajoa voidaan jatkaa vain, kun ajantasaiset työvaiheiden tarkistukset kattavat ohjelman ja muut vaaditut tarkistukset läpäistään; muuten ajo hylätään. Envelope-tilassa suora, pystyasentoinen tasapäisen varsijyrsimen tai bull-nose-jyrsimen lastuaminen tarkistetaan ylileikkausten varalta mallin Solidiin nähden; näillä työkaluilla tehty kaari tai kallistettu lastuaminen hylätään aina varmuuden vuoksi ylileikkauksena. Näillä jyrsimillä tehdylle 3D Finish Waterline -työstölle Envelope mittaa sen jälkeen jäljellä olevan aihiomateriaalin: tasojen väliset porrasjäljet näkyvät harjannehuomautuksena, ja työkalua ahtaammassa nurkassa oleva materiaali nimetään (MCP-laji `rest_unformed`) ja se estää postprosessorin ajon. Muiden tasapäisen jyrsimen tai bull-nose-jyrsimen lastuamisten kohdalla Envelope ei mittaa jäljellä olevaa materiaalia. Kun pystyasentoisen geometrian tarkistus on valmis, se ilmoittaa `flat or bull-nose rest unmeasured from move <n>` (MCP-laji `rest_unjudged`) ja estää postprosessorin ajon sen sijaan, että käsittelisi jäljellä olevaa materiaalia nollana. Kaari tai kallistettu lastuaminen, jota ei voida arvioida, ilmoittaa sen sijaan ylileikkauksen ilman tätä jäännösmateriaalin varoitusta. (3D Finish hyväksyy tasapäisen varsijyrsimen tai bull-nose-jyrsimen vain Waterline-kuviossaan; muut jyrsinnän Envelope-työvaiheet vaativat edelleen pallojyrsimet.)
- **Materiaali, johon pallo ei ulotu.** Pystyasentoisella pallojyrsimen työstökerralla kappaleen oman materiaalin alla piilossa oleva aihiomateriaali – suljettu poikittaisreikä, vastahellitys – jota pallo ei voi koskettaa missään ylhäältä päin tulevassa asennossa lastuamatta sen yläpuolella olevaa kappaletta, nimetään syvyyksineen ja sijainteineen (MCP-laji `beyond_reach`), eikä se estä postprosessorin ajoa: se täytyy lastuta toisessa asetuksessa tai vastahellitysjyrsimellä. Kallistetulla työstökerralla tämä materiaali pysyy työstökerran jäljellä olevana materiaalina ja estää postprosessorin ajon; kaulallisella pallojyrsimellä ulottuma päättyy kaulaan, joten myös sellaisen katon alla oleva materiaali, jonka alta kaula mahtuisi kulkemaan, estää postprosessorin ajon.
- **Asetuslomakkeet** luettelevat koneenkäyttäjälle kunkin asetuksen työkalut vaihtojärjestyksessä sekä arvioidun ajan.

Vihreä portti ei ole takuu. Suorita jokaiselle uudelle ohjelmalle edellä kuvatut vaiheet: kuiva-ajo, ajo lause kerrallaan ja ensimmäisen kappaleen tarkastus.

## Aihion simulointi CamCraftissa

Nämä kohdat kuvaavat, mitä aihion simulointi tekee tässä julkaisussa:

- Kun aktiivisen asetuksen Stock-rivi on piilotettu Browserissa, simuloinnin toisto-ohjainten alla olevalla rivillä lukee: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Aihio on piilotettu, joten materiaalin poistoa ei näytetä. Näytä Stock-rivi Browserissa nähdäksesi sen.)
- Kun ohjelmassa on useampi kuin yksi asetus, simulointi näyttää lastuamattoman aihion. Tämä on vain näyttöä varten. Toistokortissa lukee "Uncut stock shown (display only)" (näytetään lastuamaton aihio, vain näyttö), ja näkymän yläpuolella oleva rivi nimeää aihion, jota työvaiheet käyttävät, esimerkiksi "the operations of Setup2 use what Setup1 leaves behind" (asetuksen työvaiheet käyttävät sitä, mitä edellisestä asetuksesta jää). Tällaisen asetuksen asetussivu kertoo saman.
- Kenttämoottori lastuaa leveän työkalun pitkät työstökerrat ja syvät sisäänpistot osissa. Myös leveän työkalun lyhyt liike lastuaa. Aiemmin kenttämoottori hylkäsi liikkeitä, jotka sarakemoottori lastusi.
- Aihion sivu, joka on muutaman liukulukuaskeleen pidempi kuin kokonaisluku soluja, ei saa ylimääräistä saraketta, laattaa eikä arviointisolua.
- Näytehilalle osuva lastuttu pohja muodostuu marching tetrahedra -menetelmällä hilaverkoksi, joka on kelvollinen suljettu Solidi, myös silloin, kun sen näytteet saavat pieniä arvoja kummallakin etumerkillä.
- Suljetun hilaverkon tarkistus hylkää särmän, joka kuuluu neljään tai useampaan fasettiin, eikä vain silloin, kun määrä on pariton. Tällaisessa hilaverkossa siirrytään käyttämään marching tetrahedra -menetelmää.
- Aihion vienti kirjoittaa koneistetun aihion hilaverkon suljettuna Solidina myös silloin, kun sen kulmapisteet ovat lähempänä toisiaan kuin STL-tiedoston liukulukutarkkuus. Se yhdistää ja tarkistaa tiedostossa yhteen sulautuvat kulmapisteet ennen kirjoittamista.
- Pystysuuntainen jyrsinnän pikaliike, joka kulkee valmiin kappaleen poikki, estetään. Vanhemmat viimeistelyn välimuistit täytyy generoida uudelleen.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
