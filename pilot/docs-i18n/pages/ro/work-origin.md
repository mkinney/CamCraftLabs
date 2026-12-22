> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Unde se află originea de lucru și cum se modifică

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Fiecare amplasare are o origine de lucru (WCS). Acesta este punctul pe care programul îl numește X0 Y0 Z0 și punctul pe care îl setați prin atingere pe mașină. Dacă punctul zero setat pe mașină și originea din CamCraft nu sunt același punct, programul așchiază într-un loc greșit, de exemplu în gol, deasupra piesei. Verificați-o înainte de prima așchiere.

## Unde indică CamCraft că se află originea

- **Pagina WCS** (faceți clic pe rândul **WCS** al amplasării în navigator). Linia de sub titlu indică în cuvinte unde se află originea, de exemplu `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Fișa de amplasare** conține aceleași cuvinte pe linia sa `origin:`, sub numerele WCS.
- **Fereastra de vizualizare** desenează originea ca triada de axe WCS.

Cuvintele indică originea în raport cu cutia semifabricatului sau cu limitele modelului atunci când nu există semifabricat. Stânga și dreapta merg de-a lungul lui X, față și spate de-a lungul lui Y (stați în față, la -Y), iar jos și sus de-a lungul lui Z. O origine care nu se află pe un colț, pe mijlocul unei muchii sau în centrul cutiei este dată în schimb ca distanțe față de partea stângă, partea din față și partea de sus a cutiei.

Cuvintele denumesc întotdeauna semifabricatul așa cum stă pe masa mașinii, văzut din fața mașinii. Acest lucru este valabil la o amplasare în care piesa este aliniată sau reprinsă (întoarsă sau rotită) și la o origine de lucru rotită: cutia semifabricatului este plasată pe masa mașinii, iar rotirea originii schimbă axele programului, nu colțul pe care se află punctul zero.

Originea unei amplasări noi se află la originea globală până când o plasați.

## Cum se modifică

Pe pagina WCS, fie:

- faceți clic pe unul dintre cele nouă puncte **Anchor on** (după alegerea nivelului său Z), ceea ce plasează originea imediat; fie
- introduceți originea (**X / Y / Z origin**) și unghiurile, apoi faceți clic pe **Set origin** în partea de jos a paginii, lângă **Close**. Butonul rămâne gri cât timp nu există valori introduse care așteaptă să fie aplicate.

Cât timp valorile introduse nu sunt încă aplicate, partea de jos a paginii afișează **Origin not applied**. Închiderea paginii nu le aplică. Rotirile cu un sfert de tură și **Level** se aplică imediat.

Lista derulantă pentru work offset (G54-G59) de sub pagină alege doar cuvântul pe care îl scrie post-procesorul. Aceasta nu mută originea.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
