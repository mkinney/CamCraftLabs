> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour pe un model întreg

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Un **2D Contour** fără nicio față a suprafeței sau muchie selectată prelucrează prin așchiere în jurul întregii piese. Când piesa se mărește spre exterior sub Top Z (un umăr, o treaptă, o teșitură), conturul urmărește fiecare contur inferior, mai larg, până la Bottom Z.

## Un contur nou coboară în trepte de la Top Z

Conturul nu cunoaște conturul semifabricatului. Acesta presupune că materialul din exteriorul piesei ajunge până la Top Z sau până la partea superioară a semifabricatului atunci când semifabricatul depășește Top Z. Un contur care se extinde în afara fiecărei treceri prelucrate prin așchiere înaintea sa este prelucrat prin așchiere de la Top Z în jos, câte o adâncime de așchiere pe rând. Prima trecere a noului contur nu este niciodată îngropată la nivelul unde apare acel contur.

## Fâșia subțire a unei teșituri line

Un contur care se extinde cu mai puțin de 0.05 mm în afara trecerilor prelucrate prin așchiere înaintea sa nu este coborât în trepte de la Top Z. Este prelucrat prin așchiere doar la propriul său nivel. Acea trecere prelucrează prin așchiere și fâșia subțire din afara trecerilor anterioare, pe întreaga înălțime de la Top Z până la trecere, dintr-o singură așchiere.

Acest lucru se întâmplă la o teșitură lină sau la un ușor unghi de înclinare: fiecare bandă de adâncime crește atunci cu mai puțin de 0.05 mm. Un caz măsurat: o teșitură circulară care crește cu 0.02 mm pentru fiecare mm de adâncime, cu o adâncime de așchiere de 2 mm, lasă fâșii late de 0.04 mm. Ultima bandă prelucrează prin așchiere fâșia sa înaltă de 20 mm, de la Top Z până la Bottom Z.

Angajarea radială a unei astfel de așchieri este sub 0.05 mm, ca la o trecere ușoară de finisare, dar pe întreaga lungime a canalelor elicoidale aflată în așchiere. Dacă scula dumneavoastră sau materialul nu poate suporta acest lucru, folosiți o adâncime de așchiere mai mică sau prelucrați prin așchiere teșitura cu propria sa operație.

## Note pe care le oferă conturul

- "the outline changes between Z a and Z b but has no floor level there" (conturul se modifică între Z a și Z b, dar nu are nivel de fund acolo): un perete între două benzi de adâncime nu are niciun nivel unde scula să poată sta ferită de piesă. Acel perete nu este prelucrat prin așchiere. Folosiți o adâncime de așchiere mai mică.
- "the ring at (x, y) has no floor level between Z a and Z b" (inelul de la (x, y) nu are nivel de fund între Z a și Z b): același lucru pentru un contur al unei benzi care prelucrează prin așchiere alte contururi.
- "stock stays near (x, y) between the sweeps of two outlines" (semifabricatul rămâne lângă (x, y) între baleierile a două contururi): conturul nu degajează semifabricatul între trecerile din jurul a două contururi.
- "levels below skipped" (nivelurile de dedesubt au fost omise): un contur se termină pe material solid al piesei și nicio bandă ulterioară nu prelucrează prin așchiere nivelurile de dedesubt. Acolo unde piesa nu poate fi secționată, conturul se oprește în schimb acolo, cu o notă care spune acest lucru. Un alezaj care se îngustează dedesubt nu dă o astfel de notă: alezajul mai îngust este prelucrat prin așchiere în banda următoare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
