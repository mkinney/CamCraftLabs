> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Missä työn alkupiste on ja miten sitä muutetaan

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Jokaisella asetuksella on yksi työn alkupiste (WCS). Se on piste, jota ohjelma kutsuu nimellä X0 Y0 Z0, ja piste, jonka haet koneella koskettamalla. Jos koneen nollapiste ja CamCraftin alkupiste eivät ole sama piste, ohjelma lastuaa väärässä paikassa, esimerkiksi ilmassa kappaleen yläpuolella. Tarkista se ennen ensimmäistä lastuamista.

## Missä CamCraft ilmoittaa alkupisteen olevan

- **WCS-sivu** (napsauta selaimessa asetuksen **WCS**-riviä). Otsikon alla oleva rivi kertoo sanallisesti, missä alkupiste on, esimerkiksi `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Asetuslomakkeessa** on samat sanat sen `origin:`-rivillä, WCS-numeroiden alla.
- **Näkymäikkuna** piirtää alkupisteen WCS-koordinaattiristinä.

Sanallinen kuvaus ilmoittaa alkupisteen sijainnin aihion rajauslaatikkoon nähden tai, jos aihiota ei ole, mallin äärirajoihin nähden. Vasen ja oikea ovat X-suunnassa, etu ja taka Y-suunnassa (seisot edessä, -Y:n puolella) sekä ala ja ylä Z-suunnassa. Jos alkupiste ei ole laatikon kulmassa, särmän keskellä tai keskipisteessä, se ilmoitetaan sen sijaan etäisyyksinä laatikon vasemmasta sivusta, etusivusta ja yläpinnasta.

Sanallinen kuvaus nimeää aihion kohdat aina sen mukaan, miten aihio on koneen työpöydällä, koneen edestä katsottuna. Tämä pätee asetuksessa, jonka kappale on kohdistettu tai kiinnitetty uudelleen (käännetty ympäri tai kierretty), sekä silloin, kun työn alkupiste on kierretty: aihion rajauslaatikko sijoitetaan työpöydälle, ja alkupisteen kiertäminen muuttaa ohjelman akseleita, ei sitä kulmaa, jossa nollapiste on.

Uuden asetuksen alkupiste on maailman alkupisteessä, kunnes sijoitat sen.

## Miten sitä muutetaan

WCS-sivulla voit joko:

- napsauttaa yhtä yhdeksästä **Anchor on**-pisteestä (kun olet ensin valinnut sen Z-tason), jolloin alkupiste sijoitetaan heti; tai
- kirjoittaa **X / Y / Z origin** -arvot ja kulmat ja napsauttaa sitten sivun alareunassa painiketta **Set origin**, joka on painikkeen **Close** vieressä. Painike on harmaana, kun mikään kirjoitettu arvo ei odota käyttöönottoa.

Kun kirjoitettuja arvoja ei ole vielä otettu käyttöön, alatunnisteessa näkyy **Origin not applied**. Sivun sulkeminen ei ota niitä käyttöön. Neljänneskierrokset ja **Level** tulevat voimaan heti.

Sivun alla oleva nollapisteen siirron pudotusvalikko (G54-G59) valitsee vain sen sanan, jonka postprosessori kirjoittaa. Se ei siirrä alkupistettä.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=fi&commit=485ba2026fa8702e87091060be95f53cab10e857) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=fi&commit=485ba2026fa8702e87091060be95f53cab10e857).
