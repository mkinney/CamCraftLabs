> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Controlați SolidCraft și CamCraft cu un singur agent extern

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Un singur client MCP extern, cum ar fi Claude Code, se poate conecta la ambele aplicații desktop într-o singură conversație. SolidCraft creează piesa. CamCraft importă geometria salvată și îi programează așchierile. Nu este vorba de AI Chat, integrat în CamCraft, care acționează ca un client SolidCraft.

Acest ghid folosește fișiere locale și două ferestre desktop vizibile. Se oprește la verificarea software. Nu rulează o mașină și nu stabilește siguranța mașinii. Exemplele de comenzi au fost verificate față de codul sursă și ajutor, nu executate ca o sesiune completă cu două aplicații. Folosiți schemele de instrumente ale versiunilor dumneavoastră instalate.

## Conectați ambele ferestre

Instalați mai întâi ambele aplicații desktop și interfețele CLI corespunzătoare. Adăugați interfețele CLI în `PATH` sau folosiți căile lor complete către executabile mai jos. Creați un folder local dedicat pentru acest exemplu. Folderul trebuie să existe înainte de pornirea SolidCraft. Înlocuiți `/home/USER/cad-cam-demo` cu calea sa absolută peste tot mai jos. Nu acordați unui agent acces la întregul dumneavoastră folder home.

Porniți aplicațiile în terminale separate:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Acestea sunt două porturi loopback diferite, nu adrese URL HTTP. Păstrați-le locale; nu le redirecționați către alt calculator și nu le expuneți public. SolidCraft citește tokenul de control din fișierul pe care aplicația sa îl scrie pentru acel port. Nu copiați tokenul într-un chat sau într-o configurație de client. Consultați [documentația MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) publică pentru pachetele în sandbox și descoperirea fișierului de token.

Pentru Claude Code, îmbinați aceste intrări în fișierul `.mcp.json` al proiectului. Păstrați orice intrări existente. Înlocuiți numele executabilelor cu căile complete, dacă este necesar. Pe Windows, escapați backslash-urile din căile JSON ca `\\`.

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

Reporniți clientul și aprobați cele două intrări de server. Fiecare server orientat spre client comunică prin MCP peste stdio. Fiecare CLI face legătura cu propria fereastră a aplicației. Pentru un alt client MCP, folosiți formatul său de configurare pentru servere stdio cu aceleași comenzi și tablouri de argumente; `.mcp.json` este specific pentru Claude Code. Nu înregistrați aceste porturi ca puncte finale Streamable HTTP.

Folosiți lista de instrumente a clientului pentru a confirma ambele conexiuni. Cereți SolidCraft `version {}` și `inspect_design {}`. Cereți CamCraft `get_job {}`. Confirmați că răspunsurile descriu ferestrele vizate înainte de a face modificări. Clientul poate prefixa numele instrumentelor cu un nume de server. În acest ghid, **SolidCraft** și **CamCraft** identifică serverul; numele din cod sunt instrumentele pe care le publică fiecare server, înaintea prefixelor specifice clientului.

Fără `--connect`, CamCraft creează un document separat fără interfață grafică. Fereastra sa nu va afișa acele modificări. Serverul său fără interfață grafică înregistrează legăturile către modele, dar nu rulează monitorul de fișiere al ferestrei.

## Exemplu: o placă cu o gaură străpunsă

Folosiți documente de exemplu goale, nu o lucrare existentă. Salvați orice lucrare existentă înainte de a începe. Spuneți-i agentului:

> Folosiți SolidCraft pentru a face o placă în milimetri, de 40 pe 30 pe 10, cu o gaură străpunsă de 6 mm la X20 Y15. Salvați-o local. Importați-o în CamCraft și pregătiți o operație de găurire pe un semifabricat dimensionat dinainte. Generați și verificați, dar nu rulați post-procesorul. Întrebați înainte de modificări ale mașinii sau ale post-procesorului. Opriți-vă la fiecare eroare sau cotă neașteptată. Nu trimiteți capturi de ecran sau date CAD către un furnizor de cloud fără permisiunea mea explicită.

### 1. Creați și salvați piesa în SolidCraft

Verificați dacă unitățile documentului SolidCraft sunt milimetrii. Folosiți instrumentul său `describe_command` cu `{"id":"solid.box"}` și `{"id":"solid.hole"}` pentru a verifica contractele comenzilor instalate. [Referința de modelare](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) publică documentează aceste formate de comenzi. Trimiteți fiecare rând către **SolidCraft**, în ordine:

| Instrument | Argumente |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Paralelipipedul începe de la colțul său inferior, nu de la centru. O gaură fără `depth` este străpunsă complet. Verificați existența unui singur corp final, limitele de la [0,0,0] la [40,30,10] și gaura prin fața superioară a suprafeței. Inspectați erorile de operație înainte de salvare. Păstrați memoria cache nativă a modelului activată la salvarea `.sc`. Nu tratați mesajul de succes al unui instrument ca dovadă a formei.

CamCraft citește containerele `.sc` și `.solidcraft`, dar numai geometria lor finală din cache. Nu reia parametrii, schițele sau istoricul operațiilor din SolidCraft. Cititorul actual necesită:

- un singur corp B-rep final, nu mai multe corpuri, un corp tip caroiaj sau o instanță de ansamblu;
- un corp din rădăcina proiectului, nu un corp dintr-un element component. CamCraft refuză un corp al unui proiect legat, o copie plasată sau un element component mutat și îl numește în mesaj. Nu aplică încă poziționarea elementului component (#6707).
- unități ale documentului `mm`, `cm`, `m`, `in` sau `ft` (modelul are dimensiunea reală în fiecare);
- un cache valid ale cărui sume de control SHA-256 pentru document și datele utile (payload) se potrivesc;
- o structură de container/cache acceptată și codificare de corp `SCBREP05`.

Structurile actuale de cache sunt `solidcraft-model-cache/8` și `solidcraft-model-cache/10`, cu producătorul `solidcraft-truck-adapter/4`. O salvare mai nouă din SolidCraft poate fi incompatibilă chiar dacă extensia sa este `.sc`. Citiți mesajul de refuz; nu îl ocoliți și nu redenumiți extensia.

Dacă importul nativ este refuzat, folosiți **SolidCraft** `export` cu `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Apoi folosiți acea cale STEP pentru importul și legătura din CamCraft de mai jos. Exportați numai piesa dorită atunci când proiectul are alte corpuri; folosiți filtrul de export `bodies` din SolidCraft cu numele reale ale corpurilor. STEP este un transfer de geometrie, nu un transfer parametric sau de istoric între aplicații. O copie STEP a unui proiect cu elemente componente (un proiect legat, o copie plasată sau un element component mutat) este un fișier STEP de ansamblu. CamCraft îl refuză nominal când ansamblul mută, rotește sau repetă o piesă, deoarece nu aplică încă poziționările de ansamblu (#6707).

### 2. Importați și inspectați legătura în CamCraft

Trimiteți aceste apeluri către **CamCraft**. Permiteți în fereastră citirea exact a acelui fișier atunci când vi se solicită:

| Instrument | Argumente |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Un import dintr-un fișier creează deja o legătură pentru model. În `get_job`, inspectați `models[].source`: acesta înregistrează `path` și `sha256`. Confirmați cotele și orientarea în fereastră. Un nume deja folosit de un model actualizează acel model, deci nu refolosiți `Plate` pentru o piesă neasociată.

Pentru a stabili explicit o legătură pentru un model existent, folosiți **CamCraft** `set_model_link` cu `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Aceasta înregistrează suma de control actuală a fișierului; **nu** importă fișierul. Folosiți `import_model` pentru a sincroniza o geometrie diferită înainte de a seta o legătură. Pentru a opri monitorizarea, folosiți `{"model":"Plate","path":null}` cu același instrument. `set_model_link` se află în registrul asamblat de `tools.rs::all()`. `LinkWatch` este un serviciu intern al ferestrei, nu un instrument MCP de apelat.

### 3. Creați operația de găurire în CamCraft

Acest exemplu începe cu un semifabricat deja dimensionat la paralelipipedul exterior al plăcii. Nu frezează frontal semifabricatul și nu îi frezează exteriorul. Inspectați și aprobați manual mai întâi selecția de mașină din exemplu. Este un șablon software, nu o definiție confirmată a mașinii dumneavoastră fizice.

| Instrument | Argumente |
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

Confirmați că `DR-0600` este un burghiu de 6 mm în catalogul instalat. Verificați capacitatea de a ajunge, portscula, avansurile, turația, coordonatele găurii, adâncimile, străpungerea, semifabricatul și WCS înainte de generare. WCS este aici colțul superior al plăcii. `detect_holes` completează o operație existentă de găurire, alezare sau filetare; argumentul său este `name` al operației, nu modelul. Verificați dacă a găsit exact gaura dorită. Nu continuați cu o listă de găuri goală sau neașteptată.

În schimb, pentru o piesă cu buzunare, **CamCraft** `detect_pockets` cu `{"model":"Plate"}` listează buzunarele și canalele recunoscute fără a crea o operație. După inspectare, apelați-l cu `index` al caracteristicii returnate ca `create`, un `tool` de document compatibil și un `name` de operație. De exemplu, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` este valid numai după ce acea sculă este adăugată și caracteristica 0 este confirmată. Placa cu gaură străpunsă nu necesită o operație de buzunar. Recunoașterea folosește geometria, nu o promisiune că fiecare caracteristică CAD se mapează la o operație CAM.

### 4. Generați, verificați și salvați în CamCraft

| Instrument | Argumente |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Citiți fiecare notă de generare și fiecare constatare a verificării. `verify` raportează `ok`, `held_by`, constatările operațiilor și un `gate` la nivel de program. Un schimb MCP reușit nu reprezintă o verificare reușită. Opriți-vă la un refuz, o traiectorie a sculei învechită, un avertisment blocant sau un gate eșuat. Corectați cauza și verificați din nou; nu eliminați o verificare de siguranță pentru a obține o validare. Aprobați scrierea proiectului când vi se solicită. Păstrați proiectul `.cc` salvat separat de fișierul CAD.

## Modificați fișierul CAD fără a modifica silențios programul

Salvați o modificare intenționată a geometriei în SolidCraft la aceeași cale `.sc`. Pentru soluția de rezervă STEP, exportați din nou STEP la aceeași cale STEP legată; salvarea `.sc` singură nu modifică acel fișier STEP.

Cât timp proiectul CamCraft este deschis în fereastra desktop, `LinkWatch` verifică fișierele legate aproximativ o dată pe secundă. Verifică suma de control după o modificare a dimensiunii sau a datei ultimei modificări. Un nou SHA-256 pune în coadă un reimport sub același nume de model prin `UpdateModel`. Operațiile afectate devin **Stale**; semifabricatul creat din acel model se actualizează de asemenea. Nimic nu se regenerează și nu se post-procesează de la sine. O sursă lipsă sau ilizibilă lasă modelul vechi pe loc și raportează problema. Așteptați ca importul să se termine și inspectați modelul și starea operațiilor cu `get_job` înainte de a continua.

Verificați din nou selecțiile de caracteristici și rulați din nou `detect_holes` după editarea unei găuri. Pentru editarea unui buzunar, inspectați din nou `detect_pockets` și revizuiți geometria și adâncimile operației sale. Apoi generați și verificați din nou în mod explicit. CamCraft fără interfață nu are un supraveghetor automat: repetați dumneavoastră `import_model` cu același nume de model. Căile absolute evită ambiguitatea; legăturile relative la fereastră se rezolvă față de folderul proiectului salvat.

## Selecțiile de fețe urmează numele SolidCraft

Un proiect SolidCraft `.sc` (formatul 10 de cache al modelului) păstrează numele SolidCraft al fiecărei fețe lângă fațetele modelului. Un fișier în format 10 ale cărui nume nu se potrivesc cu fațetele se importă ca înainte, cu o notă.

La reimportul modelului, o selecție de față sau de porțiune de suprafață (patch) a unei operații își urmărește fața după numele SolidCraft. O selecție urmărește fața numai atunci când numele nu lasă niciun dubiu: exact o singură față nouă de același tip are aceleași nume. Această urmărire face parte din pasul de anulare al actualizării.

O operație cu o selecție urmărită primește o linie de revizuire. Linia de revizuire blochează post-procesorul până când marcați operația ca revizuită. Fiecare selecție care nu poate urmări este numită în mesajul de reimport și în cheia `picks` a rezultatului `import_model`. Selectați din nou acele fețe. Fișierul de proiect salvează înregistrarea fețelor sursă ale modelului sub cheia opțională `source_faces`.

## Limite de anulare, aprobare și confidențialitate

- **Două stive de anulare:** `undo {}` din CamCraft modifică numai istoricul CamCraft. `undo {}` din SolidCraft modifică numai istoricul SolidCraft. O conversație nu este o tranzacție distribuită. **Undo Turn** din AI Chat al CamCraft nu anulează modificările SolidCraft ale unui client extern. Inspectați ambele aplicații înainte de a anula; o persoană poate să fi făcut editări între apelurile agentului.
- **Fișierele sunt separate:** anularea unui import nu anulează o salvare din SolidCraft. Supraveghetorul ferestrei nu reaplică imediat aceeași sumă de control a fișierului după o anulare; o altă modificare a fișierului poate declanșa un alt import. Salvați explicit geometria CAD restaurată dacă aceasta este starea partajată dorită.
- **Confirmare manuală:** păstrați activate controalele de aprobare ale clientului extern. Solicitați confirmare explicită pentru `post`, `load_machine` și `edit_machine`, cu argumentele exacte vizibile. Poarta ferestrei live din CamCraft nu aprobă niciodată automat aceste apeluri. Modificările de fișiere și de limite pot cere, de asemenea, confirmare. Când un apel supus aprobării rulează pe fereastra live, CamCraft deschide un dialog `"Approve <tool>?"` în fereastra CamCraft și refuză apelul până când îl aprobați acolo, după care clientul trebuie să trimită din nou același apel cu aceleași argumente (dacă este deschis un alt dialog CamCraft, închideți-l mai întâi și reîncercați). Un server fără interfață nu oferă această interfață de aprobare în fereastră; nu presupuneți că o face. Acest ghid nu face niciun apel `post`. Înainte de orice post-procesare ulterioară, o persoană trebuie să confirme mașina, comanda CNC, post-procesorul, prinderea piesei, sculele, offseturile și calea de ieșire. Verificarea software nu poate certifica o mașină.
- **Confidențialitate în cloud:** o conexiune MCP locală nu face agentul extern să fie local. Argumentele și răspunsurile instrumentelor pot trimite parametri CAD, nume, cote, căi de fișiere și capturi de ecran către furnizorul său de modele. Obțineți permisiune explicită pentru aceste date înainte de a utiliza un model în cloud. În caz contrar, utilizați un agent și un model cu adevărat locale/offline. Verificați propriile setări de rețea, jurnalizare și păstrare a datelor ale acelui client. Păstrați fișierele CAD de transfer pe discul local; nu lipiți octeții lor bruți în conversație.
- **Fără poartă de confidențialitate moștenită:** `ai_offline_only` din aplicația CamCraft, comutatoarele de selecție/captură de ecran și limitele de răspuns ale furnizorului nu controlează un client extern. Nu presupuneți că acesta elimină blocurile de imagine sau aplică o politică cloud propusă per server. Dezactivați instrumentele care returnează imagini în clientul extern, cu excepția cazului în care sunt aprobate. Revizuiți și apelurile doar-citire: citirea unui proiect îl poate divulga chiar și atunci când niciun fișier nu se modifică.

## Surse și lecturi suplimentare

Contracte CamCraft verificate la `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registrul și schemele instrumentelor](../../crates/app/src/mcp/tools.rs), [instrumentul de legătură cu modelul](../../crates/app/src/mcp/model_link_tools.rs) al acestuia și [referința generată a instrumentelor](../agents/mcp-tools.md).
- [Puntea CLI](../../crates/app/src/mcp/bridge.rs), [opțiunile de pornire](start-options.md) și [poarta de aprobare live](../../crates/app/src/mcp/live.rs).
- [Cititorul nativ SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [restricțiile de cache](../../crates/kernel/src/solidcraft/cache.rs) și [supraveghetorul de legătură al ferestrei](../../crates/ui/src/model_link_watch.rs).

Documentația publică MCP și referința de modelare ale SolidCraft sunt legate mai sus la `69ac4646de58dc64befd804157e95120a1622803`. Citiți-le pentru modificările versiunii instalate. Acestea sunt referințe de interfață, nu dovezi că acest ghid a fost rulat pe ambele aplicații.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
