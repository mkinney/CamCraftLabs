+++
title = "Mașini, cinematică și TCP"
description = "Mașini cu două axe rotative pe masa mașinii (table-table), cu două axe în cap (head-head) și cu cap basculant, ce limite de axă se aplică și ce face fiecare post-procesor cu mișcările înclinate."
weight = 1
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Ce îi comunică un fișier de mașină lui CamCraft

Structura arborescentă `parts` din fișierul de mașină declară fiecare axă în ordinea în care se mișcă. O componentă de tip axă rotativă are o direcție `axis` (linia în jurul căreia se rotește), o `travel` în grade și componentele de sub ea. Din aceasta rezultă trei lucruri:

- **Mașina înclină scula?** CamCraft răspunde la aceasta geometric. O mașină poate înclina dacă vreo axă rotativă declară o direcție care nu este coloana Z. O masă a mașinii rotativă pe C (axa de-a lungul lui Z) nu înclină nimic. O axă rotativă fără direcție declarată se consideră că nu înclină nimic: capabilitatea este declarată, niciodată presupusă.
- **Axa rotativă rotește piesa sau scula?** O axă rotativă care are capul sub ea în structura arborescentă rotește scula; una fără cap rotește piesa. [Verificarea balansului la divizare](@/guide/multi-axis/checks.md) se aplică numai axelor rotative care rotesc piesa.
- **Ce limite se aplică?** Cursa fiecărei axe rotative este evaluată pentru fiecare mișcare, iar axele liniare sunt evaluate în raport cu propriile curse.

## Mașini cu rotire pe masa mașinii, în cap și cu cap basculant

- **Masă-masă sau numai masă (o masă basculantă (trunnion) sau o masă a mașinii pentru axa a 4-a).** Axa rotativă rotește piesa. Fișierele livrate `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` și `haas-vf2-hrt210.mch` au fiecare o singură masă a mașinii rotativă pe A, în jurul lui X. Masa basculantă din exemplu, `ac-trunnion-mach4.mch`, are axa A în jurul lui X, care poartă un platou C; valorile ei numerice sunt inventate. Piesa stă pe masa rotativă, deci work offset trebuie să se afle pe linia de centru a axei rotative (vedeți [Prelucrare cu divizare](@/guide/multi-axis/indexed.md)).
- **Cap-cap sau cap basculant.** Axele rotative poartă arborele principal, deci piesa stă pe loc. `tilthead.mch` este astfel: A în jurul lui X, apoi B în jurul lui Y, apoi capul, fiecare limitată la -120..120 de grade.
- **Frezare-strunjire (scule antrenate).** `millturn.mch` are o axă C în jurul lui Z. Este o axă rotativă a arborelui principal pentru lucrul cu scule antrenate și prelucrare rotativă, nu o înclinare.

De ce contează:

- **Capacitatea de a ajunge.** Verificarea mașinii evaluează unghiurile rezultate ale axelor rotative în raport cu cursele lor, iar mișcările liniare în raport cu cursele acestora.
- **Ce limite se aplică.** O mașină a cărei singură axă rotativă este în jurul lui X este evaluată prin axa sculei: o poziție declarată, cum ar fi A0 B180, se citește ca A180 al ei. Pentru un lanț cinematic acceptat, cu A în jurul lui X și B în jurul lui Y, CamCraft calculează unghiurile articulațiilor în ordinea declarată de fișierul de mașină. Post-procesorul, verificarea curselor și redarea folosesc aceeași soluție.
- **Singularități și schimbări de ramură.** Solverul A/B acceptat păstrează starea anterioară a articulațiilor și refuză o mișcare de așchiere care necesită un salt de ramură. Acesta nu este un model al dinamicii axelor rotative pentru fiecare comandă CNC. Verificați programul în simularea comenzii CNC și controlați limitele reale ale mașinii.

## TCP, RTCP și fără TCP

TCP (numit și RTCP sau TCPM) este modul comenzii CNC în care punctul programat este vârful sculei, iar comanda CNC mișcă axele liniare pentru a menține vârful pe traseu în timp ce axele rotative se rotesc. Fără el, programul trebuie să conțină mișcările liniare de compensare. `tormach.cps` și `haas.cps` le calculează pentru o masă a mașinii rotativă pe A, în jurul lui X. `mach4.cps` acceptă prelucrarea divizată pe masă basculantă (trunnion) AC; refuză mișcarea rotativă simultană.

Post-procesorul citește `machine.rtcp` din fișierul mașinii (adevărat când o axă rotativă declară o direcție diferită de Z) și face următoarele:

| Post-procesor | Mișcări înclinate |
|---|---|
| `fanuc.cps` | Când `machine.rtcp` este adevărat, activează `G43.4 H<tool>` o dată pentru fiecare sculă și scrie cuvintele axelor rotative, modal. Refuză (avertisment contorizat, post-procesare blocată) o înclinare pe o mașină fără axă rotativă de înclinare, o literă pentru care mașina nu declară nicio axă rotativă, o înclinare în interiorul unui grup de cicluri fixe și o singură axă rotativă declarată în lungul -X. |
| `doosan-dnm.cps` | Același traseu `G43.4` când `machine.rtcp` este adevărat. Când este fals, un traseu fără TCP face divizarea doar pentru o masă rotativă A: are nevoie de coduri de blocare și deblocare a axei rotative, declarate de mașină sau de opțiunile post-procesorului, și refuză cuvintele B sau C. |
| `tormach.cps` | Fără TCP. O masă rotativă în jurul lui X este rotită prin divizare între operații; o axă A care se rotește în cadrul unei operații este scrisă în `G93`, cu mișcările X Y Z pe care le calculează post-procesorul. Vedeți [Prelucrare cu divizare](@/guide/multi-axis/indexed.md) și [Prelucrare continuă pe 4 axe](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Fără TCP. O masă rotativă A în jurul lui X este rotită prin divizare între operații; o axă A care se rotește în cadrul unei operații este scrisă în `G93`, cu mișcările X Y Z pe care le calculează post-procesorul; orice altă înclinare este refuzată. Vedeți [Prelucrare cu divizare](@/guide/multi-axis/indexed.md) și [Prelucrare continuă pe 4 axe](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Fără TCP. Face divizarea pentru un trunnion AC cu două mese rotative (table-table), cu datele măsurate ale pivotului. Refuză mișcarea simultană a axelor rotative. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Refuză orice mișcare înclinată: aceste post-procesoare nu au ieșire RTCP. |
| `carvera.cps` | Refuză orice mișcare înclinată: post-procesorul este pe 3 axe. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Post-procesoare de strung; `fanuc-lathe.cps` tratează secțiunile cu scule antrenate pe axa C și refuză cuvintele A/B. |

O înclinare refuzată este un avertisment contorizat care blochează post-procesarea, așa că nu poate ajunge neobservată într-un fișier.

### Când comanda CNC nu are TCP

Folosiți un post-procesor care acceptă configurația reală a mașinii. Fără TCP, `tormach.cps` și `haas.cps` acceptă prelucrarea continuă cu A în jurul lui X, iar `mach4.cps` acceptă doar prelucrarea AC cu divizare. Nu extindeți aceste moduri la altă dispunere a axelor rotative.

Pe traseul fără TCP din `doosan-dnm.cps`, prima divizare este explicită chiar și când este A0, inclusiv după o schimbare de sculă. Post-procesorul are nevoie de coduri declarate de blocare și deblocare a axei rotative. Verificați cerințele post-procesorului selectat înainte de a folosi rezultatul lui.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
