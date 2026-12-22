> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testarea post-procesorului Brother HS-70A

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Post-procesorul `brother-hs-wire.cps` ("Brother HS Wire EDM") și fișierul de mașină `brother-hs70a.mch` ("Brother HS-70A") sunt scrise pe baza manualelor Brother, nu după un sistem de control aflat în funcțiune (#7518). Nimeni nu a rulat încă codul generat de acestea pe un HS-70A. Această pagină îi explică primului tester cum să verifice programul în siguranță, pas cu pas, și ce să raporteze.

Sursele și pagina fiecărui fapt se află în `docs/decisions/7518-brother-hs-wire-post.md`.

## Ce scrie post-procesorul

Un poanson pătrat de 20 x 20 mm, post-procesat cu opțiunile implicite, este acest program (fișierul de referință `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

Offsetul de 0.165 mm reprezintă regimul de așchiere exemplu (sârmă de 0.25 mm, interstițiu de 0.04 mm).

- `G92 X Y` spune „sârma se află în acest punct acum”. Așezați sârma acolo înainte de pornirea ciclului (deplasare manuală, detectare de muchie sau centrare în gaură, sârma verticală), așa cum descrie manualul de operare al HS-70A pentru punctul de pornire a prelucrării.
- Programul se oprește (`M00`) pentru a vă permite să înfilați sârma și să încărcați regimul de așchiere, și din nou pentru a vă permite să tăiați sârma și să scoateți miezul decupat.
- Fără cuvânt `F`: regimul de așchiere stabilește viteza de tăiere.
- Fără `G41` / `G42`: offsetul sârmei (raza sârmei plus interstițiul de scânteie) este deja în traseu. Setați offsetul comenzii CNC la zero sau nu apelați niciun registru de offset.
- Arcele sunt `G2` / `G3` cu `I J` măsurat de la începutul arcului.

## Înainte de primul test

1. Deschideți editorul de mașină pentru „Brother HS-70A”. Introduceți cursele pe axele X, Y, U și V ale mașinii dumneavoastră. Manualele nu le indică, așa că fișierul nu are niciuna.
2. Înlocuiți regimurile de așchiere exemplu `1` și `2`: setați diametrul sârmei și interstițiul de scânteie ale regimului de așchiere pe care îl veți încărca pe comanda CNC. Offsetul traseului este jumătate din diametrul sârmei plus interstițiul. Cu numerele exemplu, dimensiunea piesei este greșită.
3. Generați cu post-procesorul un poanson pătrat de 20 x 20 mm (Wire Contour / Contur cu sârmă, latură Punch, punct de pornire la 10 mm în afara pătratului) pe o placă plană de deșeu cu grosimea de aproximativ 10 mm.

## Pasul 1 - verificați programul pe ecranul comenzii CNC (fără mișcare)

1. Încărcați fișierul în comanda CNC (vedeți întrebările de mai jos pentru modul de lucru). Cheia de protecție a datelor trebuie să fie pe OFF pentru a încărca sau edita un program.
2. Citiți programul pe ecranul PROGRAM. Urmăriți eventualele alarme când comanda CNC îl citește. Notați numărul și textul fiecărei alarme.
3. Activați blocarea mașinii ([M.LCK]) și rulați programul în modul MEM. Axele nu se mișcă. Verificați pe ecranul grafic sau de poziție că:
   - traseul este un pătrat de 20 x 20, nu de 20 x 20 µm și nu de 1000 de ori prea mare (întrebarea privind punctul zecimal);
   - punctul de pornire este acolo unde indică comentariul din program;
   - programul se oprește la fiecare `M00`;
   - rularea se încheie la `M02` fără nicio alarmă.
4. Dezactivați blocarea mașinii.

## Pasul 2 - rulare în gol fără sârmă înfilată

1. Ridicați Z astfel încât duza superioară să fie mult deasupra plăcii.
2. Nu înfilați sârma. Mențineți alimentarea de prelucrare ([ELEC]) și apa oprite.
3. Poziționați ghidajele sârmei pe punctul de pornire.
4. Rulați programul în modul MEM cu un avans lent (modul de rulare în gol sau cea mai mică viteză pentru masa mașinii). La fiecare `M00`, apăsați din nou [START].
5. Urmăriți cum ghidajele sârmei parcurg pătratul. Opriți cu [HOLD] dacă o duză se apropie de o bridă.

## Pasul 3 - tăiați pătratul în material de deșeu

1. Folosiți un regim de așchiere ușor din propriul dumneavoastră tabel de regimuri de așchiere (putere mică).
2. Înfilați sârma în punctul de pornire, cu sârma verticală.
3. Rulați programul. La primul `M00` încărcați regimul de așchiere, apoi apăsați [START].
4. După tăietură, la al doilea `M00`, tăiați sârma și scoateți miezul decupat.
5. Măsurați pătratul. Raportați dimensiunea pe care ați măsurat-o, precum și sârma, interstițiul și offsetul pe care le-ați folosit.

## Opțiuni ale post-procesorului de încercat dacă comanda CNC refuză un cuvânt

| Opțiune | Implicit | Încercați aceasta când |
|---|---|---|
| Formatul numerelor | Punct zecimal (`X12.5`) | Pătratul este de 1000 de ori prea mic sau comanda CNC refuză punctul: alegeți Integer um (`X12500`) |
| Punct de pornire | `G92 X Y` | Comanda CNC refuză `G92`: alegeți Work offset, setați punctul zero al piesei pe comanda CNC |
| Scriere G21 / G20 | activat | Comanda CNC refuză `G21` |
| Scrierea liniei O | activat | Comanda CNC refuză linia `O` într-un fișier |
| Apel regim de așchiere | oprire `M00` și o notă | Confirmați că `G210 U<n>` apelează un regim de așchiere memorat |
| Sfârșit de linie | LF | Transferul necesită CR LF |

## Întrebări deschise

Vă rugăm să răspundeți la fiecare în issue sau în PR, împreună cu textul alarmei dacă există una.

1. HS-70A citește punctul zecimal (`X12.5`) sau µm întregi (`X12500`)?
2. Acceptă `G21` și `G20`?
3. Acceptă `G92 X Y`? Dacă nu, care cod setează punctul de pornire?
4. Acceptă `%` și o linie `O` într-un fișier?
5. Care cod apelează un regim de așchiere memorat (`G210 U<n>`)? Sau setați regimurile de așchiere doar pe ecran?
6. Cu AWT: care cod M înfilează sârma (M522?) și care cod M o taie?
7. Care cod activează conicitatea și care cuvânt dă unghiul? (Post-procesorul refuză conicitatea până când se stabilește acest lucru.)
8. Folosește atelierul dumneavoastră `G41` / `G42 H<n>` (offsetul de sârmă al comenzii CNC)?
9. Acceptă comanda CNC `M01`? (Post-procesorul scrie `M00` pentru fiecare oprire.)
10. Cum ajung programele la comanda CNC (Ethernet, RS-232C, dischetă, USB)? Ce sfârșit de linie, rată baud și paritate?
11. Care sunt cursele pe X, Y, U, V și Z și unghiul maxim de conicitate?
12. Este activată implicit funcția de teșitură/racordare la colțuri?

Când testul este finalizat, raportați-l folosind formularul de issue „Machine support report”.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
