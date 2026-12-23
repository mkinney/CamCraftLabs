+++
title = "Depanare"
description = "Găsiți mesajul pe care îl vedeți, aflați ce înseamnă și cum să remediați problema."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Această pagină este organizată după ceea ce vedeți. Găsiți mesajul (sau începutul lui; porțiunile dintre parantezele unghiulare se completează cu operația, scula sau numerele dumneavoastră), citiți ce înseamnă, apoi urmați remedierea. Pentru regulile din spatele refuzurilor, consultați [Citirea unui refuz](@/guide/reference/refusals.md).

## Aplicația nu deschide nicio fereastră

### `no GPU adapter could render to this window`

**Semnificație.** CamCraft desenează cu placa grafică și niciunul dintre adaptoarele încercate nu a putut afișa în fereastră. Mesajul continuă cu lista a ceea ce s-a încercat și a ceea ce s-a omis.

**Cauze.** Un driver grafic vechi sau lipsă; un desktop la distanță sau o mașină virtuală fără GPU; un driver care funcționează doar cu un singur backend grafic.

**Remediere.**
1. Actualizați driverul grafic și porniți din nou aplicația.
2. Alegeți un backend: porniți CamCraft cu `--gpu-backend dx12`, `metal`, `vulkan` sau `gl` ori setați variabila de mediu `CAMCRAFT_GPU_BACKEND` la una dintre aceste valori. Opțiunea din linia de comandă are prioritate față de variabilă.
3. Dacă una dintre plăci nu este cea potrivită, indicați-o pe cea dorită cu `--gpu <part of its name>` (sau `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Semnificație.** Backendul cerut nu este unul dintre cele patru. CamCraft îl refuză, numindu-l în mesaj, în loc să aleagă altul fără să anunțe.

**Remediere.** Corectați scrierea în `--gpu-backend` sau `CAMCRAFT_GPU_BACKEND`. O opțiune fără valoare (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) este refuzată în același fel: dați-i o valoare.

## Desktopul îngheață sau repornește când se deschide CamCraft (Linux, două GPU-uri)

**Semnificație.** Aveți mai multe plăci grafice, iar CamCraft și-a desenat fereastra pe o placă dedicată la care nu este conectat niciun monitor, în timp ce monitoarele dumneavoastră sunt pe cealaltă placă (adesea cea integrată în procesor). Unele desktopuri Wayland nu reușesc să preia imaginea de la o placă ce nu comandă niciun monitor. Problema a fost observată cu KDE Plasma 6.8 și o placă Intel Arc pe un calculator de birou: desktopul înregistrează în jurnal `Vulkan device lost` și se poate opri neașteptat din cauza unei erori, ceea ce închide toate ferestrele deschise. Alte programe de pe aceeași placă fac același lucru, de exemplu `vkcube`, deci cauza este desktopul și driverul grafic, nu CamCraft.

Jurnalul (`camcraft.log`) arată ce placă a fost folosită. Când a fost disponibilă o a doua placă, el conține și un rând care începe cu `gpu: drawing on the discrete`.

**Remediere.** Alegeți placa la care sunt conectate monitoarele:
1. Porniți CamCraft cu `--gpu <part of its name>`, de exemplu `--gpu "UHD Graphics 630"`, sau setați `CAMCRAFT_GPU` la același text. Numele se găsesc în rândurile `gpu: seen` din jurnal.
2. Sau rulați aplicația prin X11 în loc de Wayland, ceea ce păstrează placa dedicată: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## Calculul pe GPU revine pe CPU

Jurnalul poate raporta `uncaptured GPU error` sau `GPU compute device lost`. Dispozitivul de calcul partajat rămâne apoi dezactivat pentru tot restul procesului. CamCraft păstrează primul motiv al eșecului, îl înregistrează în jurnal o singură dată și folosește calea prin CPU pentru calculele ulterioare de tăiere a semifabricatului. Nu recreează în mod repetat dispozitivul de calcul care a eșuat.

Pentru a porni cu calculul pe GPU dezactivat, setați `CAMCRAFT_GPU_COMPUTE=off` înainte de a porni CamCraft. Aceasta nu selectează adaptorul care desenează fereastra. Revenirea calculului pe CPU nu înseamnă recuperarea după orice defecțiune a driverului grafic: dacă fereastra nu se poate afișa, folosiți pașii de depanare pentru fereastră de mai sus. Revenirea pe CPU nu ocolește verificarea și nu dovedește siguranța mașinii.

## Postprocesare

Toate acestea apar în fereastra **Post refused**; nu s-a scris nimic în fișier.

### `no operations to post`

**Semnificație.** Documentul nu are nicio operație de scris.

**Remediere.** Adăugați o operație, apoi generați-o și rulați din nou post-procesorul.

### `no operations to post: every operation is suppressed`

**Semnificație.** Există operații, dar toate sunt dezactivate, deci programul ar fi gol.

**Remediere.** Reactivați operațiile care trebuie să fie în program.

### `<operation>: no toolpath yet - generate it first`

**Semnificație.** Operația nu a fost generată niciodată, deci post-procesorul nu are nimic de prelucrat.

**Remediere.** Selectați operația și faceți clic pe **Generate**, apoi rulați din nou post-procesorul.

### `<operation>: inputs moved since generation - regenerate before posting`

**Semnificație.** Traseul sculei pentru operație nu mai este actual. Modelul, semifabricatul, scula, work offset-ul sau setările proprii ale operației s-au modificat după generare. Pagina operației arată aceeași stare ca `Stale`, împreună cu motivul.

**Remediere.** Selectați operația și faceți clic pe **Generate**. Pentru a găsi toate operațiile învechite, căutați `Stale` pe paginile operațiilor. O sculă cu același nume încărcată dintr-un fișier de bibliotecă de scule face și ea învechite operațiile care o folosesc: regenerați-le.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Semnificație.** Scula cu care a fost construită operația a fost ștearsă, nu mai este o sculă sau nu poate executa așchierea pentru acest tip de operație (mesajul numește ce îi trebuie operației). Regenerarea nu ar ajuta, deci post-procesorul este blocat, iar mesajul indică numele.

**Remediere.** Deschideți operația, alegeți o sculă potrivită în fila Geometry (sau adăugați din nou scula) și faceți din nou clic pe **Generate**.

### `<operation>: tool <n> is not in the library`

**Semnificație.** Numărul sculei din operație nu există în biblioteca de scule a documentului.

**Remediere.** Adăugați scula sau alegeți alta pentru operație, apoi regenerați.

### `post blocked - <operation>: <n> warning(s): ...`

**Semnificație.** Verificările proprii ale operației au găsit ceva nesigur în traseul sculei. Mișcările semnalate sunt marcate în fereastra de vizualizare. Rândurile de mai jos explică avertismentele frecvente.

**Remediere.** Citiți avertismentele, corectați setarea sau geometria pe care o numește fiecare și regenerați.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Semnificație.** Simularea întregului program a găsit material îndepărtat din piesă, într-un număr de celule ale grilei, cu cea mai mare adâncime și locul acesteia.

**Cauze.** Un adaos lăsat pe semifabricat prea mic sau negativ; o sculă prea mare pentru un colț; semifabricatul sau modelul poziționate greșit unul față de celălalt; traseul unei operații anterioare care pătrunde prin așchiere în suprafața de finisare.

**Remediere.**
1. Rulați **Simulate** și **Deviate** pentru a vedea unde.
2. Corectați operația care face așchierea acolo (verificați adaosul pe care îl lasă pe semifabricat, scula și adâncimile) și regenerați-o.
3. Rulați din nou post-procesorul.

### `stock sim did not judge this program: ...`

**Semnificație.** Simularea semifabricatului nu a putut verifica programul, deci CamCraft nu poate spune că este sigur. Când nici altă verificare nu acoperă operațiile, post-procesorul refuză programul în loc să îl lase să treacă neevaluat.

**Remediere.** Citiți motivul de după două puncte. Motivele tipice sunt lipsa semifabricatului (vedeți rubrica `no stock yet` de mai jos) sau o operație fără un rezultat actual: setați semifabricatul, regenerați operațiile numite și rulați din nou post-procesorul.

### `<operation> carries no generator-time verify verdict`

**Semnificație.** Traseul sculei pentru operație a fost generat fără verificarea de siguranță care rulează la generare, deci nimic nu l-a evaluat.

**Remediere.** Regenerați operația.

## Operațiile devin învechite după o actualizare

O versiune nouă poate corecta un defect într-un generator de trasee. Când o astfel de corecție modifică traseul, fiecare traseu memorat într-un proiect salvat înainte de corecție apare o singură dată ca învechit. Generați din nou operațiile respective înainte de a rula post-procesorul. Astfel, o mișcare veche greșită nu mai poate trece niciodată neobservată prin post-procesor.

## Avertismente de verificare (coliziuni)

Acestea apar pe pagina operației și în fereastra de vizualizare și blochează post-procesorul.

### `shank/holder at move <n> collides with the uncut stock` (sau `... the part or an island`)

**Semnificație.** Coada sculei sau portscula pătrunde în material la mișcarea respectivă: scula este prea scurtă pentru adâncime sau portscula este prea lată pentru spațiul disponibil.

**Remediere.** Folosiți o sculă mai lungă sau o scoateți mai mult din portsculă (**Tools**, portscula și lungimea sculei), folosiți o portsculă mai zveltă sau un pas de adâncime mai mic, apoi regenerați.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Semnificație.** Portscula se apropie de piesă sau de semifabricatul neprelucrat la mai puțin decât distanța de siguranță stabilită pentru ea.

**Remediere.** La fel ca mai sus: scoateți scula mai mult din portsculă sau folosiți o portsculă mai mică.

Simularea NC a unui program extern (un program pe care CamCraft nu l-a generat) citește și ea scula așa cum este montată: lungimea ei în consolă, gâtul desenat și corpul portsculei, evaluate față de piesă, nu un simplu cilindru. Astfel, un guler al portsculei care lovește piesa într-un asemenea program este raportat ca o constatare de corp a simulării și nu trece în tăcere drept verificat.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Semnificație.** O mișcare rapidă ar trece prin semifabricat în loc să treacă pe deasupra lui. Mișcarea este sub planul de înălțime de lucru sigură sau este în acest plan, iar planul însuși se află în interiorul semifabricatului. În al doilea caz, operația poartă și nota `Clearance in stock: ...` cu înălțimile.

**Remediere.** Ridicați înălțimea de lucru sigură în fila Heights a operației până la partea de sus a semifabricatului sau mai sus și regenerați. Coborârea feței semifabricatului prin frezare plană într-o operație anterioară nu corectează un plan de înălțime de lucru sigură aflat în interiorul semifabricatului: prima mișcare a operației trebuie totuși să treacă pe deasupra semifabricatului așa cum era la început (vedeți mai jos rubrica despre prima mișcare rapidă).

Simularea NC a unui program postat sau extern efectuează așchierea semifabricatului în ordinea programului și evaluează fiecare deplasare rapidă în raport cu semifabricatul rămas după deplasările anterioare, astfel încât și acolo este găsită o deplasare rapidă în semifabricat care nu a fost încă prelucrat prin așchiere. O deplasare rapidă la care verificarea nu a putut ajunge în limita bugetului său apare ca "rapid move <n> was not judged (station budget spent)". Aceasta nu înseamnă că verificarea a fost trecută.

### `tool meets the part on rapid move <n>`

**Semnificație.** Scula, coada sau portscula ei atinge piesa finită într-o deplasare rapidă. Deplasarea poate fi o ridicare sau o coborâre, nu doar o traversare. Acesta nu este mesajul despre semifabricat de mai sus: planul înălțimii de lucru sigure poate fi corect. Diagnosticul afișează deplasările rapide prin piesă într-un grup separat de deplasările rapide prin semifabricat, fiecare cu numărul deplasării. MCP `verify` raportează tipul `rapid_in_part`. Constatarea blochează post-procesarea.

**Remediere.** Selectați în viewport deplasarea indicată. Îndepărtați intrarea sau legătura de piesă, măriți înălțimea de retragere sau înălțimea de lucru sigură ori folosiți un ansamblu de sculă mai scurt sau mai subțire. Apoi regenerați.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Semnificație.** După o schimbare de sculă, mașina nu știe unde se află scula deasupra mesei mașinii. Mai întâi urcă sau coboară la înălțimea de lucru sigură, apoi se deplasează la această înălțime până la începutul operației. Această deplasare poate trece peste orice parte a semifabricatului sau peste orice dispozitiv de prindere. (Post-procesorul Haas urcă în schimb la înălțimea sigură a mașinii atunci când fișierul mașinii declară una și coboară la începutul operației. Verificarea este aceeași.) Aici, înălțimea de lucru sigură `Z<h>` este mai mică decât partea de sus a semifabricatului sau a unui dispozitiv de prindere (`Z<t>`), astfel încât deplasarea ar putea intra în acesta. Verificarea ia în calcul întregul semifabricat așa cum era la început și fiecare dispozitiv de prindere din prindere, oriunde s-ar afla, deoarece locul din care vine scula nu este cunoscut. La o operație înclinată (3+2), înălțimile se măsoară de-a lungul sculei înclinate, de la originea planului înclinat.

**Remediere.** Măriți înălțimea de lucru sigură din fila Heights a operației peste `Z<t>` și regenerați. Acest lucru este valabil și pentru o operație într-un buzunar în care o operație anterioară a realizat deja așchierea: înălțimea sa de lucru sigură trebuie totuși să treacă peste partea de sus a semifabricatului așa cum era la început și peste partea de sus a fiecărui dispozitiv de prindere.

Post-procesarea și **Verify** reiau această verificare față de dispozitivele de prindere și de semifabricat așa cum sunt acum, fără regenerare. Un dispozitiv de prindere pe care îl adăugați sau îl înălțați după Generate este detectat la post-procesare, iar un dispozitiv de prindere pe care îl mutați în afara primei deplasări nu mai reține post-procesarea. Atunci când această nouă verificare nu se poate termina sau nu poate evalua masa mașinii, verdictele ultimei comenzi Generate rămân valabile, iar linia de post-procesare spune acest lucru. Pagina operației afișează verdictul ultimei comenzi Generate până când operația este generată din nou.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Semnificație.** Aceeași verificare ca în secțiunea de mai sus, la o operație înclinată (3+2). Înălțimile se măsoară de-a lungul sculei înclinate. `<h>` este înălțimea de lucru sigură așa cum o stabilește operația, iar `<t>` este cel mai înalt colț al semifabricatului sau al unui dispozitiv de prindere, măsurat în același mod. Cel mai înalt colț se află pe partea pe care înclinarea o ridică, astfel încât poate fi mai sus decât partea de sus a semifabricatului atunci când semifabricatul nu este înclinat.

**Remediere.** Măriți înălțimea de lucru sigură din fila Heights a operației cu cel puțin `<d>` mm și regenerați.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Semnificație.** Scula, portscula sau o deplasare rapidă lovește o menghină, o bridă sau un alt dispozitiv de prindere din prindere. Verificarea folosește scula așa cum este montată: lungimea în consolă, gâtul desenat și corpul portsculei. Simularea NC a unui program postat evaluează aceeași formă montată în raport cu dispozitivele de prindere.

**Remediere.** Mutați sau redimensionați dispozitivul de prindere pe pagina Fixtures a prinderii ori modificați operația astfel încât să îl evite (o sculă mai lungă, o altă apropiere) și regenerați.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Semnificație.** Prinderea are elemente de prindere a piesei, iar verificarea dispozitivelor de prindere a rulat fără carcasa arborelui principal, deoarece fișierul mașinii nu declară nicio dimensiune pentru aceasta (sau nu este montată nicio mașină: linia spune atunci "no machine is mounted" (nu este montată nicio mașină)). Scula, coada și portscula au fost verificate. CamCraft nu presupune niciodată o dimensiune a carcasei. Atât raportul de verificare, cât și simularea NC afișează această linie. Este o linie "not judged" (neevaluat), nu o verificare trecută.

**Remediere.** Declarați diametrul și lungimea corpului arborelui principal la capul mașinii (`body_diameter` și `body_length` în fișierul `.mch`) sau montați o mașină care le declară și verificați din nou. Până atunci, verificați la mașină distanța liberă dintre carcasa arborelui principal și elementele de prindere a piesei.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Semnificație.** Prinderea are elemente de prindere a piesei, iar fișierul mașinii declară doar nasul arborelui principal (`body_nose_only: true`). Verificarea dispozitivelor de prindere a evaluat scula, coada, portscula și nasul, dar nu și capul mai lat al arborelui principal de deasupra nasului. Fișierele Tormach PCNC 770 și PCNC 1100 produc această linie: Tormach publică dimensiunea nasului, dar nu și forma completă a capului. Este o linie "not judged" (neevaluat), nu o verificare trecută.

**Remediere.** Verificați la mașină distanța liberă dintre capul arborelui principal și elementele înalte de prindere a piesei. Dacă cunoașteți forma capului mașinii dumneavoastră, declarați în propria copie a fișierului mașinii un corp care o cuprinde și eliminați `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Semnificație.** Verificatorul Envelope a verificat față de corpul solid al modelului, pentru a detecta pătrunderi nedorite în material, deplasările de așchiere în linie dreaptă, cu scula neînclinată, ale frezei-deget cu capăt plat sau ale frezei toroidale (deplasările în arc sau înclinate sunt respinse preventiv ca pătrunderi nedorite), dar nu a măsurat semifabricatul rămas pentru aceste freze. Îl măsoară pentru o operație de finisare 3D Finish Waterline la adâncimea de așchiere (Stepdown) declarată; și acolo vedeți totuși acest avertisment atunci când modelul are mai multe fețe ale suprafeței decât eșantionează verificarea sau o față a suprafeței orientată în jos în interiorul nivelurilor. MCP `verify` raportează aceasta ca tipul `rest_unjudged`.

**Remediere.** Deoarece semifabricatul rămas nemăsurat nu este niciodată considerat zero, acest avertisment reține post-procesarea. Folosiți o freză sferică pentru operațiile de finisare Envelope sau verificați modul operației și tipul sculei înainte de post-procesare.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Semnificație.** O operație de finisare 3D Finish Waterline cu o freză-deget cu capăt plat sau cu o freză toroidală lasă semifabricat la care freza nu are capacitatea de a ajunge: poziționată astfel încât să atingă modelul acolo, ar produce o tăietură într-o față a suprafeței învecinată. Cauza obișnuită este un colț interior cu o rază mai mică decât cea a sculei. Numărul este cel mai mare rest de semifabricat, măsurat din așchierile acestei operații. MCP `verify` raportează aceasta ca tipul `rest_unformed`.

**Remediere.** Avertismentul reține post-procesarea, chiar și atunci când o operație ulterioară ar prelucra colțul. Folosiți o sculă a cărei rază nu este mai mare decât raza colțului.

## Limitele mașinii

### `machine <name>: <n> limit problem(s): ...`

**Semnificație.** Programul cere mai mult decât declară mașina montată că poate face. Fiecare problemă este numită. Două pe care le veți vedea des:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (sau `below`): turația arborelui principal este în afara domeniului mașinii.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: o deplasare trece dincolo de capătul unei axe.

**Cauze.** Programul este într-adevăr în afara domeniului mașinii sau numărul din fișierul mașinii este greșit.

**Remediere.**
1. Pentru rpm, modificați turația arborelui principal a operației (sau a sculei).
2. Pentru o cursă, mutați work offset-ul sau piesa astfel încât deplasarea să rămână în limitele cursei ori alegeți altă mașină.
3. Dacă numărul din fișierul mașinii este greșit, corectați-l în editorul de mașini după manualul mașinii.

## Semifabricat, prinderi și dispozitive de prindere

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Semnificație.** Operația are nevoie de un semifabricat pentru calcul, iar prinderea nu are niciunul.

**Remediere.** Accesați Setup > Stock și definiți semifabricatul (consultați [Prinderi](@/guide/set-up/setups.md)), apoi generați din nou. Dialogul menghinei spune același lucru cu alte cuvinte: o menghină strânge semifabricatul, nu modelul importat.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Semnificație.** Menghina și semifabricatul se suprapun, astfel încât menghina nu poate fi amplasată.

**Remediere.** Îndepărtați menghina de semifabricat (sau corectați dimensiunea ori poziția semifabricatului pe pagina Stock) și amplasați-o din nou.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Semnificație.** O operație 2D Pocket (buzunar), 2D Adaptive sau 2D Offset cu sursa semifabricat, în jurul materialului păstrat al piesei, nu poate plasa freza nicăieri în fâșia de semifabricat după aplicarea setărilor de zonă și a adaosului de semifabricat de lăsat. La o bandă dreptunghiulară între semifabricat și piesă, mesajul include `(minimum side width <w>)`; la benzile curbe, concave sau cu mai multe insule, această lățime este omisă. Toate lungimile sunt în unitățile documentului.

**Remediere.** Folosiți o sculă mai mică, măriți marginea de semifabricat în Setup > Stock, reduceți adaosul de semifabricat de lăsat sau, în schimb, prelucrați prin așchiere exteriorul piesei cu o operație de contur **2D Contour**.

## Instrumente

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Semnificație.** O sculă de strung nu are o orientare a plăcuței din carburi metalice, astfel încât CamCraft nu poate stabili care colț este palpat pentru corecție.

**Remediere.** Deschideți scula în editorul de scule și setați orientarea ei de strung la numărul de la 1 la 9 care corespunde plăcuței din carburi metalice.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Semnificație.** Portscula pe care ați desenat-o, ați importat-o sau ați ales-o din bibliotecă nu a fost acceptată. Urmează motivul. Pentru o portsculă din bibliotecă, acesta poate fi `a Ø<d> mm shank does not fit - the holder takes <sizes>` sau `there is no holder '<name>' in the holder library`; pentru un corp de sculă, `the tool body reaches into the flutes`.

**Remediere.** Alegeți o portsculă care acceptă coada sculei sau corectați profilul astfel încât să înceapă la capătul cozii și aplicați-l din nou. Scula își păstrează cilindrul portsculei până când un profil este acceptat.

## Programul nu este scris

### `cannot write <path>: <reason>`

**Semnificație.** Programul NC nu a putut fi salvat în locul ales. Nu s-a postat nimic.

**Cauze.** Folderul nu există sau este doar pentru citire, fișierul este deschis în alt program sau discul este plin.

**Remediere.** Închideți fișierul în celălalt program, alegeți un folder în care puteți scrie și rulați din nou post-procesorul.

### `<operation>: no post resolved for its setup`

**Semnificație.** Prinderea operației nu are post-procesor.

**Remediere.** Deschideți pagina Post a prinderii și alegeți un post-procesor integrat sau încărcați un script de post-procesor `.cps` cu **Load post (.cps)**.

## Importul unui model

### `file is empty`

**Semnificație.** Fișierul ales nu are conținut.

**Remediere.** Exportați din nou modelul din programul CAD și importați fișierul nou.

### `corrupt STL: <reason>` (de asemenea `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Semnificație.** Fișierul nu a putut fi citit în formatul pe care îl indică extensia sa. Motivul de după două puncte arată unde a apărut eroarea. Nu s-a importat nimic.

**Cauze.** Un fișier trunchiat de o copiere sau descărcare eșuată; un fișier redenumit cu altă extensie; un export care a scris altceva decât un model.

**Remediere.** Exportați din nou din programul CAD și verificați că fișierul se deschide acolo.

### `STEP model not meshed: <reason>`

**Semnificație.** Fișierul STEP a fost citit, dar CamCraft nu a putut genera pentru un corp un caroiaj care să se încadreze în toleranța de import. Motivul numește corpul și ce a oprit generarea caroiajului. Nu s-a importat nimic: un caroiaj care nu respectă toleranța nu este folosit niciodată pentru o traiectorie de sculă.

**Cauze.** Cel mai adesea este o limită a generatorului de caroiaj, nu un defect al fișierului. De exemplu, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` arată că generatorul de caroiaj a încetat să rafineze fața suprafeței 0 când triunghiurile acesteia erau încă la 0.27 mm de suprafață, iar importul necesită 0.005 mm. Alte motive numesc un corp prea mare pentru toleranță sau un caroiaj care nu se închide.

**Remediere.** Pentru o față a suprafeței sau o muchie care a fost `capped`, exportați din nou suprafața sau curba respectivă într-o formă mai simplă (de exemplu ca B-spline de gradul 3) sau importați un STL al piesei. Pentru celelalte motive, exportați din nou modelul sau importați un STL.

### Subdivizarea curbei STEP refuzată

**Semnificație.** O muchie sau o curbă de baleiere este discontinuă, produce puncte cu valori infinite sau nedefinite ori depășește limita stabilită de evaluări. Mesajul numește muchia și învelișul sau fața suprafeței de baleiere. CamCraft oprește importul respectiv în loc să consume un timp nelimitat cu subdivizarea.

**Remediere.** Reparați sau exportați din nou geometria sursă. Un nod B-spline de îmbinare poate fi valid; un salt real nu poate fi făcut sigur printr-o toleranță largă.

Un înveliș care listează aceeași față a suprafeței de mai multe ori este refuzat la citirea învelișului, înainte de generarea caroiajului pentru vreo față a suprafeței. Mesajul numește fața suprafeței, de exemplu "face #53 is used twice". Corectați modelul sursă; nu măriți o toleranță ca să treceți peste această problemă.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Semnificație.** O notă, nu un refuz. Un model de suprafață (o foaie, nu un corp solid închis) are două fețe ale suprafeței ale căror muchii deschise merg una lângă alta, dar nu sunt unite: o fisură în interiorul foii. Nota numește o singură dată fiecare pereche de fețe ale suprafeței (primele opt, apoi "and N more") și cel mai lat interstițiu. Foaia este importată ca înainte. O foaie foarte mare primește în schimb mesajul "the free edges of the sheet were not checked for gaps between its faces".

**Remediere.** Dacă fisura contează pentru traiectoria sculei, coaseți sau uniți fețele respective ale suprafeței în programul CAD și importați din nou fișierul.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Semnificație.** Pentru un corp solid nu s-a putut genera un caroiaj închis, iar CamCraft nu a putut numi fețele suprafeței care rămân deschise. Refuză importul în loc să furnizeze un model cu o gaură pe care niciun mesaj nu o indică.

**Remediere.** Reparați sau exportați din nou corpul solid în programul CAD.

### Import STEP refuzat din cauza unui vârf aflat în afara muchiilor sale

**Semnificație.** După reparare, corpul solid are încă un interstițiu la capete mai mare decât limita de import. Limita este de 0.001 mm când fișierul nu declară nicio toleranță; un fișier care declară una primește acea toleranță, în intervalul de la 0.001 la 0.01 mm. Mesajul de refuz indică limita folosită și dă interstițiul și coordonatele, în milimetri, ale vârfului cu cel mai mare interstițiu, de exemplu `vertex (40.000000, 40.000000, 60.500000) mm`, astfel încât să îl puteți găsi în programul CAD.

**Remediere.** Reparați sau exportați din nou modelul la acel vârf.

Unele fișiere se citesc cu mai puține probleme decât înainte. Un corp solid nu mai este refuzat când nucleul termină o curbă construită pe o față a suprafeței la o distanță cât o eroare de rotunjire de muchia acesteia (o muchie eliptică Fusion pe o rază la colț). Pentru un fișier ale cărui muchii curbe nu se află pe suprafețele lor și care declară o toleranță, caroiajul poate fi generat încă o dată cu o toleranță mai largă decât cea cerută, în măsura permisă de interstițiile dintre muchii. Modelul respectiv are fidelitate redusă, iar verificările îl tratează ca atare; un fișier pentru care nici atunci nu se poate genera caroiajul este refuzat, iar mesajul numește toleranța cerută. Anularea citirii unui STEP oprește acum și construirea curbelor pentru o față a suprafeței cu multe muchii.

### modelul '<model>' a fost `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Semnificație.** Modelul s-a încărcat pentru inspecție, dar un înveliș STEP închis are pereți lipsă după generarea caroiajului. Pagina modelului și starea importului numesc gaura. Fiecare operație pe model este refuzată la post-procesare, deoarece nicio verificare a pătrunderii sculei în piesă față de acesta nu este de încredere.

**Remediere.** Exportați din nou modelul sau importați un STL fără defecte. O limită de fațete mai mare rezolvă suprafețele grosiere, nu acești pereți lipsă. Importurile pentru corpul sculei și pentru dispozitivul de prindere refuză în continuare asemenea învelișuri, în loc să le încarce incomplet.

### `unsupported file type: <ext>`

**Semnificație.** CamCraft citește fișiere STEP, STL și OBJ; această extensie nu este niciuna dintre ele.

**Remediere.** Exportați modelul ca STEP (cel mai bine, păstrează suprafețele exacte), STL sau OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Semnificație.** Fișierele IGES (`.iges`, `.igs`) și fișierele CAD native (de exemplu `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) sunt refuzate cu un mesaj care le numește: CamCraft nu are un cititor pentru ele. Aplicația desktop are un rând **cadmpeg program** în **Settings > Tools and import** pentru un convertor din fișiere native în STEP, dar deocamdată niciun format nativ nu este convertit prin intermediul lui. În versiunea pentru browser, aceleași fișiere sunt refuzate înainte de începerea importului.

**Remediere.** Exportați din nou modelul din programul CAD ca STEP.

### `model exceeds the import limit`

**Semnificație.** Modelul are mai multe fațete decât poate conține un import.

**Remediere.** Exportați un caroiaj mai grosier sau un fișier STEP (acesta este triangulat la import în limita de fațete).

### `imported mesh contains non-finite coordinates`

**Semnificație.** Fișierul conține o coordonată care nu este un număr, așa că modelul nu este de încredere.

**Remediere.** Reparați sau exportați din nou modelul în programul CAD.

### `the STEP file states no length unit`

**Semnificație.** Fișierul STEP nu are o unitate de lungime în contextele sale de unități. CamCraft nu citește modelul într-o unitate ghicită, deoarece o presupunere greșită face piesa de 25.4 ori prea mare sau prea mică.

**Remediere.** În aplicația desktop, alegeți unitatea în întrebarea **Length unit** pe care o afișează importul. Un script sau un client MCP importă din nou fișierul cu `units` setat la `"mm"` sau `"in"`. Pentru o portsculă sau un dispozitiv de prindere, exportați din nou fișierul cu unitatea declarată. CamCraft nu păstrează răspunsul: următorul import al fișierului, inclusiv importul care urmează unei modificări a unui fișier legat, întreabă din nou.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Semnificație.** Un fișier STEP declară mai mult de o unitate de lungime, iar acestea nu concordă. CamCraft îl refuză în loc să ghicească scara piesei.

**Remediere.** Exportați din nou fișierul STEP cu o singură unitate de lungime. Un fișier în inci care ajunge de 25.4 ori prea mic sau prea mare a fost exportat fără o unitate declarată: verificați dimensiunea în pagina modelului și exportați din nou în milimetri.

### Un caroiaj de prelucrare este refuzat sau regenerat

Un caroiaj de prelucrare este suprafața pe care o citesc verificările de pătrundere a sculei în piesă. Dacă abaterea sa măsurată față de model depășește toleranța cerută, CamCraft îl regenerează o singură dată cu jumătate din coardă, păstrând fiecare verificare de acceptare, și înregistrează coarda mai fină în raportul caroiajului. Abaterea pe fețele suprafeței de tip spline și de revoluție se măsoară prin proiecție ortogonală, iar limita acoperă suprafața dintre punctele de eșantionare, nu doar punctele de eșantionare. Un caroiaj a cărui limită depășește încă toleranța este refuzat, iar mesajul îl numește. Exportați din nou un model cu fețe ale suprafeței mai simple sau acceptați o toleranță mai largă numai dacă piesa o permite.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Semnificație.** Modelul STEP a fost triangulat mai grosier decât la plafonul obișnuit, pentru a se încadra în limita de fațete, iar pagina modelului indică acest lucru.

**Remediere.** Dacă aveți nevoie de verificări mai stricte, măriți **STEP facet budget** în pagina modelului și importați din nou. Când o față a suprafeței a atins plafonul de evaluări la rafinare sau când o față a suprafeței curbă nu a putut fi măsurată, o limită de fațete mai mare nu ajută: exportați din nou modelul sau importați un STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Semnificație.** Verificările de siguranță ale operației necesită un model mai fin decât cel importat, așa că post-procesarea este blocată, în loc ca operația să treacă neverificată. O formă înrudită se termină cu `imported too coarsely to verify; re-import with a larger STEP facet budget`. Alte două forme își numesc cauza: `imported too coarsely to verify because a face hit the refinement evaluation cap` și `imported too coarsely to verify because a curved face could not be measured`. Cauza este păstrată împreună cu modelul prin modificări, anulare și în fișierul proiectului.

**Remediere.** Faceți ce spune mesajul. Pentru forma generală, importați din nou modelul cu un **STEP facet budget** mai mare, apoi regenerați. Pentru plafonul de evaluări sau pentru o față a suprafeței curbă nemăsurată, o limită de fațete mai mare nu ajută: exportați din nou modelul din programul CAD sau importați un STL, apoi regenerați.

## Strunjire

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Semnificație.** O operație de strunjire a primit o sculă care nu este o plăcuță de strunjire. Aceeași formulare începe mesajul pentru Profile Rough, Profile Finish, Chamfering, Taper Turning și Multi-Pass Turning.

**Remediere.** Alegeți o plăcuță de strunjire în fila Geometry a operației.

### `the part's axis of revolution is not the lathe spindle: ...`

**Semnificație.** Piesa este înclinată sau este decalată față de linia de centru a arborelui principal, așa că, strunjită conform programului generat de post, tăietura ar rezulta cu conicitate sau excentrică. Mesajul indică înclinarea și offsetul.

**Remediere.** Aliniați axa piesei cu axa Z globală și mutați work offset pe arborele principal, așa cum indică mesajul, apoi regenerați.

### `a Plasma Profile operation cannot be posted through a lathe post` (și pentru palpator)

**Semnificație.** Un post-procesor de strung rotește piesa de prelucrat la turația sculei; o operație care nu este de strunjire ar fi scrisă greșit. Un mesaj care începe cu `a <kind> operation would be posted on the work spindle` reprezintă același refuz pentru o operație de frezare.

**Remediere.** Generați programul pentru această operație cu post-procesorul mașinii ei, executați așchierea cu scule antrenate pe axa C dacă mașina are această posibilitate sau suprimați operația.

## Plasmă

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Semnificație.** Scula operației nu este un pistolet.

**Remediere.** Alegeți o sculă de tip pistolet; diametrul ei este lățimea tăieturii.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Semnificație.** O operație cu plasmă nu are traseu de sculă, așa că verificările ordinii tăieturilor și ale lățimii tăieturii nu au avut ce să evalueze.

**Remediere.** Selectați operația, faceți clic pe **Generate**, apoi rulați din nou post-procesorul.

### `the 3D stock sim does not run for plasma`

**Semnificație.** Nu este o eroare: raportul spune că un pistolet este evaluat după regulile pentru plasmă (ordinea tăieturilor, traversarea tăieturii și altele asemenea), nu prin simularea 3D a semifabricatului.

**Remediere.** Niciuna; dacă regulile pentru plasmă refuză programul, post-procesorul numește problema.

## Raportați o problemă sau solicitați o funcție

Deschideți **Report an issue** de pe bara de stare, lângă **Debug info**. Introduceți un titlu scurt, apoi alegeți **Report a bug** sau **Request a feature**. CamCraft deschide în browser o sesizare GitHub (issue) completată în prealabil. Titlul, informațiile de diagnosticare și eticheta de eroare sau de îmbunătățire sunt completate. Adăugați ce s-a întâmplat și pașii care reproduc problema, apoi trimiteți sesizarea în GitHub. Deschiderea browserului nu o trimite în locul dumneavoastră.

Același buton solicită o captură de ecran a întregii ferestre a aplicației și o copiază în clipboard. Lipiți imaginea în descrierea sesizării GitHub. Linia de stare confirmă copierea sau anunță că nu a sosit nicio captură de ecran. Verificați mai întâi sesizările deschise, pentru a evita un duplicat. Dacă CamCraft nu poate citi înapoi imaginea ferestrei, linia de stare anunță acest lucru și nu rămâne la mesajul de copiere. Raportul text complet este păstrat.

## Setările de conectare pentru AI Chat

Deschideți **AI Chat** din **View > Panels**. Alegeți un **Provider** și un **Model**. Versiunile desktop acceptă Anthropic, OpenAI (modelele ChatGPT), Gemini și Ollama. Toate presetările locale ale panoului folosesc Ollama. Panoul nu are un câmp pentru endpoint. Pentru alte medii de rulare și agenți externi, consultați [ghidul AI](../../automate/ai/). Cheile pentru cloud sunt preluate mai întâi din `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` sau `GEMINI_API_KEY`, apoi din depozitul de chei al sistemului de operare. Folosiți **Set API key...** în panou pentru a salva o cheie în depozitul de chei al sistemului de operare; cheile nu sunt salvate în proiect sau în preferințe.

**Offline only** (în **Settings > AI**) este reținut între rulări și permite numai endpointuri loopback de pe acest computer. Dezactivați-l pentru a folosi un furnizor din cloud. Un endpoint HTTP necriptat care nu este local este refuzat. Aceasta este o scurtă indicație despre conectare; consultați [ghidul AI](../../automate/ai/) pentru pașii compleți de configurare.

## Neacoperit încă

Refuzurile pentru EDM cu sârmă și pentru EDM cu electrod masiv nu se află încă pe această pagină. Dacă întâlniți un mesaj care nu este aici, [raportați-l](https://github.com/NeoTech/Camcraft/issues) împreună cu textul lui și, dacă puteți, cu fișierul de proiect.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
