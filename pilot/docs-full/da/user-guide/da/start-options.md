> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Start af CamCraft: indstillinger og miljøvariabler

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Kør `camcraft-ui --help` for at udskrive alle startindstillinger og alle miljøvariabler. Der åbnes intet vindue. `camcraft-ui --version` udskriver versionen.

En indstilling kan angives som `--option value` eller som `--option=value`. En indstilling har forrang for sin miljøvariabel. En indstilling, som programmet ikke kender, giver en fejl, der nævner den. Programmet starter ikke i det tilfælde.

## Indstillinger

| Indstilling | Værdi | Miljøvariabel | Standard | Hvad den gør |
|---|---|---|---|---|
| `--help`, `-h` | ingen | ingen | fra | Udskriv hjælpeteksten, og afslut. |
| `--version` | ingen | ingen | fra | Udskriv versionen, og afslut. |
| `--headless` | ingen | ingen | fra | Kør uden vindue: en kort selvtest af 3D-visningen. Med en fil åbner kørslen den fil og tegner den i stedet for eksemplet; en fil, der ikke kan åbnes, får kørslen til at mislykkes. |
| `--ui` | `<name>` | ingen | `egui` | Vælg brugerfladen. Kun `egui` findes. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` eller `gl` | `CAMCRAFT_GPU_BACKEND` | automatisk | Prøv dette grafiksystem først. |
| `--gpu` | del af et adapternavn | `CAMCRAFT_GPU` | automatisk | Brug det grafikkort, hvis navn indeholder denne tekst. |
| `--mcp-port` | portnummer | `CAMCRAFT_MCP_PORT` | fra | Åbn MCP-serveren for AI-agenter på denne lokale port. |
| `--mcp-idle-timeout` | hele sekunder (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Tidsrum uden aktivitet for aktive MCP-klienter og godkendte klienter på UI-forbindelsen. `0` deaktiverer udløb ved inaktivitet og grænsen for, hvornår en session viger. En `--mcp-port`-session uden token viger efter 30 minutter (eller efter dette tidsrum, hvis det er længere), når en anden klient opretter forbindelse. En klient i kø, der har sendt en meddelelse før en ren lukning, tæller stadig som ventende. UI-forbindelsens hello har stadig sin frist på fem sekunder. |
| `--no-activate` | ingen | ingen | fra | Vis vinduet, men gør det ikke til forgrundsvinduet. Det vindue, der har fokus, beholder det. |
| `--minimized` | ingen | ingen | fra | Start med vinduet minimeret. Det tager ikke fokus og dækker ikke noget andet vindue. Dette sætter også `--no-activate`. |
| `--read-only` | ingen | ingen | fra | Åbn projektfilen skrivebeskyttet. Gem skriver ikke oven i filen: den åbner Gem som, som skriver din egen kopi. Titellinjen viser, at filen er skrivebeskyttet. Ændringer er tilladt. En modelfil importeres som sædvanlig. |

## Miljøvariabler uden en indstilling

| Variabel | Standard | Hvad den gør |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Hvor meget loggen skriver. `RUST_LOG` bruges som reserve. |
| `CAMCRAFT_CONFIG_DIR` | brugerens indstillingsmappe | Mappe til listen over seneste filer. |
| `CAMCRAFT_MACHINES` | brugerens datamappe | Mappe til brugerens maskinfiler. |
| `CAMCRAFT_FIXTURES` | brugerens datamappe | Mappe til brugerens emneholderbibliotek. |
| `CAMCRAFT_THEMES` | `assets/themes` ved siden af programmet | Mappe, der indeholder temafilerne. |

Tabellen med indstillinger ligger i `crates/ui/src/cli_options.rs`. Både hjælpeteksten og kontrollen af indstillinger læser den tabel.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
