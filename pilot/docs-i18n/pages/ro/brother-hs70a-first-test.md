> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația reală, mergeți la <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testarea postului Brother HS-70A

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă se deosebește de pagina în engleză, pagina în engleză este cea corectă.

Postul `brother-hs-wire.cps` ("Brother HS Wire EDM") și fișierul de mașină `brother-hs70a.mch` ("Brother HS-70A") sunt scrise din manualele Brother, nu de la o comandă CNC în funcțiune (#7518). Nimeni nu a executat încă ieșirea lor pe un HS-70A. Această pagină îi spune primului tester cum să verifice programul în siguranță, pas cu pas, și ce să raporteze.

Sursele și pagina fiecărei fapte sunt în `docs/decisions/7518-brother-hs-wire-post.md`.

## Ce scrie postul

O pagină pătrată de 20 x 20 mm, postată cu opțiunile implicite, este acest program (fișierul golden `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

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

Compensarea de 0.165 mm este regimul de așchiere de exemplu (sârmă 0.25 mm, interval de 0.04 mm).

- `G92 X Y` spune "sârma stă pe acest punct acum". Puneți sârma acolo înainte de pornirea ciclului (jog, găsirea muchiei sau centrarea găurii, sârma verticală), așa cum descrie manualul de operații HS-70A pentru punctul de start al prelucrării.
- Programul se oprește (`M00`) pentru a vă lăsa să filetați sârma și să încărcați regimul de așchiere, și din nou pentru a tăia sârma și a scoate bucata decupată.
- Fără cuvânt `F`: regimul de așchiere setează viteza de așchiere.
- Fără `G41` / `G42`: compensarea sârmei (raza sârmei plus intervalul de scânteiere) este deja în traseu. Setați compensarea de pe comanda CNC pe zero sau nu chemați un registru de compensare.
- Arcele sunt `G2` / `G3` cu `I J` măsurat de la startul arcului.

## Înainte de primul test

1. Deschideți editorul de mașini pe "Brother HS-70A". Introduceți cursurile X, Y, U și V ale mașinii dvs. Manualele nu le dau, așa că fișierul nu are niciunele.
2. Înlocuiți regimurile de așchiere din exemplu `1` și `2`: setați diametrul sârmei și intervalul de scânteiere ale regimului pe care îl veți încărca pe comanda CNC. Compensarea traseului este jumătate din diametrul sârmei plus intervalul. Cu numerele din exemplu, mărimea piesei este greșită.
3. Trimiteți prin post o pagină pătrată de 20 x 20 mm (Wire Contour, latura Punch, punctul de start la 10 mm în afara pătratului) pe o placă plană de rebut de circa 10 mm grosime.

## Pasul 1 - verificați programul pe ecranul sistemului de control (fără mișcare)

1. Încărcați fișierul în comanda CNC (vedeați întrebările de mai jos pentru cum). Cheia de protecție a datelor trebuie să fie pe OFF pentru a încărca sau a edita un program.
2. Citiți programul pe ecranul PROGRAM. Căutați alarme când comanda CNC îl citește. Noteți numărul și textul alarmei fiecăreia.
3. Activați blocajul mașinii ([M.LCK]) și rulați programul în modul MEM. Axele nu se mișcă. Verificați pe ecranul graphic sau de poziție că:
   - traseul este un pătrat de 20 x 20, nu 20 x 20 µm și nu de 1000 de ori prea mare (întrebarea punctului zecimal);
   - punctul de start este unde spune comentariul programului;
   - programul se oprește la fiecare `M00`;
   - rulgarea se termină la `M02` fără nicio alarmă.
4. Dezactivați blocajul mașinii.

## Pasul 2 - rulare uscată cu sârma nefiletată

1. Ridicați Z astfel încât duza superioară să fie bine la distanță de placă.
2. Nu filetați sârma. Țineți puterea de prelucrare ([ELEC]) și apa oprite.
3. Puneți ghidajele pe punctul de start.
4. Rulați programul în modul MEM cu un avans lent (modul de rulare uscat sau viteză minimă pentru masa mașinii). La fiecare `M00` apăsați din nou [START].
5. Priviți cum ghidajele urmează pătratul. Opriți cu [HOLD] dacă o duză se apropie de o bridă.

## Pasul 3 - tăiați pătratul în rebut

1. Folosiți un regim blând din propriul tabel de regimuri de așchiere (putere mică).
2. Filetați sârma la punctul de start, sârma verticală.
3. Rulați programul. La primul `M00` încărcați regimul de așchiere, apoi apăsați [START].
4. După tăietură, la al doilea `M00`, tăiați sârma și eliminați bucata decupată.
5. Măsurați pătratul. Raportați mărimea pe care ați măsurat-o și sârma, intervalul și compensarea pe care le-ați folosit.

## Opțiuni de post de încercat dacă comanda CNC refuză un cuvânt

| Opțiune | Implicit | Încercați aceasta când |
|---|---|---|
| Format de număr | Punct zecimal (`X12.5`) | Pătratul este de 1000 de ori prea mic sau comanda CNC refuză punctul: alegeți Integer um (`X12500`) |
| Punct de start | `G92 X Y` | Comanda CNC refuză `G92`: alegeți Work offset, setați zero-ul piesei pe comanda CNC |
| Scrieți G21 / G20 | activat | Comanda CNC refuză `G21` |
| Scrieți linia O | activat | Comanda CNC refuză linia `O` într-un fișier |
| Apel de regim de așchiere | Oprire `M00` și o notă | Confirmați că `G210 U<n>` cheamă un regim de așchiere stocat |
| Sfârșit de linie | LF | Transferul necesită CR LF |

## Întrebări deschise

Vă rugăm să răspundeți la fiecare în issue sau în PR, cu textul alarmei dacă există una.

1. HS-70A citește un punct zecimal (`X12.5`) sau µm întreg (`X12500`)?
2. Acceptă `G21` și `G20`?
3. Acceptă `G92 X Y`? Dacă nu, ce cod setează punctul de start?
4. Acceptă `%` și o linie `O` într-un fișier?
5. Ce cod cheamă un regim de așchiere stocat (`G210 U<n>`)? Sau setați regimurile doar pe ecran?
6. Cu AWT: ce cod M filetează sârma (M522?) și ce cod M execută tăietura ei?
7. Ce cod activează conicitatea și ce cuvânt dă unghiul? (Postul refuză conicitatea până când acest lucru se știe.)
8. Folosește atelierul tău `G41` / `G42 H<n>` (compensarea sârmei de pe comanda CNC)?
9. Acceptă comanda CNC `M01`? (Postul scrie `M00` pentru fiecare oprire.)
10. Cum ajung programele pe comanda CNC (Ethernet, RS-232C, floppy, USB)? Ce sfârșit de linie, rată de baud și paritate?
11. Care sunt cursurile X, Y, U, V și Z și unghiul maxim de conicitate?
12. Funcția de teșitură/racordare de colț este activă implicit?

Când testul este gata, raportați-l cu formularul de issue "Machine support report".

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
