> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Postprocesiranje posla za Agie Classic Cut 2S

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

CamCraft izravno zapisuje nazivnu konturu, popis resursa i skriptu komada. Posao se otvara s nula koraka erodiranja. Zahtijeva alatni čelik za hladni rad (materijal 0001), žicu Berco Cut 0.25 mm i ciljanu završnu hrapavost Ra 0.30 µm. Prije dodjele bilo kojih koraka rezanja provjerite na instaliranoj upravljačkoj jedinici koja tehnologija rada (work) stvarno vrijedi. Upravljačka jedinica izračunava odmake i doradne prolaze. Pretpregled središta žice u CamCraftu koristi reprezentativni razmak pri završnoj obradi od 0.005 mm.

## Postprocesiranje iz radnog prostora za elektroerozijsku obradu žicom

1. Postavite **AGIECUT Classic 2S (template)** kao stroj stezanja. U uređivaču stroja otvorite **EDM** i dodajte režim obrade s ID-om **AGIE_QN2**, ulogom **rough**, promjerom žice **0.25 mm** i razmakom za pretpregled **0.005 mm**. Primijenite tu promjenu na postavljeni stroj. U izborniku postprocesora odaberite **Agie Wire EDM (AgieVision)**.
2. Definirajte pravokutni pripremak poravnat s osima, tlocrtno najviše 350 × 250 mm. Odaberite debljinu pripremka od 15, 20, 40 ili 80 mm. Pripremak i ishodište obratka zajedno moraju stati unutar tog raspona. Na upravljačkoj jedinici Agie Control provjerite postavljenu nultočku obratka i raspoloživi hod osi. CamCraft odbija profile strojeva sa zadanim ograničenjem hoda po X ili Y jer njegov pretpregled ne može provjeriti cijelu putanju alata pohranjenu u upravljačkoj jedinici prema tom ograničenju. Prvo, nezakrenuto ishodište obratka postavite na gornju stranu pripremka. Njegov položaj u XY određuje koordinate posla.
3. Upotrijebite jedan modelirani obradak i izradite jednu operaciju **Wire Contour**. Za dva do devet žigova na istom pripremku slijedite **Grupiranje žigova osiguranih od ispadanja** u nastavku. Za otvor matrice slijedite **Odabir otvora matrice** u nastavku. Za dva otvora u jednoj ploči slijedite **Grupiranje dvaju otvora matrice u jednoj ploči** u nastavku. Za žig odaberite cijeli model žiga. Upotrijebite žig s ravnim stranicama, vertikalnim stijenkama i ravnim krajevima na ravninama pripremka. Kose plohe su podržane. Oko nazivnog poligona ostavite najmanje 0.4 mm pripremka. Oštri kutovi mogu zahtijevati više pripremka: postprocesor na takvom kutu provjerava i sjecište dviju odmaknutih linija ploha te prostor koji žica prebriše. CamCraft provjerava svaki kut s izmjerenim odmakom grube obrade za odabranu debljinu pripremka. Potrebni višak pripremka oko poligona već uključuje polumjer žice od 0.125 mm. Neke konture s uvučenim kutovima su podržane. Tijesni unutarnji kut ne prolazi provjeru ako odmak grube obrade za odabranu debljinu pripremka ostavlja više od 0.002 mm na nazivnom vrhu. Kratki segmenti i blisko razmaknute plohe ne prolaze provjeru ako bi se susjedne putanje alata grube obrade mogle sresti. Žig mora imati ravnu vanjsku plohu koja omogućuje da uvodni hod u cijelosti ostane na strani otpada. Dodatna tijela, odabrani podprofili, rupe i stepenice se odbijaju. Odaberite žicu 0.25 mm i režim obrade **AGIE_QN2**. Radne ravnine postavite na gornju i donju stranu pripremka i navedite kako se žig prihvaća. Postavka prihvata potvrđuje da je žig poduprt kada se oslobodi. Žicu držite vertikalno. Konus, četveroosna obrada, potpuno izgaranje (burnout), izričito zadani lagani završni prolazi žicom (skim), mostići i modeli naprava nisu podržani.
4. Središte prethodno izbušene rupe od 2 mm za uvlačenje žice postavite u otpad. Cijela rupa mora biti unutar pripremka. Omogućite okomit prilaz unutrašnjem dijelu ravne plohe, uz uvodni hod od najmanje 3 mm i najmanje 3 mm ravne plohe sa svake strane ulaza. Generirajte operaciju.
5. Otvorite **Post**, odaberite **One program** i ostavite opće postavke postprocesora na zadanim vrijednostima. Pod **Wire EDM technology** postavite **Separation cut length (mm)** na **1.0**. Kod zatvorene konture nula ostavlja odvajanje nedefiniranim i blokira postprocesor. Za otvoreni odrez pogledajte **Postprocesiranje ravnog otvorenog odreza**. Ta se duljina primjenjuje na segment odvajanja koji generira Agie Control. Provjerite njegov položaj, doradne prolaze i redoslijed oslobađanja u pretpregledu posla na upravljačkoj jedinici. Unesite nadređenu mapu i novi **Job folder name**, na primjer `PUNCH40`. Upotrijebite do osam velikih slova ili znamenki, počevši slovom. Postprocesor nakon provjere valjanosti objavljuje cijeli direktorij. Kako biste zadržali prethodni posao, novome dajte drugo ime.

### Odabir otvora matrice

Upotrijebite ploču debljine 20 mm koja ostaje kao obradak, s jednim prolaznim otvorom, ravnim gornjim i donjim plohama i vertikalnim stijenkama. Druge debljine ploče se odbijaju: upravljačka jedinica provjerila je ciklus za matricu samo pri 20 mm. Na kartici **Geometry** u operaciji Wire Contour odaberite **Edges** i dvaput kliknite jedan brid gornjeg ruba otvora kako biste uzeli cijeli rub ili jedan po jedan kliknite njegove povezane bridove uz Ctrl+klik ili Shift+klik. Stranu žice postavite na **Die** i uključite **Freed piece captured** kada stezanje pridržava oslobođeni otpadni komad. CamCraft uspoređuje odabrani rub s otvorom ploče po cijeloj visini. Slijepi džep, vanjski brid ili nepotpun rub se odbijaju.

Zaobljeni kutovi tijela (STEP model) upisuju se kao lukovi. CamCraft čita svaki luk natrag iz mreže modela, kao što to radi Wire Contour, i ISO objekt ima iste `G03` blokove kao i za tehnički crtež otvora. Tada se primjenjuju uvjeti iz **Otvor matrice iz DXF lanca linija i lukova**. Ako se lukovi ne mogu upisati, CamCraft koristi fasete kao ravne stijenke, i odbijanje također kaže zašto lukovi nisu upisani.

Otvor od ravnih stijenki mora biti konveksan. Upravljačka jedinica kod matrice odmiče putanju prema unutrašnjosti otvora, pa je svaki kut otvora unutarnji kut ploče. Nijedan kut ne prolazi provjeru ako na njemu odmak grube obrade iz retka za 20 mm (0.245 mm) ostavlja više od 0.002 mm na nazivnom vrhu. Kut čije su stranice međusobno okomite ne prolazi. Fasete mreže, poput onih na fasetiranim krajevima u primjeru, prolaze kada su dovoljno duge da održe svoje grube kutove razdvojene. Između svake stijenke i ruba pripremka ostavite najmanje 0.4 mm ploče i pripremka.

Cijelu rupu od 2 mm za uvlačenje žice postavite unutar otvora. CamCraft ulazi u najbližu ravnu stijenku koja ima najmanje 3 mm uvodnog hoda od rupe i najmanje 3 mm ravne stijenke sa svake strane okomitog ulaza. Ulazna točka ostaje udaljena najmanje 0.4 mm od svake druge stijenke. ISO objekt navodi nazivni otvor od ulaza u smjeru suprotnom od kazaljke na satu, a skripta za postavljanje navodi stranu matrice (`c_die`).

### Grupiranje dvaju otvora matrice u jednoj ploči

Upotrijebite jednu ploču koja ostaje kao obradak, s točno dva prolazna otvora, jedno stezanje, pripremak od 20 mm i isti režim obrade žicom **AGIE_QN2** za obje operacije. Ploča mora biti jedini model, bez umetnutog crteža. Za svaki otvor izradite jednu operaciju **Wire Contour**. Odaberite gornji rub svakog otvora, unesite njegovu vlastitu rupu za uvlačenje žice unutar tog otvora i potvrdite prihvat njegova otpadnog komada. Svaki otvor mora ispunjavati pravila iz odjeljka **Odabir otvora matrice** iznad. Između dvaju područja rezanja ostavite slobodan pojas ploče uzduž X ili Y. Područje rezanja svakog rada (work) obuhvaća otvor, njegovu rupu za uvlačenje žice, uvodni hod od 3 mm, najudaljeniji kut grube obrade i polumjer žice od 0.125 mm. Generirajte obje operacije i postprocesirajte u novu mapu posla s imenom od najviše sedam znakova. CamCraft odbija žig i matricu u jednoj grupi, isti otvor odabran dvaput, ploču s drugim brojem otvora i AGIE_BERCO_RA035.

Pokrenite izvorni primjer s dva otvora iz korijenske mape projekta.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Mapa `DUODI20` sadrži dvije ISO datoteke, jednu SBR i jednu SBL datoteku. Lijevi rad `CUT1` uvlači žicu na X−35.5 Y0. Desni rad `CUT2` uvlači žicu na X24.5 Y0. Oba rada navode stranu matrice (`c_die`) i upućuju na jednu kvalitetu CCB030. Svakom radu dodijelite redak iz TECCUT-a.

U izvanmrežnoj provjeri na upravljačkoj jedinici svaki je rad nakon TECCUT-a prikazao **Matrijs** i `CCB030[4]`, s odmacima od 0.245, 0.155, 0.140 i 0.134 mm unutar svojeg otvora. Formalna provjera nije prijavila pogreške. Grafički prikaz rezanja pokazao je najprije glavni prolaz za oba otvora, zatim dva odvajanja od 1 mm, zatim tri doradna prolaza za `CUT1` i tri doradna prolaza za `CUT2`. Nijedan rezni pomak nije prešao preko ploče između otvora. Poduprite oba otpadna komada prije nego što upravljačka jedinica oslobodi pojedini segment odvajanja. Prije pokretanja posla provjerite u pretpregledu na upravljačkoj jedinici svaki odmak prema unutra i oslobađanje obaju otpadnih komada.

<a id="qn2-offsets-by-stock-thickness"></a>

### Odmaci za QN2 prema debljini pripremka

Agie Control izračunao je ove odmake središta žice na ravnim vanjskim plohama sintetičkog pravokutnog žiga. Sve su kote u milimetrima. Posao za AgieVision šalje nazivnu geometriju. Svaki odmak primjenjuje tehnologija pohranjena u upravljačkoj jedinici. Pregled postprocesora navodi odmake za odabranu debljinu. Provjerite ih na upravljačkoj jedinici prije GRAFICHECK i FORMALCHECK.

| Debljina pripremka | Gruba obrada | Doradni prolaz 1 | Doradni prolaz 2 | Doradni prolaz 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Provjera zračnosti zaokružuje zbroj odmaka grube obrade i polumjera žice naviše na sljedeću desetinku milimetra. Za ove četiri debljine to daje 0.4 mm na ravnoj plohi. Na šiljastom kutu postprocesor zasebno provjerava spoj odmaknutih linija za tu debljinu. Druge se debljine odbijaju. Za njih su potrebna vlastita mjerenja na upravljačkoj jedinici.

### Zahtjev za Ra 0.35 µm za jedan žig od 20 mm

Za jedan žig sa zatvorenim poligonom u čeliku za hladni rad debljine 20 mm možete umjesto CCB030 zatražiti kvalitetu **CCB035**. Na postavljenom stroju dodajte režim obrade s ID-om **AGIE_BERCO_RA035**, ulogom **rough** za grubu obradu, promjerom žice **0.25 mm** i rasporom za pretpregled **0.005 mm**. U polju za režim obrade operacije Wire Contour odaberite **AGIE_BERCO_RA035**. Datoteka projekta zadržava taj odabir. Posao zahtijeva **Ra 0.35**, **Te 1.50** i **Tkm 1.00**, s uključenom opcijom brzine (**Snelheid** na upravljačkoj jedinici), dok su druge dvije opcije isključene. Posao ne aktivira nijednu tehnologiju: nakon uvoza rad prikazuje **CCB035[0]**. Sve ostale datoteke posla iste su kao za CCB030.

Na izvanmrežnoj (offline) upravljačkoj jedinici zaglavlje TECCUT za ovaj zahtjev prikazuje **TYPE:VS**, a TECCUT unaprijed odabire Ra 0.35 tehnologiju **`estbca25nsn060b035020`**. Tehnologiju prepoznajte po tom nazivu. Broj u prvom stupcu tablice TECCUT udaljenost je podudaranja koja se mijenja sa zahtjevom; to nije broj retka. Kada je ta tehnologija dodijeljena, rad ima **5 prolaza** (glavni rez i četiri doradna prolaza) na ovim odmacima: **0.234, 0.189, 0.154, 0.139 i 0.129 mm**. Posljednji doradni prolaz ide u smjeru glavnog reza i završava na plohi konture. Ako se zaglavlje, unaprijed odabrana tehnologija, broj prolaza ili odmaci razlikuju, stanite i nemojte rezati. Ra je zahtijevana vrijednost; površinu se može izmjeriti samo nakon stvarnog reza.

CamCraft odbija AGIE_BERCO_RA035 za druge debljine pripremka, otvor matrice, otvoreni odrez, skupinu žigova te DXF kružnicu ili izduženi oblik (racetrack). Ne zapisuje se nijedna datoteka. Za te poslove upotrijebite AGIE_QN2.

Pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` u novu mapu `FINE20`.

### Zatražite Cobra Cut D 0.25 mm za jedan žig od 40 mm

Za jedan žig sa zatvorenim poligonom u čeliku za hladni rad debljine 40 mm možete upotrijebiti žicu Cobra Cut D 0.25 mm. Na postavljenom stroju dodajte režim obrade s ulogom **rough** za grubu obradu, promjerom žice **0.25 mm** i rasporom za pretpregled **0.005 mm** te ga odaberite u polju za režim obrade operacije Wire Contour. Svaki režim obrade zahtijeva vlastiti naziv kvalitete:

| Režim obrade | Kvaliteta | Zahtjev | Prolazi | Odmaci u mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tri opcije isključene | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tri opcije isključene | 3 | 0.245, 0.165, 0.140 |

I komad i rad postavljaju žicu **Cobra Cut D 0.25**. Posao zadržava odvajanje od 1 mm. CamCraft za svoje provjere zračnosti pri gruboj obradi upotrebljava prvi odmak kvalitete. Odmaci potječu iz dvaju sintetičkih izvanmrežnih poslova. To su vrijednosti gibanja; površinu se može izmjeriti samo na fizičkom izratku. Prije nego što dodijelite TECCUT, provjerite prikazuje li upravljačka jedinica Cobra Cut D 0.25, zatraženu kvalitetu i broj prolaza. Ako se nešto od toga razlikuje, stanite i nemojte rezati.

CamCraft odbija AGIE_COBRA_RA030 i AGIE_COBRA_RA070 za druge debljine pripremka, otvor matrice, otvoreni odrez, skupinu žigova te DXF kružnicu ili izduženi oblik (racetrack). Ne zapisuje se nijedna datoteka.

## Isprobajte sintetički žig

Iz korijenske mape projekta pokrenite priloženu skriptu s lokalnom verzijom (build) stolnog CamCraft CLI-ja.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skripta uvozi izvorni pravokutni žig dimenzija 40 × 20 × 20 mm, smješta ga u pripremak dimenzija 80 × 60 × 20 mm i postavlja točku uvlačenja žice na X−30 Y0. Njezin poziv postprocesora odabire rez za odvajanje s pomoću `options: {separationLengthMm: 1.0}`. Gornja ploha pripremka u poslu je na Z0. Mapa `PUNCH40` sadrži nazivnu konturu u datoteci `PUNCH40.ISO`, njezinu uvoznu referencu u datoteci `PUNCH40.SBR` te komad, početnu točku i zatraženu kvalitetu u datoteci `PUNCH40.SBL`. Postojeća odredišta se odbijaju. Za izradu drugog posla promijenite izlazni naziv u skripti.

Za kosi ulaz pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` s novim odredištem `POLY20`. Ovaj peterokutni žig ima kosu ulaznu plohu nagiba 3:4. Od njegove rupe za uvlačenje žice na X−20.5 Y6 prilazi se točki X−12.5 Y0 okomito na sredinu te plohe.

Pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` za ulaznu plohu nagiba 7:10. Posao `SLOPE20` zadržava izbušenu rupu na X−20.5 Y6. Njegov okomiti ulaz pada između ISO koordinata s pet decimala. CamCraft može pomaknuti ulaz do 0.00001 mm prema otpadu, pri čemu čuva ulazni put, prostor za odvajanje i zračnost prolaza grube obrade. Oba se posla otvaraju s nula erozijskih koraka, kao i pravokutni posao.

Pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` za uvučeni zarez širine 20 mm i dubine 1 mm. Posao `NOTCH20` ulazi na X−20 Y0 iz rupe na X−30 Y0. Nazivni vrh zareza nalazi se na X0 Y9. Posao se otvara s nula erozijskih koraka, kao i ostali poslovi.

Pokrenite `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` za otvor matrice. Skripta odabire cijeli gornji rub ploče dimenzija 60 × 60 × 20 mm u pripremku dimenzija 70 × 70 × 20 mm. Otvor s 38 stranica ima ravne stijenke na X±12.5 i polukružne krajeve sastavljene od ravnih faceta. Posao `DIE20` ulazi u stijenku na X−12.5 Y0 iz rupe na X−5.5 Y0. Otvara se s nula erozijskih koraka. Njegova skripta za postavljanje posla (setup script) jednaka je onoj za žig, ali sa stranom matrice.

## Grupiranje žigova osiguranih od ispadanja

Upotrijebite jedno stezanje s pripremkom debljine 20 mm i od dva do devet potpuno modeliranih žigova. Za svaki žig izradite operaciju **Wire Contour**. Za sve njih odaberite model žiga, stranu žice **Punch** te isti žičani alat i režim obrade **AGIE_QN2**. Svakoj operaciji dajte vlastitu rupu za uvlačenje žice i zasebno za svaki žig potvrdite da je osiguran od ispadanja. Svaki model mora biti žig jedne operacije. Svaki dodatni model koji nije žig neke operacije, postavljeni crtež, otvor matrice, otvoreni odrez ili deseta operacija se odbijaju.

Ostavite slobodan pojas uzduž osi X ili Y između cjelovitih područja rezanja svakog para žigova, pa i dvaju žigova koji u programu nisu susjedni. Područje svakog žiga obuhvaća tijelo, rupu za uvlačenje žice, ulazni put od 3 mm, najudaljeniji kut grube obrade iz retka za 20 mm i polumjer žice od 0.125 mm. CamCraft odbija posao kada dva područja nisu razdvojena, a poruka navodi ta dva rada. Ta provjera može odbiti i neke sigurne ugniježđene ili dijagonalne rasporede.

Odaberite novi naziv posla od najviše sedam slova i znamenaka. Postprocesor nazivu dodaje jednu znamenku za svaki ISO objekt, na primjer `PAIR201.ISO` i `PAIR202.ISO`. Jedna SBR datoteka navodi sve ISO objekte, a jedna SBL datoteka ima jednu skupinu s radovima `CUT1`, `CUT2` i tako dalje, redoslijedom iz programa. Svi radovi upotrebljavaju ishodište pripremka i jednu zatraženu kvalitetu. Svaki se rad otvara s nula erozijskih koraka. Svakom radu dodijelite TECCUT. U pregledu na upravljačkoj jedinici provjerite redoslijed prolaza po profilu i odvajanja te rupu za uvlačenje žice svakog rada. Upravljačka jedinica može dovršiti prolaze po profilu svih žigova prije nego što započne njihove rezove za odvajanje.

Pokrenite izvorni primjer iz korijenske mape repozitorija:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Lijevi pravokutni žig počinje na X-30 Y0. Desni žig s pet stranica počinje na X1 Y0. Sve četiri datoteke mape `PAIR20` kopirajte zajedno.

Primjer s tri žiga zapisuje posao `TRIO20` od pet datoteka. Primjer s rešetkom postavlja devet pravokutnih žigova s korakom od 32 mm na pripremak dimenzija 120 × 100 × 20 mm i zapisuje jedanaest datoteka u mapu `NINE20`. Svaki žig počinje 13 mm lijevo od svojeg središta.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprocesiranje ravnog otvorenog odreza

Upotrijebite čelik za hladni rad debljine 20 mm, Berco Cut 0.25 mm i AGIE_QN2. Tijelo koje ostaje modelirajte kao jednu prizmu pune visine. Odaberite ravni rub stijenke, usporedan s osi X ili Y, koji seže do suprotnih ploha pravokutnog pripremka. U **Geometry** odaberite **Left** ili **Right** tako da širina reza bude na strani otpada, gledano u smjeru obilaska odabranog lanca. Isključite **Start hole stated**. AgieVision postprocesor produljuje svaki kraj nazivnog reza za 4 mm u prazan prostor izvan materijala. Na svakom kraju upotrebljava zaseban okomiti prilaz.

Oba nastala komada stegnite neovisno jedan o drugome. Stezaljke držite podalje od cijele putanje alata (žice), produžetaka od 4 mm i obaju prilaza od 3 mm. Prolaz grube obrade potpuno odvaja odrezani komad prije triju daljnjih doradnih prolaza. Ako se upotrebljava samo hvatač, odrezani se komad može pomicati. Centrirajte pripremak na sredine ugrađenih hodova osi X i Y. U **Passes** potvrdite **Both pieces clamped through all passes** i **Stock centered in installed XY travel**. Postprocesor provjerava produžetke izvan materijala, točke prilaza, ishodište obratka i obuhvat gibanja žice u odnosu na centrirani hod od 350 × 250 mm. Upotrebljava odmak grube obrade iz retka za 20 mm (0.245 mm) uvećan za polumjer žice od 0.125 mm. Zračnost za istek (run-out) neka bude 3.6 mm ili manja.

Odaberite **Agie Wire EDM (AgieVision)**, postavite **Separation cut length (mm)** na nulu i odaberite novu izlaznu mapu. Upravljačka jedinica u uzastopnim prolazima naizmjenično mijenja smjer gibanja preko izratka. Nakon naredbe TECCUT četiri prolaza iz retka za 20 mm odmaknuta su 0.245, 0.155, 0.140 i 0.134 mm prema otpadu. Prije obrade pregledajte formalnu provjeru i iscrtana četiri prolaza rezanja.

Pokrenite bilo koji od dvaju izvornih primjera iz korijenske mape repozitorija:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Primjeri odabiru suprotne strane sintetičkog pripremka dimenzija 80 × 60 × 20 mm. Svaki zapisuje jedan AgieVision posao, nazvan `LOWER20` ili `UPPER20`. Svaki se posao otvara s nula erozijskih koraka i bez reza za odvajanje. Lijevi posao ima stranu `c_left`, a desni posao ima `c_right`. Ulazna točka `stp1` i izlazna točka `stp2` nalaze se 4 mm izvan suprotnih ploha pripremka i 3 mm od linije na strani otpada. Prije formalne provjere dodijelite odgovarajući redak TECCUT na upravljačkoj jedinici.

## Žig iz DXF kružnice ili izduženog oblika (racetrack)

Stvorite kvadrasti pripremak debljine 20 mm, uvezite jedan DXF profil i postavite ga na gornju plohu pripremka. Stvorite okomiti žig operacijom **Wire Contour**, s pridržanim odvojenim komadom. U **Geometry** odaberite zatvoreni lanac konture žiga. Lanac mora biti jedan DXF `CIRCLE` ili oblik trkaće staze od dvije ravne linije i dva tangentna polukružna elementa `ARC` istog polumjera. Ravne stranice moraju biti duge najmanje 6 mm. Ostala geometrija crteža ne smije zadirati u područje reza.

Generator i zakoni žice koriste poligon koji obuhvaća svaki pravi luk s odstupanjem do 0.000025 mm. AgieVision ISO objekt sadrži nazivne lukove: blokove `G03` s točnim središtima lukova kao inkrementalnim vrijednostima `I` i `J`. Upravljačka jedinica primjenjuje vlastiti odmak žice. Skripta za postavljanje jednaka je onoj za modelirani žig.

AgieVision posao ima ove granice:

- Oblik trkaće staze ima ravne stranice paralelne s X ili Y. Postavite rupu za uvlačenje žice najmanje 3 mm izvan ravne stranice, tako da sa svake strane okomitog ulaza bude najmanje 3 mm te stranice.
- Kružnica ima polumjer od 6 do 15 mm. Postavite rupu za uvlačenje žice na vodoravni ili okomiti polumjer, najmanje 3 mm izvan kružnice. ISO objekt počinje u toj točki kružnice i ima dvije polukružnice. Upravljačka jedinica primjenjuje odvajanje od 1 mm duž kružnice.
- Središta, polumjer i krajevi lukova moraju biti na ISO rasteru s pet decimala.
- Pripremak mora imati najmanje 0.4 mm izvan svakog ekstrema luka, a cijela rupa mora biti unutar pripremka. Ostatak crteža mora ostati izvan istog područja.

Otvori matrice s lukovima, druge visine pripremka i grupe odbijaju se. Pokrenite izvorne primjere iz korijena repozitorija, svaki s novim odredištem:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Posao `RACE20` ima oblik trkaće staze R10, pomaknut i zakrenut za 90 stupnjeva, sa središtima završnih polukružnica na X−6 Y1 i X10 Y1. Posao `CIRCLE20` ima kružnicu R10 s rupom na X−17 Y0. Posao `NORTH15` ima kružnicu R15 s rupom na X0 Y22.

## Žig iz konveksne DXF petlje od tangentnih linija i lukova

Zatvoreni DXF lanac elemenata `LINE` i `ARC` koji nije ni kružnica ni oblik trkaće staze također može biti žig. Odaberite lanac kao za oblik trkaće staze. Vrijede ovi uvjeti:

- Svaki spoj mora biti tangentan, a petlja mora biti konveksna: svaki luk zakreće suprotno od smjera kazaljke na satu oko žiga, najviše za 180 stupnjeva. Lukovi mogu imati različite polumjere od 0.5 do 20 mm.
- Petlja ima najmanje jednu ravnu stranicu i najviše 128 segmenata.
- Najmanje jedna ravna stranica paralelna je s X ili Y. Postavite rupu za uvlačenje žice najmanje 3 mm izvan te stranice, tako da sa svake strane okomitog ulaza bude najmanje 3 mm te stranice. Ostale stranice mogu biti kose.
- Svi spojevi i središta lukova moraju biti na ISO rasteru s pet decimala. Postprocesor provjerava točan kvadrat polumjera na oba kraja svakog luka i smjer tangente u svakom spoju u jedinicama rastera.
- Pripremak mora imati najmanje 0.4 mm izvan svakog ekstrema petlje, a cijela rupa mora biti unutar pripremka. Ostatak crteža mora ostati izvan istog područja.

Generator i zakoni žice koriste poligon s najviše 2,048 (dvije tisuće četrdeset osam) vrhova koji obuhvaća svaki pravi luk s odstupanjem do 0.000025 mm. AgieVision ISO objekt zadržava svaku nazivnu krajnju točku i središte luka. Upravljačka jedinica primjenjuje vlastiti odmak žice na svaki luk i svaku ravnu dionicu.

Pokrenite izvorne primjere iz korijena repozitorija, svaki s novim odredištem:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Posao `ROUND20` ima četiri kutna luka s naizmjeničnim polumjerima od 6 i 4 mm te rupu na X0 Y−21. Posao `THREEARC` ima tri luka R5 s kutovima od približno 143.13, 126.87 i 90 stupnjeva, kosu ravnu stranicu i rupu na X12 Y−12.

## Otvor matrice iz DXF lanca linija i lukova

Zatvoreni DXF lanac elemenata `LINE` i `ARC` može biti jedan otvor matrice u ploči od 20 mm. Otvor može imati uvučene dijelove konture: dijelovi ploče mogu stršiti u njega. Postavite stranu žice na **Die**, odaberite lanac kao za žig, postavite rupu za uvlačenje žice unutar otvora i uključite **Freed piece captured**. Vrijede ovi uvjeti:

- Svaki se luk tangentno spaja sa susjednim elementima. U oštrom kutu mogu se sastati samo dvije ravne stijenke.
- Oštar kut na mjestu gdje ploča strši u otvor prihvaća se: upravljačka jedinica vodi žicu oko njega. Oštar unutarnji kut ploče ne prolazi ako odmak grube obrade (0.245 mm) ostavlja više od 0.002 mm na vrhu kuta. Ondje upotrijebite zaobljenje.
- Luk koji u otvoru obilaženom suprotno od smjera kazaljke na satu također zakreće suprotno od smjera kazaljke na satu (unutarnje zaobljenje ploče) mora imati polumjer veći od odmaka grube obrade, 0.245 mm. Upravljačka jedinica ne odbija manji luk: izostavlja taj luk iz svakog prolaza čiji je odmak veći i reže oštar kut. CamCraft takav luk odbija. Svi lukovi imaju polumjere od 0.5 do 20 mm.
- Stijenke koje nisu susjedne moraju biti razmaknute više od dva odmaka grube obrade uvećana za najdulji kut grube obrade, približno 1 do 1.2 mm.
- Najmanje jedna ravna stijenka paralelna je s X ili Y. Postavite rupu unutar otvora, najmanje 3 mm od te stijenke, tako da sa svake strane okomitog ulaza bude najmanje 3 mm stijenke. Cijela rupa od 2 mm udaljena je više od 1 mm od svake stijenke, a ravni ulazni rez ostaje udaljen više od 0.4 mm od svake druge stijenke. CamCraft postavlja ulaz na najbližu takvu stijenku.
- Svi spojevi i središta lukova moraju biti na ISO rasteru s pet decimala, s jednakim kvadratima polumjera na oba kraja svakog luka. Upravljačka jedinica pomiče središte luka čiji se polumjeri neznatno razlikuju, a ne iscrtava nikakvu putanju alata kad se razlikuju više.
- Ostavite najmanje 0.4 mm ploče između svake stijenke i ekstrema luka otvora te ruba pripremka. Ostala geometrija crteža ne smije dodirivati otvor niti ulaziti u njega.

ISO objekt navodi nazivni otvor suprotno od smjera kazaljke na satu od ulaza, s blokovima `G01`, `G02` i `G03` te inkrementalnim središtima `I`/`J`. Skripta za postavljanje je ona za matricu (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Posao `REENT20` ima kutove R2, zub s dva oštra vrha na desnoj stijenki, jezičac s vrhom u obliku zaobljenja R4 na gornjoj stijenki i rupu na X0 Y−7. Na izvanmrežnoj kopiji softvera upravljačke jedinice posao je uvezen s nula koraka, preuzeo je redak TECCUT za 20 mm i prošao FORMALCHECK. Iscrtani prikaz pokazao je prolaz grube obrade unutar otvora, koncentrični luk za svako zaobljenje, obilazak po zaobljenju na svakom vrhu zuba i odvajanje od 1 mm prije ulaza.

## Otvaranje posla u Agie Control

Držite sve datoteke direktorija posla zajedno. Grupa žigova ima po jedan ISO objekt za svaki rad: uvezite svaki od njih. U upravitelju datoteka upravljačke jedinice otvorite **Imp/exp** i uvezite ISO objekt u **ISO Sys**. Zatim uvezite SBL u **SBL Sys**, tako da pripadajući SBR ostane uz SBL. Na popisu obradaka odaberite **New workpiece → Script Files**, odaberite uvezeni SBL i potvrdite s **OK**.

Odaberite novostvoreni komad. Nakon ponovljenog uvoza raniji komad može zadržati svoje korake obrade. Usporedite ISO geometriju novog rada i njegovu rupu za uvlačenje žice sa stezanjem. Provjerite da novi rad prikazuje **[0]**. U tom trenutku **FORMALCHECK** treba prijaviti nedefiniranu tehnologiju.

1. Otvorite **Work Details** na novom radu. Provjerite čelik **0001**, žicu **Berco Cut 0.25**, visinu pripremka koju ste odabrali (**15**, **20**, **40** ili **80 mm** za žig, **20 mm** za matricu) i efektivnu kvalitetu rada. Zatražene vrijednosti za **CCB030** su **Ra 0.30**, **Te 1.50** i **Tkm 1.00**, uz tri isključene opcije. Za **CCB035** zatraženi Ra je **0.35** i uključena je opcija brzine. Provjerite dvije opcije koje prikazuje upravljačka jedinica. Rezidentna kvaliteta istog naziva može sadržavati drukčije vrijednosti.
2. Ako se bilo koja vidljiva vrijednost razlikuje, upotrijebite **Quality → Define** na tom radu i odaberite zatražene vrijednosti. Prije nastavka potvrdite efektivne postavke.
3. Otvorite **Technology**, odaberite **TECCUT** i na odgovarajućem retku odaberite **Assign**. Pregledajte generirane korake. Odmaci grube obrade i dodatnih (trim) prolaza moraju se, tim redoslijedom, slagati s retkom odabrane debljine pripremka u [QN2 odmaci prema debljini pripremka](#qn2-offsets-by-stock-thickness). Pregled postprocesora navodi ista četiri odmaka. Za **CCB035** umjesto toga provjerite naziv tehnologije i pet odmaka pod **Zahtjev za Ra 0.35 µm za jedan žig od 20 mm**. Ploča matrice i otvoreni odrez uvijek su debljine 20 mm, pa koriste redak za 20 mm. Za pripremak od 20 mm odmaci su **0.245, 0.155, 0.140 i 0.134 mm**.
4. Pokrenite **FORMALCHECK**. Pregledajte pogreške i upozorenja. Spremite komad i pokrenite **GRAFICHECK**. Provjerite postavljenu XY nultočku i hod, prilaz iz rupe i kompenzaciju: izvan žiga, unutar otvora matrice. Provjerite 1 mm dionicu za odvajanje, redoslijed naknadnih rezova i oslonac za oslobađanje žiga ili otpadnog komada. CamCraft ne naređuje ručnu pauzu prije reza dionice za odvajanje.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=hr&commit=485ba2026fa8702e87091060be95f53cab10e857) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=hr&commit=485ba2026fa8702e87091060be95f53cab10e857).
