> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația reală, mergeți la <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Conduceți SolidCraft și CamCraft cu un agent extern

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă se deosebește de pagina în engleză, pagina în engleză este cea corectă.

Un client MCP extern, cum ar fi Claude Code, se poate conecta la ambele aplicații desktop într-o singură conversație. SolidCraft face piesa. CamCraft importă geometria salvată și programează tăieturile ei. Aceasta nu este AI Chat încorporat al CamCraft acționând ca client SolidCraft.

Acest ghid folosește fișiere locale și două ferestre desktop vizibile. Se oprește la verificarea software. Nu execută o mașină și nu stabilește siguranța mașinii. Exemplele de comenzi au fost verificate față de sursă și ajutor, nu exercitate ca o sesiune completă cu două aplicații. Folosește schemele de sculă ale versiunilor tale instalate.

## Conectați ambele ferestre

Instalați mai întâi ambele aplicații desktop și CLIsurile lor corespunzătoare. Puneți CLIsurile pe `PATH` sau folosiți mai jos căile lor executabile complete. Creați un dosar local dedicat pentru acest exemplu. Dosarul trebuie să existe înainte ca SolidCraft să pornească. Înlocuiți `/home/USER/cad-cam-demo` cu calea sa absolută pretutindeni mai jos. Nu dați unui agent acces la întreg dosarul dvs. de acasă.

Pornește aplicațiile în terminale separate:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Acestea sunt două porturi loopback diferite, nu URL-uri HTTP. Păstrați-le locale; nu le redirecționați către alt calculator și nu le expuneți public. SolidCraft citește tokenul de control din fișierul pe care aplicația sa îl scrie pentru acel port. Nu copiați tokenul într-o conversație sau într-o configurație de client. Pentru pachetele sandbox și descoperirea fișierelor de token, consultați [documentația MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) publică a lui.

Pentru Claude Code, încorporați aceste intrări în `.mcp.json` al proiectului. Păstrați orice intrări existente. Înlocuiți numele executabilelor cu căi complete dacă este nevoie. Pe Windows, scapați backslash-urile în căile JSON ca `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Reporniți clientul și aprobați cele două intrări de server. Fiecare server orientat către client vorbește MCP prin stdio. Fiecare CLI face punte către fereastra proprie a aplicației. Pentru alt client MCP, folosiți formatul său de configurație stdio-server cu aceleași comenzi și matrice de argumente; `.mcp.json` este specific Claude Code. Nu înregistrați aceste porturi ca puncte finale Streamable HTTP.

Folosiți lista de scule a clientului pentru a confirma ambele conexiuni. Cereți-i lui SolidCraft `version {}` și `inspect_design {}`. Cereți-i lui CamCraft `get_job {}`. Confirmați că răspunsurile descriu ferestrele intenționate înainte de a face modificări. Clientul poate puni numele de scule cu un nume de server. În acest ghid, **SolidCraft** și **CamCraft** identifică serverul; numele din cod sunt sculele pe care fiecare server le publică, înainte de prefixele specifice clientului.

Fără `--connect`, CamCraft creează un document headless separat. Fereastra lui nu arată acele modificări. Serverul lui headless înregistrează legăturile de model dar nu rulează observerul de fișiere al ferestrei.

## Exemplu: o placă cu o gaură străpunsă

Folosiți documente de exemplu goale, nu un job existent. Salvați orice lucru existent înainte de a începe. Spuneți agentului:

> Folosiți SolidCraft pentru a face o placă în milimetri, 40 prin 30 prin 10, cu o gaură străpunsă de 6 mm la X20 Y15. Salvați-o local. Importați-o în CamCraft și pregătiți o operație de burghiu pe un semifabricat deja dimensionat. Generați și verificați, dar nu trimiteți prin post. Întrebați înainte de modificări ale mașinii sau ale postului. Opriți la orice eroare sau cotă neașteptată. Nu trimiteți capturi de ecran sau date CAD unui furnizor de cloud fără permisiunea mea explicită.

### 1. Faceți și salvați piesa în SolidCraft

Verificați că unitățile de document ale lui SolidCraft sunt milimetri. Folosiți scula sa `describe_command` cu `{"id":"solid.box"}` și `{"id":"solid.hole"}` pentru a verifica contractele de comandă instalate. [Referința de modelare publică](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) documentează aceste forme de comandă. Trimiteți fiecare rând lui **SolidCraft**, în ordine:

| Sculă | Argumente |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Cutia începe din colțul ei jos, nu din centrul ei. O gaură fără `depth` străpunge tot. Verificați un singur corp final, limitele de la [0,0,0] la [40,30,10] și gaura care străpunge fața superioară. Inspectați erorile de feature înainte de a salva. Țineți cache-ul nativ al modelului activat când salvați `.sc`. Nu tratați mesajul de succes al unei scule ca dovadă a formei.

CamCraft citește containerele `.sc` și `.solidcraft`, dar doar geometria lor finală din cache. Nu redă parametrii, schițele sau istoricul de feature ale lui SolidCraft. Cititorul actual cere:

- un singur corp B-rep final, nu mai multe corpuri, un corp caroiaj sau o instanță de ansamblu;
- un corp al rădăcinii designului, nu un corp într-un element component. CamCraft refuză pe nume un corp al unui design legat, o copie plasată sau un element component mutat. Nu aplică încă așezarea elementului component (#6707).
- unități de document `mm`, `cm`, `m`, `in` sau `ft` (modelul are mărimea sa adevărată în fiecare);
- un cache valid ale cărui digesturi SHA-256 ale documentului și ale payload-ului se potrivesc;
- o organizare container/cache suportată și o codificare de corp `SCBREP05`.

Organizările cache actuale sunt `solidcraft-model-cache/8` și `solidcraft-model-cache/10`, cu producătorul `solidcraft-truck-adapter/4`. O salvare SolidCraft mai nouă poate fi incompatibilă chiar când extensia ei este `.sc`. Citiți o refuzare; nu o ocoliți și nu redenumiți extensia.

Dacă importul nativ este refuzat, folosiți **SolidCraft** `export` cu `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Apoi folosiți acea cale STEP pentru importul și legătura CamCraft de mai jos. Executați export doar pentru piesa intenționată când designul are alte corpuri; folosiți filtrul de export `bodies` al lui SolidCraft cu numele reale ale corpurilor. STEP este o predare de geometrie, nu o predare de istoric parametric sau între aplicații. O copie STEP a unui design cu elemente component (un design legat, o copie plasată sau un element component mutat) este un fișier STEP de ansamblu. CamCraft îl refuză pe nume când ansamblul mută, rotește sau repetă o piesă, pentru că nu aplică încă așezările de ansamblu (#6707).

### 2. Importați și inspectați legătura în CamCraft

Trimiteți aceste apeluri lui **CamCraft**. Permiteți citirea exactă a fișierului în fereastră când este întrebat:

| Sculă | Argumente |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Un import dintr-un fișier face deja legătura modelului. În `get_job`, inspectați `models[].source`: el înregistrează `path` și `sha256`. Confirmați fiecare cotă și orientarea în fereastră. Un nume deja folosit de un model actualizează acel model, așa că nu reutilizați `Plate` pentru o piesă nelegată.

Pentru a lega în mod explicit un model existent, folosiți **CamCraft** `set_model_link` cu `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Aceasta înregistrează digestul actual al fișierului; ea **nu** importă fișierul. Folosiți `import_model` pentru a sincroniza geometrii diferite înainte de a seta o legătură. Pentru a opri supravegherea, folosiți `{"model":"Plate","path":null}` cu aceeași sculă. `set_model_link` este în registrul asamblat de `tools.rs::all()`. `LinkWatch` este un serviciu intern al ferestrei, nu o sculă MCP de chemat.

### 3. Faceți operația de burghiu în CamCraft

Acest exemplu începe cu un semifabricat deja dimensionat la cutia exterioară a plăcii. Nu execută strunjire frontală a semifabricatului și nu trece cu mașina de frezat peste exteriorul lui. Inspectați și aprobați manual mai întâi selecția de mașină a exemplelor. Este un șablon software, nu o definiție confirmată a mașinii dvs. fizice.

| Sculă | Argumente |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Confirmați că `DR-0600` este un burghiu de 6 mm în catalogul instalat. Verificați-i capacitatea de a ajunge, portscula, avansurile, turația, coordonatele găurii, adâncimile, străpungerea, semifabricatul și WCS-ul înainte de generare. WCS-ul de aici este colțul superior al plăcii. `detect_holes` completează o operație Drill, Bore sau Thread existentă; argumentul ei este `name` al operației, nu modelul. Verificați că a găsit exact gaura intenționată. Nu continuați cu o listă de găuri goală sau neașteptată.

Pentru o piesă cu buzunare în schimb, **CamCraft** `detect_pockets` cu `{"model":"Plate"}` listează buzunarele și canalele recunoscute fără a crea o operație. După inspecție, chemați-l cu feature-ul returned `index` ca `create`, un `tool` de document compatibil și o operație `name`. De exemplu, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` este valid doar după ce acea sculă este adăugată și feature 0 este confirmat. Placa cu gaură străpunsă nu cere o operație de buzunar. Recunoașterea folosește geometria, nu o promisiune că fiecare feature CAD se mapază la o operație CAM.

### 4. Generați, verificați și salvați în CamCraft

| Sculă | Argumente |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Citiți fiecare notă de generare și fiecare constatare de verificare. `verify` raportează `ok`, `held_by`, constatări de operație și un `gate` la nivel de program. Un schimb MCP reușit nu este o verificare care trece. Opriți la o refuzare, un traseu expirat, o avertizare care blochează sau o poartă eșuată. Corectați cauza și verificați din nou; nu eliminați o verificare de siguranță pentru a obține o trecere. Aprobați scrierea în proiect când este întrebat. Păstrați proiectul salvat `.cc` separat de fișierul CAD.

## Schimbați fișierul CAD fără a schimba în tăcere programul

Salvați o schimbare de geometrie voit făcută în SolidCraft pe aceeași cale `.sc`. Pentru fallback-ul STEP, executați din nou export STEP pe aceeași cale STEP legată; salvarea doar a `.sc` nu schimbă acel fișier STEP.

Cât timp proiectul CamCraft este deschis în fereastra desktop, `LinkWatch` verifică fișierele legate la aproximativ o dată pe secundă. Verifică digestul după o schimbare de mărime sau de timp de modificare. Un SHA-256 nou coadă re-importul sub același nume de model prin `UpdateModel`. Operațiile afectate devin **Stale**; semifabricatul făcut din acel model se actualizează de asemenea. Nimic nu regenerază și nu trimite prin post singur. O sursă care lipsește sau nu poate fi citită lasă modelul vechi la locul lui și raportează problema. Așteptați să se termine importul și inspectați modelul și starea operației cu `get_job` înainte de a continua.

Verificați din nou selecțiile de feature și rulați din nou `detect_holes` după o editare de gaură. Pentru o editare de buzunar, inspectați din nou `detect_pockets` și revizuiți geometria și adâncimile operației ei. Apoi generați și verificați în mod explicit din nou. CamCraft headless nu are niciun observer automat: repetați singur `import_model` cu același nume de model. Căile absolute evită ambiguitatea; legăturile relative la fereastră se rezolvă față de dosarul proiectului salvat.

## Alegerea fețelor urmează numele SolidCraft

Un design `.sc` SolidCraft (format 10 al cache-ului modelului) păstrează numele SolidCraft al fiecărei fețe lângă fețele modelului. Un fișier de format 10 ale cărui nume nu se potrivesc fețelor se importă ca înainte, cu o singură notă.

La un re-import al modelului, o alegere de față sau de patch a unei operații urmărește-i fața după numele SolidCraft. O alegere urmează doar când numele nu lasă nicio îndoială: exact o nouă față de același fel are aceleași nume. Urmarea este o piesă din pasul de undo al actualizării.

O operație cu o alegere urmată primește o linie de revizuire. Linia de revizuire ține postul până când marcați operația revizuită. Fiecare alegere care nu poate urma este numită în mesajul de re-import și în cheia `picks` a rezultatului `import_model`. Alegeți din nou acele fețe. Fișierul proiectului salvează înregistrarea feței-sursă a modelului sub cheia opțională `source_faces`.

## Limitări de undo, de aprobare și de confidențialitate

- **Două stivuri de undo:** `undo {}` al CamCraft schimbă doar istoricul CamCraft. `undo {}` al SolidCraft schimbă doar istoricul SolidCraft. O conversație nu este o tranzacție distribuită. **Undo Turn** AI Chat al CamCraft nu anulează schimbările SolidCraft ale unui client extern. Inspectați ambele aplicații înainte de a anula; o persoană ar fi putut face modificări între apelurile agentului.
- **Fișierele sunt separate:** anularea unui import nu anulează o salvare SolidCraft. Observerul ferestrei nu reaplică imediat acel același digest de fișier după o anulare; o altă schimbare de fișier poate declanșa alt import. Salvați explicit geometria CAD restabilită dacă acela este starea partajată intenționată.
- **Confirmare manuală:** țineți controlurile de aprobare ale clientului extern active. Solicitați confirmare explicită pentru `post`, `load_machine` și `edit_machine`, cu argumentele exacte vizibile. Poarta live a ferestrei CamCraft nu aprobă niciodată automat acele apeluri. Schimbările de fișier și de limită pot de asemenea să ceară. Un server headless nu livrează această interfață de aprobare a ferestrei; nu presupuneți că o face. Acest walkthrough nu face niciun apel `post`. Înainte de orice post mai târziu, o persoană trebuie să confirme mașina, comanda CNC, postul, prinderea piesei, sculele, compensările și calea de ieșire. Verificarea software nu poate certifica o mașină.
- **Confidențialitate cloud:** o conexiune MCP locală nu face agentul extern local. Argumentele și răspunsurile sculei pot trimite parametri CAD, nume, cotă, căi de fișiere și capturi de ecran către furnizorul său de model. Obțineți permisiune explicită pentru acele date înainte de a folosi un model cloud. Altfel folosiți un agent și un model genuin local/offline. Verificați propriile setări de rețea, journalizare și retenție ale acelui client. Păstrați fișierele de predare CAD pe discul local; nu lipiți octeții lor brute în conversație.
- **Fără poartă de confidențialitate moștenită:** `ai_offline_only` încorporat în CamCraft, comutatoarele de selecție/captură de ecran și limitele de răspuns ale furnizorului nu controlează un client extern. Nu presupuneți că elimină blocurile de imagine sau impune o politică cloud propusă per-server. Dezactivați sculele care returnează imagini în clientul extern decât dacă sunt aprobate. Revizuiți și apelurile doar-citire: citirea unui design îl poate dezvălui chiar când niciun fișier nu se schimbă.

## Surse și lecturi suplimentare

Contractele CamCraft verificate la `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registru de scule și scheme](../../crates/app/src/mcp/tools.rs), [scula de legătură de model](../../crates/app/src/mcp/model_link_tools.rs) a lui și [referința de sculă generată](../agents/mcp-tools.md).
- [Punte CLI](../../crates/app/src/mcp/bridge.rs), [opțiuni de pornire](start-options.md) și [poartă de aprobare live](../../crates/app/src/mcp/live.rs).
- [Cititor nativ SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [restricții de cache](../../crates/kernel/src/solidcraft/cache.rs) și [observer de legătură al ferestrei](../../crates/ui/src/model_link_watch.rs).

Documentația MCP publică și referința de modelare a lui SolidCraft sunt legate mai sus la `69ac4646de58dc64befd804157e95120a1622803`. Citiți-le pentru schimbările versiunilor instalate. Acestea sunt referințe de interfață, nu dovezi că acest walkthrough a fost rulat pe ambele aplicații.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
