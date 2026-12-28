> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Utilizarea unui STEP pentru dispozitiv de prindere sau menghină de la furnizor

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Furnizorii de plăci de prindere, plăci de bază și menghine modulare publică modele STEP ale echipamentelor lor. Această pagină arată cum să aduceți un astfel de model în CamCraft ca dispozitiv de prindere, să îl rotiți în orientarea corectă, să îl poziționați pe mașină și să îl salvați în biblioteca de dispozitive de prindere. Etichetele de mai jos sunt cele afișate de aplicație.

## 1. Deschiderea modelului: unități și scară

1. Alegeți **File > Model** (Ctrl+O) și selectați fișierul `.step` (sau `.stp`).
2. Un fișier STEP care declară țoli este citit în țoli și afișat în milimetri. Verificați o cotă cunoscută față de desenul tehnic al furnizorului (de exemplu, lungimea totală a unei plăci). Dacă diferă de 25.4 ori, unitatea fișierului nu este cea menționată în desenul tehnic; cereți furnizorului un model metric sau corectat înainte de a continua.
3. Pagina **Post** a amplasării are opțiunea **Program units**, **Millimeters** sau **Inches**. Aceasta modifică modul în care numerele sunt afișate și introduse, precum și unitatea programului post-procesat. Modelul în sine este stocat întotdeauna în milimetri.
4. Un ansamblu STEP care mută, rotește sau repetă o piesă prin instanțele sale este refuzat, iar mesajul indică corpul. CamCraft nu aplică încă poziționările din ansamblu (#6707). Înainte de #6707, o astfel de piesă ajungea într-un loc greșit sau apărea într-un singur exemplar. Cereți furnizorului modelul ca o singură piesă sau exportați-l dintr-un program CAD ca o singură piesă fără structura de ansamblu.

## 2. Orientarea modelului pentru a sta pe masa mașinii

Modelul trebuie să stea cu fața suprafeței de montare în jos, pe masa mașinii.

1. Selectați modelul importat în arborele navigatorului pentru a-i deschide pagina **Model**. Butoanele **Turn X+ / X- / Y+ / Y- / Z+ / Z-** rotesc modelul cu un sfert de rotație în jurul axelor globale și se aplică imediat.
2. Pentru orice alt unghi, introduceți **Tilt about X (roll)**, **Tilt about Y (pitch)** și **Turn about Z (yaw)** în grade (și **X**, **Y**, **Z** pentru a-l muta), apoi apăsați **Apply**. Fiecare modificare reprezintă un pas de anulare. (Elementele de control pentru rotire și **Align WCS (3-2-1)** din **Setup > Origin** mută sistemul de coordonate de lucru al amplasării, nu modelul. Nu le folosiți pentru a aduce un dispozitiv de prindere în poziție verticală.)
3. Priviți modelul de sus înainte de a continua: piesa trebuie să stea așa cum va fi așezată pe mașină.

## 3. Marcarea ca dispozitiv de prindere

1. În arborele navigatorului, deschideți meniul modelului și alegeți **Use as fixture** (sau **Stop using as fixture** pentru a anula).
2. Un dispozitiv de prindere este verificat pentru coliziuni cu traiectoriile sculei. Acesta nu este prelucrat: CamCraft refuză o operație a cărei sursă este un dispozitiv de prindere.
3. Pentru a adăuga un dispozitiv de prindere direct dintr-un fișier, deschideți nodul **Fixtures** al amplasării și alegeți **Import fixture…**.

## 4. Poziționarea pe mașină

1. Deschideți **Setup > Setups**, găsiți dispozitivul de prindere în secțiunea **Fixtures** și alegeți **Locate part…** pe rândul său.
2. Alegeți de la una la trei asocieri: o față a suprafeței piesei sau un vârf, apoi fața suprafeței dispozitivului de prindere sau vârful pe care se așază. Asocierile tipice sunt un fund, o falcă fixă și un opritor (trei puncte, 3-2-1).
3. Setați un offset în milimetri sau o rotire în grade, dacă este necesar, apoi alegeți **Apply locate**. CamCraft refuză o poziționare care pune piesa în interiorul dispozitivului de prindere și indică motivul.
4. Aceeași poziționare poate fi pornită din rândul **Locate in fixture** al piesei, pe pagina modelului.

## 5. Salvarea în bibliotecă și reutilizarea

1. Pe nodul **Fixtures** al amplasării, alegeți **Save fixture to library…**. CamCraft întreabă înainte de a înlocui o înregistrare cu același nume.
2. Într-o altă amplasare sau într-un alt document, deschideți nodul **Fixtures** și alegeți **Insert from library…**, apoi selectați înregistrarea.

## 6. Limite de știut

- **Deschidere fixă a fălcilor.** Un model de menghină de la un furnizor are o singură deschidere a fălcilor. Modelați-l la deschiderea pe care o veți folosi sau utilizați menghinele parametrice integrate (livrate în PR #802, #788).
- **Grilă de găuri a plăcii de prindere.** Plăcile de prindere integrate poziționează dispozitivele de prindere pe o grilă de găuri într-un singur pas (livrate în PR #823, #819). Folosiți **Locate part…** pentru a poziționa un dispozitiv de prindere care nu se află pe grila unei plăci.
- **Verificați distanțele de siguranță.** Modelul nu este mai precis decât fișierul furnizorului. Verificați distanța de siguranță față de echipamentul real înainte de prima așchiere.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
