> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Starte CamCraft: alternativer og miljøvariabler

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Kjør `camcraft-ui --help` for å skrive ut alle oppstartsalternativer og alle miljøvariabler. Ingen vinduer åpnes. `camcraft-ui --version` skriver ut versjonen.

Et alternativ kan skrives som `--option value` eller som `--option=value`. Et alternativ går foran den tilhørende miljøvariabelen. Et alternativ som programmet ikke kjenner, gir en feilmelding som navngir det. Programmet starter ikke i det tilfellet.

## Alternativer

| Valg | Verdi | Miljøvariabel | Standard | Hva det gjør |
|---|---|---|---|---|
| `--help`, `-h` | ingen | ingen | av | Skriv ut hjelpeteksten og avslutt. |
| `--version` | ingen | ingen | av | Skriv ut versjonen og avslutt. |
| `--headless` | ingen | ingen | av | Kjør uten vindu: en kort selvtest av 3D-visningen. Med en fil åpner kjøringen denne filen og tegner den i stedet for eksempelet; en fil som ikke kan åpnes, gjør at kjøringen mislykkes. |
| `--ui` | `<name>` | ingen | `egui` | Velg grensesnittet. Bare `egui` finnes. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` eller `gl` | `CAMCRAFT_GPU_BACKEND` | automatisk | Prøv dette grafikksystemet først. |
| `--gpu` | del av et adapternavn | `CAMCRAFT_GPU` | automatisk | Bruk grafikkortet som har denne teksten i navnet. |
| `--mcp-port` | portnummer | `CAMCRAFT_MCP_PORT` | av | Åpne MCP-serveren for AI-agenter på denne lokale porten. |
| `--mcp-idle-timeout` | hele sekunder (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Tidsvindu for inaktivitet for aktive MCP-klienter og autentiserte klienter på UI-koblingen. `0` slår av utløp ved inaktivitet og grensen for når en økt viker. En `--mcp-port`-økt uten token viker etter 30 minutter (eller dette tidsvinduet hvis det er lengre) når en annen klient kobler til. En klient i kø som sendte en melding før en ren lukking, regnes fortsatt som ventende. Hello på UI-koblingen har fortsatt fristen sin på fem sekunder. |
| `--no-activate` | ingen | ingen | av | Vis vinduet, men ikke gjør det til forgrunnsvinduet. Vinduet som har fokus, beholder det. |
| `--minimized` | ingen | ingen | av | Start med vinduet minimert. Det tar ikke fokus og dekker ingen andre vinduer. Dette setter også `--no-activate`. |
| `--read-only` | ingen | ingen | av | Åpne prosjektfilen skrivebeskyttet. Save skriver ikke over filen: det åpner Save As, som skriver din egen kopi. Tittellinjen viser read-only. Endringer er tillatt. En modellfil importeres som vanlig. |

## Miljøvariabler uten alternativ

| Variabel | Standard | Hva det gjør |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Hvor mye loggen forteller. `RUST_LOG` er reserven. |
| `CAMCRAFT_CONFIG_DIR` | brukerens innstillingsmappe | Mappe for listen over nylig brukte filer. |
| `CAMCRAFT_MACHINES` | brukerens datamappe | Mappe for brukerens maskinfiler. |
| `CAMCRAFT_FIXTURES` | brukerens datamappe | Mappe for brukerens fiksturbibliotek. |
| `CAMCRAFT_THEMES` | `assets/themes` ved siden av programmet | Mappe som inneholder temafilene. |

Tabellen over alternativer ligger i `crates/ui/src/cli_options.rs`. Både hjelpeteksten og kontrollen av alternativer leser denne tabellen.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=no&commit=485ba2026fa8702e87091060be95f53cab10e857) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=no&commit=485ba2026fa8702e87091060be95f53cab10e857).
