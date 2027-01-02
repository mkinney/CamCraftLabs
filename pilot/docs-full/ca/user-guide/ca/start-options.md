> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Inici de CamCraft: opcions i variables d'entorn

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Executeu `camcraft-ui --help` per mostrar totes les opcions d'inici i totes les variables d'entorn. No s'obre cap finestra. `camcraft-ui --version` mostra la versió.

Una opció es pot escriure com a `--option value` o com a `--option=value`. Una opció té prioritat sobre la seva variable d'entorn. Una opció que el programa no coneix dona un error que n'indica el nom. En aquest cas, el programa no s'inicia.

## Opcions

| Opció | Valor | Variable d'entorn | Per defecte | Què fa |
|---|---|---|---|---|
| `--help`, `-h` | cap | cap | desactivat | Mostra el text d'ajuda i surt. |
| `--version` | cap | cap | desactivat | Mostra la versió i surt. |
| `--headless` | cap | cap | desactivat | S'executa sense finestra: una breu autocomprovació de la vista 3D. Amb un fitxer, l'execució obre aquest fitxer i el dibuixa en lloc de la mostra; un fitxer que no s'obre fa fallar l'execució. |
| `--ui` | `<name>` | cap | `egui` | Tria la interfície. Només existeix `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` o `gl` | `CAMCRAFT_GPU_BACKEND` | automàtic | Prova primer aquest sistema gràfic. |
| `--gpu` | part del nom d'un adaptador | `CAMCRAFT_GPU` | automàtic | Utilitza la targeta gràfica el nom de la qual conté aquest text. |
| `--mcp-port` | número de port | `CAMCRAFT_MCP_PORT` | desactivat | Obre el servidor MCP per a agents d'IA en aquest port local. |
| `--mcp-idle-timeout` | segons enters (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Temps d'inactivitat per als clients MCP connectats i els clients autenticats de l'enllaç de la interfície d'usuari. `0` desactiva la caducitat per inactivitat i el límit de cessió de la sessió. Una sessió `--mcp-port` sense testimoni cedeix el lloc al cap de 30 minuts (o al cap d'aquest temps si és més llarg) quan es connecta un altre client. Un client en cua que ha enviat un missatge abans d'un tancament net continua comptant com a client en espera. El missatge de salutació (hello) de l'enllaç de la interfície d'usuari continua tenint el seu termini de cinc segons. |
| `--no-activate` | cap | cap | desactivat | Mostra la finestra però no la posa en primer pla. La finestra que té el focus el conserva. |
| `--minimized` | cap | cap | desactivat | Inicia amb la finestra minimitzada. No agafa el focus i no tapa cap altra finestra. Això també activa `--no-activate`. |
| `--read-only` | cap | cap | desactivat | Obre el fitxer de projecte en mode de només lectura. Save no sobreescriu el fitxer: obre Save As, que escriu una còpia pròpia. La barra de títol indica que és de només lectura. Es permeten els canvis. Un fitxer de model s'importa com sempre. |

## Variables d'entorn sense opció

| Variable | Per defecte | Què fa |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Quantitat d'informació que escriu el registre. `RUST_LOG` és l'alternativa de reserva. |
| `CAMCRAFT_CONFIG_DIR` | carpeta de configuració de l'usuari | Carpeta per a la llista de fitxers recents. |
| `CAMCRAFT_MACHINES` | carpeta de dades de l'usuari | Carpeta per als fitxers de màquina de l'usuari. |
| `CAMCRAFT_FIXTURES` | carpeta de dades de l'usuari | Carpeta per a la biblioteca d'utillatges de l'usuari. |
| `CAMCRAFT_THEMES` | `assets/themes` al costat del programa | Carpeta que conté els fitxers de tema. |

La taula d'opcions és a `crates/ui/src/cli_options.rs`. El text d'ajuda i la comprovació d'opcions llegeixen tots dos aquesta taula.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ca&commit=485ba2026fa8702e87091060be95f53cab10e857) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ca&commit=485ba2026fa8702e87091060be95f53cab10e857).
