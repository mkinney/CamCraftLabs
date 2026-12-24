+++
title = "Avansuri și turații"
description = "Viteza de așchiere, sarcina pe dinte, angajarea și subțierea așchiei, precum și unde le stochează și le limitează CamCraft."
weight = 1
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Avansul și turația sunt cele două numere care decid dacă o așchiere este rapidă, curată și suportabilă pentru sculă: cât de repede se rotește scula și cât de repede se deplasează.

## Principiile

**Surface speed** este viteza cu care muchia așchietoare parcurge materialul la diametrul exterior al sculei. Depinde de materialul piesei și de materialul sculei, nu de dimensiunea sculei. **Sarcina pe dinte** (avans pe dinte, `fz`) este cantitatea de material pe care o preia fiecare canal elicoidal la o rotație. Dacă este prea mică, muchia freacă în loc să așchieze și apare uzura ei; dacă este prea mare, muchia este suprasolicitată.

Cele două formule care le transformă în setări ale mașinii:

- turația: `n = Vc x 1000 / (pi x D)`, cu `Vc` în m/min, `D` în mm și `n` în rpm (în unități în inch, `n = Vc x 12 / (pi x D)`, cu `Vc` în picioare pe minut și `D` în inch);
- avansul: `vf = fz x z x n`, unde `z` este numărul de canale elicoidale.

**Angajarea.** Angajarea radială (`ae`, pasul lateral) arată cât din diametru se află în așchiere pe lateral; angajarea axială (`ap`, adâncimea de așchiere) arată cât de adânc. O adâncime axială mare cu o angajare radială mică este modul obișnuit de a folosi toată lungimea canalului elicoidal.

**Subțierea așchiei.** Când angajarea radială este mai mică decât jumătate din diametru, fiecare canal elicoidal iese din așchiere înainte de a fi preluat o așchie de grosime completă. Așchia reală este mai subțire decât `fz`. Pentru o așchiere cu umăr perpendicular, raportul este `2 x sqrt(r - r^2)`, cu `r = ae / D`. Pentru a menține grosimea dorită a așchiei la pași laterali mici, măriți avansul programat cu inversul acestui raport. Compensarea are o limită: la pași laterali foarte mici, factorul crește necontrolat, de aceea este plafonat.

**Avansurile de pătrundere și de rampă.** La pătrundere, scula este încărcată axial, direcție în care o freză-deget este cea mai slabă și din care așchiile nu pot ieși, de aceea avansul de pătrundere este mult mai mic decât avansul de așchiere. O intrare în rampă sau în elice distribuie coborârea pe un traseu mai lung.

**Interpretarea așchierii.** Un sunet constant și uniform este corect. Un țiuit ascuțit sau vibrațiile arată că viteza sau angajarea frezei este greșită. Așchiile trebuie să iasă ca spirale curate, colorate uniform. Așchiile albastre sau închise la culoare la oțel ori așchiile topite și sudate la aluminiu înseamnă prea multă căldură pentru avansul folosit. Acestea sunt indicii pentru primele așchieri, nu valori numerice.

**O mașină mai puțin rigidă** are nevoie de o angajare mai mică a frezei și de un avans mai mic înainte de a avea nevoie de o viteză mai mică. De obicei, prima modificare este reducerea angajării radiale.

## Ce face CamCraft

În fila **Feeds** a unei operații:

- **Spindle speed** este afișată și poate fi editată ca rpm sau ca viteză de așchiere, prin diametrul sculei: m/min într-un document în milimetri, picioare de suprafață pe minut (SFM) într-unul în inci. Viteza este memorată la sculă.
- **Feed** și **Plunge feed** sunt valori separate ale operației.
- **Climb milling** este o casetă de bifare (vedeți [Strategia traseului sculei](@/guide/fundamentals/toolpath-strategy.md)).
- Grupul **Cutting data** conține materialul piesei de prelucrat din document, materialul muchiei sculei (HSS sau carbură) și numărul de canale elicoidale. Când toate trei sunt declarate, **Suggested** afișează o turație și un avans de pornire calculate cu formulele de mai sus. Nimic nu se schimbă până când faceți clic pe **Apply suggestion**, iar aplicarea este un singur pas care poate fi anulat.
- `camcraft-tools speeds` refuză un diametru de sculă care este zero, negativ, care nu este finit sau care depășește 1000 mm, precum și un diametru atât de mic încât turația sau avansul produce o depășire numerică. În acest caz nu afișează nicio valoare. Mesajul de refuz indică materialul sculei și diametrul. Comanda acceptă un diametru mai mare decât 0 și de cel mult 1000 mm. Funcția **Suggest feeds and speeds** din biblioteca de scule refuză și ea un diametru care nu este mai mare decât zero.
- Valorile sugestiei provin dintr-un mic tabel integrat de grupe de materiale ale piesei de prelucrat, care include metale, materiale plastice și materiale pe bază de lemn pentru router, cu valori de pornire prudente. Ele sunt un punct de pornire, nu o limită. Sugestia respectă limita arborelui principal al mașinii din amplasare. Dacă nu este montată nicio mașină, respectă limita din fișierul de mașină implicit, adică cel față de care post-procesorul verifică amplasarea, astfel încât turația sugerată trece de post-procesare. Notele precizează atunci acest lucru ("no machine is mounted on this setup: the post checks it against the default machine file") (nicio mașină nu este montată în această amplasare: post-procesorul o verifică față de fișierul de mașină implicit). Tabelul nu acoperă toate tipurile de scule: când nu poate face o sugestie, spune acest lucru și numește tipul de sculă.
- Compensarea subțierii așchiei se aplică numai acolo unde operația declară o sarcină de angajare optimă. Degroșarea adaptivă o declară.
- Sculele de strung pot declara o viteză de așchiere constantă și un avans pe rotație; post-procesorul scrie atunci viteza de așchiere constantă cu o limitare la turația maximă.

**Limite impuse de CamCraft.** Sugestia este limitată la intervalul de turații al arborelui principal și la avansul maxim declarate pentru mașina montată, iar fiecare limitare este numită în sugestie. Separat, verificarea programului refuză post-procesarea unei operații a cărei sculă se rotește peste sau sub turația declarată a mașinii, precum și a uneia a cărei putere estimată la arborele principal depășește puterea declarată a mașinii (numai când mașina, materialul, canalele elicoidale și angajarea frezei sunt toate declarate; CamCraft nu afirmă nimic pe baza unei valori nedeclarate).

O amplasare care rotește piesa de prelucrat poate declara și o **limită de turație pentru prinderea piesei** (valoarea admisă a platoului cu bacuri sau a bucșei elastice). La viteză de așchiere constantă, turația maximă devine cea mai mică dintre limitele mașinii, sculei și prinderii piesei. La turație constantă, o operație care depășește această limită este refuzată, iar mesajul o numește; turația nu este plafonată, deoarece așchierea a fost planificată la acea viteză. Aceasta include strunjirea cu piesa în arborele principal pe o mașină de frezat, care cere valoarea admisă a bucșei elastice. Frezarea obișnuită nu rotește piesa de prelucrat. Vedeți [Amplasări](@/guide/set-up/setups.md) și [Prinderea piesei](@/guide/set-up/workholding.md).

CamCraft nu măsoară sunetul sau culoarea așchiilor și nu modelează rigiditatea mașinii. La prima așchiere aflați dacă valorile sunt potrivite.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
