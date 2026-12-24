+++
title = "Daudzasu apstrādes pārbaudes"
description = "Sasniedzamība un asu gājiens, sagāšanas pielaide, instrumenta un turētāja sadursme, telpa indeksēšanas pagriezienam, kā arī tas, kas tiek atteikts vai par ko tikai brīdina."
weight = 5
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Viss, ko kāda pārbaude atzīmē kā nedrošu, bloķē postprocesora izvadi. Tālāk aprakstītās pārbaudes notiek daudzasu apstrādei. Pie katras norādīts, ko tā aptver un ko neaptver.

## Darbgalda pārbaude: sasniedzamība un gājiens katrai asij

Pirms postprocesors izvada programmu, darbgalda pārbaude salīdzina katras operācijas kešatmiņā saglabātās kustības ar pievienotā darbgalda failu, katrai problēmai veltot vienu teikumu. Par sagāztām un rotācijas kustībām tā ziņo:

- kustība sagāž instrumentu, bet darbgaldam nav norādīta neviena sagāžoša rotācijas ass;
- kustība dod komandu ar rotācijas ass burtu, kuram darbgaldā nav norādīta ass;
- komandētais leņķis ir ārpus šīs rotācijas ass gājiena (tiek izdrukāts diapazons);
- viena pati rotācijas ass ap X nevar sasniegt šo stāvokli, vērtējot pēc instrumenta ass;
- vārpstas C pagrieziens darbgaldā bez C ass vai ārpus tās gājiena.

Ja darbgalds kādai asij nenorāda gājienu, šai asij gājiens netiek pārbaudīts ("the unstated-limit law" (nenorādītas robežas noteikums)). Salīdziniet sava darbgalda apraksta faila skaitļus ar darbgalda rokasgrāmatu. Ja problēmu skaits pārsniedz ziņojuma ierobežojumu, pārējās tiek tikai saskaitītas.

Ja AC darbgaldā tiek atteikts gājiena dēļ, atteikumā ir nosaukts programmas sākotnējais pārvietojums, lai to varētu atrast instrumenta trajektorijā.

## Sasvēruma pielaide

Sniedzamības noteikumi uzskata instrumentu par vertikālu, ja tā sasvērums no +Z ir 1e-9 radiānu robežās (`UPRIGHT_TILT_RAD`), tāpēc pārvietojums, kas sasvērts tikai peldošā komata skaitļu trokšņa dēļ (aptuveni 1e-10 grādi, kā tas var rasties pagrieztā uzstādījumā), tiek vērtēts kā vertikāls un neizraisa viltus turētāja sadursmi. Ja reālais sasvērums ir lielāks, pārbaude instrumentu vērtē kā sasvērtu.

## Kāta, turētāja un palīgierīces sadursme

Sasvērtos pārvietojumos verifikators katra pārvietojuma stāvoklī pārbauda instrumenta kātu un turētāju pret vēl nenogriezto sagatavi un detaļu, kā arī palīgierīces joslas pret instrumentu. Trāpījumu ziņo kā kāta trāpījumu (vienreiz katram pārvietojumam). Shank avoid 5 asu operācijās pirms ziņošanas novirza stāvokli prom no šāda trāpījuma Max tilt konusa robežās.

Rotary Flow operācija ar rotējošu A asi vairs nesaņem viltus atteikumu "spindle housing strikes a fixture" (vārpstas korpuss ietriecas palīgierīcē), kad radiālais stāvoklis šķērso A ass līnijas ekvatoru.

## Atskaņošana ar rotācijas asi, kas griež sagatavi

Darbgaldā ar rotācijas asi, kas griež sagatavi (piemēram, galda A asi), simulācijas atskaņošana attēlo reālo kinemātiku. Detaļa, sagatave un sagataves nostiprināšana griežas ap norādīto rotācijas ass līniju. Instruments paliek vertikāls. Agrākās versijas attēloja instrumentu pagrieztu ap tā paša galu. Šī ir tikai attēlojuma izmaiņa: neviena pārbaude to nenolasa. Arī izsekotā sagatave, ko atskaņošana rāda vienkāršā sagataves paralēlskaldņa vietā, griežas kopā ar apstrādājamo sagatavi, tāpēc paralēlskaldnis, detaļa un izsekotā sagatave pēc materiāla noņemšanas atrodas vienā koordinātu ietvarā, nevis sagatave paliek uz vietas, kamēr detaļa griežas.

## Atskaņošana darbgaldā ar sasveramo galvu

Darbgaldā ar sasveramo galvu, kur viena rotācijas ass nes otru, postprocesors izvada un gājiena pārbaude izvērtē savienojumu leņķus, ko atrisina sasveres ķēde. Simulācijas atkārtojums izmanto to pašu atrisinājumu: rotācijas josla un posmu laiki izmanto savienojumu leņķus, un atskaņošanas vadīklu rādījums uzrāda šos leņķus, nevis plūsmas A un B burtu vērtības. Darbgaldā bez sasveres ķēdes nekas nemainās. Tas attiecas tikai uz attēlojumu un laika aprēķinu; postprocesora izvadītie vārdi nemainās.

<a id="index-swing"></a>

## Indeksēšanas pagrieziens

Pirms rotācijas ass, kas griež sagatavi (galda A vai B ass), veic indeksēšanu, postprocesors atvirza instrumentu līdz darbgalda drošajam Z. Pēc tam postprocesora pārbaude pārliecinās, ka instrumenta gals šajā augstumā ar 5 mm rezervi ir ārpus rādiusa, ko ap rotācijas ass līniju apraksta kopā ar rotācijas asi rotējošā sagatave, detaļas un sagataves nostiprināšana. Ja drošības attālums ir pārāk mazs, postprocesors atsakās izvadīt programmu un nosauc iemeslu.

- Tai darbgalda apraksta failā ir vajadzīgs rotācijas ass `nose_to_axis` (attālums no vārpstas gala līdz viduslīnijai drošajā Z). Ja vērtība nav norādīta vai nav derīga, tiek atteikts, jo pārbaude nevar pierādīt, ka pagriezienā nekas neaizķersies.
- Tā mēra aprakstīto apli no uzstādījuma šarnīrpunkta: punkta uz rotācijas ass līnijas (divām rotācijas asīm, kas griež sagatavi, tas ir punkts, kur to līnijas krustojas). Uzstādījums norāda, kur attiecībā pret šo šarnīrpunktu atrodas tā WCS sākumpunkts: WCS sākumpunkts mīnus šarnīrpunkts, mm pa dokumenta asīm. `[0, 0, 0]` nozīmē, ka sākumpunkts atrodas šarnīrpunktā.
  - **Uzstādījuma lapā.** Noklikšķiniet uz uzstādījuma rindas **Machine**. Zem rotācijas ass viduslīnijas rindām **WCS origin from the rotary pivot** rāda `not stated`, līdz uzstādījumā ir norādīta šī vērtība. Atzīmējiet **This setup states its WCS origin from the rotary pivot**: vērtība sākas ar X 0, Y 0, Z 0 (sākumpunkts šarnīrpunktā), un lapā tas ir pateikts. Laukos ierakstiet citu X, Y vai Z dokumenta mērvienībā. Katra izmaiņa ir viens atsaukšanas solis, un, noņemot atzīmi, vērtība tiek notīrīta. Lauks noraida tekstu, kas nav galīgs skaitlis, un vērtību, kas pārsniedz 100000 mm, un paskaidro iemeslu; vērtība paliek tāda, kāda bija.
  - **Izmantojot MCP.** `set_setup_wcs_from_pivot` pieņem `[x, y, z]`, un `null` notīra vērtību. Koordināta, kas nav galīga vai pārsniedz 100000 mm, un izsaukums, kas neko nemaina, tiek noraidīti. `get_rotary_stack` nolasa vērtību atpakaļ kā `stated_wcs_from_pivot`.

  Aprakstītā tilpuma pārbaude pret stiprinājuma skaldni un nekustīgajām palīgierīcēm (tālāk) izmanto to pašu šarnīrpunktu. Postprocesors noraida uzstādījumu, kurā nekas nav norādīts (`rotary pivot not stated`): vērtējums attiecībā pret WCS sākumpunktu var būt pārāk augsts vai pārāk zems, ja darba koordinātu sistēmas nulles punkts ir uz sagataves augšas vai uz plāksnes.
- Tā izvērtē horizontālu rotācijas ass līniju (A ap X, B ap Y). Vertikāla (C) saglabā visus augstumus. Slīpu līniju tā noraida, nosaucot iemeslu.
- Tā neattiecas uz rotācijas asi, kas nes galvu (sasveramo galvu).

Pārbaude arī salīdzina rotējošās sagataves aprakstīto tilpumu ar rotācijas ass stiprinājuma skaldni un nekustīgajām palīgierīcēm. Darbgalda `axis_to_table` norāda attālumu no rotācijas ass viduslīnijas līdz tās stiprinājuma skaldnei. Sadursmes gadījumā postprocesors atsakās izvadīt programmu. Ja stiprinājuma skaldnes augstums nav norādīts vai ir nekustīgas tērauda daļas, ko rādiusa pārbaude nevar izvērtēt, rezultāts ir nosaukts "not judged" (nav izvērtēts). Šos drošības attālumus pārbaudiet paši; "not judged" nenozīmē, ka drošības pārbaude ir izieta.

## Atteikts vai tikai brīdinājums

| Režīms | Rezultāts |
|---|---|
| Sasvērums darbgaldā bez sasveramas rotācijas ass | Atsaka darbgalda pārbaude un postprocesors |
| Rotācijas ass leņķis ārpus darbgalda gājiena | Atteikts |
| Sasvērums ārpus izvēlētā postprocesora atbalstītajiem indeksētajiem vai vienlaicīgajiem režīmiem | Atsaka postprocesors; saskaitīts brīdinājums bloķē postprocesora izvadi |
| Indeksēšanas pagrieziena drošības attālums par mazu vai `nose_to_axis` nav norādīts | Atteikts, nosaucot iemeslu |
| Kāts vai turētājs ieiet detaļā vai sagatavē | Brīdinājums, kas bloķē postprocesora izvadi |
| Sagataves simulācija programmai ar sasvērtiem stāvokļiem | "Not judged" (nav izvērtēts), nosaucot iemeslu: kolonnu dzinis nevar izvērtēt sasvērtu instrumentu, tāpēc netiek apgalvots, ka pārbaude ir izieta |
| Rotējošās sagataves aprakstītais tilpums pret norādītu stiprinājuma skaldni vai nekustīgu palīgierīci, ko pārbaude var izvērtēt | Sadursmes gadījumā postprocesors atsakās izvadīt programmu; nezināma ģeometrija dod "not judged" (nav izvērtēts) |
| Norādītais vārpstas ķermenis pret palīgierīces ģeometriju | Konstatēta sadursme bloķē postprocesora izvadi |
| Vārpstas vai visa darbgalda ķermenis pret detaļu un sagatavi | Vārpstas un palīgierīces sadursmes pārbaude to nepārbauda |

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
