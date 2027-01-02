> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Obrada posla za Agie Classic Cut 2S postprocesorom

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

CamCraft direktno zapisuje nominalnu konturu, manifest resursa i skriptu komada. Posao se otvara s nula koraka erozije. On zahtijeva čelik za rad u hladnom stanju (materijal 0001), žicu Berco Cut 0.25 mm i ciljanu hrapavost površine Ra 0.30 µm. Prije dodjele bilo kakvih koraka rezanja provjerite na instaliranoj upravljačkoj jedinici tehnologiju koja stvarno važi za rad. Upravljačka jedinica izračunava odmake i doradne rezove. Pregled središta žice u programu CamCraft koristi reprezentativni zazor završne obrade od 0.005 mm.

## Obrada postprocesorom iz radnog prostora za žičanu eroziju

1. Montirajte **AGIECUT Classic 2S (template)** kao mašinu na kojoj se izvodi ovo stezanje (setup). U uređivaču mašine otvorite **EDM** i dodajte skup parametara (condition) s ID oznakom **AGIE_QN2**, ulogom **rough** (gruba obrada), prečnikom žice **0.25 mm** i zazorom za pregled **0.005 mm**. Primijenite ovu izmjenu na montiranu mašinu. U izborniku postprocesora odaberite **Agie Wire EDM (AgieVision)** za žičanu eroziju.
2. Definirajte pravougaoni pripremak poravnat s osama, najviše 350 × 250 mm u tlocrtu. Odaberite debljinu pripremka od 15, 20, 40 ili 80 mm. Pripremak i koordinatni početak obratka zajedno moraju stati u taj raspon. Na upravljačkoj jedinici Agie Control provjerite instaliranu nultu tačku radnog predmeta i raspoloživi hod osa. CamCraft odbija profile s navedenim ograničenjem hoda po X ili Y, jer njegov pregled ne može provjeriti cijelu rezidentnu putanju u odnosu na to ograničenje. Prvi, nezakrenuti koordinatni početak obratka postavite na gornju površinu pripremka. Njegov XY položaj određuje koordinate posla.
3. Koristite jedan modelirani obradak i kreirajte jednu operaciju **Wire Contour**. Za dva do devet žigova na istom pripremku slijedite **Grupiranje pridržanih žigova** u nastavku. Za otvor matrice slijedite **Odabir otvora matrice** u nastavku. Za dva otvora u jednoj ploči slijedite **Grupiranje dva otvora matrice u jednoj ploči** u nastavku. Za žig odaberite cijeli model žiga. Koristite žig s ravnim stranicama, vertikalnim stijenkama i ravnim krajevima na ravnima pripremka. Kosa lica su podržana. Oko nominalnog poligona ostavite najmanje 0.4 mm pripremka. Oštri uglovi mogu zahtijevati više pripremka: postprocesor provjerava i presjek dviju odmaknutih linija lica te prostor koji žica prelazi na tom uglu. CamCraft provjerava svaki ugao s izmjerenim odmakom grube obrade za odabranu debljinu pripremka. Višak pripremka oko poligona već uključuje poluprečnik žice od 0.125 mm. Neke konture s uvučenim dijelovima su podržane. Tijesan unutrašnji ugao ne prolazi ako odmak grube obrade za odabranu debljinu pripremka ostavlja više od 0.002 mm na nominalnom vrhu. Kratki segmenti i blisko razmaknuta lica ne prolaze ako se susjedne putanje grube obrade mogu dodirnuti. Žig mora imati ravno vanjsko lice koje omogućava da prilaz u cijelosti ostane na otpadnoj strani. Dodatna tijela, odabrani potprofili, rupe i stepenice se odbijaju. Odaberite žicu od 0.25 mm i skup parametara **AGIE_QN2**. Postavite radne ravni na vrh i dno pripremka i navedite kako se žig pridržava. Postavka pridržavanja potvrđuje da je žig poduprt kada se oslobodi. Žica mora ostati vertikalna. Konus, četveroosna obrada, potpuno erodiranje (burnout), izričito zadani laki završni prolazi, mostići i modeli steznih naprava nisu podržani.
4. Središte unaprijed izbušene rupe od 2 mm za uvlačenje žice postavite u otpadni dio. Cijela rupa mora biti unutar pripremka. Omogućite okomit prilaz unutrašnjem dijelu ravnog lica, s najmanje 3 mm prilaza i najmanje 3 mm ravnog lica sa svake strane ulaza. Generirajte operaciju.
5. Otvorite **Post**, odaberite **One program** i ostavite opće postavke postprocesora na zadanim vrijednostima. U odjeljku **Wire EDM technology** za žičanu eroziju postavite **Separation cut length (mm)** na **1.0**. Kod zatvorene konture nula ostavlja odvajanje neodređenim i onemogućava postprocesor. Za otvoreni odrez pogledajte **Postprocesorski izlaz za ravan otvoreni odrez**. Ova dužina primjenjuje se na segment odvajanja koji generira upravljačka jedinica Agie Control. U pregledu posla na upravljačkoj jedinici provjerite njegov položaj, doradne rezove i redoslijed oslobađanja. Unesite nadređeni folder i novi **Job folder name**, naprimjer `PUNCH40`. Koristite do osam velikih slova ili cifara, a prvi znak mora biti slovo. Postprocesor objavljuje cijeli direktorij nakon validacije. Da zadržite raniji posao, novom dajte drugačiji naziv.

### Odabir otvora matrice

Koristite ploču koja se zadržava kao obradak, debljine 20 mm, s jednim prolaznim otvorom, ravnim gornjim i donjim površinama i vertikalnim stijenkama. Druge debljine ploče se odbijaju: upravljačka jedinica provjerila je ciklus za matricu samo pri 20 mm. Na kartici **Geometry** operacije Wire Contour odaberite **Edges** i dvaput kliknite jednu ivicu gornjeg ruba otvora da uzmete cijeli rub, ili uz Ctrl+klik ili Shift+klik odaberite njegove povezane ivice jednu po jednu. Stranu žice postavite na **Die**, a **Freed piece captured** postavite kada stezanje pridržava oslobođeni izrezani komad. CamCraft upoređuje odabrani rub s otvorom ploče po punoj visini. Slijepi džep, vanjska ivica ili nepotpun rub se odbijaju.

Zaobljeni uglovi tijela (STEP model) upisuju se kao lukovi. CamCraft čita svaki luk nazad iz mreže modela, kao što to radi Wire Contour, i ISO objekat ima iste blokove `G03` kao i za tehnički crtež otvora. Tada se primjenjuju uslovi iz **Otvor matrice iz DXF lanca linija i lukova**. Ako se lukovi ne mogu upisati, CamCraft koristi fasete kao ravne stijenke, i odbijanje također kaže zašto lukovi nisu upisani.

Otvor od ravnih stijenki mora biti konveksan. Upravljačka jedinica odmiče putanju matrice prema unutrašnjosti otvora, pa je svaki ugao otvora unutrašnji ugao ploče. Ugao ne prolazi ako odmak grube obrade iz reda za 20 mm (0.245 mm) ostavlja više od 0.002 mm na nominalnom vrhu; to vrijedi za svaki ugao. Ugao s međusobno okomitim stranicama ne prolazi. Fasete mreže, kao na fasetiranim krajevima primjera, prolaze kada su dovoljno duge da održe svoje grube uglove razdvojene. Između svake stijenke i ivice pripremka ostavite najmanje 0.4 mm ploče i pripremka.

Cijelu rupu od 2 mm za uvlačenje žice postavite unutar otvora. CamCraft ulazi u najbližu ravnu stijenku koja ima najmanje 3 mm prilaza od rupe i najmanje 3 mm ravne stijenke sa svake strane okomitog ulaza. Tačka ulaza ostaje najmanje 0.4 mm udaljena od svake druge stijenke. ISO objekat navodi nominalni otvor suprotno od kazaljke na satu počevši od ulaza, a skripta stezanja navodi stranu matrice (`c_die`).

### Grupiranje dva otvora matrice u jednoj ploči

Koristite jednu ploču koja se zadržava kao obradak, s tačno dva prolazna otvora, jedno stezanje, pripremak od 20 mm i isti skup parametara za žicu **AGIE_QN2** za obje operacije. Ploča mora biti jedini model, bez postavljenog crteža. Kreirajte po jednu operaciju **Wire Contour** za svaki otvor. Odaberite gornji rub svakog otvora, unesite njegovu vlastitu rupu za uvlačenje žice unutar tog otvora i potvrdite pridržavanje njegovog izrezanog komada. Svaki otvor mora ispunjavati pravila iz odjeljka **Odabir otvora matrice** iznad. Između dva područja rezanja ostavite slobodan pojas ploče duž X ili Y. Područje rezanja svakog rada obuhvata otvor, njegovu rupu za uvlačenje žice, prilaz od 3 mm, najudaljeniji ugao grube obrade i poluprečnik žice od 0.125 mm. Generirajte obje operacije i postprocesorom ih zapišite u novi folder posla s nazivom od najviše sedam znakova. CamCraft odbija žig i matricu u istoj grupi, isti otvor odabran dvaput, ploču s drugim brojem otvora i AGIE_BERCO_RA035.

Pokrenite originalni primjer s dva otvora iz korijenskog direktorija projekta.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Folder `DUODI20` sadrži dvije ISO datoteke, jednu SBR i jednu SBL. Kod lijevog rada `CUT1` žica se uvlači na X−35.5 Y0. Kod desnog rada `CUT2` žica se uvlači na X24.5 Y0. Oba rada navode stranu matrice (`c_die`) i pozivaju se na jedan kvalitet CCB030. Svakom radu dodijelite red TECCUT.

U offline provjeri na upravljačkoj jedinici svaki rad je nakon TECCUT prikazao **Matrijs** i `CCB030[4]`, s odmacima od 0.245, 0.155, 0.140 i 0.134 mm unutar svog otvora. Formalna provjera nije prijavila greške. Na grafičkom prikazu prvo je izrezan glavni prolaz oba otvora, zatim dva odvajanja od 1 mm, pa tri doradna reza za `CUT1` i tri doradna reza za `CUT2`. Nijedan rezni pokret nije prešao preko ploče između otvora. Poduprite oba izrezana komada prije nego što upravljačka jedinica oslobodi pojedini segment odvajanja. Prije pokretanja posla u pregledu na upravljačkoj jedinici provjerite svaki odmak prema unutra i oslobađanje oba izrezana komada.

<a id="qn2-offsets-by-stock-thickness"></a>

### Odmaci QN2 prema debljini pripremka

Upravljačka jedinica Agie Control izračunala je ove odmake središta žice na ravnim vanjskim licima sintetičkog pravougaonog žiga. Sve dimenzije su u milimetrima. Posao AgieVision šalje nominalnu geometriju. Rezidentna tehnologija primjenjuje svaki odmak. Pregled postprocesora navodi odmake za odabranu debljinu. Provjerite ih na upravljačkoj jedinici prije GRAFICHECK i FORMALCHECK.

| Debljina pripremka | Gruba obrada | Doradni rez 1 | Doradni rez 2 | Doradni rez 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Provjera razmaka zaokružuje zbir odmaka grube obrade i poluprečnika žice naviše na sljedeću desetinku milimetra. Za ove četiri debljine to daje 0.4 mm na ravnom licu. Na šiljatom uglu postprocesor zasebno provjerava kosi spoj (miter) za tu debljinu. Druge debljine se odbijaju. Za njih su potrebna vlastita mjerenja na upravljačkoj jedinici.

### Zahtjev za Ra 0.35 µm za jedan žig od 20 mm

Za jedan žig u obliku zatvorenog poligona u čeliku za hladni rad debljine 20 mm možete zatražiti kvalitet **CCB035** umjesto CCB030. Dodajte montirani mašinski skup parametara generatora s ID-om **AGIE_BERCO_RA035**, ulogom **rough** (gruba obrada), prečnikom žice **0.25 mm** i zazorom za pregled **0.005 mm**. Odaberite **AGIE_BERCO_RA035** u polju za skup parametara u Wire Contour. Projektna datoteka čuva taj odabir. Posao zahtijeva **Ra 0.35**, **Te 1.50** i **Tkm 1.00**, s uključenom opcijom brzine (**Snelheid** na upravljačkoj jedinici) i s isključene druge dvije opcije. Posao ne aktivira nijednu tehnologiju: nakon uvoza rad prikazuje **CCB035[0]**. Sve ostale datoteke posla iste su kao za CCB030.

Na offline upravljačkoj jedinici zaglavlje TECCUT za ovaj zahtjev prikazuje **TYPE:VS**, a TECCUT unaprijed odabire tehnologiju za Ra 0.35 **`estbca25nsn060b035020`**. Prepoznajte tehnologiju po ovom nazivu. Broj u prvoj koloni TECCUT je udaljenost podudaranja koja se mijenja sa zahtjevom; to nije broj reda. Kada je ova tehnologija dodijeljena, rad ima **5 prolaza** (glavni rez i četiri doradna prolaza) s ovim odmacima: **0.234, 0.189, 0.154, 0.139 i 0.129 mm**. Posljednji doradni prolaz ide u smjeru glavnog reza i završava na licu konture. Ako se zaglavlje, unaprijed odabrana tehnologija, broj prolaza ili odmaci razlikuju, stanite i nemojte rezati. Ra je zahtijevana vrijednost; površinu može izmjeriti samo stvarni, fizički rez.

CamCraft odbija AGIE_BERCO_RA035 za druge debljine pripremka, otvor matrice, otvoreni odrez, grupu žigova i DXF kružnicu ili oblik trkaće staze. Nijedna datoteka se ne zapisuje. Za te poslove koristite AGIE_QN2.

Pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` u novi direktorij `FINE20`.

### Zahtjev za Cobra Cut D 0.25 mm za jedan žig od 40 mm

Za jedan žig u obliku zatvorenog poligona u čeliku za hladni rad debljine 40 mm možete koristiti žicu Cobra Cut D 0.25 mm. Dodajte montirani mašinski skup parametara generatora s ulogom **rough** (gruba obrada), prečnikom žice **0.25 mm** i zazorom za pregled **0.005 mm** te ga odaberite u polju za skup parametara u Wire Contour. Svaki skup parametara zahtijeva vlastiti naziv kvaliteta:

| Skup parametara | Kvalitet | Zahtjev | Prolazi | Odmaci u mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tri opcije isključene | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tri opcije isključene | 3 | 0.245, 0.165, 0.140 |

I komad i rad zadaju žicu **Cobra Cut D 0.25**. Posao zadržava odvajanje od 1 mm. CamCraft koristi prvi odmak kvaliteta za svoje provjere sigurnog razmaka pri gruboj obradi. Odmaci potiču iz dva sintetička offline posla. To su vrijednosti kretanja; površinu je moguće izmjeriti samo na fizičkom dijelu. Prije nego što dodijelite TECCUT, provjerite da upravljačka jedinica prikazuje Cobra Cut D 0.25, zahtijevani kvalitet i broj prolaza. Ako se nešto od toga razlikuje, stanite i nemojte rezati.

CamCraft odbija AGIE_COBRA_RA030 i AGIE_COBRA_RA070 za druge debljine pripremka, otvor matrice, otvoreni odrez, grupu žigova i DXF kružnicu ili oblik trkaće staze. Nijedna datoteka se ne zapisuje.

## Isprobajte sintetički žig

Iz korijenskog direktorija projekta pokrenite priloženu skriptu pomoću lokalno izgrađene CLI verzije desktop aplikacije CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skripta uvozi originalni pravougaoni žig dimenzija 40 × 20 × 20 mm, postavlja ga u pripremak dimenzija 80 × 60 × 20 mm i zadaje tačku uvlačenja žice na X−30 Y0. Njen poziv postprocesora bira rez za odvajanje pomoću `options: {separationLengthMm: 1.0}`. Vrh pripremka je Z0 u poslu. Direktorij `PUNCH40` sadrži nominalnu konturu u `PUNCH40.ISO`, njenu uvoznu referencu u `PUNCH40.SBR` te komad, početnu tačku i zahtijevani kvalitet u `PUNCH40.SBL`. Postojeća odredišta se odbijaju. Da biste napravili još jedan posao, izmijenite izlazni naziv u skripti.

Za kosi ulaz pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` s novim odredištem `POLY20`. Ovaj petougaoni žig ima ulazno lice s nagibom 3:4. Iz rupe za uvlačenje žice na X−20.5 Y6 prilazi se tački X−12.5 Y0 okomito na sredinu tog lica.

Pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` za ulazno lice s nagibom 7:10. Posao `SLOPE20` zadržava bušenu rupu na X−20.5 Y6. Njegov okomiti ulaz pada između ISO koordinata s pet decimala. CamCraft može pomjeriti ulaz do 0.00001 mm prema otpadu, pri čemu čuva prilaz, prostor za odvajanje i siguran razmak prolaza grube obrade. Oba posla otvaraju se s nula koraka erozije, kao i pravougaoni posao.

Pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` za uvučeni zarez širine 20 mm i dubine 1 mm. Posao `NOTCH20` ulazi na X−20 Y0 iz rupe na X−30 Y0. Nominalni vrh zareza je na X0 Y9. Posao se otvara s nula koraka erozije, kao i ostali poslovi.

Pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` za otvor matrice. Skripta odabire cijeli gornji rub ploče dimenzija 60 × 60 × 20 mm u pripremku dimenzija 70 × 70 × 20 mm. Otvor s 38 stranica ima ravne stijenke na X±12.5 i polukružne krajeve sastavljene od ravnih faseta. Posao `DIE20` ulazi u stijenku na X−12.5 Y0 iz rupe na X−5.5 Y0. Otvara se s nula koraka erozije. Njegova skripta postavke je skripta za žig, sa stranom matrice.

## Grupiranje pridržanih žigova

Koristite jedno stezanje s pripremkom od 20 mm i dva do devet potpunih modeliranih žigova. Za svaki žig kreirajte **Wire Contour**. Za sve njih odaberite model žiga, stranu žice **Punch** te isti žičani alat i skup parametara **AGIE_QN2**. Svakoj operaciji dajte vlastitu rupu za uvlačenje žice i potvrdite pridržavanje zasebno za svaki žig. Svaki model mora biti žig jedne operacije. Drugi model, postavljeni crtež, otvor matrice, otvoreni odrez ili deseta operacija se odbijaju.

Ostavite slobodan pojas duž X ili Y između potpunih područja rezanja svakog para žigova, pa i dva žiga koji nisu susjedni u programu. Područje svakog žiga obuhvata tijelo, rupu za uvlačenje žice, prilaz od 3 mm, najudaljeniji ugao grube obrade iz reda za 20 mm i poluprečnik žice od 0.125 mm. CamCraft odbija posao kada dva područja nisu razdvojena, a u poruci se navode ta dva rada. Ova provjera može odbiti i neke sigurne ugniježđene ili dijagonalne rasporede.

Odaberite novi naziv posla od najviše sedam slova i cifara. Postprocesor dodaje nazivu jednu cifru za svaki ISO objekat, na primjer `PAIR201.ISO` i `PAIR202.ISO`. Jedan SBR navodi sve ISO objekte, a jedan SBL ima jednu grupu s radovima `CUT1`, `CUT2` i tako dalje, po redoslijedu u programu. Svi radovi koriste koordinatni početak pripremka i jedan zahtijevani kvalitet. Svaki rad otvara se s nula koraka erozije. Svakom radu dodijelite TECCUT. U pregledu na upravljačkoj jedinici provjerite redoslijed profila i odvajanja te rupu za uvlačenje žice svakog rada. Upravljačka jedinica može dovršiti profilne prolaze svih žigova prije nego što započne njihove rezove za odvajanje.

Pokrenite originalni primjer iz korijenskog direktorija repozitorija:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Lijevi pravougaoni žig počinje na X-30 Y0. Desni petostrani žig počinje na X1 Y0. Kopirajte zajedno sve četiri datoteke direktorija `PAIR20`.

Primjer s tri žiga zapisuje posao `TRIO20` od pet datoteka. Primjer s mrežom postavlja devet pravougaonih žigova s korakom od 32 mm na pripremak dimenzija 120 × 100 × 20 mm i zapisuje jedanaest datoteka u direktorij `NINE20`. Svaki žig počinje 13 mm lijevo od svog centra.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprocesorski izlaz za ravan otvoreni odrez

Koristite čelik za hladni rad debljine 20 mm, Berco Cut 0.25 mm i AGIE_QN2. Modelirajte zadržano tijelo kao jednu prizmu pune visine. Odaberite ravnu ivicu stijenke paralelnu s X ili Y koja doseže suprotna lica pravougaonog pripremka. U **Geometry** odaberite **Left** ili **Right** tako da širina reza (kerf) leži na strani otpada gledano u smjeru prolaska odabranog lanca. Poništite **Start hole stated**. Postprocesor za AgieVision produžava svaki kraj nominalnog reza za 4 mm u prazan prostor. Na svakom kraju koristi zaseban okomit prilaz.

Nezavisno stegnite oba nastala komada stegama. Držite stege izvan cijele putanje žice, produžetaka od 4 mm i oba prilaza od 3 mm. Prolaz grube obrade odvaja otpadni komad prije tri dodatna doradna prolaza. Ako se koristi samo hvatač, otpadni komad se može pomicati. Centrirajte pripremak na sredine ugrađenih hodova X i Y. U **Passes** potvrdite **Both pieces clamped through all passes** i **Stock centered in installed XY travel**. Postprocesor provjerava produžetke u prazno, tačke prilaza, radni koordinatni početak i prostor koji žica zauzima pri kretanju u odnosu na centrirani hod od 350 × 250 mm. Koristi odmak grube obrade iz reda za 20 mm (0.245 mm) uvećan za poluprečnik žice od 0.125 mm. Koristite siguran razmak na istrčavanju od 3.6 mm ili manje.

Odaberite **Agie Wire EDM (AgieVision)**, postavite **Separation cut length (mm)** na nulu i odaberite novi izlazni direktorij. Upravljačka jedinica u uzastopnim prolazima naizmjenično mijenja smjer kretanja preko dijela. Nakon TECCUT, četiri prolaza iz reda za 20 mm odmaknuta su 0.245, 0.155, 0.140 i 0.134 mm prema otpadu. Prije obrade pregledajte formalnu provjeru i iscrtana četiri prolaza rezanja.

Pokrenite bilo koji od dva originalna primjera iz korijenskog direktorija repozitorija:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Primjeri odabiru suprotne strane sintetičkog pripremka dimenzija 80 × 60 × 20 mm. Svaki zapisuje jedan AgieVision posao pod nazivom `LOWER20` ili `UPPER20`. Svaki posao otvara se s nula koraka erozije i bez reza za odvajanje. Lijevi posao ima stranu `c_left`, a desni posao ima `c_right`. Ulazna tačka `stp1` i izlazna tačka `stp2` nalaze se 4 mm izvan suprotnih lica pripremka i 3 mm od linije na strani otpada. Prije formalne provjere dodijelite odgovarajući TECCUT red na upravljačkoj jedinici.

## Žig iz DXF kružnice ili oblika trkaće staze

Napravite pripremak u obliku kvadra debljine 20 mm, uvezite jedan DXF profil i postavite ga na gornju površinu pripremka. Napravite vertikalnu operaciju **Wire Contour** za žig s pridržanim komadom. U **Geometry** odaberite zatvoreni lanac vanjske konture žiga. Lanac mora biti jedan DXF `CIRCLE` ili oblik trkačke staze od dvije prave linije i dva tangentna polukružna entiteta `ARC` istog radijusa. Prave stranice moraju biti duge najmanje 6 mm. Ostala geometrija crteža mora biti izvan područja reza.

Generator i pravila za žicu koriste poligon koji obuhvata svaki stvarni luk s odstupanjem do 0.000025 mm. AgieVision ISO objekat sadrži nazivne lukove: blokove `G03` s tačnim središtima lukova kao inkrementalnim vrijednostima `I` i `J`. Upravljačka jedinica primjenjuje vlastiti odmak žice. Skripta za postavku ista je kao za modelirani žig.

AgieVision posao ima sljedeća ograničenja:

- Oblik trkačke staze ima prave stranice paralelne s X ili Y. Rupu za uvlačenje žice postavite najmanje 3 mm izvan prave stranice, tako da sa svake strane okomitog ulaza bude najmanje 3 mm te stranice.
- Krug ima radijus od 6 do 15 mm. Rupu za uvlačenje žice postavite na horizontalni ili vertikalni radijus, najmanje 3 mm izvan kruga. ISO objekat počinje u toj tački kruga i sadrži dva polukruga. Upravljačka jedinica primjenjuje odvajanje od 1 mm duž kruga.
- Središta, radijus i krajevi lukova moraju biti na ISO mreži s pet decimala.
- Pripremak mora imati najmanje 0.4 mm izvan svake krajnje tačke (ekstrema) luka, a cijela rupa mora biti unutar pripremka. Ostatak crteža mora ostati izvan istog područja.

Otvori matrice s lukovima, druge visine pripremka i grupe se odbijaju. Pokrenite originalne primjere iz korijenskog direktorija repozitorija, svaki s novim odredištem:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Posao `RACE20` ima oblik trkačke staze R10, pomjeren i zakrenut za 90 stepeni, sa središtima polukružnih krajeva u X−6 Y1 i X10 Y1. Posao `CIRCLE20` ima krug R10 s rupom u X−17 Y0. Posao `NORTH15` ima krug R15 s rupom u X0 Y22.

## Žig iz konveksne DXF petlje od tangentnih linija i lukova

Zatvoreni DXF lanac entiteta `LINE` i `ARC` koji nije ni krug ni oblik trkačke staze također može biti žig. Odaberite lanac kao za oblik trkačke staze. Vrijede sljedeći uslovi:

- Svaki spoj mora biti tangentan, a petlja mora biti konveksna: svaki luk pri obilasku oko žiga skreće suprotno od kazaljke na satu, najviše za 180 stepeni. Lukovi mogu imati različite radijuse od 0.5 do 20 mm.
- Petlja ima najmanje jednu pravu stranicu i najviše 128 segmenata.
- Najmanje jedna prava stranica paralelna je s X ili Y. Rupu za uvlačenje žice postavite najmanje 3 mm izvan te stranice, tako da sa svake strane okomitog ulaza bude najmanje 3 mm te stranice. Ostale stranice mogu biti kose.
- Svi spojevi i središta lukova moraju biti na ISO mreži s pet decimala. Postprocesor u jedinicama mreže provjerava tačan kvadrat radijusa na oba kraja svakog luka i smjer tangente u svakom spoju.
- Pripremak mora imati najmanje 0.4 mm izvan svake krajnje tačke (ekstrema) petlje, a cijela rupa mora biti unutar pripremka. Ostatak crteža mora ostati izvan istog područja.

Generator i pravila za žicu koriste poligon s najviše 2,048 (dvije hiljade četrdeset osam) vrhova koji obuhvata svaki stvarni luk s odstupanjem do 0.000025 mm. AgieVision ISO objekat zadržava svaku nazivnu krajnju tačku i središte luka. Upravljačka jedinica primjenjuje vlastiti odmak žice na svaki luk i svaki pravi segment.

Pokrenite originalne primjere iz korijenskog direktorija repozitorija, svaki s novim odredištem:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Posao `ROUND20` ima četiri ugaona luka s naizmjeničnim radijusima od 6 i 4 mm te rupu u X0 Y−21. Posao `THREEARC` ima tri luka R5 koji obuhvataju približno 143.13, 126.87 i 90 stepeni, kosu pravu stranicu i rupu u X12 Y−12.

## Otvor matrice iz DXF lanca linija i lukova

Zatvoreni DXF lanac entiteta `LINE` i `ARC` može biti jedan otvor matrice u ploči debljine 20 mm. Otvor može imati uvučene uglove: dijelovi ploče mogu stršiti u njega. Stranu žice postavite na **Die**, odaberite lanac kao za žig, postavite rupu za uvlačenje žice unutar otvora i uključite **Freed piece captured**. Vrijede sljedeći uslovi:

- Svaki luk se tangentno spaja sa svojim susjedima. Samo se dvije prave stijenke mogu sastati u oštrom uglu.
- Oštar ugao na kojem ploča strši u otvor je prihvaćen: upravljačka jedinica vodi žicu oko njega. Oštar unutrašnji ugao ploče ne prolazi ako odmak grube obrade (0.245 mm) ostavlja više od 0.002 mm u vrhu ugla. Tu upotrijebite zaobljenje.
- Luk koji u otvoru obilaženom suprotno od kazaljke na satu i sam skreće suprotno od kazaljke na satu (unutrašnje zaobljenje ploče) mora imati radijus veći od odmaka grube obrade, 0.245 mm. Upravljačka jedinica ne odbija manji luk: izostavlja taj luk iz svakog prolaza čiji je odmak veći i izrađuje rez s oštrim uglom. CamCraft takav luk odbija. Svi lukovi imaju radijuse od 0.5 do 20 mm.
- Stijenke koje nisu susjedne međusobno su udaljene više od dva odmaka grube obrade plus najduži ugao grube obrade, približno 1 do 1.2 mm.
- Najmanje jedna prava stijenka paralelna je s X ili Y. Rupu postavite unutar otvora, najmanje 3 mm od te stijenke, tako da sa svake strane okomitog ulaza bude najmanje 3 mm stijenke. Cijela rupa od 2 mm udaljena je više od 1 mm od svake stijenke, a pravi prilaz ostaje udaljen više od 0.4 mm od svake druge stijenke. CamCraft ulazi u najbližu takvu stijenku.
- Svi spojevi i središta lukova moraju biti na ISO mreži s pet decimala, s jednakim kvadratima radijusa na oba kraja svakog luka. Upravljačka jedinica pomjera središte luka čiji se radijusi neznatno razlikuju, a ne iscrtava nikakvu putanju kada se razlikuju više.
- Ostavite najmanje 0.4 mm ploče između ruba pripremka i svake stijenke i krajnje tačke (ekstrema) luka otvora. Ostala geometrija crteža ne smije dodirivati otvor niti ulaziti u njega.

ISO objekat navodi nazivni otvor suprotno od kazaljke na satu od ulaza, s blokovima `G01`, `G02` i `G03` te inkrementalnim središtima `I`/`J`. Skripta za postavku je postavka matrice (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Posao `REENT20` ima uglove R2, zub s dva oštra vrha na desnoj stijenci, jezičak sa zaobljenim vrhom R4 na gornjoj stijenci i rupu u X0 Y−7. Na offline kopiji softvera upravljačke jedinice posao je uvezen s nula koraka, preuzeo je red TECCUT za 20 mm i prošao FORMALCHECK. Iscrtani prikaz pokazao je prolaz grube obrade unutar otvora, koncentrični luk za svako zaobljenje, kružni obilazak na svakom vrhu zuba i odvajanje od 1 mm prije ulaza.

## Otvaranje posla u Agie Control

Sve datoteke iz direktorija posla držite zajedno. Grupa žigova ima po jedan ISO objekat za svaki rad: uvezite svaki od njih. U upravitelju datoteka upravljačke jedinice otvorite **Imp/exp** i uvezite ISO objekat u **ISO Sys**. Zatim uvezite SBL u **SBL Sys**, pri čemu odgovarajući SBR mora ostati pored SBL-a. U listi obradaka odaberite **New workpiece → Script Files**, odaberite uvezeni SBL i potvrdite s **OK**.

Odaberite novonapravljeni komad. Nakon ponovljenog uvoza, raniji komad može zadržati svoje korake obrade. Uporedite ISO geometriju i rupu za uvlačenje žice novog rada sa stezanjem. Provjerite da novi rad prikazuje **[0]**. U ovom trenutku **FORMALCHECK** bi trebao prijaviti nedefiniranu tehnologiju.

1. Otvorite **Work Details** na novom radu. Provjerite čelik **0001**, žicu **Berco Cut 0.25**, visinu pripremka koju ste odabrali (**15**, **20**, **40** ili **80 mm** za žig, **20 mm** za matricu) i važeći kvalitet rada. Zatražene vrijednosti za **CCB030** su **Ra 0.30**, **Te 1.50** i **Tkm 1.00**, s tri isključene opcije. Za **CCB035** zatraženi Ra je **0.35** i uključena je opcija brzine. Provjerite dvije opcije koje prikazuje upravljačka jedinica. Kvalitet istog naziva koji je već pohranjen na njoj može imati drugačije vrijednosti.
2. Ako se bilo koja vidljiva vrijednost razlikuje, upotrijebite **Quality → Define** na ovom radu da odaberete zatražene vrijednosti. Prije nastavka potvrdite važeće postavke.
3. Otvorite **Technology**, odaberite **TECCUT** i izaberite **Assign** na odgovarajućem redu. Pregledajte generirane korake. Odmaci grube obrade i dodatnih rezova (trim) moraju se slagati s redom za odabranu debljinu pripremka u tabeli [QN2 odmaci prema debljini pripremka](#qn2-offsets-by-stock-thickness), tim redoslijedom. Pregled postprocesora navodi ista četiri odmaka. Za **CCB035** umjesto toga provjerite naziv tehnologije i pet odmaka pod **Zahtjev za Ra 0.35 µm za jedan žig od 20 mm**. Ploča matrice i otvoreno odsijecanje uvijek su debljine 20 mm, pa koriste red za 20 mm. Za pripremak od 20 mm odmaci su **0.245, 0.155, 0.140 i 0.134 mm**.
4. Pokrenite **FORMALCHECK**. Pregledajte greške i upozorenja. Sačuvajte komad i pokrenite **GRAFICHECK**. Provjerite postavljenu XY baznu tačku i hod osa, prilaz iz rupe i kompenzaciju: izvan žiga, unutar otvora matrice. Provjerite razdvojni dio od 1 mm, redoslijed naknadnih rezova i podupiranje za oslobađanje žiga ili otpadnog komada. CamCraft ne naređuje ručnu pauzu prije reza kojim se presijeca razdvojni dio.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=bs&commit=485ba2026fa8702e87091060be95f53cab10e857) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=bs&commit=485ba2026fa8702e87091060be95f53cab10e857).
