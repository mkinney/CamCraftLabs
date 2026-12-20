> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația reală, mergeți la <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Folosirea unui fișier STEP de dispozitiv de prindere sau menghină de la un furnizor

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă se deosebește de pagina în engleză, pagina în engleză este cea corectă.

Furnizorii de plăci de prindere, plăci de bază și de menghină modulară publică modele STEP ale echipamentelor lor. Această pagină arată cum să aduceți una în CamCraft ca dispozitiv de prindere, cum să o rotiți în orientarea corectă, cum să o plasați pe mașină și cum să o salvați în biblioteca de dispozitive de prindere. Etichetele de mai jos sunt cele pe care le arată aplicația.

## 1. Deschideți modelul: unități și scară

1. Alegeți **File > Model** (Ctrl+O) și selectați fișierul `.step` (sau `.stp`).
2. Un fișier STEP care declară inci este citit în inci și afișat în milimetri. Verificați o cotă cunoscută față de desenul tehnic al furnizorului (de exemplu, lungimea totală a unei plăci). Dacă diferă cu un factor de 25.4, unitatea fișierului nu este cea pe care o spune desenul; cereți furnizorului un model metric sau corectat înainte de a continua.
3. **Setup > Stock** are o opțiune **Units**, **Millimeters** sau **Inches**. Schimbă doar modul în care numerele sunt afișate și introduse. Modelul însuși este salvat întotdeauna în milimetri.
4. Un ansamblu STEP care mută, rotește sau repetă o piesă prin copiile ei este refuzat, iar mesajul numește corpul. CamCraft nu aplică încă plasările ansamblului (#6707). Înainte de #6707, o astfel de piesă venea în locul greșit, sau venea o singură copie. Cerați furnizorului modelul ca o singură piesă sau exportați-l dintr-un program CAD ca o singură piesă, fără structura de ansamblu.

## 2. Orientați-l ca să stea pe masa mașinii

Modelul trebuie să stea cu fața de montare în jos, pe masa mașinii.

1. Selectați modelul importat în arborele browserului pentru a deschide pagina lui **Model**. Butoanele **Turn X+ / X- / Y+ / Y- / Z+ / Z-** rotesc modelul cu un sfert de tură în jurul axelor globale și se aplică imediat.
2. Pentru orice alt unghi, introduceți **Tilt about X (roll)**, **Tilt about Y (pitch)** și **Turn about Z (yaw)** în grade (și **X**, **Y**, **Z** pentru a-l muta), apoi apăsați **Apply**. Fiecare schimbare este un singur pas de anulare. (Rotirea și controlurile **Align WCS (3-2-1)** de la **Setup > Origin** mută sistemul de coordonate de lucru al amplasării, nu modelul. Nu le folosiți ca să ridicați în picioare un dispozitiv de prindere.)
3. Priviți modelul de sus înainte de a continua: piesa trebuie să stea așa cum va sta pe mașină.

## 3. Marcați-l ca dispozitiv de prindere

1. În arborele browserului, deschideți meniul modelului și alegeți **Use as fixture** (sau **Stop using as fixture** pentru a anula).
2. Un dispozitiv de prindere este verificat pentru coliziuni cu traseele sculei. El nu este prelucrat: CamCraft refuză o operație a cărei sursă este un dispozitiv de prindere.
3. Pentru a adăuga direct un dispozitiv de prindere dintr-un fișier, deschideți nodul **Fixtures** al amplasării și alegeți **Import fixture…**.

## 4. Plasați-l pe mașină

1. Deschideți **Setup > Setups**, găsiți dispozitivul de prindere în secțiunea **Fixtures** și alegeți **Locate part…** pe rândul lui.
2. Alegeți una până la trei cuplări: o față sau un vârf al unei piese, apoi fața sau vârful dispozitivului de prindere pe care se așază. Cuplări tipice sunt un fund, un bac fix și un opritor (trei puncte, 3-2-1).
3. Setați o compensare în milimetri sau o rotație în grade, dacă e nevoie, apoi alegeți **Apply locate**. CamCraft refuză o plasare care pune piesa în interiorul dispozitivului de prindere și spune de ce.
4. Aceeași plasare poate fi începută din rândul **Locate in fixture** al piesei, pe pagina modelului.

## 5. Salvați-l în bibliotecă și refolosiți-l

1. Pe nodul **Fixtures** al amplasării, alegeți **Save fixture to library…**. CamCraft întreabă înainte să înlocuiască o intrare cu același nume.
2. Într-o altă amplasare sau document, deschideți nodul **Fixtures** și alegeți **Insert from library…**, apoi selectați intrarea.

## 6. Limite de știut

- **Deschidere fixă a bacurilor.** Un model de menghină de la un furnizor are o singură deschidere de bac. Modelați-l la deschiderea pe care o veți folosi, sau folosiți o menghină parametrică încorporată (livrată în PR #802, #788).
- **Grilă de găuri a plăcii de prindere.** Plăcile de prindere încorporate plasează dispozitivele de prindere pe o grilă de găuri dintr-un singur pas (livrate în PR #823, #819). Folosiți **Locate part…** pentru a plasa un dispozitiv de prindere care nu se află pe o grilă de placă.
- **Verificați clearance-urile.** Modelul nu este mai precis decât fișierul furnizorului. Verificați clearance-ul față de hardware-ul real înainte de prima tăietură.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
