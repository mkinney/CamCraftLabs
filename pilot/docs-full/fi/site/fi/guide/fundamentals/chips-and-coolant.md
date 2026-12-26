+++
title = "Lastun poisto ja lastuamisneste"
description = "Lastujen poistaminen syvästä lastuamisesta ja CamCraftin kirjoittamat lastuamisnesteen asetukset."
weight = 5
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Periaatteet

**Lastujen on poistuttava lastuamiskohdasta.** Syvään taskuun tai uraan jäävä lastu lastutaan uudelleen. Se kuumentaa särmää, vaurioittaa pintaa ja voi juuttaa työkalun. Riski kasvaa syvyyden myötä, kapeissa urissa (joissa lastuilla ei ole minne mennä) ja tahmeilla materiaaleilla.

**Syvät taskut ja urat.** Lastua rajoitetun syvyisin portain äläkä koko kierukkauran pituudella. Urassa lastut pääsevät pois vain lastu-uraa pitkin, joten käytä kevyempää lastuamista, pienempää lastuamissyvyyttä tai työkalua, jossa on vähemmän lastu-uria.

**Yleispistoporaus.** Syvässä reiässä pora vetäytyy porausvaiheiden välillä osittain tai kokonaan, jotta lastut poistuvat ja lastuamisneste pääsee kärkeen. Vetäytyminen on yleensä tarpeen reiässä, joka on syvempi kuin muutama halkaisija.

**Ilma, sumu vai tulva.** Tulvana syötettävä lastuamisneste jäähdyttää ja huuhtoo lastut pois, ja se sopii teräkselle ja syvään lastuamiseen. Sumu on kevyempi. Ilmapuhallus poistaa lastut ja välttää lämpöshokin, jonka katkonainen lastuamisneste aiheuttaa kovametallille; se on yleinen valinta alumiinille ja muoveille. Työkalun läpi syötettävä lastuamisneste tuo nestettä syvän reiän pohjalle työkalun kärkeen.

## Mitä CamCraft tekee

- **Yleispistoporaus.** Poraustyövaiheen **Cycle** tarjoaa vaihtoehdon **Peck** lastun katkaisuun ja vaihtoehdon **Deep peck (full retract)**, jossa vetäytyminen porausvaiheiden välillä on täydellinen, sekä poraus-, kierteitys- ja avartamistyökierrot. **Peck depth** määrää askelkoon. **Dwell at bottom** koskee työkiertoja, jotka tukevat sitä.
- **Stepdown** rajoittaa tasokohtaista syvyyttä taskuissa ja urissa.
- **Coolant** on työvaihekohtainen valinta: **Off**, **Flood**, **Mist**, **Air** tai **Through tool**. Postprosessori kytkee työvaiheeseen koneen oman koodin. **Air** on ilmapuhallus, joka poistaa lastut ilman nestettä. Jos koneelle ei ole ilmoitettu valinnalle koodia, kuten ilmalle koneessa, jossa ei ole ilmaa koskevaa merkintää, tai työkalun läpi syötettävälle lastuamisnesteelle koneessa, jossa sitä ei ole, valinta estää postprosessorin ajon ja ilmoituksessa mainitaan valinta nimeltä, eikä koodia kirjoiteta arvauksena. Jäähdytysnesteen tilat määritellään konetiedostossa; katso [Konetyypit](@/guide/check-and-post/machines.md). Kone, jonka ainoa jäähdytys on ilma, aloittaa uudet työvaiheet valinnalla **Air**.
- **Oletus tulee koneelta.** Uusi työvaihe alkaa sillä lastuamisnesteellä, jonka sen konetiedosto ilmoittaa oletukseksi. Grbl-, grblHAL-, TinyG- ja Sienci AltMill -jyrsimet aloittavat uudet työvaiheet valinnalla **Off**: useimmissa harrastelijajyrsimissä ei ole tulvajäähdytystä, ja niiden M8-nasta on usein kytkemättä tai ohjaa jotakin muuta. Flood ja Mist ovat edelleen tarjolla jyrsimelle, jossa ne ovat. Konetiedosto, joka ei ilmoita oletusta, aloittaa uudet työvaiheet valinnalla **Flood** tai ensimmäisellä lastuamisnesteellään, jos se ei ilmoita tulvajäähdytystä. Työvaihe säilyttää siihen tallennetun lastuamisnesteen, joten olemassa oleva asiakirja postprosessoituu kuten ennenkin.
- **Asiakirja säilyttää oman kopionsa koneesta.** Ennen tämän oletuksen olemassaoloa tallennettu asiakirja aloittaa uudet työvaiheet edelleen valinnalla **Flood**. Saat koneen oletuksen valitsemalla koneen uudelleen koneen valitsimessa.

CamCraft ei mallinna lastuja, joten se ei voi kertoa, että ura tukkeutuu. Tarkkaile ensimmäistä lastuamista.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
