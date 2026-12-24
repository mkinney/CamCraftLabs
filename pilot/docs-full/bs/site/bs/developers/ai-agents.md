+++
title = "Doprinošenje uz pomoć AI agenata"
description = "Prvi koraci s Claude Code na CamCraftu, tok od issuea do spajanja (merge) i ono što smo naučili pokrećući agente na više računara."
weight = 5
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Većinu izmjena u CamCraftu pišu AI agenti za programiranje (Claude Code, Codex i drugi) koje saradnici pokreću na vlastitim računarima. Ova stranica je praktična strana: kako početi, kako rad teče od issuea do grane `main` i na koje smo zamke naišli. Sama pravila nalaze se u [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); gdje se ova stranica i `AGENTS.md` razlikuju, tačan je `AGENTS.md`.

Pitanja i koordinacija odvijaju se na [CamCraft Discordu](https://discord.gg/bBWjkAgX5).

## Vaš prvi sat

1. **Javite se** na [CamCraft Discordu](https://discord.gg/bBWjkAgX5): koju CNC mašinu imate i na čemu biste željeli raditi.
2. **Šta vam treba:**
   - GitHub račun i [GitHub CLI](https://cli.github.com/) u koji ste prijavljeni (`gh auth login`) - agenti ga koriste za čitanje issuea i otvaranje PR-ova;
   - stabilna verzija jezika [Rust](https://rustup.rs/) i `git`; na Linuxu su za izgradnju GUI-ja potrebni i `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` i `libx11-dev` (nazivi na Debianu/Ubuntuu);
   - AI agent za programiranje. Za Claude Code potreban je plaćeni Claude plan ili API krediti; Pro plan je dovoljan za početak, a za intenzivnije korištenje potreban je Max plan. Rade i drugi agenti (Codex i slični) - čitaju isti `AGENTS.md`;
   - slobodan prostor na disku: oko 30 GB za početak, više za svaki dodatni worktree (vidi ispod).
3. **Forkajte, klonirajte, izgradite:** forkajte `NeoTech/Camcraft` na GitHubu, klonirajte svoj fork, dodajte originalni repozitorij kao `upstream`, a zatim pogledajte kako radi:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Prva izgradnja traje neko vrijeme; kasnije su brze. Skill `/fork-sync` održava granu `main` vašeg forka i procesne datoteke usklađenim s projektom.
4. **Pronađite prvi issue:** otvoreni, nepreuzeti bugovi s oznakom malog obima posla - [P3/P7 bugovi, obim posla nizak ili srednji](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Pročitajte issue i komentare na njemu, a zatim ga preuzmite komentarom.
5. **Zatražite od svog agenta da to uradi:** u Claude Code, `/work-issue <number>` izvršava cijeli tok opisan ispod. Pročitajte njegov nacrt PR-a (draft PR) prije nego što ga označite kao spreman.

## Prvi koraci s Claude Code

1. Instalirajte [Claude Code](https://claude.com/claude-code) i stabilni Rust toolchain, a zatim forkajte i klonirajte repozitorij.
2. Pokrenite Claude Code u klonu. On automatski čita `AGENTS.md`, a skillovi projekta u `.claude/skills/` dostupni su kao slash komande:
   - `/work-issue` - preuzmite jedan issue, napravite granu od najnovije grane `main`, popravite ga uz test koji fiksira ponašanje (pinning test), pokrenite brzu provjeru (quick gate) i otvorite nacrt PR-a (draft PR).
   - `/gh-issues` - čitajte, otvarajte i ažurirajte issuee onako kako projekat očekuje.
   - `/gate` - pokrenite jedan nivo testnog gatea.
3. Neobavezno: CamCraft ima MCP server (`camcraft-cli mcp`), tako da agent može upravljati CAM dokumentom bez grafičkog interfejsa kako bi reproducirao bug ili provjerio rezultat ([AI i automatizacija](@/guide/automate/ai.md)).

Dobar prvi zadatak je issue `P3` ili `P7` s oznakom `effort:low` ili `effort:medium`. Bugovi (`P1`-`P3`) uvijek su najdobrodošliji.

## Od issuea do grane `main`

1. **Prvo pogledajte šta je otvoreno.** Prije nego što počnete, pretražite otvorene PR-ove i issuee za istu izmjenu: drugi broj za isti bug ili PR koji mijenja iste datoteke (`gh pr list --state open --json number,title,files`). Ako to neko već radi, komentarišite tamo umjesto da započinjete drugu kopiju - dva PR-a za jednu izmjenu ne mogu oba biti spojena.
2. **Odaberite i preuzmite.** Otvoreni issuei su lista poslova, poredana po prioritetu (prvo `P1`; `P?` je pauziran, ne dirajte ga). Preuzmite issue komentarom `claimed: <who> · <plan>` - komentar je preuzimanje. Prvo pročitajte komentare: tuđe aktivno preuzimanje znači da je issue zauzet.
3. **Napravite granu od najnovije grane `main`**, jedan issue po grani, najbolje jedan git worktree po issueu.
4. **Popravite uz test koji fiksira ponašanje (pinning test)** - test koji pada prije popravke, a prolazi nakon nje. Pokrenite brzi gate: `cargo xtask gate quick --base main`.
5. **Otvorite nacrt PR-a (draft PR).** Recenzenti provjeravaju opis, zato već prvi put uključite sve:
   - šta se promijenilo, očitane vrijednosti (brojke, prije i poslije), nazive testova koji fiksiraju ponašanje i šta *nije* isprobano;
   - `Changelog:` s jednim redom (ili `none` za dokumentaciju/testove);
   - `Fixes #N` (ili `Refs #N` za djelimičan rad);
   - `Process change: yes` ako ste dirali procesnu datoteku (`AGENTS.md`, `.claude/`, `xtask/`, gate skripte);
   - **snimke ekrana prije/poslije** za svaku vidljivu izmjenu korisničkog interfejsa, kao slike na grani vašeg forka koja sadrži samo slike (nikada u samoj PR grani);
   - obrazloženje za svaku novu testnu binarnu datoteku najvišeg nivoa (ili dodajte test u postojeći skup testova).
6. **Označite ga kao spreman** kada je gate zelen i opis potpun.
7. **Recenzija.** Recenzenti projekta provjeravaju PR: izgrade ga spojenog s granom `main`, pokrenu testove koje dotiče i pročitaju ga u odnosu na pravila projekta. Izmjene koje mogu uticati na G-kod iz postprocesora, sudare, simulaciju ili geometriju dobijaju dublju sigurnosnu recenziju. Nalazi se vraćaju kao komentar na PR-u; popravite ih na istoj grani običnim pushom (nikada force-push).
8. **Spajanje (merge).** Kada je recenzija čista, održavaoci spajaju PR. Ako se grana `main` pomjerila i vaš PR ima konflikte, spojite granu `main` u svoju granu kada se to od vas zatraži - ne morate pratiti svako spajanje.

**Serija počinje svojim oblikom.** Ako funkcionalnost zahtijeva više PR-ova naslaganih jedan na drugi, prvo otvorite prvi i navedite da on započinje seriju. Kada on postavlja oblik na kojem drugi grade (tip, format datoteke, API, polje datoteke projekta), prolazi recenziju dizajna prije nego što kasniji dijelovi budu uključeni - to je jeftinije od prerade pet PR-ova.

Nedostajuća prateća dokumentacija (snimke ekrana, `Process change:`, `Changelog:`) najčešći je razlog za drugi krug recenzije. Deset sekundi posvećenih opisu štedi sat ponovne recenzije.

## Savjeti i zamke

- **Disk.** Svaki worktree ima vlastiti `target/`: 10-25 GB za običnu izgradnju, a 150-200 GB nakon što su se u njemu izvršile teške testne trake (heavy lanes) u release načinu. Uklonite worktree čim se njegov PR spoji (`git worktree remove`) i pratite slobodan prostor ako pokrećete više agenata.
- **Keš kompajliranja.** [sccache](https://github.com/mozilla/sccache) čini novi worktree jeftinim: `cargo xtask gate` ga automatski koristi kada se nalazi na `PATH`. Nikada ne postavljajte `CARGO_TARGET_DIR` (to kvari keš među worktreejima i miješa crate pakete između istovremenih izgradnji). Ako se izgradnje zaglave, možda je sccache server zapeo: pokrenite `sccache --stop-server` i ponovo izgradite.
- **Jedan gate po checkoutu.** Nemojte povlačiti izmjene (pull) niti mijenjati grane u checkoutu dok se u njemu izvršava gate; svakom istovremenom poslu dajte vlastiti worktree.
- **Duge komande.** Izgradnje i gateovi traju minutama. Pokrenite ih u pozadini (ili u podagentu) umjesto da blokirate sesiju.
- **Greške koje nisu vaše.** Ako neki teški test padne, prvo ga provjerite na čistoj grani `main`: greška koja se javlja i na grani `main` ne blokira vaš PR.
- **Windows.** Repozitorij fiksira LF završetke redova (`.gitattributes`). GPU testovi korisničkog interfejsa mogu biti nepouzdani na laptopima s hibridnim GPU-om (dva grafička adaptera).
- **macOS.** Zadani APFS volumen ne razlikuje velika i mala slova: testovi koji stvaraju datoteke čija se imena razlikuju samo po veličini slova tamo se ponašaju drugačije.

## Više od jednog računara

Agenti se dobro skaliraju na više računara ako svaki pokreće vlastiti mali skup poslova:

- **Red čekanja po računaru.** Tekstualna datoteka s poslovima (`work N`, `review N`, `fixup N`) i maksimalan broj istovremenih poslova; petlja pokreće sljedeći posao kada se oslobodi mjesto. Koordinatorska sesija puni redove čekanja putem SSH-a.
- **Jedan worktree i jedan `target/` po poslu.** Dijeljeni direktoriji za izgradnju kvare jedni druge.
- **Izbjegavajte dupli rad.** Prije nego što stavite recenziju ili popravku u red čekanja, provjerite da nijedan drugi računar već ne izvršava takav posao za isti PR i commit. Dva recenzenta u istom worktreeju prepisuju jedan drugom izmjene.
- **Uskladite posao s računarom.** Veliki PR-ovi (gate provjere s 1,000+ (hiljadu i više) testnih koraka) spadaju na najbrže računare; mali pregledi mogu se izvršavati bilo gdje.
- **Rasporedite potrošnju pretplata.** Svakom AI planu dodijelite sedmični budžet i rasporedite ga kroz sedmicu, tako da ga jedan naporan dan ne potroši; jeftine poslove (trijažu, prolazak kroz issuee, istraživanje) šaljite jeftinijim modelima.

## Korištenje podagenata

- Pustite da **podagenti** izvršavaju gate provjere, preglede i istraživanje dok glavna sesija nastavlja planirati; njihovi rezultati vraćaju se kao kratak sažetak.
- **Nikada ne dajte da vlastitu izmjenu pregleda** agent koji ju je napisao - nezavisni recenzent pronalazi ono što autorov kontekst skriva.
- Koristite **jači model za posao sigurnosnog nivoa** (putanja alata, postprocesori, simulacija, geometrija), a jeftinije za provjere papirologije i trijažu.
- Zadatke za podagente pišite konkretno: broj issuea ili PR-a, šta treba provjeriti i šta ne smiju dirati.

## Niste programer? Kako pomoći bez agenta

### Issuei su spisak posla koji čeka

Svaki zadatak na projektu CamCraft je otvoreni [GitHub issue](https://github.com/NeoTech/Camcraft/issues): greške, funkcije, istraživanje, dokumentacija. Ne postoji zaseban plan razvoja. To znači da pomoć stiže upravo na listu issuea, čak i bez pisanja koda:

- **Čitajte i komentarišite.** „I ja ovo vidim, na <machine>, u verziji X“ ili model koji pokazuje problem olakšavaju rješavanje issuea i podižu mu prioritet.
- **Prijavljujte kvalitetne issuee.** Koristite predloške (greška, putanja alata, UI/UX, funkcija). Dobra prijava greške sadrži: šta ste uradili, šta se desilo, šta ste očekivali, verziju programa CamCraft, vašu mašinu i upravljačku jedinicu, te projektnu datoteku (`.cc`) ili model ako ga možete podijeliti. Jedan problem po issueu.
- **Provjerite ispravke.** Kada u issueu piše "fixed in PR #N" (ispravljeno u tom PR-u), stvarna je pomoć ako to isprobate na svojoj mašini i u komentaru napišete rezultat.

### Doprinesite svojim dizajnima

Probni dijelovi su dragocjeni: stvarni oblici otkrivaju stvarne greške. Ako konstruišete dijelove (u programu SolidCraft ili bilo kojem CAD-u):

- Podijelite **vlastite** modele, ili one čija licenca to dozvoljava, uz issue u kojem pokazuju problem (priložite STEP ili `.cc` projekat koji ga sadrži).
- Dio koji bi „trebao biti jednostavan, ali ga CamCraft odbija ili na njemu napravi pogrešan rez“ najbolja je vrsta primjera. Napišite šta ste očekivali da se desi.
- Nemojte otpremati CAD datoteke dobavljača ni preuzete modele čija licenca zabranjuje dijeljenje; umjesto toga opišite oblik.

## Imam CNC mašinu - kako da proradi u programu CamCraft?

1. **Provjerite šta već postoji.** CamCraft isporučuje datoteke s opisom mašine u [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) i postprocesore (dijalekte G-koda) u [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak i druge. Ako je tu dijalekt vaše upravljačke jedinice, odaberite sličnu datoteku s opisom mašine i postavite hod osa svoje mašine - možete početi već danas.
2. **Ako vaše CNC mašine nema**, otvorite issue (ili pitajte na Discordu) s naslovom `Machine: <make model>` i navedite:
   - upravljačku jedinicu i njenu verziju (na primjer „Mach3“, „LinuxCNC 2.9“, „Fanuc 0i-MF“);
   - hod po osama X, Y i Z, te da li su jedinice inči ili mm;
   - raspon broja obrtaja vretena, izmjenjivač alata ili ručnu izmjenu, rashladno sredstvo, sondu;
   - koje nulte tačke radnog predmeta koristite (G54...);
   - kratak program za koji se zna da ga upravljačka jedinica prihvata, a koji ste napisali ručno ili preuzeli iz priručnika upravljačke jedinice.
3. **Prvi rez je rez u prazno.** Svaki novi program izvršite iznad dijela (ili u simulatoru upravljačke jedinice) prije nego što režete metal ili drvo, i javite šta je upravljačka jedinica uradila - alarme, liniju na kojoj je stala, sve neočekivano.

## Čista soba (clean room): šta možemo, a šta ne možemo koristiti

CamCraft je projekat po principu čiste sobe (clean room): izgrađen je isključivo na osnovu javnih standarda, priručnika za upravljačke jedinice i mašine, općeg znanja o mašinskoj obradi i naših vlastitih testova - nikada na osnovu koda ili izlaza drugog CAM proizvoda. Zahvaljujući tome projekat se može slobodno koristiti i dijeliti. U praksi:

- **Dobrodošlo je:** vaši vlastiti modeli i projektne datoteke; programi koje ste napisali ručno; priručnici za upravljačke jedinice i mašine; javne reference za G-kod (RS-274, ISO 6983); mjerenja i fotografije s vaše vlastite mašine.
- **Molimo vas da ne šaljete:** G-kod ili postprocesore koje je napravio drugi CAM program (na primjer Fusion 360 ili HSMWorks), njihove biblioteke alata, snimke ekrana njihovih dijaloga ni tekst kopiran iz njihove pomoći. Ne možemo ga čitati čak ni kao primjer „ovako bi trebalo izgledati“. Umjesto toga, svojim riječima opišite ponašanje koje želite.

## Vaš agent ne pomaže samo s kodom

Pitajte ga, običnim riječima, kad god vam nešto stoji na putu:

- **Objašnjenje koraka.** „Šta ovaj komentar s pregleda traži od mene?“, „Šta znači ova greška?“, „Provedi me kroz ovaj issue.“
- **Snimke ekrana.** Može izrezati snimku ekrana na dio koji je bitan ili iscrtati CamCraft panel bez prikaza na ekranu (headless) pomoću okvira za testiranje korisničkog interfejsa - zgodno za slike prije i poslije koje su potrebne uz izmjenu interfejsa.
- **Sastavljanje teksta.** Neka ono što ste vidjeli pretvori u jasnu prijavu greške, opis PR-a ili komentar, s detaljima koje recenzenti traže.
- **Čitanje priručnika umjesto vas.** Neka pronađe dio priručnika vaše upravljačke jedinice koji je bitan ili provjeri kratak program u G-kodu liniju po liniju.
- **Provjera prije slanja.** „Da li opis mog PR-a sadrži sve što recenzenti žele?“

## Ako nešto nije jasno

1. Prvo pitajte svog agenta - on je pročitao pravila projekta.
2. Pitajte na [CamCraft Discordu](https://discord.gg/bBWjkAgX5). Nijedno pitanje nije premalo.
3. Ako ova stranica ili vodič nisu jasni, to je greška: javite to na Discordu ili otvorite issue. Radije ćemo popraviti dokumentaciju nego izgubiti nekoga ko pomaže.

## Svi smo volonteri

Svako ovdje daje svoje slobodno vrijeme i svaki doprinos pomaže: komentar, test na vašoj mašini, ispravka tipfelera, model koji pokazuje grešku, PR. Budite strpljivi - pregled može potrajati nekoliko sati ili jedan dan. Budite ljubazni - pretpostavite dobru namjeru, zahvalite ljudima i neka se povratne informacije odnose na rad, a ne na osobu. Novi pomagači uvijek su dobrodošli.

## Česta pitanja

**Ne znam Rust. Mogu li ipak pomoći?** Da. Agent piše Rust kod; vi ga usmjeravate, čitate šta kaže da je uradio i provjeravate da li rezultat radi ono što issue traži. Za mnoge vrste pomoći kod uopće nije potreban: testiranje verzije programa na vašoj stvarnoj mašini i upravljačkoj jedinici, slanje modela i G-koda koji nije bio ispravan, provjera postprocesora prema priručniku vaše upravljačke jedinice, isprobavanje izdanja i opis onoga što vas je zbunilo ili poboljšavanje vodiča.

**AGENTS.md je dugačak. Moram li ga pročitati?** Ne - čita ga vaš agent. Počnite s odjeljkom „Vaš prvi sat“ iznad. Kada se na pregledu nešto zatraži, u komentaru piše šta i zašto.

**Brine me da ću nešto pokvariti.** Ne možete pokvariti `main`: svaka izmjena prolazi kroz PR, pregled i testove, i ništa bez toga ne dolazi na mašinu. Nacrt PR-a (draft) od kojeg ne bude ništa ne košta ništa; zatvorite ga i pokušajte s drugim issueom.

**Moj agent je krenuo u pogrešnom smjeru.** Zaustavite ga, pogledajte šta je izmijenio (`git diff`), pa ga vratite na pravi put ili počnite ispočetka na novoj grani. Neka issuei budu mali: jedna greška, jedan PR.

**Koliko to košta i koliko vremena treba?** Mala ispravka obično znači jednu sesiju s agentom i sat ili dva vaše pažnje raspoređena tokom dana (pregled se odvija dok vi radite druge stvari). U početku birajte issuee s oznakom `effort:low` ili `effort:medium`; oni najmanje troše vaš AI plan.

**Moj računar je mali ili spor.** Radite na jednom po jednom issueu u jednom worktreeu, instalirajte sccache i uklanjajte worktreeove nakon što se njihovi PR-ovi spoje. Testiranje i prijavljivanje pomažu jednako kao i kod.

**Imam CNC mašinu, ali nemam razvojno okruženje.** Vlasnici CNC mašina su među najkorisnijim pomagačima: stvarne upravljačke jedinice otkrivaju ono što testovi ne mogu. Pogledajte „Imam CNC mašinu“ iznad i na Discordu napišite šta imate; šaljemo male programe za provjeru (uvijek ih prvo izvršite kao rez u prazno ili probni hod bez obrade).

**Svega mi je previše. Odakle uopće da počnem?** Javite se na Discordu i recite nam šta imate i u čemu uživate. Neko će vas uputiti na jednu malu stvar. Svako ko ovdje doprinosi počeo je s jednim malim issueom.

## Gdje razgovarati

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) - pitanja, mašine za testiranje, koordinacija.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft i SolidCraft, CAM i CAD par otvorenog koda, s linkovima na web stranicu, GitHub i statusnu tablu svakog projekta.

Zahvaljujemo vodiču za saradnike projekta SolidCraft, čije smo ideje „prvo pogledajte šta je otvoreno“, „pokrenuto za nekoliko minuta“ i „prvi PR iz serije“ ovdje prilagodili (Apache-2.0).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
