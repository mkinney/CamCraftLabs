+++
title = "Asennus"
description = "Lataa tietokoneellesi sopiva yksi tiedosto ja asenna se vaihe vaiheelta."
weight = 1
aliases = ["guide/install/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

CamCraft on testaukseen tarkoitettu ohjelmisto, jonka versio on vielä alle 1.0. Ennen kuin lastuat metallia, tarkista jokainen ohjelma koneesi omalla simuloinnilla ja tee sille kuivaharjoitusajo kara pysäytettynä ja Z nostettuna.

Lataamiseen ei tarvita GitHub-tiliä. Avaa [uusin julkaisu](https://github.com/NeoTech/Camcraft/releases/latest), vieritä alas **Assets**-luetteloon ja napsauta yhtä tiedostoa. Älä välitä kahdesta tiedostosta, joiden nimi on **Source code**: ne on tarkoitettu ohjelmoijille.

## Minkä tiedoston lataan?

| Tietokoneesi | Lataa tämä tiedosto | Sitten |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, esimerkiksi `camcraft-0.30.0-win-x64-setup.exe` | Kaksoisnapsauta sitä ja noudata asennusohjelman ohjeita. |
| Mac, jossa on Apple Silicon (M1 tai uudempi) | `camcraft-<version>-macos-arm64.dmg`, esimerkiksi `camcraft-0.30.0-macos-arm64.dmg` | Avaa se ja vedä CamCraft Ohjelmat-kansioon. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, esimerkiksi `camcraft-0.30.0-linux-x86_64.AppImage`, tai Ubuntussa tai Debianissa `.deb` | Katso Linux-vaiheet alempaa. |

`<version>` tarkoittaa julkaisunumeroa, esimerkiksi `0.30.0`. Tiedostosi nimessä on tämä numero.

Intel-Macit: valmista latausta ei vielä ole; kysy [Discordissa](https://discord.gg/bBWjkAgX5).

## Windows

1. Lataa `camcraft-<version>-win-x64-setup.exe`.
2. Kaksoisnapsauta sitä. Se asentuu vain omalle käyttäjällesi eikä pyydä järjestelmänvalvojan salasanaa.
3. Windows saattaa näyttää sinisen **Windows protected your PC** -ruudun (SmartScreen), koska asennusohjelma on uusi eikä sitä ole ladattu laajalti. Napsauta **More info** ja sitten **Run anyway**. Suorita se vain, jos latasit sen CamCraftin julkaisusivulta.
4. Käynnistä **CamCraft** Käynnistä-valikosta.

Jos sovellus sulkeutuu käynnistyksen yhteydessä, näyttö jähmettyy tai sinun täytyy ilmoittaa ongelmasta, katso [Windowsin vianmääritys](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Lataa `camcraft-<version>-macos-arm64.dmg`. Se on tarkoitettu Apple Silicon -Maceille (M1 tai uudempi).
2. Avaa se ja vedä `CamCraft.app` Ohjelmat-kansioon.
3. Avaa CamCraft Ohjelmat-kansiosta. Jos macOS ilmoittaa, ettei se voi tarkistaa sovellusta, tai estää sen, yritä ensin avata sovellus kerran. Jos luotat lataukseen, siirry kohtaan **System Settings → Privacy & Security**, vieritä alas ja valitse **Open Anyway**. Katso [Applen ohjeet ensimmäiseen käynnistykseen](https://support.apple.com/en-us/102445).

Developer ID -tunnuksilla koostetut julkaisut on allekirjoitettu ja notarisoitu. Muissa koosteissa käytetään ad hoc -allekirjoitusta, minkä vuoksi macOS 15 tai uudempi saattaa vaatia yllä kuvatun vaiheen.

## Linux

AppImage (mikä tahansa jakelu; mitään ei asenneta):

1. Lataa `.AppImage`-tiedosto.
2. Napsauta tiedostoa tiedostonhallinnassa hiiren oikealla painikkeella, valitse **Properties**, sitten **Permissions** ja salli tiedoston suorittaminen ohjelmana (sanamuoto vaihtelee työpöytäympäristön mukaan). Päätteessä tiedostolle annettu `chmod +x` tekee saman.
3. Kaksoisnapsauta tiedostoa tai suorita se päätteestä.

Ubuntu tai Debian: lataa `.deb`, avaa se ohjelmistojen asennusohjelmalla (tai asenna se pakettityökalulla), käynnistä sitten **CamCraft** sovellusvalikosta tai suorita `camcraft`.

## Muut muodot

- **Windowsin siirrettävä zip:** pura se mihin tahansa ja suorita `camcraft-ui.exe`.
- **Linux DEB tai RPM:** asenna paketti ja käynnistä **CamCraft** sovellusvalikosta tai suorita `camcraft`.
- **Linux TAR.GZ:** pura se ja suorita `./camcraft-ui` puretussa kansiossa.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, suorita sitten `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, sitten `flatpak run io.github.NeoTech.Camcraft`. Freedesktop-ajoympäristö ladataan ensimmäisellä kerralla erikseen.
- **Arch Linux:** asenna julkaisun `pkg.tar.zst` tai koosta paketti arkiston `aur/`-kansion reseptistä komennolla `makepkg -si`.
- **macOS ZIP:** pura se DMG:n käyttämisen sijaan. Sovellus käynnistetään polusta `CamCraft.app/Contents/MacOS/camcraft-ui`, ja komentorivityökalu (`camcraft-cli`) ja postprosessori (`post`) ovat samassa `MacOS`-kansiossa. Tiedosto on `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` sisältää kunkin tiedoston tarkistussumman, jos haluat varmistaa latauksen.

## Mitä arkistot sisältävät

Siirrettävät arkistot sisältävät työpöytäsovelluksen (`camcraft-ui`), komentorivityökalun (`camcraft-cli`), erillisen postprosessorin (`post`) sekä sovelluksen tarvitsemat resurssit: postprosessorit, konemäärittelyt, kuvakkeet, fontit ja teemat. Kunkin arkiston `TESTING.md` sisältää käsin testattavien kohtien luettelon.

## Koostaminen lähdekoodista

Tarvitset Rust-version 1.95 tai uudemman.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Komentorivi on kuvattu suoritettavien esimerkkien kera sivulla [Komentorivi](@/guide/automate/cli.md).

Seuraavaksi: ensimmäinen kappaleesi sivulla [Ensimmäinen käyttökerta](@/guide/getting-started/first-run.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
