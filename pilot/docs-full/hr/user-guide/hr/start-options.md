> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Pokretanje CamCrafta: opcije i varijable okruženja

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Pokrenite `camcraft-ui --help` za ispis svih opcija pokretanja i svih varijabli okruženja. Ne otvara se nijedan prozor. `camcraft-ui --version` ispisuje verziju.

Opcija se može navesti kao `--option value` ili kao `--option=value`. Opcija ima prednost pred svojom varijablom okruženja. Opcija koju program ne poznaje izaziva pogrešku u kojoj je ta opcija navedena. U tom se slučaju program ne pokreće.

## Opcije

| Opcija | Vrijednost | Varijabla okruženja | Zadano | Što radi |
|---|---|---|---|---|
| `--help`, `-h` | nema | nema | isključeno | Ispisuje tekst pomoći i završava. |
| `--version` | nema | nema | isključeno | Ispisuje verziju i završava. |
| `--headless` | nema | nema | isključeno | Pokretanje bez prozora: kratka samoprovjera 3D prikaza. Ako je zadana datoteka, pri pokretanju se ona otvara i crta umjesto primjera; datoteka koja se ne otvori uzrokuje neuspjeh pokretanja. |
| `--ui` | `<name>` | nema | `egui` | Odabire sučelje. Postoji samo `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` ili `gl` | `CAMCRAFT_GPU_BACKEND` | automatski | Prvo pokušava s ovim grafičkim sustavom. |
| `--gpu` | dio naziva adaptera | `CAMCRAFT_GPU` | automatski | Koristi grafičku karticu čiji naziv sadrži ovaj tekst. |
| `--mcp-port` | broj porta | `CAMCRAFT_MCP_PORT` | isključeno | Otvara MCP poslužitelj za AI agente na ovom lokalnom portu. |
| `--mcp-idle-timeout` | cijele sekunde (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Razdoblje neaktivnosti za MCP klijente uživo i autentificirane klijente veze s korisničkim sučeljem (UI). `0` isključuje istek zbog neaktivnosti i ograničenje popuštanja sesije. Sesija `--mcp-port` bez tokena popušta mjesto nakon 30 minuta (ili nakon ovog razdoblja ako je dulje) kada se poveže drugi klijent. Klijent u redu čekanja koji je poslao poruku prije urednog zatvaranja i dalje se računa kao da čeka. Pozdrav (hello) na vezi s korisničkim sučeljem i dalje ima rok od pet sekundi. |
| `--no-activate` | nema | nema | isključeno | Prikazuje prozor, ali ga ne stavlja u prvi plan. Prozor koji ima fokus zadržava ga. |
| `--minimized` | nema | nema | isključeno | Pokreće program s minimiziranim prozorom. Prozor ne preuzima fokus i ne prekriva nijedan drugi prozor. Time se postavlja i `--no-activate`. |
| `--read-only` | nema | nema | isključeno | Otvara datoteku projekta samo za čitanje. Save ne prepisuje datoteku: otvara Save As, koji zapisuje vašu vlastitu kopiju. Naslovna traka pokazuje da je datoteka samo za čitanje. Izmjene su dopuštene. Datoteka modela uvozi se kao i obično. |

## Varijable okruženja bez opcije

| Varijabla | Zadano | Što radi |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Koliko podataka bilježi zapisnik. `RUST_LOG` je zamjenska varijabla. |
| `CAMCRAFT_CONFIG_DIR` | mapa korisničkih postavki | Mapa za popis nedavnih datoteka. |
| `CAMCRAFT_MACHINES` | mapa korisničkih podataka | Mapa za korisničke datoteke s opisom stroja. |
| `CAMCRAFT_FIXTURES` | mapa korisničkih podataka | Mapa za korisničku biblioteku naprava. |
| `CAMCRAFT_THEMES` | `assets/themes` pored programa | Mapa u kojoj se nalaze datoteke tema. |

Tablica opcija nalazi se u `crates/ui/src/cli_options.rs`. Tekst pomoći i provjera opcija čitaju tu istu tablicu.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=hr&commit=485ba2026fa8702e87091060be95f53cab10e857) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=hr&commit=485ba2026fa8702e87091060be95f53cab10e857).
