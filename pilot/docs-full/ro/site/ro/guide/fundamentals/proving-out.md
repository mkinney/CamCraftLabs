+++
title = "Validarea unui program"
description = "Simularea, verificarea și ce înseamnă refuzurile ei, rularea în gol, execuția bloc cu bloc și verificarea primei piese."
weight = 7
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Principiile

Un program este o afirmație că un traseu este sigur și îndepărtează materialul corect. Validați-l în etape, fiecare mai ieftină decât o coliziune:

1. **Simulate** așchierea semifabricatului și comparați rezultatul cu modelul.
2. **Rulare în gol** pe mașină, cu arborele principal oprit și cu scula mult deasupra piesei (de exemplu cu offset Z mărit), urmărind întregul traseu pentru orice lucru neașteptat.
3. **Bloc cu bloc** la primele așchieri: câte o linie pe rând, cu corecțiile de avans și de deplasare rapidă reduse, cu mâna pe butonul de oprire, urmărind distanța rămasă de parcurs.
4. **Prima piesă.** Executați prin așchiere o singură piesă, măsurați-o și abia apoi rulați lotul.

Software-ul verifică datele despre model, semifabricat, sculă și mașină care i-au fost date. Nu poate vedea o bridă pe care ați uitat să o introduceți sau o lungime de sculă greșită.

## Ce face CamCraft

- **Simulate** rulează programul pe semifabricat. **Deviate** colorează zonele unde a rămas material sau unde programul a tăiat în piesă, iar **Frame rest** și **Frame gouge** duc la cel mai grav loc din fiecare categorie. **Paths** afișează împreună traseele sculei păstrate în cache.
- **Verify** rulează la **Post**. Scrie programul numai când fiecare operație este generată și actuală, niciuna nu are un avertisment blocant și întregul program trece verificarea: nicio supraașchiere în piesă, nicio mișcare nu lovește un dispozitiv de prindere, nicio deplasare rapidă nu trece prin semifabricat și nicio mișcare nu depășește o limită declarată de mașina montată. Vedeți [Post-procesarea](@/guide/check-and-post/posting.md).
- **Ce înseamnă un refuz.** Mesajul numește operația și problema. Un refuz pentru supraașchiere înseamnă că freza simulată a îndepărtat material din model; un refuz pentru avertisment numește mișcările semnalate, care sunt marcate în fereastra de vizualizare. Tabelul cu mesajele frecvente se află în [Interpretarea unui refuz](@/guide/reference/refusals.md) și [Depanare](@/guide/reference/troubleshooting.md).
- **De ce refuz și nu doar avertisment.** Un avertisment într-o fereastră de dialog este închis cu un clic, iar programul este post-procesat oricum. Acolo unde rezultatul ar putea conduce scula în piesă sau într-un dispozitiv de prindere, CamCraft nu scrie nimic și lasă neatins orice fișier existent. Notele informative apar la operație fără a bloca post-procesarea. Exemplele includ calitatea crestelor, distanța de căutare a palpatorului, capacitatea de a ajunge a canalului elicoidal, alegerea intrării și angajarea frezei. Citiți aceste note înainte de așchiere; o notă nu înlocuiește verificările de coliziune.
- **"Not judged" (neevaluat) nu înseamnă "fine" (în regulă).** O scanare a materialului ascuns care își atinge limita de buget este raportată ca neevaluată și blochează post-procesarea. Ea nu este niciodată considerată drept zero material rămas. Dacă simularea semifabricatului pentru program nu se poate încheia, se raportează motivul. Post-procesarea poate continua numai când verificările curente ale operațiilor acoperă programul și celelalte verificări obligatorii sunt trecute; altfel, este refuzată. În modul Envelope, o așchiere în linie dreaptă, cu axa sculei verticală, cu o freză-deget plată sau toroidală este verificată pentru supraașchieri față de corpul solid al modelului; orice așchiere în arc sau cu scula înclinată, cu aceste scule, este respinsă preventiv ca supraașchiere. Pentru o finisare 3D Finish Waterline cu aceste freze, Envelope măsoară apoi semifabricatul rămas: urmele de treaptă dintre niveluri apar ca o notă despre creste, iar semifabricatul dintr-un colț mai strâns decât freza este semnalat (tip MCP `rest_unformed`) și blochează post-procesarea. Pentru orice altă așchiere cu freză plată sau toroidală, Envelope nu măsoară semifabricatul rămas. După ce verificarea geometriei pentru scula în poziție verticală se încheie, raportează `flat or bull-nose rest unmeasured from move <n>` (tip MCP `rest_unjudged`) și blochează post-procesarea în loc să considere semifabricatul rămas drept zero. O așchiere în arc sau cu scula înclinată care nu poate fi evaluată raportează în schimb o supraașchiere, fără acest avertisment privind restul de material. (3D Finish acceptă o freză-deget plată sau toroidală numai în modelul său Waterline; celelalte operații de frezare Envelope necesită în continuare freze sferice.)
- **Semifabricat la care o freză sferică nu poate ajunge.** La o trecere cu freza sferică în poziție verticală, semifabricatul ascuns sub materialul propriu al piesei - un alezaj transversal închis, o degajare - pe care nicio poziție de sus în jos a frezei sferice nu îl poate atinge fără a așchia piesa de deasupra lui este indicat cu adâncimea și locul său (tip MCP `beyond_reach`) și nu blochează post-procesarea: o altă amplasare sau o freză pentru degajări trebuie să îl așchieze. La o trecere cu freza înclinată, acel semifabricat rămâne semifabricat rămas al trecerii și blochează post-procesarea; la o freză sferică cu gât degajat, capacitatea de a ajunge se termină la gât, astfel încât și semifabricatul de sub un plafon pe sub care gâtul ar putea trece blochează post-procesarea.
- **Fișele de amplasare** enumeră pentru operator sculele fiecărei amplasări în ordinea schimbării, cu timpul estimat.

Un rezultat verde la verificare nu este o garanție. La orice program nou, parcurgeți pașii de mai sus: rularea în gol, rularea frază cu frază și prima piesă.

## Simularea semifabricatului în CamCraft

Aceste puncte descriu ce face simularea semifabricatului în această versiune:

- Când rândul Stock (semifabricat) al amplasării active este ascuns în Browser, linia de sub comenzile de redare ale simulării afișează: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Semifabricatul este ascuns, deci îndepărtarea materialului nu este afișată. Afișați rândul Stock în Browser pentru a o vedea.)
- Când programul are mai mult de o amplasare, simularea afișează semifabricatul neașchiat. Aceasta este doar pentru afișare. Cardul de redare afișează "Uncut stock shown (display only)" (se afișează semifabricatul neașchiat, doar pentru vizualizare), iar linia de deasupra vederii indică semifabricatul pe care îl folosesc operațiile, de exemplu "the operations of Setup2 use what Setup1 leaves behind" (operațiile celei de-a doua amplasări folosesc ceea ce lasă prima). Pagina de setări a unei astfel de amplasări precizează și ea acest lucru.
- Motorul de câmp așchiază pe bucăți trecerile lungi și pătrunderile adânci ale unei scule late. O mișcare scurtă a unei scule late așchiază de asemenea. Înainte, motorul de câmp refuza mișcări pe care motorul pe coloane le așchia.
- O latură a semifabricatului mai lungă cu câțiva pași de virgulă mobilă decât un număr întreg de celule nu primește nicio coloană, placă sau celulă de verdict în plus.
- Un fund rezultat din așchiere care se află pe rețeaua de eșantionare este transformat prin metoda marching tetrahedra într-un caroiaj care formează un corp solid închis valid, chiar și atunci când eșantioanele sale au valori foarte mici de ambele semne.
- Verificarea caroiajului închis refuză o muchie aflată pe patru sau mai multe fațete, nu doar pe un număr impar de fațete. Un astfel de caroiaj revine la metoda marching tetrahedra.
- Exportul semifabricatului scrie un caroiaj al semifabricatului prelucrat ca un corp solid închis, inclusiv acolo unde colțurile sale sunt mai apropiate decât precizia în virgulă mobilă a fișierului STL. Înainte de scriere, unește și verifică colțurile care se contopesc în fișier.
- O deplasare rapidă verticală la frezare care traversează piesa finită este blocată. Cache-urile de finisare mai vechi trebuie generate din nou.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
