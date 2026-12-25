> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Kur atrodas sagataves sākumpunkts un kā to mainīt

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Katram uzstādījumam ir viens sagataves sākumpunkts (WCS). Tas ir punkts, ko programma sauc par X0 Y0 Z0, un punkts, kuru jūs uz mašīnas piesaistāt, pieskaroties ar instrumentu. Ja mašīnas nulles punkts un CamCraft sākumpunkts nav viens un tas pats punkts, programma griež nepareizā vietā, piemēram, gaisā virs detaļas. Pārbaudiet to pirms pirmās griešanas.

## Kur CamCraft norāda sākumpunkta atrašanās vietu

- **WCS lapa** (pārlūkā noklikšķiniet uz uzstādījuma rindas **WCS**). Rinda zem virsraksta vārdos pasaka, kur atrodas sākumpunkts, piemēram, `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Iestatīšanas kartē** tie paši vārdi ir tās rindā `origin:`, zem WCS skaitliskajām vērtībām.
- **Skatlogs** attēlo sākumpunktu kā WCS asu trijnieku.

Šie vārdi apraksta sākumpunktu attiecībā pret sagataves ietverošo paralēlskaldni vai, ja sagataves nav, pret modeļa robežām. Pa kreisi un pa labi ir X virzienā, priekšpuse un aizmugure – Y virzienā (jūs stāvat priekšpusē, -Y pusē), bet apakša un augša – Z virzienā. Ja sākumpunkts neatrodas paralēlskaldņa stūrī, malas viduspunktā vai centrā, tā vietā to norāda kā attālumus no paralēlskaldņa kreisās malas, priekšpuses un augšas.

Šie vārdi vienmēr nosauc sagatavi tā, kā tā atrodas uz darbgalda galda, skatoties no darbgalda priekšpuses. Tas attiecas arī uz uzstādījumu, kura detaļa ir izlīdzināta vai pārstiprināta (apmesta otrādi vai pagriezta), un uz gadījumu, kad sākumpunkts ir pagriezts: sagataves ietverošais paralēlskaldnis ir novietots uz galda, un, pagriežot sākumpunktu, mainās programmas asis, nevis stūris, kurā atrodas nulles punkts.

Jauna uzstādījuma sākumpunkts atrodas globālajā sākumpunktā, līdz jūs to novietojat.

## Kā to mainīt

WCS lapā veiciet vienu no šīm darbībām:

- noklikšķiniet uz viena no deviņiem **Anchor on** punktiem (pēc tā Z līmeņa izvēles), un tas uzreiz novieto sākumpunktu; vai
- ievadiet **X / Y / Z origin** (sākumpunktu) un leņķus, pēc tam lapas apakšā noklikšķiniet uz **Set origin**, blakus **Close**. Poga ir pelēka, kamēr nav nekā ievadīta, kas vēl jālieto.

Kamēr ievadītās vērtības vēl nav lietotas, kājenē redzams **Origin not applied**. Aizverot lapu, tās netiek lietotas. Ceturtdaļpagriezieni un **Level** tiek lietoti uzreiz.

Darba koordinātu sistēmas nulles punkta nolaižamais saraksts (G54-G59) zem lapas tikai izvēlas vārdu, ko ieraksta postprocesors. Tas nepārvieto sākumpunktu.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
