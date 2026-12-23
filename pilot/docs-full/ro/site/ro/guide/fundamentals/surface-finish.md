+++
title = "Finisarea suprafeței și toleranța"
description = "Pasul lateral și înălțimea crestei, adaosul de prelucrare pentru finisare, setările de toleranță și menținerea cotelor între așezări."
weight = 6
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Principiile

**Înălțimea crestei.** O sculă sferică sau cu vârf rotunjit care avansează lateral pe o suprafață curbă lasă o creastă între treceri. Pentru o sculă sferică de rază `R` și un pas lateral `s`, înălțimea crestei este `h = R - sqrt(R^2 - (s/2)^2)`, aproximativ `s^2 / (8R)`. Pentru a obține o înălțime dorită, pasul lateral este de aproximativ `sqrt(8 R h)`. Înjumătățirea pasului lateral reduce creasta la un sfert, cu prețul unui timp de așchiere dublu. Pe un fund plan, cu o freză-deget plată, pasul lateral nu lasă creastă, dar trecerile trebuie totuși să se suprapună.

**Adaosul de prelucrare pentru finisare.** Lăsați un strat mic și uniform pentru trecerea de finisare și așchiați-l cu o sarcină ușoară și constantă. Dacă este prea puțin, scula de finisare freacă pe suprafața neuniformă rămasă de la degroșare; dacă este prea mult, scula se încovoaie.

**Toleranța modelului față de cea a traiectoriei sculei.** Modelul are toleranțe dimensionale (ceea ce permite desenul de execuție). Traiectoria sculei are o toleranță proprie: eroarea maximă rezultată din aproximarea curbelor prin mișcări scurte. Păstrați toleranța traiectoriei mult în interiorul toleranței piesei, de exemplu o fracțiune din aceasta. O valoare mai strânsă produce programe mai mari și o mișcare mai lentă pe mașină.

**Menținerea toleranței între așezări.** Fiecare nouă strângere adaugă o eroare de poziție. Elementele care trebuie să păstreze o relație strânsă între ele este cel mai bine să fie așchiate în aceeași așezare sau poziționate față de un punct de referință comun, cum ar fi un alezaj sau o față prelucrată.

## Ce face CamCraft

- **Cusp height** (înălțimea crestei) este o setare a operațiilor de frezare. La tipurile de finisare 3D, aceasta este bugetul de finisare: liniile și nivelurile sunt distanțate pe baza ei, astfel încât creasta are aproximativ înălțimea setată (puțin mai mult la o valoare mare a înălțimii crestei). Unde pasul lateral este **Auto**, CamCraft îl calculează din înălțimea crestei și din sculă, după legea crestei; un pas lateral specificat are prioritate.
- Toleranța **Chord tolerance** este disponibilă la modelele de finisare 3D care oferă linii și arce ajustate. Ea limitează eroarea de coardă atunci când aceste mișcări urmăresc modelul. **Auto** folosește un sfert din înălțimea crestei. Aceasta reglează aproximarea curbelor, separat de înălțimea crestei dintre treceri.
- **Verificarea crestelor** la finisarea 3D raportează o creastă care iese în afara toleranței. Aceasta este afișată și numită în cadrul operației, dar este o observație de calitate și nu blochează niciodată post-procesarea (nu este nici pătrundere nedorită în piesă, nici coliziune).
- **Stock to leave** este adaosul de prelucrare pentru finisare.
- **Setups** preiau semifabricatul și work offset de la o prindere la alta (**Carry stock and WCS over**), iar o prindere ulterioară poate vedea materialul lăsat de una anterioară. Consultați [Prinderi](@/guide/set-up/setups.md).

CamCraft nu citește toleranțele din model și nu verifică o dimensiune programată față de un desen de execuție. Programul este un traseu către geometria modelului; dacă piesa corespunde desenului de execuție se stabilește prin măsurare. Precizia prinderii de la o strângere la alta ține de prinderea piesei și de stabilirea punctului zero prin atingere (touch-off), pe care le faceți dumneavoastră; CamCraft nu o poate verifica.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
