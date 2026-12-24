+++
title = "Od modela do mašine"
description = "Kako dio prelazi put od 3D modela do mašine u pokretu: CAD, CAM, postprocesor, upravljačka jedinica i mašina, i gdje se uklapaju datoteka s opisom mašine (.mch) i postprocesor (.cps)."
weight = 0
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica odgovara na pitanja koja novi korisnici prvo postavljaju. Šta je postprocesor? Po čemu se razlikuje od datoteke s opisom mašine? Koji postprocesor odgovara mojoj upravljačkoj jedinici? Koju datoteku donosim iz svog CAD programa? Gdje se uklapa 3D štampa? Svaki odjeljak vodi na stranicu s detaljima.

<a id="the-five-steps"></a>

## Pet koraka

Dio prolazi kroz pet koraka. Svaki korak predaje jednu stvar sljedećem.

| Korak | Šta radi | Primjeri | Predaje dalje |
|---|---|---|---|
| 1. **CAD** | Crta oblik. Ne zna ništa o alatima ni mašinama. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Postavlja pripremak, stezanje obratka, alate i operacije. Generiše putanju alata, zatim je provjerava na neželjeno zasijecanje i sudare. | CamCraft | CL podaci (unutar projekta), spremljeni kao `.cc` |
| 3. **Post** | Pretvara neutralnu putanju alata u dijalekt G-koda jedne upravljačke jedinice: riječi, format brojeva, zaglavlje, izmjenu alata, rashladno sredstvo. | `.cps` postprocesori koje CamCraft isporučuje | G-kod (`.nc` i druge ekstenzije) |
| 4. **Upravljačka jedinica** | Čita G-kod red po red i pokreće motore. Svaki proizvođač govori svoj dijalekt i odbija ono što ne poznaje. | PathPilot, Mach3 i Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Program koji se izvršava, s nultim tačkama i korekcijama koje unosi operater |
| 5. **Machine** | Ose, vreteno ili žica, izmjenjivač alata, obrtni sto. Njena veličina i granice određuju šta je moguće. | Tormach, Sienci AltMill, Haas | Strugotina (ili iskre) |

CamCraft pokriva korake 2 i 3. CAD program pokriva korak 1. Koraci 4 i 5 pripadaju radionici: upravljačka jedinica dolazi s mašinom.

Postprocesor je prevodilac i ništa više. Ako je putanja alata pogrešna, postprocesor vjerno zapisuje pogrešan kod. Zato CamCraft provjerava program prije postprocesiranja. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md) i [Posebnosti postprocesora i mašina](@/guide/fundamentals/post-and-machine.md).

## Dijaloško programiranje: prečica na mašini

**Dijaloško programiranje** preskače korake 1 do 3. Na upravljačkoj jedinici operater popunjava obrazac za jednostavan posao (čeona obrada bloka, obrada pravougaonog džepa, bušenje rupa po kružnici, rezanje navoja), a upravljačka jedinica sama piše G-kod. Nema CAD modela, CAM-a ni postprocesora.

- **Dobro za:** brze pojedinačne komade i jednostavne oblike. Na mašini se radi brzo i nije potreban računar.
- **Umjesto toga koristite CAD i CAM za:** prave 3D oblike, mnogo operacija, dijelove koji se ponavljaju i sve što želite simulirati i provjeriti na neželjeno zasijecanje alata u komad prije nego što napravite rez.

Primjeri dijaloških upravljačkih jedinica su PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS i dijaloški dio upravljačke jedinice za žičanu eroziju Sodick. Mnoge radionice koriste oboje: dijaloško programiranje za brze poslove, a CAM za ostalo. CamCraft ne zamjenjuje dijalošku upravljačku jedinicu.

## Vrste CNC mašina

Pet koraka isto je za svaku vrstu mašine. Razlikuje se način na koji mašina skida materijal, a time i to koje operacije, datoteka s opisom mašine i postprocesor su vam potrebni. [Vrste mašina](@/guide/check-and-post/machines.md) navodi šta svaka vrsta omogućava.

| Vrsta | Skida materijal pomoću | Primjeri mašina | U CamCraftu |
|---|---|---|---|
| Glodalica (3-osna) | rotirajućeg reznog alata, dio miruje | Tormach 770MX i 1100MX, Haas VF-2, Makera Carvera, LinuxCNC glodalice | Da |
| Glodalica sa 4. ili 5. osom | reznog alata uz obrtni sto ili nagibnu glavu | Tormach s microARC 4 | Da: 3+1, 4-osna i 5-osna obrada (pogledajte [Višeosna obrada](@/guide/multi-axis/_index.md)) |
| Ruter | brzog vretena iznad velikog ravnog stola | Sienci AltMill, Tormach 24R | Da |
| Strug | nepomičnog alata, dio se okreće | Tormach 8L, 15L, 15LX | Da: struganje (pogledajte [Struganje](@/guide/operations/operations-turning.md)) |
| Plazma | električnog luka kroz lim | Tormach 1300PL | Da (pogledajte [Plazma](@/guide/operations/operations-plasma.md)) |
| Vodeni mlaz | mlaza vode i abraziva pod visokim pritiskom | Datoteke mašina s vodenim mlazom koje sami napišete | Operacija Waterjet Profile i postprocesor `waterjet-iso.cps`. Nijedna datoteka mašine s vodenim mlazom ne isporučuje se. Pogledajte [Vodeni mlaz](@/guide/operations/operations-waterjet.md). |
| Žičana erozija | iskri s tanke žice, dio je u vodi | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Da: Wire Contour. Postprocesori za žičanu eroziju navedeni su pod [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors). Pogledajte [EDM](@/guide/operations/operations-edm.md). |
| Uronska erozija | iskri s oblikovane elektrode | Bilo koja mašina za uronsku eroziju s riječima u ISO stilu | Generički predložak `sinker-edm.mch` i postprocesor `sinker-iso.cps`. Njegove EDM kodove unosite sami. |

## 3D printanje je drugačiji put

Da biste dio **isprintali** umjesto da ga režete, lanac je **CAD, zatim STL (ili 3MF), zatim slicer, pa printer**. Slicer reže model na slojeve i piše G-kod printera. To je **izvan opsega CamCrafta**. CamCraft pravi putanje alata za rezanje, a ne slojeve za printanje.

- **Sliceri otvorenog koda:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Komercijalni sliceri:** Simplify3D. Za printere sa smolom: Lychee Slicer i Chitubox.

Većina proizvođača printera uputi vas na jedan od ovih. Koristite onaj koji ima profil za vaš printer.

<a id="design-files-native-and-neutral"></a>

## Datoteke dizajna: izvorne i neutralne

Svaki CAD program sprema vlastitu **izvornu** datoteku. Ona sadrži kompletnu historiju karakteristika (skice, ekstrudiranja i zaobljenja koja i dalje možete uređivati). **Neutralna** datoteka, kao što je STEP, sadrži samo konačni oblik, pa je može pročitati bilo koji program.

| Datoteka | Iz | Vrsta | Otvara li se u CamCraftu? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Izvorna | Da, direktno |
| `.step`, `.stp` | Bilo koji CAD program (izvoz) | Neutralna, samo oblik | Da, direktno |
| `.f3d` | Fusion | Izvorna | Ne. CamCraft je odbija i u poruci je navodi po imenu. Izvezite STEP ili je pretvorite pomoću alata Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Izvorna | Ne. Izvezite STEP ili je pretvorite pomoću alata Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Izvorna | Ne. Izvezite STEP ili je pretvorite pomoću alata Dutchman. |
| `.stl`, `.obj` | 3D printanje, skeniranja | Samo trouglovi | Da, ali nema pravih krivih ni površina. Pogledajte [Prvo pokretanje](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D crteži | 2D profili | Da, kao profil na pripremku. Pogledajte [Postavljanje DXF profila](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotipi, natpisi | 2D vektorska grafika | Da, kao profil na pripremku, putem MCP i skriptnih `import_svg` naredbi. Desktop prozor još nema stavku menija za SVG. |

Postoje dva puta iz tuđeg CAD programa:

- **Izvezite STEP.** Zadržava samo oblik i radi svuda.
- **Pretvorite pomoću alata Dutchman.** Zadržava historiju koja se može uređivati u SolidCraftu.

**Dutchman** je zaseban pretvarač izvornih CAD datoteka u SolidCraft dizajne. Čita izvorne datoteke iz više CAD programa i piše SolidCraft dizajn (`.sc`). Zadržava karakteristike koje se mogu uređivati tamo gdje ih je moguće preslikati, a zadržava konačni oblik tamo gdje nije. Zatim SolidCraft uređuje dizajn, a CamCraft obrađuje dio. Dutchman je u ranoj fazi razvoja: provjerite u njegovom rezultatu šta je preneseno. Nije dio CamCrafta.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Ko pokriva koje korake

| Paket | CAD | CAM | Pokretanje postprocesora | Upravljačka jedinica | Mašina | Napomena |
|---|---|---|---|---|---|---|
| SolidCraft i CamCraft | Da | Da | Da | | | Dvije aplikacije. CamCraft direktno otvara `.sc` i STEP te isporučuje vlastite postprocesore. |
| Fusion | Da | Da | Da | | | Jedna aplikacija za dizajn, CAM i postprocesore. |
| SolidWorks i CAM dodatak | Da | Da | Da | | | CAD iz SolidWorksa. CAM i postprocesori iz dodatka. |
| Tormach i PathPilot | | | | Da | Da | Proizvođač mašine isporučuje upravljačku jedinicu. PathPilot je zasnovan na LinuxCNC-u. |
| Mach3 ili Mach4 | | | | Da | | Program za PC koji služi kao upravljačka jedinica za mnoge hobi i naknadno opremljene mašine. Potrebna mu je ploča za upravljanje kretanjem. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Datoteka mašine i postprocesor: na šta svako od njih odgovara

Obje datoteke opisuju stranu mašine, ali za različite čitaoce. **Datoteka s opisom mašine** namijenjena je CamCraftu. **Postprocesor** je namijenjen upravljačkoj jedinici.

**Datoteka s opisom mašine (`.mch`): "Šta ova mašina fizički može?"**

- Hodovi i granice osa (X, Y, Z, obrtne ose A i B, ose žice U i V).
- Kinematika: gdje se nalazi obrtna osa i u kojem se smjeru okreće.
- Raspon broja obrtaja vretena i snaga te granice posmaka.
- Veličina izmjenjivača alata.
- Za žičanu eroziju: njeni EDM kodovi i podaci o žici.
- Koji postprocesor CamCraft nudi za nju, kada ga datoteka navodi.

CamCraft je koristi za planiranje i provjeru. Odbija putanju koju mašina ne može dosegnuti. **Show work envelope** crta hod mašine kao konturu u prikazu. Primjer je `assets/machines/tormach-770mx-microarc4.mch`. Pogledajte [Vrste mašina](@/guide/check-and-post/machines.md).

**Postprocesor (`.cps`): "Kako ova upravljačka jedinica želi da bude zapisano?"**

- G, M i T riječi i koje od njih upravljačka jedinica prihvata.
- Format brojeva (decimalna tačka, cifre, inči ili mm).
- Zaglavlje programa, izmjena alata, rashladno sredstvo i kraj programa.
- Lukovi (I/J ili R), fiksni ciklusi i nulte tačke radnog predmeta.
- Detalji dijalekta, kao što je Heidenhain Klartext nasuprot DIN/ISO.

Primjer je `assets/posts/tormach.cps`. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors).

Jedan postprocesor može služiti za mnoge mašine. Na primjer, više datoteka mašina dijeli Tormach PathPilot postprocesor. Jednoj mašini treba postprocesor za jezik kojim govori njena upravljačka jedinica. Sama datoteka mašine ne znači da postoji odgovarajući postprocesor.

## Alati: treća stvar koja je potrebna postprocesoru

Osim dijela i mašine, CAM-u su potrebni vaši **rezni alati**: prečnik, broj zuba, poluprečnik vrha alata, dužina i držač alata. Upravljačka jedinica ima vlastitu **tabelu alata**: brojeve džepova magacina te dužine i prečnike koje je izmjerila. **Broj** alata povezuje to dvoje. Postprocesor zapisuje `T5 M6`, a upravljačka jedinica traži alat 5.

| U CamCraftu | Uvoz i izvoz |
|---|---|
| Ugrađeni **katalog** uobičajenih alata iz kojeg možete birati | `.camtools`: vlastita biblioteka CamCrafta, s držačima alata |
| Vaša **biblioteka**: spremite alate i ponovo ih koristite u različitim projektima | `.csv`: tabela alata Tormach PathPilot |
| **Držači alata**: izaberite iz biblioteke držača ili nacrtajte profil držača | `.TCM`: Hurco WinMax biblioteka alata |
| **Brojevi alata** koje postavite tako da odgovaraju džepovima magacina vaše mašine | |

Uvozom tabele iz upravljačke jedinice preuzimaju se i njeni brojevi alata, pa postprocesirani programi pozivaju prave alate. Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md) za korake, načine uvoza i ograničenja.

## Šta ulazi u CamCraft i šta izlazi iz njega

| | Uvozi | Izvozi |
|---|---|---|
| **Model dijela** | STEP, `.sc`, STL, OBJ | Ostaje u projektu |
| **Profili** | DXF, SVG | Ostaje u projektu |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, modeli tijela alata | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch` datoteke mašina | Uređuje se i sprema u projektu |
| **Fixtures** | Modeli škripaca i steznih naprava. Pogledajte [Stezanje obratka](@/guide/set-up/workholding.md). | |
| **Program** | | G-kod putem odabranog postprocesora i planovi stezanja |
| **Projekat** | `.cc` (starije datoteke: `.camproj`) | `.cc` (sve navedeno iznad u jednoj datoteci; `.camproj` datoteka se i dalje otvara) |

## Parovi mašina i postprocesora

Ove datoteke mašina i postprocesori isporučuju se uz CamCraft. Datoteka mašine je polazna tačka: provjerite njen hod, alate i sigurne razmake u odnosu na svoju mašinu. [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors) sadrži potpun popis.

| Mašina | Upravljačka jedinica | Datoteka mašine | Pokretanje postprocesora | Stanje |
|---|---|---|---|---|
| Tormach 770MX s microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Isporučuje se |
| Tormach 1300PL plazma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Isporučuje se |
| Sienci AltMill 2x4, 4x4 i 4x8 | grblHAL | `sienci-altmill-4x4.mch` i druge dvije veličine | `grblhal.cps` | Isporučuje se |
| Haas glodalice | Haas | `haas-vf2.mch` i druge | `haas.cps` | Isporučuje se |
| Glodalica s upravljačkom jedinicom Heidenhain | Heidenhain TNC (DIN/ISO) | Nema namjenske | `heidenhain.cps` | Isporučuje se |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Isporučuje se |
| LinuxCNC glodalica | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Isporučuje se |
| Mach3 glodalica | Mach3 | Predlošci iz doba Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Isporučuje se. Ručno odaberite postprocesor i provjerite instaliranu upravljačku jedinicu. |
| Mach4 glodalica | Mach4 | Nema namjenske | `mach4.cps` | Isporučuje se |
| Sodick ALC400G za žičanu eroziju | **Nije potvrđeno.** Postprocesor je napisan za Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Isporučuje se. Ručno odaberite postprocesor. Nije potvrđeno da upravljačka jedinica ALC400G odgovara postprocesoru za Mark 21. |
| Sodick LN2W za žičanu eroziju (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Isporučuje se. Samo milimetri. Prije nego što napravite rez, zamijenite primjere tehnoloških vrijednosti (skupove parametara generatora, visine vodilica) vrijednostima svoje upravljačke jedinice. |
| Brother HS-70A za žičanu eroziju | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Nacrt, nije provjeren na upravljačkoj jedinici. Unesite hodove osa i zamijenite primjere skupova parametara generatora. Prije prvog reza pročitajte `docs/user-guide/brother-hs70a-first-test.md`. |

## Koji postprocesor da odaberem?

1. **Pronađite svoju upravljačku jedinicu.** Na početnom ekranu ili natpisnoj pločici upravljačke jedinice potražite proizvođača i model: na primjer Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL ili Sodick LN2W. Marka mašine nije dovoljna: jedan model CNC rutera može se isporučivati s različitim upravljačkim jedinicama.
2. **Koristite tačno podudaranje.** Ako CamCraft ima postprocesor za tu upravljačku jedinicu, koristite ga. Koristite odgovarajuću datoteku s opisom mašine kada takva postoji.
3. **Inače izaberite najbliži dijalekt.** Većina glodalica Fanuc tipa čita Fanuc postprocesor. LinuxCNC i PathPilot su bliski srodnici. Siemens i Heidenhain imaju vlastite postprocesore.
4. **Najprije rez u prazno.** Kada prvi put isprobavate postprocesor, režite u prazno (vreteno isključeno, Z podignut). Zabilježite svaki red koji upravljačka jedinica odbije ili za koji upozori.
5. **Još uvijek ništa ne odgovara?** Pitajte na [CamCraft Discord](https://discord.gg/bBWjkAgX5) ili otvorite prijavu problema. Navedite model upravljačke jedinice i njene poruke. Opišite šta upravljačka jedinica traži. Nemojte slati programe napravljene drugim CAM softverom.

<a id="at-the-machine"></a>

## Na mašini

Program je napisan. Prije nego što napravite rez u metalu, na upravljačkoj jedinici se dešavaju tri stvari.

1. **Učitajte program.** Koristite USB memoriju, mrežni dijeljeni folder ili DNC. Neke mašine primaju SD karticu. PathPilot, Mach4 i LinuxCNC otvaraju datoteku direktno. Industrijske upravljačke jedinice mogu zahtijevati broj programa ili zadano ime datoteke.
2. **Podesite nultu tačku radnog predmeta i dužine alata.**
   - **Nulta tačka radnog predmeta** (`G54` i ostale) određuje gdje je nulta tačka dijela. Pronađite je tražilom ivica ili sondom.
   - **Dužine alata** određuju se dodirom ili se mjere uređajem za mjerenje alata i pohranjuju u tabeli alata upravljačke jedinice pod brojem svakog alata.
   - CamCraft plan stezanja navodi koju nultu tačku i koje alate program očekuje. Pogledajte [Planovi stezanja](@/guide/set-up/setups.md#setup-sheets).
3. **Provjerite program.** Izvedite **rez u prazno** iznad dijela (probni hod). Zatim za prve pomake radite u režimu **pojedinačne rečenice** sa smanjenom **korekcijom posmaka** i držite ruku blizu tipke za zaustavljanje posmaka (feed hold). Provjerite prvo aksijalno spuštanje alata u materijal i svaku izmjenu alata prije nego što pustite program da radi. Pogledajte [Probno puštanje](@/guide/fundamentals/proving-out.md).

## Kako možete pomoći da CamCraft podrži vašu mašinu

Većina novih mašina i postprocesora dolazi od vlasnika koji nam kažu šta njihova upravljačka jedinica radi. Provjere na stvarnim mašinama najbolji su dokaz koji možemo dobiti.

**Molimo vas da podijelite:**

- **Vaša mašina i upravljačka jedinica:** proizvođač, model, model upravljačke jedinice i verzija softvera, s početnog ekrana ili natpisne pločice.
- **Priručnici proizvođača:** priručnici za programiranje ili rukovanje i liste G, M i T kodova od proizvođača mašine ili upravljačke jedinice, kao PDF ili link.
- **Šta vaša upravljačka jedinica prihvata**, vašim riječima. Na primjer: „javlja alarm na G21“, „traži Z0 prije narezivanja navoja“, „lukovima treba R, a ne I/J“.
- **Tačne poruke alarma** i red koji je izazvao svaku od njih.
- **Rezultate rezova u prazno i probnih hodova** CamCraft programa koje vam pošaljemo.
- **Brojčane podatke vaše mašine:** hodove osa, raspon brzina vretena, veličinu izmjenjivača alata, raspored obrtnih osa, visine vodilica.

**Molimo vas da ne dijelite:**

- Programe napravljene drugim CAM softverom.
- Datoteke postprocesora iz drugih CAM proizvoda.
- Snimke ekrana ili dokumente drugog CAM softvera.
- Bilo šta pod ugovorom o povjerljivosti (NDA), niti datoteke koje ne smijete prosljeđivati.

CamCraft se razvija po principu čiste sobe (clean-room). Može učiti iz dokumenata proizvođača mašine i iz toga kako se vaša mašina ponaša. Nikada ne uči iz koda ili izlaza drugog CAM proizvoda.

Pošaljite to na [CamCraft Discord](https://discord.gg/bBWjkAgX5) ili otvorite prijavu problema na [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Izrazi koje ćete čuti

Ovi izrazi nalaze se i u [rječniku pojmova](@/guide/reference/glossary.md).

| Izraz | Značenje |
|---|---|
| **STEP** (`.step`, `.stp`) | Neutralni format 3D modela koji čita većina CAD i CAM programa. |
| **Izvorna datoteka** (`.f3d`, `.sldprt`) | Vlastita datoteka CAD programa, s historijom karakteristika koja se može uređivati. |
| **Dutchman** | Konverter iz izvornih CAD datoteka u SolidCraft dizajne. |
| **`.sc`** | Datoteka SolidCraft dizajna. CamCraft je otvara direktno. |
| **CL podaci** | Položaj alata (cutter location): neutralna lista položaja alata koju CAM pravi prije bilo kojeg postprocesora. |
| **G-kôd** | Tekstualni program koji upravljačka jedinica izvršava, jedan pomak ili naredba po redu. |
| **Dijalekt** | Varijanta G-kôda jedne upravljačke jedinice. Dvije upravljačke jedinice mogu različito tumačiti istu riječ. |
| **Work offset** (`G54` i ostale) | Gdje se na radnom stolu nalazi nulta tačka dijela; podešava je operater na mašini. |
| **Korekcija alata** (`H`, `D`) | Izmjerena dužina i radijus alata, pohranjeni u upravljačkoj jedinici pod brojem tog alata. |
| **Mjesto u magacinu ili broj alata** | Broj `T` koji program poziva. Mora odgovarati alatu postavljenom na to mjesto na mašini. |
| **Pojedinačna rečenica** | Upravljačka jedinica izvrši jedan red, a zatim čeka. To je siguran način da se korak po korak prođe kroz novi program. |
| **Probni hod ili rez u prazno** | Izvršavanje programa bez rezanja, kako bi se alarmi i pogrešni pomaci pronašli na siguran način. |

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
