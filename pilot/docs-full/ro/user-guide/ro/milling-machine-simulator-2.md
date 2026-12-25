> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testarea în Milling Machine Simulator 2

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Jocul Milling Machine Simulator 2 are o "Five-axis CNC mill": o mașină de frezat orizontală cu configurația unei Grob G550. CamCraft are un fișier de mașină pentru ea și îi generează programele cu post-procesorul Fanuc. Acest ghid vă arată cum să generați un program cu post-procesorul, cum să îl rulați în joc prima dată și ce să verificați. Lucrarea este tichetul #7522. Spuneți-ne acolo ce observați.

CamCraft nu a fost încă testat cu jocul. Considerați fiecare program netestat până când rulați kitul de așchiere în gol de mai jos.

## Mașina

- **Fișier de mașină:** `Horizontal 5-axis A/B (G550-style, MMS2)` din biblioteca de mașini (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Axe:** arborele principal este orizontal, de-a lungul axei Z. X este orizontală, Y este în sus. Masa mașinii stă pe un braț pivotant (A, în jurul axei X, de la -45 la +225 deg). Masa rotativă (B) este montată pe braț și se rotește fără limită.
- **La A0 B0, masa mașinii este orientată în sus.** B rotește atunci în jurul liniei verticale (Y). La A90, suprafața frontală a mesei mașinii este îndreptată spre arborele principal.
- **Curse:** X 510, Y 825, Z 1350 mm (numerele pe care le afișează jocul).
- **Sistem de control:** cod G în stil Fanuc, cu controlul punctului central al sculei în 5 axe (`G43.4`). Programul indică vârful sculei în work offset, iar sistemul de control rotește A și B și deplasează X, Y și Z astfel încât vârful să rămână pe traseu. Jocul setează work offset la A0 B0.

Valorile care nu sunt cunoscute sunt marcate EXAMPLE în fișierul de mașină sau nu sunt indicate (vedeți „Întrebări deschise”).

## Pregătiți lucrarea în CamCraft

1. **Mașină:** selectați `Horizontal 5-axis A/B (G550-style, MMS2)` pentru amplasare. Post-procesorul ei este `Fanuc`.
2. **Opțiune de post-procesor:** în opțiunile post-procesorului Fanuc (grupul "Behavior"), setați **Tool offset words** la **Mounted tool**. Jocul preia lungimea și raza sculei din arborele principal, așa că post-procesorul scrie atunci `G43`, `G43.4` și `G41`/`G42` fără cuvântul `H` și fără cuvântul `D`. Cu această opțiune, post-procesorul refuză compensarea de uzură: jocul aplică întreaga rază a sculei. Din linia de comandă: `--option toolOffsetWords=mounted`.
3. **Work offset (WCS):** X, Y și Z din program trebuie să fie cele ale jocului la A0 B0. Rotiți WCS-ul amplasării astfel încât:
   - WCS X să fie orientată de-a lungul axei X a mașinii (de la stânga la dreapta când stați cu fața spre masa mașinii);
   - WCS Y să fie îndreptată în sus, ieșind din suprafața frontală a mesei mașinii (pentru o piesă modelată cu Z în sus, WCS Y este +Z al modelului);
   - WCS Z să fie îndreptată de la piesă spre arborele principal (orizontal).

   Verificați triada WCS în fereastra de vizualizare înainte de a genera programul cu post-procesorul. Suprafața frontală superioară a unei piese este atunci accesibilă la A90. O operație în 3 axe la A0 B0 așchiază suprafața frontală a piesei care este îndreptată spre arborele principal.
4. **Origine:** puneți originea WCS pe axa B (centrul mesei rotative a mașinii) acolo unde este posibil, de exemplu în centrul suprafeței frontale superioare a semifabricatului. Verificarea de divizare proprie a CamCraft presupune că liniile A și B trec prin origine. Ieșirea `G43.4` nu depinde de aceasta: jocul menține vârful relativ la work offset pe care îl setați.

## Post-procesor

Generați programul cu post-procesorul ca de obicei și salvați-l ca fișier `.nc`. Programul:

- începe cu `%` și un număr `O` și scrie `G21` (mm);
- activează `G43.4` înainte de prima mișcare înclinată și scrie A și B în frazele `G00`/`G01`; avansul este în mm/min (`G94`);
- scrie unghiurile A și B ale mașinii (A pozitiv rotește suprafața frontală a mesei mașinii spre arborele principal, vedeți „Întrebări deschise”);
- permite ca B să depășească 360 deg: B ia drumul cel mai scurt de la ultimul unghi, așa că o trecere peste B 180 continuă la 190, nu revine la -170;
- între operații, ridică Z cu `G91 G28 Z0` și rotește A și B înapoi la zero. Când în acel moment B se află la 270 sau 360, se rotește înapoi cu aceeași valoare, cu Z ridicat.

CamCraft refuză post-procesarea în următoarele cazuri și numește cazul în mesaj:

- un A în afara intervalului -45..225 deg;
- o așchiere care ar roti A sau B cu mult mai mult decât se modifică axa sculei. Aceasta se întâmplă aproape de A90, unde B nu are sens: dacă un traseu efectuează o trecere peste linia centrală a mesei mașinii cu scula de-a lungul ei, B trebuie să facă acolo o jumătate de rotație. Împărțiți traseul sau înclinați scula față de verticală;
- un ciclu fix înclinat (`G81`-`G89` sub `G43.4`).

## Încărcați programul în joc

Copiați fișierul `.nc` în folderul din care jocul își citește programele și deschideți-l pe mașina de frezat în cinci axe. Jocul afișează frazele pe ecranul său.

## Primul test sigur: kitul de așchiere în gol

Folosiți mai întâi programele din `docs/tester-kits/horizontal-ab-5axis-mms2/`. Ele țin vârful la cel puțin 10 mm de un cub de 100 mm și nu efectuează nicio așchiere. Citiți fișierul README din acel folder pentru a afla ce face fiecare program.

1. Puneți un cub de 100 mm pe masa mașinii, centrat pe axa B. Folosiți o sculă cu diametrul de cel mult 10 mm și lungimea de cel mult 80 mm.
2. La A0 B0, setați G54 în centrul suprafeței frontale superioare a cubului. **Pentru prima rulare, setați G54 Y cu 100 mm mai sus decât suprafața frontală superioară.** Totul rulează atunci la 100 mm deasupra cubului.
3. Rulați `indexed_faces.nc` în modul **frază cu frază**, cu **override-ul pentru avans și deplasare rapidă setat la un procent mic**, dacă jocul are aceste funcții. Urmăriți fiecare frază înainte de a o porni pe următoarea.
4. Când prima rulare este bună, setați G54 Y înapoi pe suprafața frontală superioară a cubului și rulați din nou programul. Apoi rulați `tcp_cone.nc` în același mod.

## Ce să verificați

- **Programul se încarcă.** Spuneți-ne dacă jocul refuză `%`, linia `O0001`, `G43 Z200.` fără `H` sau orice altă frază. Indicați linia.
- **Direcția +A.** La prima frază `A90.`, suprafața frontală a mesei mașinii trebuie să se rotească spre arborele principal. Dacă se rotește în sens opus, opriți: semnul lui A din fișierul de mașină este greșit pentru joc.
- **Direcția +B.** În `indexed_faces.nc`, fraza `B90.` aduce spre arborele principal suprafața frontală a cubului care era la +X (la A0 B0). Dacă vine suprafața frontală -X, semnul lui B este greșit.
- **Controlul punctului central al sculei.** În `tcp_cone.nc`, vârful trebuie să rămână într-un singur punct în timp ce A și B se rotesc. În `indexed_faces.nc`, cele patru pătrate de deasupra suprafeței frontale superioare (B0, B90, B180, B-90) trebuie să se afle în dreptul aceluiași loc de pe cub.
- **B continuă.** B urcă până la 270 la laturi și până la 360 la con. Este greșit dacă B își inversează sensul de rotație când ajunge la 180.
- **Fără coliziune.** CamCraft a verificat corpul sculei numai față de cub. Nu cunoaște forma brațului pivotant, a mesei mașinii sau a carcasei arborelui principal. Urmăriți-le când A se înclină spre -45 și spre 90.

## Ce nu verifică CamCraft aici

- `camcraft-sim` nu poate citi programe cu cuvinte A și B, așa că simularea semifabricatului nu rulează pe ele. Testele din kitul pentru testeri verifică corpul sculei față de cub cu propriul lor model.
- Verificarea mașinii din CamCraft evaluează cursa axei A, ramura de articulație a fiecărei mișcări și X, Y și Z așa cum le indică programul (vârful în work offset). Nu evaluează pozițiile săniilor sub `G43.4`: jocul transformă vârful în poziții ale săniilor, iar CamCraft nu știe unde sunt centrele axelor rotative. Chiar dacă un program trece de verificare, el poate totuși să ajungă în joc la o limită a unei sănii.

## Întrebări deschise

Răspundeți la ele în #7522. Fiecare răspuns modifică fișierul de mașină, iar unele modifică programul.

1. Unde se află linia axei A față de zeroul mașinii și unde este centrul mesei B a mașinii? La ce înălțime se află partea de sus a mesei mașinii deasupra centrului B?
2. În ce sens se rotește masa mașinii pentru +A și pentru +B?
3. Care sunt vitezele de deplasare rapidă și avansul maxim pentru X, Y, Z (mm/min) și pentru A și B (deg/min)?
4. Unde are loc schimbarea sculei? Unde este Z0 al mașinii: este poziția de retragere, departe de masa mașinii?
5. Jocul refuză sau ignoră un cuvânt `H` la `G43`/`G43.4` și un cuvânt `D` la `G41`/`G42`?
6. Afișajul lui B revine la zero la 360 deg sau păstrează o valoare de mai multe rotații (de exemplu 720)?
7. Care este turația maximă a arborelui principal și câte locașuri de scule există?
8. Jocul acceptă `%` și linia cu numărul `O` la începutul programului?

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
