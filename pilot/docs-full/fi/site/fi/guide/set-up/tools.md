+++
title = "Työkalut ja työkalukirjastot"
description = "Luo työkaluja, määritä pitimet ja työkalun numerot sekä tuo ja vie CamCraft-työkalukirjastoja."
weight = 3
aliases = ["guide/tools/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

<a id="create-and-edit-a-tool"></a>

## Työkalun luominen ja muokkaaminen

Avaa {{ <icon name="tools" /> }} **Tools** valintanauhan vasemmasta reunasta. Valitse **New...**, sitten **New tool…**, anna työkalulle yksilöllinen nimi ja valitse sen tyyppi. Syötä sen terän, lastu-urien, varren, pitimen, pyörimisnopeuden ja syötön arvot. Tallenna työkalu valitsemalla **Add tool**.

**Tools** avaa erillisen **Tool library**-ikkunan, ei telakoitua paneelia. Voit pitää sen avoinna näkymäalueen vieressä, kun Properties näyttää jotakin muuta kohdetta. Vanha Tool library -telakkavälilehti on poistunut. Myös **View > Tool library…** avaa ikkunan. Valitse **Cutting tools** -välilehdellä **Document** nähdäksesi työn työkalut tai **Catalog** nähdäksesi sisäänrakennetut työkalut. Työkalun tyypin ja nimen suodattimet koskevat molempia lähteitä. **My library** näyttää omat työkalukomponenttisi (katso [Työkalukomponentit ja pinot](#tool-components-and-stacks)).

Ikkunassa on jokaisella sivulla yksi ylätunniste ja yksi alatunniste. Ylätunnisteessa ovat paluutie, sivun nimi sekä välilehdet **Cutting tools** ja **Holders**. Alatunnisteessa näkyvät vihje ja sivun painikkeet: luettelossa **Close** tai avoimessa työkalussa **Duplicate**, **More**, **Revert** ja **Apply**. Uudessa työkalussa ovat siinä **Cancel** ja **Add tool**.

**Duplicate** ei ole käytössä, kun muokkaimessa on luonnos, jota et ole ottanut käyttöön: työkalun kentät, pitimen valinta tai Custom holder -ääriviiva, tuotu tai uudelleen sijoitettu runko tai komponenttipino, joka poikkeaa tallennetusta. Osoitinvihje nimeää jokaisen luonnoksen, jossa on käyttöön ottamattomia muutoksia. **Apply** ottaa ne kaikki käyttöön. Käytöstä poistetun painikkeen napsauttaminen ei tee mitään, ja luonnos säilyy. Kun olet ottanut luonnoksen käyttöön, Duplicate toimii taas. Kohdan **More** alla olevat **Export…** ja **Save to My tools** odottavat samasta syystä: ne kirjoittavat tallennetun työkalun, eivät kirjoittamiasi arvoja.

Työkaluluettelossa on yksi otsikkorivi, jolla on yksi hakukenttä, **Search tools**. Haku lukee nimen, tyypin, halkaisijan, pitimen, työkalun numeron, osanumeron ja toimittajan. Otsikossa näkyy "N of M tools" (N/M työkalua). Vasemman reunan sivupalkki näyttää kaikki työkaluluokat. Luettelossa on **Recipes**-sarake ja **in document** -sarake.

Lajittele luettelo napsauttamalla sarakeotsikkoa: ensimmäinen napsautus lajittelee järjestykseen A:sta Z:aan, seuraava Z:sta A:han, ja kolmas palauttaa alkuperäisen luettelojärjestyksen. Otsikot **T**-sarakkeesta **Recipes**-sarakkeeseen lajittelevat; piirros- ja merkintäsarakkeet eivät. Lajittelu muuttaa vain näkymää: se ei muuta yhtäkään työkalua eikä lisää mitään Undo-historiaan.

Document-luettelossa **Holder**-sarake kertoo, mikä pidin työkalulla on:

| Pidin | Työkalulla on | Mittapituus |
|---|---|---|
| Nimi, esimerkiksi "BT40 ER32 x 115" | kirjastopidin | mittapituus ja siihen lisätty ulkonema |
| **Drawn** | piirretty pidinprofiili | **Unknown** |
| **Body** ja tiedostonimi | tuotu runko | **Unknown**, tai sorvityökalun rungolla ajatusviiva |
| **Assembly** | komponenttipino | ajatusviiva: avaa työkalu nähdäksesi sen pinon |
| **No holder** | ei pidintä | ajatusviiva |

Piirretty profiili ja tuotu runko eivät ilmoita mittapituutta, eikä CamCraft arvaa sitä ääriviivasta. Osoita Holder-solua nähdäksesi, mitä törmäystarkistukset käyttävät. Jyrsintätyökalulle, jolla on **No holder**, ne käyttävät työkalun mittojen mukaista pidinlieriötä, ja teksti ilmoittaa sen koon.

Muuta dokumentin työkalua tässä ikkunassa valitsemalla se Document-luettelosta ja valitsemalla **Edit...**. Työkalu vie koko ikkunan, ja sen piirros on kenttien vieressä; **‹ List** palaa luetteloon. Kentät ovat osioissa **Tool**, **Geometry**, **Holder**, **Cutting data** ja **Details** (materiaaliryhmä ja luettelotiedot). Muuta kenttiä ja valitse **Apply**: numerot, pidin ja nimi ovat yksi kumoamisaskel. Jos jokin niistä hylätään, mitään ei tallenneta ja jokainen kirjoitettu arvo säilyy. Kun poistut työkalusta painikkeella **‹ List**, toiselle sivulle tai painikkeella **Close**, muutoksesi otetaan myös käyttöön. **Revert** hylkää ne. Ikkuna pitää oman luonnoksensa; siihen kirjoittaminen ei korvaa erillistä Properties-luonnosta. Työkalun valitseminen ikkunassa ei vaihda Properties-paneelin kohdetta.

Avoin työkalu näyttää nimen, työkalun numeron, lastu-urat, kierukkakulman, työkalun materiaalin ja keskeltä lastuavuuden. Se näyttää myös ulkoneman ja siitä saatavan mittapituuden. Kiinnitysalueen tarkistus ilmoittaa, kun työkalun varsi on pitimen kiinnitysalueen ulkopuolella. Ulkonema seuraa työkalun pitimen ulkopuolella olevaa pituutta (lastu-urat ja varsi yhteensä), kunnes kirjoitat oman mittasi. Se ei voi koskaan olla tätä pituutta suurempi: sivu ilmoittaa siitä, kun lyhyempi työkalu pienentää sitä. Oletusnäkymä on mittakaavassa oleva työkalun sivupiirros.

Kun lisäät työkalun koneelle, jossa on varattuja makasiinipaikkoja, ikkuna näyttää saman seuraavan työkalun numeron, jonka **Add tool** antaa. Jos koneen kaikki kosketusjärjestelmän paikat ovat käytössä, saat hylkäysilmoituksen, joka kertoo, mitä tehdä. Jos työkalun pyörimisnopeus on kiinnitetyn koneen karan pyörimisnopeusalueen ulkopuolella, ikkuna ja MCP:n `add_tool`-työkalu varoittavat heti. Konetarkistus nimeää korjauksen: muokkaa työkalun pyörimisnopeutta tai ota lastuamistiedot käyttöön.

Voit edelleen valita dokumentin työkalun selaimessa ja muokata sen asetuksia Properties-paneelissa. **Edit tool shape** avaa nykyisen muotoikkunan; jos Properties näyttää toista työkalua, se siirtyy ensin tähän työkaluun muodon muokkausta varten. Muokkaukset ja tuonnit tallentuvat kumoamishistoriaan. Geometrian muutos voi tehdä työkalua käyttävät työvaiheet vanhentuneiksi. Generoi nämä työvaiheet uudelleen ennen postprosessointia.

Työkalukirjaston ikkunan **Catalog**-lähde tarjoaa sisäänrakennettuja työkaluja. Kopioi työkalu dokumenttiin valitsemalla **Add** saatavilla olevan nimikkeen vierestä. Kopiota voi sen jälkeen muokata. Editorin **Details**-osio tallentaa materiaaliryhmän, osanumeron, toimittajan, pinnoitteen ja huomautukset; kierukkakulma on **Geometry**-osiossa. Ne kulkevat työkalun mukana projektissa ja kirjastossa. Tuonti yhdistää työkalut nimen, ei osanumeron, perusteella.

Kierretappiin tallentuu sen kätisyys. Kierretapin editorissa on **Left-hand tap** -valintaruutu. Rivin vihje kertoo, että postprosessori, joka ei ilmoita ominaisuutta `leftHandTapping`, hylkää tämän kierretapin postprosessoinnissa. Vanhemmat työkalut ovat oikeakätisiä. Haas-postprosessori kirjoittaa vasenkätisen jäykän kierteityksen koodina G74 M04:n ollessa voimassa. Mikään muu sisäänrakennettu postprosessori ei kirjoita vasenkätistä kierteitystyökiertoa, joten CamCraft hylkää niissä vasenkätisen kierretapin postprosessoinnissa, ennen kuin yhtään NC-tiedostoa kirjoitetaan. Ilmoituksessa mainitaan työvaihe: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Oikeakätinen tuloste ei muutu. Kätisyys kulkee työkalun mukana projekteissa, työkalukirjastoissa ja kumoamisessa.

Myös terään tallentuu sen kätisyys. Jokaisella karaa pyörittävällä työkalutyypillä on **Left-hand cutter (M4)** -rivi. Vasenkätinen terä tuottaa postprosessoinnissa koodin `M4`. Postprosessori, joka ei pysty pyörittämään karaa vastakkaiseen suuntaan, hylkää vasenkätisen terän sekä luontivaiheessa että postprosessoinnissa ja mainitsee terän nimeltä. Kätisyyden muutos tekee työkalua käyttävät työvaiheet vanhentuneiksi. Projekti, jossa on vasenkätinen terä, vaatii projektitiedoston version 83 tai uudemman.

Avaa `Tool shape: <name>` valitsemalla **Edit tool shape**. Ensimmäisenä on työkalunpidinkirjasto, ja sen jälkeen **Body**- ja **Profile**-välilehdet. Runkojen tuonteja ja piirrettyjä profiileja muokataan siellä; työkalun asetukset pysyvät Properties-paneelissa. **Close** sulkee muotoikkunan ja säilyttää työkalun.

Sivuesikatselu piirtää törmäystarkistuksen käyttämät työkalunpitimen vyöhykkeet. Jos et ole muuttanut koneen oletuspidintä, esikatselu sisältää myös tarkistusten käyttämän varovaisen vähimmäisrajan, parametrien mukaisen sylinterin. Rungon 3D-näkymä tulee näkyviin, kun Pick-painike on aktivoituna kärjen tai akselin poimintaa varten.

Työkalukirjaston ikkunan 3D-esikatselu piirtää kierukkamaiset lastu-urat jokaiseen työkaluun, jossa on lastuava osa: varsi-, pallopää- ja toroidijyrsimiin, kartiojyrsimeen (viistejyrsimeen), kiilaura-, T-ura-, lohenpyrstö- ja tikkukaramelliteriin, muotojyrsimeen, kierrejyrsimiin, kierukkaporaan ja kierretappiin. Lastu-urien lukumäärä ja kierukkakulma tulevat työkalusta. Sorvityökalut, kosketusjärjestelmä, elektrodi sekä säde- ja lankatyökalut säilyttävät yksinkertaisen pyörähdysmallin. Lastu-urat ovat pelkkä kuva: törmäys-, ylileikkaus- ja verifiointitarkistukset, simulointi ja työstöradat käyttävät työkalun koko pyörähdysverhokäyrää. Teema värittää työkalunpitimen, työkalun varren ja lastu-urat avaimilla `tool_model_holder`, `tool_model_shank` ja `tool_model_flute`.

**Waterjet nozzle** on vesileikkauskoneiden työkalutyyppi (katso [Konetyypit](@/guide/check-and-post/machines.md)).

**T-ura-, kiilaura- ja lohenpyrstöterät** lastuavat vastahellityksen [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut) -työvaiheella. Halkaisija on pään halkaisija, kierukkauran pituus on pään korkeus, ja varren halkaisija ja pituus ovat kaulan mitat. Lohenpyrstöterällä on myös **Flank angle**, joka on sen pohjapinnan ja kylkipinnan välinen kulma, sekä **Corner radius**, joka on sen kärkinurkan säde. Pää on levein tämän nurkan ekvaattorin kohdalla, yhden kulman pyöristyssäteen verran kärjen yläpuolella; kulman pyöristyssäde 0 tarkoittaa terävää nurkkaa. Vastahellityksen geometria, ylileikkaustarkistukset ja aihion simulointi lukevat kulman pyöristyssäteen, ja työkalun editori näyttää sen.

**Lollipop cutter** on terä, jossa on pallopää kapeamman kaulan päässä. Halkaisija on pallon halkaisija. Kierukkauran pituus ilmoittaa, missä kaula lähtee pallosta, ei pallon korkeutta: pallo jatkuu yhden halkaisijan verran kärjen yläpuolelle. 10 mm:n pallo, jossa on 4 mm:n kaula, hyväksyy kierukkauran pituuden 5 mm:stä noin 9.583 mm:iin; kierukkauran pituus 10 mm hylätään. Varren halkaisija ja pituus ovat kaulan mitat, ja ilmoitetun terän täytyy sisältää koko pallo. Ylileikkaustarkistukset ja aihion simulointi arvioivat koko pallon.

**Centre cutting** ilmoittaa, voiko terä tehdä pistoliikkeen materiaaliin. Aseta se todellisen työkalun teknisten tietojen mukaan. Sorvaustyökaluilla on lisäksi suuntausasetukset tai hipaistun nurkan asetukset. Ne kuvaavat koneella hipaisemalla mitatun pisteen; katso [Sorvaus](@/guide/operations/operations-turning.md).

### Luettelon sorvityökalut

Sisäänrakennetun luettelon viisi sorvityökalua (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` ja `TD-1732-60`) ilmoittavat työkalun materiaaliksi kovametallin, joten lastuamistietojen ehdotukset toimivat niille. `TN-1600-0R8` alkaa nopeudella 2500 rpm, joka on Tormach 15L Slant-PRO -koneen karan rajan sisällä, joten ensimmäinen tasosorvaustyövaihe kyseisellä koneella läpäisee postprosessoinnin.

## Puun ja muovien lastuamistiedot

Avaa työvaiheen **Feeds**-välilehdellä **Cutting data** ja valitse **Workpiece material**. Vaihtoehtoja ovat muun muassa **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** ja **HDPE**. Luettelossa on myös metalli **Copper (C11000)**, jolla on omat lastuamistietorivinsä. Ilmoita myös työkalun **Tool material** ja **Flutes**. Ehdotus näyttää lastuamisnopeuden, hammassyötön, karan kierrosluvun (rpm) ja syötön. **Apply suggestion** kirjoittaa karan ja syötön arvot yhtenä kumottavissa olevana muutoksena; ota ensin käyttöön tai peru mahdolliset muut muokkaukset työvaiheen sivulla.

Jos teet esimerkiksi vaneriin taskua kovametallisella varsijyrsimellä, valitse Plywood, Carbide ja terän todellinen lastu-urien lukumäärä. Lue ehdotettu kierrosluku (rpm) ja syöttö sekä mahdolliset koneen rajoja koskevat huomautukset ennen käyttöönottoa. Yläjyrsimen materiaalitaulukot valitsevat hammassyötön terän halkaisijan perusteella. Karan raja muuttaa ehdotettua kierroslukua ja laskee syötön uudelleen tällä kierrosluvulla, jotta hammassyöttö säilyy; näytössä kerrotaan, kun näin tapahtuu. Nämä ovat lähtöarvoehdotuksia: tarkista ne terän ja koneen teknisistä tiedoista.

Jos materiaali, työkalun materiaali tai lastu-urien lukumäärä puuttuu, tuloksena on **No suggestion** ja syy. Anna mainittu tieto; CamCraft ei arvaa sitä. Työkalun editorin **Cutting data**-ryhmässä on myös **Add material row**, jolla voit tallentaa omat kierrosluvun (rpm) ja syötön arvot kullekin materiaalille. **Apply** tallentaa nämä rivit. Jos materiaali toistuu tai kierrosluku tai syöttö ei ole positiivinen, arvot hylätään ja ilmoituksessa mainitaan työkalun nimi. Rivit ja materiaalivalinta kulkevat projektin mukana.

## Reseptit

Työkalukirjaston ikkunassa avoimen työkalun **Cutting data**-osiossa on yksi resepti kutakin työkappaleen materiaalia kohti. Resepti on työkalun karan pyörimisnopeus ja syöttö kyseiselle materiaalille. Osion yläosassa tämä selitetään. Aihion materiaalin rivillä on tähti. Jokaisella rivillä näkyvät myös lastuamisnopeus ja hammassyöttö, jotka saadaan rivin pyörimisnopeudesta ja syötöstä.

- **Add material…** lisää rivin materiaalille, jolle työkalulla ei ole riviä.
- **Suggest feeds and speeds** täyttää rivin lastuamistietotaulukoista.
- **Copy recipes from tool…** kopioi toisen työkalun rivit.

Säilytä rivit valitsemalla **Apply**. Tarkista jokainen ehdotettu arvo terän ja koneen teknisistä tiedoista.

<a id="holders-and-profiles"></a>

## Työkalunpitimet ja profiilit

Jyrsintätyökalu, jolla ei ole mukautettua runkoa, käyttää työkalunpitimen sylinteriä, jonka halkaisija ja pituus on ilmoitettu. Editorin **Profile**-välilehdellä ovat **Draw holder** ja **Draw cutter**. Mukautettu työkalunpitimen profiili on taulukko, jossa on aksiaaliset sijainnit, säteet ja valinnaiset kaarisäteet. Tallenna se valitsemalla **Apply profile**. **Draw cutter** muokkaa terän, kaulan ja varren ääriviivaa; tallenna ääriviiva valitsemalla **Apply cutter**.

Työkalunpitimen profiilin alapuolella oleva **Holder library** tarjoaa sisäänrakennetut BT30-, BT40-, CAT40- ja Tormach TTS -pitimet sekä suoravartiset pitimet. Valitse **Library holder**, aseta mittapituus ja ulkonema ja valitse **Apply holder**. Mittapituus mitataan karan mittalinjasta työkalunpitimen nokkaan. Ulkonema mitataan työkalun kärjestä työkalunpitimen nokkaan. Valitsin tarkistaa, että työkalun varsi sopii valittuun kiinnittimeen. Työkaluun tallentuu käyttöön otettu työkalunpidin kirjastonimellään, ja Properties näyttää kyseisen nimikkeen työkalunpitimen halkaisijan ja pituuden. Profiilitaulukko näyttää sen ääriviivan. Jos muokkaat pistettä ja valitset **Apply profile**, työkalunpitimestä tulee mukautettu profiili.

Kirjaston työkalunpidin on viittaus: sen nimikkeen nimi, mittapituus ja ulkonema kulkevat työkalun mukana. Korjattu kirjaston nimike päivittyy siten työkaluihin, jotka viittaavat siihen nimellä. Tuntematon nimike tai virheellinen sovite hylätään, ja ilmoituksessa se mainitaan nimeltä; CamCraft ei korvaa sitä toisella työkalunpitimellä. Muuttamattoman ääriviivan käyttöönotto säilyttää viittauksen. Pisteen muokkaaminen tekee pitimestä mukautetun.

**Yhteensopivuuden rikkova tiedostomuutos:** työkalunpidinviittaukset vaativat projektimuodon version 70 tai uudemman sekä `.camtools`-version 4 tai uudemman. Vanhemmat koontiversiot, jotka tukevat vain projektiversiota 69 tai työkalukirjaston versiota 3, hylkäävät nämä uudemmat tiedostot. Vanhempi piirretty kopio latautuu mukautettuna profiilina, jolla on sama ääriviiva. Vanhempi työkalunpitimen sylinteri säilyttää omat mittansa; kumpaakaan ei muunneta huomaamatta kirjastoviittaukseksi.

Työkalunpidinkirjastossa on nyt enemmän kartioita ja työkalunpitimiä:

- HSK-A63-, HSK-F63-, HSK-E40-, HSK-E32-, HSK-A100-, HSK-A80-, HSK-A125-, HSK-A50-, HSK-A40-, HSK-E25-, SK30-, SK40- ja yläjyrsimen ISO30-pitimet, joista jokaiseen on saatavana ER-kiinnitysholkki-istukat ja Weldon-sivulukituspitimet. Jokainen HSK-kartio on myös karakiinnitys, jonka konetiedosto voi nimetä.
- BT50- ja CAT50-pitimet ER- ja Weldon-nokilla.
- SK50-pitimet (ER16–ER50, Weldon) sekä ER50-kiinnitysholkki-istukat BT40-, CAT40-, SK40-, BT50-, CAT50- ja SK50-kartioille.
- DIN 69882-8 -kutisteistukat jokaiselle kartiolle paitsi TTS, HSK-A125 ja HSK-E25. Valitsin ryhmittelee ne yhdeksi "<taper> Shrink" -kohdaksi, esimerkiksi "HSK-A100 Shrink".
- Hydrauliset paisuntaistukat HSK-A63-kartiolle, 6–32 mm:n rei'ille. Valitsin näyttää yhden rivin, "HSK-A63 Hydraulic". Runko piirretään yhtenä suorana sylinterinä, joka on todellista istukkaa leveämpi, joten tarkistus erehtyy tarvittaessa turvalliseen suuntaan.
- Sisäänrakennetut ER-kiinnitysholkit koosta ER11 kokoon ER40. Sisäänrakennettu ER-istukka, kiinnitysholkki ja sisäänrakennettu umpinainen työkalu muodostavat työkalupinon.

Tool library -ikkunan **Holders**-välilehti avaa **Holders**-sivun. Sen hakukenttä **Search taper, clamp, size or name** hakee kartiosta, kiinnitystavasta, koosta ja nimestä. Kirjaston pitimet ovat kartioittain omissa taitettavissa osioissaan, ja omat pitimesi ovat omassa luettelossaan. Napsauta pidintä tai paina Enter tai Space kohdistetulla rivillä, niin näet sen tiedot ja sitä käyttävät työkalut. Sisäänrakennettua pidintä ei voi muokata. Valitse **Copy as user holder**, niin saat pitimen, jota voit muokata. Käyttäjän pidin avautuu lomakkeelle: kartio, kiinnitystapa, kiinnitysalue, mittapituus ja halkaisijat. Piirros näyttää karan nenän ja työkalunvarsien alueen. **Apply** päivittää jokaisen pidintä käyttävän työkalun yhtenä kumottavana vaiheena. CamCraft hylkää muokkauksen, joka rikkoo työkalun sovitteen, ja mainitsee työkalun nimeltä.

Lomakkeella **Body diameter** on rungon levein teräsosa laipan alapuolella. Vain kutistepitimessä sitä voi muokata: ER- tai Weldon-runko on yhtä leveä kuin sen nenä, joten muokkaa niissä kohtaa **Nose diameter**. **Largest diameter** on vain luettavissa, ja se näyttää piirroksen arvon: laipan tai rungon sen mukaan, kumpi on leveämpi. Kutistepidintä, jonka rungon laippa peittää, ei voi lukea takaisin rungolla, joka on pienempi kuin sen teräs: lomake ja MCP-työkalu `edit_user_holder` hylkäävät sen ja mainitsevat sen nimeltä, tai pidin avautuu komponenttieditorissa.

**Export…** kirjoittaa asiakirjan käyttäjän pitimet pidintiedostoon (`.camcomponents`). **Import…** lukee tällaisen tiedoston ja lisää sen pitimet asiakirjan käyttäjän pitimiksi yhtenä kumottavana vaiheena. MCP-työkalut `export_holders` ja `import_holders` tekevät saman.

Käyttäjän pitimen lomakkeella ääriviivaa voi muokata myös piste kerrallaan. **Edit outline…** avaa **Outline points** -ruudukon: yksi rivi kutakin pistettä kohti, jossa ovat sen **Height** ja **Radius** millimetreinä sekä roskakorikuvake pisteen poistamiseen. **Add point** lisää rivin, ja **Cancel outline** hylkää muokkauksen. Kuhunkin soluun voi antaa pituuden 0–1000 mm; arvo, joka ei ole pituus tai on tämän alueen ulkopuolella, hylätään, ilmoituksessa mainitaan solun nimi (esimerkiksi "Point 3 radius must be from 0 to 1000 mm"), eikä mitään muuteta. Niillä kahdella pisteellä, jotka ovat keskiakselilla, ja sellaisilla pisteillä, joiden poistaminen jättäisi jäljelle alle kolme pistettä, ei ole roskakorikuvaketta. **Apply outline** ottaa huomioon myös arvon, jota vielä kirjoitat; se on yksi kumottava vaihe ja päivittää jokaisen pidintä käyttävän työkalun. **Import model (STEP)…** ottaa ääriviivan `.step`- tai `.stp`-tiedostosta. Kiinnittävässä pitimessä (ER-kiinnitysholkki, Weldon-reikä tai kutistereikä) ääriviivan täytyy kattaa pidin nenäpinnalta mittalinjaan asti, ja koko tällä välillä sen säteen täytyy olla suurempi kuin suurimman pitimeen kiinnitettävän työkalunvarren säde. Ääriviiva tai STEP-kappale, joka jää kiinnittämänsä reiän sisäpuolelle, hylätään, ilmoituksessa mainitaan se nimeltä sekä korkeus ja säde, eikä mitään oteta käyttöön. Molemmat painikkeet ovat poissa käytöstä, kun kentissä on muutoksia, joita ei ole otettu käyttöön.

Vertaa mittoja todelliseen kokoonpanoon. Kirjaston tietue ei mittaa koneeseesi asennettua pidintä.

<a id="imported-and-modular-tool-bodies"></a>

## Tuodut ja modulaariset työkalurungot

Lisää työkalu ennen rungon tuomista. Valitse **Body**-kohdassa **Import body…** ja valitse STEP-, STL- tai OBJ-muotoinen pidin- tai kokoonpanomalli. Aseta karatyökalulle **Tool axis (model direction, tip to spindle)** ja **Tip offset (model origin above the tip)**. **Pick tip** ja **Pick axis** voivat asettaa nämä esikatselusta. Tallenna sijoitus valitsemalla **Apply body**. Näkymän kiertäminen, zoomaus ja poiminnat muuttavat esikatselua, kunnes sijoitus otetaan käyttöön.

Sorvauspidin käyttää säteissuuntaa ja karan suuntaa sekä kärkipistettä sorvauskoordinaatistossa. Avarrin voi valita runkonsa koordinaatiston. Tarkista esikatselu ja mahdolliset teräpala-alueen asetukset ennen rungon käyttöönottoa.

Tuotu runko voi sisältää useita modulaarisia kappaleita. **Assembly**-osio luettelee jokaisen kappaleen ja sen nimetyt koordinaatistot. Lisää STEP-, STL- tai OBJ-muotoinen sovitin tai kiinnitysyksikkö valitsemalla **Attach piece…**. Kun kentät **Target CSYS** ja **Piece CSYS** jätetään tyhjiksi, pyydetään automaattista liitosta ainoan ISO 13399 -parin `MCS` ja `CSW` välille. Jos liitos on moniselitteinen, valitse **Target piece** ja anna kahden koordinaatiston nimet. Kappaleluettelon indeksit alkavat nollasta. **Remove** poistaa yhden kappaleen kumottavana muutoksena; sillä ei voi poistaa viimeistä kappaletta.

STL- ja OBJ-tiedostot eivät sisällä nimettyjä STEP-koordinaatistoja. Jos automaattisessa kokoonpanossa ei ole sopivia koordinaatistoja, käytä sopivia nimettyjä STEP-malleja tai [MCP](@/guide/automate/mcp.md)-rajapinnan kautta saatavia eksplisiittisiä sijoitusvaihtoehtoja. CamCraft hylkää puuttuvat tai moniselitteiset liitokset arvaamisen sijaan. Yhdistetty runko tallennetaan projektin ja työkalukirjaston mukana.

**Clear body** poistaa käyttöön otetun rungon. Jyrsintätyökalu palaa tällöin pitimen sylinteriinsä. Sorvaustyökalulla, jolla ei ole runkoa, ei ole arvioitavaa pidintä. Lue työvaiheen varoitukset ja [hylkäykset](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Työkalun komponentit ja pinot

Työkalu voidaan koota komponenteista: esimerkiksi pitimestä, kiinnitysholkista ja terärungosta tai sorvinpitimestä ja teräpalasta. Työkalun muodostavien komponenttien luettelo on sen komponenttipino. Asiakirjassa on jaettujen komponenttien taulukko. Yhden komponentin muokkaus päivittää jokaisen sitä käyttävän työkalun yhtenä kumottavana vaiheena, ja näiden työkalujen työvaiheet muuttuvat Stale-tilaan. CamCraft hylkää sellaisen komponentin poistamisen, jota jokin työkalu käyttää, sekä pinon, jonka osat eivät sovi yhteen, ja mainitsee kohteen nimeltä.

CamCraft lukee ISO 1832 -teräpalakoodit ja ISO 5608 -pidinkoodit. Se tarkistaa, että teräpala sopii pitimen teräpalapesään ja että varsi sopii liittimeen. Jokaiselle yhteensopimattomuudelle ilmoitetaan nimetty syy.

Tool library -ikkunassa:

- **Tool**-välilehti näyttää työkalun **Component stack** -pinon. **Apply stack** ottaa sen käyttöön yhtenä kumottavana vaiheena. **Detach to standalone tool** säilyttää työkalun ilman sen linkkejä komponentteihin.
- Pino näyttää koko pinon mittapituuden, lastuavan halkaisijan ja kulman pyöristyssäteen. **Swap** vaihtaa pinon yhden osan tilalle siihen sopivan osan yhtenä kumottavana vaiheena.
- **My library** -lähde näyttää komponenttikirjastosi ja asiakirjan komponenttitaulukon. **Show compatible parts** näyttää vain ne osat, jotka sopivat valittuun osaan.
- Komponenttieditorissa muokataan nimeä, teräpalakoodia ja pitimen mittapituutta. Sen **Apply** päivittää yhtenä kumottavana vaiheena jokaisen työkalun, joka on koottu kyseisestä osasta.

Usean teräpalapesän kääntöteräpalaiset tasojyrsimet ja varsijyrsimet ottavat koko työkalutietueensa asiakirjan komponenteista: kierukkaurat, kierukkauran pituuden, keskilastuavuuden, työkalun materiaalin ja lastuamisarvorivit. Jaetun teräpalan yksi muokkaus päivittää jokaisen tällaisen työkalun.

Myös VDI-holkkiin, jossa on pyöreä tai Weldon-reikä, asennettu avarrin muodostaa sorvaustyökalun. Pino sijoittuu aksiaaliseen työkaluasemaan, suunta johdetaan teräpalapesän ja teräpalan kätisyydestä, ja avarrin tukeutuu holkin ilmoittamaan reiän vasteeseen tai on ilmoitetulla ulkonemallaan. Ulkonema on avartimen rivin **Stick-out**-arvo: etäisyys reiän nenäpinnasta lastuavaan pisteeseen. Se toimii myös läpimenevässä reiässä, jossa ei ole vastetta; ilmoitettu vaste vain rajoittaa tällöin sitä, kuinka syvälle avarrin voi mennä. Ilmoitettu ulkonema on etusijalla reiän vasteeseen nähden, ja myös reiässä oleva sovitin voi ilmoittaa sellaisen. Pinon arvoissa näkyvät ulkonema ja sen suhde avartimen halkaisijaan. Varmuusetäisyysvyöhykkeet luetaan koko pinon, holkin ja avartimen yhdessä, rungoista, kun avarrin on ilmoitetulla ulkonemallaan. Ulkonema, joka on 0 tai vähemmän, joka ei jätä vartta lainkaan reikään tai joka työntää varren reiän vasteen ohi, hylätään, ja ilmoituksessa mainitaan se nimeltä. Reikä, joka ei kulje holkin akselin suuntaisesti, VDI-pidinlohko sekä pino, jossa yhdellä komponentilla on sorvaustyökalun runko ja toisella ei ole, hylätään, ja ilmoituksessa mainitaan kohde nimeltä; katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

CamCraft myös varoittaa estämättä mitään, kun pyöreässä tai Weldon-reiässä oleva tanko tai sovitin tulee ulos yli 4 x vartensa halkaisijan (D) verran tai kun sen varresta on kiinnitettynä reikään alle 3 x D. Nämä ovat suositusrajat, jotka CamCraft ilmoittaa teräksiselle avartimelle. Kokoonpano näyttää varoituksen (esimerkiksi "overhang 4.6 x D exceeds 4 x D"), ja MCP:n `get_tool_assembly`-vastaus antaa `warnings`-luettelon kyseisen paikan kohdalla. Varsi, jonka halkaisijaa ei tunneta, ei saa varoitusta. Tarkista oman tankosi todelliset rajat sen valmistajalta.

Sorvaustyökalun voi koota sorvin työkalunpitimestä tai avartimesta ja teräpalasta. **Component stack** tarjoaa sorvin työkalunpitimet ja niihin sopivat teräpalat. Se näyttää nirkon säteen, suunnan ja sisään piirretyn ympyrän. Komponenttipino antaa nirkon keskipisteen mukaisen kärjen, suunnan (1–8), nirkon säteen ja yhden varmuusetäisyysrungon koko pinolle. Teräpalan muokkaus päivittää jokaisen sitä käyttävän työkalun.

Projekti tallentaa komponenttitaulukkonsa ja jokaisen työkalun komponenttipinon (projektitiedoston versio 84). Omat komponenttisi ovat käyttäjän komponenttikirjastossa `components.camcomponents` sisäänrakennettujen työkalunpidinten ja aloitustyökalujen vieressä. **Save to My library** lisää siihen komponentin. Kirjastossa tehty muutos siirtyy projektiin vain, kun valitset **Sync from library**, joka on yksi kumoamisvaihe. Projektin avaaminen ei koskaan ota kirjaston muutosta käyttöön itsestään.

Komponenttikirjasto säilyttää valinnaisina merkintöinä myös komponentin jyrsintäterää koskevat tiedot ja teräpalan käyttöarvot. **Sync from library** kopioi kirjaston merkinnän ilmoittamat arvot dokumenttiin saman komponentin muokkauksen kautta ja yhdessä kumoamisvaiheessa niistä riippuvien työkalujen kanssa. Vanhempi kirjaston merkintä, josta jokin kenttä puuttuu, säilyttää dokumentin arvon. Kirjasto hylkää edelleen sorvityökalun rungon ja hilaverkkotietueen.

**My library** ilmoittaa "My library is empty" ja nimeää polun, johon ensimmäinen tallennus luo tiedoston, kunnes kyseinen tiedosto on olemassa. Sillä rivillä oleva **Change location…** avaa kansionvalitsimen ja siirtää **My library** -kirjaston valitsemaasi kansioon; **Default location** palauttaa oletussijainnin. Valinta säilyy uudelleenkäynnistyksen jälkeen. CamCraft tarkistaa ensin uuden kansion: suhteellinen polku, puuttuva kansio tai siellä oleva kirjastotiedosto, jota ei voi lukea, hylätään ilmoituksella "My library location not changed: ...", ja vanha sijainti pysyy voimassa. Uusi kansio, jossa ei ole kirjastotiedostoa, saa kopion omista merkinnöistäsi; vanhaan tiedostoon ei kosketa.

Komponenttieditorin **Body from file…** asettaa komponentin rungon STEP-, STL- tai OBJ-tiedostosta yhtenä kumoamisvaiheena, jossa jokainen komponentista koottu työkalu johdetaan uudelleen. Valitse, minkä mukaan runko arvioidaan: Spindle tai Lathe. STEP-tiedosto tuo mukanaan omat ISO 13399 -koordinaatistonsa; STL- tai OBJ-tiedostoa varten **Mesh body** -ryhmään annetaan kullekin koordinaatistolle nimi, alkupiste, Z-akseli ja X-akseli (**Add frame**, **Remove frame**). Ryhmä näyttää tallennetun tiedostonimen ja koordinaatistot vain luettavana tekstinä. Hylkäys näkyy muokkaimen virherivillä etuliitteellä "mesh body not set:". Rungon muokkaaminen käsin poistaa tiedostoa koskevan tietueen. Selainversiossa painike on poissa käytöstä, kuten **Attach piece…** on.

Agentit käyttävät samoja komentoja työkalun `list_tool_components` ja muiden [MCP](@/guide/automate/mcp.md)-työkalujen kautta.

## Plasmapolttimen reseptit

Plasmapolttimella voi olla leikkaustietojen reseptejä tietylle materiaalille ja täsmälliselle levynpaksuudelle. Resepti tallentaa leikkaussyötön, leikkausuran sekä valinnaiset pisto- ja korkeustiedot. Projektit, työkalukirjastot ja MCP:n työkalumääritykset säilyttävät nämä rivit. Työkalusivu säilyttää ne, mutta ei vielä näytä niitä tavallisina materiaaliriveinä eikä tarjoa reseptimuokkainta.

Tallennettu resepti ei vielä muuta työvaihetta eikä postprosessorin tuottamaa ohjelmaa. Kentät, kelpoisuustarkistus ja nykyiset rajoitukset on kuvattu kohdassa [Tallennetut poltinreseptit](@/guide/operations/operations-plasma.md#stored-torch-recipes).

## Tuonti ja vienti

**Export library…** kirjoittaa kaikki dokumentin työkalut `.camtools`-tiedostoon, Tormach PathPilot `.csv` -työkalutaulukkoon tai Hurco WinMax `.TCM` -kirjastoon (valinta tehdään tallennussuodattimella tai tiedostotunnisteella). Jos valitussa tiedostonimessä ei ole tunnistetta, CamCraft lisää tunnisteen `.camtools`. Natiivimuoto on JSON, jossa on `format: "camcraft-tools"`, `version`, `units: "mm"` ja `{name, definition}`-tietueiden `tools`-taulukko. Kirjoittaja valitsee version, jota tallennetut työkalutiedot edellyttävät; kirjasto, jossa on työkalunpidinviittauksia, vaatii vähintään version 4. Kirjasto, jossa on vasenkätinen terä, vaatii version 7. Versio 8 sisältää työkalujen komponentit ja työkalupinot. Tuonti lisää työkalujen komponentit samassa kumoamisvaiheessa ja käyttää uudelleen komponenttia, jolla on sama sisältö. Se hylkää erilaisen komponentin, jolla on sama tunnus. Pituudet `.camtools`-tiedostossa pysyvät millimetreinä, vaikka näytössä käytettäisiin tuumia. Ohjauksen työkalun numerot kuuluvat dokumenttiin, eikä niitä tallenneta `.camtools`-määrityksiin.

**Import library…** hyväksyy tämän natiivimuodon `.camtools`- tai `.json`-tiedostot, Tormach PathPilot `.csv` -jyrsintyökalutaulukot ja Hurco WinMax `.TCM` -työkalukirjastot. Se hyväksyy myös pelkän `{name, definition}`-tietueiden JSON-taulukon, kuten MCP:n `get_job` -komennon luetteloimat työkalut. Pelkkä `.json`-tunniste ei tee laitevalmistajan kirjastosta yhteensopivaa. Fusion- ja HSMWorks-kirjastomuotoja ei tueta.

Valitse tuontitila ennen tiedoston avaamista:

| Tila | Vaikutus |
| --- | --- |
| **Add (rename duplicates)** | Säilytä olemassa olevat työkalut. Ohita identtinen työkalu. Nimeä erilainen työkalu, jonka nimi on jo käytössä, uudelleen muotoon `Name (2)` ja sen jälkeen seuraavalla vapaalla päätteellä. |
| **Update same-named** | Päivitä samannimiset työkalut paikallaan. Säilytä niiden ohjauksen numerot ja työvaiheiden viittaukset. Lisää uudet nimet. |
| **Replace library** | Päivitä vastaavat nimet ja lisää uudet nimet. Poista dokumentista työkalut, joita ei ole tiedostossa, paitsi jos jokin työvaihe käyttää työkalua. |

**Import tool holders** (kohdassa **Settings > Tools and import**; **Import…**-valikossa on linkki siihen) määrää, tuodaanko tuodut rungot työkalujen mukana. Se on oletuksena valittuna, ja se muistetaan käyttäjän asetuksena. Add-tilassa valinnan poistaminen lisää pelkät työkalutietueet. Update- tai Replace-tilassa valinnan poistaminen säilyttää dokumentissa jo olevan työkalunpitimen; myös tiedosto, jossa ei ole runkoa, säilyttää kyseisen työkalunpitimen. Säilytettävän työkalunpitimen täytyy sopia tuotavaan työkaluun. Tuotu rungon muutos voi tehdä työvaiheista vanhentuneita.

Työpöytäsovelluksen samassa osiossa on **cadmpeg program** -rivi: cadmpeg-muuntimen koko polku natiiveja CAD-tiedostoja varten. Jätä se tyhjäksi, jos haluat hakea PATH-muuttujan avulla. Polun täytyy olla absoluuttinen; hylätty polku nimetään tilarivillä, eikä se muuta mitään. Sen kautta ei vielä muunneta mitään natiivimuotoa.

Koko tiedosto ja suunniteltu tuonti tarkistetaan ennen mitään muutosta. Tuonti on yksi kumoamisvaihe. Tulos kertoo, mitkä työkalut lisättiin, nimettiin uudelleen, ohitettiin, päivitettiin, korvattiin tai poistettiin ja mitkä työkalunpitimet saapuivat. Katso käyttöliittymätön tiedonvaihto kohdista [CLI](@/guide/automate/cli.md) ja [MCP](@/guide/automate/mcp.md).

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Koneen työkalutaulukot (Tormach PathPilot ja Hurco WinMax)

CamCraft tuo ja vie ohjauksen työkalutaulukoita, jotta työsi työkalun numerot ja halkaisijat vastaavat konettasi tai simulaattoria ilman, että jokaista riviä tarvitsee kirjoittaa uudelleen.

### Tormach PathPilot (.csv)

**Tuo työkalut PathPilotista CamCraftiin:**

1. Avaa PathPilot-ohjaimessa (tai PathPilot Hubissa) **Offsets**-välilehti ja valitse **Export**.
2. Kirjoita tiedostonimi ja tallenna `.csv`-tiedosto. Koneella kopioi tiedosto USB-muistiin **File**-välilehdeltä.
3. Aseta CamCraftissa dokumentin yksiköt (**mm** tai **Inches**) vastaamaan PathPilot-koneesi yksiköitä (tai anna `"units"` MCP-/skriptikutsuissa).
4. Avaa **Tool library**, valitse tuontitila (käytä tilaa **Replace library**, jos korvaat olemassa olevan työkalusarjan, jolla on samat `T`-numerot) ja valitse `.csv`-tiedosto komennolla **Import library…**.

CamCraft lukee jokaiselta täytetyltä riviltä työkalun numeron (1–1000), halkaisijan, kuvauksen ja valinnaiset merkinnät (`R:` kulman pyöristyssäde, `loc:` kierukkauran pituus, `<n>FL` lastu-urien määrä, materiaali ja Tormachin `[part]`-numero). Se säilyttää PathPilotin `Description`-kentän työkalun nimenä ja ohittaa tyhjät työkalupaikat. PathPilotin `Z offset`-arvot ovat koneen paikanpitäjäarvoja, eikä niitä käsitellä työkalun ulkonemana; negatiiviset `Max RPM`-arvot (kuten `-2.0` kosketusjärjestelmällä) ovat merkkiarvoja, eivät karan pyörimisnopeuksia. Täydennä CamCraftissa puuttuvat kentät, kuten lastu-urat, kierukkauran pituus, nopeudet/syöttöarvot ja työkalunpitimen geometria, ennen työstöratojen luomista.

**Lähetä CamCraftin työkalut PathPilot Hubiin tai koneelle:**

1. Anna jokaiselle työkalulle ohjauksen numero, jonka haluat postprosessorin kirjoittavan (`1`–`1000`). Postprosessoinnissa CamCraft kirjoittaa nämä ohjauksen työkalun numerot muodossa `T<n>` (ja `H<n>` työkalun pituuskorjaukset).
2. Valitse kohdassa **Tool library** komento **Export library…** ja tallenna tunnisteella `.csv` (käyttäen dokumentin yksiköitä, jotka vastaavat PathPilot-konettasi tai Hub-profiiliasi). CamCraft kirjoittaa vaaditun `Mill Tool Table`-otsikkorivin ja `Tool number,Description,Z offset,Diameter,...`-sarakkeet, joissa siirrot on nollattu.
3. Avaa PathPilotissa tai PathPilot Hubissa **Offsets**-välilehti, valitse **Import** ja valitse viety `.csv`-tiedosto, jotta simulaattorissa tai koneessa on samat työkalun numerot ja halkaisijat kuin postprosessorin tuottamassa `.nc`-ohjelmassa. Mittaa työkalut koskettamalla tai syötä työkalun pituuskorjaukset (Z) ohjaimeen ennen lastuamista.

### Hurco WinMax (.TCM)

**Import library…** lukee myös Hurco WinMaxin XML-muotoisia `.TCM`-työkalukirjastoja ja säilyttää työkalujen numerot, nimet, halkaisijat, lastu-urien määrät, lastu-urien ja työkalujen pituudet, kulmat, kärjen säteet, kierteiden nousut, valmistajien nimet ja arvon `AbsoluteGaugeLength` (pitimen mittapituutena). Hurcon `ToolType`-koodit yhdistetään CamCraftin työkalutyyppeihin täsmällisesti. Jos CamCraftissa ei ole WinMax-työkalutyyppiä vastaavaa tyyppiä (kuten kiilaurajyrsin, lohenpyrstöjyrsin, nurkanpyöristysjyrsin tai takapuolen upotustyökalu), työkalua ei arvata, vaan se hylätään ja viestissä mainitaan sen nimi.

**Export library…** kirjoittaa `.TCM`-tiedostopäätteellä UTF-8-muotoisen XML-tiedoston, jossa on BOM-merkki ja CRLF-rivinvaihdot ja joka sisältää vain CamCraftin hallitsemat työkalun geometriakentät. Ohjauksen tilatiedot (`UsedTime`, `Flags`, `GeometryFlags` ja kosketusjärjestelmän siirtojen indeksit) jätetään pois, joten tuonti WinMaxiin ei nollaa työkalujen kestoikätietoja eikä kosketusjärjestelmän tietoja. Se, hyväksyykö WinMax 9.01 -ohjaus viedyt osittaiset `.TCM`-tiedostot, on vielä varmistettava koneella.

Se, mitä tiedosto ilmoittaa arvona `AbsoluteGaugeLength`, riippuu työkalun pitimestä:

| Pidin | `AbsoluteGaugeLength` |
| --- | --- |
| Ei pitimen runkoa | Työkalun pitimen pituus sellaisena kuin se on syötetty työkalulle |
| Kirjaston pidin (valittu tai koneen oletus) | Kirjaston mittapituus |
| Sorvin pitimen runko (avarrustanko) | Työkalun pitimen pituus sellaisena kuin se on syötetty työkalulle |
| Piirretty pitimen profiili, tuotu pitimen runko, komponenttipino | Ei tiedostoa: vienti hylkää työkalun |

Piirretty tai tuotu pidin tai komponenttipino ei ilmoita mittapituutta, eikä tiedetä, mitä WinMax-ohjaus tekee työkalulle, jolta tämä elementti puuttuu. Vienti hylkää tällaisen työkalun nimeltä mainiten eikä kirjoita tiedostoa. Vie se `.camtools`-tiedostoon, joka säilyttää pitimen kokonaisena.

Vienti hylkää myös työkalun, jonka pitimen halkaisijaa tiedosto ei voi välittää: tuonti antaa mittapituuden sisältävälle työkalulle pitimen, jonka halkaisija on kaksi kertaa työkalun varren halkaisija, kuitenkin vähintään 20 mm. Leveämpi pidin, kuten kirjaston pidin, hylätään ja viestissä mainitaan sen nimi. Säilytä pidin käyttämällä muotoa `.camtools`.

## Työkalujen numerointi

**Tool number** määrittää koneen ohjauksessa käytettävän numeron. Nolla tarkoittaa työkalun sijaintia dokumentin työkaluluettelossa ykkösestä alkaen. Erikseen annetun numeron on oltava välillä 1–99999. Koneelle voidaan määrittää pienempi ohjauksen raja (`tooling.max_tool_number`, katso [Koneet](@/guide/check-and-post/machines.md)); jokainen postprosessori hylkää rajaa suuremman työkalun numeron. Työkalun numerosta saadaan postprosessoitu `T`-koodi sekä pituuskorjauksen numero, jos kyseinen postprosessori käyttää sellaista. PathPilotin `.csv`- tai Hurcon `.TCM`-taulukosta tuodut työkalut säilyttävät tiedostonsa mukaiset ohjauksen numerot (`T<n>`), ja tuonti on yksi kumottava vaihe.

Kaksi eri työkalua ei voi käyttää samaa erikseen annettua numeroa. Myöhempi postprosessorin tarkistus havaitsee myös ristiriidan erikseen annetun numeron ja luettelosijainnista automaattisesti saadun numeron välillä. Tarkistus koskee kullakin koneella käytettäviä työkaluja, mukaan lukien saman koneen eri asetuksissa käytettävät työkalut. Anna ennen postprosessointia työkaluille eri numerot, jotka vastaavat todellisen koneen työkalutaulukkoa.

## Yleiset hylkäykset

| Viesti tai tilanne | Toiminto |
| --- | --- |
| `the document has no tools to export` | Lisää työkalu ennen vientiä. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versiota ei tueta tai yksiköitä ei tueta | Käytä kelvollista `.camtools`-tiedostoa, PathPilotin `.csv`-tiedostoa tai Hurcon `.TCM`-tiedostoa. Pidä PathPilot-tiedoston rivi 1 muuttumattomana. |
| Työkalu esiintyy kahdesti, sillä ei ole nimeä tai sen mitat ovat virheelliset | Korjaa mainittu tietue. Mittojen on oltava äärellisiä ja kyseiselle työkalutyypille kelvollisia. |
| Hurcon työkalutyypille ei ole vastaavaa CamCraftin työkalutyyppiä | Poista tai muunna mainittu Hurcon työkalutyyppi, jota ei tueta (esimerkiksi kiilaurajyrsin, lohenpyrstöjyrsin tai takapuolen upotustyökalu). |
| `tool number T<n> is already '<other>'s` | Käytä **Replace library**-tilaa tai numeroi ensin ristiriidan aiheuttava dokumentin työkalu uudelleen. |
| `nothing to import` | Kaikki tuodut työkalut vastaavat jo dokumenttia. Muutoksia ei tarvita. |
| `replace would remove tool` | Pidä kyseinen työkalu kirjastossa tai määritä mainitulle työvaiheelle toinen työkalu. |
| Säilytetty tai tuotu runko ei sovi | Korjaa työkalun ja rungon mitat tai sijoittelu. Tuonti ei tee mitään muutoksia. |
| Vastinehto puuttuu tai on moniselitteinen | Anna tarvittavat kehykset ja valitse mainitut kohteen ja kappaleen koordinaatistot. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Käytä Haas-postprosessoria, joka kirjoittaa vasenkätisen kierretapin koodina G74. Käytä muissa postprosessoreissa oikeakätistä kierretappia tai tee kierre muulla tavalla. |
| `would both post as T` | Anna kahdelle mainitulle työkalulle eri ohjauksen numerot. |

Nämä tarkistukset eivät korvaa mittaamista, koneen oikeaa työkalutaulukkoa eivätkä [ohjelman koeajoa](@/guide/fundamentals/proving-out.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
