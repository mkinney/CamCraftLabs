> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# CamCraft palaišana: opcijas un vides mainīgie

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Palaidiet `camcraft-ui --help`, lai izdrukātu visas palaišanas opcijas un visus vides mainīgos. Logs netiek atvērts. `camcraft-ui --version` izdrukā versiju.

Opciju var norādīt kā `--option value` vai kā `--option=value`. Opcija ir svarīgāka par atbilstošo vides mainīgo. Ja programma opciju nepazīst, tiek parādīta kļūda, kurā šī opcija ir nosaukta. Šādā gadījumā programma netiek palaista.

## Opcijas

| Opcija | Vērtība | Vides mainīgais | Noklusējums | Ko tā dara |
|---|---|---|---|---|
| `--help`, `-h` | nav | nav | izslēgts | Izdrukā palīdzības tekstu un beidz darbu. |
| `--version` | nav | nav | izslēgts | Izdrukā versiju un beidz darbu. |
| `--headless` | nav | nav | izslēgts | Palaiž bez loga: īsa 3D skata pašpārbaude. Ja norādīts fails, palaišanas laikā tas tiek atvērts un uzzīmēts parauga vietā; ja fails neatveras, palaišana beidzas ar kļūdu. |
| `--ui` | `<name>` | nav | `egui` | Izvēlas saskarni. Pastāv tikai `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` vai `gl` | `CAMCRAFT_GPU_BACKEND` | automātiski | Vispirms mēģina izmantot šo grafikas sistēmu. |
| `--gpu` | daļa no adaptera nosaukuma | `CAMCRAFT_GPU` | automātiski | Izmanto grafikas karti, kuras nosaukumā ir šis teksts. |
| `--mcp-port` | porta numurs | `CAMCRAFT_MCP_PORT` | izslēgts | Atver MCP serveri AI aģentiem šajā lokālajā portā. |
| `--mcp-idle-timeout` | veselas sekundes (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Dīkstāves laiks aktīviem MCP klientiem un autentificētiem UI savienojuma klientiem. `0` atspējo dīkstāves noildzi un sesijas vietas atbrīvošanas ierobežojumu. `--mcp-port` sesija bez marķiera (token) atbrīvo vietu pēc 30 pilnām minūtēm (vai pēc šī laika, ja tas ir ilgāks), kad savienojas cits klients. Rindā esošs klients, kas pirms tīras aizvēršanas nosūtīja ziņojumu, joprojām tiek uzskatīts par gaidošu. UI savienojuma sveiciena ziņojumam (hello) joprojām ir piecu sekunžu termiņš. |
| `--no-activate` | nav | nav | izslēgts | Parāda logu, bet nepadara to par priekšplāna logu. Logs, kuram ir fokuss, to patur. |
| `--minimized` | nav | nav | izslēgts | Palaiž ar minimizētu logu. Tas nepārņem fokusu un neaizsedz nevienu citu logu. Šī opcija ieslēdz arī `--no-activate`. |
| `--read-only` | nav | nav | izslēgts | Atver projekta failu tikai lasīšanai. Save nepārraksta failu: tas atver Save As, kas ieraksta jūsu paša kopiju. Virsrakstjoslā ir norādīts read-only. Izmaiņas ir atļautas. Modeļa fails tiek importēts kā parasti. |

## Vides mainīgie bez opcijas

| Mainīgais | Noklusējums | Ko tā dara |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Cik daudz informācijas ietver žurnāls. `RUST_LOG` ir rezerves variants. |
| `CAMCRAFT_CONFIG_DIR` | lietotāja iestatījumu mape | Neseno failu saraksta mape. |
| `CAMCRAFT_MACHINES` | lietotāja datu mape | Lietotāja darbgaldu failu mape. |
| `CAMCRAFT_FIXTURES` | lietotāja datu mape | Lietotāja palīgierīču bibliotēkas mape. |
| `CAMCRAFT_THEMES` | `assets/themes` blakus programmai | Mape, kurā atrodas motīvu faili. |

Opciju tabula atrodas failā `crates/ui/src/cli_options.rs`. Gan palīdzības teksts, gan opciju pārbaude nolasa šo tabulu.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
