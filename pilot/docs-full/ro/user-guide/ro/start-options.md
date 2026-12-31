> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Pornirea CamCraft: opțiuni și variabile de mediu

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Rulați `camcraft-ui --help` pentru a afișa fiecare opțiune de pornire și fiecare variabilă de mediu. Nu se deschide nicio fereastră. `camcraft-ui --version` afișează versiunea.

O opțiune se poate scrie ca `--option value` sau ca `--option=value`. O opțiune are prioritate față de variabila sa de mediu. O opțiune pe care programul nu o cunoaște produce o eroare care o numește. Programul nu pornește în acel caz.

## Opțiuni

| Opțiune | Valoare | Variabilă de mediu | Implicit | Ce face |
|---|---|---|---|---|
| `--help`, `-h` | niciuna | niciuna | dezactivat | Afișează textul de ajutor și se închide. |
| `--version` | niciuna | niciuna | dezactivat | Afișează versiunea și se închide. |
| `--headless` | niciuna | niciuna | dezactivat | Rulează fără fereastră: o scurtă autoverificare a vederii 3D. Cu un fișier, rularea deschide acel fișier și îl desenează în locul modelului de exemplu; un fișier care nu se deschide face ca rularea să eșueze. |
| `--ui` | `<name>` | niciuna | `egui` | Alege interfața. Există numai `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` sau `gl` | `CAMCRAFT_GPU_BACKEND` | automat | Încearcă mai întâi acest sistem grafic. |
| `--gpu` | o parte din numele unui adaptor | `CAMCRAFT_GPU` | automat | Utilizează placa grafică al cărei nume conține acest text. |
| `--mcp-port` | număr de port | `CAMCRAFT_MCP_PORT` | dezactivat | Deschide serverul MCP pentru agenții AI pe acest port local. |
| `--mcp-idle-timeout` | secunde întregi (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Intervalul de inactivitate pentru clienții MCP activi și pentru clienții autentificați ai legăturii UI. `0` dezactivează expirarea la inactivitate și limita de cedare a sesiunii. O sesiune `--mcp-port` fără token cedează locul după 30 de minute (sau după acest interval, dacă este mai lung) când se conectează alt client. Un client din coada de așteptare care a trimis un mesaj înaintea unei închideri curate este considerat în continuare în așteptare. Mesajul hello al legăturii UI are în continuare termenul de cinci secunde. |
| `--no-activate` | niciuna | niciuna | dezactivat | Afișează fereastra, dar nu o face fereastră de prim-plan. Fereastra care are focalizarea o păstrează. |
| `--minimized` | niciuna | niciuna | dezactivat | Pornește cu fereastra minimizată. Nu preia focalizarea și nu acoperă nicio altă fereastră. Aceasta setează și `--no-activate`. |
| `--read-only` | niciuna | niciuna | dezactivat | Deschide fișierul de proiect doar-citire. Salvarea nu suprascrie fișierul: deschide Salvare ca, care scrie propria dumneavoastră copie. Bara de titlu indică doar-citire. Modificările sunt permise. Un fișier de model este importat ca de obicei. |

## Variabile de mediu fără o opțiune

| Variabilă | Implicit | Ce face |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Cât de mult afișează jurnalul. `RUST_LOG` este valoarea de rezervă. |
| `CAMCRAFT_CONFIG_DIR` | folderul de setări ale utilizatorului | Folder pentru lista de fișiere recente. |
| `CAMCRAFT_MACHINES` | folderul de date ale utilizatorului | Folder pentru fișierele de mașini ale utilizatorului. |
| `CAMCRAFT_FIXTURES` | folderul de date ale utilizatorului | Folder pentru biblioteca de dispozitive de prindere a utilizatorului. |
| `CAMCRAFT_THEMES` | `assets/themes` lângă program | Folderul care conține fișierele de temă. |

Tabelul de opțiuni se află în `crates/ui/src/cli_options.rs`. Atât textul de ajutor, cât și verificarea opțiunilor citesc acel tabel.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ro&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ro&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).
