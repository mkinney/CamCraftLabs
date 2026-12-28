> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Starta CamCraft: alternativ och miljövariabler

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Kör `camcraft-ui --help` för att skriva ut varje startalternativ och varje miljövariabel. Inget fönster öppnas. `camcraft-ui --version` skriver ut versionen.

Ett alternativ kan följa som `--option value` eller som `--option=value`. Ett alternativ vinner över sin miljövariabel. Ett alternativ som programmet inte känner till ger ett fel som namnger det. Programmet startar inte i det fallet.

## Alternativ

| Alternativ | Värde | Miljövariabel | Standard | Vad det gör |
|---|---|---|---|---|
| `--help`, `-h` | ingen | ingen | av | Skriv ut hjälptexten och avsluta. |
| `--version` | ingen | ingen | av | Skriv ut versionen och avsluta. |
| `--headless` | ingen | ingen | av | Kör utan fönster: en kort självkontroll av 3D-vyn. Med en fil öppnar körningen den filen och ritar den i stället för exempelmodellen; en fil som inte öppnas gör att körningen misslyckas. |
| `--ui` | `<name>` | ingen | `egui` | Välj gränssnittet. Endast `egui` finns. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` eller `gl` | `CAMCRAFT_GPU_BACKEND` | automatisk | Prova det här grafiksystemet först. |
| `--gpu` | del av ett adapternamn | `CAMCRAFT_GPU` | automatisk | Använd det grafikkort vars namn innehåller den här texten. |
| `--mcp-port` | portnummer | `CAMCRAFT_MCP_PORT` | av | Öppna MCP-servern för AI-agenter på den här lokala porten. |
| `--mcp-idle-timeout` | hela sekunder (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Tillåten inaktivitetstid för aktiva MCP-klienter och autentiserade klienter på UI-länken. `0` stänger av tidsgränsen för inaktivitet och gränsen då sessionen lämnar plats. En `--mcp-port`-session utan token lämnar plats efter 30 minuter (eller efter denna tid om den är längre) när en annan klient ansluter. En köad klient som skickade ett meddelande före en ren stängning räknas fortfarande som väntande. UI-länkens hello har fortfarande sin tidsgräns på fem sekunder. |
| `--no-activate` | ingen | ingen | av | Visa fönstret men gör det inte till förgrundsfönstret. Fönstret som har fokus behåller det. |
| `--minimized` | ingen | ingen | av | Starta med fönstret minimerat. Det tar inte fokus och det täcker inget annat fönster. Detta sätter också `--no-activate`. |
| `--read-only` | ingen | ingen | av | Öppna projektfilen skrivskyddad. Spara skriver inte över filen: det öppnar Spara som, som skriver din egen kopia. Titelfältet säger skrivskyddad. Ändringar är tillåtna. En modellfil importeras som vanligt. |

## Miljövariabler utan ett alternativ

| Variabel | Standard | Vad det gör |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Hur mycket loggen säger. `RUST_LOG` är reservvärdet. |
| `CAMCRAFT_CONFIG_DIR` | mapp för användarinställningar | Mapp för listan över senaste filer. |
| `CAMCRAFT_MACHINES` | mapp för användardata | Mapp för användarens maskinfiler. |
| `CAMCRAFT_FIXTURES` | mapp för användardata | Mapp för användarens fixturbibliotek. |
| `CAMCRAFT_THEMES` | `assets/themes` bredvid programmet | Mapp som innehåller temafilerna. |

Tabellen över alternativ finns i `crates/ui/src/cli_options.rs`. Hjälptexten och alternativkontrollen läser båda den tabellen.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
