+++
title = "Od modela do stroja"
description = "Kako dio prolazi put od 3D modela do stroja u pokretu: CAD, CAM, postprocesor, upravljačka jedinica i stroj te gdje se uklapaju datoteka s opisom stroja (.mch) i postprocesor (.cps)."
weight = 0
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova stranica odgovara na pitanja koja novi korisnici postavljaju najprije. Što je postprocesor? Po čemu se razlikuje od datoteke s opisom stroja? Koji postprocesor odgovara mojoj upravljačkoj jedinici? Koju datoteku prenosim iz svog CAD programa? Gdje se tu uklapa 3D ispis? Svaki odjeljak vodi na stranicu s pojedinostima.

<a id="the-five-steps"></a>

## Pet koraka

Dio prolazi kroz pet koraka. Svaki korak predaje jednu stvar sljedećemu.

| Korak | Što radi | Primjeri | Predaje dalje |
|---|---|---|---|
| 1. **CAD** | Crta oblik. Ne zna ništa o alatima ni strojevima. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Postavlja pripremak, stezni pribor, alate i operacije. Generira putanju alata, a zatim u njoj provjerava neželjena zarezivanja alata u dio i sudare. | CamCraft | CL podaci (unutar projekta), spremljeni kao `.cc` |
| 3. **Post** | Pretvara neutralnu putanju alata u dijalekt G-koda jedne upravljačke jedinice: riječi, format brojeva, zaglavlje, izmjena alata, rashladno sredstvo. | Postprocesori `.cps` koje isporučuje CamCraft | G-kod (`.nc` i druge ekstenzije) |
| 4. **Upravljačka jedinica** | Čita G-kod redak po redak i pogoni motore. Svaka marka govori vlastitim dijalektom i odbija ono što ne poznaje. | PathPilot, Mach3 i Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Program koji se izvodi, s nultočkama obratka i korekcijama alata koje je postavio operater |
| 5. **Machine** | Osi, vreteno ili žica, izmjenjivač alata, okretni stol. Veličina i granice stroja određuju što je moguće. | Tormach, Sienci AltMill, Haas | Strugotine (ili iskre) |

CamCraft pokriva korake 2 i 3. CAD program pokriva korak 1. Koraci 4 i 5 pripadaju radionici: upravljačka jedinica dolazi sa strojem.

Postprocesor je prevoditelj i ništa više. Ako je putanja alata pogrešna, postprocesor će vjerno zapisati pogrešan kod. Zato CamCraft provjerava program prije postprocesiranja. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md) i [Posebnosti postprocesora i stroja](@/guide/fundamentals/post-and-machine.md).

## Konverzacijsko programiranje: prečac na stroju

**Konverzacijsko programiranje** preskače korake od 1 do 3. Na upravljačkoj jedinici operater ispunjava obrazac za jednostavan posao (čeono glodanje bloka, glodanje pravokutnog džepa, bušenje kruga rupa, rezanje navoja), a upravljačka jedinica sama zapisuje G-kod. Nema CAD modela, nema CAM-a i nema postprocesora.

- **Prikladno za:** brze pojedinačne komade i jednostavne oblike. Na stroju ide brzo i nije potrebno računalo.
- **Umjesto toga koristite CAD i CAM za:** prave 3D oblike, mnogo operacija, dijelove koji se ponavljaju i sve što prije rezanja želite simulirati i provjeriti ima li neželjenog zarezivanja alata u dio.

Primjeri konverzacijskih upravljačkih jedinica su PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS i konverzacijski dio upravljačke jedinice Sodick za erodiranje žicom. Mnoge radionice koriste oboje: konverzacijsko programiranje za brze poslove, a CAM za ostalo. CamCraft ne zamjenjuje konverzacijsku upravljačku jedinicu.

## Vrste CNC strojeva

Pet koraka isto je za svaku vrstu stroja. Razlikuje se način na koji stroj uklanja materijal, a time i to koje operacije, datoteku s opisom stroja i postprocesor trebate. [Vrste strojeva](@/guide/check-and-post/machines.md) navodi što svaka vrsta omogućuje.

| Vrsta | Uklanja materijal pomoću | Primjeri strojeva | U CamCraftu |
|---|---|---|---|
| Glodalica (3 osi) | rotirajućeg reznog alata, dio je nepomičan | Tormach 770MX i 1100MX, Haas VF-2, Makera Carvera, glodalice s LinuxCNC-om | Da |
| Glodalica s 4. ili 5. osi | reznog alata uz okretni stol ili nagibnu glavu | Tormach s microARC 4 | Da: 3+1, 4-osna i 5-osna obrada (pogledajte [Višeosna obrada](@/guide/multi-axis/_index.md)) |
| Router | brzog vretena iznad velikog ravnog stola | Sienci AltMill, Tormach 24R | Da |
| Tokarilica | nepomičnog alata, dio se vrti | Tormach 8L, 15L, 15LX | Da: tokarenje (pogledajte [Tokarenje](@/guide/operations/operations-turning.md)) |
| Plazma | električnog luka kroz lim | Tormach 1300PL | Da (pogledajte [Plazma](@/guide/operations/operations-plasma.md)) |
| Rezanje vodenim mlazom | visokotlačnog mlaza vode i abraziva | Datoteke s opisom stroja za rezanje vodenim mlazom koje sami napišete | Operacija Waterjet Profile (profil vodenim mlazom) i postprocesor `waterjet-iso.cps`. Ne isporučuje se nijedna datoteka s opisom stroja za rezanje vodenim mlazom. Pogledajte [Rezanje vodenim mlazom](@/guide/operations/operations-waterjet.md). |
| Erodiranje žicom | iskrenja s tanke žice, dio je u vodi | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Da: Wire Contour. Postprocesori za erodiranje žicom navedeni su pod [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors). Pogledajte [EDM](@/guide/operations/operations-edm.md). |
| Potopno erodiranje | iskrenja s oblikovane elektrode | Bilo koji stroj za potopno erodiranje s naredbama u ISO stilu | Generički predložak `sinker-edm.mch` i postprocesor `sinker-iso.cps`. EDM kodove upisujete sami. |

## 3D ispis ide drugim putem

Ako dio želite **ispisati** umjesto rezati, lanac je **CAD, zatim STL (ili 3MF), zatim slicer, zatim pisač**. Slicer reže model na slojeve i zapisuje G-kod za pisač. To je **izvan opsega CamCrafta**. CamCraft izrađuje putanje alata za rezanje, a ne slojeve za ispis.

- **Sliceri otvorenog koda:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Komercijalni sliceri:** Simplify3D. Za pisače sa smolom: Lychee Slicer i Chitubox.

Većina proizvođača pisača uputit će vas na jedan od njih. Koristite onaj koji ima profil za vaš pisač.

<a id="design-files-native-and-neutral"></a>

## Datoteke dizajna: izvorne i neutralne

Svaki CAD program sprema vlastitu **izvornu** datoteku. Ona sadrži cijelu povijest značajki (skice, ekstrudiranja i zaobljenja koja još možete uređivati). **Neutralna** datoteka, primjerice STEP, sadrži samo konačni oblik pa je može pročitati bilo koji program.

| Datoteka | Iz | Vrsta | Otvara li se u CamCraftu? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Izvorna | Da, izravno |
| `.step`, `.stp` | Bilo koji CAD program (izvoz) | Neutralna, samo oblik | Da, izravno |
| `.f3d` | Fusion | Izvorna | Ne. CamCraft je odbija i u poruci je izričito imenuje. Izvezite STEP ili je pretvorite pomoću Dutchmana. |
| `.sldprt`, `.sldasm` | SolidWorks | Izvorna | Ne. Izvezite STEP ili je pretvorite pomoću Dutchmana. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Izvorna | Ne. Izvezite STEP ili je pretvorite pomoću Dutchmana. |
| `.stl`, `.obj` | 3D ispis, skeniranje | Samo trokuti | Da, ali nema pravih krivulja ni ploha. Pogledajte [Prvo pokretanje](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D crteži | 2D profili | Da, kao profil na pripremku. Pogledajte [Postavljanje DXF profila](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotipi, natpisi | 2D vektorska grafika | Da, kao profil na pripremku, pomoću MCP i skriptnih naredbi `import_svg`. Prozor desktop aplikacije još nema stavku izbornika za SVG. |

Iz tuđeg CAD programa postoje dva puta:

- **Izvezite STEP.** Zadržava samo oblik i radi svugdje.
- **Pretvorite pomoću Dutchmana.** Zadržava povijest koja se može uređivati u SolidCraftu.

**Dutchman** je zaseban pretvarač iz izvornih CAD datoteka u SolidCraft dizajne. Čita izvorne datoteke iz nekoliko CAD programa i zapisuje SolidCraft dizajn (`.sc`). Zadržava značajke koje se mogu uređivati ondje gdje se mogu preslikati, a ondje gdje ne mogu zadržava konačni oblik. Zatim SolidCraft uređuje dizajn, a CamCraft ga obrađuje. Dutchman je u ranoj fazi razvoja: provjerite u njegovu rezultatu što je preneseno. Nije dio CamCrafta.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Tko pokriva koje korake

| Paket | CAD | CAM | Postprocesiranje | Upravljačka jedinica | Stroj | Napomena |
|---|---|---|---|---|---|---|
| SolidCraft i CamCraft | Da | Da | Da | | | Dvije aplikacije. CamCraft izravno otvara `.sc` i STEP te isporučuje vlastite postprocesore. |
| Fusion | Da | Da | Da | | | Jedna aplikacija za dizajn, CAM i postprocesore. |
| SolidWorks i CAM dodatak | Da | Da | Da | | | CAD iz SolidWorksa. CAM i postprocesori iz dodatka. |
| Tormach i PathPilot | | | | Da | Da | Proizvođač stroja isporučuje upravljačku jedinicu. PathPilot se temelji na LinuxCNC-u. |
| Mach3 ili Mach4 | | | | Da | | Upravljački program za PC za mnoge hobi i naknadno preuređene strojeve. Potrebna mu je pločica za upravljanje kretanjem. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Datoteka s opisom stroja i postprocesor: na što svako odgovara

Obje datoteke opisuju stranu stroja, ali za različite čitatelje. **Datoteka s opisom stroja** namijenjena je CamCraftu. **Postprocesor** je namijenjen upravljačkoj jedinici.

**Datoteka s opisom stroja (`.mch`): "Što ovaj stroj fizički može?"**

- Hodovi i granice osi (X, Y, Z, rotacijske osi A i B, osi žice U i V).
- Kinematika: gdje se nalazi rotacijska os i u kojem se smjeru okreće.
- Raspon broja okretaja i snaga vretena te granice posmaka.
- Veličina izmjenjivača alata.
- Za erodiranje žicom: EDM kodovi stroja i podaci o žici.
- Koji postprocesor CamCraft nudi za stroj, kada ga datoteka navodi.

CamCraft je koristi za planiranje i provjeru. Odbija putanju alata koju stroj ne može dosegnuti. **Show work envelope** crta hod stroja kao konturu u prikazu. Primjer je `assets/machines/tormach-770mx-microarc4.mch`. Pogledajte [Vrste strojeva](@/guide/check-and-post/machines.md).

**Postprocesor (`.cps`): "Kako ova upravljačka jedinica želi da program bude zapisan?"**

- G, M i T naredbe te koje od njih upravljačka jedinica prihvaća.
- Format brojeva (decimalna točka, znamenke, inči ili mm).
- Zaglavlje programa, izmjena alata, rashladno sredstvo i kraj programa.
- Lukovi (I/J ili R), ugrađeni ciklusi obrade i nultočke obratka.
- Pojedinosti dijalekta, primjerice Heidenhain Klartext u odnosu na DIN/ISO.

Primjer je `assets/posts/tormach.cps`. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors).

Jedan postprocesor može služiti za mnoge strojeve. Primjerice, nekoliko datoteka s opisom stroja dijeli postprocesor za Tormach PathPilot. Stroj treba postprocesor koji govori jezikom njegove upravljačke jedinice. Sama datoteka s opisom stroja ne znači da postoji odgovarajući postprocesor.

## Alati: treće što postprocesor treba

Osim dijela i stroja, CAM treba vaše **rezne alate**: promjer, broj zubi, radijus ugla alata, duljinu i držač alata. Upravljačka jedinica ima vlastitu **tablicu alata**: brojeve mjesta u spremniku alata te duljine i promjere koje je izmjerila. **Broj** alata povezuje to dvoje. Postprocesor zapisuje `T5 M6`, a upravljačka jedinica traži alat 5.

| U CamCraftu | Uvoz i izvoz |
|---|---|
| Ugrađeni **katalog** uobičajenih alata iz kojeg možete birati | `.camtools`: vlastita biblioteka CamCrafta, s držačima alata |
| Vaša **biblioteka**: spremite alate i ponovno ih koristite u različitim projektima | `.csv`: tablica alata za Tormach PathPilot |
| **Držači alata**: odaberite iz biblioteke držača alata ili nacrtajte profil držača alata | `.TCM`: biblioteka alata za Hurco WinMax |
| **Brojevi alata** koje postavljate tako da odgovaraju mjestima u spremniku alata vašeg stroja | |

Uvozom tablice iz upravljačke jedinice preuzimaju se i njezini brojevi alata, pa postprocesirani programi pozivaju prave alate. Za korake, načine uvoza i granice pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md).

## Što ulazi u CamCraft i izlazi iz njega

| | Uvozi | Izvozi |
|---|---|---|
| **Model dijela** | STEP, `.sc`, STL, OBJ | Ostaje u projektu |
| **Profili** | DXF, SVG | Ostaje u projektu |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, modeli tijela alata | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch` datoteke s opisom stroja | Uređuje se i sprema u projektu |
| **Fixtures** | Modeli škripca i naprava. Pogledajte [Stezanje obratka](@/guide/set-up/workholding.md). | |
| **Program** | | G-kod putem odabranog postprocesora i planovi stezanja |
| **Projekt** | `.cc` (starije datoteke: `.camproj`) | `.cc` (sve gore navedeno u jednoj datoteci; datoteka `.camproj` i dalje se otvara) |

## Parovi stroja i postprocesora

Ove datoteke s opisom stroja i postprocesori isporučuju se s CamCraftom. Datoteka s opisom stroja polazna je točka: provjerite odgovaraju li njezin hod, alati i zračnost vašem stroju. [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors) sadrži cijeli popis.

| Stroj | Upravljačka jedinica | Datoteka s opisom stroja | Postprocesiranje | Stanje |
|---|---|---|---|---|
| Tormach 770MX s microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Isporučuje se |
| Tormach 1300PL plazma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Isporučuje se |
| Sienci AltMill 2x4, 4x4 i 4x8 | grblHAL | `sienci-altmill-4x4.mch` i druge dvije veličine | `grblhal.cps` | Isporučuje se |
| Haas glodalice | Haas | `haas-vf2.mch` i druge | `haas.cps` | Isporučuje se |
| Glodalica s upravljačkom jedinicom Heidenhain | Heidenhain TNC (DIN/ISO) | Nema namjenske datoteke | `heidenhain.cps` | Isporučuje se |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Isporučuje se |
| LinuxCNC glodalica | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Isporučuje se |
| Mach3 glodalica | Mach3 | Predlošci iz doba Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Isporučuje se. Odaberite postprocesor ručno i provjerite ugrađenu upravljačku jedinicu. |
| Mach4 glodalica | Mach4 | Nema namjenske datoteke | `mach4.cps` | Isporučuje se |
| Sodick ALC400G za erodiranje žicom | **Nije potvrđeno.** Postprocesor je napisan za Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Isporučuje se. Odaberite postprocesor ručno. Nije potvrđeno da upravljačka jedinica ALC400G odgovara postprocesoru za Mark 21. |
| Sodick LN2W za erodiranje žicom (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Isporučuje se. Samo milimetri. Prije rezanja zamijenite ogledne tehnološke vrijednosti (režime obrade, visine vodilica) vrijednostima svoje upravljačke jedinice. |
| Brother HS-70A za erodiranje žicom | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Izrađen nacrt, nije provjereno na upravljačkoj jedinici. Unesite hodove i zamijenite ogledne režime obrade. Prije prvog rezanja pročitajte `docs/user-guide/brother-hs70a-first-test.md`. |

## Koji postprocesor odabrati?

1. **Pronađite svoju upravljačku jedinicu.** Na početnom zaslonu ili natpisnoj pločici upravljačke jedinice potražite proizvođača i model: na primjer Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL ili Sodick LN2W. Marka stroja nije dovoljna: isti model CNC glodala za drvo (router) može se isporučivati s različitim upravljačkim jedinicama.
2. **Upotrijebite točno podudaranje.** Ako CamCraft ima postprocesor za tu upravljačku jedinicu, upotrijebite njega. Upotrijebite odgovarajuću datoteku s opisom stroja ako postoji.
3. **Inače odaberite najbliži dijalekt.** Većina glodalica Fanuc tipa čita Fanuc postprocesor. LinuxCNC i PathPilot bliski su srodnici. Siemens i Heidenhain imaju vlastite postprocesore.
4. **Najprije probni hod u zraku.** Kada prvi put isprobavate postprocesor, pokrenite program u zraku (vreteno isključeno, Z podignut). Zabilježite svaki redak koji upravljačka jedinica odbije ili za koji javi upozorenje.
5. **Još uvijek ništa ne odgovara?** Pitajte na [CamCraft Discordu](https://discord.gg/bBWjkAgX5) ili otvorite prijavu (issue). Navedite model upravljačke jedinice i njezine poruke. Opišite što upravljačka jedinica zahtijeva. Nemojte slati programe izrađene drugim CAM softverom.

<a id="at-the-machine"></a>

## Na stroju

Program je napisan. Prije nego što počnete rezati metal, na upravljačkoj jedinici slijede tri koraka.

1. **Učitajte program.** Upotrijebite USB memoriju, mrežnu mapu ili DNC. Neki strojevi primaju SD karticu. PathPilot, Mach4 i LinuxCNC otvaraju datoteku izravno. Industrijske upravljačke jedinice mogu zahtijevati broj programa ili zadani naziv datoteke.
2. **Postavite nultočku obratka i duljine alata.**
   - **Nultočka obratka** (`G54` i druge) određuje gdje je nultočka izratka. Pronađite je tražilom ruba ili sondom.
   - **Duljine alata** određuju se dodirivanjem ili se mjere uređajem za mjerenje alata te se spremaju u tablicu alata upravljačke jedinice pod svakim brojem alata.
   - CamCraft plan stezanja navodi koju nultočku i koje alate program očekuje. Pogledajte [Planovi stezanja](@/guide/set-up/setups.md#setup-sheets).
3. **Provjerite program.** Napravite **probni hod u zraku** iznad izratka (dry run). Zatim prve pomake izvedite u načinu **single block** (redak po redak) uz smanjen **feed override** (korekciju posmaka) i držite ruku blizu tipke feed hold (zaustavljanje posmaka). Provjerite prvo poniranje i svaku izmjenu alata prije nego što pustite da program radi. Pogledajte [Provjera na stroju](@/guide/fundamentals/proving-out.md).

## Kako možete pomoći da CamCraft podrži vaš stroj

Većina novih strojeva i postprocesora dolazi od vlasnika koji nam kažu što njihova upravljačka jedinica radi. Provjere na stvarnim strojevima najbolji su dokaz koji možemo dobiti.

**Pošaljite nam:**

- **Podatke o svojem stroju i upravljačkoj jedinici:** proizvođača, model, model upravljačke jedinice i verziju softvera, s početnog zaslona ili natpisne pločice.
- **Priručnike proizvođača:** priručnike za programiranje ili rukovanje te popise G, M i T kodova od proizvođača stroja ili upravljačke jedinice, u obliku PDF-a ili poveznice.
- **Što vaša upravljačka jedinica prihvaća**, vlastitim riječima. Na primjer: „javlja alarm na G21”, „traži Z0 prije narezivanja navoja”, „lukovima treba R, a ne I/J”.
- **Točne poruke alarma** i redak koji je izazvao svaku od njih.
- **Rezultate hoda u zraku i probnog hoda** za CamCraft programe koje vam pošaljemo.
- **Brojčane podatke o svojem stroju:** hodove, raspon vretena, veličinu izmjenjivača alata, raspored rotacijskih osi, visine vodilica.

**Molimo, nemojte slati:**

- Programe izrađene drugim CAM softverom.
- Datoteke postprocesora iz drugih CAM proizvoda.
- Snimke zaslona ili dokumente drugog CAM softvera.
- Ništa što je obuhvaćeno ugovorom o povjerljivosti (NDA) ni datoteke koje ne smijete prosljeđivati.

CamCraft se razvija metodom čiste sobe (clean-room). Može učiti iz dokumenata proizvođača stroja i iz ponašanja vašeg stroja. Nikada ne uči iz koda ili izlaza drugog CAM proizvoda.

Pošaljite to na [CamCraft Discord](https://discord.gg/bBWjkAgX5) ili otvorite prijavu (issue) na [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Pojmovi koje ćete čuti

Ovi se pojmovi nalaze i u [pojmovniku](@/guide/reference/glossary.md).

| Pojam | Značenje |
|---|---|
| **STEP** (`.step`, `.stp`) | Neutralni format 3D modela koji čita većina CAD i CAM programa. |
| **Izvorna datoteka** (`.f3d`, `.sldprt`) | Vlastita datoteka CAD programa, s poviješću značajki koju je moguće uređivati. |
| **Dutchman** | Pretvarač izvornih CAD datoteka u SolidCraft konstrukcije. |
| **`.sc`** | Datoteka SolidCraft konstrukcije. CamCraft je otvara izravno. |
| **CL podaci** | Položaji reznog alata (cutter location): neutralni popis položaja alata koji CAM izrađuje prije bilo kojeg postprocesora. |
| **G-kod** | Tekstualni program koji upravljačka jedinica izvršava, s jednim pomakom ili naredbom po retku. |
| **Dijalekt** | Inačica G-koda pojedine upravljačke jedinice. Dvije upravljačke jedinice mogu istu riječ tumačiti različito. |
| **Work offset** (`G54` i druge) | Mjesto na stolu gdje je nultočka izratka, a postavlja je operater na stroju. |
| **Korekcija alata** (`H`, `D`) | Izmjerena duljina i polumjer alata, spremljeni u upravljačkoj jedinici pod brojem tog alata. |
| **Mjesto alata ili broj alata** | Broj `T` koji program poziva. Mora odgovarati alatu umetnutom na to mjesto na stroju. |
| **Single block** | Upravljačka jedinica izvrši jedan redak, a zatim čeka. To je siguran način da novi program prođete korak po korak. |
| **Probni hod (dry run) ili hod u zraku** | Izvođenje programa bez rezanja, kako bi se na siguran način pronašli alarmi i pogrešni pomaci. |

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
