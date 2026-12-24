+++
title = "Col·laborar amb agents d'IA"
description = "Primers passos amb Claude Code a CamCraft, el recorregut des de l'issue fins a la fusió, i què hem après executant agents en diverses màquines."
weight = 5
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

La majoria dels canvis de CamCraft els escriuen agents de programació d'IA (Claude Code, Codex i altres) que els col·laboradors executen a les seves pròpies màquines. Aquesta pàgina és la part pràctica: com començar, com avança la feina des d'un issue fins a `main`, i els paranys amb què hem topat. Les regles pròpiament dites són a [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); quan aquesta pàgina i `AGENTS.md` difereixen, `AGENTS.md` té raó.

Les preguntes i la coordinació es fan al [Discord de CamCraft](https://discord.gg/bBWjkAgX5).

## La primera hora

1. **Saludeu** al [Discord de CamCraft](https://discord.gg/bBWjkAgX5): quina màquina CNC teniu i en què us agradaria treballar.
2. **Què us cal:**
   - un compte de GitHub i el [GitHub CLI](https://cli.github.com/) amb la sessió iniciada (`gh auth login`): els agents el fan servir per llegir issues i obrir PR;
   - [Rust](https://rustup.rs/) estable i `git`; a Linux, la compilació de la interfície gràfica també necessita `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` i `libx11-dev` (noms de Debian/Ubuntu);
   - un agent de programació d'IA. Claude Code necessita un pla de pagament de Claude o crèdits d'API; un pla Pro n'hi ha prou per començar, i un ús més intens demana un pla Max. Altres agents (Codex i similars) també funcionen: llegeixen el mateix `AGENTS.md`;
   - espai lliure al disc: uns 30 GB per començar, més per cada worktree addicional (vegeu més avall).
3. **Fork, clonatge, compilació:** feu un fork de `NeoTech/Camcraft` a GitHub, cloneu el vostre fork, afegiu l'original com a `upstream` i, després, vegeu com s'executa:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   La primera compilació triga una estona; les següents són ràpides. L'skill `/fork-sync` manté el `main` i els fitxers de procés del vostre fork al dia respecte del projecte.
4. **Trobeu un primer issue:** errors oberts, no reclamats i amb una etiqueta d'esforç petit: [errors P3/P7, esforç baix o mitjà](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Llegiu l'issue i els seus comentaris i, després, reclameu-lo amb un comentari.
5. **Demaneu al vostre agent que ho faci:** a Claude Code, `/work-issue <number>` executa tot el recorregut descrit més avall. Llegiu el seu PR en esborrany abans de marcar-lo com a llest.

## Primers passos amb Claude Code

1. Instal·leu [Claude Code](https://claude.com/claude-code) i una cadena d'eines estable de Rust; després, feu un fork del repositori i cloneu-lo.
2. Inicieu Claude Code al clon. Llegeix `AGENTS.md` automàticament, i les skills del projecte que hi ha a `.claude/skills/` estan disponibles com a ordres amb barra:
   - `/work-issue`: reclama un issue, crea una branca a partir de l'últim `main`, corregeix-lo amb una prova que fixi el comportament, executa el gate ràpid i obre un PR en esborrany.
   - `/gh-issues`: llegeix, crea i actualitza issues tal com el projecte espera.
   - `/gate`: executa un nivell del gate de proves.
3. Opcional: CamCraft té un servidor MCP (`camcraft-cli mcp`), de manera que un agent pot manejar un document CAM sense interfície gràfica per reproduir un error o comprovar un resultat ([IA i automatització](@/guide/automate/ai.md)).

Una bona primera tasca és un issue `P3` o `P7` amb `effort:low` o `effort:medium`. Els errors (`P1`-`P3`) sempre són els més benvinguts.

## Des de l'issue fins a `main`

1. **Primer mireu què hi ha obert.** Abans de començar, cerqueu entre els PR i els issues oberts el mateix canvi: un altre número per al mateix error, o un PR que canviï els mateixos fitxers (`gh pr list --state open --json number,title,files`). Si algú ja el té, comenteu-hi en lloc de començar una segona còpia: dos PR per a un mateix canvi no poden entrar tots dos.
2. **Trieu i reclameu.** Els issues oberts són la llista de feina, ordenada per prioritat (`P1` primer; `P?` està en pausa, no el toqueu). Reclameu un issue amb el comentari `claimed: <who> · <plan>`: un comentari és una reclamació. Llegiu primer els comentaris: la reclamació vigent d'una altra persona vol dir que l'issue ja està agafat.
3. **Creeu la branca a partir de l'últim `main`**, un issue per branca i, idealment, un worktree de git per issue.
4. **Corregiu amb una prova que fixi el comportament**: una prova que falla abans de la correcció i que se supera després. Executeu el gate ràpid: `cargo xtask gate quick --base main`.
5. **Obriu un PR en esborrany.** Els revisors comproven la descripció, així que incloeu-hi tot des del primer moment:
   - què ha canviat, les lectures (xifres, abans i després), els noms de les proves que fixen el comportament i què *no* s'ha exercitat;
   - `Changelog:` amb una línia (o `none` per a documentació/proves);
   - `Fixes #N` (o `Refs #N` per a una feina parcial);
   - `Process change: yes` si heu tocat un fitxer de procés (`AGENTS.md`, `.claude/`, `xtask/`, els scripts del gate);
   - **captures de pantalla d'abans i després** per a qualsevol canvi visible a la interfície d'usuari, com a imatges en una branca del vostre fork que només contingui imatges (mai a la mateixa branca del PR);
   - un motiu per a qualsevol nou binari de proves de primer nivell (o afegiu la prova a un conjunt existent).
6. **Marqueu-lo com a llest** quan el gate estigui en verd i la descripció sigui completa.
7. **Revisió.** Els revisors del projecte el comproven: el compilen fusionat amb `main`, executen les proves afectades pel PR i el llegeixen d'acord amb les regles del projecte. Els canvis que poden afectar el codi G generat pel postprocessador, les col·lisions, la simulació o la geometria passen una revisió de seguretat més a fons. Les observacions arriben com un comentari al PR; corregiu-les a la mateixa branca amb un push normal (no feu mai un force-push).
8. **Fusió.** Quan la revisió és neta, els mantenidors el fusionen. Si `main` ha avançat i el vostre PR té conflictes, fusioneu `main` a la vostra branca quan us ho demanin: no cal que aneu al darrere de cada fusió.

**Una sèrie comença per la seva forma.** Si una funcionalitat necessita diversos PR apilats, obriu primer el primer i indiqueu que comença una sèrie. Quan estableix una forma sobre la qual altres construeixen (un tipus, un format de fitxer, una API, un camp del fitxer de projecte), passa una revisió de disseny abans que entrin les parts posteriors: surt més barat que refer cinc PR.

La documentació que falta (captures de pantalla, `Process change:`, `Changelog:`) és el motiu més freqüent d'una segona ronda de revisió. Deu segons dedicats a la descripció estalvien una hora de nova revisió.

## Consells i paranys

- **Disc.** Cada worktree té el seu propi `target/`: 10-25 GB per a una compilació normal, i 150-200 GB un cop s'hi han executat les tandes de proves pesades en mode release. Elimineu un worktree quan el seu PR s'hagi fusionat (`git worktree remove`), i vigileu l'espai lliure si executeu diversos agents.
- **Memòria cau de compilació.** [sccache](https://github.com/mozilla/sccache) fa que un worktree nou surti barat: `cargo xtask gate` l'utilitza automàticament quan és al `PATH`. No definiu mai `CARGO_TARGET_DIR` (trenca la memòria cau entre worktrees i barreja crates entre compilacions simultànies). Si les compilacions es queden penjades, pot ser que un servidor sccache estigui encallat: `sccache --stop-server` i torneu a compilar.
- **Un gate per checkout.** No feu pull ni canvieu de branca en un checkout mentre s'hi executa un gate; doneu a cada tasca simultània el seu propi worktree.
- **Ordres llargues.** Les compilacions i els gates triguen minuts. Executeu-los en segon pla (o en un subagent) en lloc de bloquejar la sessió.
- **Errors que no són vostres.** Si falla una prova pesada, comproveu-la primer en `main` sense cap canvi: un error que també es produeix a `main` no bloqueja el vostre PR.
- **Windows.** El repositori fixa els finals de línia LF (`.gitattributes`). Les proves d'interfície amb GPU poden ser inestables en portàtils amb GPU híbrida (dos adaptadors gràfics).
- **macOS.** El volum APFS per defecte no distingeix entre majúscules i minúscules: les proves que creen fitxers amb noms que només es diferencien per les majúscules i minúscules s'hi comporten de manera diferent.

## Més d'un ordinador

Els agents escalen bé entre màquines si cadascuna executa el seu propi grup petit de tasques:

- **Una cua per màquina.** Un fitxer de text amb tasques (`work N`, `review N`, `fixup N`) i un nombre màxim de tasques simultànies; un bucle inicia la tasca següent quan queda un lloc lliure. Una sessió coordinadora alimenta les cues per SSH.
- **Un worktree i un `target/` per tasca.** Els directoris de compilació compartits es corrompen els uns als altres.
- **Eviteu la feina duplicada.** Abans de posar a la cua una revisió o una correcció, comproveu que cap altra màquina no n'estigui executant ja una per al mateix PR i commit. Dos revisors en un mateix worktree se sobreescriuen l'un a l'altre.
- **Adapteu la tasca a la màquina.** Les PR grans (gates de 1,000+ (més de mil) passos de prova) han d'anar a les màquines més ràpides; les revisions petites es poden executar a qualsevol lloc.
- **Doseu les subscripcions.** Assigneu a cada pla d'IA un pressupost setmanal i repartiu-lo al llarg de la setmana, perquè un dia de molta feina no l'esgoti; envieu la feina barata (classificació, repassos d'incidències, recerca) a models més barats.

## Ús de subagents

- Deixeu que els **subagents** executin els gates, les revisions i la recerca mentre la sessió principal continua planificant; els seus resultats tornen en forma de resum breu.
- **No reviseu mai el vostre propi canvi** amb l'agent que l'ha escrit: un revisor independent troba allò que el context de l'autor amaga.
- Feu servir el **model més potent per a la feina del nivell de seguretat** (trajectòries de l'eina, postprocessadors, simulació, geometria) i models més barats per a les comprovacions dels requisits formals de les PR i la classificació.
- Doneu als subagents instruccions concretes: el número de la incidència o de la PR, què han de comprovar i què no han de tocar.

## No programeu? Maneres d'ajudar sense un agent

### Les incidències són la llista de feina pendent

Cada feina de CamCraft és una [incidència de GitHub](https://github.com/NeoTech/Camcraft/issues) oberta: errors, funcionalitats, recerca, documentació. No hi ha cap full de ruta a part. Això vol dir que la llista d'incidències és on arriba l'ajuda, fins i tot sense escriure codi:

- **Llegiu i comenteu.** "Jo també ho veig, a <machine>, amb la versió X" o un model que mostri el problema fan que una incidència sigui més fàcil de resoldre i la fan pujar de prioritat.
- **Obriu bones incidències.** Feu servir les plantilles (error, trajectòria de l'eina, UI/UX, funcionalitat). Un bon informe d'error conté: què heu fet, què ha passat, què esperàveu, la versió de CamCraft, la vostra màquina i el vostre control numèric, i el fitxer de projecte (`.cc`) o el model si el podeu compartir. Un sol problema per incidència.
- **Comproveu les correccions.** Quan una incidència diu "fixed in PR #N" (corregit en la PR indicada), provar-ho a la vostra màquina i comentar el resultat és una ajuda de veritat.

### Col·laboreu amb dissenys

Les peces de prova són valuoses: les formes reals troben errors reals. Si dissenyeu peces (amb SolidCraft o qualsevol CAD):

- Compartiu **els vostres propis** models, o models amb una llicència que ho permeti, a la incidència en què mostren un problema (adjunteu-hi un STEP, o el projecte `.cc` que el conté).
- La millor mena de peça és la que "hauria de ser fàcil, però CamCraft la rebutja o en fa el tall malament". Digueu què esperàveu que passés.
- No pugeu CAD de proveïdors ni models descarregats amb una llicència que prohibeixi compartir-los; en lloc d'això, descriviu la forma.

## Tinc una màquina CNC: com la faig funcionar amb CamCraft?

1. **Comproveu què hi ha.** CamCraft inclou fitxers de descripció de màquina a [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) i postprocessadors (dialectes de codi G) a [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak i més. Si el dialecte del vostre control numèric hi és, trieu un fitxer de descripció d'una màquina semblant i definiu els vostres recorreguts: podeu començar avui mateix.
2. **Si la vostra màquina CNC no hi és**, obriu una incidència (o pregunteu a Discord) amb el títol `Machine: <make model>` i amb:
   - el control numèric i la seva versió (per exemple "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - el recorregut en X, Y i Z, i polzades o mm;
   - el rang de velocitat de gir del capçal, canviador d'eines o canvis manuals, refrigerant, palpador;
   - quins decalatges d'origen feu servir (G54...);
   - un programa curt que se sàpiga que el control numèric accepta, escrit a mà per vosaltres o tret del manual del control numèric.
3. **El primer tall és un tall en buit.** Executeu cada programa nou per damunt de la peça (o al simulador del control numèric) abans de tallar metall o fusta, i informeu del que ha fet el control numèric: alarmes, la línia on s'ha aturat, qualsevol cosa inesperada.

## Sala neta (clean room): què podem fer servir i què no

CamCraft és un projecte de sala neta (clean room): es construeix només a partir de normes públiques, manuals de controls numèrics i de màquines, coneixements generals de mecanització i les nostres pròpies proves, mai a partir del codi o de la sortida d'un altre producte CAM. Això manté el projecte lliure per fer-lo servir i compartir-lo. A la pràctica:

- **Són benvinguts:** els vostres propis models i fitxers de projecte; programes que hàgiu escrit a mà; manuals de controls numèrics i de màquines; referències públiques de codi G (RS-274, ISO 6983); mesures i fotos de la vostra pròpia màquina.
- **Si us plau, no envieu:** codi G ni postprocessadors generats per un altre programa CAM (per exemple Fusion 360 o HSMWorks), les seves biblioteques d'eines, captures de pantalla dels seus diàlegs ni text copiat de la seva ajuda. No ho podem llegir, ni tan sols com a exemple de "així és com hauria de ser". En lloc d'això, descriviu amb les vostres paraules el comportament que voleu.

## El vostre agent ajuda amb més que codi

Pregunteu-li, amb paraules senzilles, sempre que alguna cosa us encalli:

- **Expliqueu-me un pas.** "Què em demana que faci aquest comentari de la revisió?", "Què vol dir aquest error?", "Guia'm pas a pas per aquesta incidència."
- **Captures de pantalla.** Pot retallar una captura de pantalla a la part que interessa, o renderitzar un tauler de CamCraft sense pantalla mitjançant l'entorn de proves de la interfície d'usuari: va bé per a les imatges d'abans i després que necessita un canvi a la interfície.
- **Que us ho redacti.** Pot convertir el que heu vist en un informe d'error clar, una descripció de PR o un comentari, amb els detalls que busquen els revisors.
- **Que us llegeixi el manual.** Pot trobar la part del manual del vostre control numèric que interessa, o comprovar línia per línia un programa curt de codi G.
- **Comproveu abans d'enviar.** "El cos de la meva PR té tot el que volen els revisors?"

## Si alguna cosa no és clara

1. Pregunteu primer al vostre agent: ha llegit les regles del projecte.
2. Pregunteu al [Discord de CamCraft](https://discord.gg/bBWjkAgX5). Cap pregunta no és massa petita.
3. Si aquesta pàgina o la guia no són clares, això és un error: digueu-ho a Discord o obriu una incidència. Preferim corregir la documentació que perdre algú que ens ajuda.

## Tots som voluntaris

Aquí tothom hi dedica el seu propi temps, i tot ajuda: un comentari, una prova a la vostra màquina, la correcció d'una errada tipogràfica, un model que mostra un error, una PR. Tingueu paciència: una revisió pot trigar unes hores o un dia. Sigueu amables: pressuposeu bona intenció, doneu les gràcies i feu que els comentaris tractin de la feina, no de la persona. Els nous col·laboradors sempre són benvinguts.

## Preguntes freqüents

**No sé Rust. Puc ajudar igualment?** Sí. L'agent escriu el Rust; vosaltres el dirigiu, llegiu el que diu que ha fet i comproveu que el resultat fa el que demana la incidència. Molta ajuda no necessita gens de codi: provar una compilació a la vostra màquina i control numèric reals, enviar un model i el codi G que ha anat malament, comprovar un postprocessador amb el manual del vostre control numèric, provar una versió publicada i dir què us ha confós, o millorar la guia.

**AGENTS.md és llarg. L'he de llegir?** No: el llegeix el vostre agent. Comenceu per "La vostra primera hora", més amunt. Quan una revisió demana alguna cosa, el comentari diu què i per què.

**Em fa por trencar alguna cosa.** No podeu trencar `main`: cada canvi passa per una PR, una revisió i les proves, i res no arriba a una màquina sense això. Una PR en esborrany que no arriba enlloc no costa res; tanqueu-la i proveu una altra incidència.

**El meu agent ha anat en la direcció equivocada.** Atureu-lo, mireu què ha canviat (`git diff`) i reconduïu-lo o torneu a començar en una branca nova. Feu que les incidències siguin petites: un error, una PR.

**Quant costa, i quant de temps cal?** Una correcció petita sol ser una sessió d'agent i una o dues hores de la vostra atenció repartides al llarg d'un dia (la revisió es fa mentre vosaltres feu altres coses). Al principi, trieu incidències `effort:low` o `effort:medium`; són les que gasten menys del vostre pla d'IA.

**El meu ordinador és petit o lent.** Treballeu en una sola incidència alhora en un sol worktree, instal·leu sccache i elimineu els worktrees després que se'n fusionin les PR. Provar i informar ajuda tant com el codi.

**Tinc una màquina CNC però cap entorn de desenvolupament.** Els propietaris de màquines CNC són dels col·laboradors més útils: els controls numèrics reals detecten allò que les proves no poden detectar. Vegeu "Tinc una màquina CNC", més amunt, i digueu a Discord què teniu; enviem programes petits perquè els comproveu (feu sempre primer un tall en buit o una prova en buit).

**Estic aclaparat. Per on començo?** Saludeu a Discord i expliqueu-nos què teniu i amb què gaudiu. Algú us indicarà una cosa petita. Tots els col·laboradors d'aquí van començar amb una incidència petita.

## On parlar

- [Discord de CamCraft](https://discord.gg/bBWjkAgX5): preguntes, màquines de prova, coordinació.
- [craftydevs.org](https://www.craftydevs.org/): CamCraft i SolidCraft, la parella CAM i CAD de codi obert, amb enllaços al lloc web, al GitHub i al tauler d'estat de cada projecte.

Gràcies a la guia per a col·laboradors de SolidCraft, de la qual hem adaptat aquí les idees "mireu primer què hi ha obert", "en marxa en pocs minuts" i "la primera PR d'una sèrie" (Apache-2.0).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
