+++
title = "Prinderea piesei și dispozitive de prindere"
description = "Menghine, plăci, accesorii, platouri cu bacuri și dispozitive de prindere importate, precum și ce fac verificările cu ele."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Un dispozitiv de prindere este oțel pe care mașina nu trebuie să îl lovească. CamCraft îl include în verificările de coliziune: filtrul de la post-procesare citește dispozitivele de prindere în timp real, astfel că o sculă sau o portsculă care ar lovi o falcă de menghină sau o bridă este refuzată înainte de a se post-procesa ceva, iar mesajul îi indică numele. Modelarea prinderii piesei este cea care face ca o verificare să merite încredere. Un dispozitiv de prindere nu se prelucrează niciodată; o operație a cărei sursă este un dispozitiv de prindere este refuzată.

Tot ce urmează se adaugă în nodul {{ <icon name="tree-fixture" /> }} **Fixtures** al amplasării, din browser (fiecare amplasare le are pe ale sale), iar fiecare poziționare sau editare este un singur pas de anulare. Fiecare acțiune are și un instrument MCP, numit la fiecare fel.

## Menghine încorporate

**Add built-in vise…** deschide un dialog cu o listă de dimensiuni (lățimea fălcii) și o listă **5-axis self-centering**. O menghină standard are o falcă fixă și o falcă mobilă; o menghină autocentrantă închide ambele fălci spre centrul său, astfel încât semifabricatul stă centrat. **Place** o pune pe mașină, potrivită la semifabricatul amplasării: dialogul arată unde ajunge menghina și cât se deschid fălcile înainte să o plasați sau spune că amplasarea nu are încă semifabricat (oferă **Open the Stock page**). Cu **Fit to the stock** bifat, **Turn about Z (yaw)** acceptă rotiri cu câte un sfert de tură (`0`, `90`, `180` sau `270` grade), astfel încât fălcile să strângă pe direcția Y sau X; dacă semifabricatul este prea lat la rotirea curentă și o rotire de 90 de grade ar permite încadrarea, mesajul de refuz indică acea rotire.

Pe rândul menghinei, **Jaw opening** cu **Set opening** editează deschiderea, iar **Open to stock** închide falca mobilă pe semifabricat. MCP: `add_builtin_vise` (cu `turn_deg` opțional când `fit_to_stock` este true), `set_vise`.

## Accesorii

**Add accessory…** adaugă cale paralele, un bloc 1-2-3, un bloc în trepte, o bridă cu clemă sau un bac moale, fiecare generat din câteva cote pe care le puteți edita ulterior. MCP: `add_accessory`, `set_accessory`.

Un bac moale poate porni de la una dintre cele nouă presetări standard: bacuri de 4 in de 4 x 2 x 1 și 4 x 1.5 x 1, un bac de 5 in de 5.2 x 2 x 1, bacuri de 6 in de 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 și 6 x 2.5 x 1 și bacuri de 8 in de 8 x 3 x 1 și 8 x 3 x 1.5 (lungime x înălțime x grosime, în inchi). Lista este o facilitate, nu un catalog de furnizor. Un bac înregistrează și centrele șuruburilor, șurubul (text simplu de cel mult 40 de caractere) și materialul, `aluminum` sau `steel`. Distanța dintre centrele șuruburilor trebuie să fie pozitivă și mai mică decât lățimea bacului. Deocamdată nimic nu citește materialul. MCP `add_accessory` acceptă `preset`; `add_accessory` și `set_accessory` acceptă `bolt_centres`, `screw` și `material`. Proiectele mai vechi se încarcă neschimbate.

![Menghină încorporată de șase inchi care ține semifabricatul pe cale paralele, cu traiectorii de prelucrare a suprafeței frontale și de contur care trec pe lângă fălci fără să le atingă](../../../images/guide/workholding-vise-toolpath.png)

Același dialog adaugă un platou de strung: un platou cu 3 bacuri, un platou cu 4 bacuri sau un platou cu bucșă elastică. Cu **Fit to the stock** bifat, platoul, indiferent de tip, se închide pe semifabricatul rotund al amplasării, cu suprafața frontală la partea inferioară a semifabricatului; caseta apare bifată când semifabricatul este rotund. Un platou cu bacuri are încă două opțiuni:

- **Grip**: **Outside** (bacurile se închid pe piesă) sau **Inside (in a bore)** (bacurile se deschid în alezajul piesei; diametrul de prindere este acel alezaj, iar bacurile se întind spre interior de la el). O prindere interioară se plasează prin poziție, deoarece semifabricatul nu își declară alezajul.
- **Step height** și **Step depth**: bacuri în trepte. Piesa stă pe treaptă, astfel că suprafața frontală a unui platou cu bacuri potrivit la semifabricat se află sub semifabricat cu înălțimea treptei. Lăsați ambele la 0 pentru bacuri simple.

## Plăci de prindere și menghine modulare

**Add fixture plate…** adaugă o placă cu caroiaj de găuri (de prindere): dimensiune, pasul găurilor, offsetul primei găuri și filetul. Pozițiile din rețea sunt denumite ca celulele unei foi de calcul. Rândul unei plăci oferă **Add mod vise pair…**: un bloc cu falcă fixă și unul reglabil, fixate cu șuruburi în găurile alese din rețeaua plăcii, cu **Place pair**. **Edit jaw block…** are **Set figures** și **Re-fit to stock**. La o placă importată se poate detecta rețeaua de găuri. Plăcile încorporate sunt desenate pline (cu găurile umplute), ceea ce este varianta sigură pentru verificări. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Dispozitive de prindere importate și biblioteca

**Import fixture…** citește un fișier cu caroiaj de triunghiuri (mesh) sau un fișier STEP ca dispozitiv de prindere. Pașii pentru un model de la furnizor (verificarea unităților, orientare, poziționare) sunt în [pagina despre dispozitivele de prindere de la furnizori](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** păstrează un dispozitiv de prindere (întreabă înainte de a înlocui o intrare cu același nume), iar **Insert from library…** plasează unul salvat într-o altă amplasare sau într-un alt document. MCP: `add_fixture`.

Ferestrele bibliotecii afișează în partea de sus fișierul bibliotecii și își păstrează butoanele într-un subsol fix. **Save fixture to library** are o casetă de bifare pentru fiecare dispozitiv de prindere al amplasării, o opțiune **Placed by** (**Model origin** sau **Bottom centre**) și un câmp **Note** opțional. **Insert from library** listează dispozitivele de prindere salvate, cu numărul de fațete și nota lor, și preia punctul de referință (X, Y, Z și trei rotiri) în care va fi pus dispozitivul de prindere în amplasare. Întrebările **Replace in the library** și **Delete from the library** se deschid peste fereastră: o ștergere modifică fișierul bibliotecii și nu poate fi anulată. Enter nu răspunde la niciuna dintre întrebări; faceți clic pe **Replace** sau pe **Delete**, iar Cancel sau Escape păstrează fereastra și închide doar întrebarea.

Plasați un dispozitiv de prindere de pe rândul său cu **Place…** (X, Y, Z și rotirea în jurul axei Z) sau cu **Locate part…**, care împerechează o față sau un vârf al piesei cu o față sau un vârf al dispozitivului de prindere (una până la trei relații de asamblare, de exemplu un fund, o falcă și un opritor). O poziționare care pune piesa sau semifabricatul în interiorul dispozitivului de prindere dă un avertisment care le numește pe ambele și indică un punct din apropierea suprapunerii. Este un avertisment, nu un refuz, deoarece o menghină este adesea desenată închisă pe o piesă la cotele nominale.

## Prinderea piesei la strunjire

Un platou cu bacuri este un accesoriu încorporat (vezi mai sus) sau un dispozitiv de prindere importat ori din bibliotecă. Lăsați **Fixed (does not turn with the part)** nebifat pentru un platou cu bacuri, care se rotește împreună cu piesa. Bifați-l pentru o păpușă mobilă sau pentru masa mașinii, care stă pe loc în timp ce o axă rotativă rotește piesa și care este verificată în sistemul de referință al mașinii.

O amplasare de strung sau de strunjire-frezare (cu scule antrenate) are și **Workholding max rpm** pe pagina Setups (**Apply rpm** / **Clear rpm**), turația maximă nominală a platoului cu bacuri sau a bucșei elastice. Aceasta se respectă astfel:

- Viteza de așchiere constantă (G96) este limitată la cea mai mică dintre turațiile maxime ale mașinii, sculei și prinderii piesei.
- O operație cu turație constantă (G97) care o depășește este refuzată la post-procesare, niciodată plafonată în tăcere: așchierea a fost planificată la acea turație, deci corectura vă revine.
- Rotirea piesei pe axa C (cu scule antrenate) este evaluată comparând viteza de rotație a axei C a mașinii cu limita.

MCP: `set_workholding_max_rpm`.

Corpul unei portscule de strung este evaluat și în raport cu prinderea piesei din amplasare: bacurile platoului cu bacuri, care se rotesc împreună cu piesa, și oțelul care stă pe loc, cum ar fi o păpușă mobilă sau o lunetă fixă. Când o a 4-a axă care rotește piesa în jurul lui X execută o divizare, post-procesorul verifică dacă piesa în rotație trece fără să atingă suprafața frontală pe care este fixată cu șuruburi axa rotativă și dispozitivele de prindere fixe de-a lungul acesteia. O lovire face ca post-procesarea să fie refuzată, iar mesajul indică numele, iar oțelul fix pe care verificarea spațiului de rotire nu îl poate citi este numit ca neevaluat.

## Router și plasmă

CamCraft nu are un model pentru masa mașinii cu vacuum sau cu lamele. Pentru o placă plană pe un router, [Lucrarea pe placă](@/guide/check-and-post/machines.md) declară placa, unde se află zeroul Z (fața de sus a plăcii sau placa de sacrificiu), adâncimea cu care tăierea străpunsă poate pătrunde în placa de sacrificiu și înălțimea de lucru sigură deasupra bridelor. Dispozitivele de prindere sunt oțel de evitat, deci un șurub sau o bridă se poate modela ca dispozitiv de prindere importat sau ca accesoriu, și nimic nu ține placa în locul dumneavoastră.

## A doua amplasare

**New setup** cu **Carry stock and WCS over** bifat copiază semifabricatul și work offset; repoziționați copia pentru a descrie noua strângere. O amplasare a cărei sursă de semifabricat este ceea ce a lăsat amplasarea anterioară își verifică dispozitivele de prindere față de acel corp preluat. O falcă de menghină sau o bridă aflată în interiorul materialului pe care amplasarea anterioară l-a lăsat în picioare este refuzată: dispozitivul de prindere al amplasării "stands inside the stock carried from" (se află în interiorul semifabricatului preluat din) amplasarea anterioară, deci mutați dispozitivul de prindere sau verificați din nou fixarea. Bacurile moi pentru op 2 sunt un accesoriu în a doua amplasare. Consultați [Amplasări](@/guide/set-up/setups.md).

## Refuzuri frecvente

| Ce ați făcut | Ce vedeți | Remediere |
|---|---|---|
| O sculă sau o portsculă ajunge la un dispozitiv de prindere | linia de problemă a verificării `<operation>: <hit>`, care numește mișcarea și oțelul lovit | mutați dispozitivul de prindere sau schimbați traiectoria sculei ori scula |
| Un dispozitiv de prindere nu poate fi evaluat (un caroiaj deschis) | dispozitivul de prindere este evaluat după caseta sa de încadrare, care greșește mai degrabă în sensul unei coliziuni | reparați caroiajul sau acceptați caseta |
| Ați plasat un dispozitiv de prindere în interiorul piesei sau al semifabricatului | avertisment: piesa "would sit inside the fixture" (ar sta în interiorul dispozitivului de prindere) sau semifabricatul "would sink into the fixture" (ar pătrunde în dispozitivul de prindere) | plasați-l din nou sau refaceți asamblarea |
| Un bac al platoului cu bacuri în interiorul semifabricatului unei amplasări preluate | dispozitivul de prindere "stands inside the stock carried from" (stă în interiorul semifabricatului preluat din) amplasarea anterioară | mutați dispozitivul de prindere |
| G97 peste turația nominală a platoului cu bacuri | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" | reduceți turația sculei sau declarați turația nominală reală a platoului cu bacuri |
| Rotirea pe axa C peste turația nominală sau nicio viteză a axei C declarată | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" sau "the machine states no C rate" | declarați turația nominală reală a platoului cu bacuri sau viteza axei C a mașinii |
| Ați modificat deschiderea unui dispozitiv de prindere importat | "is not a built-in vise (an imported fixture has a fixed shape)" (nu este o menghină încorporată (un dispozitiv de prindere importat are o formă fixă)) | modelați deschiderea pe care o veți folosi sau folosiți o menghină încorporată |
| O limită sub 1 rpm sau peste plafonul admis | "a workholding maximum must be at least 1 rpm" | introduceți o turație nominală reală |

## Omisă

Prelucrarea fălcilor moi și vârfurile păpușii mobile nu au un model propriu în CamCraft. O lungime în consolă mai mică decât adâncimea unei menghine apare doar ca lovire a falcii de către portsculă sau sculă, nu ca un mesaj separat.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
