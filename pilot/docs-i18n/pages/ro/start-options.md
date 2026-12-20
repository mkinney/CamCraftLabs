> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația reală, mergeți la <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Pornirea CamCraft: opțiuni și variabile de mediu

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă se deosebește de pagina în engleză, pagina în engleză este cea corectă.

Rulați `camcraft-ui --help` pentru a tipări fiecare opțiune de pornire și fiecare variabilă de mediu. Nicio fereastră nu se deschide. `camcraft-ui --version` tipărește versiunea.

O opțiune poate urma ca `--option value` sau ca `--option=value`. O opțiune câștigă peste variabila ei de mediu. O opțiune pe care programul nu o cunoaște dă o eroare care o numește. Programul nu pornește în acel caz.

## Opțiuni

| Opțiune | Valoare | Variabilă de mediu | Implicit | Ce face |
|---|---|---|---|---|
| `--help`, `-h` | nimic | nimic | oprit | Tipăriți textul de ajutor și ieșiți. |
| `--version` | nimic | nimic | oprit | Tipăriți versiunea și ieșiți. |
| `--headless` | nimic | nimic | oprit | Rulează fără fereastră: o scurtă autoverificare a zonei de vedere 3D. Cu un fișier, rularea deschide acel fișier și îl desenează în locul exemplului; un fișier care nu se deschide face rularea să eșueze. |
| `--ui` | `<name>` | nimic | `egui` | Alegeți interfața. Doar `egui` există. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` sau `gl` | `CAMCRAFT_GPU_BACKEND` | automat | Încercați mai întâi acest sistem grafic. |
| `--gpu` | parte dintr-un nume de adaptor | `CAMCRAFT_GPU` | automat | Folosiți placa grafică ale cărei nume ține acest text. |
| `--mcp-port` | număr de port | `CAMCRAFT_MCP_PORT` | oprit | Deschide serverul MCP pentru agenți AI pe acest port local. |
| `--mcp-idle-timeout` | secunde întregi (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Fereastră inactivă pentru clienți MCP activi și clienți de legătură UI autentificați. `0` dezactivează expirarea inactivă. Salutarea de legătură UI are în continuare termenul ei de cinci secunde. |
| `--no-activate` | nimic | nimic | oprit | Arată fereastra dar nu o face fereastra din prim-plan. Fereastra care are focusul îl păstrează. |
| `--minimized` | nimic | nimic | oprit | Pornește cu fereastra minimizată. Ea nu ia focusul și nu acoperă nicio altă fereastră. Aceasta setează de asemenea `--no-activate`. |
| `--read-only` | nimic | nimic | oprit | Deschide fișierul proiectului doar-citire. Salvarea nu scrie peste fișier: deschide Save As, care scrie propria ta copie. Bara de titlu spune doar-citire. Modificările sunt permise. Un fișier de model este importat ca de obicei. |

## Variabile de mediu fără o opțiune

| Variabilă | Implicit | Ce face |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Cât spune log-ul. `RUST_LOG` este fallback-ul. |
| `CAMCRAFT_CONFIG_DIR` | dosar de setări al utilizatorului | Dosar pentru lista fișierelor recente. |
| `CAMCRAFT_MACHINES` | dosar de date al utilizatorului | Dosar pentru fișierele de mașină ale utilizatorului. |
| `CAMCRAFT_FIXTURES` | dosar de date al utilizatorului | Dosar pentru biblioteca de dispozitive de prindere a utilizatorului. |
| `CAMCRAFT_THEMES` | `assets/themes` lângă program | Dosar care ține fișierele de temă. |

Tabelul de opțiuni este în `crates/ui/src/cli_options.rs`. Textul de ajutor și verificarea opțiunii citesc ambele acel tabel.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
