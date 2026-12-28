+++
title = "Tekoälyn käyttö CamCraftissa"
description = "Ota käyttöön AI Chat tai ulkoinen MCP-agentti, tee CAM-työ, kumoa muokkauksia ja vahvista postprosessointi."
weight = 3
aliases = ["guide/ai/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Käytä toimintoa **AI Chat**, kun haluat käyttää mallia sovelluksen sisällä, tai yhdistä ulkoinen MCP-agentti avoinna olevaan ikkunaan. Kumpikin käyttää asiakirjakomentoja ja turvatarkistuksia. Tekoälyn vastaus on ehdotus. Tarkasta sen työkalukutsujen kortit, geometria ja työstöradat ennen kuin hyväksyt ohjelman.

## Sovelluksen sisäisen paneelin käyttöönotto

Käytä natiivia työpöytäsovellusta. Avaa **View > Panels > AI Chat**. Valitse **Provider**, valitse malli kohdasta **Choose model** tai kirjoita sen nimi kenttään **Model** ja kirjoita kenttään **Prompt**. Aloita vuoro valitsemalla **Send**. **Cancel** pysäyttää työn jatkumisen. Tarkasta peruutuksen jälkeen ne työkalukutsujen kortit, jotka ehtivät valmistua.

### Pilvipalveluntarjoajat

API-avain on salaisuus, jonka avulla CamCraft voi käyttää palveluntarjoajan tiliäsi. Pidä se salassa kuten salasana. Älä kirjoita sitä chat-kehotteeseen tai projektitiedostoon. Pilvikäyttö voi maksaa rahaa erillään chat-tilauksesta.

Valitse pilvipalvelu kohdassa **Provider** ja valitse sitten **Set API key...**. Liitä avain salasanakenttään ja valitse **Save key** (tai **Cancel key entry**, jos haluat sulkea tallentamatta). CamCraft tallentaa avaimen käyttöjärjestelmän avainnippuun. Kenttä tyhjenee tallennuksen, peruutuksen tai palveluntarjoajan vaihdon jälkeen. CamCraft ei koskaan näytä tallennettua avainta. Voit korvata sen valitsemalla uudelleen **Set API key...**.

Tila tulee näkyviin, kun valitset palveluntarjoajan. **Ready (key from keychain)** tai **Ready (key from environment; overrides the keychain)** tarkoittaa, että CamCraft löysi avaimen. Se ei todista, että avain toimii tai että tilillä on käyttösaldoa. **No key - Set API key...** tarkoittaa, että sinun on lisättävä avain. **Test** pysyy poissa käytöstä, kunnes CamCraft löytää avaimen. Valitse **Test**, jos haluat tarkistaa yhteyden pienellä pyynnöllä valittuun malliin. CamCraft poistaa välilyönnit kentän **Model** tekstin ympäriltä. Jos **Model** on tyhjä, käytetään palveluntarjoajan oletusmallia, ja sen tunnus näkyy kentän vihjetekstinä. Tuloksessa mainitaan testatun mallin nimi. Jos muokkaat kenttää **Model** testin jälkeen, tilassa lukee `Model changed. Click Test to test this model.`. Paneelin kohdasta **API key help** saat linkit palveluntarjoajan avaimiin, laskutukseen ja kulutusrajoihin. Epäonnistunut testi näyttää syyn (esimerkiksi hylätty avain, tuntematon malli, laskutus, pyyntörajoitus tai verkko), mallin ja palvelimen, mitä voit kokeilla sekä palveluntarjoajan virhetekstin. Avainta ei koskaan näytetä. Sovelluksen loki saa saman tekstin, joten voit liittää sen virheraporttiin. Palveluntarjoaja voi laskuttaa tästä pyynnöstä. Poista valinta **Offline only** kohdassa **Settings > AI** ennen pilvitestiä. **Remove** poistaa vain avainnipun merkinnän. Se ei mitätöi avainta palveluntarjoajalla eikä poista ympäristömuuttujaa.

#### Anthropic-avaimen hankkiminen

1. Kirjaudu [Anthropic-konsoliin](https://platform.claude.com/settings/keys) ja avaa sitten **Settings > API keys**.
2. Valitse **Create key**. Anna avaimelle nimi, esimerkiksi **CamCraft on my Mac**. Näin voit myöhemmin mitätöidä vain tämän avaimen. Jos konsoli kysyy **Where does your code run?**, valitse **Somewhere else - Use an API key**. Muut vaihtoehdot eivät anna avainta.
3. Kopioi avain heti. Se alkaa merkeillä `sk-ant-`, ja konsoli näyttää sen vain kerran.
4. Liitä se CamCraftin kohtaan **Set API key...** ja tallenna se.
5. Pidä se salassa. Voit mitätöidä sen poistamalla sen samalla API-avainten sivulla.
6. Tarkista [laskutus](https://platform.claude.com/settings/billing) ja [kulutusrajat](https://platform.claude.com/settings/spend-limits) ennen käyttöä. Pilvipyynnöt kuluttavat käyttösaldoa.

Katso Anthropicin [API-avainohjeet](https://platform.claude.com/docs/en/get-api-key).

#### OpenAI-avaimen hankkiminen

1. Kirjaudu [OpenAI:n API-avainten sivulle](https://platform.openai.com/api-keys).
2. Luo salainen avain. Anna sille nimi, esimerkiksi **CamCraft on my Mac**.
3. Kopioi se heti. Tallenna salainen avain, kun sivu näyttää sen.
4. Liitä se CamCraftin kohtaan **Set API key...** ja tallenna se.
5. Pidä se salassa. Voit mitätöidä sen poistamalla sen samalla API-avainten sivulla.
6. Tarkista [API-laskutus](https://platform.openai.com/settings/organization/billing/overview) ja [rajoitukset](https://platform.openai.com/settings/organization/limits) ennen käyttöä. ChatGPT-tilaus ei sisällä API-käyttösaldoa.

#### Gemini-avaimen hankkiminen

Gemini-sovelluksen tilaus ei sisällä API-avainta. Luo avain Google AI Studiossa Google-tililläsi.

1. Kirjaudu [Google AI Studioon](https://aistudio.google.com/api-keys).
2. Luo API-avain Google Cloud -projektillesi. Anna sille nimi, josta tämä tietokone tunnistetaan.
3. Kopioi avain ja pidä se salassa.
4. Liitä se CamCraftin kohtaan **Set API key...** ja tallenna se.
5. Voit mitätöidä avaimen poistamalla sen samalla API-avainten sivulla.
6. Lue [Gemini API:n laskutusohje](https://ai.google.dev/gemini-api/docs/billing). Tarkista projektin laskutus ja kiintiöt ennen käyttöä.

#### Ympäristömuuttujien avaimet ja mallin valinta

| Palveluntarjoajan valinta | Tunnistetieto | Oletusmalli | Asetukset |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Valitse tämä esiasetus, jos haluat käyttää oletusmallia, tai valitse tai kirjoita kenttään **Model** toisen Claude-mallin tunnus. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Käyttää Responses API -rajapintaa. Mallia, joka tukee vain Chat Completions -rajapintaa, ei voi käyttää. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Valitse tämä esiasetus, jos haluat käyttää oletusmallia, tai valitse tai kirjoita toisen Google Gemini -mallin tunnus. |

Jos haluat käyttää pilvipalveluntarjoajaa, poista valinta **Offline only** kohdassa **Settings > AI**. Lähetä vain lukemista edellyttävä pyyntö: ”Lue nykyinen työ ja kerro, mikä asetus on aktiivinen. Älä muuta mitään.” Tarkista, että palautettu asetus vastaa Browser-näkymää.

Sovellus lukee ensin ympäristömuuttujan, jos se ei ole tyhjä, ja sitten käyttöjärjestelmän avainnipun. Ympäristömuuttujan avain ohittaa tallennetun avaimen, myös tallentamasi korvaavan avaimen. Jos haluat käyttää tallennettua avainta, poista muuttuja sovelluksen käynnistysympäristöstä. Käynnistä sovellus uudelleen, kun olet muuttanut sen käynnistysympäristöä. Dockista käynnistetty sovellus ei yleensä saa komentotulkkisi muuttujia.

Avainnipun palvelu on **camcraft-ai**. Tilit ovat **anthropic**, **openai** ja **gemini**. Natiivitallennus käyttää macOS:n avainnippua (Keychain), Windowsin Credential Manageria tai Linuxissa freedesktop Secret Service -palvelua. Jos avainnipun käyttö epäonnistuu, CamCraft ilmoittaa virheen ja nimeää sen. Avaimia ei tallenneta CAM-projektiin eikä asetustiedostoon.

#### Käyttöjärjestelmän avainnipun lupakyselyt

Kun ensimmäisen kerran valitset **Send** avaimen tallentamisen jälkeen, macOS voi ilmoittaa, että CamCraft haluaa käyttää kohteeseen **camcraft-ai** tallennettuja luottamuksellisia tietoja. Se voi pyytää **login**-avainnipun salasanaa. Tämä on yleensä Macin sisäänkirjautumissalasanasi. Kirjoita se macOS:n kyselyyn, älä koskaan CamCraftin avainkenttään. Valitse **Always Allow**, jos haluat sallia myöhemmät lukukerrat. **Allow** sallii yhden lukukerran, joten macOS voi kysyä uudelleen, kun seuraavan kerran valitset **Send**. Myös valmiustarkistus tai **Test** voi aiheuttaa tämän kyselyn.

CamCraftia ei ole koodiallekirjoitettu. Päivityksen jälkeen macOS voi kysyä uudelleen, koska sovellus on muuttunut. Tämä on odotettua.

Windows tallentaa avaimen kohteeseen **Credential Manager**. Windows voi pyytää lupaa tai tilin todennusta, tai se voi sallia käytön ilman kyselyä. Linux käyttää palvelua **Secret Service**, kuten työpöydän avainrengasta. Työpöytäympäristö voi pyytää sinua avaamaan avainrenkaan lukituksen tai hyväksymään käytön. Jos Secret Service -palvelua ei ole saatavilla, CamCraft ilmoittaa, että tallennustila ei ole käytettävissä.

### Ollama ja pelkkä offline-tila

Asenna Ollama [lataussivulta](https://ollama.com/download) ja käynnistä se sitten. Asenna malli [pikaoppaan](https://docs.ollama.com/quickstart) mukaan. Suorita esimerkiksi `ollama pull ornith-1.5:35b` Terminalissa. Valitse malli, joka mahtuu tietokoneesi muistiin.

Ollama toimii osoitteessa http://localhost:11434. Paneeli käyttää sen OpenAI-yhteensopivaa päätepistettä osoitteessa http://localhost:11434/v1. CamCraft ei käynnistä Ollamaa. Käynnistä ensin Ollama-sovellus tai suorita `ollama serve`. Jos Ollama-sovellus näkyy valikkorivillä, palvelin on jo käynnissä. Jos sovellus ei ole käynnissä, käynnistä palvelin komennolla `ollama serve`. Tarkista se komennolla `curl http://localhost:11434/api/version` tai `ollama list`. Linuxissa `systemctl status ollama` tarkistaa asennetun palvelun. Tila ilmoittaa nimeltä, jos palvelin ei ole käytettävissä tai mallia ei ole asennettu, ennen kuin lähetät kehotteen. Kun palvelin ei ole käytettävissä, CamCraft tarkistaa sen uudelleen 5 sekunnin välein. **Test** näyttää tekstin **Testing...** ja sen jälkeen tuloksen, onnistuiko vai epäonnistuiko testi. Käynnistä Ollama, jos palvelin ei ole käytettävissä. Jos kentässä **Model** nimetty malli puuttuu, asenna täsmälleen se malli ja valitse sitten **Test** uudelleen.

1. Valitse **Offline local (Ollama)** (tai **Local Prompt-JSON** tai **Local Q&A (Read-Only)**).
2. Jätä **Model** tyhjäksi (`Automatic: installed tool-capable model`), tai valitse asennettu malli kohdasta **Choose model**, tai kirjoita sen tarkka nimi kenttään **Model**. Selaa Ollaman mallikirjastoa valitsemalla **Get Ollama models**, tai avaa **Ollama setup**, josta löydät lataus- ja asennuslinkit.
3. Rastita **Offline only** kohdassa **Settings > AI**. AI Chat -paneelissa on linkki siihen.
4. Lähetä edellä esitetty vain lukeva pyyntö.

Kun **Model** on tyhjä paikallisessa esiasetuksessa, **Send** kutsuu `GET /api/tags` ja tarkistaa jokaisen asennetun mallin palvelimen järjestyksessä kutsulla `POST /api/show`. CamCraft valitsee ensimmäisen asennetun mallin, joka tukee työkaluja, ja säilyttää valitun esiasetuksen vahvistustilan. Kenttään **Model** erikseen annettu nimi pysyy sellaisena kuin se on kirjoitettu, eikä sitä koskaan korvata automaattisesti. Jos yhden mallin ominaisuuksien kysely epäonnistuu, CamCraft tarkistaa jäljellä olevat asennetut mallit. Mallien haku keskeytyy, kun aikaa on kulunut 5 s pyyntöä kohti tai 20 s yhteensä. Jos haku tarkistaa kaikki asennetut mallit löytämättä työkaluja tukevaa mallia, CamCraft ilmoittaa syyn ja ehdottaa komentoa `ollama pull ornith-1.5:35b`. Jos kokonaisaika loppuu, se pyytää sinua kirjoittamaan mallin nimen kenttään **Model**. Jos malliluettelon pyyntö epäonnistuu, se pyytää sinua käynnistämään Ollaman ja lähettämään uudelleen. Jos keskustelupyyntö epäonnistuu automaattisen valinnan jälkeen, virheilmoitus mainitsee valitun mallin (`automatic model`) nimen.

Aseta nämä ympäristömuuttujat ennen komentoa `ollama serve`:

| Muuttuja | Vaikutus |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Vaihtaa portin. Asiakas tarvitsisi osoitteen `http://127.0.0.1:11500/v1`. Paneelissa ei ole vielä päätepistekenttää; pidä CamCraftia varten oletusosoite. |
| `OLLAMA_HOST=0.0.0.0:11434` | Avaa palvelimen muiden tietokoneiden käyttöön. Kuka tahansa kyseisessä verkossa voi käyttää sitä. CamCraftin paikallinen paneeli muodostaa yhteyden vain silmukkaosoitteeseen (loopback); se ei voi vielä muodostaa yhteyttä etäkoneen GPU-palvelimeen. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Antaa työkaluluettelolle enemmän kontekstitilaa. Käytä tätä, jos tietokoneessa on riittävästi muistia. Pieni konteksti voi katkaista työkalujen luettelon. |
| `OLLAMA_KEEP_ALIVE=30m` | Pitää mallin ladattuna viestien välillä. Näin vältetään uudelleenlataus jokaisella Send-lähetyksellä. |

Kun käytössä on **Offline local (Ollama)**, CamCraft kysyy Ollamalta jokaisella **Send**-painalluksella, mitä nimetty malli osaa. Työkaluja tukeva malli muuttaa projektia. Malli, joka ei tue työkaluja, ehdottaa muutoksia, ja sinä vahvistat jokaisen. Malli, joka ei pysty keskustelemaan, hylätään, ja ilmoitus mainitsee mallin nimen. **Local Prompt-JSON** kysyy aina ennen jokaista asiakirjan muokkausta. **Local Q&A (Read-Only)** ei suorita mitään työkaluja ja näyttää ilmoituspalkin. Nämä kaksi pitävät tilansa jokaisella Ollama-mallilla.

Paikalliseen työkaluvalikoimaan kuuluvat `rename_operation`, `edit_tool` ja `set_work_material`. Paikallinen malli voi siis nimetä työvaiheen uudelleen, muokata työkalua ja asettaa työkappaleen materiaalin. Näillä työkaluilla on tavanomaiset tarkistukset, vahvistus ja kumoaminen.

**Offline only** on kohdassa **Settings > AI**, ja se tallennetaan sovelluksen asetuksiin. Se estää pilviesiasetukset ennen kuin pyyntö lähtee sovelluksesta. HTTP-asiakas myös rajoittaa yhteyden silmukkaosoitteen (loopback) päätepisteisiin. Se ei määritä ulkoista agenttia: aseta kyseisen agentin malli ja verkkokäytäntö erikseen.

### Muut paikalliset ajoympäristöt: nykyinen rajoitus

Palveluntarjoajakirjasto määrittelee nämä päätepisteet:

| Ajoympäristö | Päätepiste | Asetusrajoitus toimitetussa paneelissa |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Ajoympäristön perusosoite on http://127.0.0.1:8888. Paneelissa ei ole valittavaa esiasetusta. |
| LM Studio | http://localhost:1234/v1 | Paneelissa ei ole valittavaa esiasetusta. |
| llama-server | http://127.0.0.1:8080/v1 | Kirjaston työkalukutsuja käyttävä esiasetus edellyttää, että ajoympäristö käynnistetään valitsimella **--jinja**. Paneelissa ei ole valittavaa esiasetusta. |

Paneelissa ei ole päätepistekenttää. Kaikki kolme paneelin paikallista vaihtoehtoa muodostavat yhteyden Ollamaan. Unsloth Studion, LM Studion tai llama-serverin käynnistäminen ei saa paneelia muodostamaan yhteyttä siihen. Tässä versiossa näille ajoympäristöille ei ole tuettua paneeliasetusta. Käytä yhteensopivaa ulkoista MCP-agenttia, jos se tukee ajoympäristöäsi. Määritä kyseinen yhteys ulkoisessa agentissa. Valitsin **--jinja** kuuluu llama-serverille, ei CamCraftille.

### Mitä Native-keskustelun vuoro lähettää

Native-tilassa jokainen vuoro lähettää työkaluluettelon ja lyhyen järjestelmäkehotteen, jossa on kolme osaa: yhteiset MCP-säännöt (teksti, jonka `camcraft-cli mcp prompt` tulostaa), keskustelun säännöt ja yksi rivi avoimesta asiakirjasta. Keskustelun säännöissä sanotaan, että `params` on yksi litteä objekti, jota ei koskaan kääritä lajin nimen sisään, että `source` on `"stock"` tai asiakirjassa olevan mallin tai profiilin nimi, että on käytettävä `edit_operation` poistamisen ja lisäämisen sijaan ja että sinulta on kysyttävä ennen poistamista. Asiakirjarivi nimeää yksiköt, mallit, profiilit, työkalut ja työvaiheet (työvaiheet lajeineen), kussakin luettelossa enintään kaksikymmentä nimeä ja sen jälkeen "and N more (see get_job)". Kehotteen enimmäispituus on 4,000 (neljätuhatta) merkkiä, koska se kulkee mukana jokaisessa pyynnössä. Kun nämä nimet ovat mukana, malli arvaa vähemmän nimiä ja parametrien rakenteita. Prompt-JSON- ja Read-Only-tiloja ei ole muutettu.

Kun käytössä on **Offline local (Ollama)**, vuoron tila määräytyy mallin mukaan. Ennen kuin taustaprosessi muodostaa työkalujen tietosisällön, ja silloin kun esiasetus ei lukitse tilaa, se kysyy Ollamalta mallista kerran jokaisella vuorolla: työkaluja tukeva malli saa Native-tilan, ja keskustelumalli, joka ei tue työkaluja, saa Prompt-JSON-tilan. Kyselyn virhe pysäyttää vuoron, ja malli, joka ei pysty keskustelemaan, hylätään, ja ilmoitus mainitsee mallin nimen. **Local Prompt-JSON** ja **Local Q&A (Read-Only)** pitävät oman tilansa, eikä kysely koskaan valitse vain luku -tilaa. Palveluntarjoajien luettelossa on yksi OpenAI-rivi, **OpenAI (ChatGPT models)**.

### Ulkoiset MCP-palvelimet asetustiedostossa

Asetustiedostossa voidaan luetella ulkoisia MCP-palvelimia kohdassa `externalMcpServers`. Jokaisessa merkinnässä on `id` (sen työkalujen nimiavaruus, jolloin työkalujen nimet ovat muotoa `<id>__<tool>`), `command`, joka käynnistetään suoraan ilman komentotulkkia, sen `args` sekä `enabled`, joka on oletusarvoisesti pois päältä; CamCraft käynnistää vain merkinnän, jossa on `enabled: true`. CamCraftissa on niitä varten stdio-asiakas, mutta niille ei ole asetussivua, eikä keskustelupaneeli vielä käytä niitä. Aliprosessi saa tyhjennetyn ympäristön: vain lyhyt luettelo nimiä välitetään (PATH, HOME, USER, LANG, väliaikaiskansio ja näyttö sekä niiden Windows-vastineet), lisäksi ne nimet, jotka merkintä luettelee kohdassa `passEnv`. `passEnv` sisältää vain muuttujien nimiä, ei koskaan arvoja. Komentorivi, joka näyttää sisältävän salaisuuden, hylätään. Merkinnässä voi olla myös `trustedHash`, `allowCloudData` ja `allowReadOnlyAuto`; CamCraft tallentaa ne eikä vielä toimi niiden mukaan. Merkintä, jonka CamCraft hylkää, jätetään pois CamCraftin käyttämästä luettelosta, ja asetuksia ladattaessa annetaan siitä huomautus. Tiedosto säilyttää merkinnän tekstin muuttumattomana, kunnes muokkaat luetteloa itse.

## Ulkoisen agentin yhdistäminen

Noudata ohjetta [MCP-asiakkaan käyttöönotto](@/guide/automate/mcp.md#setting-up-an-mcp-client), josta löydät asennettujen suoritettavien tiedostojen polut sekä täydelliset headless- ja liitetyn tilan esimerkit Claude Codelle, Claude Desktopille, Codex CLI:lle ja Cursorille. Kyseisellä sivulla selitetään myös määritystiedostot, lainausmerkkien käyttö, uudelleenkäynnistykset ja yhteysvirheet. Muut asiakkaat, kuten Gemini CLI tai Antigravity CLI, tarvitsevat paikallisen stdio MCP -tuen; käytä niiden ajantasaisia määritysohjeita saman siltaohjelman kanssa.

Valitse **liitetty** tila työlle, jota voit seurata. Asetus käynnistää komennon `camcraft-ui --mcp-port 7777`, minkä jälkeen asiakas käynnistää komennon `camcraft-cli mcp --connect 127.0.0.1:7777` asennettuja polkuja käyttäen. Agentti käyttää samaa avointa asiakirjaa ja sen kumoamishistoriaa. Headless-tilassa on erillinen asiakirja, ei ikkunassa näkyvä. Varmista yhteys ennen muokkausta: [ensimmäinen tarkistus](#first-check). Sovellus kuuntelee vain silmukkaosoitetta (loopback) ja palvelee yhtä asiakasta kerrallaan. Katkaise ensimmäisen asiakkaan yhteys ennen kuin yhdistät toisen. Toimettoman asiakkaan yhteys katkaistaan, kun viiteen minuuttiin ei ole tullut kokonaista pyyntöä.

### Headless-skriptaus

Jos tarvitset itsenäisen asiakirjan ilman sovellusikkunaa, rekisteröi sama palvelin pelkällä argumentilla **mcp** tai käynnistä:

```text
camcraft-cli mcp
```

Palvelin lukee vakiosyötteestä yhden JSON-RPC-viestin riviä kohti. Se kirjoittaa protokollan vastaukset vakiotulosteeseen. Skriptin on pidettävä prosessi käynnissä koko työn ajan, lähetettävä pyynnöt järjestyksessä ja tarkistettava jokainen vastaus ennen kuin se lähettää siitä riippuvan pyynnön.

Alusta istunto, lähetä initialized-ilmoitus ja pyydä sitten ajantasainen skeema:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Alla olevat esimerkit ovat yksittäisiä `tools/call`-pyyntöjä. Ulkoinen agentti tekee ne yleensä puolestasi. Headless-skripti voi lähettää ne suoraan. Headless-tilassa ei ole paneelin vahvistuskyselyä, joten skriptin käyttäjän on hallittava tiedostopolkuja ja postprosessointia. Tallenna projekti ennen kuin prosessi päättyy, jos haluat säilyttää sen asiakirjan.

## Neljä CAM-esimerkkitehtävää

Käytä tässä esimerkissä STEP-muotoista kannatinta, jossa on tasomainen taskun pohja. Tarkista sen yksiköt, kohdistus ja mitat ennen kuin aloitat. Esimerkin aihio on 100 × 60 × 25 mm, keskitetty XY-tasossa, välillä Z=0 – Z=25. Sen on ympäröitävä todellinen kappaleesi kokonaan. Sovita nämä mitat ja WCS omaan aihioosi ja kappaleen kiinnitysvälineeseesi. Käytä harjoitukseen uutta asiakirjaa.

Jokainen alla oleva JSON-lohko on erillinen pyyntö. Korvaa mallin polku, luettelonimi ja piirteen tunnus oman istuntosi todellisilla arvoilla. Pyynnöt näyttävät työkalun argumentit; ne eivät väitä, että tietty kannake, terä tai kone olisi turvallinen.

## 1. Tuo malli ja luo asetus ja aihio

Paneelin kehote: ”Tuo bracket.step nimellä bracket. Luo asetus, jonka nimi on Top. Aseta laatikon muotoinen aihio, jonka koko on 100 x 60 x 25 mm. Sijoita työkappaleen alkupiste aihion yläpinnan keskelle. Näytä tulos ja pysähdy ennen kuin lisäät työvaiheen.”

Tuonti pyytää lupaa käyttää tiedostoa. Tarkista sen polku ja valitse **Allow**, tai **Deny**, jos polku on väärä.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Tarkista ikkunasta aktiivinen asetus, mallin sijoitus, aihio ja WCS. Määritelty asetus muuttuu aktiiviseksi. Aihio- ja WCS-komennot vaikuttavat tähän asetukseen. Jos mallin sijainti on eri, tarvitaan eri aihion sijoitus tai kohdistus; laatikon mitat yksin eivät kohdista kappaletta.

## 2. Tee tasku valitulle pinnalle, luo työstöradat ja lue varoitukset

Valitse näkymästä tasomainen taskun pohja. Rastita **Attach selection** ennen lähettämistä: ”Lisää tälle pinnalle 2D Pocket, jonka nimi on Pocket floor. Käytä sopivaa luettelon varsijyrsintä. Luo se, varmenna se ja ilmoita jokainen varoitus. Älä aja postprosessoria.”

Lue todellinen valinta ja tarkista käytettävissä olevat työkalut ja parametrit:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Käytä todellista luettelonimeä terälle, joka sopii taskuun. Näytöllä näkyvä **2D Pocket** -työvaihe käyttää tyyppiä **Pocket**. Varmista sen nykyiset parametrit palautetusta työvaiheluettelosta.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopioi valitun pinnan **model** ja **id** kohdasta **geometry_picks**. Vaihtoehtoisesti käytä vastaavaa pinnan riviä, jonka `list_features` palauttaa. Korvaa alla oleva tunnus; älä koskaan arvaa sitä. Älä kopioi näytettävää nimeä (**name**) tunnuskenttään. Ikkunattomassa tilassa ei ole näkymävalintaa, joten käytä piirreluetteloa ja tarkista aiottu geometria ennen luomista.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Lue jokainen **findings**-merkintä: **op**, **move**, **kind**, **message** ja **blocks_post**. Ohjelmatason havainnoilla ei välttämättä ole työvaihetta tai liikettä. Onnistuneesti suoritettu työkalukutsu ei todista, että ohjelma on turvallinen. Ratkaise estävät havainnot ja tarkista luotu rata kappaleeseen nähden. Katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

## 3. Muuta parametria ja kumoa vuoro

Lue ensin `get_job` ja kyseisen tyypin parametrikaavio. Pane nykyinen syöttöarvo merkille. Pyydä erillisessä paneelin vuorossa: ”Muuta työvaiheen Pocket floor syöttöarvoksi 300 mm/min. Älä tee muita muokkauksia. Kerro minulle sen aiempi ja uusi arvo.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Tarkista uusi arvo ja vanhentunut-tila. Valitse kyseisen valmistuneen vuoron kohdalta **Undo Turn**, niin vuoron muutokset palautetaan kerralla. Tämä painike on käytettävissä vain niin kauan kuin vuoron muokkaukset ovat historian viimeisimmät merkinnät. Myöhempi manuaalinen muokkaus poistaa sen käytöstä; älä odota sen korvaavan myöhempää työtä. Lue työ uudelleen ja varmista, että alkuperäinen syöttöarvo on palautunut.

Ulkoisella agentilla `undo` kumoaa viimeisimmän komennon, ei nimettyä keskustelun vuoroa. Tässä yhden muokkauksen esimerkissä yksi kutsu palauttaa syöttöarvon:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Älä lähetä tätä kutsua enää sen jälkeen, kun olet käyttänyt toimintoa **Undo Turn**. Se kumoaisi aiemman komennon. Generoi työvaiheen työstörata uudelleen ja varmenna se parametrin muutoksen tai kumoamisen jälkeen aina, kun työvaihe on vanhentunut.

## 4. Varmenna ohjelma ja luo G-koodi postprosessorilla paneelin vahvistuksella

Valitse ensin oikea kone ja todellista ohjausta vastaava postprosessori. Tarkista asetus- ja konesivuilta liikealue, työkalut, pitimet, kappaleen kiinnitysvälineet, nollapisteen siirto ja raja-arvot. Myös koneen muutokset vaativat hyväksynnän. Älä käytä sopivalta tuntuvaa postprosessoria vain saadaksesi hylkäyksen pois.

Paneelin kehote: ”Generoi työn työstöradat uudelleen ja varmenna koko ohjelma. Selitä jokainen havainto. Jos ohjelma läpäisee tarkistuksen, ehdota tiedoston bracket.nc kirjoittamista valitsemallani postprosessorilla. Odota vahvistustani.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Tarkista koko ohjelman **ok**-tulos, **gate**-ongelmat ja **findings**. Ratkaise ensin kaikki estävät havainnot. Seuraavassa esimerkissä käytetään Fanuc-postprosessoria vain, kun se vastaa valittua konetta ja ohjausta; muussa tapauksessa korvaa se oikean sisäänrakennetun postprosessorin nimellä tai .cps-tiedoston polulla.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Paneeli näyttää ilmoituksen **Confirmation required**, työkalun ja sen argumentit. Tarkista kohde ja postprosessori. **Allow** sallii tämän pyynnön; **Deny** hylkää sen. Postprosessointi vaatii käynnissä olevassa sovelluksessa aina hyväksynnän. Hyväksyntä ei ohita postprosessorin porttia. Vanhentunut työvaihe, ylileikkaus, törmäys tai koneen rajan ylitys estää silti tulostiedoston kirjoittamisen.

Tarkista palautetut tiedostopolut. Tarkasta NC-ohjelma G-koodin katseluohjelmassa ja koeaja se koneella työosaston tavanomaisen käytännön mukaisesti ennen lastuamista. Katso [Postprosessointi](@/guide/check-and-post/posting.md).

## Tietosuoja ja vianmääritys

Pilvipyynnöt lähettävät valitulle palveluntarjoajalle kehotteen, työkalujen kuvaukset sekä itse keskustelun ja työkalujen tulokset. Malli voi lukea asiakirjan tietoja työkalujensa kautta. Käytä pilvipalveluntarjoajaa vain tiedoille, jotka saat lähettää sille. **Attach selection** otetaan käyttöön vain erikseen valitsemalla. **Attach screenshot** on poistettu käytöstä, koska näkymän kaappaus ei ole saatavilla. Offline only -tila säätelee sovelluksen sisäistä tiedonsiirtoa, ei muita ohjelmia tai niiden verkkoliikennettä.

| Oire | Mitä tarkistaa |
|---|---|
| Malli ei voi kutsua työkaluja | CamCraft käyttää ehdotettuja muutoksia Ollama-mallille, jolla ei ole työkaluja, ja sinä vahvistat jokaisen. Valitse malli, jolla on työkalut, jotta ne suoritetaan suoraan. |
| Pieni konteksti-ikkuna kadottaa aiempia yksityiskohtia | Työskentele lyhyissä vuoroissa, yksi tehtävä kerrallaan. Pyydä nykyinen työ uudelleen ja tarkista työkalujen vastaukset. Älä pidä keskeneräistä vastausta valmiina muokkauksena. |
| Yhteys hylätty -virhe tai “could not be reached” (ei tavoitettu) | Käynnistä ensin paikallinen ajoympäristö tai sovelluksen kuuntelija. Tarkista tarkka isäntä ja portti. Paneelin paikalliset esiasetukset edellyttävät, että Ollama on portissa 11434. MCP-silta käyttää sovelluksen erillistä porttia, tässä oppaassa 7777. |
| HTTP 401 tai 403 tai hylätty avain | Tarkista nimetty ympäristömuuttuja tai avainnipun tili, palveluntarjoajan käyttöoikeus ja mallin tunnus. Vanhentunut ympäristöavain ohittaa avainnipun. Käynnistä uudelleen, kun olet muuttanut käynnistysympäristöä. Älä liitä avainta keskusteluun. |
| “offline-only mode blocks cloud provider” (vain offline -tila estää pilvipalveluntarjoajan) | Valitse paikallinen esiasetus tai poista valinta Offline only, kun pilvikäyttö on tarkoituksellista. |
| Työkalu hylätään | Lue työkalun ilmoittama syy ja tarkista nykyinen asiakirja. Epäonnistunut työkalukutsu ei ole onnistunut muokkaus. |
| Käynnissä olevaan sovellukseen yhdistetty agentti ei voi avata projektia | Avaa se itse valinnalla File > Open. Käynnissä olevan sovelluksen istunnot eivät salli asiakirjan korvaamista työkalulla `open_project`. |

Jotkin lukutyökalut, kuten `list_features`, hyväksyvät valinnan `compact`, joka pitää vastaukset pieninä, ja paikalliset mallit saavat suppeamman perustyökalujen joukon. Tämä opas kuvaa julkaistut säätimet, valitsimet ja työkalut.

<a id="first-check"></a>

## Ensimmäinen tarkistus

Jos käytät ulkoista asiakasohjelmaa, tarkista ensin sen CamCraft-palvelimen tila ja työkaluluettelo. Työkalujen luettelointi (`tools/list`) ei vaadi mallipyyntöä eikä maksullista palveluntarjoajan kutsua. Jos käytät agentin kehotetta, sen palveluntarjoaja voi laskuttaa kyseisestä keskustelusta:

> Käytä vain CamCraft-palvelinta. Luettele sen työkalut ja kutsu sitten `list_operation_types` argumentilla `{}`. Ilmoita käytettävissä olevat työvaihetyypit. Älä tuo, muokkaa, luo, tallenna tai aja postprosessorilla mitään.

Onnistuminen tarkoittaa, että työkaluluettelo ei ole tyhjä ja että tulos sisältää työvaihetyypit, parametrit ja oletusarvot, ei pelkästään sitä, että malli sanoo muodostaneensa yhteyden. Liitetyssä tilassa kutsu myös `get_job` ja vertaa sen asetusta avoimeen ikkunaan. Tämä vain lukee tietoja. Ikkunattomassa tilassa tyhjä itsenäinen työ on normaalia. Kumpikaan tarkistus ei todista, että koneistusohjelma on turvallinen. Vikatilanteissa käytä kohtaa [Yhteyden vianmääritys](@/guide/automate/mcp.md#connection-diagnostics). Sovelluksen sisäisessä paneelissa käytä yllä olevan palveluntarjoajan käyttöönoton kehotetta, joka vain lukee nykyisen työn; ulkoisen asiakasohjelman määritys ei määritä AI Chat -toimintoa.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
