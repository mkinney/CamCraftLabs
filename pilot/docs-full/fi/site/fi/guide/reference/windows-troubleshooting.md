+++
title = "Windowsin vianmääritys"
description = "Kokeile toista grafiikkataustajärjestelmää, tarkista jumiutuva PC ja kerää hyödyllinen ongelmaraportti."
weight = 6
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Sovellus ei käynnisty tai sulkeutuu heti

Kokeile toista grafiikkataustajärjestelmää: se on reitti, jolla CamCraft piirtää ikkunansa. Sulje CamCraft, napsauta sen Windows-pikakuvaketta hiiren kakkospainikkeella, valitse **Properties** ja muokkaa kenttää **Target**. Pidä suoritettavan tiedoston polku lainausmerkeissä ja lisää valitsin sulkevan lainausmerkin jälkeen. Esimerkiksi näin, kun polun tilalle vaihdetaan oma asennuksesi:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Napsauta **Apply** ja käynnistä kyseinen pikakuvake. Kokeile yhtä taustajärjestelmää kerrallaan:

- `--gpu-backend vulkan` käyttää Vulkania. Integroidulla AMD-näytönohjaimella CamCraft kokeilee jo valmiiksi Vulkania ennen Direct3D 12:ta. Jos näyttö menee mustaksi automaattisella valinnalla, käynnistä tällä valinnalla.
- `--gpu-backend dx12` käyttää Direct3D 12:ta, Windowsin omaa grafiikkarajapintaa. Erillinen näytönohjain ja hybridikannettava kokeilevat edelleen tätä taustajärjestelmää ensin.
- `--gpu-backend gl` käyttää OpenGL:ää, toista grafiikkarajapintaa, josta voi olla apua, kun ajurilla on ongelmia muiden taustajärjestelmien kanssa.

Nämä valitsimet eivät korjaa ajuria eivätkä takaa, että jokin taustajärjestelmä toimii PC:ssäsi. Kirjaa ylös, mitkä niistä käynnistyvät onnistuneesti. Poista valitsin, kun haluat palata automaattiseen valintaan. Jos saat nimetyn virheilmoituksen, katso [Vianmääritys](@/guide/reference/troubleshooting.md).

## Koko PC jumiutuu tai näytöllä näkyy ”lumisadetta”

Jumiutunut työpöytänäkymä tai vioittunut näyttökuva voi viitata näytönohjaimen ajurin tai laitteiston jumiutumiseen, joka laukeaa, kun CamCraft piirtää 3D-näkymäänsä. Tämä on eri asia kuin pelkän CamCraft-ikkunan sulkeutuminen. Pelkän oireen perusteella viallista osaa ei voi tunnistaa. Yksi ilmoitus koski pöytäkonetta, jossa oli Ryzen 5 ja integroitu Radeon-grafiikka; se ei osoita, että jokaisessa vastaavassa PC:ssä on sama ongelma.

Tallenna työsi ennen testaamista. Kokeile näitä tarkistuksia järjestyksessä ja muuta vain yhtä asiaa kerrallaan:

1. Asenna uusin sopiva näytönohjaimen ajuri valmistajalta [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) tai [NVIDIA](https://www.nvidia.com/en-us/drivers/) näytönohjaimesi ja Windows-versiosi mukaan. Käynnistä tietokone uudelleen ja yritä uudestaan.
2. Integroitu näytönohjain käyttää samaa keskusmuistia (RAM) kuin muu tietokone. Jos BIOSissa on käytössä **XMP**- tai **EXPO**-muistiprofiili, kokeile poistaa se käytöstä, jotta voit testata muistin vakioasetuksilla. Kirjaa alkuperäinen asetus muistiin, jotta voit palauttaa sen. Jos emolevyssä on asetus **UMA Frame Buffer Size**, lähtökohtana on sen tavallinen **Auto**-asetus. Kokeile manuaalista 2–4 GB:n varausta vain, jos emolevyn valmistaja tukee sitä ja RAM-muistia on riittävästi; käytettävissä olevat vaihtoehdot ja sopivat koot riippuvat asennetun RAM-muistin määrästä. Tämä on vianmäärityskokeilu, ei todistettu korjaus jumittumiseen. Se varaa RAM-muistia grafiikalle ja jättää vähemmän muistia Windowsille. Katso [AMD:n UMA-ohje](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Tarkista tietokoneen tai emolevyn valmistajan tukisivulta, onko saatavilla BIOS-päivitys. Noudata kyseisen valmistajan ohjeita täsmälleen omalle mallillesi ja pidä virta kytkettynä koko päivityksen ajan.
4. Vertaa suorittimen ja näytönohjaimen lämpötiloja laitevalmistajan raja-arvoihin. Lopeta testaus, jos lämpötilat nousevat näiden rajojen yli. Tarkista jäähdytys ja hanki laitetukea, jos tietokone pysyy epävakaana.

## Itse tietokoneen testaaminen

Tallenna työsi ja sulje ensin muut sovellukset. Rasitustestit voivat jumittaa epävakaan tietokoneen tai käynnistää sen uudelleen. Näistä työkaluista on ilmaisversiot henkilökohtaiseen käyttöön; ne mainitaan vianmäärityksen vaihtoehtoina, eikä CamCraft suosittele niitä:

| Työkalu | Mitä se tarkistaa |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testaa RAM-muistin, kun tietokone on käynnistetty USB-asemalta. Noudata sen ohjeita USB-aseman valmisteluun; testilevykuvan kirjoittaminen tyhjentää valitun USB-aseman. |
| [OCCT](https://www.ocbase.com/occt) | Testaa suorittimen, RAM-muistin ja grafiikan vakautta ja valvoo lämpötiloja. Suorita yksi testi kerrallaan. |
| [HWiNFO64](https://www.hwinfo.com/) | Näyttää laitteiston anturit, myös suorittimen ja näytönohjaimen lämpötilat; se ei itse rasitustestaa niitä. |

Läpäisty testi ei todista, että jokainen komponentti tai ajuri on kunnossa. Kirjaa virheet ja lämpötilat muistiin sen sijaan, että pakottaisit jumittuvan tietokoneen toistuvasti saman testin läpi.

## Mitä meille kannattaa lähettää

Ilmoita CamCraftin **versio**, Windows-versiosi, kokeilemasi grafiikkataustajärjestelmä ja tarkka vaihe, jossa vika ilmeni. Kerro, sulkeutuiko vain CamCraft vai lakkasiko koko tietokone vastaamasta. Liitä mukaan virheilmoituksen teksti ja pieni projekti, jolla ongelman saa toistettua, jos voit jakaa sellaisen.

Paina **Windows+R**, kirjoita `dxdiag`, paina **Enter** ja valitse sitten **Save All Information**. Raportti kuvaa näytönohjaimesi laitteiston ja ajurit. Se sisältää **tietokoneen nimen**. Lue raportti ennen jakamista ja poista henkilökohtaiset tiedot, joita et halua julkaista.

CamCraft ylläpitää lokitiedostoa `%APPDATA%\camcraft\camcraft.log` ja kirjoittaa samat diagnostiikkatiedot päätteeseen, josta se käynnistettiin. Jokainen käynnistys lisää tietoja tiedostoon. Löydät sen painamalla **Windows+R**, kirjoittamalla `%APPDATA%\camcraft` ja painamalla **Enter**.

Jos haluat kokeilla toista grafiikkataustajärjestelmää, avaa **Command Prompt** (`cmd.exe`) ja suorita seuraava komento käyttäen oman suoritettavan tiedostosi polkua:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Toista ongelma ja sulje CamCraft. Tarkista ennen lokin jakamista, ettei siinä ole henkilökohtaisia tietoja. Koko tietokoneen jumittuminen voi estää viimeisten viestien kirjoittamisen.

Lähetä raportti ja saatavilla oleva loki [GitHub-ongelmailmoituksena](https://github.com/NeoTech/Camcraft/issues) tai [CamCraftin Discordiin](https://discord.gg/bBWjkAgX5). Siellä olevat ilmoitukset voivat olla julkisia.

## Windows on ARM ja virtuaalikoneet

Windows-julkaisu on x64-käännös. ARM-laitteiden Windows 11 suorittaa sen x64-emuloinnin kautta, mikä lisää kuormitusta. Virtuaalikoneet ovat lisäksi riippuvaisia näytönohjaimista ja ajureista, jotka ne tarjoavat Windowsille.

Eräässä raportoidussa Parallelsin ARM-virtuaalikoneessa CamCraft toimi ohjelmistorenderöijällä, joka piirtää suorittimella ja oli hitaampi. Tämä on kyseisestä kokoonpanosta raportoitu tulos, ei takuu yhteensopivuudesta muiden virtuaalikoneiden tai ARM-tietokoneiden kanssa. Ilmoita raportissasi virtuaalikonetuote, Windows-versio ja näytönohjain.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
