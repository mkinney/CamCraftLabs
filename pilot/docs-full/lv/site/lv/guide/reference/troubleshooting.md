+++
title = "Problēmu novēršana"
description = "Atrodiet redzamo ziņojumu, uzziniet, ko tas nozīmē un kā problēmu novērst."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Šī lapa ir sakārtota pēc tā, ko redzat. Atrodiet ziņojumu (vai tā sākumu; daļas leņķiekavās tiek aizpildītas ar jūsu operāciju, instrumentu vai skaitļiem), izlasiet, ko tas nozīmē, un pēc tam izpildiet risinājumu. Par atteikumu pamatā esošajiem noteikumiem skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

## Lietotne neatver logu

### `no GPU adapter could render to this window`

**Nozīme.** CamCraft zīmē ar grafikas karti, un neviens no izmēģinātajiem adapteriem nevarēja izvadīt attēlu logā. Ziņojumā tālāk ir uzskaitīts, kas tika izmēģināts un kas izlaists.

**Cēloņi.** Novecojis vai neesošs grafikas draiveris; attālā darbvirsma vai virtuālā mašīna bez GPU; draiveris, kas darbojas tikai ar vienu grafikas aizmugursistēmu.

**Risinājums.**
1. Atjauniniet grafikas draiveri un palaidiet lietotni vēlreiz.
2. Izvēlieties aizmugursistēmu (backend): palaidiet CamCraft ar `--gpu-backend dx12`, `metal`, `vulkan` vai `gl` vai iestatiet vides mainīgajam `CAMCRAFT_GPU_BACKEND` vienu no tām. Karodziņam ir priekšroka pār mainīgo.
3. Ja tiek izmantota nepareizā karte, nosauciet vajadzīgo ar `--gpu <part of its name>` (vai `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Nozīme.** Jūsu pieprasītā aizmugursistēma nav viena no četrām. CamCraft to noraida, ziņojumā nosaucot, nevis klusi izvēlas citu.

**Risinājums.** Izlabojiet pareizrakstību parametrā `--gpu-backend` vai mainīgajā `CAMCRAFT_GPU_BACKEND`. Karodziņš bez vērtības (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) tiek noraidīts tāpat: norādiet tam vērtību.

## Atverot CamCraft, darbvirsma sastingst vai restartējas (Linux, divi GPU)

**Nozīme.** Jums ir vairāk nekā viena grafikas karte, un CamCraft zīmēja savu logu ar diskrēto karti, kurai nav pieslēgts neviens monitors, bet jūsu monitori ir pieslēgti otrai kartei (bieži vien tai, kas iebūvēta procesorā). Dažas Wayland darbvirsmas nespēj pārņemt attēlu no kartes, kas nevada nevienu monitoru. Tas tika novērots ar KDE Plasma 6.8 un Intel Arc karti galddatorā: darbvirsma reģistrē žurnālā `Vulkan device lost` un var avarēt, aizverot visus atvērtos logus. Arī citas programmas uz tās pašas kartes rīkojas tāpat, piemēram, `vkcube`, tāpēc cēlonis ir darbvirsma un grafikas draiveris, nevis CamCraft.

Žurnālā (`camcraft.log`) ir norādīts, kura karte tika izmantota. Ja bija pieejama otra karte, tajā ir arī rinda, kas sākas ar `gpu: drawing on the discrete`.

**Risinājums.** Izvēlieties karti, kurai ir pieslēgti jūsu monitori:
1. Palaidiet CamCraft ar `--gpu <part of its name>`, piemēram, `--gpu "UHD Graphics 630"`, vai iestatiet `CAMCRAFT_GPU` uz to pašu tekstu. Nosaukumi ir atrodami žurnāla rindās `gpu: seen`.
2. Vai arī palaidiet to caur X11, nevis Wayland, tādējādi saglabājot diskrētās kartes izmantošanu: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU skaitļošana pāriet uz CPU

Žurnālā var parādīties `uncaptured GPU error` vai `GPU compute device lost`. Pēc tam koplietotā skaitļošanas ierīce paliek atspējota līdz procesa beigām. CamCraft saglabā pirmās kļūmes iemeslu, vienu reizi ieraksta to žurnālā un turpmākajiem sagataves griešanas aprēķiniem izmanto CPU ceļu. Tas neveido atkārtoti no jauna kļūmīgo skaitļošanas ierīci.

Lai sāktu ar atspējotu skaitļošanu, pirms CamCraft palaišanas iestatiet `CAMCRAFT_GPU_COMPUTE=off`. Tas neizvēlas adapteri, kas zīmē logu. Skaitļošanas pāreja uz CPU nenovērš katru grafikas draivera kļūmi: ja logu nevar attēlot, izmantojiet iepriekš aprakstītos loga problēmu novēršanas soļus. Pāreja uz CPU neapiet verifikāciju un neapliecina darbgalda drošību.

## Postprocesēšana

Visi šie ziņojumi parādās logā **Post refused**; failā nekas netika ierakstīts.

### `no operations to post`

**Nozīme.** Dokumentā nav nevienas operācijas, ko ierakstīt.

**Risinājums.** Pievienojiet operāciju, pēc tam ģenerējiet to un vēlreiz palaidiet postprocesoru.

### `no operations to post: every operation is suppressed`

**Nozīme.** Operācijas ir, taču visas ir izslēgtas, tāpēc programma būtu tukša.

**Risinājums.** Atkal ieslēdziet operācijas, kurām jābūt programmā.

### `<operation>: no toolpath yet - generate it first`

**Nozīme.** Operācija nekad nav ģenerēta, tāpēc postprocesoram nav ko apstrādāt.

**Risinājums.** Atlasiet operāciju un noklikšķiniet uz **Generate**, pēc tam vēlreiz palaidiet postprocesoru.

### `<operation>: inputs moved since generation - regenerate before posting`

**Nozīme.** Operācijas instrumenta trajektorija ir novecojusi. Pēc tās ģenerēšanas ir mainījies modelis, sagatave, instruments, darba koordinātu sistēmas nulles punkts vai pašas operācijas iestatījumi. Operācijas lapā šis pats stāvoklis ir redzams kā `Stale` kopā ar iemeslu.

**Risinājums.** Atlasiet operāciju un noklikšķiniet uz **Generate**. Lai atrastu visas novecojušās operācijas, operāciju lapās meklējiet `Stale`. Arī tāda paša nosaukuma instruments, kas ielādēts no instrumentu tabulas faila, padara novecojušas operācijas, kuras to izmanto: ģenerējiet tās no jauna.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Nozīme.** Instruments, ar kuru operācija tika izveidota, ir izdzēsts, vairs nav instruments vai nevar veikt šāda veida operāciju (ziņojumā ir nosaukts, kas operācijai nepieciešams). Ģenerēšana no jauna nepalīdzētu, tāpēc postprocesora izvade tiek bloķēta, ziņojumā to nosaucot.

**Risinājums.** Atveriet operāciju, tās cilnē Geometry izvēlieties piemērotu instrumentu (vai pievienojiet instrumentu atkārtoti) un vēlreiz noklikšķiniet uz **Generate**.

### `<operation>: tool <n> is not in the library`

**Nozīme.** Operācijas instrumenta numura nav dokumenta instrumentu tabulā.

**Risinājums.** Pievienojiet instrumentu vai izvēlieties operācijai citu, pēc tam ģenerējiet no jauna.

### `post blocked - <operation>: <n> warning(s): ...`

**Nozīme.** Pašas operācijas pārbaudes tās instrumenta trajektorijā atrada kaut ko nedrošu. Atzīmētās kustības ir iezīmētas skata logā. Tālāk esošās rindas izskaidro biežākos brīdinājumus.

**Risinājums.** Izlasiet brīdinājumus, izlabojiet katrā no tiem nosaukto iestatījumu vai ģeometriju un ģenerējiet no jauna.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Nozīme.** Simulējot visu programmu, konstatēts, ka no detaļas noņemts materiāls noteiktā skaitā režģa šūnu; norādīts lielākais dziļums un vieta.

**Cēloņi.** Pārāk mazs vai negatīvs galapstrādei atstātais materiāls; stūrim pārāk liels instruments; sagatave vai modelis nepareizi novietoti viens pret otru; agrākas operācijas instrumenta trajektorija, kas iegriežas detaļas galapstrādes virsmā.

**Risinājums.**
1. Palaidiet **Simulate** un **Deviate**, lai redzētu, kur tas notiek.
2. Izlabojiet operāciju, kas tur griež (pārbaudiet tās galapstrādei atstāto materiālu, instrumentu un dziļumus), un ģenerējiet to no jauna.
3. Vēlreiz palaidiet postprocesoru.

### `stock sim did not judge this program: ...`

**Nozīme.** Sagataves simulācija nevarēja pārbaudīt programmu, tāpēc CamCraft nevar apgalvot, ka tā ir droša. Ja operācijas neaptver arī neviena cita pārbaude, postprocesora izvade tiek atteikta, nevis izlaista cauri nenovērtēta.

**Risinājums.** Izlasiet iemeslu aiz kola. Tipiski iemesli ir trūkstoša sagatave (skatiet tālāk ierakstu `no stock yet`) vai operācija bez aktuāla rezultāta: iestatiet sagatavi, ģenerējiet no jauna nosauktās operācijas un vēlreiz palaidiet postprocesoru.

### `<operation> carries no generator-time verify verdict`

**Nozīme.** Operācijas instrumenta trajektorija tika ģenerēta bez drošības pārbaudes, ko veic ģenerēšanas laikā, tāpēc neviens to nav novērtējis.

**Risinājums.** Ģenerējiet operāciju no jauna.

## Pēc atjauninājuma operācijas noveco

Jauna versija var novērst kļūdu instrumenta trajektorijas ģeneratorā. Ja šāds labojums maina trajektoriju, katra kešatmiņā esošā trajektorija, ko projekts saglabājis pirms labojuma, vienu reizi tiek rādīta kā novecojusi. Pirms palaižat postprocesoru, ģenerējiet šīs operācijas no jauna. Tad veca, nepareiza kustība nekad nevar nepamanīta nonākt postprocesora izvadē.

## Verify brīdinājumi (sadursmes)

Tie tiek parādīti operācijas lapā un skatlogā un bloķē postprocesora izvadi.

### `shank/holder at move <n> collides with the uncut stock` (vai `... the part or an island`)

**Nozīme.** Šajā kustībā instrumenta kāts vai turētājs iesniedzas materiālā: instruments ir par īsu šim dziļumam vai turētājs ir par platu šai vietai.

**Risinājums.** Izmantojiet garāku instrumentu vai lielāku izvirzījumu no turētāja (**Tools**, instrumenta turētājs un garums), tievāku turētāju vai mazāku pielikšanas dziļumu un ģenerējiet no jauna.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Nozīme.** Turētājs pietuvojas detaļai vai nenogrieztajai sagatavei tuvāk par tam noteikto drošo atstarpi.

**Risinājums.** Tāpat kā iepriekš: lielāks izvirzījums no turētāja vai mazāks turētājs.

Ārējas programmas (programmas, ko CamCraft nav ģenerējis) NC simulācija arī nolasa instrumentu tādu, kāds tas ir uzstādīts: tā izvirzījumu no turētāja, rasēto sašaurinājumu un turētāja ķermeni, kas tiek vērtēti attiecībā pret detaļu, nevis kā vienkāršs cilindrs. Tāpēc, ja šādā programmā turētāja apkakle atsitas pret detaļu, simulācija par to ziņo kā par ķermeņa konstatējumu, un tā netiek klusējot atzīta par izturētu.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Nozīme.** Ātrgaitas kustība ietu caur sagatavi, nevis virs tās. Kustība ir zem drošības plaknes, vai arī tā ir drošības plaknē un pati plakne atrodas sagataves iekšpusē. Otrajā gadījumā operācijai ir arī piezīme `Clearance in stock: ...` ar augstumiem.

**Risinājums.** Operācijas Heights cilnē paceliet drošības augstumu līdz sagataves augšai vai augstāk un ģenerējiet no jauna. Sagataves nofrēzēšana zemāk agrākā operācijā (plakanfrēzēšana) nenovērš to, ka drošības plakne atrodas sagataves iekšpusē: operācijas pirmajai kustībai joprojām jāiet brīvi pāri sagatavei, kāda tā bija sākumā (skatiet tālāk ierakstu par pirmo ātrgaitas kustību).

Postprocesora izvadītas vai ārējas programmas NC simulācija griež sagatavi programmas secībā un katru ātrgaitas kustību vērtē attiecībā pret sagatavi, kādu to atstāj iepriekšējās kustības, tāpēc arī tur tiek atrasta ātrgaitas kustība vēl nenogrieztā sagatavē. Ātrgaitas kustībai, līdz kurai pārbaude sava resursu limita ietvaros netika, tiek rādīts "rapid move <n> was not judged (station budget spent)". Tas nenozīmē, ka pārbaude ir izturēta.

### `tool meets the part on rapid move <n>`

**Nozīme.** Instruments, tā kāts vai turētājs ātrgaitas kustībā pieskaras gatavajai detaļai. Kustība var būt pacelšana vai nolaišana, ne tikai pārvietošanās šķērsām. Šis nav iepriekš minētais ziņojums par sagatavi: drošības plakne var būt pareiza. Diagnostikā ātrgaitas kustības, kas skar detaļu, ir parādītas atsevišķā grupā, nošķirti no ātrgaitas kustībām sagatavē, katra ar savu kustības numuru. MCP `verify` ziņo par veidu `rapid_in_part`. Šis konstatējums bloķē postprocesora izvadi.

**Risinājums.** Skatlogā atlasiet nosaukto kustību. Pārvietojiet ieiešanu vai savienojošo kustību tālāk no detaļas, palieliniet atvirzīšanas vai drošības augstumu vai izmantojiet īsāku vai tievāku instrumenta kopsalikumu. Pēc tam ģenerējiet no jauna.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Nozīme.** Pēc instrumenta maiņas darbgalds nezina, kurā vietā virs galda atrodas instruments. Tas vispirms paceļas vai nolaižas līdz drošības augstumam un pēc tam šajā augstumā pārvietojas uz operācijas sākumu. Šī kustība var iet pāri jebkurai sagataves daļai vai jebkurai palīgierīcei. (Haas postprocesors tā vietā paceļas līdz darbgalda drošajam augstumam, ja darbgalda apraksta failā tāds ir norādīts, un nolaižas operācijas sākumā. Pārbaude ir tāda pati.) Šeit drošības augstums `Z<h>` ir zemāks par sagataves vai palīgierīces augšu (`Z<t>`), tāpēc kustība varētu tajā ietriekties. Pārbaude ņem vērā visu sagatavi, kāda tā bija sākumā, un katru palīgierīci uzstādījumā, lai kur tās atrastos, jo vieta, no kuras instruments nāk, nav zināma. Sagāztā (3+2 apstrāde) operācijā augstumus mēra gar sagāzto instrumentu no sagāztās plaknes sākumpunkta.

**Risinājums.** Operācijas Heights cilnē paceliet drošības augstumu virs `Z<t>` un ģenerējiet no jauna. Tas attiecas arī uz operāciju kabatā, ko jau izgriezusi agrāka operācija: tās drošības augstumam joprojām jābūt virs sagataves augšas, kāda tā bija sākumā, un virs katras palīgierīces augšas.

Postprocesora palaišana un **Verify** veic šo pārbaudi vēlreiz attiecībā pret palīgierīcēm un sagatavi, kādas tās ir pašlaik, bez atkārtotas ģenerēšanas. Palīgierīce, kuru pievienojat vai paceļat pēc Generate, tiek konstatēta postprocesora palaišanas laikā, un palīgierīce, kuru pārvietojat prom no pirmās kustības ceļa, to vairs neaiztur. Ja šo jauno pārbaudi nevar pabeigt vai tā nevar novērtēt darbgalda galdu, paliek spēkā pēdējās Generate reizes vērtējumi, un postprocesora ziņojuma rinda to norāda. Operācijas lapā tiek rādīts pēdējās Generate reizes vērtējums, līdz operācija tiek ģenerēta vēlreiz.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Nozīme.** Tā pati pārbaude kā iepriekšējā ierakstā, sagāztā (3+2 apstrāde) operācijā. Augstumus mēra gar sagāzto instrumentu. `<h>` ir drošības augstums, kādu to nosaka operācija, un `<t>` ir sagataves vai palīgierīces augstākais stūris, mērīts tādā pašā veidā. Augstākais stūris ir tajā pusē, kuru sagāšana paceļ, tāpēc tas var būt augstāk par sagataves augšu, kad sagatave ir nesagāzta.

**Risinājums.** Operācijas Heights cilnē paceliet drošības augstumu vismaz par `<d>` mm un ģenerējiet no jauna.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Nozīme.** Instruments, turētājs vai ātrgaitas kustība uzstādījumā atsitas pret skrūvspīlēm, spīlēm vai citu palīgierīci. Pārbaudē instruments tiek ņemts tāds, kāds tas ir uzstādīts: ar izvirzījumu no turētāja, rasēto sašaurinājumu un turētāja ķermeni. Postprocesora izvadītas programmas NC simulācija to pašu uzstādīto formu vērtē attiecībā pret palīgierīcēm.

**Risinājums.** Uzstādījuma Fixtures lapā pārvietojiet palīgierīci vai mainiet tās izmēru, vai arī mainiet operāciju tā, lai tā to neskartu (garāks instruments, cita pieeja), un ģenerējiet no jauna.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Nozīme.** Uzstādījumā ir sagataves nostiprināšana, un palīgierīču pārbaude notika bez vārpstas korpusa, jo darbgalda apraksta failā tam nav norādīts izmērs (vai arī darbgalds nav pievienots: tad rindā ir teikts "no machine is mounted"). Instruments, kāts un turētājs tika pārbaudīti. CamCraft nekad nepieņem korpusa izmēru pēc minējuma. Šo rindu izvada gan pārbaudes atskaite, gan NC simulācija. Tā ir "not judged" (nav novērtēts) rinda, nevis izturēta pārbaude.

**Risinājums.** Norādiet vārpstas ķermeņa diametru un garumu darbgalda galvai (`body_diameter` un `body_length` failā `.mch`) vai pievienojiet darbgaldu, kura failā tie ir norādīti, un veiciet pārbaudi vēlreiz. Līdz tam pārbaudiet uz darbgalda drošības attālumu starp vārpstas korpusu un sagataves nostiprināšanas elementiem.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Nozīme.** Uzstādījumā ir sagataves nostiprināšana, un darbgalda apraksta failā ir norādīts tikai vārpstas gals (`body_nose_only: true`). Palīgierīču pārbaude novērtēja instrumentu, kātu, turētāju un vārpstas galu, bet ne platāko vārpstas galvu virs gala. Tormach PCNC 770 un PCNC 1100 faili izvada šo rindu: Tormach publicē to vārpstas gala izmēru, bet ne pilnu galvas formu. Tā ir "not judged" (nav novērtēts) rinda, nevis izturēta pārbaude.

**Risinājums.** Uz darbgalda pārbaudiet drošības attālumu starp vārpstas galvu un augstiem sagataves nostiprināšanas elementiem. Ja zināt savas galvas formu, savā darbgalda apraksta faila kopijā norādiet ķermeni, kas to aptver, un noņemiet `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Nozīme.** Envelope pārbaudītājs pārbaudīja taisnas griešanas kustības ar nesagāztu gala frēzi ar plakanu galu vai ar noapaļotiem stūriem attiecībā pret modeļa cietķermeni, meklējot nevēlamu iegriešanos (loka vai sagāztas kustības drošības labad tiek uzskatītas par iegriešanos), bet šīm frēzēm neizmērīja atlikušo sagataves materiālu. To mēra operācijai 3D Finish Waterline ar tajā norādīto Stepdown; šo brīdinājumu tur joprojām redzat, ja modelim ir vairāk skaldņu, nekā pārbaude aptver ar paraugiem, vai ja līmeņu robežās ir uz leju vērsta skaldne. MCP `verify` par to ziņo kā par veidu `rest_unjudged`.

**Risinājums.** Tā kā neizmērīts atlikušais sagataves materiāls nekad netiek uzskatīts par nulli, šis brīdinājums aiztur postprocesora izvadi. Envelope galapstrādes operācijām izmantojiet frēzi ar lodveida galu vai pirms postprocesora palaišanas pārbaudiet operācijas režīmu un instrumenta veidu.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Nozīme.** 3D Finish Waterline ar plakanu gala frēzi vai frēzi ar noapaļotiem stūriem atstāj sagataves materiālu, ko frēze nevar sasniegt: ja to novietotu tā, lai tā tur pieskartos modelim, tā iegrieztos blakus skaldnē. Parastais cēlonis ir iekšējs stūris, kura rādiuss ir mazāks nekā instrumentam. Skaitlis ir lielākais atstātais sagataves materiāls, mērīts no šīs operācijas griezumiem. MCP `verify` par to ziņo kā par veidu `rest_unformed`.

**Risinājums.** Brīdinājums aiztur postprocesora izvadi pat tad, ja vēlāka operācija šo stūri apstrādātu. Izmantojiet instrumentu, kura rādiuss nav lielāks par stūra rādiusu.

## Darbgalda ierobežojumi

### `machine <name>: <n> limit problem(s): ...`

**Nozīme.** Programma prasa vairāk, nekā pēc pievienotā darbgalda norādītajiem datiem tas spēj. Katra problēma ir nosaukta. Divas, ko redzēsiet bieži:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (vai `below`): vārpstas ātrums ir ārpus darbgalda diapazona.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: kustība iet tālāk par ass galu.

**Cēloņi.** Programma patiešām ir ārpus darbgalda diapazona, vai arī skaitlis darbgalda apraksta failā ir nepareizs.

**Risinājums.**
1. Apgriezienu (rpm) gadījumā mainiet operācijas (vai instrumenta) vārpstas ātrumu.
2. Gājiena pārsniegšanas gadījumā pārbīdiet darba koordinātu sistēmas nulles punktu vai detaļu tā, lai kustība paliktu gājiena robežās, vai izvēlieties citu darbgaldu.
3. Ja skaitlis darbgalda apraksta failā ir nepareizs, izlabojiet to darbgalda redaktorā pēc darbgalda rokasgrāmatas.

## Sagatave, uzstādījumi un palīgierīces

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Nozīme.** Operācijai aprēķinam vajadzīga sagatave, bet uzstādījumā tās nav.

**Risinājums.** Atveriet Setup > Stock un definējiet sagatavi (skatiet [Uzstādījumi](@/guide/set-up/setups.md)), pēc tam ģenerējiet vēlreiz. Skrūvspīļu dialoglodziņš to pašu pasaka citiem vārdiem: skrūvspīles satver sagatavi, nevis importēto modeli.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Nozīme.** Skrūvspīles un sagatave pārklājas, tāpēc skrūvspīles nevar novietot.

**Risinājums.** Pārvietojiet skrūvspīles tā, lai tās nepārklātos ar sagatavi (vai izlabojiet sagataves izmēru vai pozīciju lapā Stock), un novietojiet tās vēlreiz.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Nozīme.** Operācija 2D Pocket, 2D Adaptive vai 2D Offset, kuras avots ir sagatave un kura apstrādā apkārt saglabājamajam detaļas materiālam, pēc apgabala ierobežojumu un galapstrādei atstātā materiāla ņemšanas vērā nekur sagataves joslā nevar novietot griezējinstrumentu. Taisnstūrveida joslai starp sagatavi un detaļu ziņojumā ir iekļauts `(minimum side width <w>)`; liektām, ieliektām vai vairāku salu joslām šis platums netiek norādīts. Visi garumi ir dokumenta mērvienībās.

**Risinājums.** Izmantojiet mazāku instrumentu, palieliniet sagataves uzlaidi lapā Setup > Stock, samaziniet galapstrādei atstāto materiālu vai arī apstrādājiet detaļas ārpusi ar kontūru frēzēšanas operāciju **2D Contour**.

## Rīki

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Nozīme.** Virpošanas instrumentam nav norādīta maināmās plāksnītes orientācija, tāpēc CamCraft nevar noteikt, ar kuru stūri veikta instrumenta piemērīšana pieskaroties.

**Risinājums.** Atveriet instrumentu instrumentu redaktorā un iestatiet tā virpošanas orientāciju uz skaitli no 1 līdz 9, kas atbilst maināmajai plāksnītei.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Nozīme.** Turētājs, ko uzzīmējāt, importējāt vai izvēlējāties no bibliotēkas, netika pieņemts. Tālāk seko iemesls. Bibliotēkas turētājam tas var būt `a Ø<d> mm shank does not fit - the holder takes <sizes>` vai `there is no holder '<name>' in the holder library`; instrumenta ķermenim – `the tool body reaches into the flutes`.

**Risinājums.** Izvēlieties turētāju, kas der instrumenta kātam, vai izlabojiet profilu tā, lai tas sāktos kāta galā, un piemērojiet to vēlreiz. Kamēr profils nav pieņemts, instrumentam saglabājas turētāja cilindrs.

## Programma netiek ierakstīta

### `cannot write <path>: <reason>`

**Nozīme.** NC programmu nevarēja saglabāt jūsu izvēlētajā vietā. Postprocesors neko neizvadīja.

**Cēloņi.** Mape neeksistē vai ir tikai lasāma, fails ir atvērts citā programmā vai disks ir pilns.

**Risinājums.** Aizveriet failu citur, izvēlieties mapi, kurā varat rakstīt, un vēlreiz palaidiet postprocesoru.

### `<operation>: no post resolved for its setup`

**Nozīme.** Operācijas uzstādījumam nav postprocesora.

**Risinājums.** Atveriet uzstādījuma lapu Post un izvēlieties iebūvētu postprocesoru vai ielādējiet `.cps` postprocesora skriptu ar **Load post (.cps)**.

## Modeļa importēšana

### `file is empty`

**Nozīme.** Jūsu izvēlētajā failā nav satura.

**Risinājums.** Vēlreiz eksportējiet modeli no savas CAD programmas un importējiet jauno failu.

### `corrupt STL: <reason>` (arī `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Nozīme.** Failu nevarēja nolasīt tādā formātā, uz kādu norāda tā paplašinājums. Iemesls aiz kola norāda, kurā vietā radās kļūda. Nekas netika importēts.

**Cēloņi.** Fails, kas palicis nepilns neizdevušās kopēšanas vai lejupielādes dēļ; fails, kas pārdēvēts ar citu paplašinājumu; eksports, kas ierakstījis kaut ko citu, nevis modeli.

**Risinājums.** Vēlreiz eksportējiet no CAD programmas un pārbaudiet, vai fails tur atveras.

### `STEP model not meshed: <reason>`

**Nozīme.** STEP fails tika nolasīts, bet CamCraft nevarēja izveidot viena ķermeņa režģi, kas iekļaujas importa pielaidē. Iemeslā ir nosaukts ķermenis un tas, kas apturēja režģa izveidi. Nekas netika importēts: režģis, kas neiekļaujas savā pielaidē, nekad netiek izmantots instrumenta trajektorijai.

**Cēloņi.** Visbiežāk tas ir režģa ģeneratora ierobežojums, nevis kļūda failā. Piemēram, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` nozīmē, ka režģa ģenerators pārtrauca precizēt skaldni 0, kamēr tā trīsstūri joprojām bija 0.27 mm attālumā no virsmas, bet importam vajag 0.005 mm. Citos iemeslos ir nosaukts ķermenis, kas ir pārāk liels šai pielaidei, vai režģis, kas nenoslēdzas.

**Risinājums.** Ja skaldne vai šķautne bija `capped`, vēlreiz eksportējiet šo virsmu vai līkni vienkāršākā formā (piemēram, kā 3. pakāpes B-splainu) vai importējiet detaļas STL. Pārējo iemeslu gadījumā vēlreiz eksportējiet modeli vai importējiet STL.

### STEP līknes sadalīšana noraidīta

**Nozīme.** Šķautne vai izvilkuma (swept) līkne ir pārtraukta, dod bezgalīgus (non-finite) punktus vai pārsniedz ierobežoto aprēķinu limitu. Ziņojumā ir nosaukta šķautne un čaula vai arī izvilkuma skaldne. CamCraft pārtrauc šo importu, nevis neierobežoti ilgi to sadala.

**Risinājums.** Salabojiet vai vēlreiz eksportējiet avota ģeometriju. Savienots B-splaina mezgls var būt derīgs; īstu lēcienu nevar padarīt drošu ar rupju pielaidi.

Čaula, kurā viena un tā pati skaldne ir uzskaitīta vairāk nekā vienu reizi, tiek noraidīta, kad čaulu nolasa, pirms jebkurai skaldnei tiek veidots režģis. Ziņojumā ir nosaukta skaldne, piemēram, "face #53 is used twice" (skaldne izmantota divreiz). Izlabojiet avota modeli; nepalieliniet pielaidi, lai to apietu.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Nozīme.** Piezīme, nevis atteikums. Virsmu modelī (loksnē, nevis slēgtā cietķermenī) ir divas skaldnes, kuru brīvās šķautnes iet blakus, bet nav savienotas: plaisa loksnes iekšpusē. Piezīmē katrs skaldņu pāris ir nosaukts vienreiz (pirmie astoņi, pēc tam "and N more" (un vēl N)) un norādīta platākā sprauga. Loksne tiek importēta tāpat kā līdz šim. Ļoti lielai loksnei tā vietā tiek parādīts "the free edges of the sheet were not checked for gaps between its faces" (loksnes brīvās šķautnes netika pārbaudītas, vai starp tās skaldnēm nav spraugu).

**Risinājums.** Ja plaisa ietekmē instrumenta trajektoriju, sašujiet šīs skaldnes CAD programmā un importējiet failu vēlreiz.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Nozīme.** Cietķermenim nevarēja izveidot slēgtu režģi, un CamCraft nevarēja nosaukt skaldnes, kas paliek vaļējas. Tas noraida importu, nevis dod modeli ar caurumu, uz kuru nenorāda neviens ziņojums.

**Risinājums.** Salabojiet vai vēlreiz eksportējiet cietķermeni CAD programmā.

### STEP imports noraidīts, jo virsotne neatrodas uz savām šķautnēm

**Nozīme.** Pēc labošanas (healing) cietķermenī joprojām ir atstarpe starp galapunktiem, kas lielāka par importa robežu. Robeža ir 0.001 mm, ja failā pielaide nav norādīta; failam, kurā tā ir norādīta, tiek piemērota šī pielaide robežās no 0.001 līdz 0.01 mm. Atteikumā ir norādīta izmantotā robeža, atstarpe un tās virsotnes koordinātas milimetros, kurai ir lielākā atstarpe, piemēram, `vertex (40.000000, 40.000000, 60.500000) mm`, lai jūs to varētu atrast CAD programmā.

**Risinājums.** Salabojiet modeli šajā virsotnē vai vēlreiz eksportējiet to.

Dažus failus tagad var nolasīt ar mazāk problēmām nekā agrāk. Cietķermenis vairs netiek noraidīts, ja ģeometrijas kodols uz skaldnes izveidotu līkni pabeidz par noapaļošanas kļūdas tiesu pirms tās šķautnes (Fusion elipses šķautne uz stūra rādiusa). Failam, kura liektās šķautnes neatrodas uz savām virsmām un kurā ir norādīta pielaide, režģi var veidot vēlreiz ar rupjāku pielaidi nekā pieprasītā, ciktāl to ļauj šķautņu atstarpes. Šādam modelim ir samazināta precizitāte, un pārbaudes to tā arī vērtē; fails, kuram režģi nevar izveidot pat tad, tiek noraidīts, un ziņojumā ir nosaukta pieprasītā pielaide. STEP nolasīšanas atcelšana tagad aptur to arī līkņu veidošanas laikā skaldnei ar daudzām šķautnēm.

### modelis '<model>' bija `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Nozīme.** Modelis tika ielādēts apskatei, bet slēgtai STEP čaulai pēc režģa izveides trūkst sienu. Modeļa lapā un importa statusā ir nosaukts caurums. Postprocesors noraida katru operāciju ar šo modeli, jo nevienai pret to veiktai pārbaudei, vai instruments nevēlami neiegriežas detaļā, nevar uzticēties.

**Risinājums.** Vēlreiz eksportējiet modeli vai importējiet nebojātu STL. Lielāks trīsstūru (facet) limits palīdz pret rupjām virsmām, nevis pret šīm trūkstošajām sienām. Instrumenta ķermeņa un palīgierīces imports šādas čaulas joprojām noraida, nevis ielādē tās nepilnīgas.

### `unsupported file type: <ext>`

**Nozīme.** CamCraft lasa STEP, STL un OBJ failus; šis paplašinājums nav neviens no tiem.

**Risinājums.** Eksportējiet modeli kā STEP (vislabāk, jo tas saglabā precīzas virsmas), STL vai OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Nozīme.** IGES faili (`.iges`, `.igs`) un CAD programmu pašu formātu faili (piemēram, `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) tiek noraidīti, ziņojumā tos konkrēti nosaucot: CamCraft nevar tos nolasīt. Darbvirsmas lietotnē sadaļā **Settings > Tools and import** ir rinda **cadmpeg program** programmai, kas pārveido CAD programmu pašu formātu failus par STEP, taču pagaidām neviens šāds formāts caur to netiek pārveidots. Pārlūka versijā šie paši faili tiek noraidīti, pirms sākas imports.

**Risinājums.** Vēlreiz eksportējiet modeli no savas CAD programmas kā STEP.

### `model exceeds the import limit`

**Nozīme.** Modelī ir vairāk trīsstūru (facet), nekā imports var uzņemt.

**Risinājums.** Eksportējiet rupjāku režģi vai STEP failu (importējot tas tiek sadalīts trīsstūros atbilstoši limitam).

### `imported mesh contains non-finite coordinates`

**Nozīme.** Failā ir koordināta, kas nav skaitlis, tāpēc modelim nevar uzticēties.

**Risinājums.** Salabojiet vai vēlreiz eksportējiet modeli CAD programmā.

### `the STEP file states no length unit`

**Nozīme.** STEP faila mērvienību kontekstos nav garuma mērvienības. CamCraft nelasa modeli uzminētā mērvienībā, jo nepareizs minējums padara detaļu 25.4 reizes par lielu vai par mazu.

**Risinājums.** Darbvirsmas lietotnē izvēlieties mērvienību jautājumā **Length unit**, ko parāda imports. Skripts vai MCP klients importē failu vēlreiz, iestatot `units` uz `"mm"` vai `"in"`. Instrumentu turētājam vai palīgierīcei eksportējiet failu vēlreiz ar norādītu mērvienību. CamCraft atbildi nesaglabā: nākamajā šī faila importā, arī tajā, kas seko izmaiņām saistītā failā, jautājums tiek uzdots vēlreiz.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Nozīme.** STEP failā ir deklarēta vairāk nekā viena garuma mērvienība, un tās nesakrīt. CamCraft drīzāk atsakās importēt, nekā min jūsu detaļas mērogu.

**Risinājums.** Eksportējiet STEP failu vēlreiz ar vienu garuma mērvienību. Ja collās veidots fails tiek importēts 25.4 reizes par mazu vai par lielu, tas ir eksportēts bez norādītas mērvienības: pārbaudiet izmēru modeļa lapā un eksportējiet vēlreiz milimetros.

### Apstrādes režģis tiek noraidīts vai veidots atkārtoti

Apstrādes režģis ir virsma, ko nolasa pārbaudes, kas meklē nevēlamu instrumenta iegriešanos detaļā. Ja tā izmērītā novirze no modeļa pārsniedz pieprasīto pielaidi, CamCraft mēģina vēlreiz vienu reizi ar uz pusi mazāku hordu, saglabājot visas pieņemšanas pārbaudes, un režģa atskaitē reģistrē smalkāko hordu. Novirzi splainu un rotācijas skaldnēm mēra ar ortogonālo projekciju, un novirzes robeža aptver virsmu starp paraugpunktiem, ne tikai pašus paraugpunktus. Režģis, kura novirzes robeža joprojām pārsniedz pielaidi, tiek noraidīts, ziņojumā to nosaucot. Eksportējiet vēlreiz modeli ar vienkāršākām skaldnēm vai pieņemiet lielāku pielaidi, tikai ja detaļa to atļauj.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Nozīme.** STEP modelis tika sadalīts trijstūros rupjāk, nekā paredz parastais limits, lai nepārsniegtu trijstūru skaita limitu, un modeļa lapā tas ir norādīts.

**Risinājums.** Ja vajadzīgas stingrākas pārbaudes, modeļa lapā palieliniet **STEP facet budget** un importējiet vēlreiz. Ja kāda skaldne sasniedza precizēšanas novērtējumu limitu vai liektu skaldni nevarēja izmērīt, lielāks trijstūru skaita limits nepalīdz: eksportējiet modeli vēlreiz vai importējiet STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Nozīme.** Operācijas drošības pārbaudēm vajadzīgs smalkāks modelis nekā importētais, tāpēc postprocesora izvade tiek bloķēta, nevis atļauta bez izvērtēšanas. Radniecīga ziņojuma forma beidzas ar `imported too coarsely to verify; re-import with a larger STEP facet budget`. Divas citas formas nosauc savu cēloni: `imported too coarsely to verify because a face hit the refinement evaluation cap` un `imported too coarsely to verify because a curved face could not be measured`. Cēlonis tiek saglabāts kopā ar modeli, veicot labojumus un atsaukšanu, kā arī projekta failā.

**Risinājums.** Dariet to, kas teikts ziņojumā. Vispārīgās formas gadījumā importējiet modeli vēlreiz ar lielāku **STEP facet budget** un pēc tam ģenerējiet no jauna. Ja sasniegts novērtējumu limits vai liekta skaldne nav izmērīta, lielāks trijstūru skaita limits nepalīdz: eksportējiet modeli vēlreiz no savas CAD programmas vai importējiet STL un pēc tam ģenerējiet no jauna.

## Virpošana

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Nozīme.** Virpošanas operācijai norādīts instruments, kas nav virpošanas maināmā plāksnīte. Ar tādu pašu tekstu sākas arī ziņojumi operācijām Profile Rough, Profile Finish, Chamfering, Taper Turning un Multi-Pass Turning.

**Risinājums.** Operācijas cilnē Geometry izvēlieties virpošanas maināmo plāksnīti.

### `the part's axis of revolution is not the lathe spindle: ...`

**Nozīme.** Detaļa ir sasvērta vai atrodas ārpus darbvārpstas centra līnijas, tāpēc, virpojot pēc izvadītās programmas, tiktu nogriezts konuss vai ekscentrs. Ziņojumā norādīts sasvērums un nobīde.

**Risinājums.** Savietojiet detaļas asi ar globālo Z asi un pārvietojiet darba koordinātu sistēmas nulles punktu uz darbvārpstas, kā teikts ziņojumā, pēc tam ģenerējiet no jauna.

### `a Plasma Profile operation cannot be posted through a lathe post` (arī Probe)

**Nozīme.** Virpas postprocesors sagatavi rotē ar instrumenta apgriezieniem; operācija, kas nav virpošana, tiktu uzrakstīta nepareizi. Ziņojums, kas sākas ar `a <kind> operation would be posted on the work spindle`, ir tāds pats atteikums frēzēšanas operācijai.

**Risinājums.** Izvadiet to caur tās darbgalda postprocesoru, apstrādājiet to ar C ass piedziņas instrumentiem, ja darbgaldam tādi ir, vai apslāpējiet operāciju.

## Plazma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Nozīme.** Operācijas instruments nav deglis.

**Risinājums.** Izvēlieties degļa tipa instrumentu; tā diametrs ir griezuma platums.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Nozīme.** Plazmas operācijai nav instrumenta trajektorijas, tāpēc griezumu secības un griezuma platuma pārbaudēm nebija ko izvērtēt.

**Risinājums.** Atlasiet operāciju, noklikšķiniet uz **Generate** un pēc tam vēlreiz palaidiet postprocesoru.

### `the 3D stock sim does not run for plasma`

**Nozīme.** Tā nav kļūme: atskaitē teikts, ka degli izvērtē pēc plazmas noteikumiem (griezumu secība, griezuma joslas šķērsošana un tamlīdzīgi), nevis ar 3D sagataves simulāciju.

**Risinājums.** Nav nepieciešams; ja plazmas noteikumi noraida programmu, postprocesors nosauc problēmu.

## Ziņot par problēmu vai pieprasīt funkciju

Atveriet **Report an issue** statusa joslā blakus **Debug info**. Ievadiet īsu virsrakstu un pēc tam izvēlieties **Report a bug** vai **Request a feature**. CamCraft jūsu pārlūkprogrammā atver iepriekš aizpildītu GitHub problēmas pieteikumu (issue). Virsraksts, diagnostikas informācija un kļūdas vai uzlabojuma birka ir jau aizpildīti. Pievienojiet, kas notika un kādas darbības to atkārto, un pēc tam iesniedziet pieteikumu GitHub. Pārlūkprogrammas atvēršana to neiesniedz jūsu vietā.

Tā pati poga pieprasa visa lietotnes loga ekrānuzņēmumu un kopē to starpliktuvē. Ielīmējiet attēlu GitHub pieteikuma aprakstā. Statusa rinda apstiprina kopēšanu vai paziņo, ka ekrānuzņēmums nav saņemts. Vispirms pārbaudiet atvērtos pieteikumus, lai neizveidotu dublikātu. Ja CamCraft nevar nolasīt atpakaļ loga attēlu, statusa rinda to paziņo un nepaliek kopēšanas stāvoklī. Pilnā teksta atskaite tiek saglabāta.

## AI Chat savienojuma iestatījumi

Atveriet **AI Chat** no **View > Panels**. Izvēlieties **Provider** un **Model**. Darbvirsmas versijas atbalsta Anthropic, OpenAI (ChatGPT modeļus), Gemini un Ollama. Visi paneļa lokālie priekšiestatījumi izmanto Ollama. Panelī nav galapunkta lauka. Par citām izpildvidēm un ārējiem aģentiem skatiet [AI ceļvedi](../../automate/ai/). Mākoņa atslēgas vispirms tiek ņemtas no `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` vai `GEMINI_API_KEY`, pēc tam no operētājsistēmas atslēgu glabātuves. Lai saglabātu atslēgu operētājsistēmas atslēgu glabātuvē, panelī izmantojiet **Set API key...**; atslēgas netiek saglabātas ne projektā, ne preferencēs.

**Offline only** (sadaļā **Settings > AI**) tiek atcerēts starp palaišanas reizēm un atļauj tikai atgriezeniskās cilpas (loopback) galapunktus šajā datorā. Izslēdziet to, lai izmantotu mākoņa nodrošinātāju. Nelokāls nešifrēts HTTP galapunkts tiek noraidīts. Šī ir īsa norāde par savienojumu; visus iestatīšanas soļus skatiet [AI ceļvedī](../../automate/ai/).

## Vēl nav aprakstīts

Stieples EDM un iegremdēšanas EDM atteikumi šajā lapā vēl nav aprakstīti. Ja saņemat ziņojumu, kura šeit nav, [ziņojiet par to](https://github.com/NeoTech/Camcraft/issues), pievienojot tekstu un, ja varat, projekta failu.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
