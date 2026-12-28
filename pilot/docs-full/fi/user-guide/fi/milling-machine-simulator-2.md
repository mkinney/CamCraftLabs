> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testaaminen jyrsintäpelissä Milling Machine Simulator 2

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Pelissä Milling Machine Simulator 2 on "Five-axis CNC mill" (viisiakselinen CNC-jyrsinkone): vaakakarainen jyrsinkone, jonka rakenne vastaa Grob G550 -konetta. CamCraftissa on sille konetiedosto, ja CamCraft tekee sen ohjelmat Fanuc-postprosessorilla. Tämä opas kertoo, miten ohjelma ajetaan postprosessorilla, miten se ajetaan pelissä ensimmäisen kerran ja mitä pitää tarkistaa. Työ on issue #7522. Kerro siellä, mitä näet.

CamCraftia ei ole vielä kokeiltu peliä vastaan. Pidä jokaista ohjelmaa testaamattomana, kunnes olet ajanut alla olevan ilmassa ajettavan testisarjan.

## Kone

- **Konetiedosto:** `Horizontal 5-axis A/B (G550-style, MMS2)` konekirjastossa (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Akselit:** kara on vaakasuorassa Z:n suuntaisesti. X on vaakasuora, Y osoittaa ylöspäin. Työpöytä on kääntövarren päällä (A, X:n ympäri, -45 – +225 deg). Kiertoakselin pöytä (B) on varren päällä ja pyörii rajattomasti.
- **Asennossa A0 B0 työpöydän pinta osoittaa ylöspäin.** Silloin B pyörii pystysuoran linjan (Y) ympäri. Asennossa A90 työpöydän pinta on karaa kohti.
- **Liikealueet:** X 510, Y 825, Z 1350 mm (pelin näyttämät luvut).
- **Ohjaus:** Fanuc-tyylinen G-koodi, jossa on 5-akselinen työkalun keskipisteen ohjaus (`G43.4`). Ohjelma ilmoittaa työkalun kärjen sijainnin työkappaleen nollapisteen suhteen, ja ohjaus kääntää A:ta ja B:tä sekä liikuttaa X:ää, Y:tä ja Z:aa niin, että kärki pysyy radalla. Peli asettaa työkappaleen nollapisteen asennossa A0 B0.

Arvot, joita ei tiedetä, on merkitty konetiedostoon sanalla EXAMPLE, tai niitä ei ole ilmoitettu (katso "Avoimet kysymykset").

## Määritä työ CamCraftissa

1. **Kone:** valitse asetukselle `Horizontal 5-axis A/B (G550-style, MMS2)`. Sen postprosessori on `Fanuc`.
2. **Postprosessorin valinta:** aseta Fanuc-postprosessorin valinnoissa (ryhmä "Behavior") kohdan **Tool offset words** arvoksi **Mounted tool**. Peli käyttää karassa olevan työkalun pituutta ja sädettä, joten postprosessori kirjoittaa silloin `G43`, `G43.4` ja `G41`/`G42` ilman `H`-sanaa ja ilman `D`-sanaa. Tällä valinnalla postprosessori ei hyväksy kulutuskorjausta: peli käyttää työkalun koko sädettä. Komentoriviltä: `--option toolOffsetWords=mounted`.
3. **Työkappaleen nollapiste (WCS):** ohjelman X:n, Y:n ja Z:n täytyy olla samat kuin pelissä asennossa A0 B0. Käännä asetuksen WCS niin, että:
   - WCS X on koneen X:n suuntainen (vasemmalta oikealle, kun katsot työpöytää kohti);
   - WCS Y osoittaa ylöspäin, ulos työpöydän pinnasta (jos kappale on mallinnettu Z ylöspäin, WCS Y on mallin +Z);
   - WCS Z osoittaa kappaleesta karaa kohti (vaakasuorassa).

   Tarkista WCS-koordinaattiristi näkymäikkunassa ennen kuin ajat postprosessorin. Kappaleen yläpintaan päästään silloin asennossa A90. 3-akselinen työvaihe asennossa A0 B0 lastuaa sitä kappaleen pintaa, joka on karaa kohti.
4. **Alkupiste:** sijoita WCS:n alkupiste B-akselille (pyörivän työpöydän keskelle), jos voit, esimerkiksi aihion yläpinnan keskelle. CamCraftin oma indeksointitarkistus olettaa, että A- ja B-linjat kulkevat alkupisteen kautta. `G43.4`-tuloste ei riipu siitä: peli pitää kärjen sijainnin asettamasi työkappaleen nollapisteen suhteen.

## Postprosessorin ajo

Aja postprosessori tavalliseen tapaan ja tallenna ohjelma `.nc`-tiedostona. Ohjelma:

- alkaa merkillä `%` ja `O`-numerolla ja kirjoittaa koodin `G21` (mm);
- kytkee päälle koodin `G43.4` ennen ensimmäistä kallistettua liikettä ja kirjoittaa A:n ja B:n `G00`/`G01`-lauseisiin; syöttö on yksikössä mm/min (`G94`);
- kirjoittaa koneen A- ja B-kulmat (positiivinen A kääntää työpöydän pintaa karaa kohti, katso "Avoimet kysymykset");
- antaa B:n mennä yli 360 deg: B kulkee lyhintä tietä edellisestä kulmasta, joten kohdan B 180 ylittävä työstökerta jatkuu arvoon 190 eikä palaa arvoon -170;
- nostaa työvaiheiden välillä Z:aa koodilla `G91 G28 Z0` ja kääntää A:n ja B:n takaisin nollaan. Jos B on silloin arvossa 270 tai 360, se kääntyy saman verran takaisin Z:n ollessa ylös nostettuna.

CamCraft ei suostu ajamaan postprosessoria seuraavissa tapauksissa, ja se nimeää kohteen ilmoituksessa:

- A on alueen -45..225 deg ulkopuolella;
- lastuaminen, joka kääntäisi A:ta tai B:tä paljon enemmän kuin sen työkaluakseli muuttuu. Näin käy lähellä asentoa A90, jossa B:llä ei ole merkitystä: jos rata kulkee työpöydän keskilinjan yli työkalun ollessa keskilinjan suuntainen, B:n täytyy kääntyä siinä puoli kierrosta. Jaa rata osiin tai kallista työkalua poispäin pystysuorasta;
- kallistettu kiinteä työkierto (`G81`-`G89` koodin `G43.4` ollessa voimassa).

## Lataa ohjelma peliin

Kopioi `.nc`-tiedosto kansioon, josta peli lukee ohjelmansa, ja avaa se viisiakselisella jyrsinkoneella. Peli näyttää lauseet näytöllään.

## Ensimmäinen turvallinen testi: ilmassa ajettava testisarja

Käytä ensin kansion `docs/tester-kits/horizontal-ab-5axis-mms2/` ohjelmia. Ne pitävät kärjen vähintään 10 mm etäisyydellä 100 mm kuutiosta eivätkä koskaan lastua. Lue kansion README-tiedostosta, mitä kukin ohjelma tekee.

1. Aseta 100 mm kuutio työpöydälle keskitettynä B-akselille. Käytä työkalua, jonka halkaisija on enintään 10 mm ja pituus enintään 80 mm.
2. Aseta asennossa A0 B0 G54 kuution yläpinnan keskelle. **Aseta ensimmäistä ajoa varten G54 Y 100 mm pintaa korkeammalle.** Silloin kaikki ajetaan 100 mm kuution yläpuolella.
3. Aja `indexed_faces.nc` **lause kerrallaan** -tilassa ja **syötön ja pikaliikkeen ohitus (override) pieneen arvoon asetettuna**, jos pelissä on ne. Tarkkaile jokaista lausetta ennen kuin käynnistät seuraavan.
4. Kun ensimmäinen ajo onnistuu, aseta G54 Y takaisin pinnalle ja aja ohjelma uudelleen. Aja sitten `tcp_cone.nc` samalla tavalla.

## Mitä tarkistaa

- **Ohjelma latautuu.** Kerro meille, jos peli ei hyväksy merkkiä `%`, riviä `O0001`, koodia `G43 Z200.` ilman `H`-sanaa tai jotakin muuta lausetta. Ilmoita kyseinen rivi.
- **+A-suunta.** Ensimmäisessä `A90.`-lauseessa työpöydän pinnan täytyy kääntyä karaa kohti. Jos se kääntyy poispäin, pysäytä: konetiedoston A-etumerkki on peliin nähden väärä.
- **+B-suunta.** Ohjelmassa `indexed_faces.nc` lause `B90.` tuo karaa kohti sen kuution pinnan, joka oli suunnassa +X (asennossa A0 B0). Jos esiin tulee -X-pinta, B-etumerkki on väärä.
- **Työkalun keskipisteen ohjaus.** Ohjelmassa `tcp_cone.nc` kärjen täytyy pysyä yhdessä pisteessä, kun A ja B kääntyvät. Ohjelmassa `indexed_faces.nc` neljän yläpinnan yläpuolella ajettavan neliön (B0, B90, B180, B-90) täytyy osua samaan kohtaan kuutiossa.
- **B jatkaa eteenpäin.** B nousee sivuilla arvoon 270 ja kartiossa arvoon 360. Se ei saa kääntyä takaisin kohdassa 180.
- **Ei törmäystä.** CamCraft on tarkistanut työkalun rungon vain kuutiota vasten. Se ei tunne kääntövarren, työpöydän eikä karan kotelon muotoa. Tarkkaile niitä, kun A kallistuu kohti arvoa -45 ja kohti arvoa 90.

## Mitä CamCraft ei tässä tarkista

- `camcraft-sim` ei pysty lukemaan ohjelmia, joissa on A- ja B-sanoja, joten aihion simulointia ei voi ajaa niille. Testisarjan testit tarkistavat työkalun rungon kuutiota vasten omalla mallillaan.
- CamCraftin konetarkistus arvioi A-liikealueen, kunkin liikkeen nivelhaaran sekä X:n, Y:n ja Z:n sellaisina kuin ohjelma ne ilmoittaa (kärki työkappaleen nollapisteen suhteen). Se ei arvioi luistien asemia koodin `G43.4` ollessa voimassa: peli muuntaa kärjen sijainnin luistien asemiksi, eikä CamCraft tiedä, missä kiertoakselien keskipisteet ovat. Ohjelma, joka läpäisee tarkistuksen, voi silti saavuttaa pelissä luistin rajan.

## Avoimet kysymykset

Vastaa niihin tiketissä #7522. Jokainen vastaus muuttaa konetiedostoa, ja jotkin muuttavat ohjelmaa.

1. Missä A-akselin linja on koneen nollapisteeseen nähden, ja missä on B-työpöydän keskipiste? Kuinka korkealla työpöydän yläpinta on B-keskipisteen yläpuolella?
2. Mihin suuntaan työpöytä kääntyy suunnassa +A ja suunnassa +B?
3. Mitkä ovat X:n, Y:n ja Z:n pikaliikenopeudet ja suurin syöttö (mm/min) sekä A:n ja B:n (deg/min)?
4. Missä työkalunvaihto tapahtuu? Missä koneen Z0 on: onko se vetäytymisasema, poispäin työpöydästä?
5. Hylkääkö peli `H`-sanan koodien `G43`/`G43.4` yhteydessä ja `D`-sanan koodien `G41`/`G42` yhteydessä, tai jättääkö se ne huomiotta?
6. Alkaako B-näyttö alusta kohdassa 360 deg, vai säilyttääkö se usean kierroksen arvon (esimerkiksi 720)?
7. Mikä on suurin karan pyörimisnopeus, ja kuinka monta työkalupaikkaa on?
8. Hyväksyykö peli merkin `%` ja `O`-numerorivin ohjelman alussa?

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
