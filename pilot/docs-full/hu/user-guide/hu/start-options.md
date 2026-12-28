> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# A CamCraft indítása: opciók és környezeti változók

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Futtassa a `camcraft-ui --help` parancsot az összes indítási opció és környezeti változó kiírásához. Nem nyílik meg ablak. A `camcraft-ui --version` a verziót írja ki.

Egy opció `--option value` vagy `--option=value` formában adható meg. Az opció elsőbbséget élvez a hozzá tartozó környezeti változóval szemben. Ha a program nem ismer egy opciót, hibát ad, amely megnevezi azt. A program ebben az esetben nem indul el.

## Opciók

| Beállítás | Érték | Környezeti változó | Alapértelmezés | Mit csinál |
|---|---|---|---|---|
| `--help`, `-h` | nincs | nincs | ki | Kiírja a súgószöveget, majd kilép. |
| `--version` | nincs | nincs | ki | Kiírja a verziót, majd kilép. |
| `--headless` | nincs | nincs | ki | Ablak nélküli futtatás: a 3D nézet rövid önellenőrzése. Fájl megadásakor a futás megnyitja azt a fájlt, és a minta helyett azt rajzolja ki; ha a fájl nem nyílik meg, a futás sikertelen. |
| `--ui` | `<name>` | nincs | `egui` | A kezelőfelület kiválasztása. Csak az `egui` létezik. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` vagy `gl` | `CAMCRAFT_GPU_BACKEND` | automatikus | Először ezt a grafikus rendszert próbálja. |
| `--gpu` | egy adapternév része | `CAMCRAFT_GPU` | automatikus | Azt a grafikus kártyát használja, amelynek neve tartalmazza ezt a szöveget. |
| `--mcp-port` | portszám | `CAMCRAFT_MCP_PORT` | ki | Megnyitja az AI-ügynököknek szánt MCP-szervert ezen a helyi porton. |
| `--mcp-idle-timeout` | egész másodpercek (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Tétlenségi időablak az élő MCP-klienseknek és a hitelesített UI-kapcsolati klienseknek. A `0` kikapcsolja a tétlenség miatti lejáratot és a munkamenet-átadási korlátot. A token nélküli `--mcp-port` munkamenet 30 perc után (vagy ezen időablak után, ha az hosszabb) átadja a helyét, ha egy másik kliens csatlakozik. Az a sorban álló kliens, amely szabályos lezárás előtt üzenetet küldött, továbbra is várakozónak számít. A UI-kapcsolat hello üzenetére továbbra is öt másodperces határidő érvényes. |
| `--no-activate` | nincs | nincs | ki | Megjeleníti az ablakot, de nem teszi előtérbeli ablakká. A fókuszban lévő ablak megtartja a fókuszt. |
| `--minimized` | nincs | nincs | ki | Indítás kis méretre állított ablakkal. Az ablak nem veszi át a fókuszt, és nem takar el más ablakot. Ez a `--no-activate` opciót is beállítja. |
| `--read-only` | nincs | nincs | ki | Csak olvasásra nyitja meg a projektfájlt. A Save nem írja felül a fájlt: a Save As ablakot nyitja meg, amely az Ön saját másolatát írja ki. A címsorban a read-only (csak olvasható) felirat áll. A módosítások engedélyezettek. A modellfájl a szokásos módon importálódik. |

## Opció nélküli környezeti változók

| Változó | Alapértelmezés | Mit csinál |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Mennyit ír a napló. A `RUST_LOG` a tartalék. |
| `CAMCRAFT_CONFIG_DIR` | felhasználói beállítások mappája | A legutóbbi fájlok listájának mappája. |
| `CAMCRAFT_MACHINES` | felhasználói adatmappa | A felhasználói gépfájlok mappája. |
| `CAMCRAFT_FIXTURES` | felhasználói adatmappa | A felhasználói befogókészülék-könyvtár mappája. |
| `CAMCRAFT_THEMES` | `assets/themes` a program mellett | A témafájlokat tartalmazó mappa. |

Az opciók táblázata a `crates/ui/src/cli_options.rs` fájlban található. A súgószöveg és az opcióellenőrzés egyaránt ezt a táblázatot olvassa.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
