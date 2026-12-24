+++
title = "Instrumenta izvēle un aizsniedzamība"
description = "Kā izvēlēties īsāko instrumentu, kas aizsniedz vajadzīgo vietu, un kā CamCraft pārbauda aizsniedzamību un turētājus."
weight = 2
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Principi

**Īsākais instruments, kas aizsniedz.** Instrumenta stingums samazinās proporcionāli tā neatbalstītā garuma kubam. Izmantojiet īsāko instrumentu un mazāko garumu ārpus turētāja (garumu no turētāja gala virsmas līdz instrumenta galam), ar kuru var aizsniegt dziļāko elementu, saglabājot drošu atstarpi turētājam. Skatiet [Stingums](@/guide/fundamentals/rigidity.md).

**Diametrs attiecībā pret detaļu.** Instruments nevar izgriezt iekšējo stūri, kas ir asāks par paša instrumenta rādiusu, tāpēc mazākais iekšējā stūra rādiuss ierobežo lielāko instrumentu šī stūra galapstrādei. Rupjapstrādē var izmantot lielāku instrumentu; pēc tam mazāks noņem atlikušo (atlikušā materiāla apstrāde, skatiet [Instrumenta trajektorijas stratēģija](@/guide/fundamentals/toolpath-strategy.md)). Šaurā kabatā instrumentam turklāt jāietilpst šaurākajā platumā, atstājot vietu kustībai.

**Zobu skaits un materiāls.** Mazāks zobu skaits atstāj vairāk vietas skaidām, kas ir piemēroti mīkstam, lipīgam materiālam un dziļām rievām. Lielāks zobu skaits ļauj izmantot lielāku padevi pie tās pašas skaidu slodzes un cietākā materiālā dod gludāku virsmu. Cietsakausējuma instrumenti strādā ātrāk un ir stingrāki par HSS instrumentiem, bet triecienos vieglāk izdrūp.

**Turētāja drošības attālums.** Turētājs ir platāks par griezējinstrumentu. Sniedzoties lejup gar sienu vai kabatā, turētājs vai kāts var atsisties pret detaļu vai spīlēm agrāk nekā instrumenta gals.

## Ko dara CamCraft

Pie instrumenta tiek saglabāts tā diametrs, darba garums, kāta diametrs un garums, turētāja diametrs un garums, zobu skaits, griezējšķautnes materiāls un tas, vai instruments griež līdz centram. Turētājs var būt arī modelēts ķermenis, režģis vai uzzīmēts profils, un tad pārbaudēs vienkārša cilindra vietā izmanto šo ķermeni.

- **Urbšanai aizsniedzamību pārbauda ģenerēšanas laikā.** Urbis nedrīkst iedziļināties materiālā vairāk par tā izmantojamo skaidrievu garumu, un tā turētājam visās kustībās jāpaliek brīvam no sagataves. Abas pārbaudes noraida neatbilstošo, nosaucot to vārdā, pirms trajektorija var nonākt līdz postprocesoram.
- **Piezīmes par aizsniedzamību frēzēšanā** norāda kabatu, Adaptive, Offset vai 2D kontūru frēzēšanas operāciju, kas griež dziļāk par instrumenta darba garumu. Pati piezīme neaptur izvadi ar postprocesoru; to izšķir kāta un turētāja sadursmju pārbaudes.
- **Sadursmes pārbauda simulētajā programmā.** Simulācija atzīmē kustības, kurās kāts vai turētājs iet cauri materiālam, kurās kustība ievirza instrumentu palīgierīcē un kurās ātrā pārvietošana iet cauri sagatavei. Atzīmētās kustības ir iezīmētas skatlogā, un programmu ar šādām atzīmēm postprocesors neizvada. Kustību vērtē katra tās punkta augstumā, ieskaitot lokus un spirāles: spirālveida atvirzīšana vai vītņfrēze, kas ceļas augšup no urbuma dibena, tiek nosaukta, ja tās kāts vai turētājs iet gar sienu zemāk par sienas augšmalu, bet loks, kas nolaižas gar sienu tikai pēc tam, kad jau ir pagājis tai garām, netiek nosaukts.
- **Darbmašīnas ierobežojumus** (instrumenta garumu un diametru, ko pieņem instrumentu magazīna) pārbauda pret pievienoto darbmašīnu, ja tā tos norāda.

CamCraft nav atsevišķa pārskata „mazākais iekšējais rādiuss šajā detaļā salīdzinājumā ar jūsu instrumentu”. Stūrim pārāk liels instruments vienkārši atstāj tur materiālu; **Deviate** parāda atlikušo materiālu, un to var noņemt atlikušā materiāla apstrādē ar mazāku instrumentu.

Skatiet [Operācijas](@/guide/operations/_index.md) un [vārdnīcu](@/guide/reference/glossary.md), kur skaidroti termini par turētāju un instrumenta garumu ārpus turētāja.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
