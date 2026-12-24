> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operația Probe (palpator): unde își păstrează fiecare post-procesor rezultatul

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Operația Probe atinge piesa cu un palpator și o măsoară. În modul **Bore** și **Boss** măsoară centrul elementului pe X și Y, precum și eroarea de diametru pe X și Y: lățimea măsurată minus diametrul nominal, în unitatea programului (mm sau inch). O eroare pozitivă înseamnă că elementul este mai mare decât valoarea nominală, iar o eroare negativă că este mai mic.

Programul păstrează fiecare valoare într-un parametru din comanda CNC. Tabelul indică parametrii pentru fiecare post-procesor. La un alezaj sau la un bosaj, abaterile de centru sunt primii doi parametri (X, apoi Y), iar erorile de diametru sunt următorii doi.

| Post-procesor | Abatere de centru X, Y | Eroare de diametru X, Y | Unde citiți valorile |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | O linie `DEBUG` pentru fiecare valoare, fără oprire |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | O linie `DEBUG` pentru fiecare valoare, fără oprire |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Doar măsurare: oprirea `#3006` le numește |
| Haas | `#190`, `#191` | `#192`, `#193` | Doar măsurare: oprirea `#3006` le numește |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Doar măsurare: oprirea `#3006` le numește |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Doar măsurare: oprirea `#3006` le numește |
| Mazak | `#190`, `#191` | `#192`, `#193` | Doar măsurare: comentariul de oprire dinainte de `M00` le indică |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Doar măsurare: `MSG` dinainte de `M0` le indică |

- La post-procesorul Haas, primul parametru este opțiunea de post-procesor `probeResultVar` (190 când nu este setată). Erorile de diametru urmează abaterile: cu `probeResultVar` 500 acestea sunt `#502` și `#503`. O valoare care ar ajunge în afara variabilelor comune (`#100`-`#199`, `#500`-`#999`) sau pe o variabilă de declanșare este refuzată când rulați post-procesorul.
- Sistemele de control de tip Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) și Siemens 840D afișează un mesaj numai cu o oprire. Când operația setează un work offset, programul nu se oprește pentru valori: citiți parametrii pe pagina de variabile a sistemului de control.
- Eroarea de diametru este doar raportată. Nu are test de toleranță și nu modifică un work offset sau un offset de sculă.
- Un canal sau un dreptunghi măsurat pe o singură axă are o singură abatere și o singură eroare de diametru: pentru un canal pe Y acestea sunt `#190` și `#191`.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
