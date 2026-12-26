+++
title = "Osallistuminen tekoälyagenttien avulla"
description = "Claude Coden käytön aloittaminen CamCraftin parissa, kulku issuesta yhdistämiseen ja se, mitä opimme ajaessamme agentteja useilla koneilla."
weight = 5
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Useimmat CamCraftin muutokset kirjoittavat tekoälyä käyttävät koodausagentit (Claude Code, Codex ja muut), joita osallistujat ajavat omilla koneillaan. Tämä sivu käsittelee käytännön puolta: miten aloittaa, miten työ etenee issuesta `main`-haaraan ja mihin sudenkuoppiin törmäsimme. Itse säännöt ovat tiedostossa [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); jos tämä sivu ja `AGENTS.md` poikkeavat toisistaan, `AGENTS.md` on oikeassa.

Kysymykset ja työn koordinointi hoidetaan [CamCraftin Discordissa](https://discord.gg/bBWjkAgX5).

## Ensimmäinen tuntisi

1. **Tervehdi** [CamCraftin Discordissa](https://discord.gg/bBWjkAgX5): kerro, mikä CNC-kone sinulla on ja minkä parissa haluaisit työskennellä.
2. **Mitä tarvitset:**
   - GitHub-tilin sekä [GitHub CLI](https://cli.github.com/) -työkalun, johon on kirjauduttu (`gh auth login`) - agentit käyttävät sitä issueiden lukemiseen ja PR:ien avaamiseen;
   - [Rustin](https://rustup.rs/) vakaan version ja `git`-työkalun; Linuxissa graafisen käyttöliittymän kääntäminen vaatii lisäksi paketit `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` ja `libx11-dev` (Debian/Ubuntu-nimet);
   - tekoälyä käyttävän koodausagentin. Claude Code vaatii maksullisen Claude-tilauksen tai API-krediittejä; Pro-tilaus riittää alkuun, raskaampaan käyttöön tarvitaan Max-tilaus. Myös muut agentit (Codex ja vastaavat) toimivat - ne lukevat saman tiedoston `AGENTS.md`;
   - vapaata levytilaa: aluksi noin 30 GB, ja lisää jokaista ylimääräistä työpuuta kohti (katso alla).
3. **Forkkaa, kloonaa, käännä:** forkkaa `NeoTech/Camcraft` GitHubissa, kloonaa oma forkkisi, lisää alkuperäinen nimellä `upstream` ja katso sitten, että se käynnistyy:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Ensimmäinen käännös kestää jonkin aikaa; myöhemmät ovat nopeita. `/fork-sync`-taito pitää forkkisi `main`-haaran ja prosessitiedostot projektin tahdissa.
4. **Etsi ensimmäinen issue:** avoimet, varaamattomat bugit, joilla on pienen työmäärän tunniste - [P3/P7-bugit, työmäärä pieni tai keskisuuri](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Lue issue ja sen kommentit ja varaa se sitten kommentilla.
5. **Pyydä agenttiasi tekemään se:** Claude Codessa `/work-issue <number>` ajaa koko alla kuvatun työnkulun. Lue sen PR-luonnos ennen kuin merkitset sen valmiiksi.

## Claude Coden käytön aloittaminen

1. Asenna [Claude Code](https://claude.com/claude-code) ja Rustin vakaa työkaluketju, ja sitten forkkaa ja kloonaa repositorio.
2. Käynnistä Claude Code kloonissa. Se lukee tiedoston `AGENTS.md` automaattisesti, ja hakemistossa `.claude/skills/` olevat projektin taidot ovat käytettävissä kauttaviivakomentoina:
   - `/work-issue` - varaa yksi issue, tee haara uusimmasta `main`-haarasta, korjaa issue lukitsevan testin kanssa, aja nopea testiportti ja avaa PR-luonnos.
   - `/gh-issues` - lue, kirjaa ja päivitä issueita projektin edellyttämällä tavalla.
   - `/gate` - aja jokin testiportin taso.
3. Valinnainen: CamCraftissa on MCP-palvelin (`camcraft-cli mcp`), joten agentti voi ohjata CAM-dokumenttia ilman käyttöliittymää bugin toistamiseksi tai tuloksen tarkistamiseksi ([Tekoäly ja automaatio](@/guide/automate/ai.md)).

Hyvä ensimmäinen tehtävä on `P3`- tai `P7`-issue, jossa on tunniste `effort:low` tai `effort:medium`. Bugit (`P1`-`P3`) ovat aina kaikkein tervetulleimpia.

## Issuesta `main`-haaraan

1. **Katso ensin, mitä on avoinna.** Ennen kuin aloitat, etsi avoimista PR:istä ja issueista samaa muutosta: toinen numero samalle bugille tai PR, joka muuttaa samoja tiedostoja (`gh pr list --state open --json number,title,files`). Jos joku työstää sitä jo, kommentoi siellä sen sijaan, että aloittaisit toisen kopion - kahta saman muutoksen PR:ää ei voida molempia yhdistää.
2. **Valitse ja varaa.** Avoimet issuet muodostavat työlistan, joka on järjestetty prioriteetin mukaan (`P1` ensin; `P?` on keskeytetty, jätä se rauhaan). Varaa issue kommentoimalla `claimed: <who> · <plan>` - kommentti on varaus. Lue kommentit ensin: jonkun toisen voimassa oleva varaus tarkoittaa, että issue on otettu.
3. **Tee haara uusimmasta `main`-haarasta**, yksi issue haaraa kohti, mieluiten yksi git-työpuu issueta kohti.
4. **Korjaa lukitsevan testin kanssa** - testin, joka epäonnistuu ennen korjausta ja menee läpi sen jälkeen. Aja nopea testiportti: `cargo xtask gate quick --base main`.
5. **Avaa PR-luonnos.** Katselmoijat tarkistavat PR:n kuvauksen, joten sisällytä siihen kaikki heti ensimmäisellä kerralla:
   - mitä muuttui, mittaustulokset (luvut, ennen ja jälkeen), lukitsevien testien nimet ja se, mitä *ei* kokeiltu;
   - `Changelog:` ja yksi rivi (tai `none` dokumentaatiolle/testeille);
   - `Fixes #N` (tai `Refs #N` osittaiselle työlle);
   - `Process change: yes`, jos muutit prosessitiedostoa (`AGENTS.md`, `.claude/`, `xtask/`, testiportin skriptit);
   - **ennen/jälkeen-kuvakaappaukset** jokaisesta näkyvästä käyttöliittymämuutoksesta, kuvina forkkisi vain kuvia sisältävässä haarassa (ei koskaan itse PR-haarassa);
   - perustelu jokaiselle uudelle ylimmän tason testibinäärille (tai lisää testi olemassa olevaan testisarjaan).
6. **Merkitse se valmiiksi**, kun testiportti on vihreä ja PR:n kuvaus on täydellinen.
7. **Katselmointi.** Projektin katselmoijat tarkistavat sen: he kääntävät sen yhdistettynä `main`-haaraan, ajavat testit, joihin se vaikuttaa, ja lukevat sen projektin sääntöjä vasten. Muutokset, jotka voivat vaikuttaa postprosessorin tuottamaan G-koodiin, törmäyksiin, simulaatioon tai geometriaan, saavat perusteellisemman turvallisuuskatselmoinnin. Havainnot tulevat takaisin PR-kommenttina; korjaa ne samassa haarassa tavallisella push-komennolla (älä koskaan tee force-pushia).
8. **Yhdistäminen.** Kun katselmointi on puhdas, ylläpitäjät yhdistävät muutoksen. Jos `main` on siirtynyt eteenpäin ja PR:ssäsi on ristiriitoja, yhdistä `main` omaan haaraasi, kun sitä pyydetään - sinun ei tarvitse juosta jokaisen yhdistämisen perässä.

**Sarja alkaa sen muodosta.** Jos ominaisuus vaatii useita pinottuja PR:iä, avaa ensimmäinen ensin ja kerro, että se aloittaa sarjan. Kun se määrää muodon, jonka varaan muut rakentavat (tyyppi, tiedostomuoto, API, projektitiedoston kenttä), sille tehdään suunnittelukatselmointi ennen kuin myöhemmät osat viedään sisään - se on halvempaa kuin viiden PR:n työstäminen uudelleen.

Puuttuvat paperityöt (kuvakaappaukset, `Process change:`, `Changelog:`) ovat yleisin syy toiseen katselmointikierrokseen. Kymmenen sekuntia PR:n kuvaukseen säästää tunnin uudelleenkatselmointia.

## Vinkkejä ja sudenkuoppia

- **Levytila.** Jokaisella työpuulla on oma `target/`-hakemistonsa: 10-25 GB tavallisessa käännöksessä ja 150-200 GB sen jälkeen, kun raskaat release-tilan testikaistat on ajettu siinä. Poista työpuu, kun sen PR on yhdistetty (`git worktree remove`), ja seuraa vapaata tilaa, jos ajat useita agentteja.
- **Käännösvälimuisti.** [sccache](https://github.com/mozilla/sccache) tekee uudesta työpuusta edullisen: `cargo xtask gate` käyttää sitä automaattisesti, kun se on `PATH`-muuttujan polulla. Älä koskaan aseta muuttujaa `CARGO_TARGET_DIR` (se rikkoo työpuiden välisen välimuistin ja sekoittaa crate-paketteja samanaikaisten käännösten kesken). Jos käännökset jumittuvat, sccache-palvelin voi olla jumissa: aja `sccache --stop-server` ja käännä uudelleen.
- **Yksi testiportti työkopiota kohti.** Älä tee pull-komentoa tai vaihda haaraa työkopiossa, kun testiportti on siellä käynnissä; anna jokaiselle samanaikaiselle työlle oma työpuunsa.
- **Pitkät komennot.** Käännökset ja testiportit kestävät minuutteja. Aja ne taustalla (tai aliagentissa) sen sijaan, että ne tukkisivat istunnon.
- **Viat, jotka eivät ole sinun.** Jos raskas testi epäonnistuu, tarkista se ensin puhtaalla `main`-haaralla: vika, joka esiintyy myös `main`-haarassa, ei estä PR:ääsi.
- **Windows.** Repositorio lukitsee LF-rivinvaihdot (`.gitattributes`). GPU:ta käyttävät käyttöliittymätestit voivat olla epävakaita hybridigrafiikkaa käyttävissä kannettavissa (kaksi näytönohjainta).
- **macOS.** Oletusarvoinen APFS-taltio ei erottele isoja ja pieniä kirjaimia: testit, jotka luovat tiedostoja, joiden nimet eroavat vain kirjainkoon osalta, käyttäytyvät siellä eri tavalla.

## Useampi kuin yksi tietokone

Agentit skaalautuvat hyvin usealle koneelle, jos jokainen kone ajaa omaa pientä työjoukkoaan:

- **Jono konetta kohti.** Tekstitiedosto, jossa on työt (`work N`, `review N`, `fixup N`) ja samanaikaisten töiden enimmäismäärä; silmukka käynnistää seuraavan työn, kun paikka vapautuu. Koordinoiva istunto täyttää jonoja SSH-yhteyden yli.
- **Yksi työpuu ja yksi `target/`-hakemisto työtä kohti.** Jaetut käännöshakemistot korruptoivat toisensa.
- **Vältä päällekkäistä työtä.** Ennen kuin lisäät katselmoinnin tai korjauksen jonoon, tarkista, ettei mikään muu kone jo aja sellaista samalle PR:lle ja commitille. Kaksi katselmoijaa samassa työpuussa kirjoittavat toistensa päälle.
- **Sovita työ koneelle.** Suuret PR:t (tarkistusajot, joissa on 1,000+ testivaihetta eli vähintään tuhat) kuuluvat nopeimmille koneille; pienet katselmoinnit voi ajaa missä tahansa.
- **Annostele tilausten käyttöä.** Anna jokaiselle tekoälytilaukselle viikkobudjetti ja jaa se viikon ajalle, jotta kiireinen päivä ei kuluta sitä loppuun; anna halvat työt (issueiden lajittelu, issueiden läpikäynnit, selvitystyöt) halvemmille malleille.

## Aliagenttien käyttö

- Anna **aliagenttien** ajaa tarkistusajot, katselmoinnit ja selvitystyöt sillä aikaa, kun pääistunto jatkaa suunnittelua; niiden tulokset palaavat lyhyenä yhteenvetona.
- **Älä koskaan katselmoi omaa muutostasi** sen kirjoittaneella agentilla – riippumaton katselmoija löytää sen, minkä tekijän konteksti kätkee.
- Käytä **vahvempaa mallia turvallisuustason työhön** (työstöradat, postprosessorit, simulointi, geometria) ja halvempia malleja asiakirjatarkistuksiin ja issueiden lajitteluun.
- Pidä aliagenttien toimeksiannot täsmällisinä: issuen tai PR:n numero, mitä pitää tarkistaa ja mihin ei saa koskea.

## Etkö ole koodari? Tapoja auttaa ilman agenttia

### Issuet ovat työjono

Jokainen CamCraftiin liittyvä työ on avoin [GitHub-issue](https://github.com/NeoTech/Camcraft/issues): viat, ominaisuudet, selvitystyöt ja dokumentaatio. Erillistä tiekarttaa ei ole. Tämä tarkoittaa, että issuelistalle apu päätyy, vaikka et kirjoittaisi koodia:

- **Lue ja kommentoi.** ”Näen tämän myös, koneella <machine>, versiossa X” tai malli, joka näyttää ongelman, tekee issuesta helpomman korjata ja nostaa sen tärkeysjärjestyksessä.
- **Tee hyviä issueita.** Käytä malleja (vika, työstörata, UI/UX, ominaisuus). Hyvässä vikailmoituksessa on: mitä teit, mitä tapahtui, mitä odotit, CamCraft-versio, koneesi ja ohjauksesi sekä projektitiedosto (`.cc`) tai malli, jos voit jakaa sen. Yksi ongelma issueta kohti.
- **Tarkista korjaukset.** Kun issuessa lukee ”fixed in PR #N” (korjattu kyseisessä PR:ssä), korjauksen kokeileminen omalla koneellasi ja tuloksen kommentoiminen on todellista apua.

### Osallistu suunnittelemalla

Testikappaleet ovat arvokkaita: todelliset muodot löytävät todellisia vikoja. Jos suunnittelet kappaleita (SolidCraftilla tai millä tahansa CAD-ohjelmalla):

- Jaa **omia** mallejasi tai malleja, joiden lisenssi sallii sen, sen issuen yhteydessä, jonka ongelman ne näyttävät (liitä STEP-tiedosto tai `.cc`-projekti, jossa malli on).
- Kappale, jonka ”pitäisi olla helppo, mutta CamCraft hylkää sen tai lastuaa sen väärin”, on parasta lajia. Kerro, mitä odotit tapahtuvan.
- Älä lataa palveluun toimittajien CAD-malleja tai ladattuja malleja, joiden lisenssi kieltää jakamisen; kuvaile muoto sen sijaan.

## Minulla on CNC-kone – miten saan sen toimimaan CamCraftissa?

1. **Tarkista, mitä on jo olemassa.** CamCraftin mukana tulee konetiedostoja hakemistossa [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) ja postprosessoreita (G-koodin murteita) hakemistossa [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak ja muita. Jos ohjauksesi murre on mukana, valitse samankaltainen konetiedosto ja aseta koneesi liikealueet – voit aloittaa jo tänään.
2. **Jos CNC-konettasi ei ole mukana**, avaa issue (tai kysy Discordissa) otsikolla `Machine: <make model>` ja ilmoita:
   - ohjaus ja sen versio (esimerkiksi ”Mach3”, ”LinuxCNC 2.9”, ”Fanuc 0i-MF”);
   - liikealueet X-, Y- ja Z-suunnassa sekä tuumat tai mm;
   - karan pyörimisnopeuden alue, työkalunvaihtaja tai käsin tehtävät työkalunvaihdot, lastuamisneste, kosketusjärjestelmä;
   - mitä nollapisteen siirtoja käytät (G54...);
   - lyhyt ohjelma, jonka ohjauksen tiedetään hyväksyvän ja jonka olet kirjoittanut käsin tai ottanut ohjauksen käyttöohjeesta.
3. **Ensimmäinen lastu on tyhjä lastu ilmassa.** Aja jokainen uusi ohjelma kappaleen yläpuolella (tai ohjauksen simulaattorissa), ennen kuin lastuat metallia tai puuta, ja kerro, mitä ohjaus teki – hälytykset, rivi, jolle se pysähtyi, ja kaikki odottamaton.

## Puhdas huone: mitä voimme käyttää ja mitä emme

CamCraft on puhtaan huoneen projekti: se rakennetaan vain julkisten standardien, ohjausten ja koneiden käyttöohjeiden, yleisen koneistustietämyksen ja omien testiemme pohjalta – ei koskaan toisen CAM-tuotteen koodin tai sen tuottaman aineiston pohjalta. Näin projekti pysyy vapaasti käytettävänä ja jaettavana. Käytännössä:

- **Tervetulleita:** omat mallisi ja projektitiedostosi; käsin kirjoittamasi ohjelmat; ohjausten ja koneiden käyttöohjeet; julkiset G-koodin viiteaineistot (RS-274, ISO 6983); mittaukset ja valokuvat omalta koneeltasi.
- **Älä lähetä:** toisen CAM-ohjelman (esimerkiksi Fusion 360 tai HSMWorks) tuottamaa G-koodia tai postprosessoreita, niiden työkalukirjastoja, kuvakaappauksia niiden valintaikkunoista tai niiden ohjeista kopioitua tekstiä. Emme voi lukea sellaista edes esimerkkinä siitä, ”miltä tämän pitäisi näyttää”. Kuvaile sen sijaan haluamasi toiminta omin sanoin.

## Agenttisi auttaa muussakin kuin koodissa

Kysy siltä tavallisin sanoin aina, kun jokin on esteenä:

- **Selitä vaihe.** ”Mitä tämä katselmointikommentti pyytää minua tekemään?”, ”Mitä tämä virhe tarkoittaa?”, ”Käy tämä issue läpi kanssani.”
- **Kuvakaappaukset.** Se voi rajata kuvakaappauksen olennaiseen kohtaan tai renderöidä CamCraftin paneelin ilman näyttöä käyttöliittymän testikehyksen avulla – kätevää ennen/jälkeen-kuviin, joita käyttöliittymämuutos vaatii.
- **Kirjoita se puhtaaksi.** Muokkaa havaintosi selkeäksi vikailmoitukseksi, PR:n kuvaukseksi tai kommentiksi, jossa on katselmoijien etsimät tiedot.
- **Lue käyttöohje puolestasi.** Etsi ohjauksesi käyttöohjeesta olennainen kohta tai tarkista lyhyt G-koodiohjelma rivi riviltä.
- **Tarkista ennen lähettämistä.** ”Onko PR:ni kuvaustekstissä kaikki, mitä katselmoijat haluavat?”

## Jos jokin on epäselvää

1. Kysy ensin agentiltasi – se on lukenut projektin säännöt.
2. Kysy [CamCraftin Discordissa](https://discord.gg/bBWjkAgX5). Mikään kysymys ei ole liian pieni.
3. Jos tämä sivu tai opas on epäselvä, se on vika: kerro siitä Discordissa tai avaa issue. Korjaamme mieluummin dokumentaatiota kuin menetämme auttajan.

## Olemme kaikki vapaaehtoisia

Jokainen täällä antaa omaa aikaansa, ja jokainen pienikin panos auttaa: kommentti, testi omalla koneellasi, kirjoitusvirheen korjaus, vian näyttävä malli, PR. Ole kärsivällinen – katselmointi voi kestää muutaman tunnin tai yhden päivän. Ole ystävällinen – oleta hyviä aikeita, kiitä ihmisiä ja kohdista palaute työhön, älä henkilöön. Uudet auttajat ovat aina tervetulleita.

## UKK

**En osaa Rustia. Voinko silti auttaa?** Kyllä. Agentti kirjoittaa Rust-koodin; sinä ohjaat sitä, luet, mitä se sanoo tehneensä, ja tarkistat, että tulos tekee sen, mitä issue pyytää. Paljon apua tarvitaan myös ilman mitään koodia: koontiversion testaaminen todellisella koneellasi ja ohjauksellasi, mallin ja virheellisen G-koodin lähettäminen, postprosessorin tarkistaminen ohjauksesi käyttöohjetta vasten, julkaisuversion kokeileminen ja sen kertominen, mikä hämmensi sinua, tai oppaan parantaminen.

**AGENTS.md on pitkä. Täytyykö minun lukea se?** Ei – agenttisi lukee sen. Aloita yllä olevasta kohdasta ”Ensimmäinen tuntisi”. Kun katselmoinnissa pyydetään jotakin, kommentti kertoo, mitä ja miksi.

**Pelkään, että rikon jotakin.** Et voi rikkoa `main`-haaraa: jokainen muutos kulkee PR:n, katselmoinnin ja testien kautta, eikä mikään päädy koneelle ilman niitä. Luonnos-PR, joka ei johda mihinkään, ei maksa mitään; sulje se ja kokeile toista issueta.

**Agenttini lähti väärään suuntaan.** Pysäytä se, katso, mitä se muutti (`git diff`), ja joko ohjaa se takaisin tai aloita alusta uudessa haarassa. Pidä issuet pieninä: yksi vika, yksi PR.

**Paljonko se maksaa, ja paljonko aikaa se vie?** Pieni korjaus on yleensä yksi agentti-istunto ja tunti tai kaksi omaa huomiotasi päivän mittaan hajautettuna (katselmointi tapahtuu sillä aikaa, kun teet muuta). Valitse aluksi `effort:low`- tai `effort:medium`-issueita; ne kuluttavat vähiten tekoälytilaustasi.

**Tietokoneeni on pieni tai hidas.** Työstä yhtä issueta kerrallaan yhdessä työpuussa (worktree), asenna sccache ja poista työpuut, kun niiden PR:t on yhdistetty. Testaaminen ja raportointi auttavat yhtä paljon kuin koodi.

**Minulla on CNC-kone mutta ei kehitysympäristöä.** CNC-koneiden omistajat ovat hyödyllisimpiä auttajia: todelliset ohjaukset paljastavat sen, mitä testit eivät voi paljastaa. Katso yltä ”Minulla on CNC-kone” ja kerro Discordissa, mitä sinulla on; lähetämme pieniä ohjelmia tarkistettaviksi (aja aina ensin tyhjänä lastuna ilmassa tai kuiva-ajona).

**Olen aivan hukassa kaiken keskellä. Mistä edes aloitan?** Tervehdi Discordissa ja kerro, mitä sinulla on ja mistä pidät. Joku osoittaa sinulle yhden pienen tehtävän. Jokainen osallistuja täällä on aloittanut yhdestä pienestä issuesta.

## Missä keskustella

- [CamCraftin Discord](https://discord.gg/bBWjkAgX5) – kysymykset, testikoneet, koordinointi.
- [craftydevs.org](https://www.craftydevs.org/) – CamCraft ja SolidCraft, avoimen lähdekoodin CAM- ja CAD-pari, sekä linkit kummankin projektin sivustoon, GitHubiin ja tilannenäkymään.

Kiitos SolidCraftin osallistujan oppaalle, jonka ideat ”katso ensin, mitä on avoinna”, ”käynnissä minuuteissa” ja ”sarjan ensimmäinen PR” olemme mukauttaneet tänne (Apache-2.0).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
