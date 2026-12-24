+++
title = "Operāciju secība"
description = "Kā sakārtot apstrādes uzdevuma operācijas un kā CamCraft palīdz pārbaudīt to secību."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Programmas secība ir apstrādes lēmums, un tā ir viena no galvenajām CAM prasmēm. Tās pašas operācijas citā secībā var griezt ātrāk, labāk noturēt detaļu, atstāt labāku virsmas kvalitāti vai salauzt griezējinstrumentu. CamCraft postprocesors izvada operācijas tādā secībā, kādā tās rāda pārlūks, tāpēc jūsu izvēlētā secība ir secība, kādā strādā darbgalds.

## Principi un to pamatojums

- **Vispirms plaknes frēzēšana.** Plaknes frēzēšana izveido vienu līdzenu bāzi un zināmu Z. Katrs turpmākais dziļums tiek mērīts no virsmas, ko esat nogriezis, nevis no raupja zāģējuma.
- **Rupjapstrāde pirms tīrapstrādes.** Rupjapstrāde noņem lielāko daļu materiāla un atstāj vienmērīgu uzlaidi. Pēc tam tīrapstrādes gājiens griež ar nelielu, nemainīgu slodzi, tāpēc griezējinstrumenta izliece un nodilums ir vienmērīgi un virsma ir viendabīga.
- **Smagie griezumi, kamēr detaļa ir stingra.** Lielo materiāla daļu noņemiet, kamēr sagatave vēl ir viengabala bloks. Plānas sienas, augstas ribas un mazus izciļņus apstrādājiet pēdējos, jo, palikuši atsevišķi, tie izliecas, vibrē un griešanas laikā var pakustēties.
- **Vispirms lieli griezējinstrumenti, tad mazi tam, ko lielie atstājuši.** Liela frēze ātri noņem materiālu, bet netiek šauros stūros. Pēc tam mazāka notīra tikai atlikušo, tāpēc tā griež īsu laiku un mazāk nodilst.
- **Caurumi pa posmiem.** Vispirms ieurbiet seklu sākuma iedobi (spot) vai iecentrējiet, lai urbis sāktu precīzi, tad urbiet, pēc tam rīvējiet, izvirpojiet, iegrieziet vītni ar vītņurbi vai frēzējiet vītni. Tas, vai urbt pirms vai pēc kabatas tajā pašā vietā, ir atkarīgs no skaidu aizvadīšanas un urbja iziešanas cauri: urbjot vispirms, kabatas frēzei ir sākuma caurums, bet, urbjot pēc tam, urbis sastop plakanu apakšu, nevis pārtrauktu.
- **Fāzes un atskarpju noņemšana pēdējās.** Noņemiet šķautnes asumu tikai tad, kad skaldnes, kas to veido, ir pilnībā apstrādātas, citādi nākamais gājiens atstāj jaunu atskarpi vai noņem fāzi.
- **Instrumentu maiņas pret grupēšanu pēc elementiem.** Visu viena griezējinstrumenta operāciju izpilde kopā ietaupa instrumentu maiņas. Visu viena elementa operāciju izpilde kopā var ietaupīt atkārtotu pozicionēšanu un tuvina laikā elementa rupjapstrādi un tīrapstrādi. Neviena pieeja neuzvar vienmēr: dodiet priekšroku mazākam maiņu skaitam, ja vien detaļa nepakustas vai neatdziest starp gājieniem, kuriem jāsakrīt.
- **Grupējiet pēc uzstādījuma.** Pirmajā uzstādījumā izdariet visu, kas otrajam nepieciešams, lai noturētu un bāzētu detaļu: tīru bāzes skaldni, taisnā leņķī apstrādātu malu, bāzējošu urbumu. Skatiet [Uzstādījumi](@/guide/set-up/setups.md).
- **Virpošana.** Apstrādājiet gala virsmu, veiciet ārpuses rupjapstrādi, ārpuses tīrapstrādi, izvirpojiet rievu, iegrieziet vītni, tad nogrieziet detaļu. Iekšējo apstrādi (urbšanu un izvirpošanu) veiciet, pirms detaļu vājina dziļas rievas vai liels izvirzījums.
- **Daudzasu apstrāde.** Grupējiet gājienus, kuriem ir kopīgs sagāzuma vai indeksēšanas leņķis, un sakārtojiet indeksēšanas pozīcijas tā, lai rotācijas ass gājiens būtu pēc iespējas mazāks.

Tie ir paradumi, nevis likumi. Plānai, garai detaļai var būt labāk veikt tīrapstrādi programmas vidū, lai tā saglabātu stingrību, bet mīkstam materiālam atsevišķa tīrapstrāde var nebūt vajadzīga vispār. Izvēlieties atbilstoši detaļai, kas ir jūsu priekšā.

## Kā CamCraft palīdz ar secību

### Pārkārtošana

Velciet operāciju pārlūkā, lai to pārvietotu, vai izsauciet MCP rīku `reorder_operation`, lai pārvietotu operāciju pirms vai pēc citas tā paša uzstādījuma operācijas. Abi veidi izpilda vienu un to pašu atsaucamo komandu, tāpēc viena atsaukšana atceļ pārvietošanu. Operācijas pārvietošana uz citu uzstādījumu tiek noraidīta: operācija pieder vienam uzstādījumam, tāpēc izveidojiet to tur.

Secība tiek saglabāta kopā ar projektu, un tā ir vienīgā programmas secība. To nolasa postprocesēšana, kā arī simulācija un atlikušā materiāla aprēķins, tāpēc tas, ko redzat pārlūkā, ir tas, ko postprocesē un simulē. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md).

### Vēlākās operācijas redz iepriekšējās

Par pašiem operāciju veidiem skatiet [Operācijas](@/guide/operations/_index.md).

CamCraft griež sagatavi uz priekšu programmas secībā, tāpēc operācija redz materiālu, ko atstājušas iepriekšējās:

- Operācijai **3D Pocket** ir opcija **Rest roughing**: noslēdzošu gājienu virkne, kas ar pusi no soļa nogriež to, ko līmeņu gājieni atstājuši nenogrieztu.
- Operācijas **Drill** sasniedzamības un turētāja pārbaudes nolasa virsmu, ko atstāj uzstādījuma iepriekšējās operācijas. Urbšanu pēc kabatas vērtē pret kabatas apakšu, nevis pret sagataves sākotnējo augšpusi.
- Jauns uzstādījums var ņemt sagatavi no tā, ko atstāj iepriekšējais uzstādījums, tāpēc šī uzstādījuma verifikācija, atlikušā materiāla apstrāde un palīgierīces pārbaudes redz apstrādāto detaļu. Skatiet [Sagataves pārnešana uz nākamo uzstādījumu](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Tāpēc operācijas pārvietošana var mainīt to, ko dara cita operācija. Pēc pārkārtošanas pārģenerējiet operācijas, kas seko aiz pārvietotās, un pārbaudiet rezultātu.

### Atteikumi, kas atkarīgi no secības

CamCraft drīzāk atsakās, nekā griež pēc sliktas programmas (skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md)). Daži atteikumi izriet no secības, jo tie vērtē griezējinstrumentu pret materiālu, kas tajā brīdī vēl ir palicis:

- Urbis, kura spirālveida rieva nesniedzas līdz cauruma dibenam, tiek noraidīts ar tādu ziņojumu kā "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (instrumenta ... spirālveida rieva sniedzas ... mm; aiz šīs robežas kāts ar padevi ieiet atlikušajā nenogrieztajā materiālā, un tā ir sadursme). Tā kā pārbaude nolasa iepriekšējo operāciju atstāto sagatavi, urbšanas pārvietošana aiz kabatas, kas pazemināja virsmu, var atteikumu novērst, bet pārvietošana pirms kabatas var to atjaunot.
- Kāts vai turētājs, kas atrodas brīvā telpā, jo kāda šī paša uzstādījuma iepriekšējā operācija tur ir noņēmusi materiālu, netiek atzīts par pārkāpumu. CamCraft katru kāta vai turētāja pārkāpumu vēlreiz pārbauda pret to, ko iepriekšējās operācijas ir atstājušas, tāpat kā ātrgaitas kustībām un iegremdēšanai. Pārkāpums paliek spēkā ātrgaitas kustībai, kustībai ar sasvērtu instrumentu un cikla pirmajai kustībai, kā arī visur, kur iepriekšējo materiālu nevar nolasīt. Turētājs virs materiāla, kas vēl stāv, joprojām tiek noraidīts.
- Vītņurbi vērtē pēc tā vītnes serdes. Vītņurbis, kura solis ir pārāk liels, lai paliktu serde, tiek noraidīts, ziņojumā to nosaucot ("tap leaves no thread core").

Tiek vērtēta arī secība. Vītņurbi vai vītņfrēzi pārbauda pret sagatavi, ko atstāj programmas daļa pirms tā: caurums, ko neviena šī paša uzstādījuma iepriekšējā operācija nav atvērusi pietiekami dziļi, tiek noraidīts, ziņojumā to nosaucot ("the hole at (x, y) is not drilled yet"). Ievērojiet secību: centrēšana, urbšana, tad vītnes frēzēšana vai griešana ar vītņurbi, un pārliecinieties ar simulāciju.

Caurejošs caurums var iziet brīvā telpā zem detaļas. Ja urbis caur ausi ir izgājis spraugā, piemēram, spraugā starp dakšas abām ausīm vai brīvajā telpā zem pārkares, vītņurbis vai vītņfrēze drīkst nolaisties šajā spraugā. Pārbaude nolasa materiālu, ko iepriekšējās operācijas patiešām ir atstājušas virs cauruma, nevis tikai augšējo virsmu. Sagatave, ko neviens urbis nav atvēris, joprojām tiek noraidīta.

### Simulācija kā pārbaude

Pirms postprocesēšanas izejiet **Simulate** soli pa solim programmas secībā un izmantojiet **Deviate**, lai redzētu, kur materiāls ir palicis vai kur programma ir iegriezusies detaļā. Nepareiza secība bieži vispirms parādās tur: instruments griež gaisu, tīrapstrādes gājiens sastop biezu pakāpi, urbis ieiet atlikušajā nenogrieztajā materiālā.

## Praktisks piemērs

Neliela plāksne, 80 x 50 x 20 mm, ar kabatu, četriem caurejošiem caurumiem un ārējo malu ar fāzīti. Pirmais uzmetums secībā, kādā operācijas tika izveidotas:

| # | Operācija | Instruments |
|---|---|---|
| 1 | Ārējās malas fāzīte | 90 grādu fāžu frēze |
| 2 | Kabata (tīrapstrāde, pilnā dziļumā) | 6 mm gala frēze |
| 3 | Četru caurumu urbšana | 8 mm urbis |
| 4 | Augšējās gala virsmas apstrāde | 50 mm gala virsmas frēze |
| 5 | Kabata (rupjapstrāde) | 12 mm gala frēze |

Pēc secības maiņas pārlūkā (vai ar `reorder_operation`):

| # | Operācija | Instruments |
|---|---|---|
| 1 | Augšējās gala virsmas apstrāde | 50 mm gala virsmas frēze |
| 2 | Kabata (rupjapstrāde) | 12 mm gala frēze |
| 3 | Kabata (tīrapstrāde) | 6 mm gala frēze |
| 4 | Četru caurumu urbšana | 8 mm urbis |
| 5 | Ārējās malas fāzīte | 90 grādu fāžu frēze |

Kāpēc otrā secība ir labāka:

- Plaknes frēzēšana tiek pārcelta uz sākumu, tāpēc katru nākamo dziļumu mēra no nofrēzētās augšas.
- Kabatas apstrāde ir sadalīta rupjapstrādē un pēc tam tīrapstrādē. Lielā frēze noņem lielāko daļu materiāla, bet mazā tikai notīra atlikumu un veic tīrapstrādi, nevis mazā frēze dara visu.
- Caurumus urbj pēc kabatas, tāpēc urbi nepārtrauc kabatas siena pēc rupjapstrādes, un tā izmantojamo garumu pārbauda pret virsmu, kas tagad ir izveidota.
- Fāzīti apstrādā pēdējo, kad augšējā gala virsma un kabatas malas, kurām tā noņem asumu, ir pabeigtas, tāpēc neviens vēlāks gājiens uz tās neatstāj atskabargu.
- Lielie instrumenti strādā pirmie, bet smalkā tīrapstrāde notiek pēdējā.

Lai no pirmā saraksta iegūtu otro, pārvietojiet „Augšējās gala virsmas apstrāde” un kabatas rupjapstrādi uz augšu, pēc tām kabatas tīrapstrādi un urbšanu, bet „Ārējās malas fāzīte” uz beigām. Pēc tam pirms postprocesēšanas veiciet simulāciju un pārbaudiet rezultātu.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
