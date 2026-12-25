+++
title = "Līdzdalība ar MI aģentiem"
description = "Kā sākt darbu ar Claude Code projektā CamCraft, ceļš no pieteikuma (issue) līdz sapludināšanai un tas, ko iemācījāmies, darbinot aģentus vairākos datoros."
weight = 5
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Lielāko daļu CamCraft izmaiņu raksta MI programmēšanas aģenti (Claude Code, Codex un citi), kurus līdzstrādnieki darbina savos datoros. Šī lapa ir par praktisko pusi: kā sākt, kā darbs virzās no pieteikuma (issue) līdz `main` un ar kādiem zemūdens akmeņiem esam saskārušies. Paši noteikumi ir failā [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); ja šī lapa un `AGENTS.md` atšķiras, pareizs ir `AGENTS.md`.

Jautājumi un darbu saskaņošana notiek [CamCraft Discord](https://discord.gg/bBWjkAgX5) serverī.

## Jūsu pirmā stunda

1. **Sasveicinieties** [CamCraft Discord](https://discord.gg/bBWjkAgX5) serverī: pastāstiet, kāda CNC mašīna jums ir un pie kā vēlaties strādāt.
2. **Kas jums nepieciešams:**
   - GitHub konts un [GitHub CLI](https://cli.github.com/) ar veiktu pieteikšanos (`gh auth login`) - aģenti to izmanto, lai lasītu pieteikumus (issues) un atvērtu PR;
   - [Rust](https://rustup.rs/) stabilā versija un `git`; operētājsistēmā Linux grafiskās saskarnes būvējumam vajag arī `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` un `libx11-dev` (Debian/Ubuntu nosaukumi);
   - MI programmēšanas aģents. Claude Code vajag maksas Claude plānu vai API kredītus; lai sāktu, pietiek ar Pro plānu, intensīvākai lietošanai vajag Max plānu. Der arī citi aģenti (Codex un līdzīgi) - tie lasa to pašu `AGENTS.md`;
   - brīva vieta diskā: sākumā apmēram 30 GB, katram papildu darba kokam (worktree) vēl vairāk (skatiet tālāk).
3. **Izveidojiet atzaru (fork), klonējiet, būvējiet:** izveidojiet `NeoTech/Camcraft` atzaru (fork) vietnē GitHub, klonējiet savu atzaru, pievienojiet oriģinālu kā `upstream` un tad paskatieties, kā tas darbojas:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Pirmā būvēšana aizņem kādu laiku; nākamās ir ātras. Prasme (skill) `/fork-sync` uztur jūsu atzara (fork) `main` un procesa failus atbilstošus projektam.
4. **Atrodiet pirmo pieteikumu:** atvērtas, neviena neuzņemtas kļūdas ar maza darba apjoma etiķeti - [P3/P7 kļūdas, darba apjoms low vai medium](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Izlasiet pieteikumu un tā komentārus un tad piesakieties uz to ar komentāru.
5. **Lūdziet to izdarīt savam aģentam:** programmā Claude Code komanda `/work-issue <number>` izpilda visu tālāk aprakstīto gaitu. Izlasiet aģenta PR melnrakstu, pirms atzīmējat to kā gatavu.

## Darba sākšana ar Claude Code

1. Instalējiet [Claude Code](https://claude.com/claude-code) un Rust stabilo rīkkopu, tad izveidojiet repozitorija atzaru (fork) un klonējiet to.
2. Palaidiet Claude Code klonā. Tas automātiski nolasa `AGENTS.md`, un projekta prasmes (skills) mapē `.claude/skills/` ir pieejamas kā slīpsvītras komandas:
   - `/work-issue` - piesakieties uz vienu pieteikumu, izveidojiet zaru no jaunākā `main`, izlabojiet to ar fiksējošu testu, palaidiet ātros pārbaužu vārtus (gate) un atveriet PR melnrakstu.
   - `/gh-issues` - lasiet, iesniedziet un atjauniniet pieteikumus tā, kā to paredz projekts.
   - `/gate` - palaidiet testu vārtu (gate) līmeni.
3. Pēc izvēles: CamCraft ir MCP serveris (`camcraft-cli mcp`), tāpēc aģents var bez grafiskās saskarnes vadīt CAM dokumentu, lai atkārtotu kļūdu vai pārbaudītu rezultātu ([MI un automatizācija](@/guide/automate/ai.md)).

Labs pirmais uzdevums ir `P3` vai `P7` pieteikums ar `effort:low` vai `effort:medium`. Kļūdu labojumi (`P1`-`P3`) vienmēr ir visvairāk gaidīti.

## No pieteikuma līdz `main`

1. **Vispirms apskatiet, kas jau ir atvērts.** Pirms sākat, atvērtajos PR un pieteikumos meklējiet to pašu izmaiņu: citu numuru tai pašai kļūdai vai PR, kas maina tos pašus failus (`gh pr list --state open --json number,title,files`). Ja kāds to jau dara, komentējiet tur, nevis sāciet otru kopiju - divus PR vienai izmaiņai abus sapludināt nevar.
2. **Izvēlieties un piesakieties.** Atvērtie pieteikumi ir darbu saraksts, sakārtots pēc prioritātes (vispirms `P1`; `P?` ir apturēts, neaiztieciet to). Piesakieties uz pieteikumu, uzrakstot komentāru `claimed: <who> · <plan>` - komentārs ir pieteikšanās. Vispirms izlasiet komentārus: ja kāda cita pieteikšanās vēl ir spēkā, pieteikums ir aizņemts.
3. **Veidojiet zaru no jaunākā `main`**, vienu pieteikumu katrā zarā, ideālā gadījumā vienu git darba koku (worktree) katram pieteikumam.
4. **Labojiet ar fiksējošu testu** - testu, kas pirms labojuma neizdodas un pēc tā izdodas. Palaidiet ātros pārbaužu vārtus (gate): `cargo xtask gate quick --base main`.
5. **Atveriet PR melnrakstu.** Aprakstu pārbauda recenzenti, tāpēc jau pirmajā reizē iekļaujiet tajā visu:
   - kas mainīts, rādījumus (skaitļus pirms un pēc), fiksējošo testu nosaukumus un to, kas *netika* pārbaudīts;
   - `Changelog:` ar vienu rindiņu (vai `none` dokumentācijai/testiem);
   - `Fixes #N` (vai `Refs #N` daļējam darbam);
   - `Process change: yes`, ja mainījāt procesa failu (`AGENTS.md`, `.claude/`, `xtask/`, pārbaužu vārtu skriptus);
   - **ekrānuzņēmumus pirms/pēc** katrai redzamai lietotāja saskarnes izmaiņai, kā attēlus jūsu atzara (fork) zarā, kurā ir tikai attēli (nekad pašā PR zarā);
   - pamatojumu katrai jaunai augstākā līmeņa testu binārajai datnei (vai pievienojiet testu esošam komplektam).
6. **Atzīmējiet to kā gatavu**, kad pārbaužu vārti ir zaļi un apraksts ir pilnīgs.
7. **Recenzija.** Projekta recenzenti to pārbauda: viņi to uzbūvē sapludinātu ar `main`, palaiž testus, ko tas skar, un izlasa to, salīdzinot ar projekta noteikumiem. Izmaiņām, kas var ietekmēt ar postprocesoru izveidoto G-code, sadursmes, simulāciju vai ģeometriju, veic padziļinātu drošības recenziju. Konstatējumi atgriežas kā PR komentārs; izlabojiet tos tajā pašā zarā ar parastu push (nekad neveiciet force-push).
8. **Sapludināšana.** Kad recenzijā vairs nav iebildumu, uzturētāji to sapludina. Ja `main` ir pavirzījies un jūsu PR ir konflikti, sapludiniet `main` savā zarā, kad jums to palūdz - jums nav jāseko katrai sapludināšanai.

**Sērija sākas ar tās formu.** Ja funkcijai vajag vairākus secīgi saistītus PR, vispirms atveriet pirmo un norādiet, ka ar to sākas sērija. Ja tas nosaka formu, uz kuras balstās citi (datu tipu, faila formātu, API, projekta faila lauku), pirms nākamo daļu iekļaušanas tam veic projektējuma recenziju - tas ir lētāk nekā pārstrādāt piecus PR.

Trūkstoša pavadinformācija (ekrānuzņēmumi, `Process change:`, `Changelog:`) ir biežākais otrās recenzijas kārtas iemesls. Desmit sekundes, kas veltītas aprakstam, ietaupa stundu atkārtotas recenzēšanas.

## Padomi un zemūdens akmeņi

- **Disks.** Katram darba kokam (worktree) ir sava mape `target/`: 10-25 GB parastam būvējumam un 150-200 GB, kad tajā ir izpildītas smago testu joslas laidiena (release) režīmā. Noņemiet darba koku, kad tā PR ir sapludināts (`git worktree remove`), un sekojiet brīvajai vietai, ja darbināt vairākus aģentus.
- **Kompilācijas kešatmiņa.** [sccache](https://github.com/mozilla/sccache) padara jaunu darba koku (worktree) lētu: `cargo xtask gate` to izmanto automātiski, ja tas ir atrodams `PATH`. Nekad neiestatiet `CARGO_TARGET_DIR` (tas sabojā kešatmiņu starp darba kokiem un sajauc crates starp vienlaicīgiem būvējumiem). Ja būvēšana uzkaras, iespējams, ir iestrēdzis sccache serveris: izpildiet `sccache --stop-server` un būvējiet vēlreiz.
- **Vieni pārbaužu vārti vienā darba kopijā (checkout).** Neveiciet pull un nepārslēdziet zarus darba kopijā, kamēr tajā darbojas pārbaužu vārti; katram vienlaicīgam darbam piešķiriet savu darba koku (worktree).
- **Ilgas komandas.** Būvēšana un pārbaužu vārti aizņem vairākas minūtes. Palaidiet tos fonā (vai apakšaģentā), nevis bloķējiet sesiju.
- **Kļūmes, kas nav jūsu radītas.** Ja smagais tests neizdodas, vispirms pārbaudiet to tīrā `main`: kļūme, kas rodas arī `main`, nebloķē jūsu PR.
- **Windows.** Repozitorijā ir fiksētas LF rindu beigas (`.gitattributes`). GPU lietotāja saskarnes testi var būt nestabili klēpjdatoros ar hibrīdo GPU (diviem grafikas adapteriem).
- **macOS.** Noklusējuma APFS sējums nešķiro lielos un mazos burtus: testi, kas izveido failus, kuru nosaukumi atšķiras tikai ar burtu reģistru, tur darbojas citādi.

## Vairāk nekā viens dators

Aģentu darbu var labi paplašināt uz vairākiem datoriem, ja katrs no tiem uztur savu nelielu darbu kopu:

- **Rinda katram datoram.** Teksta fails ar darbiem (`work N`, `review N`, `fixup N`) un maksimālais vienlaicīgo darbu skaits; cikls sāk nākamo darbu, kad atbrīvojas vieta. Koordinatora sesija pa SSH papildina rindas ar darbiem.
- **Katram darbam viens darba koks (worktree) un viena mape `target/`.** Koplietoti būvējumu katalogi sabojā cits citu.
- **Izvairieties no darba dublēšanas.** Pirms ievietojat rindā recenziju vai labojumu, pārbaudiet, vai kāds cits dators jau neveic to pašu tam pašam PR un commit. Divi recenzenti vienā darba kokā (worktree) pārraksta viens otra darbu.
- **Piemērojiet darbu datoram.** Lieli PR (pārbaudes ar 1,000+ (tūkstoš un vairāk) testa soļiem) jāveic ātrākajos datoros; nelielas recenzijas var veikt jebkurā.
- **Tērējiet abonementus vienmērīgi.** Katram AI plānam nosakiet nedēļas budžetu un sadaliet to pa nedēļu, lai viena noslogota diena to neizsmeltu; lētos darbus (šķirošanu, pieteikumu caurskatīšanu, izpēti) sūtiet lētākiem modeļiem.

## Apakšaģentu izmantošana

- Ļaujiet **apakšaģentiem** veikt pārbaudes, recenzijas un izpēti, kamēr galvenā sesija turpina plānot; to rezultāti atgriežas kā īss kopsavilkums.
- **Nekad nerecenzējiet savas izmaiņas** ar to pašu aģentu, kas tās uzrakstīja: neatkarīgs recenzents atrod to, ko autora konteksts noslēpj.
- **Spēcīgāko modeli izmantojiet drošībai kritiskiem darbiem** (instrumenta trajektorijas, postprocesori, simulācija, ģeometrija), bet lētākus – PR formalitāšu pārbaudēm un šķirošanai.
- Uzdevumus apakšaģentiem formulējiet konkrēti: pieteikuma vai PR numurs, kas jāpārbauda un kam nedrīkst pieskarties.

## Neprogrammējat? Kā palīdzēt bez aģenta

### Pieteikumi ir darāmo darbu saraksts

Katrs CamCraft darbs ir atvērts [GitHub pieteikums (issue)](https://github.com/NeoTech/Camcraft/issues): kļūdas, funkcijas, izpēte, dokumentācija. Atsevišķa attīstības plāna nav. Tas nozīmē, ka tieši pieteikumu sarakstā nonāk palīdzība, pat ja nerakstāt kodu:

- **Lasiet un komentējiet.** „Es to redzu arī uz <machine>, versijā X” vai modelis, kas parāda problēmu, atvieglo pieteikuma atrisināšanu un paceļ tā prioritāti.
- **Iesniedziet labus pieteikumus.** Izmantojiet veidnes (kļūda, instrumenta trajektorija, UI/UX, funkcija). Labā kļūdas ziņojumā ir: ko darījāt, kas notika, ko gaidījāt, CamCraft versija, jūsu darbgalds un vadības sistēma, kā arī projekta fails (`.cc`) vai modelis, ja varat ar to dalīties. Vienā pieteikumā – viena problēma.
- **Pārbaudiet labojumus.** Ja pieteikumā rakstīts "fixed in PR #N" (labots šajā PR), izmēģināt to savā iekārtā un pierakstīt komentārā rezultātu ir patiesa palīdzība.

### Palīdziet ar konstrukcijām

Testa detaļas ir vērtīgas: īstas formas atklāj īstas kļūdas. Ja konstruējat detaļas (SolidCraft vai jebkurā CAD):

- Dalieties ar **saviem** modeļiem vai tādiem, kuru licence to atļauj, pievienojot tos pieteikumam, kura problēmu tie parāda (pielieciet STEP failu vai `.cc` projektu ar to).
- Vislabākā ir detaļa, kurai „vajadzētu būt vienkāršai, bet CamCraft to noraida vai apstrādā nepareizi”. Pasakiet, ko gaidījāt, ka notiks.
- Neaugšupielādējiet ražotāju CAD modeļus vai lejupielādētus modeļus, kuru licence aizliedz tos izplatīt; tā vietā aprakstiet formu.

## Man ir CNC darbgalds – kā panākt, lai tas darbotos ar CamCraft?

1. **Pārbaudiet, kas jau ir.** CamCraft komplektā ir darbgaldu faili mapē [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) un postprocesori (G koda dialekti) mapē [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak un citi. Ja jūsu vadības sistēmas dialekts tur ir, izvēlieties līdzīgu darbgalda failu un iestatiet savu asu gājienu – varat sākt jau šodien.
2. **Ja jūsu CNC darbgalda nav**, atveriet pieteikumu (vai pajautājiet Discord) ar virsrakstu `Machine: <make model>`, norādot:
   - vadības sistēmu un tās versiju (piemēram, "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - asu gājienu pa X, Y un Z, kā arī collas vai mm;
   - vārpstas ātruma diapazonu, instrumentu mainītāju vai manuālu maiņu, dzesēšanu, skenēšanas sistēmu (taustu);
   - kurus darba koordinātu sistēmas nulles punktus izmantojat (G54...);
   - īsu programmu, kuru vadības sistēma, kā zināms, pieņem un kuru esat uzrakstījis ar roku vai paņēmis no vadības sistēmas rokasgrāmatas.
3. **Pirmā griešana notiek gaisā.** Pirms griežat metālu vai koku, palaidiet katru jaunu programmu virs detaļas (vai vadības sistēmas simulatorā) un ziņojiet, ko vadības sistēma darīja: trauksmes, rindu, kurā tā apstājās, un visu negaidīto.

## Tīrās telpas princips: ko drīkstam un ko nedrīkstam izmantot

CamCraft ir tīrās telpas (clean-room) projekts: tas ir veidots tikai no publiskiem standartiem, vadības sistēmu un darbgaldu rokasgrāmatām, vispārīgām apstrādes zināšanām un mūsu pašu testiem – nekad no cita CAM produkta koda vai izvades. Tāpēc projektu var brīvi izmantot un izplatīt. Praksē:

- **Gaidīti:** jūsu pašu modeļi un projektu faili; ar roku rakstītas programmas; vadības sistēmu un darbgaldu rokasgrāmatas; publiskas G koda atsauces (RS-274, ISO 6983); mērījumi un fotoattēli no jūsu darbgalda.
- **Lūdzu, nesūtiet:** citas CAM programmas (piemēram, Fusion 360 vai HSMWorks) ģenerētu G kodu vai postprocesorus, to instrumentu bibliotēkas, to dialoglogu ekrānuzņēmumus vai no to palīdzības kopētu tekstu. Mēs to nedrīkstam lasīt pat kā piemēru „šādi tam vajadzētu izskatīties”. Tā vietā aprakstiet vēlamo darbību saviem vārdiem.

## Jūsu aģents palīdz ne tikai ar kodu

Jautājiet tam vienkāršiem vārdiem ikreiz, kad kaut kas traucē:

- **Izskaidrot soli.** „Ko šis recenzijas komentārs man liek darīt?”, „Ko nozīmē šī kļūda?”, „Izved mani soli pa solim cauri šim pieteikumam.”
- **Ekrānuzņēmumi.** Tas var apgriezt ekrānuzņēmumu līdz svarīgajai daļai vai bez redzama loga (headless) atveidot CamCraft paneli, izmantojot UI testu vidi – tas noder attēliem „pirms” un „pēc”, kas vajadzīgi UI izmaiņām.
- **Aprakstīt.** Pārvērst jūsu redzēto skaidrā kļūdas ziņojumā, PR aprakstā vai komentārā ar detaļām, ko meklē recenzenti.
- **Izlasīt rokasgrāmatu jūsu vietā.** Atrast vajadzīgo sadaļu jūsu vadības sistēmas rokasgrāmatā vai rindu pa rindai pārbaudīt īsu G koda programmu.
- **Pārbaudīt pirms nosūtīšanas.** „Vai mana PR aprakstā ir viss, ko vēlas recenzenti?”

## Ja kaut kas nav skaidrs

1. Vispirms pajautājiet savam aģentam – tas ir izlasījis projekta noteikumus.
2. Pajautājiet [CamCraft Discord](https://discord.gg/bBWjkAgX5). Neviens jautājums nav pārāk sīks.
3. Ja šī lapa vai ceļvedis nav skaidrs, tā ir kļūda: pasakiet to Discord vai atveriet pieteikumu. Mēs labāk salabosim dokumentāciju, nekā zaudēsim palīgu.

## Mēs visi esam brīvprātīgie

Ikviens šeit velta savu laiku, un katrs ieguldījums palīdz: komentārs, tests jūsu darbgaldā, pārrakstīšanās kļūdas labojums, modelis, kas parāda kļūdu, PR. Esiet pacietīgi – recenzija var aizņemt dažas stundas vai dienu. Esiet laipni: pieņemiet, ka nodomi ir labi, pateicieties cilvēkiem un atsauksmes sniedziet par darbu, nevis par cilvēku. Jauni palīgi vienmēr ir gaidīti.

## Bieži uzdotie jautājumi

**Es neprotu Rust. Vai tomēr varu palīdzēt?** Jā. Rust kodu raksta aģents; jūs to vadāt, lasāt, ko tas saka, ka ir izdarījis, un pārbaudāt, vai rezultāts dara to, ko prasa pieteikums. Daudzai palīdzībai kods nemaz nav vajadzīgs: izmēģināt būvējumu savā īstajā darbgaldā un vadības sistēmā, nosūtīt modeli un nepareizo G kodu, pārbaudīt postprocesoru pēc vadības sistēmas rokasgrāmatas, izmēģināt laidienu un pateikt, kas jūs mulsināja, vai uzlabot ceļvedi.

**AGENTS.md ir garš. Vai man tas jāizlasa?** Nē – to lasa jūsu aģents. Sāciet ar iepriekš esošo sadaļu „Jūsu pirmā stunda”. Ja recenzijā kaut ko prasa, komentārā ir pateikts, ko un kāpēc.

**Es baidos, ka kaut ko salauzīšu.** Jūs nevarat salauzt `main`: katra izmaiņa iet caur PR, recenziju un testiem, un bez tā nekas nenonāk līdz darbgaldam. PR melnraksts, kas nekur nenonāk, neko nemaksā; aizveriet to un mēģiniet citu pieteikumu.

**Mans aģents aizgāja nepareizā virzienā.** Apturiet to, apskatiet, ko tas mainīja (`git diff`), un vai nu novirziet to atpakaļ, vai sāciet no jauna jaunā zarā. Pieteikumus veidojiet mazus: viena kļūda, viens PR.

**Cik tas maksā un cik daudz laika prasa?** Neliels labojums parasti ir viena aģenta sesija un stunda vai divas jūsu uzmanības, sadalītas pa dienu (recenzija notiek, kamēr darāt citas lietas). Sākumā izvēlieties pieteikumus ar `effort:low` vai `effort:medium`; tie vismazāk tērē jūsu AI plānu.

**Mans dators ir vājš vai lēns.** Vienlaikus strādājiet tikai ar vienu pieteikumu vienā worktree, instalējiet sccache un noņemiet worktree, kad to PR ir sapludināti. Testēšana un ziņošana palīdz tikpat daudz kā kods.

**Man ir CNC darbgalds, bet nav izstrādes vides.** CNC darbgaldu īpašnieki ir vieni no noderīgākajiem palīgiem: īstas vadības sistēmas atklāj to, ko testi nevar. Skatiet iepriekš sadaļu „Man ir CNC darbgalds” un pastāstiet Discord, kas jums ir; mēs nosūtām nelielas programmas pārbaudei (vienmēr vispirms palaidiet gaisā vai izmēģinājuma režīmā (dry run)).

**Esmu apjucis. Ar ko vispār sākt?** Pasveiciniet Discord un pastāstiet, kas jums ir un kas jums patīk. Kāds jums parādīs vienu nelielu darbu. Katrs šejienes līdzstrādnieks sāka ar vienu nelielu pieteikumu.

## Kur sazināties

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) – jautājumi, testa darbgaldi, koordinācija.
- [craftydevs.org](https://www.craftydevs.org/) – CamCraft un SolidCraft, atvērtā pirmkoda CAM un CAD pāris, ar saitēm uz katra projekta vietni, GitHub un statusa paneli.

Paldies SolidCraft līdzstrādnieku ceļvedim, kura idejas „vispirms apskatiet, kas ir atvērts”, „darbojas dažās minūtēs” un „sērijas pirmais PR” mēs šeit pielāgojām (Apache-2.0).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
