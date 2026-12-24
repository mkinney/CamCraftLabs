+++
title = "AA agenteekin laguntzen"
description = "Claude Code CamCraft-en erabiltzen hasteko urratsak, issue-tik batzerako fluxua, eta agenteak hainbat makinatan exekutatuz ikasi duguna."
weight = 5
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

CamCraft-en aldaketa gehienak AA kodetze-agenteek idazten dituzte (Claude Code, Codex eta beste batzuk), laguntzaileek beren makinetan exekutatzen dituztenak. Orri hau alde praktikoa da: nola hasi, nola doan lana issue batetik `main` adarrera, eta aurkitu ditugun tranpak. Arauak berak [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md) fitxategian daude; orri hau eta `AGENTS.md` bat ez datozenean, `AGENTS.md` da zuzena.

Galderak eta koordinazioa [CamCraft Discord](https://discord.gg/bBWjkAgX5) zerbitzarian egiten dira.

## Zure lehen ordua

1. **Agurtu gaitzazu** [CamCraft Discord](https://discord.gg/bBWjkAgX5) zerbitzarian: zer CNC makina duzun, eta zertan lan egin nahiko zenukeen.
2. **Behar duzuna:**
   - GitHub kontu bat, eta [GitHub CLI](https://cli.github.com/) saioa hasita duela (`gh auth login`) - agenteek issue-ak irakurtzeko eta PRak irekitzeko erabiltzen dute;
   - [Rust](https://rustup.rs/) egonkorra, eta `git`; Linux-en, GUI konpilazioak `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` eta `libx11-dev` ere behar ditu (Debian/Ubuntu izenak);
   - AA kodetze-agente bat. Claude Code-k ordainpeko Claude plan bat edo API kredituak behar ditu; Pro plan bat nahikoa da hasteko, erabilera handiagoak Max plana eskatzen du. Beste agente batzuek (Codex eta antzekoak) ere balio dute - `AGENTS.md` bera irakurtzen dute;
   - disko-leku librea: 30 GB inguru hasteko, gehiago worktree gehigarri bakoitzeko (ikus behean).
3. **Egin fork, klonatu, konpilatu:** egin `NeoTech/Camcraft` biltegiaren fork bat GitHub-en, klonatu zure fork-a, gehitu jatorrizkoa `upstream` gisa, eta gero ikusi martxan:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Lehen konpilazioak denbora behar du; hurrengoak azkarrak dira. `/fork-sync` skill-ak zure fork-aren `main` adarra eta prozesu-fitxategiak proiektuarekin bat mantentzen ditu.
4. **Aurkitu lehen issue bat:** irekita eta inork hartu gabe dauden akatsak, ahalegin txikiko etiketa dutenak - [P3/P7 akatsak, ahalegin txikia edo ertaina](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Irakurri issue-a eta haren iruzkinak, eta gero hartu zure gain iruzkin baten bidez.
5. **Eskatu zure agenteari egiteko:** Claude Code-n, `/work-issue <number>` komandoak beheko fluxu osoa exekutatzen du. Irakurri haren PR zirriborroa prest dagoela markatu aurretik.

## Claude Code erabiltzen hastea

1. Instalatu [Claude Code](https://claude.com/claude-code) eta Rust tresna-kate egonkor bat, eta gero egin biltegiaren fork bat eta klonatu.
2. Abiarazi Claude Code klonean. `AGENTS.md` automatikoki irakurtzen du, eta `.claude/skills/` karpetako proiektuaren skill-ak barra-komando gisa daude erabilgarri:
   - `/work-issue` - hartu issue bat zure gain, sortu adar bat azken `main` adarretik, konpondu proba finkatzaile batekin, exekutatu proba-ate azkarra, ireki PR zirriborro bat.
   - `/gh-issues` - irakurri, sortu eta eguneratu issue-ak proiektuak espero duen moduan.
   - `/gate` - exekutatu proba-ate maila bat.
3. Aukerakoa: CamCraft-ek MCP zerbitzari bat du (`camcraft-cli mcp`), beraz agente batek CAM dokumentu bat interfaze grafikorik gabe maneia dezake akats bat erreproduzitzeko edo emaitza bat egiaztatzeko ([AA eta automatizazioa](@/guide/automate/ai.md)).

Lehen zeregin on bat `P3` edo `P7` issue bat da, `effort:low` edo `effort:medium` etiketarekin. Akatsak (`P1`-`P3`) beti dira ongien etorriak.

## Issue-tik `main` adarrera

1. **Begiratu lehenik zer dagoen irekita.** Hasi aurretik, bilatu irekitako PRetan eta issue-etan aldaketa bera: akats bererako beste zenbaki bat, edo fitxategi berak aldatzen dituen PR bat (`gh pr list --state open --json number,title,files`). Norbaitek badu, egin iruzkina han bigarren kopia bat hasi beharrean - aldaketa bererako bi PR ezin dira biak sartu.
2. **Aukeratu eta hartu zure gain.** Irekitako issue-ak dira lan-zerrenda, lehentasunaren arabera ordenatuta (`P1` lehenik; `P?` geldituta dago, utzi bakean). Hartu issue bat zure gain `claimed: <who> · <plan>` iruzkina idatziz - iruzkin bat erreserba bat da. Irakurri iruzkinak lehenik: beste norbaiten erreserba indarrean badago, issue-a hartuta dago.
3. **Sortu adarra azken `main` adarretik**, issue bat adar bakoitzeko, ahal dela git worktree bat issue bakoitzeko.
4. **Konpondu proba finkatzaile batekin** - konponketaren aurretik huts egiten duen eta ondoren gainditzen den proba bat. Exekutatu proba-ate azkarra: `cargo xtask gate quick --base main`.
5. **Ireki PR zirriborro bat.** Berrikusleek deskribapenaren testua egiaztatzen dute, beraz sartu dena lehen aldian:
   - zer aldatu den, irakurketak (zenbakiak, aurretik eta ondoren), proba finkatzaileen izenak, eta zer *ez* den probatu;
   - `Changelog:` lerro bakar batekin (edo `none` dokumentazio/probetarako);
   - `Fixes #N` (edo `Refs #N` lan partzialerako);
   - `Process change: yes` prozesu-fitxategi bat ukitu baduzu (`AGENTS.md`, `.claude/`, `xtask/`, proba-atearen scriptak);
   - **aurreko/ondorengo pantaila-argazkiak** erabiltzaile-interfazearen edozein aldaketa ikusgarritarako, irudi gisa zure fork-eko irudiak soilik dituen adar batean (inoiz ez PRaren adarrean bertan);
   - arrazoi bat goi-mailako proba-bitar berri bakoitzerako (edo gehitu proba lehendik dagoen multzo batera).
6. **Markatu prest dagoela** proba-atea berdea eta deskribapena osatuta daudenean.
7. **Berrikuspena.** Proiektuaren berrikusleek egiaztatzen dute: `main` adarrarekin batuta konpilatzen dute, ukitzen dituen probak exekutatzen dituzte eta proiektuaren arauen arabera irakurtzen dute. Postprozesatutako G kodean, talketan, simulazioan edo geometrian eragin dezaketen aldaketek segurtasun-berrikuspen sakonagoa jasotzen dute. Aurkikuntzak PR iruzkin gisa itzultzen dira; konpondu adar berean push arrunt batekin (inoiz ez force-push).
8. **Batzea.** Berrikuspena garbi dagoenean, mantentzaileek batzen dute. `main` aurrera egin bada eta zure PRak gatazkak baditu, batu `main` zure adarrean eskatzen dizutenean - ez duzu batze bakoitzaren atzetik ibili behar.

**Serie bat bere formarekin hasten da.** Ezaugarri batek elkarren gainean pilatutako hainbat PR behar baditu, ireki lehenengoa lehenik eta esan serie bat hasten duela. Beste batzuek oinarri hartuko duten forma bat ezartzen duenean (mota bat, fitxategi-formatu bat, API bat, proiektu-fitxategiko eremu bat), diseinu-berrikuspena jasotzen du geroko zatiak sartu aurretik - bost PR berregitea baino merkeagoa da.

Paperak falta izatea (pantaila-argazkiak, `Process change:`, `Changelog:`) da bigarren berrikuspen-itzuli baten arrazoirik ohikoena. Deskribapenean emandako hamar segundok berriro berrikusteko ordu bat aurrezten dute.

## Aholkuak eta tranpak

- **Diskoa.** Worktree bakoitzak bere `target/` du: 10-25 GB konpilazio arrunt baterako, eta 150-200 GB release moduko proba astunen ildoak bertan exekutatu ondoren. Kendu worktree bat haren PRa batutakoan (`git worktree remove`), eta zaindu leku librea hainbat agente exekutatzen badituzu.
- **Konpilazio-cachea.** [sccache](https://github.com/mozilla/sccache) tresnak worktree berri bat merke bihurtzen du: `cargo xtask gate` komandoak automatikoki erabiltzen du `PATH` aldagaian dagoenean. Ez ezarri inoiz `CARGO_TARGET_DIR` (worktreeen arteko cachea hausten du eta aldibereko konpilazioen crate-ak nahasten ditu). Konpilazioak zintzilik geratzen badira, baliteke sccache zerbitzari bat trabatuta egotea: `sccache --stop-server` eta konpilatu berriro.
- **Proba-ate bakarra checkout bakoitzeko.** Ez egin pull eta ez aldatu adarrez checkout batean proba-ate bat bertan exekutatzen ari den bitartean; eman aldibereko lan bakoitzari bere worktree-a.
- **Komando luzeak.** Konpilazioek eta proba-ateek minutuak behar dituzte. Exekutatu atzeko planoan (edo azpiagente batean), saioa blokeatu beharrean.
- **Zureak ez diren hutsegiteak.** Proba astun batek huts egiten badu, egiaztatu lehenik `main` adar hutsean: `main` adarrean ere gertatzen den hutsegite batek ez du zure PRa blokeatzen.
- **Windows.** Biltegiak LF lerro-amaierak finkatzen ditu (`.gitattributes`). GPU bidezko UI probak ezegonkorrak izan daitezke GPU hibridoko ordenagailu eramangarrietan (bi egokitzaile grafiko).
- **macOS.** APFS bolumen lehenetsiak ez ditu maiuskulak eta minuskulak bereizten: izenak maiuskula/minuskuletan soilik desberdinak dituzten fitxategiak sortzen dituzten probek beste portaera bat dute han.

## Ordenagailu bat baino gehiago

Agenteak ondo hedatzen dira hainbat makinatara, bakoitzak bere lan-multzo txikia exekutatzen badu:

- **Ilara bat makina bakoitzeko.** Lanen testu-fitxategi bat (`work N`, `review N`, `fixup N`) eta aldibereko lanen gehieneko kopuru bat; begizta batek hurrengo lana abiarazten du tarte bat libratzen denean. Koordinatzaile-saio batek SSH bidez hornitzen ditu ilarak.
- **Worktree bat eta `target/` bat lan bakoitzeko.** Partekatutako konpilazio-direktorioek elkar hondatzen dute.
- **Saihestu lan bikoiztua.** Berrikuspen bat edo konponketa bat ilaran jarri aurretik, egiaztatu beste makinarik ez dagoela dagoeneko PR eta commit bererako bat exekutatzen. Worktree berean dauden bi berrikuslek elkarren lana gainidazten dute.
- **Egokitu lana makinari.** PR handiak (1,000+ (mila edo gehiago) proba-urratseko gate-ak) makina azkarrenetan egin behar dira; berrikuspen txikiak edozein makinatan exekutatzen dira.
- **Dosifikatu harpidetzak.** Eman AI plan bakoitzari asteko aurrekontu bat eta banatu aste osoan, egun lanpetu batek agor ez dezan; bidali lan merkeak (triajea, issueen errepasoak, ikerketa) modelo merkeagoetara.

## Azpiagenteak erabiltzea

- Utzi **azpiagenteei** gate-ak, berrikuspenak eta ikerketak egiten, saio nagusiak planifikatzen jarraitzen duen bitartean; haien emaitzak laburpen labur gisa itzultzen dira.
- **Ez berrikusi inoiz zure aldaketa** hura idatzi duen agentearekin: berrikusle independente batek egilearen testuinguruak ezkutatzen duena aurkitzen du.
- Erabili **modelo indartsuagoa segurtasun-mailako lanetarako** (erremintaren ibilbideak, postprozesatzaileak, simulazioa, geometria) eta merkeagoak paperen egiaztapenetarako eta triajerako.
- Eman azpiagenteei jarraibide zehatzak: issuearen edo PRaren zenbakia, zer egiaztatu behar den eta zer ez den ukitu behar.

## Ez zara programatzailea? Agenterik gabe laguntzeko moduak

### Issueak dira egiteke dauden lanen zerrenda

CamCraft-eko lan bakoitza [GitHub-eko issue](https://github.com/NeoTech/Camcraft/issues) ireki bat da: akatsak, funtzionalitateak, ikerketa, dokumentazioa. Ez dago aparteko bide-orririk. Horrek esan nahi du issueen zerrendan egiten dela ekarpena, baita koderik idatzi gabe ere:

- **Irakurri eta iruzkindu.** "Nik ere ikusten dut hau, <machine> makinan, X bertsioan" bezalako iruzkin batek edo arazoa erakusten duen modelo batek issue bat konpontzen errazagoa egiten du eta lehentasunean gora eramaten du.
- **Sortu issue onak.** Erabili txantiloiak (akatsa, erremintaren ibilbidea, UI/UX, funtzionalitatea). Akats-txosten on batek hau dauka: zer egin duzun, zer gertatu den, zer espero zenuen, CamCraft-en bertsioa, zure makina eta kontrolagailua, eta proiektu-fitxategia (`.cc`) edo modeloa, partekatu badezakezu. Arazo bat issue bakoitzeko.
- **Egiaztatu konponketak.** Issue batek "fixed in PR #N" (PR horretan konponduta) dioenean, zure makinan probatzea eta emaitza iruzkintzea benetako laguntza da.

### Lagundu diseinuekin

Proba-piezak baliotsuak dira: benetako formek benetako akatsak aurkitzen dituzte. Piezak diseinatzen badituzu (SolidCraft-en edo beste edozein CADetan):

- Partekatu **zure** modeloak, edo lizentziak horretarako baimena ematen dutenak, arazoa erakusten duten issuearekin batera (erantsi STEP bat, edo `.cc` proiektua modeloarekin).
- Mota onena hau da: "erraza izan beharko lukeen baina CamCraft-ek ukatzen duen edo gaizki ebakitzen duen" pieza. Esan zer gertatzea espero zenuen.
- Ez igo hornitzaileen CADik, ez lizentziak partekatzea debekatzen duen deskargatutako modelorik; horren ordez, deskribatu forma.

## CNC makina bat dut: nola jarriko dut lanean CamCraft-en?

1. **Egiaztatu zer dagoen.** CamCraft-ek makina-fitxategiak dakartza [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) karpetan, eta postprozesatzaileak (G kode dialektoak) [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts) karpetan: Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak eta gehiago. Zure kontrolagailuaren dialektoa hor badago, aukeratu antzeko makina-fitxategi bat eta ezarri zure makinaren ibiltarteak; gaur bertan has zaitezke.
2. **Zure CNC makina falta bada**, ireki issue bat (edo galdetu Discord-en) `Machine: <make model>` izenburuarekin eta datu hauekin:
   - kontrolagailua eta haren bertsioa (adibidez "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - ibiltartea X, Y eta Z ardatzetan, eta hazbeteak edo mm;
   - ardatz nagusiaren biraketa-abiaduraren tartea, erreminta-aldagailua edo eskuzko aldaketak, hozgarria, haztagailua;
   - zein pieza-zero (work offset: G54...) erabiltzen dituzun;
   - kontrolagailuak onartzen duela jakina den programa labur bat, zuk eskuz idatzia edo kontrolagailuaren eskuliburutik hartua.
3. **Lehen ebaketa airean egiten da, materialik ukitu gabe.** Exekutatu programa berri bakoitza piezaren gainetik (edo kontrolagailuaren simulagailuan) metala edo egurra ebaki aurretik, eta eman kontrolagailuak egin duenaren berri: alarmak, zein lerrotan gelditu den, ustekabeko edozer.

## Gela garbia: zer erabil dezakegun eta zer ez

CamCraft gela garbiko (clean-room) proiektu bat da: estandar publikoetatik, kontrolagailuen eta makinen eskuliburuetatik, mekanizazioari buruzko ezagutza orokorretik eta gure probetatik soilik eraikitzen da; inoiz ez beste CAM produktu baten kodetik edo irteeratik. Horri esker, proiektua aske erabil eta parteka daiteke. Praktikan:

- **Ongi etorriak:** zure modeloak eta proiektu-fitxategiak; zuk eskuz idatzitako programak; kontrolagailuen eta makinen eskuliburuak; G kodearen erreferentzia publikoak (RS-274, ISO 6983); zure makinatik hartutako neurketak eta argazkiak.
- **Mesedez, ez bidali:** beste CAM programa batek (adibidez Fusion 360 edo HSMWorks) sortutako G koderik edo postprozesatzailerik, haien erreminta-liburutegirik, haien elkarrizketa-koadroen pantaila-argazkirik edo haien laguntzatik kopiatutako testurik. "Honela ikusi beharko litzateke" esateko adibide gisa ere ezin dugu irakurri. Horren ordez, deskribatu zure hitzekin nahi duzun portaera.

## Zure agenteak kodearekin ez ezik, beste gauza askorekin ere laguntzen du

Galdetu agenteari, hitz arruntekin, zerbaitek trabatzen zaituen bakoitzean:

- **Urrats bat azaltzea.** "Zer egiteko eskatzen dit berrikuspen-iruzkin honek?", "Zer esan nahi du errore honek?", "Azaldu iezadazu issue hau urratsez urrats."
- **Pantaila-argazkiak.** Pantaila-argazki bat moztu dezake axola duen zatira, edo CamCraft-en panel bat errendatu pantailarik gabe, interfazearen proba-tresneriaren bidez; erabilgarria da interfaze-aldaketa batek behar dituen aurreko/ondorengo irudietarako.
- **Idatzi.** Bihurtu ikusi duzuna akats-txosten argi, PR deskribapen edo iruzkin, berrikusleek bilatzen dituzten xehetasunekin.
- **Zure ordez eskuliburua irakurtzea.** Aurkitu zure kontrolagailuaren eskuliburuko axola duen atala, edo egiaztatu G kodezko programa labur bat lerroz lerro.
- **Egiaztatu bidali aurretik.** "Nire PRaren deskribapenak ba al du berrikusleek nahi duten guztia?"

## Zerbait argi ez badago

1. Galdetu lehenik zure agenteari: proiektuaren arauak irakurri ditu.
2. Galdetu [CamCraft-en Discord-ean](https://discord.gg/bBWjkAgX5). Ez dago galdera txikiegirik.
3. Orri hau edo gida argi ez badago, akats bat da: esan Discord-en edo ireki issue bat. Nahiago dugu dokumentazioa konpondu laguntzaile bat galdu baino.

## Denok gara boluntarioak

Hemen bakoitzak bere denbora ematen du, eta ekarpen txiki guztiek laguntzen dute: iruzkin batek, zure makinan egindako proba batek, idazketa-akats baten zuzenketak, akats bat erakusten duen modelo batek, PR batek. Izan pazientzia: berrikuspen batek ordu batzuk edo egun bat har dezake. Izan atsegina: pentsatu asmo ona dagoela, eskerrak eman jendeari eta egin iruzkinak lanari buruz, ez pertsonari buruz. Laguntzaile berriak beti dira ongi etorriak.

## Ohiko galderak

**Ez dakit Rust. Hala ere lagun al dezaket?** Bai. Agenteak idazten du Rust kodea; zuk gidatu egiten duzu, irakurri zer dioen egin duela, eta egiaztatu emaitzak issueak eskatzen duena egiten duela. Laguntza-modu askok ez dute batere koderik behar: konpilazio bat zure benetako makinan eta kontrolagailuan probatzea, modelo bat eta gaizki atera den G kodea bidaltzea, postprozesatzaile bat zure kontrolagailuaren eskuliburuarekin alderatuz egiaztatzea, bertsio bat probatzea eta zerk nahastu zaituen esatea, edo gida hobetzea.

**AGENTS.md luzea da. Irakurri egin behar al dut?** Ez, zure agenteak irakurtzen du. Hasi goiko "Zure lehen ordua" atalarekin. Berrikuspen batek zerbait eskatzen duenean, iruzkinak esaten du zer eta zergatik.

**Beldur naiz zerbait hondatuko ote dudan.** Ezin duzu `main` hondatu: aldaketa oro PR batetik, berrikuspen batetik eta probetatik pasatzen da, eta ezer ez da makina batera iristen hori gabe. Ezertara iristen ez den zirriborro-PR batek ez du ezer kostatzen; itxi eta saiatu beste issue batekin.

**Nire agentea norabide okerrean joan da.** Gelditu, begiratu zer aldatu duen (`git diff`), eta bideratu berriro edo hasi hutsetik adar berri batean. Mantendu issueak txikiak: akats bat, PR bat.

**Zenbat kostatzen da, eta zenbat denbora eskatzen du?** Konponketa txiki bat normalean agente-saio bat eta zure arretaren ordu bat edo bi izaten da, egun batean zehar banatuta (berrikuspena beste gauza batzuk egiten dituzun bitartean gertatzen da). Hasieran, aukeratu `effort:low` edo `effort:medium` etiketako issueak; horiek gastatzen dute gutxien zure AI planetik.

**Nire ordenagailua txikia edo motela da.** Landu issue bat aldi bakoitzean, worktree bakarrean, instalatu sccache, eta kendu worktree-ak haien PRak bateratu ondoren. Probatzeak eta berri emateak kodeak adina laguntzen dute.

**CNC makina bat dut, baina garapen-ingurunerik ez.** CNC makinen jabeak laguntzaile erabilgarrienetakoak dira: benetako kontrolagailuek probek harrapatu ezin dutena harrapatzen dute. Ikus goiko "CNC makina bat dut" atala, eta esan Discord-en zer duzun; egiaztatzeko programa txikiak bidaltzen ditugu (beti lehenik airean edo dry run moduan exekutatu).

**Gainezka eginda nago. Nondik hasi ere?** Agurtu Discord-en eta esaguzu zer duzun eta zer gustatzen zaizun. Norbaitek gauza txiki bat erakutsiko dizu. Hemengo ekarpen-egile guztiak issue txiki batekin hasi ziren.

## Non hitz egin

- [CamCraft-en Discord-a](https://discord.gg/bBWjkAgX5): galderak, proba-makinak, koordinazioa.
- [craftydevs.org](https://www.craftydevs.org/): CamCraft eta SolidCraft, kode irekiko CAM eta CAD bikotea, proiektu bakoitzaren gunerako, GitHub-erako eta egoera-panelerako estekekin.

Eskerrik asko SolidCraft-en ekarpen-egileentzako gidari; hango "begiratu lehenik zer dagoen irekita", "minutu gutxian martxan" eta "serie baten lehen PRa" ideiak hona egokitu ditugu (Apache-2.0).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
