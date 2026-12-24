> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testēšana spēlē Milling Machine Simulator 2

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Spēlē Milling Machine Simulator 2 ir "Five-axis CNC mill" (piecasu CNC frēzmašīna): horizontāla frēzmašīna ar Grob G550 izkārtojumu. CamCraft ir tai paredzēts darbgalda apraksta fails, un tās programmas CamCraft izvada ar Fanuc postprocesoru. Šajā ceļvedī aprakstīts, kā ar postprocesoru izvadīt programmu, kā to pirmo reizi palaist spēlē un ko pārbaudīt. Šis darbs ir pieteikums (issue) #7522. Tajā pastāstiet mums, ko redzat.

CamCraft vēl nav izmēģināts ar spēli. Uzskatiet katru programmu par nepārbaudītu, kamēr nav izpildīts tālāk aprakstītais programmu komplekts pārbaudei gaisā bez griešanas.

## Darbgalds

- **Darbgalda apraksta fails:** `Horizontal 5-axis A/B (G550-style, MMS2)` darbgaldu bibliotēkā (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Asis:** vārpsta ir horizontāla, gar Z asi. X ass ir horizontāla, Y ass ir vērsta uz augšu. Galds atrodas uz grozāmas sviras (A, ap X asi, no -45 līdz +225 deg). Rotācijas galds (B) pārvietojas kopā ar sviru un griežas neierobežoti.
- **Pie A0 B0 galds ir vērsts uz augšu.** Šādā stāvoklī B griežas ap vertikālo līniju (Y). Pie A90 galda skaldne ir vērsta pret vārpstu.
- **Asu gājieni:** X 510, Y 825, Z 1350 mm (skaitļi, ko rāda spēle).
- **Vadība:** Fanuc tipa G kods ar 5 asu instrumenta centra punkta vadību (`G43.4`). Programma norāda instrumenta galu darba koordinātu sistēmā, un vadības sistēma pagriež A un B un pārvieto X, Y un Z tā, lai instrumenta gals paliktu uz trajektorijas. Spēle iestata darba koordinātu sistēmas nulles punktu pie A0 B0.

Nezināmās vērtības darbgalda apraksta failā ir atzīmētas ar EXAMPLE vai nav norādītas (skatiet „Atklātie jautājumi”).

## Apstrādes uzdevuma iestatīšana programmā CamCraft

1. **Darbgalds:** uzstādījumam izvēlieties `Horizontal 5-axis A/B (G550-style, MMS2)`. Tā postprocesors ir `Fanuc`.
2. **Postprocesora opcija:** Fanuc postprocesora opcijās (grupa "Behavior") iestatiet **Tool offset words** uz **Mounted tool**. Spēle ņem vārpstā esošā instrumenta garumu un rādiusu, tāpēc postprocesors tad raksta `G43`, `G43.4` un `G41`/`G42` bez `H` vārda un bez `D` vārda. Ar šo opciju postprocesors neatļauj nodiluma kompensāciju: spēle piemēro pilnu instrumenta rādiusu. No komandrindas: `--option toolOffsetWords=mounted`.
3. **Darba koordinātu sistēmas nulles punkts (WCS):** programmas X, Y un Z pie A0 B0 jāsakrīt ar spēles X, Y un Z. Pagrieziet uzstādījuma WCS tā, lai:
   - WCS X ass būtu vērsta gar darbgalda X asi (no kreisās uz labo, ja stāvat ar seju pret galdu);
   - WCS Y ass būtu vērsta uz augšu, ārā no galda skaldnes (detaļai, kas modelēta ar Z asi uz augšu, WCS Y ir modeļa +Z);
   - WCS Z ass būtu vērsta no detaļas uz vārpstas pusi (horizontāli).

   Pirms apstrādes ar postprocesoru pārbaudiet WCS asu trijotni skata logā. Tad detaļas augšējo skaldni var sasniegt pie A90. 3 asu operācija pie A0 B0 apstrādā to detaļas skaldni, kas ir vērsta pret vārpstu.
4. **Sākumpunkts:** ja iespējams, novietojiet WCS sākumpunktu uz B ass (rotācijas galda centrā), piemēram, sagataves augšējās skaldnes centrā. CamCraft paša indeksēšanas pārbaude pieņem, ka A un B līnijas iet caur sākumpunktu. `G43.4` izvade no tā nav atkarīga: spēle notur instrumenta galu attiecībā pret jūsu iestatīto darba koordinātu sistēmas nulles punktu.

## Apstrāde ar postprocesoru

Apstrādājiet ar postprocesoru kā parasti un saglabājiet programmu `.nc` failā. Programma:

- sākas ar `%` un `O` numuru un raksta `G21` (mm);
- ieslēdz `G43.4` pirms pirmās sagāztās kustības un raksta A un B `G00`/`G01` ierakstos; padeve ir mm/min (`G94`);
- raksta darbgalda A un B leņķus (pozitīvs A pagriež galda skaldni uz vārpstas pusi, skatiet „Atklātie jautājumi”);
- ļauj B pārsniegt 360 deg: B no pēdējā leņķa pārvietojas pa īsāko ceļu, tāpēc darba gājiens pāri B 180 turpinās līdz 190, nevis atgriežas uz -170;
- starp operācijām paceļ Z ar `G91 G28 Z0` un pagriež A un B atpakaļ nulles punktā. Ja B tajā brīdī ir pie 270 vai 360, tas paceltā Z pozīcijā pagriežas atpakaļ par tikpat lielu leņķi.

CamCraft atsakās apstrādāt ar postprocesoru šādus gadījumus un nosauc tos ziņojumā:

- A ārpus diapazona -45..225 deg;
- griezums, kurā A vai B pagrieztos daudz vairāk, nekā mainās instrumenta ass virziens. Tā notiek A90 tuvumā, kur B nav nozīmes: ja trajektorija iet pāri galda centra līnijai, kamēr instruments ir vērsts gar šo līniju, B tur jāpagriežas par pusapgriezienu. Sadaliet trajektoriju vai sagāziet instrumentu prom no vertikāles;
- sagāzts standarta cikls (`G81`-`G89` ar aktīvu `G43.4`).

## Ielāde spēlē

Iekopējiet `.nc` failu mapē, no kuras spēle lasa savas programmas, un atveriet to uz piecu asu frēzmašīnas. Spēle rāda programmas ierakstus savā ekrānā.

## Pirmais drošais tests: komplekts pārbaudei gaisā bez griešanas

Vispirms izmantojiet programmas, kas atrodas `docs/tester-kits/horizontal-ab-5axis-mms2/`. Tās notur instrumenta galu vismaz 10 mm attālumā no 100 mm kuba un nekad negriež. Šīs mapes README failā izlasiet, ko dara katra programma.

1. Novietojiet uz galda 100 mm kubu, centrētu uz B ass. Izmantojiet instrumentu, kura diametrs nepārsniedz 10 mm un garums nepārsniedz 80 mm.
2. Pie A0 B0 iestatiet G54 kuba augšējās skaldnes centrā. **Pirmajā palaišanas reizē iestatiet G54 Y 100 mm augstāk par skaldni.** Tad viss notiek 100 mm virs kuba.
3. Palaidiet `indexed_faces.nc` režīmā **single block** ar **samazinātu padevi un samazinātu ātro pārvietojumu ātrumu**, ja spēlē tādas iespējas ir. Vērojiet katru programmas ierakstu, pirms palaižat nākamo.
4. Kad pirmā palaišana ir izdevusies, iestatiet G54 Y atpakaļ uz skaldnes un palaidiet programmu vēlreiz. Pēc tam tādā pašā veidā palaidiet `tcp_cone.nc`.

## Kas jāpārbauda

- **Programma ielādējas.** Pastāstiet mums, ja spēle nepieņem `%`, `O0001` rindu, `G43 Z200.` bez `H` vai jebkuru citu programmas ierakstu. Norādiet šo rindu.
- **+A virziens.** Pie pirmā `A90.` ieraksta galda skaldnei jāpagriežas uz vārpstas pusi. Ja tā pagriežas prom, apstājieties: darbgalda apraksta failā A zīme spēlei ir nepareiza.
- **+B virziens.** Programmā `indexed_faces.nc` ieraksts `B90.` pagriež pret vārpstu to kuba skaldni, kas (pie A0 B0) bija +X pusē. Ja pret vārpstu nonāk -X skaldne, B zīme ir nepareiza.
- **Instrumenta centra punkta vadība.** Programmā `tcp_cone.nc` instrumenta galam jāpaliek vienā punktā, kamēr griežas A un B. Programmā `indexed_faces.nc` četriem kvadrātiem virs augšējās skaldnes (B0, B90, B180, B-90) jāatrodas vienā un tajā pašā vietā attiecībā pret kubu.
- **B turpina griezties tālāk.** B pakāpeniski sasniedz 270 sānu skaldņu programmas daļā un 360 konusa programmā. Pie 180 tas nedrīkst griezties atpakaļ.
- **Nav sadursmju.** CamCraft ir pārbaudījis instrumenta ķermeni tikai pret kubu. Tas nezina grozāmās sviras, galda un vārpstas korpusa formu. Vērojiet tos, kad A sagāžas virzienā uz -45 un uz 90.

## Ko CamCraft šeit nepārbauda

- `camcraft-sim` nevar nolasīt programmas ar A un B vārdiem, tāpēc sagataves simulācija ar tām nedarbojas. Testēšanas komplekta testi pārbauda instrumenta ķermeni pret kubu ar savu modeli.
- CamCraft darbgalda pārbaude izvērtē A ass gājienu, katras kustības savienojumu konfigurācijas zaru, kā arī X, Y un Z tā, kā tos norāda programma (instrumenta galu darba koordinātu sistēmā). Tā neizvērtē lineāro asu pozīcijas, kad aktīvs `G43.4`: spēle pārrēķina instrumenta galu lineāro asu pozīcijās, un CamCraft nezina, kur atrodas rotācijas asu centri. Programma, kas iztur pārbaudi, spēlē tik un tā var sasniegt lineārās ass robežu.

## Atklātie jautājumi

Atbildiet uz tiem šeit: #7522. Katra atbilde maina darbgalda apraksta failu, un dažas maina arī programmu.

1. Kur attiecībā pret darbgalda nulles punktu atrodas A ass līnija, un kur ir B galda centrs? Cik augstu virs B centra atrodas galda virsma?
2. Kurā virzienā galds griežas, ja ir +A un ja ir +B?
3. Kādi ir ātro pārvietojumu ātrumi un lielākā padeve X, Y, Z asīm (mm/min) un A un B asīm (deg/min)?
4. Kur notiek instrumenta maiņa? Kur ir darbgalda Z0: vai tā ir atvirzīšanas pozīcija tālāk no galda?
5. Vai spēle noraida vai ignorē `H` vārdu pie `G43`/`G43.4` un `D` vārdu pie `G41`/`G42`?
6. Vai B rādījums pēc 360 deg sākas no jauna, vai arī tas saglabā vairāku apgriezienu vērtību (piemēram, 720)?
7. Kāds ir lielākais vārpstas ātrums, un cik ir instrumentu ligzdu?
8. Vai spēle pieņem `%` un `O` numura rindu programmas sākumā?

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
