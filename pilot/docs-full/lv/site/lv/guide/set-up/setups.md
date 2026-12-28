+++
title = "Uzstādījumi"
description = "Sagatave, darba koordinātu sistēmas nulles punkti, darbgaldi, postprocesori un palīgierīces katram uzstādījumam."
weight = 1
aliases = ["guide/setups/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Uzstādījumā ir sagatave, darba koordinātu sistēmas nulles punkts, darbgalds, postprocesors, palīgierīces un griezējinstrumenti vienam iestiprinājumam. **Create first setup** (Setup > Setups) pārvērš dokumenta sagatavi un darba koordinātu sistēmas nulles punktu par atsevišķi izveidotu uzstādījumu. **New setup** pievieno vēl vienu. Tukšs uzstādījums bez mantota darbgalda izmanto darbgaldu, kas Machines Library iestatīts ar **Set as default**. Neizdevušās un apspiestās operācijas arī tiek skaitītas. **Issues** paskaidro izlaistos vai noraidītos noklusējumus, kamēr uzstādījums ir atvērtajā projektā un tam nav darbgalda.

## Uzstādījums pārlūkā

Katrs uzstādījums parādās pārlūkā. Noklikšķiniet uz paša uzstādījuma rindas {{ <icon name="tree-setup" /> }}, lai atvērtu tā **Settings** lapu: vai tas ir aktīvais uzstādījums, no kurienes nāk tā sagatave, kā detaļa ir savietota un kādu WCS apzīmējumu ieraksta postprocesors. Zem tās ir uzstādījuma rindas:

- {{ <icon name="tree-wcs" /> }} **WCS:** uzstādījuma darba koordinātu sistēmas nulles punkts.
- {{ <icon name="tree-stock" /> }} **Stock:** uzstādījuma sagatave.
- {{ <icon name="tree-op-group" /> }} **Operations:** uzstādījuma operācijas.
- {{ <icon name="tree-machine" /> }} **Machine:** uzstādījuma darbgalds. Tas var sekot dokumenta darbgaldam vai izmantot savu. **Load machine (.mch)** ielādē darbgalda failu. Tīmekļa pārlūkā ielādēts darbgalda vai postprocesora fails saglabājas tikai līdz sesijas beigām un sarakstos ir atzīmēts ar **(this session)**. Ja ielādē failu, kura darbgalda nosaukums jau ir aizņemts, bet teksts atšķiras, tas tiek noraidīts, un sākotnējais paliek pieejams. Atsevišķs darbgalda vai postprocesora fails, kas lielāks par 32 MiB, tiek noraidīts, pirms tīmekļa pārlūks to nolasa. Darbgaldam, kas sagatavi pagriež ar griešanās asi, šajā lapā norāda arī uzstādījuma WCS sākumpunktu attiecībā pret griešanās ass rotācijas centru, kas nepieciešams postprocesoram: skatiet [Indeksēšanas pagrieziens](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** postprocesors, ar kuru uzstādījums raksta programmu: iebūvēts postprocesors vai **Load post (.cps)** jūsu pašu skriptam.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** mašīnskrūvspīles, spīles un citi sagataves nostiprināšanas līdzekļi, importēti vai ievietoti no palīgierīču bibliotēkas. Skatiet [Sagataves nostiprināšana un palīgierīces](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** griezējinstrumenti, ko izmanto šī uzstādījuma operācijas, to maiņas secībā.

![CamCraft uzstādījuma pārskats, kurā redzams pārlūka koks, detaļa, sagataves kontūra, darba koordinātu sistēmas nulles punkts un ģenerētās 2D instrumenta trajektorijas](../../../images/guide/setup-overview.png)

## Pārlūka grupas

Modeļus pārlūkā var kārtot pastāvīgās **modeļu grupās**. Grupai ir stabila atslēga (`ModelGroup1`, `ModelGroup2`, ...), kas nekad nemainās, un attēlojamais nosaukums, ko var pārdēvēt. Modelis pieder ne vairāk kā vienai grupai, un grupā nav ģeometrijas: tā nekad nav operācijas avots un nemaina sagatavi, simulāciju vai postprocesēto izvadi.

Ar peles labo pogu noklikšķiniet uz modeļa un sadaļā **Group** izvēlieties **Add to group…** (tas piedāvā **New model group…** un esošās grupas), **Move to group…** vai **Remove from group**. Ar peles labo pogu noklikšķiniet uz grupas rindas, lai piekļūtu komandām **Rename**, **Add models…**, **Hide group** vai **Show group** un **Delete group (keep models)**. Grupas rinda atver lapu Model Group; tā atlasa grupu, nevis tās dalībniekus. Izvēršanas slēdzis rindā parāda vai paslēpj dalībniekus. **Hide group** paslēpj dalībniekus skatā papildus katra modeļa paša acs ikonai, tāpēc modelis, ko bijāt paslēpis, paliek paslēpts, kad grupu parāda atkal. Dzēšot grupu, tās modeļi saglabājas, un, atsaucot modeļa dzēšanu, tas atgriežas savā vietā grupā.

Grupas tiek saglabātas projekta failā, un fails bez grupām nemainās. MCP instrumenti `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` un `remove_model_from_group` dara to pašu, ko pārlūks, un katrs no tiem ir viens atsaukšanas solis. Grupu transformācijas, kopijas, masīvi un ligzdotas grupas šajā laidienā nav iekļautas.

<a id="place-a-dxf-profile"></a>

## DXF profila novietošana

DXF rasējums ir profils uz viena uzstādījuma sagataves, nevis cietķermeņa modelis. Vispirms izveidojiet sagatavi. Lapā **Stock** atveriet **DXF profiles** un izvēlieties **Add DXF profile…**. Darbvirsmas lietotnē varat arī ievilkt logā vienu `.dxf` failu, lai to importētu uz aktīvā uzstādījuma sagataves. Ievilkšana bez sagataves tiek noraidīta: "make a stock first (Setup > Stock)" (vispirms izveidojiet sagatavi). Ievilkšana tīmekļa pārlūkā tiek noraidīta; šai darbplūsmai izmantojiet darbvirsmas lietotni.

Automatizācijas komandas `import_dxf` (MCP) un `cam.importDxf(path, { setup, units, join_tol, name })` (skripts) novieto to uz sagataves augšējās virsmas sagataves sākumpunktā. Kastes un cilindra formas sagatavei šis sākumpunkts ir XY centrs. Pārvietojot sagatavi vai mainot tās izmērus, profils pārvietojas līdzi.

Katrā profila rindā ir **Profile X**, **Profile Y** un **Profile angle (deg)**. Izvēlieties **Place profile**, lai lietotu novietojumu, **Hide profile** vai **Show profile**, lai mainītu redzamību, vai **Delete profile**, lai to noņemtu. Piemēram, X 10 mm, Y 5 mm un leņķis 90 novieto rasējumu 10 mm šķērsām un 5 mm gareniski pa sagataves skaldni, pagrieztu par ceturtdaļapgriezienu. Automatizācijā tam atbilst `move_dxf_profile`. Profils paliek uz šīs skaldnes; tam nav neatkarīgas Z kustības. Importēšanu, novietošanu un dzēšanu var atsaukt; paslēpšana ir skata stāvoklis.

Rasējums bez mērvienībām gaida pie **DXF units**, rādot platumu un augstumu abos lasījumos. Izvēlieties **Millimeters** vai **Inches** atbilstoši rasējumā paredzētajām mērvienībām. **Cancel** neko nenovieto; CamCraft nekad nemin mērvienības. Automatizācija noraida importu, kamēr mērvienības nav norādītas. Importa kopsavilkumā izlasiet, kuri DXF elementi ir izlaisti.

Divas rasējuma kļūdas vairs neliek zaudēt visu kontūru. Atkārtota polilīnijas virsotne (nulles garuma posms) tiek izlaista un importa kopsavilkumā uzskaitīta kā "zero-length polyline segment" (nulles garuma polilīnijas posms), lai gan agrāk tās dēļ rasējums tika noraidīts. Līnija vai loks, kura gali atrodas savienošanas pielaides robežās, tiek noraidīts atsevišķi, ziņojumā to nosaucot, un tā kaimiņi savienojas tikai tur, kur viņu pašu gali atrodas pielaides robežās, tāpēc pārējā noslēgtā kontūra saglabā savu cilpu, bet platāka sprauga paliek vaļā.

**Profila ķēžu rediģēšana.** Katrai DXF vai SVG profila rindai lapā Stock (sagatave) ir divas darbības — tās pašas atsaucamās komandas, kas MCP rīkiem. Atzīmējiet ķēdes, ierakstiet mērķa slāni un izvēlieties **Move chains to layer**: jauns slāņa nosaukums izveido slāni. **Split into parts** pārvērš profilu par vairākiem profiliem, pa vienam katrai detaļai. Atteikums ("DXF profile chains not moved: ..." vai "DXF profile not split: ...") tiek parādīts lapā un neko nemaina: piemēram, tukšs slāņa nosaukums, neviena atzīmēta ķēde vai profils ar vienu detaļu.

DXF imports izvērš blokus. Katrs INSERT novieto sava bloka līnijas, lokus, riņķa līnijas, splainus un elipses. Novietojums var pārvietot, pagriezt, mērogot un spoguļot bloku, kā arī atkārtot to rindās un kolonnās. Ligzdoti bloki tiek nolasīti līdz 8 līmeņiem. Nevienādi mērogi, kā arī splaini un elipses katrā novietotajā izmērā kļūst par tangenciāliem lokiem ar precizitāti 1 µm robežās. Bloks, kas satur pats sevi, trūkstošs bloks un pārāk daudz kopiju tiek noraidīti, ziņojumā tos nosaucot. Bojāts fails, kurš sadaļā bez ģeometrijas slēpj MPOLYGON vai 3D virsmas ierakstu, tiek noraidīts, nevis nolasīts bez šī ieraksta.

**Atbalstītās operācijas:** 2D Contour (kontūru frēzēšana), 2D Chamfer, Trace un Engrave (gravēšana) var ģenerēt trajektoriju no visa profila vai izvēlētām ķēdēm vai slāņiem. Chamfer nepieciešamas noslēgtas ķēdes. 2D Pocket, 2D Adaptive un 2D Offset nepieciešamas norādītas noslēgtas ķēdes vai slāņi, un tās noraida visu profilu kā avotu. Slot (rieva) un Trochoidal slot (trohoidāla rieva) nepieciešama viena norādīta ķēde; Wire Contour nepieciešama viena norādīta noslēgta ķēde. Katrs veids saglabā savas instrumenta, sagataves un ģeometrijas pārbaudes. Citi veidi noraida ģenerēšanu no profila, ziņojumā to nosaucot. Pārējos frēzēšanas ierobežojumus skatiet sadaļā [DXF profili](@/guide/operations/operations-2d.md#dxf-profiles). 3D operācijai nepieciešams cietķermeņa modelis. Modeļa augšas un modeļa apakšas augstumiem profilam nav vērtības; izmantojiet sagataves vai fiksētas atskaites.

**Nesaderīga faila formāta maiņa:** profiliem nepieciešama projekta formāta 71. vai jaunāka versija. Programmas būvējums, kas lasa tikai 70. vai vecāku versiju, noraida jaunāku failu, nevis atver uzstādījumu bez tā profiliem. Saglabājiet vecāku kopiju, ja jums vajadzēs atgriezties pie vecāka būvējuma.

## Rakstīts teksts kā kontūru figūras

Kontūru teksts veido noslēgtas burtu figūras **TrueType** fontā. Tas atšķiras no vienas līnijas vilkumiem, ko izmanto teksta gravēšanai. Burta iekšējā cilpa, piemēram, caurums burtā O, paliek caurums. Figūras tiek saglabātas projektā kā profils uz uzstādījuma sagataves augšas; lai šo profilu atvērtu atkārtoti, fonts nav vajadzīgs.

Darbvirsmas lietotnē vēl nav kontūru fontu dialoga vai fontu izvēles rīka. Vispirms izveidojiet sagatavi, pēc tam izmantojiet lietotnei pieslēgtu [MCP aģentu](@/guide/automate/mcp.md), lai izsauktu `insert_outline_text`. Piemēram, tālāk dotie rīka argumenti novieto bāzes līnijas kreiso galu 10 mm šķērsām un 5 mm gar sagataves augšu no tās sākumpunkta. Aizstājiet fonta ceļu ar failu datorā, kurā darbojas CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` ir fonta lielo burtu augstums milimetros, no 0.5 līdz 1000. `angle` pagriež bāzes līniju pretēji pulksteņrādītāja virzienam grādos, skatoties no augšas. `letter_spacing` pievieno atstarpi starp burtiem milimetros. Izmantojiet `.ttf` failu vai `.otf` failu ar TrueType kontūrām. CFF kontūras, fontu kolekcijas, trūkstošas rakstzīmes, krustojošās vai saskarošās kontūras un tukšs teksts tiek noraidīti, ziņojumā tos nosaucot. Uzstādījumam jābūt sagatavei.

Rezultāts parādās kopā ar pārējiem **DXF profiles** lapā Stock (sagatave). Lai to pārvietotu, kā aprakstīts iepriekš, izmantojiet **Profile X**, **Profile Y**, **Profile angle (deg)** un **Place profile**. Ievietošana ir viens atsaukšanas solis. Saglabājot projektu, noslēgtās figūras tiek saglabātas. Iepriekš minētās atbalstītās profila operācijas un to ierobežojumi attiecas arī uz kontūru tekstu, tostarp 2D Chamfer noteikums par izlases punktos noteikto apgabalu pārklāšanos. Piemēram, 2D Contour (kontūru frēzēšana) var sekot burta kontūrai vai 2D Chamfer var noņemt fāzīti tā noslēgtajai malai; neviena no šīm operācijām neuzskata kontūru par cietķermeņa detaļu un nedod atļauju griezt paturamu detaļu. 2D Pocket, Adaptive vai Offset iztīra norādītās noslēgtās burtu ķēdes. Burta iekšējā cilpa (piemēram, burtā "O") ir sala tikai tad, ja arī tā ir norādīta.

## Rakstīts teksts gravēšanai

Ierakstiet tekstu Engrave (gravēšana) operācijas lapā: skatiet [Engrave: rakstīts teksts](../../operations/operations-2d/#typed-text). Lapas **Stock** (sagatave) profilu grupā **Add text…** atver to pašu formu. **Insert text** izveido atsaucamu profilu; izvēlieties to kā Engrave operācijas **Source**. Šī vadīkla ir izslēgta, kamēr uzstādījumam nav sagataves, un noraidīts teksts paliek formā, lai jūs to varētu izlabot. Atverot vai sākot citu projektu, teksta melnraksts tiek notīrīts.

## Saistītie modeļi

Modeļa imports no faila darbvirsmas lietotnē pieraksta saiti uz šo avota failu. Kad šis fails mainās, CamCraft to importē vēlreiz ar parasto importa komandu. Tas saglabā modeļa identitāti un padara atkarīgās instrumenta trajektorijas novecojušas. Pēc avota maiņas ģenerējiet uzdevumu no jauna un pārbaudiet to. Pēc noklusējuma nekas netiek automātiski ne ģenerēts, ne apstrādāts ar postprocesoru. Imports ir viens atsaukšanas solis. Atsaukšana saglabā veco modeli, līdz fails atkal mainās. Ja fails trūkst vai nav nolasāms, modelis tiek saglabāts un problēma tiek paziņota statusa joslā.

Lai instrumenta trajektorijas atjauninātos bez klikšķa, **Settings** lapā **Tools and import** ieslēdziet **Regenerate toolpaths when a linked model changes**. Pēc noklusējuma tas ir izslēgts. Kad tas ir ieslēgts, CamCraft gaida, līdz fails aptuveni sekundi nav mainījies, importē to vēlreiz un pēc tam no jauna ģenerē operācijas, kuras izmaiņa padarīja par Stale, tāpat kā to dara **Regenerate all stale**. Operācija, kas bija Stale jau pirms izmaiņas, tiek atstāta jūsu ziņā. Operācija, kuru nevar ģenerēt no jauna, saglabā veco instrumenta trajektoriju, paliek Stale un tiek nosaukta statusa joslā. Nekas netiek ne apstrādāts ar postprocesoru, ne saglabāts. Atkārtotā ģenerēšana ir atsevišķs atsaukšanas solis pēc importa. Ja fails mainās, kamēr notiek atkārtotā ģenerēšana, CamCraft ļauj tai pabeigties un pēc tam importē failu un ģenerē vēlreiz.

Modelis no SolidCraft `.sc` faila šādā atkārtotā importā saglabā norādītos elementus, kur vien iespējams. Skaldnes vai laukuma izvēle seko skaldnei ar to pašu SolidCraft nosaukumu, un šķautņu ķēdes izvēle seko ķēdei, kas iet starp tām pašām nosauktajām skaldnēm katrā pusē. Izvēle seko tikai tad, ja nosaukumi neatstāj šaubas. Izvēle, kas nevar sekot, paliek, kāda bijusi, atkārtotā importa pārskats to nosauc (šķautni, piemēram, kā `edge 'F2:bottom | F2:side:a'`), operācija tiek rādīta kā tāda, kas jāpārskata, un ģenerēšana joprojām noraida zudušo izvēli, ziņojumā to nosaucot.

**Save As** citā mapē saglabā katru relatīvo saiti uz to pašu failu. Pirms saglabāšanas CamCraft katru relatīvo saiti pieraksta no jauna attiecībā pret jauno mapi (`parts/x.stl`, saglabājot no `old/` mapē `new/`, kļūst par `../old/parts/x.stl`) kā vienu atsaukšanas soli, kas vēsturē nonāk tikai tad, ja saglabāšana izdodas. Neizdevusies saglabāšana atjauno iepriekšējās saites. Absolūtās saites netiek mainītas; saites netiek mainītas arī tad, ja saglabā tajā pašā mapē vai pirmo reizi saglabā projektu, kas vēl nekad nav saglabāts. Saite, kuru nevar pierakstīt relatīvi (fails citā diskā vai mape, kuru nevar nolasīt), kļūst par absolūto ceļu. Logs, skripts `cam.save` un MCP `save_project` visi dara tā, un statusa joslā ir norādīts, cik saišu pierakstīts no jauna.

Lai apturētu atjaunināšanu, pārlūkā ar peles labo pogu noklikšķiniet uz modeļa un izvēlieties **Unlink from**, kam seko faila nosaukums. Atsaukšana atjauno saiti. MCP `set_model_link` var izveidot saiti uz citu ceļu vai noņemt saiti. Pārvietotam avota failam nepieciešama jauna saite; logā vēl nav vadīklas Link to file. Skatiet [faila atvēršanu no komandrindas](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Darba koordinātu sistēmas nulles punkts

Katram uzstādījumam ir viena {{ <icon name="tree-wcs" /> }} darba koordinātu sistēma. G54 līdz G59 ir tikai apzīmējums, ko postprocesors tai ieraksta. Augstumi, ko mēra no darba koordinātu sistēmas nulles punkta, izmanto šī uzstādījuma nulles punktu.

WCS lapā **Pick markers in viewport** pieņem ietverošā paralēlskaldņa marķierus, detaļas stūrus un apaļu šķautņu centrus. Ja punkti pārklājas, priekšroka ir ietverošā paralēlskaldņa marķierim. Klikšķis uz detaļas stūra novieto tur sākumpunktu; apaļa šķautne dod savu centru.

Frēzēšanas uzstādījumā WCS lapa atspējo **Tilt about X (roll)**, **Tilt about Y (pitch)** un pogas **Turn X+**, **Turn X-**, **Turn Y+** un **Turn Y-**, jo frēzēšana griež pa darbgalda Z asi un ģenerēšana noraida darba koordinātu sistēmas nulles punktu, kas ir sagāzts prom no Z. Norāde vērš uz **Part alignment** lapā Setup, kas tā vietā pagriež detaļu. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** un **Level** paliek aktīvi. Ierakstīta vērtība tiek piemērota, kad izejat no tās lauka, kā viens atsaukšanas solis. Virpā sagāšanas lauki un visas sešas pagriešanas pogas paliek aktīvas. Ja esošs frēzēšanas darba koordinātu sistēmas nulles punkts jau ir sagāzts, lapa brīdina, ka ģenerēšana to noraidīs: noklikšķiniet uz **Level**, pēc tam pagrieziet detaļu ar Part alignment.

Uzstādījuma izlīdzināšanas vadīklas var izlīdzināt detaļu pēc skaldnēm, asīm, trim punktiem vai cilindra sienas. Cilindram izvēlieties **Pick wall**, atlasiet tā liekto sienu, izvēlieties mērķa asi un pēc izvēles leņķi vai apvēršanu, pēc tam izvēlieties **Apply cylinder**. **Place origin** var izmantot sagataves kasti, modeļa kasti vai atlasītu virsotni, saglabājot WCS pagriezienu. Šīs izmaiņas var atsaukt. MCP piedāvā tās pašas cilindra un sākumpunkta komandas.

Ja kāda darba koordinātu sistēmas ass ir apvērsta, WCS lapa parāda postprocesora atteikumu šai apvēršanai, ja postprocesors to noraida. Lapa norāda, ka programma ir spoguļota, tikai tad, ja postprocesors atļauj šo apvēršanu. Ja neviena ass nav apvērsta, lapa nerāda nekādu piezīmi par apvēršanu.

Gala virsmas, kontūru frēzēšanas, kabatas un 2D adaptīvās apstrādes operācijas izlīdzinātā frēzēšanas uzstādījumā var ģenerēt atlasītus elementus. Tur darbojas arī **3D Pocket**, **3D Adaptive** un **3D Finish**, tostarp apgabalu vadīklas un atlasītās robežas uzstādījuma koordinātās. Papildu apgabalu vadīklas 2D veidiem, sagāšana kopā ar atlasēm un nepārbaudīti operāciju veidi joprojām saņem atteikumus, kuros tie ir nosaukti. Katru atlasi paturiet pie tai paredzētā uzstādījuma; izlīdzinājuma maiņa padara ietekmētās trajektorijas novecojušas.

<a id="carrying-stock-to-the-next-setup"></a>

## Sagataves pārnešana uz nākamo uzstādījumu

**New setup** ar atzīmētu **Carry stock and WCS over** sāk jauno uzstādījumu no aktīvā uzstādījuma sagataves un darba koordinātu sistēmas nulles punkta novietojuma kopijas; novietojiet kopiju no jauna, lai aprakstītu, kā detaļa tiek pārstiprināta.

Kopija tiek izveidota vienu reizi. Ja pirmā uzstādījuma sagatavi vēlāk palielina, bet jaunais uzstādījums joprojām izmanto savu nerediģēto kopiju, postprocesors aiztur izvadi: ziņojumā ir nosaukti abi uzstādījumi un tas, cik tālu lielākā sagatave sniedzas ārpus kopijas. Iestatiet jaunā uzstādījuma sagatavi vēlreiz vai ļaujiet tam pārņemt to, ko atstāj iepriekšējais uzstādījums. Kopijas kopiju salīdzina ar pirmo sagatavi, no kuras tā cēlusies. Sagatave, ko iestatāt pats, netiek salīdzināta.

Jebkura uzstādījuma, kas seko pirmajam, lapā Settings sagataves avots tā vietā var būt tas, ko atstāj iepriekšējais uzstādījums. Tad šī uzstādījuma verifikācija, atlikušā materiāla apstrāde un palīgierīču pārbaudes redz materiālu, ko atstājis iepriekšējais uzstādījums, nevis neapstrādāto sagatavi. CamCraft noraida šo izvēli, nosaucot to, ja nevar pārbaudīt pārnešanu, piemēram, starp uzstādījumiem dažādos darbgaldos.

Uzstādījums no sāna var pārņemt iepriekšējo sagatavi ar jebkuru pagriezienu ap X, Y vai Z, ne tikai ar ceturtdaļpagriezienu (90 grādi): tiek pārnesta arī 30 grādu sagāšana ar abās pusēs balstītu sasveramu rotācijas galdu un šķībs pagrieziens. Joprojām tiek noraidīta, to nosaucot, pārnešana starp uzstādījumiem dažādos darbgaldos, pagrieziens, kas spoguļo detaļu, pārnešana darbgaldā, kas nav frēzmašīna, un sagāzts pagrieziens sagatavei, ko glabā lauka dzinis (field engine). Pārnešanai no sāna kolonnu simulācija saglabā piesardzīgu apvalku: tā var paturēt lieku materiālu, bet nekad nenoņem materiālu tikai tāpēc, ka uzstādījums ir pagriezts. Izlasiet piezīmi par pārnešanu verifikācijas pārskatā.

Ja griezumu vēsture ir pārāk liela, lai to nolasītu precīzi (kolonnu skaits, reizināts ar griezumu skaitu, pārsniedz desmit miljonus), piemēram, pēc visa modeļa rupjapstrādes, uzstādījumu no sāna pārnes kā kolonnu apvalku, nevis noraida. Apvalks nekad nav mazāks par ķermeni un pagrieztā skaldnē ir lielāks augstākais par vienu šūnu, un griezumi pēc pagrieziena tiek ierakstīti kolonnās. Nākamo uzstādījumu vairs nevērtē pret neapstrādāto bloku, tāpēc tā turētāja un kāta pārbaudes neatzīmē nenogriezto sagataves materiālu kā detaļu. Ja precīzā nolasīšana nav iespējama jebkura cita iemesla dēļ, piemēram, nederīgas (non-finite) ģeometrijas dēļ, pārnešana joprojām tiek noraidīta, nosaucot iemeslu.

Kastveida sagatave, kas saglabā savu griezumu vēsturi, pēc pagrieziena no sāna (neatkarīgi no tā, vai tas ir ceturtdaļpagrieziens) saglabā arī apstrādātās sienas un dobumus, ne tikai kolonnu augstumus. Pārnešana saglabā instrumenta noslaucīto ģeometriju un nolasa atsevišķus materiāla intervālus gar jaunajām kolonnām, un vēlāki griezumi, sagataves apgriešana un turpmāki pagriezieni tos saglabā. Palīgierīču pārbaudes izmanto šos intervālus, tāpēc palīgierīce var pieskarties gatavai sienai vai atrasties dobumā bez viltus sadursmes. Vēlāks griezums caur detaļu joprojām tiek konstatēts.

Vērtējums saglabā pirms pagrieziena veiktu nevēlamu iegriezumu detaļā, pat ja šis apvalks to paslēpj jaunajā skatā. Pirms nevēlamo iegriezumu saglabāšanas tas ieskaita iepriekšējā uzstādījumā deklarētās fāzītes, atskarpju noņemšanu un marķējumus, arī tad, ja nākamais uzstādījums sākas no jauna bloka. Griezums, kas ir dziļāks par šo deklarēto apdari, paliek nevēlams iegriezums; vēlāks uzstādījums to nevar izdzēst.

## Tikai neapstrādāta sagatave

No modeļa izveidota sagatave var būt lējums vai cita sagatave, kas ienākot jau atrodas zemāk par detaļu. Lapā Stock atzīmējiet **The source model is raw stock only (not judged as the part)**, ja avota modelis ir šī sagatave un gatavā detaļa ir atsevišķs modelis. Tad postprocesora iegriešanās pārbaude nevērtē avota modeli kā detaļu. Operācija, kas apstrādā avota modeli, to atkal vērtē. CamCraft nosauc, kad atzīme vairs neatbilst savam modelim.

Ja atzīme ir ieslēgta, sagatave, kas savos ienākošajos augstumos jau ir zemāk par detaļu, joprojām aiztur postprocesoru kā nevēlama iegriešanās. Lai šo sagatavi pieņemtu uz sesijas laiku, apstipriniet mantotos iztrūkumus: tad postprocesors salīdzina saņemto sagatavi ar sagatavi, ko atstāj programma, tajā pašā simulācijas režģī un piezīmē norāda to šūnu skaitu, kuras paliek savos ienākošajos augstumos, lielāko dziļumu un tā atrašanās vietu. Jauns vai dziļāks iztrūkums joprojām aiztur postprocesoru. Apstiprinājums ir pieejams ar MCP: `set_raw_stock_only` ar `report_inherited_deficits`. Tas ir spēkā tikai šajā sesijā; projekta atvēršana to notīra, bet atzīmi saglabā.

Apstiprinājuma darbības joma ir šaura. Tas paziņo nemainītos iztrūkumus tikai vienam vertikālam uzstādījumam kolonnu sagataves dzinī. Šādos gadījumos tas tos neatceļ:

- sagataves izsekošana (stock walk) aptver vairāk nekā vienu uzstādījumu;
- kāda plānotā operācija izmanto griezēju, kas griež zem pārkares (undercut);
- programmā ir deglis: deglis noņem materiālu, ko kolonnu sagatave nekad neredz;
- skārienzonde darbojas citā uzstādījumā.

Stieples programma šo piezīmi nekad nenolasa. Sagataves simulācija stieples griezumu noraida visos gadījumos un nosauc stieples likumus (wire laws), jo to pārbauda stieples likumi.

Programma, kurā ir tikai skārienzondes vai tikai degļi, neko negriež, tāpēc tās operācijas nevērtē sagatavi. Šo programmu vērtē sagataves izsekošana, un postprocesors to noraida, nosaucot to, ja izsekošana nevar pārnest tās sagatavi starp uzstādījumiem.

Ārpus šīs darbības jomas pilnā iegriešanās pārbaude paliek spēkā.

## Vadīta iestatīšana: jauns uzstādījums

Lapā **Setups** (**Setup > Setups**) noklikšķiniet uz **Guided setup…**, lai atvērtu logu **Vadīta iestatīšana: jauns uzstādījums**. Tas izved cauri četriem soļiem (vai diviem, ja **Set stock and WCS now** ir izslēgts) un ar vienu atsaukšanas soli izveido un aktivizē jauno uzstādījumu:

1. **Machine**: izvēlieties **Machine** un **Post processor** šim uzstādījumam, nemainot dokumenta darbgaldu vai kādu citu uzstādījumu. Sarakstā **Post processor** ir postprocesori, kas apkalpo izvēlēto darbgaldu, un tas sākas ar darbgalda faila paša postprocesoru (ja tas ir iebūvēts postprocesors, kas apkalpo šo darbgaldu un atšķiras no dokumenta postprocesora). Noņemiet atzīmi no **Set stock and WCS now** (pēc noklusējuma ieslēgts), lai izlaistu lapas Stock un Work origin: tad uzstādījums izmanto noklusējuma vērtības, un iepriekš ievadīts bloks vai sākumpunkts netiek lietots.
2. **Stock**: atzīmējiet **Replace stock with a block** (pirmajam uzstādījumam) vai **Define a block** (vēlākam uzstādījumam), lai novietotu ar asīm izlīdzinātu bloku, izmantojot **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** un **Bottom Z**.
3. **Work origin**: atzīmējiet **Place the origin at XYZ**, lai iestatītu **Origin X**, **Origin Y** un **Origin Z**, saglabājot esošo orientāciju (atlasei skatlogā vai orientācijas maiņai izmantojiet parasto redaktoru).
4. **Review**: pārbauda uzstādījuma kopsavilkumu pirms **Finish**. Ja veidojat pirmo uzstādījumu un ir nepiešķirtas operācijas, lai turpinātu, atzīmējiet **I understand these changes affect unassigned operations**.

Vadītās iestatīšanas logā satura daļai un statusa apgabalam ir nemainīgs augstums, tāpēc **Back**, **Next**, **Finish** un **Cancel** paliek vienā rindā. Jebkurš iemesls, kāpēc nevarat turpināt, parādās kā vienkāršs padoms, nevis kā kļūda, un **Next** un **Finish** ir galvenās pogas. MCP rīka vadītā iestatīšana atstāj postprocesoru neiestatītu.

<a id="machines"></a>

## Darbgaldi

Darbvietas poga grupā Setup uzstāda iebūvētu darbgaldu frēzēšanai, virpošanai, virpošanai-frēzēšanai, plazmas griešanai, stieples EDM, gremdēšanas EDM vai lāzergriešanai, un lente rāda tikai tās operācijas, ko šis darbgalds var izpildīt. Virpošana-frēzēšana ir virpa ar piedziņas instrumentiem, nevis virpošana frēzmašīnā: skatiet [Virpošana-frēzēšana](@/guide/check-and-post/machines.md#mill-turn). CamCraft komplektā ir arī darbgaldu faili vairākām Tormach frēzmašīnām. Logā **Machines**, ko atver no uzstādījuma Machine mezgla pārlūkā Browser, izvēlas un rediģē darbgaldu. Tā lapā **Library** var pārlūkot, validēt un rediģēt `.mch` darbgaldu failus. Ko atļauj katrs veids, skatiet sadaļā [Darbgaldu veidi](@/guide/check-and-post/machines.md).

Logam **Machines** ir divas lapas: **This setup** un **Library**. Tas atveras lapā **This setup**. Lapā Library ir meklēšanas lauks un avotu pogas **All**, **Shipped**, **My machines**, **In project** un **Favourites**. Tabulā zem tām ir viena grupa katram darbgalda veidam: frēzmašīna, virpa, virpošana-frēzēšana, plazma, ūdens strūkla, lāzers, stieples EDM un iegremdēšanas EDM. **My machines** uzskaita darbgaldu apraksta failus, ko esat pievienojis. Pievienotam darbgalda apraksta failam (jaunam, kopētam, importētam) tiek piešķirta zvaigzne, un to var noņemt. **Favourites** uzskaita ar zvaigzni atzīmētos darbgaldus; lapa atveras tajā, ja kādam darbgaldam ir zvaigzne, citādi tajā, ko rāda **All**. Darbgalds, ko izmanto uzstādījums, paliek sarakstā zem katras pogas. Meklēšana vai avota poga atver katru grupu, kurā ir atbilstība. Detaļu kartīte rāda izvēlētā darbgalda īpašības. **New...** kājenē uzskaita veidus un sāk jaunu attiecīgā veida darbgalda apraksta failu. Kājene paliek redzama, kamēr ritināt tabulu vai kartīti.

Viens klikšķis izvēlas darbgaldu apskatei un nemaina uzstādījumu. Saraksts **Use for** lapas augšā nosauc aktīvo uzstādījumu, un pogai kājenē ir uzraksts **Use for <setup>** ar šo nosaukumu. Noklikšķiniet uz pogas vai veiciet dubultklikšķi uz derīgas, neuzstādīta darbgalda rindas tabulā, lai izvēlēto darbgaldu piešķirtu aktīvajam uzstādījumam vienā atsaukšanas solī (Ctrl+Z vai Cmd+Z atjauno iepriekšējo darbgaldu). Logs var rādīt uzstādījumu, kas nav aktīvais. Tad lapā Library ir redzams `<setup> is not the active setup`, un poga un dubultklikšķis joprojām ieraksta aktīvā uzstādījuma darbgaldu. Ja izvēlētais darbgalds jau ir uzstādīts, poga ir atspējota, un to pasaka `Cannot assign:`. Darbgaldam, kas neiztur validāciju, redzams `Cannot assign - fails validation`; tā atteikumi ir Issues rindas.

Darbgaldu sarakstam, instrumentu bibliotēkas loga turētāju sarakstam, griešanas datu rindu materiālu sarakstiem un instrumentu vedņa avota instrumentu un turētāju sarakstiem atvērtā saraksta augšā ir teksta lauks. Rakstot tiek filtrēti ieraksti (neatšķirot lielos un mazos burtus, jebkura nosaukuma daļa); bulttaustiņi pārvieto, Enter izvēlas, bet Escape aizver sarakstu un saglabā veco vērtību.

Darbgalda apraksta failā ir norādīti tādi dati kā ass gājiens, vārpstas ātruma diapazons un stingrās vītņgriešanas atbalsts. Pirms postprocesora izvades CamCraft pārbauda programmu pret datiem, ko norāda uzstādītā darbgalda fails. Darbgalda apraksta fails nav garantija, ka reālo darbgaldu ir droši darbināt: pārbaudiet tā skaitļus pēc sava darbgalda rokasgrāmatas.

## Uzstādījumi dažādiem darbgaldiem

Uzstādījumi var būt paredzēti dažādiem darbgaldiem vai postprocesoriem. Katra šāda grupa tiek ģenerēta savam darbgaldam, un Post izraksta vienu NC failu katram darbgalda un postprocesora pārim, un katru failu pārbauda pret tā darbgaldu.

<a id="setup-sheets"></a>

## Iestatīšanas kartes

Lapā Setups ir uzskaitīti katra uzstādījuma instrumenti maiņas secībā, ar griešanas un ātrās pārvietošanas garumiem un aprēķināto laiku. **Export setup sheets…** izraksta vienu teksta lapu katram uzstādījumam. Postprocesēšana tās neizraksta.

Katra ģenerētā operācija rāda arī savu aprēķināto laiku: savā Browser rindā ("est 2:06"), savas Properties lapas statusa joslā un savā rindā zem sava instrumenta sarakstā Tool list, ar atsevišķu griešanas un ātrās pārvietošanas laiku (griešanas laikā ir iekļautas ciklu aiztures). Novecojusi, neizdevusies, bloķēta vai nekad neģenerēta operācija laiku nerāda ("stale" vai "-"), nekad nerāda 0. Katra instrumenta rinda sarakstā Tool list ir tā operāciju summa plus 20 s par katru instrumenta ielādi, kas parādīta atsevišķā rindā "tool change". Kamēr operācija ir novecojusi, tās vecā trajektorija joprojām tiek ieskaitīta instrumenta rindā, tāpēc operāciju rindu summa nesakrīt ar instrumenta rindu, līdz operāciju ģenerējat no jauna. Caur MCP `get_job` katrai aktuālai operācijai sniedz `est_s`, `est_cut_s` un `est_rapid_s` sekundēs.

Zem tādas operācijas rindas, kurai ieslēgts **Entry positions (pre-drilled)**, lapa norāda operatoram vispirms izurbt ieejas caurumus. Ja ir aktuāla instrumenta trajektorija, kas nolaižas pa izurbtiem caurumiem, lapā ir uzskaitīta katra ieeja: tās pozīcija, iegremdēšanas zemākais Z tajā vietā, urbja diametrs un urbšanas operācijas nosaukums un instruments. Ja trajektorija nenolaižas ne pa vienu izurbtu caurumu (piemēram, urbis ir pārāk tievs), lapā tas ir pateikts, kā arī tas, ka operācijas ieeja paliek spēkā. Ja instrumenta trajektorija nav aktuāla, lapā pateikts, ka ieejas pozīcijas nav zināmas: ģenerējiet operāciju. Pozīcijas ir vietas, kur operācijas taisna nolaišanās ar padevi 0.001 mm robežās sakrīt ar šādu nolaišanos kādā agrākā urbšanas operācijā tajā pašā uzstādījumā. Operācija bez šī slēdža neko neizdrukā.

Par to, kādu mērvienību un nullpunktu izmanto katrs skaitlis, skatiet [Mērvienības un koordinātas](@/guide/reference/units-and-coordinates.md).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
