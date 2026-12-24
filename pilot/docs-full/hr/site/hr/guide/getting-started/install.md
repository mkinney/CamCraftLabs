+++
title = "Instalacija"
description = "Preuzmite jednu datoteku za svoje računalo i instalirajte je, korak po korak."
weight = 1
aliases = ["guide/install/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

CamCraft je softver za testiranje u verziji prije 1.0. Prije rezanja metala provjerite svaki program u vlastitoj simulaciji svog stroja i napravite probni hod s isključenim vretenom i podignutom osi Z.

Za preuzimanje vam ne treba GitHub račun. Otvorite [najnovije izdanje](https://github.com/NeoTech/Camcraft/releases/latest), pomaknite se dolje do popisa **Assets** i kliknite jednu datoteku. Zanemarite dvije datoteke pod nazivom **Source code**: one su za programere.

## Koju datoteku preuzeti?

| Vaše računalo | Preuzmite ovu datoteku | Zatim |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, na primjer `camcraft-0.30.0-win-x64-setup.exe` | Dvaput je kliknite i slijedite upute instalacijskog programa. |
| Mac s Apple Siliconom (M1 ili noviji) | `camcraft-<version>-macos-arm64.dmg`, na primjer `camcraft-0.30.0-macos-arm64.dmg` | Otvorite datoteku i povucite CamCraft u Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, na primjer `camcraft-0.30.0-linux-x86_64.AppImage`, ili `.deb` na Ubuntuu ili Debianu | Pogledajte korake za Linux u nastavku. |

`<version>` označava broj izdanja, kao što je `0.30.0`. Vaša datoteka ima taj broj u nazivu.

Mac računala s Intelom: još nema gotovog preuzimanja; pitajte na [Discordu](https://discord.gg/bBWjkAgX5).

## Windows

1. Preuzmite `camcraft-<version>-win-x64-setup.exe`.
2. Dvaput kliknite datoteku. Instalira se samo za vašeg korisnika i ne traži administratorsku lozinku.
3. Windows može prikazati plavi okvir **Windows protected your PC** (SmartScreen) jer je instalacijski program nov i nije ga preuzelo mnogo korisnika. Kliknite **More info**, zatim **Run anyway**. Pokrenite ga samo ako ste ga preuzeli sa stranice izdanja CamCrafta.
4. Pokrenite **CamCraft** iz izbornika Start.

Ako se aplikacija zatvara pri pokretanju, ako se zaslon zamrzne ili trebate prijaviti problem, pogledajte [Rješavanje problema u sustavu Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Preuzmite `camcraft-<version>-macos-arm64.dmg`. Namijenjena je za Mac računala s Apple Siliconom (M1 ili noviji).
2. Otvorite datoteku i povucite `CamCraft.app` u Applications.
3. Otvorite CamCraft iz mape Applications. Ako macOS javi da ne može provjeriti aplikaciju ili je blokira, najprije jednom pokušajte otvoriti aplikaciju. Ako vjerujete preuzimanju, idite na **System Settings → Privacy & Security**, pomaknite se dolje i odaberite **Open Anyway**. Pogledajte [Appleove upute za prvo pokretanje](https://support.apple.com/en-us/102445).

Izdanja izgrađena s vjerodajnicama Developer ID potpisana su i ovjerena (notarized). Ostale verzije koriste ad hoc potpisivanje, zbog čega macOS 15 ili noviji može tražiti prethodni korak.

## Linux

AppImage (bilo koja distribucija; ništa se ne instalira):

1. Preuzmite datoteku `.AppImage`.
2. U upravitelju datoteka kliknite datoteku desnom tipkom, odaberite **Properties**, zatim **Permissions** i dopustite izvršavanje datoteke kao programa (tekst se razlikuje ovisno o radnoj površini). U terminalu isto radi `chmod +x` primijenjen na datoteku.
3. Dvaput kliknite datoteku ili je pokrenite iz terminala.

Ubuntu ili Debian: preuzmite `.deb`, otvorite ga instalacijskim programom za softver (ili ga instalirajte alatom za pakete), zatim pokrenite **CamCraft** iz izbornika aplikacija ili pokrenite `camcraft`.

## Ostali formati

- **Prijenosni zip za Windows:** raspakirajte ga bilo gdje i pokrenite `camcraft-ui.exe`.
- **Linux DEB ili RPM:** instalirajte paket i pokrenite **CamCraft** iz izbornika aplikacija ili pokrenite `camcraft`.
- **Linux TAR.GZ:** raspakirajte ga i pokrenite `./camcraft-ui` iz raspakirane mape.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, zatim pokrenite `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, zatim `flatpak run io.github.NeoTech.Camcraft`. Freedesktop runtime prvi se put preuzima zasebno.
- **Arch Linux:** instalirajte `pkg.tar.zst` iz izdanja ili izgradite recept u mapi `aur/` repozitorija naredbom `makepkg -si`.
- **macOS ZIP:** raspakirajte ga umjesto korištenja DMG-a. Aplikacija se pokreće iz `CamCraft.app/Contents/MacOS/camcraft-ui`, a alat naredbenog retka (`camcraft-cli`) i postprocesor (`post`) nalaze se u istoj mapi `MacOS`. Datoteka je `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` navodi kontrolni zbroj za svaku datoteku, ako želite provjeriti preuzimanje.

## Što se nalazi u arhivama

Prijenosne arhive sadrže aplikaciju za radnu površinu (`camcraft-ui`), alat naredbenog retka (`camcraft-cli`), samostalni postprocesor (`post`) i resurse koji su aplikaciji potrebni: postprocesore, definicije strojeva, ikone, fontove i teme. `TESTING.md` u svakoj arhivi navodi provjere za ručno testiranje.

## Izgradnja iz izvornog koda

Potreban vam je Rust 1.95 ili noviji.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Naredbeni redak opisan je, s primjerima koji se mogu pokrenuti, u [Naredbeni redak](@/guide/automate/cli.md).

Sljedeće: vaš prvi dio, u [Prvo pokretanje](@/guide/getting-started/first-run.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
