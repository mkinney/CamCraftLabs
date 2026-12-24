+++
title = "Komutlar ve geri alma"
description = "Belgedeki her değişiklik geri alınabilir bir komuttur."
weight = 2
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## Her şey bir komuttur

Belgedeki bir değişiklik asla UI'dan doğrudan bir alana yazma değildir. Bu bir **komuttur**: kendisini ECS dünyasına nasıl uygulayacağını ve kendisini tam olarak nasıl tersine çevireceğini bilen bir değerdir.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Geçmiş (`crates/app/src/commands/mod.rs` içindeki `History`), yürütülen komutlardan oluşan doğrusal bir geri alma/yineleme yığınıdır ve geri almanın (Ctrl+Z, macOS'ta Cmd+Z) ve yinelemenin (Ctrl+Y, macOS'ta Cmd+Y) neler yapabileceği konusunda tek doğruluk kaynağıdır. Yeni bir komut yürütmek yineleme yığınını temizler. Geçmiş, son kaydetme anındaki derinliği de izler; böylece kaydedilen noktaya kadar geri alındığında belge yeniden temiz (değiştirilmemiş) duruma gelir.

Örnekler: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Geçici görünüm durumu (fareyle üzerine gelme, kamera, sürükleme önizlemeleri, simülasyonun oynatma konumu) anlık modda (immediate-mode) çalışır ve geri alınamaz.

## Oluşturma sırasında doğrulama

Bir komut girdisini çalıştırıldığında değil, oluşturulduğunda denetler. Hatalı biçimli bir ham parça, boş bir kurulum adı veya hiçbir şeyi değiştirmeyen bir değişiklik, sorunu adıyla belirten bir `CommandError` ile reddedilir; böylece hatalı girdi geçmişe hiç girmez ve `apply` / `invert` yarıda başarısız olamayacak düz yazma işlemleridir.

## Komutlar bir MCP aracıyla birlikte gelir

`camcraft-cli mcp`, bir yapay zekâ ajanının CamCraft'i yönetmesini sağlayan bir Model Context Protocol sunucusu çalıştırır; araçları (`crates/app/src/mcp/` içinde) GUI'nin kullandığı geri alınabilir komutların aynılarını çağırır. Nasıl çalıştırılacağı ve kullanılacağı [Yapay zekâ ajanları (MCP) kılavuzu](@/guide/automate/mcp.md) sayfasında anlatılır. Kullanıcıya yönelik bir komut ekleyen bir pull request, o komutun MCP aracını da ekler veya bunun için bir takip issue'su açar.

## Silmek her şeyi serbest bırakır

Bir varlığı silmek, ona bağlı tüm kaynakları serbest bırakır; örneğin silinen bir operasyonun önbellekteki takım yolu ve artık malzeme ağları. Sızıntı kritik bir hata sayılır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
