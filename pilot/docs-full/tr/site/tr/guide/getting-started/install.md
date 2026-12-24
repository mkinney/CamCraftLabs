+++
title = "Kurulum"
description = "Bilgisayarınıza uygun tek dosyayı indirin ve adım adım kurun."
weight = 1
aliases = ["guide/install/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

CamCraft, test amaçlı, 1.0 öncesi bir yazılımdır. Metal kesimine başlamadan önce her programı makinenizin kendi simülasyonunda kontrol edin ve mil kapalı, Z yükseltilmiş durumdayken kuru çalıştırma yapın.

İndirmek için bir GitHub hesabına ihtiyacınız yoktur. [En son sürümü](https://github.com/NeoTech/Camcraft/releases/latest) açın, **Assets** listesine kadar aşağı kaydırın ve bir dosyaya tıklayın. **Source code** adlı iki dosyayı dikkate almayın: bunlar programcılar içindir.

## Hangi dosyayı indirmeliyim?

| Bilgisayarınız | Bu dosyayı indirin | Sonrasında |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, örneğin `camcraft-0.30.0-win-x64-setup.exe` | Dosyaya çift tıklayın ve yükleyiciyi izleyin. |
| Apple Silicon işlemcili Mac (M1 veya sonrası) | `camcraft-<version>-macos-arm64.dmg`, örneğin `camcraft-0.30.0-macos-arm64.dmg` | Dosyayı açın ve CamCraft'ı Uygulamalar klasörüne sürükleyin. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, örneğin `camcraft-0.30.0-linux-x86_64.AppImage`, veya Ubuntu ya da Debian'da `.deb` | Aşağıdaki Linux adımlarına bakın. |

`<version>`, `0.30.0` gibi sürüm numarasının yerini tutar. Dosyanızın adında bu numara bulunur.

Intel Mac'ler: henüz hazır bir indirme dosyası yoktur; [Discord](https://discord.gg/bBWjkAgX5) üzerinden sorun.

## Windows

1. `camcraft-<version>-win-x64-setup.exe` dosyasını indirin.
2. Dosyaya çift tıklayın. Yalnızca sizin kullanıcınız için kurulur ve yönetici parolası istemez.
3. Yükleyici yeni olduğu ve yaygın olarak indirilmediği için Windows mavi bir **Windows protected your PC** (SmartScreen) kutusu gösterebilir. **More info**, ardından **Run anyway** seçeneğine tıklayın. Yükleyiciyi yalnızca CamCraft sürümler sayfasından indirdiyseniz çalıştırın.
4. **CamCraft** uygulamasını Başlat menüsünden başlatın.

Uygulama açılışta kapanıyorsa, ekran donuyorsa veya bir sorun bildirmeniz gerekiyorsa [Windows sorun giderme](@/guide/reference/windows-troubleshooting.md) sayfasına bakın.

## macOS

1. `camcraft-<version>-macos-arm64.dmg` dosyasını indirin. Bu dosya Apple Silicon işlemcili Mac'ler (M1 veya sonrası) içindir.
2. Dosyayı açın ve `CamCraft.app` uygulamasını Uygulamalar klasörüne sürükleyin.
3. CamCraft'ı Uygulamalar klasöründen açın. macOS uygulamayı denetleyemediğini söylerse veya uygulamayı engellerse, önce uygulamayı bir kez açmayı deneyin. İndirdiğiniz dosyaya güveniyorsanız **System Settings → Privacy & Security** bölümüne gidin, aşağı kaydırın ve **Open Anyway** seçeneğini seçin. [Apple'ın ilk açılış talimatlarına](https://support.apple.com/en-us/102445) bakın.

Developer ID kimlik bilgileriyle derlenen sürümler imzalanmış ve Apple tarafından noter onayından (notarization) geçirilmiştir. Diğer derlemeler ad hoc imzalama kullanır; bu nedenle macOS 15 veya sonrası yukarıdaki adımı isteyebilir.

## Linux

AppImage (her dağıtım; hiçbir şey kurulmaz):

1. `.AppImage` dosyasını indirin.
2. Dosya yöneticinizde dosyaya sağ tıklayın, **Properties**, ardından **Permissions** seçeneğini seçin ve dosyanın program olarak çalıştırılmasına izin verin (ifade masaüstü ortamına göre değişir). Terminalde dosyaya `chmod +x` uygulamak aynı işi yapar.
3. Dosyaya çift tıklayın veya terminalden çalıştırın.

Ubuntu veya Debian: `.deb` dosyasını indirin, yazılım yükleyicinizle açın (veya paket aracınızla kurun), ardından **CamCraft** uygulamasını uygulama menüsünden başlatın ya da `camcraft` komutunu çalıştırın.

## Diğer biçimler

- **Windows taşınabilir zip:** arşivi istediğiniz yere açın ve `camcraft-ui.exe` dosyasını çalıştırın.
- **Linux DEB veya RPM:** paketi kurun ve **CamCraft** uygulamasını uygulama menüsünden başlatın ya da `camcraft` komutunu çalıştırın.
- **Linux TAR.GZ:** arşivi açın ve açılan klasörden `./camcraft-ui` komutunu çalıştırın.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, ardından `camcraft` komutunu çalıştırın.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, ardından `flatpak run io.github.NeoTech.Camcraft`. Freedesktop çalışma zamanı ilk seferde ayrıca indirilir.
- **Arch Linux:** sürümdeki `pkg.tar.zst` paketini kurun veya depodaki `aur/` klasöründe bulunan derleme tarifini `makepkg -si` ile derleyin.
- **macOS ZIP:** DMG kullanmak yerine bu arşivi açın. Uygulama `CamCraft.app/Contents/MacOS/camcraft-ui` konumundan çalışır; komut satırı aracı (`camcraft-cli`) ve post işlemci (`post`) aynı `MacOS` klasöründe bulunur. Dosya `camcraft-<version>-macos-arm64.zip` dosyasıdır.
- İndirilen dosyayı doğrulamak isterseniz, `SHA256SUMS.txt` her dosyanın sağlama toplamını listeler.

## Arşivlerde neler var

Taşınabilir arşivler masaüstü uygulamasını (`camcraft-ui`), komut satırı aracını (`camcraft-cli`), bağımsız post işlemciyi (`post`) ve uygulamanın ihtiyaç duyduğu varlıkları içerir: post işlemciler, makine tanımları, simgeler, yazı tipleri ve temalar. Her arşivdeki `TESTING.md` dosyası, elle yapılacak test kontrollerini listeler.

## Kaynak koddan derleme

Rust 1.95 veya daha yeni bir sürüm gerekir.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Komut satırı, çalıştırılabilir örneklerle birlikte [Komut satırı](@/guide/automate/cli.md) sayfasında anlatılmaktadır.

Sırada: ilk parçanız, [İlk çalıştırma](@/guide/getting-started/first-run.md) sayfasında.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
