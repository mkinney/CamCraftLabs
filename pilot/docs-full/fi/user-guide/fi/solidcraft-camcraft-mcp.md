> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Käytä SolidCraftia ja CamCraftia yhdellä ulkoisella agentilla

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Yksi ulkoinen MCP-asiakas, kuten Claude Code, voi muodostaa yhteyden molempiin työpöytäsovelluksiin samassa keskustelussa. SolidCraft tekee koneenosan. CamCraft tuo tallennetun geometrian ja ohjelmoi sen lastuamiset. Kyse ei ole siitä, että CamCraftin sisäänrakennettu AI Chat toimisi SolidCraftin asiakkaana.

Tässä oppaassa käytetään paikallisia tiedostoja ja kahta näkyvää työpöytäikkunaa. Se päättyy ohjelmistolliseen todentamiseen. Siinä ei ajeta konetta eikä varmisteta koneen turvallisuutta. Komentoesimerkit on tarkistettu lähdekoodia ja ohjetekstejä vasten, mutta niitä ei ole kokeiltu kokonaisena kahden sovelluksen istuntona. Käytä asennettujen versioidesi työkalukaavioita.

## Yhdistä molemmat ikkunat

Asenna ensin molemmat työpöytäsovellukset ja niitä vastaavat komentorivityökalut (CLI). Lisää komentorivityökalut `PATH`-muuttujaan tai käytä alla niiden suoritettavien tiedostojen täydellisiä polkuja. Luo tätä esimerkkiä varten oma paikallinen kansio. Kansion täytyy olla olemassa ennen kuin SolidCraft käynnistyy. Korvaa `/home/USER/cad-cam-demo` kaikkialla alla kansion absoluuttisella polulla. Älä anna agentille pääsyä koko kotikansioosi.

Käynnistä sovellukset erillisissä päätteissä:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Nämä ovat kaksi eri loopback-porttia, eivät HTTP-URL-osoitteita. Pidä ne paikallisina; älä välitä niitä toiselle tietokoneelle äläkä avaa niitä julkisesti. SolidCraft lukee ohjaustunnuksen tiedostosta, jonka sen sovellus kirjoittaa kyseistä porttia varten. Älä kopioi tunnusta keskusteluun tai asiakkaan määrityksiin. Katso hiekkalaatikoituja paketteja ja tunnustiedoston löytämistä koskevat tiedot sen julkisesta [MCP-dokumentaatiosta](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md).

Claude Codea varten yhdistä nämä merkinnät projektin `.mcp.json`-tiedostoon. Säilytä kaikki olemassa olevat merkinnät. Korvaa tarvittaessa suoritettavien tiedostojen nimet täydellisillä poluilla. Windowsissa kirjoita JSON-polkujen kenoviivat koodinvaihtomerkinnällä muodossa `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Käynnistä asiakas uudelleen ja hyväksy kaksi palvelinmerkintää. Kumpikin asiakkaalle näkyvä palvelin käyttää MCP:tä stdio-yhteyden kautta. Kumpikin komentorivityökalu muodostaa sillan oman sovelluksensa ikkunaan. Jos käytät muuta MCP-asiakasta, käytä sen stdio-palvelimen määritysmuotoa samoilla komennoilla ja argumenttitaulukoilla; `.mcp.json` on vain Claude Codea varten. Älä rekisteröi näitä portteja Streamable HTTP -päätepisteinä.

Varmista molemmat yhteydet asiakkaan työkaluluettelosta. Pyydä SolidCraftilta `version {}` ja `inspect_design {}`. Pyydä CamCraftilta `get_job {}`. Varmista ennen muutosten tekemistä, että vastaukset kuvaavat tarkoitettuja ikkunoita. Asiakas voi lisätä työkalujen nimien eteen palvelimen nimen. Tässä oppaassa **SolidCraft** ja **CamCraft** tarkoittavat palvelinta; koodimuotoiset nimet ovat työkaluja, jotka kukin palvelin julkaisee, ilman asiakaskohtaisia etuliitteitä.

Ilman valintaa `--connect` CamCraft luo erillisen ikkunattoman (headless) dokumentin. Sen ikkuna ei näytä näitä muokkauksia. Sen ikkunaton palvelin tallentaa mallien linkit, mutta ei aja ikkunan tiedostonvalvontaa.

## Esimerkki: levy, jossa on yksi läpireikä

Käytä tyhjiä esimerkkidokumentteja, älä olemassa olevaa työtä. Tallenna kaikki keskeneräinen työ ennen aloittamista. Sano agentille:

> Tee SolidCraftilla millimetreissä yksi levy, 40 x 30 x 10, jossa on yksi 6 mm läpireikä kohdassa X20 Y15. Tallenna se paikallisesti. Tuo se CamCraftiin ja valmistele yksi poraustyövaihe valmiiksi mitoitetulle aihiolle. Generoi ja todenna, mutta älä aja postprosessoria. Kysy ennen koneeseen tai postprosessoriin tehtäviä muutoksia. Pysähdy jokaiseen virheeseen tai odottamattomaan mittaan. Älä lähetä näyttökuvia tai CAD-dataa pilvipalvelun tarjoajalle ilman nimenomaista lupaani.

### 1. Tee ja tallenna koneenosa SolidCraftissa

Tarkista, että SolidCraftin dokumentin yksiköt ovat millimetrejä. Tarkista asennettujen komentojen määrittelyt sen `describe_command`-työkalulla argumenteilla `{"id":"solid.box"}` ja `{"id":"solid.hole"}`. Julkinen [mallinnusviite](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) kuvaa näiden komentojen rakenteen. Lähetä jokainen rivi **SolidCraft**-palvelimelle järjestyksessä:

| Työkalu | Argumentit |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Särmiö alkaa alimmasta kulmastaan, ei keskipisteestään. Reikä, jolle ei ole annettu `depth`-arvoa, menee kokonaan läpi. Tarkista, että lopputuloksena on yksi kappale, sen rajat ovat [0,0,0]–[40,30,10] ja reikä menee yläpinnan läpi. Tarkasta piirteiden virheet ennen tallentamista. Pidä natiivi mallivälimuisti käytössä, kun tallennat `.sc`-tiedoston. Älä pidä työkalun ilmoitusta onnistumisesta todisteena muodosta.

CamCraft lukee `.sc`- ja `.solidcraft`-säiliötiedostoja, mutta vain niiden välimuistiin tallennetun lopullisen geometrian. Se ei toista SolidCraftin parametreja, luonnoksia eikä piirrehistoriaa. Nykyinen lukija vaatii:

- yhden lopullisen B-rep-kappaleen, ei useita kappaleita, hilaverkkokappaletta eikä kokoonpanon esiintymää;
- kappaleen, joka kuuluu suunnitelman juureen, ei komponentissa olevaa kappaletta. CamCraft hylkää linkitetyn suunnitelman, sijoitetun kopion tai siirretyn komponentin kappaleen ja mainitsee sen viestissä nimeltä. Se ei vielä huomioi komponentin sijoittelua (#6707).
- dokumentin yksiköt `mm`, `cm`, `m`, `in` tai `ft` (malli on kussakin todellisessa koossaan);
- kelvollisen välimuistin, jonka dokumentin ja hyötykuorman SHA-256-tiivisteet täsmäävät;
- tuetun säiliö- ja välimuistirakenteen sekä `SCBREP05`-kappalekoodauksen.

Nykyiset välimuistirakenteet ovat `solidcraft-model-cache/8` ja `solidcraft-model-cache/10`, ja niiden tuottaja on `solidcraft-truck-adapter/4`. Uudemmalla SolidCraftilla tehty tallennus voi olla yhteensopimaton, vaikka sen tiedostopääte on `.sc`. Lue hylkäysilmoitus; älä kierrä hylkäystä äläkä vaihda tiedostopäätettä.

Jos natiivituonti hylätään, käytä **SolidCraft**-palvelimen työkalua `export` argumenteilla `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Käytä sitten tätä STEP-polkua alla olevassa CamCraft-tuonnissa ja -linkityksessä. Vie vain tarkoitettu koneenosa, kun suunnitelmassa on muita kappaleita; käytä SolidCraftin viennin `bodies`-suodatinta ja todellisia kappaleiden nimiä. STEP on geometrian siirtoa varten, ei parametrisen tai sovellusten välisen historian siirtoon. Komponentteja (linkitetty suunnitelma, sijoitettu kopio tai siirretty komponentti) sisältävän suunnitelman STEP-kopio on kokoonpano-STEP-tiedosto. CamCraft hylkää sen ja mainitsee viestissä nimeltä, mistä on kyse, kun kokoonpano siirtää, kääntää tai toistaa koneenosaa, koska se ei vielä huomioi kokoonpanon sijoitteluja (#6707).

### 2. Tuo malli ja tarkasta linkki CamCraftissa

Lähetä nämä kutsut **CamCraft**-palvelimelle. Kun ikkunassa pyydetään lupaa, salli lukeminen täsmälleen kyseiselle tiedostolle:

| Työkalu | Argumentit |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Tiedostosta tuominen linkittää mallin jo valmiiksi. Tarkasta `get_job`-vastauksesta `models[].source`: siihen on tallennettu `path` ja `sha256`. Varmista mitat ja suunta ikkunassa. Jos nimi on jo jonkin mallin käytössä, tuonti päivittää kyseisen mallin, joten älä käytä nimeä `Plate` uudelleen toiselle, tähän liittymättömälle koneenosalle.

Kun haluat linkittää olemassa olevan mallin erikseen, käytä **CamCraft**-palvelimen työkalua `set_model_link` argumenteilla `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Tämä tallentaa tiedoston nykyisen tiivisteen; se **ei** tuo tiedostoa. Jos geometria on eri, synkronoi se työkalulla `import_model` ennen linkin asettamista. Lopeta valvonta antamalla samalle työkalulle `{"model":"Plate","path":null}`. `set_model_link` on rekisterissä, jonka `tools.rs::all()` kokoaa. `LinkWatch` on ikkunan sisäinen palvelu, ei kutsuttava MCP-työkalu.

### 3. Tee poraustyövaihe CamCraftissa

Tämä esimerkki alkaa aihiosta, joka on jo mitoitettu levyn ulkomittojen mukaisen särmiön kokoiseksi. Siinä ei tasojyrsitä aihiota eikä jyrsitä sen ulkopuolta. Tarkasta ja hyväksy ensin esimerkkikoneen valinta manuaalisesti. Se on ohjelmistomalline, ei fyysisen koneesi vahvistettu määrittely.

| Työkalu | Argumentit |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Varmista, että `DR-0600` on asennetussa luettelossa 6 mm pora. Tarkista ennen generointia sen ulottuma, työkalunpidin, syöttöarvot, karan pyörimisnopeus, reikien koordinaatit, syvyydet, läpäisy, aihio ja WCS. WCS on tässä levyn yläkulmassa. `detect_holes` täyttää olemassa olevan poraus-, väljennys- tai kierretyövaiheen; sen argumentti on työvaiheen `name`, ei malli. Tarkista, että se löysi täsmälleen tarkoitetun reiän. Älä jatka, jos reikäluettelo on tyhjä tai odottamaton.

Jos koneenosassa on sen sijaan taskuja, **CamCraft**-palvelimen `detect_pockets` argumenteilla `{"model":"Plate"}` luetteloi tunnistetut taskut ja urat luomatta työvaihetta. Kun olet tarkastanut tuloksen, kutsu sitä niin, että annat palautetun piirteen `index`-arvon parametrina `create` sekä dokumentissa olevan, piirteeseen sopivan työkalun parametrina `tool` ja työvaiheen nimen parametrina `name`. Esimerkiksi `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` kelpaa vasta, kun kyseinen työkalu on lisätty ja piirre 0 on vahvistettu. Läpireiällinen levy ei vaadi taskutyövaihetta. Tunnistus perustuu geometriaan, eikä se lupaa, että jokaista CAD-piirrettä vastaa jokin CAM-työvaihe.

### 4. Generoi, todenna ja tallenna CamCraftissa

| Työkalu | Argumentit |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Lue jokainen generoinnin huomautus ja todennuksen havainto. `verify` raportoi kentät `ok` ja `held_by`, työvaiheiden havainnot ja ohjelmatason `gate`-kentän. Onnistunut MCP-viestinvaihto ei tarkoita, että todennus on läpäisty. Pysähdy, jos saat hylkäyksen, vanhentuneen radan, estävän varoituksen tai hylätyn tarkistusportin. Korjaa syy ja todenna uudelleen; älä poista turvatarkistusta saadaksesi todennuksen läpi. Hyväksy projektin kirjoitus, kun sitä pyydetään. Pidä tallennettu `.cc`-projekti erillään CAD-tiedostosta.

## Muuta CAD-tiedostoa niin, ettei ohjelma muutu huomaamatta

Tallenna SolidCraftissa tahallinen geometrian muutos samaan `.sc`-polkuun. Jos käytät STEP-varatapaa, vie STEP uudelleen samaan linkitettyyn STEP-polkuun; pelkkä `.sc`-tiedoston tallentaminen ei muuta kyseistä STEP-tiedostoa.

Kun CamCraftin projekti on auki työpöytäsovelluksen ikkunassa, `LinkWatch` tarkistaa linkitetyt tiedostot noin kerran sekunnissa. Se tarkistaa tiivisteen, kun tiedoston koko tai muokkausaika on muuttunut. Uusi SHA-256 lisää jonoon uudelleentuonnin samalla mallin nimellä `UpdateModel`-toiminnon kautta. Muutoksen koskemat työvaiheet siirtyvät tilaan **Stale**; myös kyseisestä mallista tehty aihio päivittyy. Mitään ei luoda uudelleen eikä ajeta postprosessorin läpi itsestään. Jos lähdetiedosto puuttuu tai sitä ei voi lukea, vanha malli jää paikalleen ja ongelmasta ilmoitetaan. Odota, että tuonti valmistuu, ja tarkasta mallin ja työvaiheiden tila komennolla `get_job` ennen kuin jatkat.

Kun reikiä on muokattu, tarkista piirrevalinnat uudelleen ja suorita `detect_holes` uudelleen. Kun taskua on muokattu, tarkasta `detect_pockets` uudelleen ja käy läpi sen työvaiheen geometria ja syvyydet. Luo sen jälkeen radat erikseen uudelleen ja verifioi uudelleen. Ilman käyttöliittymää ajettavassa CamCraftissa ei ole automaattista tiedostovahtia: toista `import_model` itse samalla mallin nimellä. Absoluuttiset tiedostopolut välttävät epäselvyydet; ikkunassa käytettävät suhteelliset linkit tulkitaan tallennetun projektin kansiosta lähtien.

## Pintavalinnat seuraavat SolidCraftin nimiä

SolidCraftin `.sc`-suunnittelutiedosto (mallivälimuistin muoto 10) säilyttää kunkin pinnan SolidCraft-nimen mallin fasettien rinnalla. Muodon 10 tiedosto, jonka nimet eivät vastaa fasetteja, tuodaan kuten ennenkin, ja siitä annetaan yksi huomautus.

Kun malli tuodaan uudelleen, työvaiheen pinta- tai pinta-aluevalinta seuraa pintaansa SolidCraft-nimen perusteella. Valinta seuraa vain, kun nimet eivät jätä epäilystä: täsmälleen yhdellä uudella samanlajisella pinnalla on samat nimet. Seuraaminen kuuluu päivityksen kumoamisvaiheeseen.

Työvaihe, jonka valinta on seurannut pintaansa, saa tarkistusrivin. Tarkistusrivi estää postprosessorin ajon, kunnes merkitset työvaiheen tarkistetuksi. Jokainen valinta, joka ei pysty seuraamaan, mainitaan nimeltä uudelleentuonnin ilmoituksessa ja `import_model`-tuloksen `picks`-avaimessa. Valitse kyseiset pinnat uudelleen. Projektitiedosto tallentaa mallin lähdepintojen tietueen valinnaiseen avaimeen `source_faces`.

## Kumoamisen, hyväksynnän ja tietosuojan rajat

- **Kaksi kumoamispinoa:** CamCraftin `undo {}` muuttaa vain CamCraftin historiaa. SolidCraftin `undo {}` muuttaa vain SolidCraftin historiaa. Keskustelu ei ole hajautettu transaktio. CamCraftin AI Chatin **Undo Turn** ei kumoa ulkoisen asiakasohjelman tekemiä SolidCraft-muutoksia. Tarkasta molemmat sovellukset ennen kumoamista; ihminen on voinut tehdä muokkauksia agentin kutsujen välissä.
- **Tiedostot ovat erillisiä:** tuonnin kumoaminen ei kumoa SolidCraftin tallennusta. Ikkunan tiedostovahti ei ota samaa tiedostotiivistettä heti uudelleen käyttöön kumoamisen jälkeen; toinen tiedostomuutos voi käynnistää uuden tuonnin. Tallenna palautettu CAD-geometria erikseen, jos sen on tarkoitus olla yhteinen tila.
- **Manuaalinen vahvistus:** pidä ulkoisen asiakasohjelman hyväksyntätoiminnot päällä. Vaadi nimenomainen vahvistus kutsuille `post`, `load_machine` ja `edit_machine` siten, että tarkat argumentit ovat näkyvissä. CamCraftin avoimen ikkunan hyväksyntäportti ei koskaan hyväksy näitä kutsuja automaattisesti. Myös tiedostojen ja raja-arvojen muutokset voivat pyytää vahvistusta. Kun hyväksyntää vaativa kutsu kohdistuu avoimeen ikkunaan, CamCraft avaa `"Approve <tool>?"`-valintaikkunan CamCraftin ikkunaan ja hylkää kutsun, kunnes hyväksyt sen siellä, minkä jälkeen asiakasohjelman on lähetettävä sama kutsu uudelleen samoilla argumenteilla (jos jokin muu CamCraftin valintaikkuna on auki, sulje se ensin ja yritä uudelleen). Ilman käyttöliittymää ajettava palvelin ei tarjoa tätä ikkunassa tehtävää hyväksyntää; älä oleta, että se tarjoaa sen. Tässä läpikäynnissä ei tehdä yhtään `post`-kutsua. Ennen mitään myöhempää postprosessorin ajoa ihmisen on vahvistettava kone, ohjaus, postprosessori, kappaleen kiinnitys, työkalut, nollapistesiirrot ja työkalukorjaukset sekä tulostiedoston polku. Ohjelmallinen verifiointi ei voi sertifioida konetta.
- **Pilvipalvelun tietosuoja:** paikallinen MCP-yhteys ei tee ulkoisesta agentista paikallista. Työkalujen argumentit ja vastaukset voivat lähettää CAD-parametreja, nimiä, mittoja, tiedostopolkuja ja kuvakaappauksia agentin mallin tarjoajalle. Hanki näille tiedoille nimenomainen lupa ennen pilvimallin käyttöä. Muussa tapauksessa käytä aidosti paikallista, ilman verkkoyhteyttä toimivaa agenttia ja mallia. Tarkista kyseisen asiakasohjelman omat verkko-, lokitus- ja säilytysasetukset. Pidä CAD-siirtotiedostot paikallisella levyllä; älä liitä niiden raakatavuja keskusteluun.
- **Tietosuojaportti ei periydy:** CamCraftin sovelluksen sisäinen `ai_offline_only`, valinta- ja kuvakaappauskytkimet sekä palveluntarjoajan vastausrajoitukset eivät ohjaa ulkoista asiakasohjelmaa. Älä oleta, että se poistaa kuvalohkot tai valvoo ehdotettua palvelinkohtaista pilvikäytäntöä. Poista kuvia palauttavat työkalut käytöstä ulkoisessa asiakasohjelmassa, ellei niitä ole hyväksytty. Tarkista myös vain lukevat kutsut: suunnittelutiedoston lukeminen voi paljastaa sen, vaikka yksikään tiedosto ei muutu.

## Lähteet ja lisälukemista

CamCraftin rajapintasopimukset on tarkistettu versiosta `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Työkalurekisteri ja skeemat](../../crates/app/src/mcp/tools.rs), sen [mallilinkkityökalu](../../crates/app/src/mcp/model_link_tools.rs) ja [generoitu työkaluviite](../agents/mcp-tools.md).
- [CLI-silta](../../crates/app/src/mcp/bridge.rs), [käynnistysvalitsimet](start-options.md) ja [avoimen ikkunan hyväksyntäportti](../../crates/app/src/mcp/live.rs).
- [SolidCraftin natiivi lukija](../../crates/kernel/src/solidcraft/mod.rs), [välimuistin rajoitukset](../../crates/kernel/src/solidcraft/cache.rs) ja [ikkunan linkkivahti](../../crates/ui/src/model_link_watch.rs).

SolidCraftin julkiset MCP-dokumentit ja mallinnusviite on linkitetty edellä versiossa `69ac4646de58dc64befd804157e95120a1622803`. Lue niistä asennettua versiota koskevat muutokset. Ne ovat rajapintaviitteitä, eivät näyttöä siitä, että tämä läpikäynti olisi ajettu molemmilla sovelluksilla.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
