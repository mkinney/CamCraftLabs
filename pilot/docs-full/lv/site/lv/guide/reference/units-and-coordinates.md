+++
title = "Mērvienības un koordinātas"
description = "Kādā mērvienībā ir katrs skaitlis un no kuras koordinātu sistēmas mēra katru koordinātu."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Lielākā daļa mērvienību un koordinātu kļūdu rodas, pieņemot, ka diviem skaitļiem ir kopīga mērvienība vai nulles punkts, lai gan tā nav. Šajā lapā par katru CamCraft skaitļu veidu norādīts, kādā mērvienībā un no kurienes tas tiek mērīts.

## Dokumenta mērvienība un programmas mērvienība

CamCraft iekšienē visi garumi vienmēr ir milimetros. **Dokumenta mērvienība** (milimetri vai collas, ko izvēlas ar iestatījumu **Units** lapā Setup > Stock) ir tikai lēca: tā maina to, kā tiek rādīti un ievadīti garumi un padeves un kā tie tiek minēti ziņojumos. Collās ievadīta vērtība ievadīšanas brīdī tiek pārvērsta milimetros, un, pārslēdzot lēcu atpakaļ, saglabātā ģeometrija un parametri nemainās.

**Programmas mērvienība** ir tā, kurā raksta postprocesors, un tā ir dokumenta mērvienība: katram postprocesoram tiek nodota šī izvēle, nekad darbgalda apraksta faila izvēle.

- Lielākā daļa postprocesoru raksta programmas milimetros vai collās. Iestatiet dokumentu uz collām un ģenerējiet programmu collās.
- Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM un Sodick LN2W postprocesori raksta tikai milimetros un noraida collu dokumentu, ziņojumā to nosaucot.
- Lapas **Post** beigu mērvienības izvēle ("Program's unit", "Inch (G20)", "mm (G21)") nosaka tikai to, kuru mērvienības vārdu postprocesors, kas to atbalsta, ieraksta pirms programmas beigām, lai vadības sistēma nepaliktu citā mērvienībā. Noklusējuma izvēle atstāj spēkā pašas programmas mērvienību.

Pirms palaižat savu pirmo programmu, pārbaudiet tajā mērvienības vārdu un dažas koordinātas.

<a id="imported-models"></a>

## Importētie modeļi

- **STEP** fails pats norāda savu garuma mērvienību. CamCraft to nolasa, pirms tiek izveidota jebkāda ģeometrija: milimetri, metri un citi SI priedēkļi, kā arī uz pārrēķinu balstītas mērvienības, piemēram, colla, importējot tiek pārvērstas milimetros. Importēšanas kopsavilkums statusa rindā nosauc mērvienību, piemēram, `length unit: in (stated by the file)`. Fails, kura konteksti nesakrīt vai kura mērvienību CamCraft nevar pārrēķināt, tiek noraidīts, ziņojumā to nosaucot, nevis mērvienība tiek uzminēta.
- **STEP fails, kurā nav norādīta garuma mērvienība**, nekad netiek nolasīts uzminētā mērvienībā. Darbvirsmas lietotne jautā, kādā mērvienībā modelis zīmēts: **Millimeters (mm)** vai **Inches (in)**. Pēc tam tā importē failu šajā mērvienībā, un kopsavilkumā ir rakstīts `stated at import`. **Cancel** neimportē neko. Jautājums parādās vēlreiz nākamajā šī faila importēšanas reizē. Skripts vai MCP klients norāda mērvienību ar `units` (`"mm"` vai `"in"`); bez tās importēšana tiek noraidīta. Instrumentu turētājs vai palīgierīce no šāda faila tiek noraidīta: eksportējiet failu vēlreiz ar tā mērvienību.
- **STL** un **OBJ** failos nav mērvienības. Nolasītāji nepiemēro mērogu, tāpēc to skaitļi tiek ņemti tādi, kādi tie ir, tas ir, kā milimetri. Tādēļ collās eksportēts modelis tiek importēts 25.4 reizes par mazu.
- **DXF un SVG profili** ir 2D rasējumi, kas atrodas uz uzstādījuma sagataves augšējās skaldnes (`import_dxf` un `import_svg` caur MCP, `cam.importDxf` un `cam.importSvg` skriptos). DXF fails savu mērvienību norāda mainīgajā `$INSUNITS`. SVG fails savu izmēru norāda `<svg>` elementa atribūtos `width` un `height`: mm, cm, in, pt, pc vai px (96 px collā), bet `viewBox` nosaka rasējuma vienības. Rasējums, kurā nav norādīts ne viens, ne otrs, tiek noraidīts, ziņojumā to nosaucot, līdz norādāt vienas rasējuma vienības mērvienību (mm vai in); CamCraft to nekad nenosaka pēc minējuma. SVG Y ass ir vērsta uz leju, tāpēc CamCraft to apvērš: rasējums izskatās tāpat kā programmā Inkscape vai Illustrator. Riņķa loki paliek loki; Bezjē līknes un pārējās elipses kļūst par īsiem taisnes nogriežņiem 0.005 mm robežās. Importēšana piemēro grupu transformācijas un izmanto augšējā līmeņa grupu nosaukumus vai identifikatorus kā skices slāņus. Tāda izmēra kā `10MM` mērvienības sufiksu nolasa, neņemot vērā burtu reģistru. SVG failam bez fiziska izmēra importēšanas opcijās nododiet `units: "mm"` vai `units: "in"`. SVG failam ar norādītu izmēru `units` nenorādiet. Importēšana izlaiž tekstu, attēlus, izgriešanas ceļus, maskas un marķierus un atbildē norāda to skaitu. Pirms eksportēšanas redaktorā pārveidojiet tekstu par ceļiem. Aizpildījums un apmales līnija (stroke) netiek nolasīti: forma ar apmales līniju tiek importēta kā tās viduslīnija, nevis kā apmales līnijas kontūra. Lai grieztu pa kontūru, redaktorā pārveidojiet apmales līniju par ceļu. Stilu lapā drīkst būt tikai krāsojuma un teksta kārtulas. Fails ar kārtulu, kas paslēpj formu, pārvieto to vai maina tās izmēru, ar animācijas elementu vai ar atsauci uz DOCTYPE entītiju tiek noraidīts, ziņojumā to nosaucot: importēšana nekad negriež formu, kuru redaktors rāda citā izmērā vai nerāda.
- **Pēc katras importēšanas pārbaudiet izmēru.** Sagataves (Stock) lapa parāda modeļu izmēru un gabarītus. Salīdziniet kādu zināmu izmēru, piemēram, 2 in plāksni, kurai jārāda 50.8 mm (vai 2.0000 in, ja dokuments ir collās). Ja rezultāts atšķiras 25.4 reizes, faila mērvienība nebija tāda, kāda tika pieņemta.
- **STEP fasešu budžets** ir lielākais trīsstūru skaits, ko viena STEP importēšana drīkst izveidot teselācijas laikā (lauks modeļa lapā; `cam.import` arguments `facetBudget` skriptos). Tā ir kvalitātes robeža, nevis mērvienība, taču pārāk zems budžets rada rupju modeli. Vērtība ārpus atļautā diapazona tiek noraidīta, ziņojumā to nosaucot, un budžets tiek saglabāts kopā ar modeli tikai tad, ja tas atšķiras no noklusējuma.

## Griezējinstrumenti, instrumentu bibliotēkas, darbgaldi un turētāji

- **Instrumentu bibliotēkas** failā (`format: camcraft-tools`) augšējā līmenī var būt neobligāts `units`. Nolasītāji pieņem tikai `mm` (vai gadījumu, kad `units` nav) un noraida visu pārējo ("lengths are mm" (garumi ir mm)). Visi skaitļi failā ir milimetros neatkarīgi no dokumenta mērvienības.
- **Darbgalda fails** (`.mch`) savu garuma mērvienību norāda laukā `kinematics.default.units.length`: `mm` vai `inch` / `inches`. Ja tajā norādītas collas, nolasītājs ielādes laikā katru attālumu un attālumu minūtē reizina ar 25.4, tāpēc asu gājieni, drošā atvirzīšana un līdzīgi skaitļi ir norādīti faila mērvienībā, bet tiek izmantoti milimetros. Darbgalda īpašību lapa rāda skaitļus tā, kā tie norādīti failā. `units.angle` ir grādi. Ja garuma mērvienība nav ne mm, ne collas, fails tiek noraidīts.
- **Instrumentu turētāji un palīgierīces** ir režģa modeļi (mesh), tāpēc uz tiem attiecas modeļu noteikums: režģa skaitļi ir milimetri, ja vien STEP failā nav norādīts citādi. STEP fails, kurā nav norādīta mērvienība, šeit tiek noraidīts. Garumi, ko nodod rīku un MCP komandām, ir milimetros, nevis dokumenta mērvienībā.

## Koordinātu sistēmas un koordinātas

1. **Modeļa koordinātu sistēma.** Importētās ģeometrijas koordinātas (milimetros, pēc STEP mērvienības piemērošanas).
2. **Uzstādījuma koordinātu sistēma.** Katrā uzstādījumā detaļa var būt novietota citādi: tās detaļas izlīdzinājums ir stingrā transformācija no modeļa koordinātu sistēmas uz uzstādījumu, kas nosaka, kura skaldne ir uz galda vai kura šķautne iet gar X. Uzstādījuma sagatave, WCS un palīgierīces ir novietotas šajā koordinātu sistēmā.
3. **WCS (darba koordinātu sistēma).** Katram uzstādījumam ir tieši viena: sākumpunkts un asis. Izvēles, ar kurām to iestata (sākumpunkta, X, Y, Z lomas no skatloga elementiem vai enkurpunktu režģis), visas ievieto rindā vienu un to pašu atsaucamo komandu. Augstumi "from the work offset" (no darba koordinātu sistēmas nulles punkta) nolasa šo pašu WCS.
4. **Darba koordinātu sistēmas nulles punkta vārds.** `G54` līdz `G59` ir tikai apzīmējums, ko postprocesors ieraksta programmā, lai apzīmētu uzstādījuma WCS. Tā maiņa neko nepārvieto; tā neizvēlas saglabātu sākumpunktu. Uzstādījums bez apzīmējuma ieraksta `G54`. Viena faila programma, kurā divi uzstādījumi ar atšķirīgu novietojumu izvada vienu un to pašu vārdu, tiek noraidīta, jo vadības sistēmā katram vārdam ir viens reģistrs.
5. **Darbgalda koordinātu sistēma.** Vadības sistēmas pašas koordinātas. Programma ir izteikta WCS koordinātās: postprocesors no globālajām koordinātām atņem WCS sākumpunktu, un vadības sistēma izpildes laikā pieskaita atpakaļ savu saglabāto `G54` vērtību. Darbgalda nulles punkts ir tas, ko vadības sistēmā iestatāt, nosakot to ar pieskaršanos.

Postprocesors pārnes paralēlo pārbīdi un ap Z pagrieztu darba koordinātu sistēmas nulles punktu tajos postprocesoros un operācijās, kas to atbalsta (iestrādātu XY koordinātās vai ar vadības sistēmas pašas rotāciju). Sasvērts darba koordinātu sistēmas nulles punkts tiek noraidīts, ziņojumā to nosaucot. Rotācija ap Z tiek noraidīta arī tur, kur tā nav pārbaudīta, piemēram, zondēšanā, EDM, virpošanā, rotācijas asu, daudzasu un sasvērtā 3+2 apstrādē; tur izmantojiet uzstādījuma detaļas izlīdzinājumu.

**Kāpēc Z nulles punkts ir svarīgs.** Katrs postprocesora izvadītais Z ir relatīvs pret WCS sākumpunktu. Ja sākumpunkts ir sagataves augšpusē, 5 mm dziļums tiek izvadīts kā `Z-5`; ja tas ir uz galda, tas pats griezums tiek izvadīts kā pozitīvs Z. Nosakiet vadības sistēmā nulli ar pieskaršanos tajā vietā, kur novietojāt WCS sākumpunktu, citādi programma būs nobīdīta par šo starpību.

## Sagatave

Sagatave ir kaste, cilindrs vai no modeļa veidots cietķermenis, kas tāpat kā WCS ir novietots uzstādījuma koordinātu sistēmā. WCS sākumpunkts ir nulles punkts, no kura tiek rakstīta programma, bet sagatave ir tikai materiāls; viens nenosaka otru. Ja kaste vai cilindrs ir novietots taisni, paralēli uzstādījuma asīm, detaļas pagriešana saglabā sagataves uzlaidi katrā pusē, tāpēc augša paliek augša. Otrs uzstādījums tā vietā var pārņemt materiālu, ko atstāj iepriekšējais uzstādījums.

## Rotācijas asis un virpas

- Leņķi visur ir grādos: darbgalda failos, rotācijas asu gājienos un programmas vārdos.
- Rotācijas ass `axis` vektors nosaka tās virzienu, un vektora zīme nosaka griešanās virzienu: `[1, 0, 0]` nozīmē, ka pozitīvs A pagriež instrumentu attiecībā pret detaļu ap +X pēc labās rokas likuma. Darbgalds, kas griežas pretējā virzienā, norāda `[-1, 0, 0]`, un Tormach postprocesors tam maina A vārdu zīmi uz pretējo.
- Virpu postprocesori (Fanuc Lathe, Tormach lathe) izmanto **diametra** X: X vārds ir divkāršs rādiuss no darbvārpstas ass, G18 (ZX) plaknē.

## Biežākās kļūdas

- Shēma vai skripts, kas aģentam norādītu nepareizu turētāja nobīdes mērvienību, būtu novietojis turētāju 25.4 reizes nepareizi: rīku un MCP skaitļi ir milimetros, lai ko rādītu dokuments.
- Collās veidots STL vai OBJ, kas importēts bez izmēra pārbaudes (25.4 reizes par mazu).
- Z nulles punkta mērīšana no nepareizas vietas vai uzstādījuma apzīmēšana ar `G55`, lai gan vadības sistēmas `G55` nekad nav noteikts ar pieskaršanos.
- Darbgalda faila skaitļu lasīšana kā milimetru, ja failā norādīts `inch`.
- Virpas X vārda lasīšana kā rādiusa.
- Atteikuma ziņojumā minēta skaitļa lasīšana nepareizā mērvienībā: pārbaudiet, kāda mērvienība norādīta ziņojumā.

Skatiet arī [Uzstādījumi](@/guide/set-up/setups.md) un [Postprocesēšana](@/guide/check-and-post/posting.md).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
