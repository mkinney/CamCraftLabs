+++
title = "Padeves un ātrumi"
description = "Griešanas ātrums, skaidu slodze, saskare un skaidas retināšanās, un kur CamCraft tos glabā un ierobežo."
weight = 1
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Padeve un ātrums ir divi skaitļi, kas nosaka, vai griešana būs ātra, tīra un instrumentam panesama: cik ātri instruments griežas un cik ātri tas pārvietojas.

## Principi

**Surface speed** ir ātrums, ar kādu griezējšķautne pārvietojas caur materiālu pie instrumenta ārējā diametra. Tas ir atkarīgs no sagataves materiāla un instrumenta materiāla, nevis no instrumenta izmēra. **Skaidu slodze** (padeve uz zobu, `fz`) ir materiāla daudzums, ko katrs zobs noņem vienā apgriezienā. Ja tā ir par mazu, zobs berž, nevis griež, un šķautnei rodas nodilums; ja par lielu, šķautne tiek pārslogota.

Divas formulas, kas tos pārvērš darbgalda iestatījumos:

- vārpstas ātrums: `n = Vc x 1000 / (pi x D)`, kur `Vc` ir m/min, `D` ir mm un `n` ir rpm (collu mērvienībās `n = Vc x 12 / (pi x D)`, kur `Vc` ir pēdās minūtē un `D` collās);
- padeves ātrums: `vf = fz x z x n`, kur `z` ir zobu skaits.

**Saskare.** Radiālā saskare (`ae`, sānu pielikšana) ir tas, cik liela diametra daļa sāniski atrodas griezumā; aksiālā saskare (`ap`, pielikšanas dziļums) ir tas, cik dziļi. Liels aksiālais dziļums ar nelielu radiālo saskari ir parastais veids, kā izmantot visu instrumenta darba garumu.

**Skaidas retināšanās.** Ja radiālā saskare ir mazāka par pusi no diametra, katrs zobs iziet no griezuma, pirms tas ir noņēmis pilna biezuma skaidu. Faktiskā skaida ir plānāka nekā `fz`. Griezumam ar perpendikulāru malu šī attiecība ir `2 x sqrt(r - r^2)`, kur `r = ae / D`. Lai pie mazas sānu pielikšanas saglabātu paredzēto skaidas biezumu, palieliniet programmēto padevi ar šīs attiecības apgriezto lielumu. Kompensācijai ir robeža: pie ļoti mazas sānu pielikšanas koeficients strauji pieaug bez robežas, tāpēc tas tiek ierobežots.

**Iegremdēšanas un slīpās ieiešanas padeves.** Iegremdēšana noslogo instrumentu aksiāli, kur gala frēze ir visvājākā un skaidas nevar izkļūt, tāpēc iegremdēšanas padeve ir daudz mazāka par griešanas padevi. Slīpa vai spirālveida ieiešana sadala nolaišanos garākā trajektorijā.

**Griezuma nolasīšana.** Vienmērīga, līdzena skaņa nozīmē, ka viss ir pareizi. Spiedzoša skaņa vai vibrācija nozīmē, ka ātrums vai saskare ir nepareiza. Skaidām jānāk nost kā tīrām, vienmērīgas krāsas cirtām. Zilas vai tumšas skaidas tēraudā vai izkusušas, sametinātas skaidas alumīnijā nozīmē pārāk daudz siltuma attiecībā pret padevi. Tās ir pazīmes pirmajiem griezumiem, nevis skaitļi.

**Mazāk stingram darbgaldam** vispirms vajag mazāku saskari un mazāku padevi, un tikai tad mazāku ātrumu. Parasti pirmā izmaiņa ir mazāka radiālā saskare.

## Ko dara CamCraft

Operācijas cilnē **Feeds**:

- **Spindle speed** tiek rādīts un ir rediģējams kā rpm vai kā griešanas ātrums pie instrumenta diametra: m/min milimetru dokumentā, virsmas pēdas minūtē (SFM) collu dokumentā. Ātrums glabājas pie instrumenta.
- **Feed** un **Plunge feed** operācijā ir atsevišķi skaitļi.
- **Climb milling** ir izvēles rūtiņa (skatiet [Instrumenta trajektorijas stratēģija](@/guide/fundamentals/toolpath-strategy.md)).
- Grupā **Cutting data** glabājas dokumenta sagataves materiāls, instrumenta griezējšķautnes materiāls (HSS vai cietsakausējums) un zobu skaits. Ja norādīti visi trīs, **Suggested** parāda sākuma rpm un padevi, kas aprēķinātas pēc iepriekš minētajām formulām. Nekas nemainās, kamēr nenoklikšķināt uz **Apply suggestion**, un šo piemērošanu var atsaukt vienā solī.
- `camcraft-tools speeds` noraida instrumenta diametru, kas ir nulle, negatīvs, nav galīgs skaitlis vai ir lielāks par 1000 mm, kā arī tik mazu diametru, ka vārpstas ātrums vai padeve pārsniedz skaitļu diapazonu. Tādā gadījumā tā neizdrukā nevienu skaitli. Atteikumā ir nosaukts instrumenta materiāls un diametrs. Komanda pieņem diametru, kas lielāks par 0 un nepārsniedz 1000 mm. Arī instrumentu bibliotēkas **Suggest feeds and speeds** noraida diametru, kas nav lielāks par nulli.
- Ieteikuma skaitļi nāk no nelielas iebūvētas sagatavju grupu tabulas, kurā ir metāli, plastmasas un koka bāzes materiāli frēzēšanai, ar piesardzīgām sākuma vērtībām. Tās ir sākumpunkts, nevis robeža. Ieteikums ievēro uzstādījuma darbgalda vārpstas ierobežojumu. Ja darbgalds nav piesaistīts, tas ievēro noklusējuma darbgalda apraksta faila ierobežojumu, un tas ir fails, pret kuru postprocesors pārbauda uzstādījumu, tāpēc ieteiktie rpm iziet caur postprocesoru. Piezīmēs tad tas ir pateikts ("no machine is mounted on this setup: the post checks it against the default machine file" (šim uzstādījumam nav piesaistīts darbgalds: postprocesors to pārbauda pret noklusējuma darbgalda apraksta failu)). Tabula neaptver visus instrumentu veidus: ja tā nevar sniegt ieteikumu, tā to pasaka, nosaucot instrumenta veidu.
- Skaidas retināšanās kompensāciju piemēro tikai tad, ja operācijā ir norādīta optimālā saskares slodze. Adaptīvajā izņemšanā tā ir norādīta.
- Virpošanas instrumentiem var norādīt nemainīgu griešanas ātrumu un padevi uz apgriezienu; postprocesors tad ieraksta nemainīga griešanas ātruma režīmu ar maksimālo rpm ierobežojumu.

**Ierobežojumi, ko CamCraft piemēro.** Ieteikums tiek ierobežots līdz piesaistītā darbgalda norādītajam vārpstas apgriezienu diapazonam un maksimālajai padevei, un katrs šāds ierobežojums ir nosaukts ieteikumā. Neatkarīgi no tā programmas pārbaude neļauj postprocesoram izvadīt operāciju, kuras instruments griežas ātrāk vai lēnāk par darbgalda norādītajiem rpm, un operāciju, kuras aplēstā vārpstas jauda pārsniedz darbgalda norādīto jaudu (tikai tad, ja ir norādīts darbgalds, materiāls, zobu skaits un saskare; CamCraft neko neapgalvo, balstoties uz nenorādītu skaitli).

Uzstādījumā, kurā sagatave griežas, var norādīt arī **sagataves nostiprināšanas rpm ierobežojumu** (patronas vai cangas pieļaujamos apgriezienus). Nemainīga griešanas ātruma režīmā maksimālie rpm ir mazākā no darbgalda, instrumenta un sagataves nostiprināšanas robežām. Nemainīgu rpm režīmā operācija, kas pārsniedz šo ierobežojumu, tiek noraidīta, ziņojumā to nosaucot, nevis apgriezieni tiek samazināti līdz robežai, jo griezums tika plānots ar šo ātrumu. Tas attiecas arī uz virpošanu frēzmašīnā ar detaļu vārpstā, kurai jānorāda cangas pieļaujamie apgriezieni. Parastā frēzēšanā sagatave negriežas. Skatiet [Uzstādījumi](@/guide/set-up/setups.md) un [Sagataves nostiprināšana](@/guide/set-up/workholding.md).

CamCraft nemēra skaņu vai skaidu krāsu un nemodelē darbgalda stingrību. Pirmajā griezumā jūs uzzināt, vai skaitļi ir piemēroti.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
