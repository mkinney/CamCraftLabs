+++
title = "Doprinošenje uz AI agente"
description = "Prvi koraci s alatom Claude Code na CamCraftu, tijek od issuea do spajanja i ono što smo naučili pokrećući agente na više računala."
weight = 5
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Većinu izmjena CamCrafta pišu AI agenti za programiranje (Claude Code, Codex i drugi) koje suradnici pokreću na vlastitim računalima. Ova stranica govori o praktičnoj strani: kako početi, kako posao teče od issuea do grane `main` i na koje smo zamke naišli. Sama pravila nalaze se u datoteci [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); ako se ova stranica i `AGENTS.md` razlikuju, točan je `AGENTS.md`.

Pitanja i koordinacija odvijaju se na [CamCraft Discordu](https://discord.gg/bBWjkAgX5).

## Vaš prvi sat

1. **Javite se** na [CamCraft Discordu](https://discord.gg/bBWjkAgX5): koji CNC stroj imate i na čemu biste željeli raditi.
2. **Što vam treba:**
   - GitHub račun i [GitHub CLI](https://cli.github.com/) s obavljenom prijavom (`gh auth login`) - agenti ga koriste za čitanje issuea i otvaranje PR-ova;
   - [Rust](https://rustup.rs/) u stabilnoj verziji i `git`; na Linuxu su za izgradnju grafičkog sučelja potrebni i `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` i `libx11-dev` (nazivi paketa za Debian/Ubuntu);
   - AI agent za programiranje. Claude Code zahtijeva plaćeni Claude plan ili API kredite; za početak je dovoljan plan Pro, a za intenzivniju upotrebu potreban je plan Max. Rade i drugi agenti (Codex i slični) - čitaju isti `AGENTS.md`;
   - slobodan prostor na disku: za početak oko 30 GB, a više za svaki dodatni worktree (pogledajte u nastavku).
3. **Fork, kloniranje, izgradnja:** napravite fork repozitorija `NeoTech/Camcraft` na GitHubu, klonirajte svoj fork, dodajte izvorni repozitorij kao `upstream`, a zatim ga pokrenite:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Prva izgradnja traje neko vrijeme; kasnije su brze. Vještina `/fork-sync` održava granu `main` i procesne datoteke vašeg forka usklađenima s projektom.
4. **Pronađite prvi issue:** otvorene, još nepreuzete greške s oznakom malog opsega posla - [greške P3/P7, opseg posla mali ili srednji](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Pročitajte issue i njegove komentare, a zatim ga preuzmite komentarom.
5. **Zatražite od svog agenta da to napravi:** u alatu Claude Code naredba `/work-issue <number>` provodi cijeli tijek opisan u nastavku. Pročitajte njegov nacrt PR-a prije nego što ga označite spremnim.

## Prvi koraci s alatom Claude Code

1. Instalirajte [Claude Code](https://claude.com/claude-code) i stabilni Rust toolchain, a zatim napravite fork repozitorija i klonirajte ga.
2. Pokrenite Claude Code u kloniranom repozitoriju. On automatski čita `AGENTS.md`, a vještine projekta u `.claude/skills/` dostupne su kao naredbe s kosom crtom:
   - `/work-issue` - preuzmite jedan issue, napravite granu iz najnovije grane `main`, ispravite ga uz test koji učvršćuje ispravak, pokrenite brzi gate i otvorite nacrt PR-a.
   - `/gh-issues` - čitajte, prijavljujte i ažurirajte issue onako kako projekt to očekuje.
   - `/gate` - pokrenite jednu razinu testnog gatea.
3. Neobavezno: CamCraft ima MCP poslužitelj (`camcraft-cli mcp`), tako da agent može upravljati CAM dokumentom bez grafičkog sučelja kako bi reproducirao grešku ili provjerio rezultat ([AI i automatizacija](@/guide/automate/ai.md)).

Dobar prvi zadatak je issue `P3` ili `P7` s oznakom `effort:low` ili `effort:medium`. Ispravci grešaka (`P1`-`P3`) uvijek su najviše dobrodošli.

## Od issuea do grane `main`

1. **Najprije pogledajte što je otvoreno.** Prije nego što počnete, među otvorenim PR-ovima i issueima potražite istu izmjenu: drugi broj za istu grešku ili PR koji mijenja iste datoteke (`gh pr list --state open --json number,title,files`). Ako to već netko radi, komentirajte ondje umjesto da započinjete drugu kopiju - dva PR-a za jednu izmjenu ne mogu oba biti spojena.
2. **Odaberite i preuzmite.** Otvoreni issuei čine popis poslova, poredan po prioritetu (najprije `P1`; `P?` je pauziran, ne dirajte ga). Issue preuzimate komentarom `claimed: <who> · <plan>` - komentar znači preuzimanje. Najprije pročitajte komentare: ako ga je netko drugi preuzeo i to preuzimanje još vrijedi, issue je zauzet.
3. **Napravite granu iz najnovije grane `main`**, jedan issue po grani, po mogućnosti jedan git worktree po issueu.
4. **Ispravite uz test koji učvršćuje ispravak** - test koji ne prolazi prije ispravka, a prolazi nakon njega. Pokrenite brzi gate: `cargo xtask gate quick --base main`.
5. **Otvorite nacrt PR-a.** Recenzenti provjeravaju opis, stoga već prvi put uključite sve:
   - što se promijenilo, očitanja (brojke prije i poslije), nazive testova koji učvršćuju ispravak i što *nije* bilo isprobano;
   - `Changelog:` s jednim retkom (ili `none` za dokumentaciju/testove);
   - `Fixes #N` (ili `Refs #N` za djelomičan rad);
   - `Process change: yes` ako ste mijenjali procesnu datoteku (`AGENTS.md`, `.claude/`, `xtask/`, skripte za gate);
   - **snimke zaslona prije/poslije** za svaku vidljivu izmjenu korisničkog sučelja, kao slike na grani vašeg forka koja sadrži samo slike (nikada na samoj grani PR-a);
   - razlog za svaku novu testnu binarnu datoteku najviše razine (ili dodajte test u postojeći skup testova).
6. **Označite ga kao spreman** kada je gate zelen i opis potpun.
7. **Recenzija.** Recenzenti projekta provjeravaju PR: izgrade ga spojenog s granom `main`, pokrenu testove koje on dotiče i pročitaju ga u odnosu na pravila projekta. Izmjene koje mogu utjecati na generirani G-kod, sudare, simulaciju ili geometriju prolaze temeljitiju sigurnosnu recenziju. Nalazi se vraćaju kao komentar na PR; ispravite ih na istoj grani običnim pushom (nikada force-pushom).
8. **Spajanje.** Kada recenzija prođe bez primjedbi, održavatelji spajaju PR. Ako se grana `main` pomaknula i vaš je PR u konfliktu, spojite `main` u svoju granu kada to od vas zatraže - ne morate juriti za svakim spajanjem.

**Serija počinje svojim oblikom.** Ako značajka zahtijeva nekoliko PR-ova složenih jedan na drugi, najprije otvorite prvi i navedite da njime počinje serija. Kada on određuje oblik na kojem grade drugi (tip, format datoteke, API, polje projektne datoteke), prolazi recenziju dizajna prije nego što uđu kasniji dijelovi - to je jeftinije od prerade pet PR-ova.

Dokumentacija koja nedostaje (snimke zaslona, `Process change:`, `Changelog:`) najčešći je razlog za drugi krug recenzije. Deset sekundi posvećenih opisu štedi sat ponovne recenzije.

## Savjeti i zamke

- **Disk.** Svaki worktree ima vlastiti `target/`: 10-25 GB za običnu izgradnju i 150-200 GB nakon što su se u njemu izvršile zahtjevne testne staze u release načinu. Uklonite worktree čim se njegov PR spoji (`git worktree remove`) i pratite slobodni prostor ako pokrećete više agenata.
- **Predmemorija kompilacije.** [sccache](https://github.com/mozilla/sccache) čini novi worktree jeftinim: `cargo xtask gate` ga automatski koristi kada se nalazi na `PATH`. Nikada ne postavljajte `CARGO_TARGET_DIR` (to kvari predmemoriju među worktreejevima i miješa crateove istodobnih izgradnji). Ako izgradnje zapnu, možda se zaglavio poslužitelj sccache: pokrenite `sccache --stop-server` i ponovno izgradite.
- **Jedan gate po checkoutu.** Nemojte raditi pull ni mijenjati grane u checkoutu dok se u njemu izvodi gate; svakom istodobnom poslu dajte vlastiti worktree.
- **Dugotrajne naredbe.** Izgradnje i gateovi traju nekoliko minuta. Pokrećite ih u pozadini (ili u podagentu) umjesto da blokiraju sesiju.
- **Padovi testova koje niste vi uzrokovali.** Ako zahtjevni test ne prođe, najprije ga provjerite na čistoj grani `main`: pad koji se događa i na grani `main` ne blokira vaš PR.
- **Windows.** Repozitorij propisuje LF završetke redaka (`.gitattributes`). GPU testovi korisničkog sučelja mogu biti nepouzdani na prijenosnicima s hibridnom grafikom (dva grafička adaptera).
- **macOS.** Zadani APFS volumen ne razlikuje velika i mala slova: testovi koji stvaraju datoteke čiji se nazivi razlikuju samo po velikim i malim slovima ondje se ponašaju drukčije.

## Više od jednog računala

Rad s agentima dobro se širi na više računala ako svako od njih ima vlastiti mali skup poslova:

- **Red čekanja po računalu.** Tekstna datoteka s poslovima (`work N`, `review N`, `fixup N`) i najveći broj istodobnih poslova; petlja pokreće sljedeći posao kada se oslobodi mjesto. Koordinacijska sesija puni redove čekanja putem SSH-a.
- **Jedan worktree i jedan `target/` po poslu.** Zajednički direktoriji izgradnje međusobno se kvare.
- **Izbjegavajte dvostruki posao.** Prije nego što recenziju ili ispravak stavite u red čekanja, provjerite da nijedno drugo računalo već ne izvodi recenziju ili ispravak za isti PR i commit. Dva recenzenta u jednom worktreeju prepisuju jedan drugome rad.
- **Prilagodite posao računalu.** Veliki PR-ovi (provjere s 1,000+ (tisuću i više) testnih koraka) trebaju ići na najbrža računala; mali pregledi mogu se izvoditi bilo gdje.
- **Rasporedite potrošnju pretplata.** Svakom AI planu odredite tjedni budžet i raspodijelite ga kroz tjedan kako ga jedan radni dan s puno posla ne bi iscrpio; jeftin posao (trijažu, preglede prijava, istraživanje) šaljite jeftinijim modelima.

## Korištenje podagenata

- Neka **podagenti** izvode provjere, preglede i istraživanja dok glavna sesija nastavlja planirati; njihovi se rezultati vraćaju kao kratak sažetak.
- **Nikada ne pregledavajte vlastitu izmjenu** s agentom koji ju je napisao – neovisni recenzent pronalazi ono što autorov kontekst skriva.
- Koristite **jači model za posao sigurnosne razine** (putanje alata, postprocesore, simulaciju, geometriju), a jeftinije za provjere formalnosti PR-a (obveznih priloga i podataka) i trijažu.
- Upute podagentima neka budu konkretne: broj prijave ili PR-a, što provjeriti i što ne dirati.

## Ne programirate? Načini da pomognete bez agenta

### Prijave su popis zaostalih poslova

Svaki posao na CamCraftu otvorena je [prijava na GitHubu (issue)](https://github.com/NeoTech/Camcraft/issues): greške, značajke, istraživanja, dokumentacija. Ne postoji zaseban plan razvoja. To znači da je popis prijava mjesto na kojem pomoć dolazi do izražaja, čak i bez pisanja koda:

- **Čitajte i komentirajte.** „I ja ovo vidim, na <machine>, u verziji X“ ili model koji pokazuje problem olakšava rješavanje prijave i podiže joj prioritet.
- **Podnosite dobre prijave.** Koristite predloške (greška, putanja alata, UI/UX, značajka). Dobra prijava greške sadrži: što ste učinili, što se dogodilo, što ste očekivali, verziju CamCrafta, vaš stroj i upravljačku jedinicu te datoteku projekta (`.cc`) ili model ako ga možete podijeliti. Jedan problem po prijavi.
- **Provjerite ispravke.** Kada u prijavi piše „fixed in PR #N“ (ispravljeno u navedenom PR-u), prava je pomoć isprobati ispravak na svom stroju i komentirati rezultat.

### Doprinesite svojim konstrukcijama

Ispitni dijelovi su dragocjeni: stvarni oblici otkrivaju stvarne greške. Ako konstruirate dijelove (u SolidCraftu ili bilo kojem CAD-u):

- Podijelite **svoje vlastite** modele, ili one čija licenca to dopušta, uz prijavu problema koji pokazuju (priložite STEP ili uz njega `.cc` projekt).
- Najbolji je dio onaj koji bi „trebao biti jednostavan, ali ga CamCraft odbija ili pogrešno reže“. Napišite što ste očekivali da će se dogoditi.
- Nemojte učitavati CAD modele dobavljača ni preuzete modele čija licenca zabranjuje dijeljenje; umjesto toga opišite oblik.

## Imam CNC stroj – kako da proradi u CamCraftu?

1. **Provjerite što već postoji.** CamCraft dolazi s datotekama s opisom stroja u [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) i postprocesorima (dijalektima G-koda) u [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak i drugi. Ako je dijalekt vaše upravljačke jedinice među njima, odaberite sličnu datoteku s opisom stroja i postavite svoj hod – možete početi već danas.
2. **Ako vašeg CNC stroja nema**, otvorite prijavu (ili pitajte na Discordu) s naslovom `Machine: <make model>` i navedite:
   - upravljačku jedinicu i njezinu verziju (na primjer „Mach3“, „LinuxCNC 2.9“, „Fanuc 0i-MF“);
   - hod po osima X, Y i Z te jesu li jedinice inči ili mm;
   - raspon broja okretaja vretena, izmjenjivač alata ili ručnu izmjenu, rashladno sredstvo, mjernu sondu;
   - koje nultočke obratka koristite (G54...);
   - kratak program za koji se zna da ga upravljačka jedinica prihvaća, a koji ste napisali ručno ili preuzeli iz priručnika upravljačke jedinice.
3. **Prvi rez je rez u zraku.** Prije nego što režete metal ili drvo, svaki novi program pokrenite iznad izratka (ili u simulatoru upravljačke jedinice) i javite što je upravljačka jedinica učinila – alarme, redak na kojem je stala, bilo što neočekivano.

## Čista soba (clean room): što smijemo, a što ne smijemo koristiti

CamCraft je projekt čiste sobe (clean room): izrađen je isključivo na temelju javnih normi, priručnika upravljačkih jedinica i strojeva, općeg znanja o strojnoj obradi i naših vlastitih testova – nikada iz koda ili izlaznih podataka drugog CAM proizvoda. Time projekt ostaje slobodan za korištenje i dijeljenje. U praksi:

- **Dobrodošlo je:** vaši vlastiti modeli i datoteke projekata; programi koje ste napisali ručno; priručnici upravljačkih jedinica i strojeva; javne reference za G-kod (RS-274, ISO 6983); mjerenja i fotografije s vašeg vlastitog stroja.
- **Molimo, nemojte slati:** G-kod ili postprocesore koje je izradio drugi CAM program (na primjer Fusion 360 ili HSMWorks), njihove biblioteke alata, snimke zaslona njihovih dijaloga ni tekst kopiran iz njihove pomoći. Ne smijemo to čitati, čak ni kao primjer „ovako bi trebalo izgledati“. Umjesto toga svojim riječima opišite ponašanje koje želite.

## Vaš agent ne pomaže samo s kodom

Pitajte ga, jednostavnim riječima, kad god vas nešto koči:

- **Objašnjenje koraka.** „Što ovaj komentar iz pregleda traži od mene?“, „Što znači ova greška?“, „Provedi me kroz ovu prijavu.“
- **Snimke zaslona.** Može izrezati snimku zaslona na dio koji je bitan ili iscrtati ploču CamCrafta bez grafičkog prikaza (headless) pomoću okruženja za testiranje korisničkog sučelja – korisno za slike prije i poslije koje su potrebne uz izmjenu sučelja.
- **Zapisivanje.** Može pretvoriti ono što ste vidjeli u jasnu prijavu greške, opis PR-a ili komentar, s pojedinostima koje recenzenti traže.
- **Čitanje priručnika umjesto vas.** Može pronaći bitan dio priručnika vaše upravljačke jedinice ili provjeriti kratak program u G-kodu redak po redak.
- **Provjera prije slanja.** „Sadrži li opis mog PR-a sve što recenzenti žele?“

## Ako nešto nije jasno

1. Prvo pitajte svog agenta – on je pročitao pravila projekta.
2. Pitajte na [CamCraft Discordu](https://discord.gg/bBWjkAgX5). Nijedno pitanje nije premalo.
3. Ako ova stranica ili vodič nisu jasni, to je greška: javite to na Discordu ili otvorite prijavu. Radije ćemo popraviti dokumentaciju nego izgubiti pomagača.

## Svi smo volonteri

Svatko ovdje daje svoje vrijeme i svaki doprinos pomaže: komentar, test na vašem stroju, ispravak tipfelera, model koji pokazuje grešku, PR. Budite strpljivi – pregled može potrajati nekoliko sati ili dan. Budite ljubazni – pretpostavite dobru namjeru, zahvalite ljudima i neka se povratne informacije odnose na rad, a ne na osobu. Novi su pomagači uvijek dobrodošli.

## Česta pitanja

**Ne poznajem Rust. Mogu li ipak pomoći?** Da. Agent piše kod u Rustu; vi ga usmjeravate, čitate što kaže da je učinio i provjeravate radi li rezultat ono što prijava traži. Za mnogo vrsta pomoći kod uopće nije potreban: testiranje verzije programa na vašem stvarnom stroju i upravljačkoj jedinici, slanje modela i G-koda koji nije ispao kako treba, provjera postprocesora prema priručniku vaše upravljačke jedinice, isprobavanje izdanja i opis onoga što vas je zbunilo ili poboljšavanje vodiča.

**AGENTS.md je dugačak. Moram li ga pročitati?** Ne – čita ga vaš agent. Počnite s odjeljkom „Vaš prvi sat“ iznad. Kada se u pregledu nešto traži, u komentaru piše što i zašto.

**Bojim se da ću nešto pokvariti.** Ne možete pokvariti `main`: svaka izmjena prolazi kroz PR, pregled i testove i ništa ne dolazi na stroj bez toga. Nacrt PR-a (draft) koji ne vodi nikamo ne košta ništa; zatvorite ga i pokušajte s drugom prijavom.

**Moj je agent krenuo u pogrešnom smjeru.** Zaustavite ga, pogledajte što je promijenio (`git diff`) pa ga ili vratite na pravi put ili počnite ispočetka na novoj grani. Neka prijave budu male: jedna greška, jedan PR.

**Koliko to košta i koliko vremena oduzima?** Mali ispravak obično je jedna sesija s agentom i sat ili dva vaše pažnje raspoređena kroz jedan dan (pregled se odvija dok vi radite druge stvari). U početku birajte prijave s oznakom `effort:low` ili `effort:medium`; one troše najmanje vašeg AI plana.

**Moje je računalo malo ili sporo.** Radite na jednoj po jednoj prijavi u jednom radnom stablu (worktree), instalirajte sccache i uklonite radna stabla nakon spajanja njihovih PR-ova. Testiranje i prijavljivanje pomažu jednako kao i kod.

**Imam CNC stroj, ali nemam razvojno okruženje.** Vlasnici CNC strojeva među najkorisnijim su pomagačima: stvarne upravljačke jedinice otkrivaju ono što testovi ne mogu. Pogledajte „Imam CNC stroj“ iznad i na Discordu napišite što imate; šaljemo male programe za provjeru (uvijek ih prvo izvedite kao rez u zraku ili probni hod na suho).

**Sve mi je ovo previše. Odakle uopće početi?** Pozdravite nas na Discordu i recite nam što imate i u čemu uživate. Netko će vam pokazati jednu malu stvar. Svaki je suradnik ovdje počeo s jednom malom prijavom.

## Gdje razgovarati

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) – pitanja, strojevi za testiranje, koordinacija.
- [craftydevs.org](https://www.craftydevs.org/) – CamCraft i SolidCraft, par CAM i CAD programa otvorenog koda, s poveznicama na web-mjesto, GitHub i nadzornu ploču stanja svakog projekta.

Zahvaljujemo vodiču za suradnike projekta SolidCraft, čije smo ideje „prvo pogledajte što je otvoreno“, „pokrenuto za nekoliko minuta“ i „prvi PR u nizu“ ovdje prilagodili (Apache-2.0).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
