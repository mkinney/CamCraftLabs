+++
title = "Instalēšana"
description = "Lejupielādējiet savam datoram paredzēto vienu failu un instalējiet to soli pa solim."
weight = 1
aliases = ["guide/install/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

CamCraft ir pirms-1.0 versijas programmatūra testēšanai. Pirms griežat metālu, pārbaudiet katru programmu savas mašīnas simulācijā un veiciet izmēģinājuma palaidi ar izslēgtu vārpstu un paceltu Z asi.

Lai lejupielādētu, GitHub konts nav nepieciešams. Atveriet [jaunāko laidienu](https://github.com/NeoTech/Camcraft/releases/latest), ritiniet lejup līdz sarakstam **Assets** un noklikšķiniet uz viena faila. Neņemiet vērā divus failus ar nosaukumu **Source code**: tie ir paredzēti programmētājiem.

## Kuru failu lejupielādēt?

| Jūsu dators | Lejupielādējiet šo failu | Pēc tam |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, piemēram, `camcraft-0.30.0-win-x64-setup.exe` | Veiciet dubultklikšķi uz tā un izpildiet instalētāja norādes. |
| Mac ar Apple Silicon (M1 vai jaunāku) | `camcraft-<version>-macos-arm64.dmg`, piemēram, `camcraft-0.30.0-macos-arm64.dmg` | Atveriet to un ievelciet CamCraft mapē Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, piemēram, `camcraft-0.30.0-linux-x86_64.AppImage`, vai `.deb` sistēmā Ubuntu vai Debian | Skatiet tālāk Linux norādītos soļus. |

`<version>` apzīmē laidiena numuru, piemēram, `0.30.0`. Jūsu faila nosaukumā ir šis numurs.

Intel Mac datoriem: gatavas lejupielādes vēl nav; jautājiet [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Lejupielādējiet `camcraft-<version>-win-x64-setup.exe`.
2. Veiciet dubultklikšķi uz tā. Tas instalējas tikai jūsu lietotājam un neprasa administratora paroli.
3. Windows var parādīt zilu lodziņu **Windows protected your PC** (SmartScreen), jo instalētājs ir jauns un nav plaši lejupielādēts. Noklikšķiniet uz **More info**, pēc tam uz **Run anyway**. Palaidiet to tikai tad, ja lejupielādējāt to no CamCraft laidienu lapas.
4. Palaidiet **CamCraft** no izvēlnes Start.

Ja lietotne aizveras palaišanas laikā, attēls sastingst vai jums jāziņo par problēmu, skatiet [Windows problēmu novēršana](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Lejupielādējiet `camcraft-<version>-macos-arm64.dmg`. Tas ir paredzēts Apple Silicon Mac datoriem (M1 vai jaunākiem).
2. Atveriet to un ievelciet `CamCraft.app` mapē Applications.
3. Atveriet CamCraft no mapes Applications. Ja macOS ziņo, ka nevar pārbaudīt lietotni, vai to bloķē, vispirms vienu reizi mēģiniet lietotni atvērt. Ja uzticaties lejupielādei, atveriet **System Settings → Privacy & Security**, ritiniet lejup un izvēlieties **Open Anyway**. Skatiet [Apple norādījumus par pirmo palaišanu](https://support.apple.com/en-us/102445).

Laidieni, kas būvēti ar Developer ID akreditācijas datiem, ir parakstīti un Apple apstiprināti (notarized). Citos būvējumos izmantota ad hoc parakstīšana, tāpēc macOS 15 vai jaunāka versija var prasīt iepriekš aprakstīto soli.

## Linux

AppImage (jebkurai distribūcijai; nekas netiek instalēts):

1. Lejupielādējiet `.AppImage` failu.
2. Failu pārvaldniekā noklikšķiniet uz faila ar labo pogu, izvēlieties **Properties**, pēc tam **Permissions** un atļaujiet izpildīt failu kā programmu (formulējums dažādās darbvirsmas vidēs atšķiras). Terminālī to pašu paveic komanda `chmod +x`, lietota šim failam.
3. Veiciet dubultklikšķi uz faila vai palaidiet to no termināļa.

Ubuntu vai Debian: lejupielādējiet `.deb`, atveriet to ar programmatūras instalētāju (vai instalējiet ar pakotņu pārvaldības instrumentu), pēc tam palaidiet **CamCraft** no lietotņu izvēlnes vai izpildiet `camcraft`.

## Citi formāti

- **Windows pārnēsājamais zip:** atarhivējiet to jebkur un palaidiet `camcraft-ui.exe`.
- **Linux DEB vai RPM:** instalējiet pakotni un palaidiet **CamCraft** no lietotņu izvēlnes vai izpildiet `camcraft`.
- **Linux TAR.GZ:** atarhivējiet to un no atarhivētās mapes izpildiet `./camcraft-ui`.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, pēc tam izpildiet `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, pēc tam `flatpak run io.github.NeoTech.Camcraft`. Freedesktop izpildvide pirmajā reizē tiek lejupielādēta atsevišķi.
- **Arch Linux:** instalējiet `pkg.tar.zst` no laidiena vai uzbūvējiet recepti repozitorija mapē `aur/` ar `makepkg -si`.
- **macOS ZIP:** atarhivējiet to, nevis izmantojiet DMG. Lietotne tiek palaista no `CamCraft.app/Contents/MacOS/camcraft-ui`, bet komandrindas instruments (`camcraft-cli`) un postprocesors (`post`) atrodas tajā pašā mapē `MacOS`. Fails ir `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` ir uzskaitīta katra faila kontrolsumma, ja vēlaties pārbaudīt lejupielādi.

## Kas ir arhīvos

Pārnēsājamajos arhīvos ir darbvirsmas lietotne (`camcraft-ui`), komandrindas instruments (`camcraft-cli`), atsevišķais postprocesors (`post`) un lietotnei nepieciešamie resursi: postprocesori, mašīnu definīcijas, ikonas, fonti un motīvi. `TESTING.md` katrā arhīvā ir uzskaitītas manuālās testēšanas pārbaudes.

## Būvēšana no pirmkoda

Nepieciešama Rust 1.95 vai jaunāka versija.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Komandrinda ar izpildāmiem piemēriem ir aprakstīta lapā [Komandrinda](@/guide/automate/cli.md).

Tālāk: jūsu pirmā detaļa lapā [Pirmā palaišana](@/guide/getting-started/first-run.md).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
