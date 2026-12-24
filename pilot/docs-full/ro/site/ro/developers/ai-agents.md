+++
title = "Contribuția cu agenți AI"
description = "Primii pași cu Claude Code pentru CamCraft, fluxul de la issue la merge și ce am învățat rulând agenți pe mai multe calculatoare."
weight = 5
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Majoritatea modificărilor din CamCraft sunt scrise de agenți AI de programare (Claude Code, Codex și alții) pe care contribuitorii îi rulează pe propriile calculatoare. Această pagină prezintă partea practică: cum să începeți, cum decurge lucrul de la un issue până în `main` și capcanele de care ne-am lovit. Regulile propriu-zise se află în [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); acolo unde această pagină și `AGENTS.md` diferă, `AGENTS.md` are dreptate.

Întrebările și coordonarea au loc pe [serverul Discord CamCraft](https://discord.gg/bBWjkAgX5).

## Prima dumneavoastră oră

1. **Salutați-ne** pe [serverul Discord CamCraft](https://discord.gg/bBWjkAgX5): spuneți ce mașină CNC aveți și la ce ați dori să lucrați.
2. **De ce aveți nevoie:**
   - un cont GitHub și [GitHub CLI](https://cli.github.com/) autentificat (`gh auth login`) - agenții îl folosesc pentru a citi issue-uri și a deschide PR-uri;
   - [Rust](https://rustup.rs/) stable și `git`; pe Linux, compilarea interfeței grafice (GUI) necesită și `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` și `libx11-dev` (denumiri Debian/Ubuntu);
   - un agent AI de programare. Claude Code necesită un plan Claude plătit sau credite API; un plan Pro este suficient pentru început, iar o utilizare mai intensă necesită un plan Max. Funcționează și alți agenți (Codex și alții asemenea) - aceștia citesc același `AGENTS.md`;
   - spațiu liber pe disc: circa 30 GB pentru început și mai mult pentru fiecare worktree suplimentar (vedeți mai jos).
3. **Faceți fork, clonați, compilați:** faceți fork la `NeoTech/Camcraft` pe GitHub, clonați fork-ul dumneavoastră, adăugați depozitul original ca `upstream`, apoi vedeți-l rulând:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Prima compilare durează ceva timp; următoarele sunt rapide. Skill-ul `/fork-sync` păstrează `main` din fork-ul dumneavoastră și fișierele de proces sincronizate cu proiectul.
4. **Găsiți un prim issue:** bug-uri deschise, nerevendicate, cu o etichetă de efort mic - [bug-uri P3/P7, efort redus sau mediu](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Citiți issue-ul și comentariile lui, apoi revendicați-l printr-un comentariu.
5. **Cereți agentului dumneavoastră să o facă:** în Claude Code, `/work-issue <number>` rulează întregul flux de mai jos. Citiți PR-ul său în stare de ciornă (draft) înainte de a-l marca drept gata.

## Primii pași cu Claude Code

1. Instalați [Claude Code](https://claude.com/claude-code) și un toolchain Rust stable, apoi faceți fork și clonați depozitul.
2. Porniți Claude Code în clonă. Acesta citește automat `AGENTS.md`, iar skill-urile proiectului din `.claude/skills/` sunt disponibile ca comenzi slash:
   - `/work-issue` - revendică un singur issue, creează un branch din cel mai recent `main`, corectează problema cu un test de fixare (pinning test), rulează gate-ul rapid și deschide un PR în stare de ciornă (draft).
   - `/gh-issues` - citește, creează și actualizează issue-uri așa cum se așteaptă proiectul.
   - `/gate` - rulează un nivel de gate de testare.
3. Opțional: CamCraft are un server MCP (`camcraft-cli mcp`), astfel că un agent poate controla un document CAM fără interfață grafică (headless) pentru a reproduce un bug sau a verifica un rezultat ([AI și automatizare](@/guide/automate/ai.md)).

O primă sarcină potrivită este un issue `P3` sau `P7` cu `effort:low` sau `effort:medium`. Bug-urile (`P1`-`P3`) sunt întotdeauna cele mai binevenite.

## De la issue la `main`

1. **Vedeți mai întâi ce este deschis.** Înainte de a începe, căutați printre PR-urile și issue-urile deschise aceeași modificare: un alt număr pentru același bug sau un PR care modifică aceleași fișiere (`gh pr list --state open --json number,title,files`). Dacă cineva se ocupă deja de ea, comentați acolo în loc să începeți o a doua copie - două PR-uri pentru o singură modificare nu pot fi integrate amândouă.
2. **Alegeți și revendicați.** Issue-urile deschise sunt lista de lucru, ordonată după prioritate (`P1` primele; `P?` este suspendată, nu vă atingeți de ea). Revendicați un issue comentând `claimed: <who> · <plan>` - un comentariu este o revendicare. Citiți mai întâi comentariile: revendicarea activă a altcuiva înseamnă că issue-ul este deja luat.
3. **Creați branch-ul din cel mai recent `main`**, un singur issue pe branch, ideal un git worktree pentru fiecare issue.
4. **Corectați cu un test de fixare (pinning test)** - un test care eșuează înainte de corectură și reușește după aceea. Rulați gate-ul rapid: `cargo xtask gate quick --base main`.
5. **Deschideți un PR în stare de ciornă (draft).** Corpul PR-ului este verificat de revizori, așa că includeți totul din prima:
   - ce s-a modificat, valorile citite (cifre, înainte și după), numele testelor de fixare și ce *nu* a fost testat;
   - `Changelog:` cu o singură linie (sau `none` pentru documentație/teste);
   - `Fixes #N` (sau `Refs #N` pentru o lucrare parțială);
   - `Process change: yes` dacă ați modificat un fișier de proces (`AGENTS.md`, `.claude/`, `xtask/`, scripturile gate);
   - **capturi de ecran înainte/după** pentru orice modificare vizibilă a interfeței, ca imagini pe un branch al fork-ului dumneavoastră care conține numai imagini (niciodată în branch-ul PR-ului);
   - o justificare pentru orice binar de test nou de nivel superior (sau adăugați testul la o suită existentă).
6. **Marcați-l drept gata** când gate-ul este verde și corpul PR-ului este complet.
7. **Revizuire.** Revizorii proiectului îl verifică: îl compilează integrat cu `main`, rulează testele pe care le atinge și îl citesc în raport cu regulile proiectului. Modificările care pot afecta codul G post-procesat, coliziunile, simularea sau geometria primesc o revizuire de siguranță mai amănunțită. Constatările revin sub forma unui comentariu pe PR; corectați-le pe același branch cu un push simplu (niciodată cu force-push).
8. **Integrare (merge).** După ce revizuirea nu mai are observații, maintainerii îl integrează. Dacă `main` a avansat și PR-ul dumneavoastră are conflicte, integrați `main` în branch-ul dumneavoastră când vi se cere - nu trebuie să țineți pasul cu fiecare merge.

**O serie începe cu forma ei.** Dacă o funcționalitate necesită mai multe PR-uri suprapuse (stacked), deschideți-l mai întâi pe primul și precizați că începe o serie. Când acesta stabilește o formă pe care se bazează altele (un tip, un format de fișier, un API, un câmp din fișierul de proiect), primește o revizuire de proiectare înainte ca părțile ulterioare să fie adăugate - mai ieftin decât să refaceți cinci PR-uri.

Documentația lipsă (capturi de ecran, `Process change:`, `Changelog:`) este cel mai frecvent motiv pentru o a doua rundă de revizuire. Zece secunde acordate corpului PR-ului economisesc o oră de re-revizuire.

## Sfaturi și capcane

- **Disc.** Fiecare worktree are propriul `target/`: 10-25 GB pentru o compilare normală și 150-200 GB după ce în el au rulat lanes grele în modul release. Eliminați un worktree după ce PR-ul lui este integrat (`git worktree remove`) și urmăriți spațiul liber dacă rulați mai mulți agenți.
- **Cache de compilare.** [sccache](https://github.com/mozilla/sccache) face ca un worktree nou să coste puțin: `cargo xtask gate` îl folosește automat când se află în `PATH`. Nu setați niciodată `CARGO_TARGET_DIR` (strică cache-ul între worktree-uri și amestecă crate-urile între compilările simultane). Dacă compilările se blochează, este posibil ca un server sccache să fie înțepenit: `sccache --stop-server` și compilați din nou.
- **Un singur gate per checkout.** Nu faceți pull și nu comutați branch-urile într-un checkout cât timp un gate rulează acolo; dați fiecărei sarcini simultane propriul worktree.
- **Comenzi de lungă durată.** Compilările și gate-urile durează câteva minute. Rulați-le în fundal (sau într-un subagent) în loc să blocați sesiunea.
- **Eșecuri care nu sunt ale dumneavoastră.** Dacă un test greu eșuează, verificați-l mai întâi pe `main` fără modificări: un eșec care apare și pe `main` nu vă blochează PR-ul.
- **Windows.** Depozitul fixează terminatoarele de linie LF (`.gitattributes`). Testele de interfață cu GPU pot fi instabile pe laptopurile cu GPU hibrid (două adaptoare grafice).
- **macOS.** Volumul APFS implicit nu face diferența între majuscule și minuscule: testele care creează fișiere ale căror nume diferă doar prin majuscule/minuscule se comportă diferit acolo.

## Mai multe calculatoare

Agenții se extind bine pe mai multe calculatoare dacă fiecare rulează propriul său mic grup de sarcini:

- **O coadă pentru fiecare calculator.** Un fișier text cu sarcini (`work N`, `review N`, `fixup N`) și un număr maxim de sarcini simultane; o buclă pornește următoarea sarcină când se eliberează un loc. O sesiune coordonatoare alimentează cozile prin SSH.
- **Un worktree și un `target/` pentru fiecare sarcină.** Directoarele de compilare partajate se corup reciproc.
- **Evitați munca duplicată.** Înainte de a pune în coadă o revizuire sau o corectură, verificați că niciun alt calculator nu rulează deja una pentru același PR și același commit. Doi revizori în același worktree își suprascriu reciproc lucrul.
- **Potriviți sarcina cu calculatorul.** PR-urile mari (gate-uri cu 1,000+ (peste o mie de) pași de test) își au locul pe cele mai rapide calculatoare; revizuirile mici pot rula oriunde.
- **Dozați abonamentele.** Stabiliți pentru fiecare plan AI un buget săptămânal și repartizați-l pe parcursul săptămânii, astfel încât o zi aglomerată să nu îl epuizeze; trimiteți lucrările ieftine (triere, parcurgerea issue-urilor, cercetare) către modele mai ieftine.

## Utilizarea subagenților

- Lăsați **subagenții** să ruleze gate-urile, review-urile și documentarea, în timp ce sesiunea principală continuă planificarea; rezultatele lor revin sub forma unui scurt rezumat.
- **Nu faceți niciodată review la propria modificare** cu agentul care a scris-o: un reviewer independent găsește ceea ce contextul autorului ascunde.
- Folosiți **modelul mai puternic pentru lucrările critice pentru siguranță** (traiectorii de sculă, post-procesoare, simulare, geometrie) și modele mai ieftine pentru verificările formale și triere.
- Dați subagenților instrucțiuni precise: numărul issue-ului sau al PR-ului, ce să verifice și ce să nu modifice.

## Nu programați? Moduri de a ajuta fără agent

### Issue-urile sunt lista de lucru

Fiecare lucrare la CamCraft este un [issue deschis pe GitHub](https://github.com/NeoTech/Camcraft/issues): erori, funcționalități, documentare, documentație. Nu există o foaie de parcurs separată. Asta înseamnă că în lista de issue-uri ajunge ajutorul, chiar și fără a scrie cod:

- **Citiți și comentați.** Un comentariu de tipul „Văd și eu asta, pe <machine>, în versiunea X” sau un model care arată problema face un issue mai ușor de rezolvat și îi crește prioritatea.
- **Deschideți issue-uri bune.** Folosiți șabloanele (eroare, traiectorie de sculă, UI/UX, funcționalitate). Un raport de eroare bun conține: ce ați făcut, ce s-a întâmplat, ce vă așteptați să se întâmple, versiunea CamCraft, mașina și controlerul dvs. și fișierul de proiect (`.cc`) sau modelul, dacă îl puteți partaja. O singură problemă per issue.
- **Verificați remedierile.** Când un issue spune „rezolvat în PR #N”, este un ajutor real să încercați remedierea pe mașina dvs. și să comentați rezultatul.

### Contribuiți cu modele proiectate

Piesele de test sunt valoroase: formele reale găsesc erori reale. Dacă proiectați piese (în SolidCraft sau în orice CAD):

- Partajați modele **proprii**, sau modele a căror licență permite acest lucru, împreună cu issue-ul în care arată o problemă (atașați un STEP sau proiectul `.cc` care îl conține).
- Cel mai bun este tipul de piesă care „ar trebui să fie ușoară, dar CamCraft o refuză sau face o așchiere greșită”. Spuneți ce vă așteptați să se întâmple.
- Nu încărcați fișiere CAD de la furnizori sau modele descărcate a căror licență interzice distribuirea; descrieți în schimb forma.

## Am o mașină CNC - cum o fac să funcționeze în CamCraft?

1. **Verificați ce există.** CamCraft include fișiere de mașină în [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) și post-procesoare (dialecte de cod G) în [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak și altele. Dacă dialectul controlerului dvs. se află acolo, alegeți un fișier de mașină asemănător și setați cursa axelor - puteți începe chiar azi.
2. **Dacă mașina dvs. CNC lipsește**, deschideți un issue (sau întrebați pe Discord) cu titlul `Machine: <make model>`, în care să includeți:
   - controlerul și versiunea lui (de exemplu „Mach3”, „LinuxCNC 2.9”, „Fanuc 0i-MF”);
   - cursa pe X, Y și Z și unitatea, inch sau mm;
   - domeniul de turație al arborelui principal, schimbător de scule sau schimbare manuală, lichid de răcire, palpator;
   - ce work offset-uri folosiți (G54...);
   - un program scurt despre care se știe că este acceptat de controler, scris de dvs. manual sau preluat din manualul controlerului.
3. **Prima așchiere este o așchiere în gol.** Rulați fiecare program nou deasupra piesei (sau în simulatorul controlerului) înainte de a tăia metal sau lemn și raportați ce a făcut controlerul: alarme, linia la care s-a oprit, orice lucru neașteptat.

## Clean room: ce putem și ce nu putem folosi

CamCraft este un proiect de tip clean room: este construit numai pe baza standardelor publice, a manualelor de controlere și de mașini, a cunoștințelor generale de prelucrare și a propriilor noastre teste - niciodată pe baza codului sau a rezultatelor generate de alt produs CAM. Astfel, proiectul poate fi folosit și distribuit liber. În practică:

- **Sunt binevenite:** modelele și fișierele de proiect proprii; programele scrise de dvs. manual; manualele de controlere și de mașini; referințele publice despre codul G (RS-274, ISO 6983); măsurătorile și fotografiile de pe propria mașină.
- **Vă rugăm să nu trimiteți:** cod G sau post-procesoare produse de alt program CAM (de exemplu Fusion 360 sau HSMWorks), bibliotecile lor de scule, capturi de ecran cu dialogurile lor sau text copiat din documentația lor de ajutor. Nu le putem citi, nici măcar ca exemplu de tipul „așa ar trebui să arate”. Descrieți în schimb, cu propriile cuvinte, comportamentul pe care îl doriți.

## Agentul dvs. ajută la mai mult decât la cod

Întrebați-l, în cuvinte simple, ori de câte ori ceva vă stă în cale:

- **Explicarea unui pas.** „Ce îmi cere să fac acest comentariu de review?”, „Ce înseamnă această eroare?”, „Explică-mi pas cu pas acest issue.”
- **Capturi de ecran.** Poate decupa o captură de ecran la partea care contează sau poate randa un panou CamCraft fără interfață afișată, cu ajutorul infrastructurii de teste UI - util pentru imaginile „înainte/după” de care are nevoie o modificare de UI.
- **Redactare.** Poate transforma ce ați văzut într-un raport de eroare clar, într-o descriere de PR sau într-un comentariu, cu detaliile pe care le caută revieweri.
- **Citirea manualului în locul dvs.** Poate găsi partea care contează din manualul controlerului dvs. sau poate verifica linie cu linie un program scurt în cod G.
- **Verificare înainte de trimitere.** „Are descrierea PR-ului meu tot ce vor revieweri?”

## Dacă ceva nu este clar

1. Întrebați mai întâi agentul - a citit regulile proiectului.
2. Întrebați pe [Discord-ul CamCraft](https://discord.gg/bBWjkAgX5). Nicio întrebare nu este prea măruntă.
3. Dacă această pagină sau ghidul nu este clar, este o eroare: spuneți acest lucru pe Discord sau deschideți un issue. Preferăm să corectăm documentația decât să pierdem un ajutor.

## Suntem cu toții voluntari

Fiecare de aici își oferă propriul timp și orice contribuție ajută: un comentariu, un test pe mașina dvs., corectarea unei greșeli de tipar, un model care arată o eroare, un PR. Aveți răbdare - un review poate dura câteva ore sau o zi. Fiți amabili - presupuneți bune intenții, mulțumiți oamenilor și faceți observații despre lucrare, nu despre persoană. Cei nou-veniți care vor să ajute sunt mereu bineveniți.

## Întrebări frecvente

**Nu știu Rust. Pot totuși să ajut?** Da. Agentul scrie codul Rust; dvs. îl îndrumați, citiți ce spune că a făcut și verificați că rezultatul face ceea ce cere issue-ul. O mare parte din ajutorul necesar nu cere deloc cod: testarea unui build pe mașina și controlerul dvs. reale, trimiterea unui model și a codului G care a ieșit greșit, verificarea unui post-procesor pe baza manualului controlerului, încercarea unei versiuni lansate și semnalarea a ceea ce v-a derutat sau îmbunătățirea ghidului.

**AGENTS.md este lung. Trebuie să îl citesc?** Nu - îl citește agentul dvs. Începeți cu „Prima dvs. oră” de mai sus. Când un review cere ceva, comentariul spune ce și de ce.

**Mi-e teamă că voi strica ceva.** Nu puteți strica `main`: fiecare modificare trece printr-un PR, un review și teste, iar nimic nu ajunge pe o mașină fără acestea. Un PR în starea draft care nu duce nicăieri nu costă nimic; închideți-l și încercați alt issue.

**Agentul meu a luat-o în direcția greșită.** Opriți-l, uitați-vă ce a modificat (`git diff`) și fie îl readuceți pe drumul bun, fie o luați de la capăt pe o ramură nouă. Păstrați issue-urile mici: o eroare, un PR.

**Cât costă și cât timp durează?** O remediere mică înseamnă de obicei o sesiune cu agentul și o oră sau două din atenția dvs., răspândite pe parcursul unei zile (review-ul are loc în timp ce faceți alte lucruri). La început, alegeți issue-uri cu `effort:low` sau `effort:medium`; acestea consumă cel mai puțin din planul dvs. de AI.

**Calculatorul meu este mic sau lent.** Lucrați la câte un singur issue într-un singur worktree, instalați sccache și ștergeți worktree-urile după ce PR-urile lor sunt integrate. Testarea și raportarea ajută la fel de mult ca și codul.

**Am o mașină CNC, dar nu am un mediu de dezvoltare.** Proprietarii de mașini CNC sunt printre cele mai utile ajutoare: controlerele reale prind ceea ce testele nu pot prinde. Consultați „Am o mașină CNC” de mai sus și spuneți pe Discord ce aveți; trimitem programe mici pentru verificare (întotdeauna mai întâi cu așchiere în gol sau rulare de probă).

**Mă simt copleșit. De unde să încep?** Salutați-ne pe Discord și spuneți-ne ce aveți și ce vă place să faceți. Cineva vă va îndruma spre un lucru mic. Fiecare contributor de aici a început cu un issue mic.

## Unde puteți discuta

- [Discord-ul CamCraft](https://discord.gg/bBWjkAgX5) - întrebări, mașini de test, coordonare.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft și SolidCraft, perechea open-source CAM și CAD, cu legături către site-ul, GitHub-ul și panoul de stare al fiecărui proiect.

Mulțumiri ghidului pentru contributori SolidCraft, ale cărui idei „uitați-vă mai întâi la ce este deschis”, „funcțional în câteva minute” și „primul PR dintr-o serie” le-am adaptat aici (Apache-2.0).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
