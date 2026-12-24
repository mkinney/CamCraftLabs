> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Brother HS-70A postprocesora testēšana

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Postprocesors `brother-hs-wire.cps` ("Brother HS Wire EDM") un darbgalda apraksta fails `brother-hs70a.mch` ("Brother HS-70A") ir rakstīti pēc Brother rokasgrāmatām, nevis pēc strādājošas vadības sistēmas (#7518). Neviens to izvadi vēl nav palaidis uz HS-70A. Šajā lapā pirmajam testētājam aprakstīts, kā soli pa solim droši pārbaudīt programmu un par ko ziņot.

Avoti un katra fakta lappuse ir norādīti failā `docs/decisions/7518-brother-hs-wire-post.md`.

## Ko raksta postprocesors

Kvadrātveida puansonam 20 x 20 mm, kas izvadīts ar noklusējuma opcijām, atbilst šāda programma (etalonfails `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

0.165 mm nobīde atbilst piemēra režīmam (0.25 mm stieple, 0.04 mm sprauga).

- `G92 X Y` nozīmē „stieple tagad atrodas šajā punktā”. Stiepli tur novietojat pirms cikla palaišanas (ar manuālu pārvietošanu, malas atrašanu vai urbuma centrēšanu, stieple vertikāli), kā apstrādes sākuma punktam aprakstīts HS-70A lietošanas rokasgrāmatā.
- Programma apstājas (`M00`), lai jūs varētu ievērt stiepli un ielādēt režīmu, un vēlreiz, lai jūs varētu nogriezt stiepli un izņemt izgriezto serdi.
- Vārda `F` nav: griešanas ātrumu nosaka režīms.
- Nav `G41` / `G42`: stieples nobīde (stieples rādiuss plus dzirksteles sprauga) jau ir iekļauta trajektorijā. Iestatiet vadības sistēmas nobīdi uz nulli vai neizsauciet nobīdes reģistru.
- Loki ir `G2` / `G3` ar `I J`, ko mēra no loka sākuma.

## Pirms pirmā testa

1. Atveriet darbgalda redaktoru (Machine editor) ar "Brother HS-70A". Ievadiet sava darbgalda X, Y, U un V ass gājienus. Rokasgrāmatās tie nav norādīti, tāpēc failā to nav.
2. Aizstājiet piemēra režīmus `1` un `2`: iestatiet tā režīma stieples diametru un dzirksteles spraugu, kuru ielādēsiet vadības sistēmā. Trajektorijas nobīde ir puse no stieples diametra plus sprauga. Ar piemēra skaitļiem detaļas izmērs ir nepareizs.
3. Ar postprocesoru izvadiet 20 x 20 mm kvadrātveida puansonu (Wire Contour, puse Punch, sākuma punkts 10 mm ārpus kvadrāta) uz plakanas, apmēram 10 mm biezas atlikuma plāksnes.

## Solis 1 - programmas pārbaude vadības sistēmas ekrānā (bez kustības)

1. Ielādējiet failu vadības sistēmā (kā to izdarīt, skatiet jautājumos tālāk). Lai ielādētu vai rediģētu programmu, datu aizsardzības atslēgai jābūt pozīcijā OFF.
2. Izlasiet programmu ekrānā PROGRAM. Vērojiet, vai vadības sistēma, to lasot, neparāda trauksmes. Pierakstiet katras trauksmes numuru un tekstu.
3. Ieslēdziet darbgalda bloķēšanu ([M.LCK]) un palaidiet programmu MEM režīmā. Asis nekustas. Grafiskajā vai pozīcijas ekrānā pārbaudiet, vai:
   - trajektorija ir 20 x 20 kvadrāts, nevis 20 x 20 µm un nevis 1000 reižu par lielu (decimālpunkta jautājums);
   - sākuma punkts ir tur, kur norādīts programmas komentārā;
   - programma apstājas pie katra `M00`;
   - izpilde beidzas pie `M02` bez trauksmes.
4. Izslēdziet darbgalda bloķēšanu.

## Solis 2 - izmēģinājuma gājiens (dry run) ar neievērtu stiepli

1. Paceliet Z tā, lai augšējā sprausla būtu krietni nost no plāksnes.
2. Neieveriet stiepli. Atstājiet apstrādes strāvu ([ELEC]) un ūdeni izslēgtu.
3. Novietojiet vadotnes sākuma punktā.
4. Palaidiet programmu MEM režīmā ar lēnu padevi (dry run režīms vai mazākais galda ātrums). Pie katra `M00` vēlreiz nospiediet [START].
5. Vērojiet, kā vadotnes iet pa kvadrātu. Ja kāda sprausla pietuvojas spīlēm, apturiet ar [HOLD].

## Solis 3 - kvadrāta izgriešana atlikuma materiālā

1. Izmantojiet saudzīgu režīmu no savas režīmu tabulas (maza jauda).
2. Ieveriet stiepli sākuma punktā, stieple vertikāli.
3. Palaidiet programmu. Pie pirmā `M00` ielādējiet režīmu un pēc tam nospiediet [START].
4. Pēc griezuma, pie otrā `M00`, nogrieziet stiepli un izņemiet izgriezto serdi.
5. Izmēriet kvadrātu. Ziņojiet izmērīto lielumu, kā arī izmantoto stiepli, spraugu un nobīdi.

## Postprocesora opcijas, ko izmēģināt, ja vadības sistēma nepieņem kādu vārdu

| Opcija | Noklusējums | Izmēģiniet, kad |
|---|---|---|
| Skaitļu formāts | Decimālpunkts (`X12.5`) | Kvadrāts ir 1000 reižu par mazu vai vadības sistēma nepieņem punktu: izvēlieties Integer um (`X12500`) |
| Sākuma punkts | `G92 X Y` | Vadības sistēma nepieņem `G92`: izvēlieties Work offset (darba koordinātu sistēmas nulles punkts) un iestatiet sagataves nullpunktu vadības sistēmā |
| Rakstīt G21 / G20 | ieslēgts | Vadības sistēma nepieņem `G21` |
| Rakstīt O rindu | ieslēgts | Vadības sistēma nepieņem `O` rindu failā |
| Režīma izsaukšana | `M00` apstāšanās un piezīme | Esat pārliecinājies, ka `G210 U<n>` izsauc saglabātu režīmu |
| Rindas beigas | LF | Pārsūtīšanai vajag CR LF |

## Atklātie jautājumi

Lūdzu, atbildiet uz katru jautājumu pieteikumā (issue) vai PR, pievienojot trauksmes tekstu, ja tāds ir.

1. Vai HS-70A lasa decimālpunktu (`X12.5`) vai veselus µm (`X12500`)?
2. Vai tā pieņem `G21` un `G20`?
3. Vai tā pieņem `G92 X Y`? Ja ne, kurš kods iestata sākuma punktu?
4. Vai tā pieņem `%` un `O` rindu failā?
5. Kurš kods izsauc saglabātu režīmu (`G210 U<n>`)? Vai arī režīmus iestatāt tikai ekrānā?
6. Ar AWT: kurš M kods iever stiepli (M522?) un kurš M kods to nogriež?
7. Kurš kods ieslēdz konusu, un kurš vārds norāda leņķi? (Postprocesors atsakās izvadīt konusu, kamēr tas nav zināms.)
8. Vai jūsu darbnīcā izmanto `G41` / `G42 H<n>` (vadības sistēmas stieples nobīdi)?
9. Vai vadības sistēma pieņem `M01`? (Postprocesors katrai apstāšanās reizei raksta `M00`.)
10. Kā programmas nonāk vadības sistēmā (Ethernet, RS-232C, disketes, USB)? Kādas rindas beigas, pārraides ātrums (baud) un paritāte?
11. Kādi ir X, Y, U, V un Z gājieni un maksimālais konusa leņķis?
12. Vai stūru fāzīšu/noapaļojumu funkcija pēc noklusējuma ir ieslēgta?

Kad tests ir pabeigts, ziņojiet par to ar pieteikuma (issue) veidlapu "Machine support report".

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
