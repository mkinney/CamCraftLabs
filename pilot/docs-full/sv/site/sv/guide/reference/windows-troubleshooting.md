+++
title = "Felsökning i Windows"
description = "Prova en annan grafikbackend, kontrollera en dator som fryser och samla in en användbar felrapport."
weight = 6
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Appen startar inte eller stängs direkt

Prova en annan grafikbackend: den väg CamCraft använder för att rita sitt fönster. Stäng CamCraft, högerklicka på dess genväg i Windows, välj **Properties** och redigera **Target**. Behåll sökvägen till den körbara filen inom citattecken och lägg till alternativet efter det avslutande citattecknet. Till exempel, där sökvägen byts mot din installation:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Klicka på **Apply** och starta den genvägen. Prova en backend i taget:

- `--gpu-backend vulkan` använder Vulkan. På en integrerad AMD-adapter provar CamCraft redan Vulkan före Direct3D 12. Om skärmen blir svart vid automatiskt val, börja med det här alternativet.
- `--gpu-backend dx12` använder Direct3D 12, Windows inbyggda grafikgränssnitt. Ett separat grafikkort, och en bärbar dator med hybridgrafik, provar fortfarande denna backend först.
- `--gpu-backend gl` använder OpenGL, ett annat grafikgränssnitt som kan hjälpa när en drivrutin har problem med de andra backenderna.

De här alternativen reparerar inte en drivrutin och garanterar inte att en backend fungerar på din dator. Anteckna vilka som startar utan problem. Ta bort alternativet för att återgå till automatiskt val. Om du får ett namngivet felmeddelande, se [Felsökning](@/guide/reference/troubleshooting.md).

## Hela datorn fryser eller skärmen visar ”snö”

Ett fryst skrivbord eller en förvrängd bild kan tyda på att en grafikdrivrutin eller maskinvaran har hängt sig när CamCraft ritar sin 3D-vy. Det är något annat än att bara CamCraft-fönstret stängs. Symptomet ensamt kan inte peka ut den felande komponenten. En rapport gällde en stationär Ryzen 5 med integrerad Radeon-grafik; den visar inte att alla liknande datorer har samma problem.

Spara ditt arbete innan du testar. Prova de här kontrollerna i ordning och ändra en sak i taget:

1. Installera den senaste lämpliga grafikdrivrutinen från [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) eller [NVIDIA](https://www.nvidia.com/en-us/drivers/), som passar din grafikhårdvara och Windows-version. Starta om och försök igen.
2. Integrerad grafik delar datorns arbetsminne (RAM). Om en minnesprofil av typen **XMP** eller **EXPO** är aktiverad i ditt BIOS, prova att stänga av den för att testa med RAM-minnets standardinställningar. Anteckna den ursprungliga inställningen så att du kan återställa den. Om moderkortet erbjuder **UMA Frame Buffer Size** är den vanliga inställningen **Auto** utgångspunkten. Prova en manuell tilldelning på 2–4 GB endast om moderkortstillverkaren stöder det och du har tillräckligt med RAM; vilka val som finns och vilka storlekar som är lämpliga beror på installerat RAM. Det här är ett diagnostiskt försök, inte en beprövad lösning på frysningar. Det reserverar RAM för grafiken och lämnar mindre till Windows. Se [AMD:s UMA-vägledning](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Titta på dator- eller moderkortstillverkarens supportsida efter en BIOS-uppdatering. Följ tillverkarens anvisningar för exakt din modell och se till att strömmen är ansluten under hela uppdateringen.
4. Kontrollera CPU- och grafiktemperaturerna mot maskinvarutillverkarens gränser. Sluta testa om temperaturerna stiger över de gränserna. Kontrollera kylningen och sök maskinvarusupport om datorn fortfarande är instabil.

## Testa själva datorn

Spara ditt arbete och stäng andra program först. Stresstester kan få en instabil dator att frysa eller starta om. De här verktygen finns i gratisversioner för personligt bruk; de nämns som diagnostiska alternativ, inte som rekommendationer från CamCraft:

| Verktyg | Vad det kontrollerar |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testar RAM efter start från en USB-enhet. Följ dess anvisningar för att förbereda USB-enheten; när testavbildningen skrivs raderas den valda USB-enheten. |
| [OCCT](https://www.ocbase.com/occt) | Testar stabiliteten hos CPU, RAM och grafik, med temperaturövervakning. Kör ett test i taget. |
| [HWiNFO64](https://www.hwinfo.com/) | Visar maskinvarans sensorer, däribland CPU- och grafiktemperaturer; det stresstestar dem inte självt. |

Ett godkänt test bevisar inte att varje komponent eller drivrutin är felfri. Anteckna fel och temperaturer i stället för att upprepade gånger tvinga en dator som fryser att köra samma test.

## Vad du ska skicka till oss

Ange CamCraft-**versionen**, din Windows-version, vilken backend du provade och exakt i vilket steg det misslyckades. Säg om bara CamCraft stängdes eller om hela datorn slutade svara. Bifoga feltexten och ett litet projekt som återskapar felet, om du kan dela ett.

Tryck på **Windows+R**, skriv `dxdiag`, tryck på **Enter** och välj sedan **Save All Information**. Rapporten beskriver din grafikhårdvara och dina drivrutiner. Den innehåller **datorns namn**. Läs rapporten innan du delar den och ta bort personuppgifter som du inte vill offentliggöra.

CamCraft sparar en loggfil, `%APPDATA%\camcraft\camcraft.log`, och skriver samma diagnostik till den terminal som startade programmet. Varje start lägger till i filen. Du hittar den genom att trycka på **Windows+R**, skriva `%APPDATA%\camcraft` och trycka på **Enter**.

Om du vill prova en annan grafikbackend, öppna **Command Prompt** (`cmd.exe`) och kör följande, med sökvägen till din körbara fil:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Återskapa problemet och stäng CamCraft. Granska loggen efter personuppgifter innan du delar den. Om hela datorn fryser kan det hända att de sista meddelandena inte hinner skrivas.

Skicka rapporten och den logg som finns i ett [ärende på GitHub](https://github.com/NeoTech/Camcraft/issues) eller i [CamCrafts Discord](https://discord.gg/bBWjkAgX5). Rapporter där kan vara offentliga.

## Windows på ARM och virtuella maskiner

Windows-versionen är ett x64-bygge. Windows 11 på ARM kör den med x64-emulering, vilket ger extra overhead. Virtuella maskiner är också beroende av de grafikkort och drivrutiner som de gör tillgängliga för Windows.

Enligt en rapport kördes CamCraft i en virtuell Parallels ARM-maskin med en programvarurenderare, som ritar med processorn och var långsammare. Detta är ett rapporterat resultat från den konfigurationen, inte en garanti för kompatibilitet med andra virtuella maskiner eller ARM-datorer. Ange den virtuella maskinens produkt, Windows-version och grafikkort i din rapport.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
