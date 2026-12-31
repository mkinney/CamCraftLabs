> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# CamCraft abiaraztea: aukerak eta ingurune-aldagaiak

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Exekutatu `camcraft-ui --help` abiarazte-aukera guztiak eta ingurune-aldagai guztiak inprimatzeko. Ez da leihorik irekitzen. `camcraft-ui --version` komandoak bertsioa inprimatzen du.

Aukera bat `--option value` gisa edo `--option=value` gisa eman daiteke. Aukera bat dagokion ingurune-aldagaiari gailentzen zaio. Programak ezagutzen ez duen aukera batek errore bat ematen du, aukera hori izendatuz. Kasu horretan, programa ez da abiarazten.

## Aukerak

| Aukera | Balioa | Ingurune-aldagaia | Lehenetsia | Zer egiten duen |
|---|---|---|---|---|
| `--help`, `-h` | bat ere ez | bat ere ez | desaktibatuta | Inprimatu laguntza-testua eta irten. |
| `--version` | bat ere ez | bat ere ez | desaktibatuta | Inprimatu bertsioa eta irten. |
| `--headless` | bat ere ez | bat ere ez | desaktibatuta | Exekutatu leihorik gabe: 3D bistaren autoegiaztapen labur bat. Fitxategi bat emanez gero, exekuzioak fitxategi hori ireki eta laginaren ordez marrazten du; irekitzen ez den fitxategi batek exekuzioak huts egitea eragiten du. |
| `--ui` | `<name>` | bat ere ez | `egui` | Aukeratu interfazea. `egui` baino ez dago. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` edo `gl` | `CAMCRAFT_GPU_BACKEND` | automatikoa | Saiatu lehenik grafiko-sistema honekin. |
| `--gpu` | egokigailu-izen baten zati bat | `CAMCRAFT_GPU` | automatikoa | Erabili izenean testu hau duen txartel grafikoa. |
| `--mcp-port` | ataka-zenbakia | `CAMCRAFT_MCP_PORT` | desaktibatuta | Ireki AI agenteentzako MCP zerbitzaria tokiko ataka honetan. |
| `--mcp-idle-timeout` | segundo osoak (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Jarduerarik gabeko tartea MCP bezero aktiboentzat eta autentifikatutako UI estekako bezeroentzat. `0` balioak jarduerarik ezagatiko iraungitzea eta saioak lekua uzteko muga desgaitzen ditu. Tokenik gabeko `--mcp-port` saio batek lekua uzten du 30 minuturen buruan (edo tarte hau igarotakoan, luzeagoa bada) beste bezero bat konektatzen denean. Itxiera garbi baten aurretik mezu bat bidali zuen ilarako bezeroa zain dagoela zenbatzen da oraindik. UI estekako hello mezuak bost segundoko epea du oraindik. |
| `--no-activate` | bat ere ez | bat ere ez | desaktibatuta | Erakutsi leihoa, baina ez ekarri lehen planora. Fokua duen leihoak fokua mantentzen du. |
| `--minimized` | bat ere ez | bat ere ez | desaktibatuta | Abiarazi leihoa minimizatuta. Ez du fokua hartzen eta ez du beste leihorik estaltzen. Honek `--no-activate` ere ezartzen du. |
| `--read-only` | bat ere ez | bat ere ez | desaktibatuta | Ireki proiektu-fitxategia irakurtzeko soilik. Save komandoak ez du fitxategia gainidazten: Save As irekitzen du, eta horrek zure kopia propioa idazten du. Izenburu-barrak irakurtzeko soilik dela adierazten du. Aldaketak egin daitezke. Eredu-fitxategi bat ohi bezala inportatzen da. |

## Aukerarik ez duten ingurune-aldagaiak

| Aldagaia | Lehenetsia | Zer egiten duen |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Erregistroak zenbat informazio ematen duen. `RUST_LOG` da ordezko aukera. |
| `CAMCRAFT_CONFIG_DIR` | erabiltzailearen ezarpenen karpeta | Azken fitxategien zerrendarako karpeta. |
| `CAMCRAFT_MACHINES` | erabiltzailearen datuen karpeta | Erabiltzailearen makina-fitxategietarako karpeta. |
| `CAMCRAFT_FIXTURES` | erabiltzailearen datuen karpeta | Erabiltzailearen pieza-euskarrien liburutegirako (fixture) karpeta. |
| `CAMCRAFT_THEMES` | programaren ondoko `assets/themes` | Gai-fitxategiak dituen karpeta. |

Aukeren taula `crates/ui/src/cli_options.rs` fitxategian dago. Laguntza-testuak eta aukeren egiaztapenak taula hori irakurtzen dute biek.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=eu&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=eu&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2).
