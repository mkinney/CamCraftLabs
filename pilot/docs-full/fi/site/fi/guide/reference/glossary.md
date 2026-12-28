+++
title = "Sanasto"
description = "Mitä CamCraftin termit tarkoittavat, sovelluksen käyttämin sanoin, sekä kutakin käsittelevä oppaan sivu."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Jokainen hakusana kertoo, miten CamCraft käyttää termiä, ja sisältää linkin oppaan sivulle, joka käsittelee sitä perusteellisesti. Termit on lueteltu aakkosjärjestyksessä.

**Adaptive.** Milling 2D -jyrsinnän työvaihetyyppi, joka rouhii alueen adaptiivisilla työstökerroilla, ja myös yksi 3D Pocket -strategioista. Katso [Työvaiheet](@/guide/operations/_index.md).

**Ominaisuudet.** Maski, jonka `.cps`-postprosessori ilmoittaa manifestissaan: 1 tarkoittaa jyrsintää ja 2 sorvausta. Postprosessorin, joka ei ilmoita maskia, tulkitaan olevan sorvaukseen sopimaton, joten CamCraft ei koskaan arvaa, mitä murre osaa. Katso [Postprosessointi](@/guide/check-and-post/posting.md#post-processors).

**Siirretty aihio.** Materiaali, joka asetuksesta jää jäljelle. Myöhempi asetus voi käyttää sitä aihion lähteenä raaka-aihion sijaan, jolloin tarkistus ja jäännöstyöstö näkevät jo poistetun materiaalin. Uudet asetukset voivat myös tuoda aihion ja nollapisteen siirron aktiivisesta asetuksesta. Katso [Asetukset](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Törmäys.** Liike, joka osuu kappaleen kiinnitysvälineeseen. Postprosessori tarkistaa koko ohjelman törmäysten varalta ja kieltäytyy kirjoittamasta sitä, kun jokin liike osuu sellaiseen. Katso [Postprosessointi](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL-data.** Terän sijaintitiedot (Cutter location data): neutraali luettelo työkalun asemista, jonka CAM tuottaa ennen kuin mikään postprosessori muuntaa sen G-koodiksi. Katso [Mallista koneelle](@/guide/model-to-machine.md#the-five-steps).

**Murre.** Ohjaimen oma G-koodin muunnelma, jota postprosessorin komentosarja kirjoittaa. Post-sivu tarjoaa murteet nimen mukaan. Katso [Postprosessointi](@/guide/check-and-post/posting.md#post-processors).

**Koeajo.** Ohjelman ajaminen ilman lastuamista (ilma-ajo), jotta hälytykset ja väärät liikkeet löytyvät turvallisesti. Katso [Mallista koneelle](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Erillinen muunnin natiiveista CAD-tiedostoista SolidCraft-malleiksi (`.sc`). Se ei ole CamCraftin osa. Katso [Mallista koneelle](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Laskee työvaiheen työkaluradan ja tarkistaa sen. Generointi, joka ei pysty tekemään turvallista rataa, pysähtyy viestiin, joka nimeää viallisen asetuksen tai geometrian, eikä koskaan jätä keskeneräistä rataa. Katso [Työvaiheet](@/guide/operations/_index.md#generating).

**Ylileikkaus.** Kappaleesta poistettu materiaali kohdassa, jossa ohjelma lastuaa mallin sisään. Postprosessori hylkää ohjelman, jossa on ylileikkaus, ja Deviate näyttää, missä se on. Katso [Hylkäysviestin lukeminen](@/guide/reference/refusals.md#common-post-refusals).

**Pidin.** Työkalunpidin, joka kiinnittää terän. Pitimen profiili piirretään työkalueditorissa tai otetaan pidinkirjastosta, ja kappaleeseen osuva pidin merkitään työvaiheeseen varoituksena. Oppaassa on lisätietoja kohdassa [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md#holders-and-profiles).

**Pitimen runko.** Työkalunpitimen runko eli sen nokan yläpuolinen osa, jonka työkalueditorin Body-välilehti piirtää. Se tarkistetaan kappaletta vastaan kuten muukin pidin. Katso [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Pyörivät työkalut.** Moottorikäyttöinen pyörivä työkalu sorvin tai sorvi-jyrsinkoneen revolverissa. Kun radassa annetaan karan C-kulmia, kyse on pyörivän työkalun työstä: S-sana käyttää pyörivää työkalua, ja työkappale pyörii vain C-akselilla. Katso [Asetukset](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` tarjoaa CamCraftin MCP-palvelimena, joten tekoälyagentti voi ohjata sitä ilman käyttöliittymää samoilla kumottavissa olevilla komennoilla, joita ikkuna käyttää. Katso [Postprosessointi](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** CamCraftissa sorvi (monitoimisorvauskeskus), joka myös jyrsii pyörivillä työkaluilla, yleensä C-akselilla, joten se jyrsii ja sorvaa yhdessä asetuksessa. Setup-ryhmän Mill-turning näyttää sekä jyrsinnän että sorvauksen työvaiheryhmät. Sisäänrakennettu kone on `millturn.mch` (Multitasking 5-axis). Samaa sanaa käytetään joskus sorvauksesta jyrsinkoneella, joka on eri asetus: katso sitä koskeva hakusana. Katso [Asetukset](@/guide/set-up/setups.md#machines).

**Malli.** Tuotu 3D-hilaverkko, STEP-tiedosto tai SolidCraft-malli (STL, OBJ, STEP, `.sc` tai `.solidcraft`), joka kuvaa kappaleen. Tuo se toiminnolla **File > Import model…**. Katso [Ensimmäinen käyttökerta](@/guide/getting-started/first-run.md#a-first-toolpath).

**Natiivitiedosto.** CAD-ohjelman oma tiedosto (`.f3d`, `.sldprt`), jossa on muokattava piirrehistoria. CamCraft ei avaa sitä: vie STEP-tiedosto tai muunna se Dutchmanilla. Katso [Mallista koneelle](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Työvaihe.** Yksi koneistuksen vaihe: työkalu, lastuttava alue ja tapa, jolla se lastutaan, asetettuina välilehdillä Geometry, Heights, Passes, Lead in / Lead out (lähestyminen / poistumisliike), Feeds (syöttöarvot) ja (joissakin tyypeissä) Machine. Katso [Työvaiheet](@/guide/operations/_index.md).

**Kappale.** Koneistettava fyysinen kappale. Mallit kuvaavat sen, aihio lastutaan siksi, ja Deviate vertaa koneistettua aihiota siihen. Katso [Ensimmäinen käyttökerta](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprosessori.** Jälkikäsittelijä: `.cps`-komentosarja, joka muuntaa työvaiheet yhden ohjauksen NC-ohjelmaksi. Asetus valitsee postprosessorinsa Post-sivulla tai lataa oman toiminnolla **Load post (.cps)**. Katso [Postprosessointi](@/guide/check-and-post/posting.md#post-processors).

**Alentunut tarkkuus.** STEP-malli, joka on tuotu karkeammalla hilaverkolla kuin tuontitoiminto lupaa. Mallisivu merkitsee sen, ja ohjelman portti kieltäytyy ajamasta postprosessoria sellaisten tarkistustulosten perusteella, joita se ei voi taata, kunnes malli tuodaan uudelleen suuremmalla askelbudjetilla. Katso [Ensimmäinen käyttökerta](@/guide/getting-started/first-run.md#a-first-toolpath).

**Hylkäys.** CamCraft kieltäytyy toiminnosta, jota se ei voi tehdä turvalliseksi. Hylätty postprosessorin ajo, muutos tai generointi ei kirjoita mitään ja ilmoittaa syyn; se ei ole kaatuminen. Katso [Hylkäysviestin lukeminen](@/guide/reference/refusals.md).

**Jäännösmateriaali.** Aiempien työvaiheiden jälkeen vielä lastuamatta oleva materiaali, jonka pohjalta myöhemmät työvaiheet ja jäännöstyöstö toimivat. **Frame rest** siirtää näkymän pahimpaan lastuamattomaan kohtaan. Katso [Työvaiheet](@/guide/operations/_index.md#checking).

**Asetus.** Yksi tapa, jolla kappale on kiinnitetty yhteen koneeseen: sen aihio, nollapisteen siirto, kone, postprosessori, kappaleen kiinnitysvälineet, työkalut ja työvaiheet. Katso [Asetukset](@/guide/set-up/setups.md).

**Asetuslomake.** Yhden asetuksen tekstisivu, jossa luetellaan sen työkalut vaihtojärjestyksessä sekä lastuamis- ja pikaliikepituudet ja arvioitu aika. **Export setup sheets…** kirjoittaa lomakkeet; postprosessointi ei kirjoita niitä. Katso [Asetukset](@/guide/set-up/setups.md#setup-sheets).

**Lauseittainen ajo.** Ohjauksen tila, joka suorittaa yhden rivin ja jää sitten odottamaan. Se on turvallinen tapa käydä uusi ohjelma läpi askel kerrallaan. Katso [Ohjelman koeajaminen](@/guide/fundamentals/proving-out.md).

**Vanhentunut.** Työvaihe, jonka työkalurata ei enää vastaa lähtötietojaan: malli, aihio, työkalu, nollapisteen siirto tai työvaiheen omat asetukset ovat muuttuneet generoinnin jälkeen. Vanhentunut työvaihe estää postprosessoinnin, kunnes se generoidaan uudelleen. Katso [Työvaiheet](@/guide/operations/_index.md#generating).

**Lastuamissyvyys.** Lastuamissyvyys työstökertaa kohti työkaluakselin suunnassa, asetus Passes-välilehdellä. Katso [Työvaiheet](@/guide/operations/_index.md#the-settings-tabs).

**Sivuttaissiirto.** Vierekkäisten työstökertojen välinen sivuttaisetäisyys, asetus Passes-välilehdellä. Auto soveltaa harjannekorkeuden lakia niissä tyypeissä, jotka tarjoavat sen. Katso [Työvaiheet](@/guide/operations/_index.md#the-settings-tabs).

**Ulkonema.** Pituus työkalun kärjestä pitimen nokan otsapintaan: lastu-uraosa ja työkalun varsi yhteensä, näkyy työkalun pidinprofiilissa. Katso [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md#holders-and-profiles).

**Aihio.** Raakakappale, josta kappale lastutaan: särmiö, lieriö tai mallin kopio, asetetaan Setup-ryhmän toiminnolla **Stock**. Verify ja simulointi lastuavat siihen. Katso [Asetukset](@/guide/set-up/setups.md).

**Työvara.** Materiaali, joka jätetään kappaleeseen myöhemmän työvaiheen poistettavaksi; asetetaan kohdassa **Stock to leave** Passes-välilehdellä. Katso [Työvaiheet](@/guide/operations/_index.md#the-settings-tabs).

**Työkalun numero.** `T`-numero, jota ohjelma kutsuu (kutsutaan myös paikkanumeroksi). Sen on vastattava koneessa kyseiseen paikkaan ladattua työkalua ja työkalun riviä ohjauksen työkalutaulukossa. Katso [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md).

**Työkalun pituuskorjaus ja sädekorjaus.** Työkalun mitattu pituus (`H`) ja säde (`D`), jotka on tallennettu ohjaukseen työkalun numeron kohdalle. Katso [Mallista koneelle](@/guide/model-to-machine.md#at-the-machine).

**Työkalukara.** Kara, joka pyörittää terää, erotuksena työkappalekarasta, jossa istukka on. Jyrsinnän postprosessorin S-sana käyttää sitä. Katso [Asetukset](@/guide/set-up/setups.md#machines).

**Työkalurata.** Terän liikkeet, jotka työvaihe generoi ja tallentaa välimuistiin työvaiheeseen. **Paths** näyttää kaikki välimuistissa olevat työkaluradat kerralla. Katso [Työvaiheet](@/guide/operations/_index.md#generating).

**Sorvaus jyrsinkoneella.** Jyrsinkone, jota käytetään sorvina: kappale pyörii jyrsinkoneen karassa, sorvaustyökalut ovat työpöydällä, ja jokaisella työkalulla on oma nollapisteen siirto. Jotkin työosastot kutsuvat tätäkin nimellä "mill-turn", mutta se ei ole CamCraftin Mill-turn-tyyppi (pyörivät työkalut sorvissa). CamCraftissa on tätä varten jyrsinkoneen asetuksessa tila, jossa kappale on karassa; se asetetaan vain MCP:n kautta. Kiinnitysholkin nokkaa ja viereisiä työpöydän työkaluja ei vielä tarkisteta törmäysten varalta: tarkista nämä varmuusetäisyydet itse.

**Verify.** Koko ohjelman tarkistus ennen sen kirjoittamista: simuloidussa aihiossa ei ole ylileikkausta, mikään liike ei osu kappaleen kiinnitysvälineeseen, eikä mikään liike ylitä asennetun koneen ilmoittamaa rajaa. Katso [Postprosessointi](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Työkappaleen koordinaatisto, jossa ohjelma on kirjoitettu. Jokaisella asetuksella on oma, ja postprosessori merkitsee sen G54–G59. Katso [Asetukset](@/guide/set-up/setups.md#work-offset).

**Nollapisteen siirto.** WCS:n sijoitus aihioon, asetetaan Setup-ryhmän toiminnolla **Origin**. Nollapisteen siirrosta mitatut korkeudet lukevat asetuksen siirron. Katso [Asetukset](@/guide/set-up/setups.md#work-offset).

**Työkappalekara.** Kara, jossa sorvin tai sorvi-jyrsinkoneen istukka on. Sorvausosuus avautuu sillä, ja asetuksen istukalle määritetyn rajan ylittävä vakiokierrosluku (G97) hylätään eikä sitä rajoiteta. Katso [Asetukset](@/guide/set-up/setups.md#machines).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
