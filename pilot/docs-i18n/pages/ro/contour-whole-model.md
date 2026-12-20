> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația reală, mergeți la <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour pe un model întreg

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă se deosebește de pagina în engleză, pagina în engleză este cea corectă.

Un **2D Contour** fără fețe sau muchii alese execută așchiere în jurul piesei întregi. Când piesa crește spre exterior sub Top Z (un umăr, o treaptă, o teșitură), conturul urmează fiecare contur exterior mai jos și mai larg până la Bottom Z.

## Un nou contur coboară din Top Z

Conturul nu cunoaște conturul semifabricatului. Ia materialul din afara piesei pentru a se ridica până la Top Z, sau până în fața superioară a semifabricatului când semifabricatul stă deasupra lui Top Z. Un contur care ajunge în afara fiecărei treceri de așchiere tăiate înainte de el se taie din Top Z în jos, câte o adâncime de așchiere pe dată. Prima trecere a noului contur nu este niciodată îngropată la nivelul unde apare acel contur.

## Banda subțire a unei teșituri lente

Un contur care ajunge la mai puțin de 0.05 mm în afara trecerilor tăiate înainte de el nu coboară treaptă din Top Z. El se taie doar la nivelul lui propriu. Trecerea aceea execută și tăietura benzii subțiri din afara trecerilor anterioare, înălțimea completă de la Top Z în jos până la trecere, într-o singură tăietură.

Acest lucru se întâmplă la o teșitură lentă sau un ușor unghi de înclinare: fiecare bandă de adâncime crește atunci cu mai puțin de 0.05 mm. Un caz măsurat: o teșitură rotundă care crește cu 0.02 mm pentru fiecare mm de adâncime, cu o adâncime de așchiere de 2 mm, lasă benzi de 0.04 mm lățime. Ultima bandă execută tăietura benzii ei de 20 mm înălțime, de la Top Z în jos până la Bottom Z.

Angajarea radială a unei astfel de tăieri este sub 0.05 mm, ca pe o trecere ușoară de finisare, dar pe toată lungimea canalului elicoidal care este în așchiere. Dacă scula ta sau materialul nu o pot suporta, folosește o adâncime de așchiere mai mică sau taie teșitura cu operația ei proprie.

## Notele pe care le dă conturul

- "conturul se schimbă între Z a și Z b dar nu are niciun nivel de fund acolo": un perete între două benzi de adâncime nu are niciun nivel unde scula poate sta la distanță de piesă. Acel perete nu primește nicio tăietură. Folosește o adâncime de așchiere mai mică.
- "inelul de la (x, y) nu are niciun nivel de fund între Z a și Z b": la fel pentru un contur al unei benzi care execută tăieturi în alte contururi.
- "semifabricatul rămâne aproape de (x, y) între baleierile a două contururi": conturul nu curăță semifabricatul între trecerile din jurul a două contururi.
- "niveluri de mai jos omise": un contur se termină pe material solid de piesă, iar nicio bandă ulterioară nu taie nivelurile de sub el. Unde piesa nu poate fi secționată, conturul se oprește acolo pe nume în schimb. Un alezaj care se îngustează mai jos nu dă o astfel de notă: tăietura alezajului mai îngust se face în banda următoare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
