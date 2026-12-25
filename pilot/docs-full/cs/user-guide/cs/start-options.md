> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Spouštění CamCraft: volby a proměnné prostředí

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Spuštěním `camcraft-ui --help` vypíšete všechny volby spuštění a všechny proměnné prostředí. Neotevře se žádné okno. `camcraft-ui --version` vypíše verzi.

Volbu lze zadat jako `--option value` nebo jako `--option=value`. Volba má přednost před svou proměnnou prostředí. Volba, kterou program nezná, vyvolá chybu, která ji jmenuje. Program se v takovém případě nespustí.

## Volby

| Volba | Hodnota | Proměnná prostředí | Výchozí hodnota | Co dělá |
|---|---|---|---|---|
| `--help`, `-h` | žádná | žádná | vypnuto | Vypíše text nápovědy a skončí. |
| `--version` | žádná | žádná | vypnuto | Vypíše verzi a skončí. |
| `--headless` | žádná | žádná | vypnuto | Spustí se bez okna: krátký samočinný test 3D zobrazení. Se zadaným souborem běh tento soubor otevře a vykreslí jej místo ukázky; soubor, který nelze otevřít, způsobí selhání běhu. |
| `--ui` | `<name>` | žádná | `egui` | Vybere rozhraní. Existuje pouze `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` nebo `gl` | `CAMCRAFT_GPU_BACKEND` | automaticky | Nejprve zkusí tento grafický systém. |
| `--gpu` | část názvu adaptéru | `CAMCRAFT_GPU` | automaticky | Použije grafickou kartu, jejíž název obsahuje tento text. |
| `--mcp-port` | číslo portu | `CAMCRAFT_MCP_PORT` | vypnuto | Otevře server MCP pro agenty AI na tomto místním portu. |
| `--mcp-idle-timeout` | celé sekundy (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Doba povolené nečinnosti pro živé klienty MCP a ověřené klienty propojení UI. `0` vypíná vypršení při nečinnosti. Úvodní zpráva (hello) propojení UI má i nadále svůj pětisekundový limit. |
| `--no-activate` | žádná | žádná | vypnuto | Zobrazí okno, ale nepřenese je do popředí. Okno, které má fokus, si jej ponechá. |
| `--minimized` | žádná | žádná | vypnuto | Spustí se s minimalizovaným oknem. Nepřevezme fokus a nezakryje žádné jiné okno. Tím se nastaví také `--no-activate`. |
| `--read-only` | žádná | žádná | vypnuto | Otevře soubor projektu jen pro čtení. Uložení soubor nepřepíše: otevře dialog Save As, který zapíše vaši vlastní kopii. V záhlaví okna je uvedeno read-only. Změny jsou povoleny. Soubor modelu se importuje jako obvykle. |

## Proměnné prostředí bez odpovídající volby

| Proměnná | Výchozí hodnota | Co dělá |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Jak podrobný je protokol. `RUST_LOG` je záložní proměnná. |
| `CAMCRAFT_CONFIG_DIR` | složka uživatelských nastavení | Složka pro seznam nedávných souborů. |
| `CAMCRAFT_MACHINES` | složka uživatelských dat | Složka pro uživatelské soubory strojů. |
| `CAMCRAFT_FIXTURES` | složka uživatelských dat | Složka pro uživatelskou knihovnu upínacích přípravků. |
| `CAMCRAFT_THEMES` | `assets/themes` vedle programu | Složka, která obsahuje soubory motivů. |

Tabulka voleb je v `crates/ui/src/cli_options.rs`. Tuto tabulku čte jak text nápovědy, tak kontrola voleb.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
