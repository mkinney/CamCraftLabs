+++
title = "Rigiditate, vibrații și încovoiere"
description = "De ce sculele lungi, pereții subțiri și prinderile slabe duc la o așchiere proastă și ce trebuie schimbat."
weight = 4
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Principiile

**Raportul dintre lungimea și diametrul sculei.** O sculă se încovoaie ca o grindă în consolă: săgeata crește cu cubul lungimii în consolă și scade cu puterea a patra a diametrului. Peste o lungime în consolă de aproximativ patru ori diametrul, o sculă necesită așchieri mai ușoare, iar peste circa șase ori necesită așchieri mult mai ușoare. O sculă încovoiată așchiază un perete conic, lăsând piesa mai lată la bază decât sus.

**Pereți și funduri subțiri.** Un perete subțire se îndoaie elastic în fața sculei, revine și este așchiat din nou, ceea ce provoacă vibrații, precizie dimensională slabă și o suprafață rugoasă. Un fund subțire face același lucru sub sarcină axială.

**Lăsați semifabricat pentru rigiditate și finisați-l la urmă.** Faceți degroșarea cât timp piesa este încă un bloc gros și rigid. Lăsați un adaos de prelucrare pentru finisare și așchiați elementele subțiri la cotă într-o ultimă trecere ușoară, ideal în mai multe treceri puțin adânci, astfel încât peretele să fie susținut de materialul neașchiat de sub sculă.

**Deplasarea piesei.** Așchierea eliberează tensiunile din material, iar strângerea poate deforma o piesă subțire. Degroșarea ambelor fețe înainte de finisarea oricăreia dintre ele, precum și slăbirea și strângerea ușoară din nou înaintea unei treceri de finisare, sunt metode obișnuite de a o lăsa să se stabilizeze.

**Când apar vibrații.** Vibrația de așchiere (chatter) este o vibrație autoexcitată: un ton regulat și o suprafață ondulată. Schimbați câte un singur lucru: reduceți angajarea radială a frezei, scurtați lungimea în consolă, verificați prinderea piesei, apoi modificați puțin turația în sus sau în jos (turația care evită o rezonanță se găsește prin încercări). Un avans mai mic la aceeași turație înrăutățește de obicei situația, deoarece așchia devine prea subțire.

## Ce face CamCraft

- **Stock to leave** din fila Passes este adaosul de prelucrare pentru finisare: degroșarea se oprește la această distanță de model, iar o operație ulterioară îl finisează. Puneți finisarea la final; consultați [Ordinea operațiilor](@/guide/check-and-post/order-of-operations.md).
- **Punțile de susținere de pe contur** (numărul, lățimea și înălțimea punților) țin o piesă profilată atașată de semifabricat în timp ce conturul ei este așchiat.
- **Pasul lateral, adâncimea de așchiere și angajarea frezei** se stabilesc pentru fiecare operație, deci o trecere de finisare ușoară pe un perete subțire este o operație separată, cu setări proprii.
- **Portsculele și lungimea în consolă** sunt memorate la sculă, iar coliziunile cu ele sunt verificate ([Alegerea sculei](@/guide/fundamentals/tool-selection.md)).
- **Workholding** și dispozitivele de prindere aparțin amplasării, iar coliziunile cu dispozitivele de prindere sunt verificate; consultați [Prinderea piesei](@/guide/set-up/workholding.md).

CamCraft nu modelează încovoierea sculei, deformarea elastică a piesei sau vibrațiile. Nu vă poate avertiza că un perete este prea subțire sau că o sculă este prea lungă pentru o așchiere. Această apreciere și verificarea primei așchieri vă revin dumneavoastră.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
