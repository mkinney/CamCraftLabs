+++
title = "Instalazioa"
description = "Deskargatu zure ordenagailurako fitxategi bakarra eta instalatu, urratsez urrats."
weight = 1
aliases = ["guide/install/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

CamCraft probetarako softwarea da, 1.0 bertsioaren aurrekoa. Metalean ebaketarik egin aurretik, egiaztatu programa bakoitza zure makinak berak duen simulazioan, eta egin proba materialik gabe, ardatz nagusia geldirik eta Z igota.

Ez duzu GitHub konturik behar deskargatzeko. Ireki [azken bertsioa](https://github.com/NeoTech/Camcraft/releases/latest), joan behera **Assets** zerrendaraino eta egin klik fitxategi batean. Ez egin kasurik **Source code** izeneko bi fitxategiei: programatzaileentzat dira.

## Zein fitxategi deskargatu behar dut?

| Zure ordenagailua | Deskargatu fitxategi hau | Ondoren |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, adibidez `camcraft-0.30.0-win-x64-setup.exe` | Egin klik bikoitza eta jarraitu instalatzaileari. |
| Apple Silicon duen Mac-a (M1 edo berriagoa) | `camcraft-<version>-macos-arm64.dmg`, adibidez `camcraft-0.30.0-macos-arm64.dmg` | Ireki eta arrastatu CamCraft Applications karpetara. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, adibidez `camcraft-0.30.0-linux-x86_64.AppImage`, edo `.deb` Ubuntu edo Debian sistemetan | Ikusi beheko Linux-erako urratsak. |

`<version>` bertsio-zenbakiaren ordez dago, adibidez `0.30.0`. Zure fitxategiak zenbakia du izenean.

Intel Mac-ak: oraindik ez dago prest dagoen deskargarik; galdetu [Discord](https://discord.gg/bBWjkAgX5) zerbitzarian.

## Windows

1. Deskargatu `camcraft-<version>-win-x64-setup.exe`.
2. Egin klik bikoitza. Zure erabiltzailearentzat bakarrik instalatzen da, eta ez du administratzailearen pasahitzik eskatzen.
3. Baliteke Windows-ek **Windows protected your PC** (SmartScreen) koadro urdin bat erakustea, instalatzailea berria delako eta asko deskargatu ez delako. Egin klik **More info** estekan, eta gero **Run anyway** botoian. Exekutatu CamCraft-en bertsioen orritik deskargatu baduzu bakarrik.
4. Abiarazi **CamCraft** Hasiera menutik.

Aplikazioa abiaraztean ixten bada, pantaila izozten bada edo arazo baten berri eman behar baduzu, ikusi [Windows-eko arazoen konponketa](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Deskargatu `camcraft-<version>-macos-arm64.dmg`. Apple Silicon duten Mac-entzat da (M1 edo berriagoa).
2. Ireki eta arrastatu `CamCraft.app` Applications karpetara.
3. Ireki CamCraft Applications karpetatik. macOS-ek esaten badu ezin duela aplikazioa egiaztatu, edo blokeatzen badu, saiatu aurrena aplikazioa behin irekitzen. Deskargaz fidatzen bazara, joan **System Settings → Privacy & Security** atalera, joan behera eta aukeratu **Open Anyway**. Ikusi [Apple-ren lehen abiarazterako argibideak](https://support.apple.com/en-us/102445).

Developer ID kredentzialekin konpilatutako bertsioak sinatuta eta notarizatuta daude. Gainerako konpilazioek ad hoc sinadura erabiltzen dute; horregatik, macOS 15 edo berriagoak goiko urratsa eska dezake.

## Linux

AppImage (edozein banaketa; ez da ezer instalatzen):

1. Deskargatu `.AppImage` fitxategia.
2. Zure fitxategi-kudeatzailean, egin eskuineko klik fitxategian, aukeratu **Properties**, gero **Permissions**, eta baimendu fitxategia programa gisa exekutatzea (testua mahaigainaren araberakoa da). Terminal batean, fitxategiari `chmod +x` aplikatzeak gauza bera egiten du.
3. Egin klik bikoitza fitxategian, edo exekutatu terminaletik.

Ubuntu edo Debian: deskargatu `.deb`, ireki zure software-instalatzailearekin (edo instalatu zure pakete-tresnarekin), eta gero abiarazi **CamCraft** aplikazioen menutik, edo exekutatu `camcraft`.

## Beste formatu batzuk

- **Windows-erako zip eramangarria:** deskonprimitu edonon eta exekutatu `camcraft-ui.exe`.
- **Linux DEB edo RPM:** instalatu paketea eta abiarazi **CamCraft** aplikazioen menutik, edo exekutatu `camcraft`.
- **Linux TAR.GZ:** erauzi eta exekutatu `./camcraft-ui` erauzitako karpetatik.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, eta gero exekutatu `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, eta gero `flatpak run io.github.NeoTech.Camcraft`. Freedesktop exekuzio-ingurunea bereiz deskargatzen da lehen aldian.
- **Arch Linux:** instalatu bertsioko `pkg.tar.zst`, edo konpilatu biltegiko `aur/` karpetako errezeta `makepkg -si` erabiliz.
- **macOS ZIP:** erauzi ezazu DMG fitxategia erabili beharrean. Aplikazioa `CamCraft.app/Contents/MacOS/camcraft-ui` bidetik exekutatzen da, eta komando-lerroko tresna (`camcraft-cli`) eta postprozesatzailea (`post`) `MacOS` karpeta berean daude. Fitxategia `camcraft-<version>-macos-arm64.zip` da.
- `SHA256SUMS.txt` fitxategiak fitxategi bakoitzaren egiaztapen-batura bat zerrendatzen du, deskarga bat egiaztatu nahi baduzu.

## Zer dago artxiboetan

Artxibo eramangarriek hauek dakartzate: mahaigaineko aplikazioa (`camcraft-ui`), komando-lerroko tresna (`camcraft-cli`), postprozesatzaile autonomoa (`post`) eta aplikazioak behar dituen baliabideak: postprozesatzaileak, makina-definizioak, ikonoak, letra-tipoak eta gaiak. Artxibo bakoitzeko `TESTING.md` fitxategiak eskuzko proben egiaztapenak zerrendatzen ditu.

## Konpilatu iturburu-kodetik

Rust 1.95 edo berriagoa behar duzu.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Komando-lerroa [Komando-lerroa](@/guide/automate/cli.md) orrian deskribatzen da, exekuta daitezkeen adibideekin.

Hurrengoa: zure lehen pieza, [Lehen exekuzioa](@/guide/getting-started/first-run.md) orrian.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
