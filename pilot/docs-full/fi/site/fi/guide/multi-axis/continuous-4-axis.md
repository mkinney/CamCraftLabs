+++
title = "Jatkuva 4-akselinen työstö: kiertoakselin työvaiheet"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow ja Rotary Guided: silitys- ja rouhintatyöt kiertoakselilla."
weight = 3
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Jatkuvassa 4-akselisessa työstössä kiertoakseli pyörii samalla, kun työkalu tekee lastua. CamCraftissa tähän kuuluu viisi **Rotary**-työvaihetta: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow ja Rotary Guided. Kolme ensimmäistä työstävät pyörähdyskappaleen muodon, kuten akselin tai nokka-aihion. Rotary Flow työstää valittujen ohjainketjujen välisen kaistan; Rotary Guided ajaa työstöratoja kappaleen pituussuunnassa valittujen ohjainketjujen ohjaamina. Niiden asetukset, oletusarvot ja hylkäykset on kuvattu viiteosassa [Moniakselikoneistuksen työvaiheet](@/guide/multi-axis/operations-multiaxis.md); tämä sivu käsittelee sen, mitä viiteosa ei käsittele: miten akseli liittyy koneeseen, syötön, postprosessorit ja esimerkkiohjeen.

## Miten akseli määritetään

Passes-välilehdellä **Rotation axis** ilmoittaa työvaiheen akselin suunnan. Ilman työvaiheen akselia CamCraft käyttää käyttöön otetun koneen kiertoakselin linjaa, joka kulkee työkappaleen nollapisteen kautta. Jos kumpaakaan ei ole ilmoitettu, se muodostaa akselin sovitteena hilaverkosta. Mallin täytyy sopia yhteen määritetyn akselin kanssa. Ristiriita hylätään, ja viesti nimeää kohteen.

Sijoita työkappaleen nollapiste kiertoakselin keskiviivalle. X:n ympäri pyörivällä A-työpöydällä akseli kulkee X:n suuntaisesti. Postprosessorin kirjoittama akselikirjain tulee käyttöön otetusta koneesta: A Doosan DNM-, microARC 4- tai HRT210-kokoonpanoissa ja C tiedostossa `millturn.mch`. Konetarkistus arvioi postprosessoinnin yhteydessä edelleen ulottuman ja liikealueen.

## Syöttö kiertoakselin liikkeessä

`tormach.cps` käyttää käänteisaikasyöttöä (`G93`) samanaikaisiin liikkeisiin, joissa A pyörii X:n ympäri. Liikkeen aika on pidempi näistä kahdesta: aika, jonka työkalu tarvitsee kulkeakseen postprosessorin tuottaman liikeradan työvaiheen syöttöarvolla, ja aika, jonka A tarvitsee kääntyäkseen konetiedostossa ilmoitetulla nopeudella. Liike, joka kääntää vain A-akselia, pysyy tilassa `G94`, ja F ilmoitetaan asteina minuutissa. `G94` palautetaan ennen jokaista liikettä, joka ei ole `G93`-syöttöliike, sekä osion lopussa. Konetiedostossa täytyy ilmoittaa A-akselin nopeus (`max_normal_speed`), tai postprosessori hylkää ohjelman. [Ensimmäinen jatkuva 4-akselinen ohjelmasi](@/guide/getting-started/first-continuous-4axis-part.md) käy tällaisen ohjelman läpi rivi riviltä.

`haas.cps` käyttää samaa aikasääntöä X:n ympäri pyörivälle A-akselille, mutta Haasin käyttöohjeista johtuvia eroja on kolme. Myös liike, joka kääntää vain A-akselia, on `G93`-liike: tilassa `G94` ohjaus muuntaa F:n A-akselin nopeudeksi asetuksen Setting 34 (kappaleen halkaisija) avulla, eikä postprosessori näe tätä asetusta. A-akselia kääntävä pikaliike on `G93 G1` koneen suurimmalla ilmoitetulla lineaarisyötöllä, ei `G0`: pikaliikkeessä Haasin akselit saapuvat perille eri aikaan. F-sanan arvo on enintään 45000, joka on suurin Haas NGC -käyttöohjeen sallima `G93`-F. Kun valinta **Use rotary brake codes** on käytössä, M11 tulee ennen ensimmäistä `G93`-liikettä ja M10 koodin `G94` jälkeen.

Muut mukana toimitetut postprosessorit kirjoittavat kiertoliikkeelle tavallisen F-sanan ilman muunnosta käänteisaikasyötöksi tai asteiksi minuutissa. Jos konetiedosto ilmoittaa kiertoakselin nopeuden, konetarkistus arvioi liikkeen sitä vastaan, ja `fanuc-lathe.cps` hylkää C-akselin pikaliikkeen, kun kone ei ilmoita C-akselin nopeutta. Näiden postprosessorien tuottamaa ohjelmaa ei voi käyttää sellaisenaan ohjauksessa, joka vaatii käänteisaikasyötön samanaikaisille liikkeille.

## Postprosessorit jatkuviin kiertoakselin liikkeisiin

TCP-tulostusta käyttävät postprosessorit kirjoittavat kiertoakselin, joka muuttuu lastuamisen aikana: `fanuc.cps` ja `doosan-dnm.cps`. `tormach.cps` kirjoittaa X:n ympäri pyörivän A-akselin, joka muuttuu työvaiheen sisällä, ilman TCP:tä: se muuntaa jokaisen pisteen itse työpöydän koordinaatistoon, antaa A-lukeman kasvaa yli 360:n (PathPilot ei aloita A-lukemaa alusta) ja kirjoittaa A-akselia kääntävät liikkeet käänteisaikasyötöllä (`G93`) pitäen ne syöttöarvon ja koneelle ilmoitetun A-akselin nopeuden rajoissa. Myös `haas.cps` postprosessoi jatkuvat liikkeet, joissa A pyörii X:n ympäri, ilman TCP:tä edellä kuvatuilla syöttösäännöillä. Postprosessorit, jotka eivät tue tätä tilaa, hylkäävät sen. Katso [Koneet, kinematiikka ja TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Kiertoakselin työvaiheet ajavat säteittäisen kenttätarkistuksen: terän vyöhykettä verrataan sovitettuun pintaan, aihioon ja kappaleeseen ylileikkausten varalta. Jos hilaverkko on tuotu karkeampana kuin on luvattu, ylimenevä osa vähennetään tarkistuksen sallimasta poikkeamasta, ja jos ylimenevä osa on tätä suurempi, työvaihe hylätään. Aihio on asetuksen aihiosolidi.

## Päätypinnat ja istukka

Rotary Parallel silittää koko mallin, ja siihen kuuluvat myös sen kaksi päätypintaa akselille asti. Kiertoakselilla oleva tanko on kiinni toisesta päästään. Jos malli päättyy kohtaan, jossa tanko jatkuu istukan sisään, työstökerta kyseisellä päätypinnalla on lastuamista tangon läpi. Siksi Rotary Parallel lukee aihion. Jos aihio jatkuu mallin pään ohi enemmän kuin yhden työkalun halkaisijan verran, pallopään keskipiste ei mene tuon pään ohi: päätypinta jätetään työstämättä, ja työvaiheen huomautus nimeää kyseisen pään. Jos aihio päättyy mallin kanssa samaan kohtaan tai jatkuu yhden työkalun halkaisijan verran tai vähemmän, päätypinnan lastuaminen ulottuu akselille asti. Tee aihiosta yhtä pitkä kuin todellinen tanko, jotta CamCraft näkee siellä olevan materiaalin, ja koeaja ohjelma ilmassa. Mikään asetus ei muuta tätä sääntöä.

Rotary Offset käyttää kaksi kiertoakselin kierrosta jokaista lastuavaa tasoa kohti. Mukana toimitettu microARC 4 -tiedosto ei ilmoita A-akselin liikealueen rajaa ja sallii jatkuvasti kertyvät A-lukemat. Aiempi liikealueeseen -360..360 perustuva hylkäys ei ole enää voimassa. Mukautettu konetiedosto voi ilmoittaa A-akselin liikealueen; postprosessori hylkää lukeman, joka ylittää tämän rajan. Tämä ei varmista todellisen koneen ohjauksen asetuksia, kaapeleita eikä kappaleen kiinnitysvälineitä.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Kiertoakseli työpöydän oikealla puolella

Läpikäyntiohjeissa ([indeksoitu](@/guide/getting-started/first-4axis-part.md) ja [jatkuva](@/guide/getting-started/first-continuous-4axis-part.md)) istukka on -X-päässä: X0 on tangon vapaassa päätypinnassa, ja tanko jatkuu suuntaan -X. microARC 4 voi olla myös työpöydän oikealla puolella. Silloin istukka on +X-päässä, ja tanko jatkuu kohdasta X0 suuntaan +X. Mikä muuttuu:

1. **Konetiedosto.** Kiertoakselin `axis`-vektorin etumerkki määrää A:n kiertosuunnan (`assets/machines/AGENTS.md`). Oikealla puolella yksikkö on käännetty päinvastaiseen suuntaan, joten positiivinen A kääntää kappaletta toiseen suuntaan koneen +X-akselin ympäri. Ota käyttöön **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Se on vasemman puolen tiedosto `tormach-770mx-microarc4.mch`, jossa koneenosalla `arc4` on `"axis": [-1.0, 0.0, 0.0]`. Tormach-postprosessori vaihtaa tätä tiedostoa käytettäessä A-sanojensa etumerkin: 90 asteen kallistus postprosessoidaan muotoon `G0 A-90` (tämän varmistaa `a_reversed_a_vector_posts_the_angle_negated` tiedostossa `crates/app/tests/tormach_fourth_axis.rs`). Älä päätä pelkän työpöydän puolen perusteella: päätä alla olevan MDI-tarkistuksen perusteella.
2. **Kappaleen suunta.** Aseta tangon vapaa päätypinta kohtaan G54 X0 ja istukan puoleinen pää suuntaan +X. Y0 ja Z0 pysyvät A-akselin keskilinjalla kuten ennenkin. Sijoita malli ja aihio niin, että tanko kulkee kohdasta X0 suuntaan +X, kuten se on koneessa. Rotary Parallel jättää mallin istukan puoleisen päätypinnan, joka on nyt +X-pää, koneistamatta, kun aihio jatkuu sen ohi enemmän kuin yhden työkalun halkaisijan verran; työvaiheen huomautus nimeää pään. Tee aihiosta yhtä pitkä kuin todellinen tanko.
3. **Tarkista A-akselin kiertosuunta koneella.** Aja MDI-tilassa komento `G0 A90` asennosta A0 työkalun ollessa reilusti irti. Jos koneen etuosaa (-Y) kohti oleva sivu nousee ylös, käytä tiedostoa `tormach-770mx-microarc4.mch`. Jos takasivu (+Y) nousee ylös, käytä oikean puolen tiedostoa. Aja postprosessori uudelleen muutoksen jälkeen. Älä aja ohjelmaa ennen kuin tämä tarkistus on läpäisty.

**Mitä postprosessori tuottaa.** Kun [indeksoidun esimerkin](@/guide/getting-started/first-4axis-part.md) kappale käännetään päinvastoin oikealle puolelle ja käytetään oikean puolen tiedostoa, se tuottaa vasemman puolen ohjelman, jossa jokaisen X-, Y-, I- ja J-sanan etumerkki on vaihdettu. Z-sanat eivät muutu. Vasemman puolen A-sanat ovat `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Oikealla puolella ne ovat samat, mutta tangon alapuolella olevalle pinnalle tulee `G0 A-180`. Se on sama asento kuin A180, mutta asennosta A90 kiertoakseli kääntyy 270 astetta toiseen suuntaan eikä 90 astetta. Z on kohdassa `G53 G0 Z0` ennen jokaista indeksointia. Testi `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) lukitsee tämän.

Tällä sivulla ei vielä ole simulaattorin lukemaa oikean puolen ohjelmalle eikä myöskään PathPilot-asetukselle, joka sekin kääntää A-akselin suunnan. Jos otat ohjauksessa käyttöön tällaisen asetuksen, A-akselin suunta käännetään kaksi kertaa (kerran postprosessorissa, kerran ohjauksessa), joten käytä vain toista näistä ja varmista se yllä kuvatulla MDI-tarkistuksella ja tyhjällä lastulla.

## Ohje: akselin silitys A-työpöydällä

1. Ota käyttöön Doosan DNM- tai microARC 4 -kone ja sen postprosessori.
2. Tuo akseli niin, että sen keskiakseli on X:n suuntainen, ja aseta nollapisteen siirto kiertoakselin keskilinjalle.
3. Lisää rouhintaa varten **Rotary Offset**: aseta säteittäinen **Stepdown** sekä ylä- ja ala-asemat.
4. Lisää **Rotary Parallel** pallotyökalulla: Cusp height 0.05, ennakkokulma ja sivukallistus nollassa.
5. Aja molemmat ja lue mahdolliset hylkäykset. Aja postprosessointi Doosan-postprosessorilla.

Jos haluat rouhia samoilla työstökerroilla, joilla kappale viimeistellään, aseta Rotary Parallel -työvaiheen Passes-välilehdellä **Stepdown (radial)** Rotary Offsetin sijaan ja **Stock to leave** silitystä varten. Työvaihe lastuaa tällöin työstökertansa tasoina aihion ulkosäteeltä alaspäin jätettävään työvaraan asti ja ohittaa liikkeet, jotka lastuaisivat vain ilmaa. Viimeistele toisella Rotary Parallel -työvaiheella, jossa ei ole lastuamissyvyyttä. Katso [Rotary Parallelin lastuamissyvyys](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Valitse **Rotary Flow** työpöytäsovelluksen ryhmästä **Multi-axis** tai luo `rotary_flow`-työvaihe MCP:n kautta. Käytä pallopäistä työkalua ja valitse mallista ohjainketjut. Kaksi ketjua rajaa yhden kaistaleen; kolmella tai useammalla koneistetaan peräkkäisiä kaistaleita. Yksi kierteinen ketju voi määrittää täyden kierroksen. Työvaihe tarkistaa pallon pyyhkäisemän tilan kappaletta vasten. Sen akselin säätimet, asetukset ja hylkäykset on kuvattu [Rotary Flow -viitesivulla](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Jos haluat rouhia tangosta kappaleen, joka ei ole pyöreä (soikion, nokallisen kappaleen, lavan), aseta Passes-välilehdellä **Stepdown (radial)**. Työvaihe lastuaa tällöin saman kuvion tasoina, joista kukin pysyy yhden lastuamissyvyyden verran ylemmän tason sisäpuolella, aihion ulkosäteeltä alaspäin jätettävään työvaraan asti, ja ohittaa liikkeet, jotka lastuaisivat vain ilmaa. Kaistale, joka ei kata koko aihiota, jättää viereensä seinän, johon työkalun varsi voi osua syvällä tasolla: tällöin verify-tarkistus estää postprosessorin ajon. Viimeistele sitten toisella Rotary Flow -työvaiheella, jossa ei ole lastuamissyvyyttä. Katso [Rotary Flow'n lastuamissyvyys](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Valitse **Rotary Guided** työpöytäsovelluksen ryhmästä **Multi-axis**, Rotary Flow'n vierestä, tai luo `rotary_guided`-työvaihe MCP:n kautta. Käytä pallopäistä työkalua ja valitse mallista yksi tai useampi ohjainketju, esimerkiksi kierretyn tangon uran reuna. Jokainen työstökerta kulkee kappaleen pituuden yhteen suuntaan ja taipuu ohjaimien mukaisesti: ohjaimet ohjaavat työstökertoja eivätkä rajaa aluetta. Työstökerrat kattavat kappaleen joka puolelta; Passes-välilehden **Axial window** rajaa niitä akselin suunnassa.

Vaiheittainen esimerkkiohje tangolle, jonka kierteen kätisyys vaihtuu:

1. Kiinnitä tanko A-akselille kuten Rotary Parallelia varten ja määritä sen ympärille pyöreä aihio.
2. Lisää **Rotary Guided** pallotyökalulla (esimerkiksi 6 mm:n pallo).
3. Valitse Geometry-välilehdellä yhden uran reunaketjut: reunat, jotka kulkevat tankoa pitkin työstökertojen suunnassa, ei päätysilmukoita (Rotary Flow käyttää niitä). Ctrl+click lisää uran reunan jokaisen palan, ja valintamerkeissä lukee **Guide 1**. Valitse toinen ketju kohtaan **Guide 2** sinne, minne ensimmäinen ei ulotu akselin suunnassa; akselin suunnassa limittyvien ohjaimien on kierryttävä samalla tavalla, tai työvaihe hylkää ne ja nimeää ne viestissä.
4. Aseta **Cusp height** (tai määritetty **Stepover**) ja, jos koneistat vain osan pituudesta, **Axial window**.
5. Luo rata (Generate). Huomautukset kertovat, missä kierteen kätisyys vaihtuu; A-akseli vaihtaa siinä suuntaa. Aja postprosessointi Tormach PathPilot -postprosessorilla: tämän työvaihetyypin vertailuohjelma ja katalogin testitapaus on lukittu juuri tähän postprosessoriin.

Jos haluat rouhia tangon samoilla työstökerroilla ennen silitystä, aseta ensimmäisen Rotary Guided -työvaiheen Passes-välilehdellä **Stepdown (radial)** ja **Stock to leave** silitystä varten. Työvaihe lastuaa työstökerrat tasoina, joista kukin pysyy yhden lastuamissyvyyden verran ylemmän tason sisäpuolella, aihion ulkosäteeltä alaspäin, ja ohittaa tyhjät lastut. Se tarvitsee asetuksen aihion ja keskeltä lastuavan pallojyrsimen. Viimeistele sitten toisella Rotary Guided -työvaiheella, jossa ei ole lastuamissyvyyttä. Katso [Rotary Guidedin lastuamissyvyys](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Päätysilmukka tai muu ohjain, joka kääntyy takaisin akselin suunnassa, kaksi samalla asemalla keskenään ristiriitaista ohjainta, tasapäinen työkalu sekä määritetty ennakkokulma tai sivukallistus hylätään, ja viesti nimeää hylätyn kohdan. Asetukset ja täydellinen luettelo ovat [Rotary Guided -viitesivulla](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Ei toteutettu

- 2D-piirroksen (kaiverrustekstin tai kuvion) kiertäminen lieriön ympärille. Engrave ja Trace lastuavat tasaisissa tasoissa; mikään työvaihe ei rullaa piirrosta auki kiertoakselille.
- Käänteisaikasyöttö mielivaltaisille kiertoakselikokoonpanoille. Tormachin ja Haasin jatkuvat tilat kattavat X-akselin ympäri kiertyvän A-työpöydän.
- Asetus Rotary Parallelin aksiaaliselle rajalle. Pelkkä aihio ratkaisee, mikä päätypinta jätetään koneistamatta.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
