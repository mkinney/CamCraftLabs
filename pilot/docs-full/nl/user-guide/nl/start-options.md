> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# CamCraft starten: opties en omgevingsvariabelen

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Voer `camcraft-ui --help` uit om elke startoptie en elke omgevingsvariabele af te drukken. Er opent geen venster. `camcraft-ui --version` drukt de versie af.

Een optie kan volgen als `--option value` of als `--option=value`. Een optie heeft voorrang op zijn omgevingsvariabele. Een optie die het programma niet kent, geeft een fout die de optie noemt. Het programma start in dat geval niet.

## Opties

| Optie | Waarde | Omgevingsvariabele | Standaard | Wat het doet |
|---|---|---|---|---|
| `--help`, `-h` | geen | geen | uit | Druk de helptekst af en sluit af. |
| `--version` | geen | geen | uit | Druk de versie af en sluit af. |
| `--headless` | geen | geen | uit | Uitvoeren zonder venster: een korte zelfcontrole van de 3D-weergave. Met een bestand opent de uitvoering dat bestand en tekent het in plaats van het voorbeeld; een bestand dat niet opent, doet de uitvoering mislukken. |
| `--ui` | `<name>` | geen | `egui` | Kies de interface. Alleen `egui` bestaat. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` of `gl` | `CAMCRAFT_GPU_BACKEND` | automatisch | Probeer dit grafische systeem eerst. |
| `--gpu` | deel van een adapternaam | `CAMCRAFT_GPU` | automatisch | Gebruik de grafische kaart waarvan de naam deze tekst bevat. |
| `--mcp-port` | poortnummer | `CAMCRAFT_MCP_PORT` | uit | Open de MCP-server voor AI-agents op deze lokale poort. |
| `--mcp-idle-timeout` | hele seconden (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Inactiviteitsperiode voor live MCP-clients en geauthenticeerde UI-verbindingsclients. `0` schakelt het verlopen bij inactiviteit en de limiet voor het afstaan van de sessie uit. Een `--mcp-port`-sessie zonder token maakt na 30 minuten (of na deze periode als die langer is) plaats wanneer een andere client verbinding maakt. Een client in de wachtrij die vóór een nette afsluiting een bericht heeft verzonden, telt nog steeds als wachtend. Voor de hello van de UI-verbinding geldt nog steeds de termijn van vijf seconden. |
| `--no-activate` | geen | geen | uit | Toon het venster, maar maak het niet het voorgrondvenster. Het venster dat de focus heeft, houdt die. |
| `--minimized` | geen | geen | uit | Start met het venster geminimaliseerd. Het neemt de focus niet en het bedekt geen ander venster. Dit stelt ook `--no-activate` in. |
| `--read-only` | geen | geen | uit | Open het projectbestand alleen-lezen. Opslaan schrijft niet over het bestand: het opent Save As, dat uw eigen kopie schrijft. De titelbalk zegt alleen-lezen. Wijzigingen zijn toegestaan. Een modelbestand wordt zoals gebruikelijk geïmporteerd. |

## Omgevingsvariabelen zonder optie

| Variabele | Standaard | Wat het doet |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Hoeveel de log zegt. `RUST_LOG` is de terugval. |
| `CAMCRAFT_CONFIG_DIR` | map voor gebruikersinstellingen | Map voor de lijst met recente bestanden. |
| `CAMCRAFT_MACHINES` | map voor gebruikersgegevens | Map voor de machinebestanden van de gebruiker. |
| `CAMCRAFT_FIXTURES` | map voor gebruikersgegevens | Map voor de werkstukhouderbibliotheek van de gebruiker. |
| `CAMCRAFT_THEMES` | `assets/themes` naast het programma | Map die de themabestanden bevat. |

De tabel met opties staat in `crates/ui/src/cli_options.rs`. De helptekst en de optiecontrole lezen allebei die tabel.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=nl&commit=485ba2026fa8702e87091060be95f53cab10e857) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=nl&commit=485ba2026fa8702e87091060be95f53cab10e857).
