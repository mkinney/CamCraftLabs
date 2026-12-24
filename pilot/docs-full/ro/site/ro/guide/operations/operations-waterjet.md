+++
title = "Tăiere cu jet de apă"
description = "Operația Waterjet Profile: lățimea tăieturii, sensul de așchiere, lead-urile, punțile de prindere, mașina cu jet de apă și post-procesorul de care are nevoie și refuzurile pe care le veți întâlni cel mai probabil."
weight = 7
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru **Profil cu jet de apă**, singurul tip de operație din grupul **Waterjet** al panglicii [operations](@/guide/operations/_index.md). Pentru file și pentru ce se selectează la un clic, consultați pagina respectivă; pentru ce înseamnă un refuz în general, consultați [Citirea unui refuz](@/guide/reference/refusals.md).

Lungimile sunt în mm (în inch într-un document în inch), avansurile în mm/min (in/min), timpii în secunde.

Albastrul arată deplasarea sculei în operație; portocaliul întrerupt arată apropierea și retragerea; griul arată piesa de prelucrat. Aceste scheme nu sunt trasee NC generate și nu sunt la scară.

## Mașina, scula și post-procesorul

**O mașină cu jet de apă.** Waterjet Profile are nevoie de o amplasare a cărei mașină este o mașină cu jet de apă (consultați [Mașini](@/guide/check-and-post/machines.md)).

**O duză.** Scula este o **Waterjet nozzle**, iar diametrul ei este lățimea tăieturii. Alt tip de sculă este refuzat ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width") (un profil cu jet de apă folosește o duză de jet de apă, nu altă sculă; diametrul ei este lățimea tăieturii).

**Un post-procesor pentru jet de apă.** Post-procesorul ISO generic pentru jet de apă abraziv (`waterjet-iso.cps`) deservește numai mașinile cu jet de apă. El deschide și închide jetul pentru fiecare contur și poate trimite arcele ca linii drepte pentru o comandă CNC fără G2/G3. Când un post-procesor fără funcțiile pentru jet întâlnește o secțiune de jet de apă, avertismentele post-procesorului îl numesc ("... does not define onJetOn / onJetOff - use a waterjet post") (nu definește onJetOn / onJetOff; folosiți un post-procesor pentru jet de apă).

## Profil cu jet de apă

{{ <icon name="op-waterjet-profile" /> }} ![Vedere de sus a cursei jetului de la un punct de perforare din deșeu, de-a lungul unui lead în arc și în jurul profilului exterior al tablei.](../../../operation-paths.svg#WaterjetProfile)

**Pentru:** decuparea pieselor din tablă plană: câte o tăietură străpunsă pentru fiecare contur, cu offset de tăietură spre partea de deșeu, lead-uri care încep în deșeu și găuri tăiate înaintea conturului care eliberează piesa.

**Selecții:** contururile închise și traseele deschise destinate tăieturii, în fila Geometry. Fără selecții, execută tăietura după silueta străpunsă a modelului.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Lățimea tăieturii | Duză: diametrul duzei |
| Geometrie | Compensare | În calculator (traseu cu offset); sau În comanda CNC (G41/G42) |
| Geometrie | Direcție | Exterior CW, găuri CCW; sau Inversat: exterior CCW, găuri CW |
| Geometrie | Partea pentru tronsonul deschis | Pe linia de centru |
| Geometrie | Trimite arcele ca linii | dezactivat (toleranță pentru linii 0.01 când este activat) |
| Înălțimi | Înălțime de lucru sigură (jet oprit) / Partea de sus a tablei / Partea de jos a tablei | din amplasare |
| Treceri | Susținere cu file | dezactivat |
| Apropiere / Îndepărtare | Forma mișcării lead | Arc |
| Apropiere / Îndepărtare | Lungimea de apropiere / Lungimea de îndepărtare | 3 / 2 |
| Avansuri | Avans de tăietură | 100 |
| Avansuri | Timp de perforare / Întârziere abraziv | 1 / 0 |

**Lățimea tăieturii (kerf).** Traseul este centrul jetului: fiecare mișcare de tăiere se află la jumătate din lățimea tăieturii față de piesă, pe partea de deșeu. Se face o singură tăietură străpunsă, la nivelul părții de sus a tablei; nu există trepte de adâncime.

**File.** **Hold with tabs** lasă întreruperi netăiate de **Tab width** care țin piesa în tablă. **Automatic tabs** așază un număr de file, sau câte o filă la fiecare pas de distanțare, uniform în jurul fiecărui contur exterior, departe de colțurile ascuțite. Cu o distanțare, nicio tăietură între două file nu este mai lungă decât distanțarea: dacă o filă trebuie mutată de pe un colț, CamCraft mai adaugă o filă. O poziție de filă ține conturul cel mai apropiat de X, Y ale sale. O suprascriere de contur dă conturului cel mai apropiat de punctul ei propriile file automate sau niciuna. **Suppress an automatic tab** (fila Passes) omite fila automată cea mai apropiată de un punct pe care îl indicați, în limita lățimii filei plus raza tăieturii; celelalte file își păstrează locurile. Un punct care nu indică nicio filă automată, sau două puncte care indică aceeași filă, sunt refuzate cu un mesaj care le numește. Comanda MCP `edit_operation` setează lista cu `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (fila Passes) mută prima filă automată a fiecărui contur cu această distanță de-a lungul tăieturii sale, de la mijlocul celei mai lungi muchii; celelalte o urmează, numărul rămâne același, iar offsetul se continuă circular în jurul conturului. 0 (valoarea implicită) așază filele unde erau dintotdeauna. Comanda MCP `edit_operation` îl setează cu `{"tabs": {"start_offset": 10}}`.

**Bucle de colț și supratăiere.** Ca la [profilul cu plasmă](@/guide/operations/operations-plasma.md), un colț exterior care întoarce tăietura cu un unghi declarat sau mai mare poate primi o buclă în triunghi sau în arc în deșeu, iar **supratăierea** continuă tăietura fiecărui contur închis dincolo de punctul său de pornire. Acestea se setează prin MCP (`corner_loops` și `overcut`), sunt refuzate cu compensarea **In control** și sunt evaluate față de piesă și de vecinele ei, ținând cont de lățimea tăieturii. O buclă fără loc este scurtată sau refuzată cu un mesaj care o numește.

**Lead-uri.** Perforarea se face în deșeu. Un lead care nu are loc lângă piesă este scurtat, iar o gaură strâmtă este perforată în centrul ei.

**Avansuri.** Indicați datele de așchiere pentru material și grosimea tablei conform rețetei duzei. Avansul și timpul de perforare implicite sunt doar un punct de pornire sigur.

**Refuzuri frecvente:** "waterjet profile: no contour to cut" (profil cu jet de apă: niciun contur pentru tăietură); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (profil cu jet de apă: partea de jos a tablei se află deasupra părții de sus); "the kerf width must be a positive number (it is ...)" (lățimea tăieturii trebuie să fie un număr pozitiv); "the cut feed must be a positive number (it is ...)" (avansul de așchiere trebuie să fie un număr pozitiv).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
