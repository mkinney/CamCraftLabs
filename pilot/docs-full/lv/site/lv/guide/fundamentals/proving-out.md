+++
title = "Programmas aprobēšana"
description = "Simulācija, verifikācija un ko nozīmē tās atteikumi, izmēģinājuma palaišana bez griešanas, izpilde pa vienai rindai un pirmās detaļas pārbaude."
weight = 7
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Principi

Programma ir apgalvojums, ka trajektorija ir droša un noņem pareizo materiālu. Pierādiet to pa posmiem, katrs no kuriem ir lētāks par avāriju:

1. **Simulate** sagataves griešanu un salīdziniet rezultātu ar modeli.
2. **Izmēģinājuma palaišana** uz darbgalda ar izslēgtu darbvārpstu un instrumentu krietni virs detaļas (piemēram, ar paceltu Z nobīdi), vērojot, vai visā trajektorijā nav nekā negaidīta.
3. **Pa vienai rindai** izpildiet pirmos griezumus: pa vienai rindai, ar samazinātām padeves un ātrās pārvietošanās korekcijām, turot roku uz apturēšanas pogas un sekojot atlikušajam attālumam.
4. **Pirmā detaļa.** Apstrādājiet vienu detaļu, izmēriet to un tikai tad palaidiet sēriju.

Programmatūra pārbauda tai dotos faktus par modeli, sagatavi, instrumentu un darbgaldu. Tā nevar redzēt spīles, ko aizmirsāt ievadīt, vai nepareizu instrumenta garumu.

## Ko dara CamCraft

- **Simulate** izpilda programmu pret sagatavi. **Deviate** iekrāso vietas, kur materiāls ir atlicis vai kur programma ir iegriezusies detaļā, bet **Frame rest** un **Frame gouge** pāriet uz katra veida sliktāko vietu. **Paths** parāda kopā kešatmiņā saglabātās instrumenta trajektorijas.
- **Verify** tiek palaists, izpildot **Post**. Tā ieraksta programmu tikai tad, ja visas operācijas ir ģenerētas un aktuālas, nevienai nav bloķējoša brīdinājuma un visa programma iztur pārbaudi: nav nevēlamas iegriešanās detaļā, neviena kustība neskar palīgierīci, neviena ātrā pārvietošanās neiet caur sagatavi un neviena kustība nepārsniedz robežu, ko norāda pievienotais darbgalds. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md).
- **Ko nozīmē atteikums.** Ziņojumā ir nosaukta operācija un problēma. Atteikums nevēlamas iegriešanās dēļ nozīmē, ka simulētā frēze ir noņēmusi modeļa materiālu; atteikumā brīdinājuma dēļ ir nosauktas atzīmētās kustības, kas ir iezīmētas skatlogā. Biežāko ziņojumu tabula ir sadaļās [Atteikuma nolasīšana](@/guide/reference/refusals.md) un [Problēmu novēršana](@/guide/reference/troubleshooting.md).
- **Kāpēc atteikt, nevis brīdināt.** Dialoglodziņa brīdinājumu vienkārši noklikšķina, un programma tik un tā tiek postprocesēta. Ja izvade varētu iedzīt instrumentu detaļā vai palīgierīcē, CamCraft neraksta neko un atstāj jebkuru esošo failu neskartu. Informatīvās piezīmes parādās pie operācijas, neaizturot postprocesora izvadi. Piemēri: grēdiņu kvalitāte, skenēšanas sistēmas meklēšanas attālums, spirālveida rievu izmantojamais garums, ieiešanas materiālā izvēle un frēzes saskare ar materiālu. Izlasiet šīs piezīmes pirms griešanas; piezīme neaizstāj sadursmju pārbaudes.
- **"Not judged" (nav izvērtēts) nav "fine" (viss kārtībā).** Paslēptā materiāla skenēšana, kas sasniedz savu resursu limitu, tiek ziņota kā neizvērtēta un aiztur postprocesora izvadi. To nekad neuzskata par nulli atlikušā materiāla. Ja programmas sagataves simulāciju nevar pabeigt, tā ziņo iemeslu. Postprocesēšanu var turpināt tikai tad, ja aktuālās operāciju pārbaudes aptver programmu un pārējās nepieciešamās pārbaudes ir izturētas; citādi tā tiek atteikta. Režīmā Envelope taisnam, vertikālam plakanas gala frēzes vai gala frēzes ar noapaļotiem stūriem griezumam pārbauda nevēlamu iegriešanos pret modeļa cietķermeni; jebkurš loka vai sagāzts griezums ar šiem instrumentiem drošības labad netiek izlaists un tiek uzskatīts par nevēlamu iegriešanos. Operācijai 3D Finish Waterline ar šīm frēzēm Envelope pēc tam izmēra atlikušo sagataves materiālu: pakāpienu pēdas starp līmeņiem parādās kā piezīme par grēdiņām, bet materiāls stūrī, kas ir šaurāks par frēzi, tiek nosaukts (MCP veids `rest_unformed`) un aiztur postprocesora izvadi. Jebkuram citam plakanas frēzes vai frēzes ar noapaļotiem stūriem griezumam Envelope atlikušo sagataves materiālu nemēra. Pēc tam, kad vertikālā ģeometrijas pārbaude ir pabeigta, tas ziņo `flat or bull-nose rest unmeasured from move <n>` (MCP veids `rest_unjudged`) un aiztur postprocesora izvadi, nevis uzskata atlikušo materiālu par nulli. Loka vai sagāzts griezums, ko nevar izvērtēt, tā vietā ziņo par nevēlamu iegriešanos, bez šī brīdinājuma par atlikušo materiālu. (3D Finish pieņem plakanu gala frēzi vai gala frēzi ar noapaļotiem stūriem tikai savā Waterline šablonā; pārējām frēzēšanas Envelope operācijām joprojām vajadzīgi instrumenti ar lodveida galu.)
- **Sagataves materiāls, ko lodveida frēze nevar sasniegt.** Vertikālā darba gājienā ar lodveida frēzi materiāls, kas paslēpts zem pašas detaļas materiāla (noslēgts šķērsurbums, no augšas nepieejama vieta) un ko frēze nevienā pozīcijā no augšas nevar skart, neiegriežoties detaļā virs tā, tiek nosaukts ar tā dziļumu un vietu (MCP veids `beyond_reach`) un neaiztur postprocesora izvadi: tas jānogriež citā uzstādījumā vai ar apakšgriezumu frēzi. Sagāztā darba gājienā šis sagataves materiāls paliek gājiena atlikušais materiāls un aiztur postprocesora izvadi; lodveida frēzei ar sašaurinājumu sasniedzamība beidzas pie sašaurinājuma, tāpēc arī materiāls zem pārseguma, zem kura sašaurinājums varētu paiet, aiztur postprocesora izvadi.
- **Iestatīšanas lapās** operatoram ir uzskaitīti katra uzstādījuma instrumenti maiņas secībā un aplēstais laiks.

Zaļš pārbaudes rezultāts nav garantija. Jebkurai jaunai programmai veiciet iepriekš aprakstītos soļus: izmēģinājuma palaišanu, izpildi pa vienai rindai un pirmās detaļas pārbaudi.

## Sagataves simulācija programmā CamCraft

Šie punkti apraksta, ko sagataves simulācija dara šajā laidienā:

- Ja aktīvā uzstādījuma rinda Stock (sagatave) pārlūkā Browser ir paslēpta, rindiņā zem simulācijas vadīklām ir rakstīts: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Sagatave ir paslēpta, tāpēc materiāla noņemšana netiek rādīta. Lai to redzētu, parādiet sagataves rindu pārlūkā.)
- Ja programmā ir vairāk nekā viens uzstādījums, simulācija rāda nenogriezto sagatavi. Tas ir tikai attēlošanai. Atskaņošanas kartītē ir rakstīts "Uncut stock shown (display only)" (parādīta nenogrieztā sagatave, tikai attēlošanai), un rindiņā virs skata ir nosaukta sagatave, ko izmanto operācijas, piemēram, "the operations of Setup2 use what Setup1 leaves behind" (otrā uzstādījuma operācijas izmanto to, ko atstāj pirmais uzstādījums). To norāda arī šāda uzstādījuma iestatījumu lapa.
- Lauka dzinējs platam instrumentam garus darba gājienus un dziļas iegremdēšanas griež pa daļām. Arī īsa plata instrumenta kustība griež. Iepriekš lauka dzinējs noraidīja kustības, ko kolonnu dzinējs grieza.
- Sagataves mala, kas ir par dažiem peldošā komata soļiem garāka nekā vesels šūnu skaits, nesaņem papildu kolonnu, plātni vai vērtējuma šūnu.
- Iegriezta apakša, kas atrodas uz paraugu režģa, ar tetraedru soļošanas metodi (marching tetrahedra) veido derīga noslēgta cietķermeņa sietu arī tad, ja tās paraugos nolasītas niecīgas abu zīmju vērtības.
- Noslēgta sieta pārbaude noraida šķautni, kas pieder četrām vai vairāk skaldnēm, ne tikai nepāra skaitam skaldņu. Šāda sieta gadījumā tiek izmantota tetraedru soļošanas metode.
- Sagataves eksports ieraksta apstrādātas sagataves sietu kā noslēgtu cietķermeni arī tur, kur tā stūri atrodas tuvāk viens otram nekā STL faila peldošā komata precizitāte. Pirms ierakstīšanas tas apvieno un pārbauda stūrus, kas failā saplūst.
- Vertikāla frēzēšanas ātrā pārvietošanās, kas šķērso gatavo detaļu, tiek bloķēta. Vecākas tīrapstrādes kešatmiņas jāģenerē no jauna.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
