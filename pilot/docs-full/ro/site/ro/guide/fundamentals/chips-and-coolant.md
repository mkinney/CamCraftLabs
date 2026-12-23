+++
title = "Evacuarea așchiilor și lichidul de răcire"
description = "Scoaterea așchiilor din tăieturile adânci și setările pentru lichidul de răcire pe care le scrie CamCraft."
weight = 5
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Principiile

**Așchiile trebuie să iasă din zona de așchiere.** O așchie care rămâne într-un buzunar adânc sau într-un canal este așchiată din nou. Aceasta încălzește muchia, zgârie suprafața și poate bloca scula. Riscul crește cu adâncimea, la canalele înguste (unde așchiile nu au unde să se ducă) și la materialele lipicioase.

**Buzunare și canale adânci.** Așchiați în trepte de adâncime limitată, nu pe toată lungimea canalului elicoidal. Într-un canal, așchiile pot ieși numai prin canalul elicoidal, așa că folosiți o așchiere mai ușoară, o adâncime de așchiere mai mică sau o sculă cu mai puține canale elicoidale.

**Găurire în trepte.** Într-o gaură adâncă, burghiul face o retragere parțială sau completă între trepte, astfel încât așchiile să fie evacuate și lichidul de răcire să poată ajunge la vârf. O gaură cu adâncimea mai mare de câteva diametre are de obicei nevoie de aceasta.

**Aer, ceață sau jet abundent.** Lichidul de răcire în jet abundent răcește și spală așchiile și este potrivit pentru oțel și pentru tăieturi adânci. Ceața este mai ușoară. Un jet de aer îndepărtează așchiile și evită șocul termic pe care răcirea intermitentă cu lichid îl provoacă carburii, fiind o alegere frecventă pentru aluminiu și materiale plastice. Lichidul de răcire prin sculă ajunge la vârf într-o gaură adâncă.

## Ce face CamCraft

- **Găurire în trepte.** La operația cu burghiul, **Cycle** oferă **Peck** pentru fragmentarea așchiilor și **Deep peck (full retract)** pentru retragerea completă între trepte, alături de ciclurile de găurire, filetare și alezare. **Peck depth** stabilește incrementul. **Dwell at bottom** se aplică ciclurilor care îl acceptă.
- **Stepdown** limitează adâncimea pe fiecare nivel în buzunare și canale.
- **Coolant** se alege pentru fiecare operație: **Off**, **Flood**, **Mist**, **Air** sau **Through tool**. Post-procesorul activează codul propriu al mașinii pentru operație. **Air** este un jet de aer care îndepărtează așchiile fără fluid. O opțiune pentru care mașina nu declară niciun cod, cum ar fi aerul pe o mașină al cărei fișier nu conține o înregistrare pentru aer sau lichidul de răcire prin sculă pe o mașină care nu îl are, blochează post-procesorul, cu un mesaj care numește opțiunea, în loc să fie scrisă ca presupunere. Modurile de răcire sunt declarate de fișierul mașinii; consultați [Tipuri de mașini](@/guide/check-and-post/machines.md). La o mașină al cărei singur mediu de răcire este aerul, operațiile noi pornesc cu **Air**.
- **Valoarea implicită vine de la mașină.** O operație nouă pornește cu lichidul de răcire pe care fișierul mașinii îl declară ca implicit. La routerele Grbl, grblHAL, TinyG și Sienci AltMill, operațiile noi pornesc cu **Off**: majoritatea routerelor de hobby nu au răcire în jet abundent, iar pinul lor M8 este adesea necablat sau acționează altceva. Flood și Mist rămân disponibile pentru un router care le are. Cu un fișier de mașină care nu declară nicio valoare implicită, operațiile noi pornesc cu **Flood** sau, dacă fișierul nu declară Flood, cu primul său lichid de răcire. O operație își păstrează lichidul de răcire memorat, astfel încât un document existent este post-procesat ca înainte.
- **Un document își păstrează propria copie a mașinii.** La un document salvat înainte să existe această valoare implicită, operațiile noi pornesc în continuare cu **Flood**. Alegeți din nou mașina în selectorul de mașini pentru a prelua valoarea ei implicită.

CamCraft nu modelează așchiile, deci nu vă poate spune că un canal se va înfunda cu ele. Urmăriți prima așchiere.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
