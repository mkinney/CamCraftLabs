+++
title = "Instalacija"
description = "Preuzmite jednu datoteku za svoj računar i instalirajte je, korak po korak."
weight = 1
aliases = ["guide/install/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

CamCraft je softver prije verzije 1.0, namijenjen testiranju. Prije rezanja metala provjerite svaki program u simulaciji same mašine i izvršite probni hod s isključenim vretenom i podignutom osom Z.

Za preuzimanje vam ne treba GitHub račun. Otvorite [najnovije izdanje](https://github.com/NeoTech/Camcraft/releases/latest), pomjerite se dolje do liste **Assets** i kliknite jednu datoteku. Zanemarite dvije datoteke s nazivom **Source code**: one su za programere.

## Koju datoteku da preuzmem?

| Vaš računar | Preuzmite ovu datoteku | Zatim |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, na primjer `camcraft-0.30.0-win-x64-setup.exe` | Dvaput kliknite na nju i slijedite instalacijski program. |
| Mac s čipom Apple Silicon (M1 ili noviji) | `camcraft-<version>-macos-arm64.dmg`, na primjer `camcraft-0.30.0-macos-arm64.dmg` | Otvorite je i prevucite CamCraft u Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, na primjer `camcraft-0.30.0-linux-x86_64.AppImage`, ili `.deb` na Ubuntuu ili Debianu | Pogledajte korake za Linux u nastavku. |

`<version>` označava broj izdanja, kao što je `0.30.0`. Vaša datoteka ima taj broj u nazivu.

Intel Mac računari: gotovo preuzimanje još ne postoji; pitajte na [Discordu](https://discord.gg/bBWjkAgX5).

## Windows

1. Preuzmite `camcraft-<version>-win-x64-setup.exe`.
2. Dvaput kliknite na nju. Instalira se samo za vašeg korisnika i ne traži administratorsku lozinku.
3. Windows može prikazati plavi okvir **Windows protected your PC** (SmartScreen) jer je instalacijski program nov i nije često preuziman. Kliknite **More info**, zatim **Run anyway**. Pokrenite ga samo ako ste ga preuzeli sa stranice izdanja za CamCraft.
4. Pokrenite **CamCraft** iz menija Start.

Ako se aplikacija zatvori pri pokretanju, prikaz se zamrzne ili trebate prijaviti problem, pogledajte [Rješavanje problema na Windowsu](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Preuzmite `camcraft-<version>-macos-arm64.dmg`. Namijenjena je za Mac računare s čipom Apple Silicon (M1 ili noviji).
2. Otvorite je i prevucite `CamCraft.app` u Applications.
3. Otvorite CamCraft iz Applications. Ako macOS javi da ne može provjeriti aplikaciju ili je blokira, prvo jednom pokušajte otvoriti aplikaciju. Ako vjerujete preuzetoj datoteci, idite na **System Settings → Privacy & Security**, pomjerite se dolje i odaberite **Open Anyway**. Pogledajte [Appleove upute za prvo pokretanje](https://support.apple.com/en-us/102445).

Izdanja napravljena s Developer ID vjerodajnicama potpisana su i ovjerena (notarized). Ostale verzije koriste ad hoc potpisivanje, zbog čega macOS 15 ili noviji može tražiti gornji korak.

## Linux

AppImage (bilo koja distribucija; ništa se ne instalira):

1. Preuzmite `.AppImage` datoteku.
2. U upravitelju datoteka kliknite desnim dugmetom na nju, odaberite **Properties**, zatim **Permissions**, i dozvolite izvršavanje datoteke kao programa (tekst se razlikuje ovisno o radnom okruženju). U terminalu `chmod +x` nad datotekom radi isto.
3. Dvaput kliknite na datoteku ili je pokrenite iz terminala.

Ubuntu ili Debian: preuzmite `.deb`, otvorite ga svojim programom za instalaciju softvera (ili ga instalirajte alatom za pakete), zatim pokrenite **CamCraft** iz menija aplikacija ili pokrenite `camcraft`.

## Ostali formati

- **Prenosivi zip za Windows:** raspakujte ga bilo gdje i pokrenite `camcraft-ui.exe`.
- **Linux DEB ili RPM:** instalirajte paket i pokrenite **CamCraft** iz menija aplikacija ili pokrenite `camcraft`.
- **Linux TAR.GZ:** raspakujte ga i pokrenite `./camcraft-ui` iz raspakovanog foldera.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, zatim pokrenite `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, zatim `flatpak run io.github.NeoTech.Camcraft`. Freedesktop runtime preuzima se zasebno prvi put.
- **Arch Linux:** instalirajte `pkg.tar.zst` iz izdanja ili izgradite paket prema receptu u folderu `aur/` repozitorija pomoću `makepkg -si`.
- **macOS ZIP:** raspakujte ga umjesto korištenja DMG-a. Aplikacija se pokreće iz `CamCraft.app/Contents/MacOS/camcraft-ui`, a alat komandne linije (`camcraft-cli`) i postprocesor (`post`) nalaze se u istom folderu `MacOS`. Datoteka je `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` navodi kontrolni zbir za svaku datoteku, ako želite provjeriti preuzimanje.

## Šta se nalazi u arhivama

Prenosive arhive sadrže desktop aplikaciju (`camcraft-ui`), alat komandne linije (`camcraft-cli`), samostalni postprocesor (`post`) i resurse koji su aplikaciji potrebni: postprocesore, definicije mašina, ikone, fontove i teme. `TESTING.md` u svakoj arhivi navodi provjere za ručno testiranje.

## Izgradnja iz izvornog koda

Potreban vam je Rust 1.95 ili noviji.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Komandna linija opisana je, s primjerima koji se mogu pokrenuti, u odjeljku [Komandna linija](@/guide/automate/cli.md).

Sljedeće: vaš prvi dio, u odjeljku [Prvo pokretanje](@/guide/getting-started/first-run.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
