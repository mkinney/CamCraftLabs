+++
title = "Stingums, vibrācijas un izliece"
description = "Kāpēc gari instrumenti, plānas sienas un vaļīgi uzstādījumi griež slikti un ko mainīt."
weight = 4
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Principi

**Instrumenta garums pret diametru.** Instruments liecas kā konsole: izliece aug proporcionāli tā garuma ārpus turētāja kubam un samazinās proporcionāli diametra ceturtajai pakāpei. Ja garums ārpus turētāja pārsniedz aptuveni četrus diametrus, instrumentam vajag vieglākus griezumus, bet virs aptuveni sešiem diametriem – daudz vieglākus. Izliecies instruments nogriež slīpu sienu, atstājot detaļu apakšā platāku nekā augšā.

**Plānas sienas un apakšas.** Plāna siena atliecas prom no instrumenta, atsperas atpakaļ un tad tiek griezta vēlreiz, radot vibrācijas, neprecīzu izmēru un raupju virsmu. Plāna apakša aksiālas slodzes ietekmē uzvedas tāpat.

**Atstājiet sagataves materiālu stingumam un galapstrādi veiciet pēdējo.** Veiciet rupjapstrādi, kamēr detaļa vēl ir biezs, stingrs bloks. Atstājiet uzlaidi galapstrādei un plānos elementus līdz izmēram nogrieziet pēdējā vieglā darba gājienā, vēlams vairākos seklos gājienos, lai sienu balstītu zem instrumenta vēl nenogrieztais materiāls.

**Detaļas kustība.** Griešana atbrīvo spriegumus materiālā, un iespīlēšana var deformēt plānu detaļu. Izplatīti veidi, kā ļaut tai nostāties, ir abu pušu rupjapstrāde pirms jebkuras no tām galapstrādes, kā arī atbrīvošana un viegla atkārtota iespīlēšana pirms galapstrādes gājiena.

**Kad rodas vibrācijas.** Instrumenta drebēšana ir pašierosinātas vibrācijas: vienmērīgs skaņas tonis un viļņaina virsma. Mainiet tikai vienu lietu vienā reizē: samaziniet frēzes saskari ar materiālu šķērsām frēzes asij, saīsiniet instrumenta garumu ārpus turētāja, pārbaudiet sagataves nostiprināšanu un pēc tam nedaudz palieliniet vai samaziniet darbvārpstas apgriezienu skaitu (apgriezienus, pie kuriem nav rezonanses, atrod, mēģinot). Mazāka padeve ar tiem pašiem apgriezieniem parasti situāciju pasliktina, jo skaida kļūst pārāk plāna.

## Ko dara CamCraft

- **Stock to leave** cilnē Passes ir galapstrādes uzlaide: rupjapstrāde apstājas par šo lielumu pirms modeļa, un vēlāka operācija to noņem galapstrādē. Galapstrādi ierindojiet pēdējo; skatiet [Operāciju secība](@/guide/check-and-post/order-of-operations.md).
- **Kontūru frēzēšanas tiltiņi** (tiltiņu skaits, platums un augstums) notur pa kontūru apstrādāto detaļu pie sagataves, kamēr tiek griezta tās ārējā kontūra.
- **Sānu pielikšana, pielikšanas dziļums un frēzes saskare ar materiālu** tiek iestatīti katrai operācijai atsevišķi, tāpēc viegls galapstrādes gājiens plānai sienai ir atsevišķa operācija ar saviem iestatījumiem.
- **Turētāji un instrumenta garums ārpus turētāja** tiek saglabāti pie instrumenta, un sadursmes ar tiem tiek pārbaudītas ([Instrumenta izvēle](@/guide/fundamentals/tool-selection.md)).
- **Workholding** un palīgierīces pieder uzstādījumam, un sadursmes ar palīgierīcēm tiek pārbaudītas; skatiet [Sagataves nostiprināšana](@/guide/set-up/workholding.md).

CamCraft nemodelē instrumenta izlieci, detaļas izliekšanos vai vibrācijas. Tas nevar brīdināt, ka siena ir pārāk plāna vai instruments griezumam ir pārāk garš. Šis spriedums un pirmā griezuma pārbaude ir jūsu ziņā.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
