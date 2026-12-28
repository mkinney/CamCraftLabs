> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# CamCraftin käynnistäminen: valitsimet ja ympäristömuuttujat

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Suorita `camcraft-ui --help`, niin kaikki käynnistysvalitsimet ja ympäristömuuttujat tulostuvat. Ikkunaa ei avata. `camcraft-ui --version` tulostaa version.

Valitsimen voi antaa muodossa `--option value` tai `--option=value`. Valitsin ohittaa vastaavan ympäristömuuttujansa. Valitsin, jota ohjelma ei tunne, aiheuttaa virheilmoituksen, jossa se mainitaan nimeltä. Ohjelma ei käynnisty siinä tapauksessa.

## Valitsimet

| Asetus | Arvo | Ympäristömuuttuja | Oletus | Mitä se tekee |
|---|---|---|---|---|
| `--help`, `-h` | ei mitään | ei mitään | pois | Tulosta ohjeteksti ja lopeta. |
| `--version` | ei mitään | ei mitään | pois | Tulosta versio ja lopeta. |
| `--headless` | ei mitään | ei mitään | pois | Suorita ilman ikkunaa: lyhyt 3D-näkymän itsetesti. Jos tiedosto on annettu, ajo avaa sen ja piirtää sen esimerkin tilalle; jos tiedosto ei aukea, ajo epäonnistuu. |
| `--ui` | `<name>` | ei mitään | `egui` | Valitse käyttöliittymä. Vain `egui` on olemassa. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` tai `gl` | `CAMCRAFT_GPU_BACKEND` | automaattinen | Kokeile ensin tätä grafiikkajärjestelmää. |
| `--gpu` | osa sovittimen nimestä | `CAMCRAFT_GPU` | automaattinen | Käytä näytönohjainta, jonka nimessä on tämä teksti. |
| `--mcp-port` | portin numero | `CAMCRAFT_MCP_PORT` | pois | Avaa MCP-palvelin tekoälyagenteille tähän paikalliseen porttiin. |
| `--mcp-idle-timeout` | kokonaisia sekunteja (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Joutoaika toiminnassa oleville MCP-asiakkaille ja todennetuille käyttöliittymäyhteyden asiakkaille. `0` poistaa käytöstä joutoajan vanhenemisen ja istunnon väistymisrajan. Tunnukseton `--mcp-port`-istunto väistyy 30 minuutin kuluttua (tai tämän ajan kuluttua, jos se on pidempi), kun toinen asiakas ottaa yhteyttä. Jonossa oleva asiakas, joka lähetti viestin ennen siistiä sulkemista, lasketaan edelleen odottavaksi. Käyttöliittymäyhteyden hello-viestillä on edelleen viiden sekunnin määräaika. |
| `--no-activate` | ei mitään | ei mitään | pois | Näytä ikkuna, mutta älä tuo sitä etualalle. Kohdistus pysyy siinä ikkunassa, jossa se on. |
| `--minimized` | ei mitään | ei mitään | pois | Käynnistä ikkuna pienennettynä. Se ei ota kohdistusta eikä peitä muita ikkunoita. Tämä asettaa myös valitsimen `--no-activate`. |
| `--read-only` | ei mitään | ei mitään | pois | Avaa projektitiedosto vain luku -tilassa. Save ei kirjoita tiedoston päälle: se avaa toiminnon Save As, joka kirjoittaa oman kopiosi. Otsikkorivillä ilmoitetaan vain luku -tila. Muutokset ovat sallittuja. Mallitiedosto tuodaan tavalliseen tapaan. |

## Ympäristömuuttujat, joilla ei ole valitsinta

| Muuttuja | Oletus | Mitä se tekee |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Kuinka paljon lokiin kirjoitetaan. `RUST_LOG` on varavaihtoehto. |
| `CAMCRAFT_CONFIG_DIR` | käyttäjän asetuskansio | Viimeisimpien tiedostojen luettelon kansio. |
| `CAMCRAFT_MACHINES` | käyttäjän datakansio | Käyttäjän konetiedostojen kansio. |
| `CAMCRAFT_FIXTURES` | käyttäjän datakansio | Käyttäjän kappaleen kiinnitysvälineiden kirjaston kansio. |
| `CAMCRAFT_THEMES` | `assets/themes` ohjelman vieressä | Kansio, jossa teematiedostot ovat. |

Valitsinten taulukko on tiedostossa `crates/ui/src/cli_options.rs`. Sekä ohjeteksti että valitsinten tarkistus lukevat tätä taulukkoa.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
