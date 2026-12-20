> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația reală, mergeți la <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Unde se află originea piesei și cum o schimbați

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă se deosebește de pagina în engleză, pagina în engleză este cea corectă.

Fiecare amplasare are o singură origine a piesei (WCS). Este punctul pe care programul îl cheamă X0 Y0 Z0 și punctul cu care atingeți zero-ul pe mașină. Dacă zeroul mașinii și originea CamCraft nu sunt același punct, programul taie în locul greșit, de exemplu prin așchiere în gol deasupra piesei. Verificați-o înainte de prima tăietură.

## Unde spune CamCraft că se află originea

- **Pagina WCS** (faceți clic pe rândul **WCS** al amplasării în browser). Linia de sub titlu spune cu cuvintele unde se află originea, de exemplu `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Fisa de amplasare** are aceleași cuvinte pe rândul ei `origin:`, sub numerele WCS.
- **Zona de vedere** desenează originea ca triada axelor WCS.

Cuvintele citesc originea față de caseta semifabricatului, sau față de limitele modelului când nu există semifabricat. Stânga și dreapta merg de-a lungul lui X, față și spate de-a lungul lui Y (vă aflați în față, la -Y), iar jos și sus de-a lungul lui Z. O origine care nu este pe un colț, pe centrul unei muchii sau pe centrul casetei este dată ca distanțe de la latura din stânga, din față și de sus a casetei.

Cuvintele numesc întotdeauna semifabricatul așa cum stă pe masa mașinii, văzut din fața mașinii. Aceasta rămâne valabilă pentru o amplasare a cărei piesă este aliniată sau prinsă din nou (întoarsă sau rotită), și cu o origine a piesei rotită: caseta semifabricatului se plasează pe masa mașinii, iar rotirea originii schimbă axele programului, nu colțul pe care se află punctul zero.

Originea unei amplasări noi este la originea globală până când o plasați.

## Cum o schimbați

Pe pagina WCS, fie:

- faceți clic pe unul din cele nouă puncte **Anchor on** (după ce alegeți nivelul ei Z), care plasează originea imediat; sau
- introduceți **X / Y / Z origin** și unghiurile, apoi faceți clic pe **Set origin** la subsolul paginii, lângă **Close**. Butonul este gri cât timp nu există valori introduse care așteaptă aplicarea.

Cât timp valorile introduse nu sunt încă aplicate, subsolul arată **Origin not applied**. Închiderea paginii nu le aplică. Rotăturile de sfert de tură și **Level** se aplică imediat.

Dropdown-ul de work offset (G54-G59) de sub pagină alege doar cuvântul pe care postul îl scrie. El nu mută originea.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
