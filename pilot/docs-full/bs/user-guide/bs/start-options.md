> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Pokretanje programa CamCraft: opcije i varijable okruženja

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Pokrenite `camcraft-ui --help` da ispišete sve opcije pokretanja i sve varijable okruženja. Ne otvara se nijedan prozor. `camcraft-ui --version` ispisuje verziju.

Opcija se može navesti kao `--option value` ili kao `--option=value`. Opcija ima prednost nad svojom varijablom okruženja. Opcija koju program ne poznaje daje grešku u kojoj se ona navodi. U tom slučaju program se ne pokreće.

## Opcije

| Opcija | Vrijednost | Varijabla okruženja | Zadano | Šta radi |
|---|---|---|---|---|
| `--help`, `-h` | nema | nema | isključeno | Ispisuje tekst pomoći i izlazi. |
| `--version` | nema | nema | isključeno | Ispisuje verziju i izlazi. |
| `--headless` | nema | nema | isključeno | Pokreće bez prozora: kratka samoprovjera 3D prikaza. Uz datoteku, pokretanje otvara tu datoteku i iscrtava je umjesto uzorka; datoteka koja se ne može otvoriti dovodi do neuspjeha pokretanja. |
| `--ui` | `<name>` | nema | `egui` | Bira interfejs. Postoji samo `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` ili `gl` | `CAMCRAFT_GPU_BACKEND` | automatski | Prvo pokušava s ovim grafičkim sistemom. |
| `--gpu` | dio naziva adaptera | `CAMCRAFT_GPU` | automatski | Koristi grafičku karticu čiji naziv sadrži ovaj tekst. |
| `--mcp-port` | broj porta | `CAMCRAFT_MCP_PORT` | isključeno | Otvara MCP server za AI agente na ovom lokalnom portu. |
| `--mcp-idle-timeout` | cijele sekunde (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Dopušteno vrijeme neaktivnosti za žive MCP klijente i autentificirane klijente UI veze. `0` isključuje istek zbog neaktivnosti i ograničenje za ustupanje sesije. `--mcp-port` sesija bez tokena ustupa mjesto nakon 30 minuta (ili nakon ovog vremena ako je duže) kada se poveže drugi klijent. Klijent u redu čekanja koji je poslao poruku prije urednog zatvaranja i dalje se računa kao da čeka. Pozdrav (hello) na UI vezi i dalje ima rok od pet sekundi. |
| `--no-activate` | nema | nema | isključeno | Prikazuje prozor, ali ga ne postavlja kao prozor u prvom planu. Prozor koji ima fokus zadržava ga. |
| `--minimized` | nema | nema | isključeno | Pokreće s minimiziranim prozorom. On ne preuzima fokus i ne prekriva nijedan drugi prozor. Ovo također postavlja `--no-activate`. |
| `--read-only` | nema | nema | isključeno | Otvara datoteku projekta samo za čitanje. Save ne prepisuje datoteku: otvara Save As, koji zapisuje vašu vlastitu kopiju. Naslovna traka pokazuje da je datoteka samo za čitanje. Izmjene su dozvoljene. Datoteka modela uvozi se kao i obično. |

## Varijable okruženja bez opcije

| Varijabla | Zadano | Šta radi |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Koliko podataka ispisuje dnevnik. `RUST_LOG` je rezervna varijabla. |
| `CAMCRAFT_CONFIG_DIR` | mapa korisničkih postavki | Mapa za listu nedavnih datoteka. |
| `CAMCRAFT_MACHINES` | mapa korisničkih podataka | Mapa za korisničke datoteke mašina. |
| `CAMCRAFT_FIXTURES` | mapa korisničkih podataka | Mapa za korisničku biblioteku steznih naprava. |
| `CAMCRAFT_THEMES` | `assets/themes` pored programa | Mapa koja sadrži datoteke tema. |

Tabela opcija nalazi se u `crates/ui/src/cli_options.rs`. I tekst pomoći i provjera opcija čitaju tu tabelu.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=bs&commit=485ba2026fa8702e87091060be95f53cab10e857) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=bs&commit=485ba2026fa8702e87091060be95f53cab10e857).
