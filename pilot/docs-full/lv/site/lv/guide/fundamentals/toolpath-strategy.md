+++
title = "Instrumenta trajektorijas stratēģija"
description = "Adaptīvā un parastā rupjapstrāde, līdzfrēzēšana un pretfrēzēšana, tīrapstrādes stratēģijas un atlikušā materiāla apstrāde."
weight = 3
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Principi

**Parastā rupjapstrāde** iztīra kabatu ar nobīdītiem gredzeniem vai paralēliem gājieniem turp un atpakaļ. Stūros un gredzenam noslēdzoties, instruments pēkšņi saskaras ar vairāk materiāla, tāpēc slodze strauji pieaug. Padeve un dziļums jāiestata pēc nelabvēlīgākā punkta.

**Adaptīvā (nemainīgas saskares) rupjapstrāde** veido trajektoriju tā, lai instrumenta saskare ar materiālu visur paliktu tuvu noteiktai robežai, asu pagriezienu vietā izmantojot lokus. Tā kā slodze ir vienmērīga, tā ļauj lielāku aksiālo griezuma dziļumu un lielāku padevi un sadala nodilumu pa visu instrumenta darba garumu.

**Līdzfrēzēšana un pretfrēzēšana.** Līdzfrēzēšanā instruments saskares punktā griežas padeves virzienā: skaida sākumā ir bieza un beigās plāna. Parasti tā dod labāku virsmas kvalitāti un mazāku berzi un ievelk instrumentu griezumā, tāpēc vajadzīga darbmašīna bez brīvkustības. Pretfrēzēšanā skaida sākumā ir plāna un beigās bieza, un instruments tiek atgrūsts. Cietas virsmas garozas (oksīda kārtas) rupjapstrādē dažkārt priekšroka ir pretfrēzēšanai. Parasti pēc noklusējuma izvēlas līdzfrēzēšanu.

**Tīrapstrādes stratēģijas izvēle pēc virsmas.** Stāvām sienām piemēroti gājieni, kas seko nemainīgiem Z līmeņiem (kontūru apstrāde nemainīgā Z augstumā). Lēzeniem un plakaniem apgabaliem piemēroti paralēli gājieni turp un atpakaļ, kas seko virsmai, jo nemainīga Z gājienos attālums starp tiem pieaug, virsmai kļūstot lēzenākai. Plakaniem dibeniem piemērots viens plakans gājiens. Lielākajai daļai 3D detaļu vajag abus: sadaliet pēc slīpuma, lai katra stratēģija apstrādātu tās virsmas, kurām tā ir piemērota.

**Atlikušā materiāla apstrāde.** Pēc liela instrumenta stūros un šauros apgabalos paliek materiāls. Vēlāku operāciju ar mazāku instrumentu var ierobežot tikai ar šiem apgabaliem, lai visu negrieztu atkārtoti.

## Ko dara CamCraft

- **Adaptive** ir operācijas veids (2D). Ar tā **Method** izvēlas **Spiral** vai **Trochoidal**, un cilnē Passes ir **Optimal load** un **Stock to leave**. Trohoidālā metode piedāvā arī **Max engagement**, **Loop width** un **Return** (**Auto**, **Microlift** vai **Retract**). **Forward step** pieder atsevišķajai trohoidālās rievas operācijai. 3D kabatai ir arī adaptīva stratēģija katram līmenim.
- **Climb milling** ir izvēles rūtiņa frēzēšanas operāciju veidu cilnē Feeds.
- **3D Finish** piedāvā Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour (kontūru frēzēšana), Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph un Flow. **Steep and shallow** sadala virsmu pēc slīpuma, un katrai pusei ir savs iestatījums.
- **Rest roughing** ir izvēles rūtiņa 3D kabatā: noslēdzoša pakāpju virkne nogriež to, ko līmeņi atstāj nenogrieztu. Starp uzstādījumiem sagatavi var pārnest no iepriekšējā uzstādījuma, lai vēlākās pārbaudes redzētu, ko atstājis iepriekšējais.
- Pencil gludapstrāde iet pa ieliektajiem stūriem, ko lielāka atsauces lodveida frēze atstāj neapstrādātus.

Pilns operāciju veidu un to iestatījumu saraksts ir lapā [Operācijas](@/guide/operations/_index.md); to sakārtošana aprakstīta sadaļā [Operāciju secība](@/guide/check-and-post/order-of-operations.md).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
