+++
title = "Acabat de superfície i tolerància"
description = "Amplada de tall i alçada de l'escaló entre passades, excedent d'acabat, paràmetres de tolerància i manteniment de les cotes entre estacades."
weight = 6
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Els principis

**Alçada de l'escaló entre passades.** Una eina esfèrica o de punta rodona que avança lateralment per una superfície corba deixa una cresta entre passades. Per a una bola de radi `R` i una amplada de tall `s`, l'alçada de la cresta és `h = R - sqrt(R^2 - (s/2)^2)`, aproximadament `s^2 / (8R)`. Per aconseguir una alçada objectiu, l'amplada de tall és aproximadament `sqrt(8 R h)`. Reduir l'amplada de tall a la meitat redueix la cresta a una quarta part, amb el doble de temps de tall. En un fons pla amb una fresa cilíndrica plana, l'amplada de tall no deixa cap cresta, però les passades igualment s'han de solapar.

**Excedent d'acabat.** Deixeu una capa petita i uniforme per a la passada d'acabat i talleu-la amb una càrrega lleugera i constant. Si n'hi ha massa poca, l'eina d'acabat frega sobre un desbast irregular; si n'hi ha massa, l'eina flexiona.

**Tolerància del model enfront de la de la trajectòria de l'eina.** El model té toleràncies dimensionals (el que permet el plànol). La trajectòria de l'eina té una tolerància pròpia: l'error més gran que resulta d'aproximar corbes amb moviments curts. Manteniu la tolerància de la trajectòria de l'eina clarament dins de la tolerància de la peça, per exemple una fracció d'aquesta. Un valor més ajustat genera programes més grans i un moviment més lent a la màquina.

**Mantenir la tolerància entre estacades.** Cada vegada que es torna a subjectar la peça s'afegeix un error de posició. Els elements que han de mantenir una relació estreta entre ells és millor tallar-los a la mateixa estacada, o bé situar-los a partir d'una referència comuna, com ara un forat mandrinat o una cara mecanitzada.

## Què fa CamCraft

- **Cusp height** és un paràmetre de les operacions de fresatge. En els tipus d'acabat 3D és el pressupost d'acabat: les línies i els nivells s'espaien a partir d'aquest valor, de manera que l'escaló entre passades és aproximadament l'alçada indicada (una mica més amb una alçada gran). Quan l'amplada de tall és **Auto**, CamCraft la calcula a partir de l'alçada de l'escaló entre passades i de l'eina segons la llei de l'escaló; una amplada de tall indicada té prioritat sobre aquest càlcul.
- **Chord tolerance** està disponible en els patrons d'acabat 3D que ofereixen ajust de línies i arcs. Limita l'error de corda quan aquests moviments segueixen el model. **Auto** utilitza una quarta part de l'alçada de l'escaló entre passades. Això regula l'aproximació de les corbes, independentment de l'alçada de la cresta entre passades.
- **Una comprovació de l'escaló entre passades** en l'acabat 3D informa d'una cresta que queda fora de la tolerància. Es mostra i s'indica a l'operació, però és una nota de qualitat i mai no impedeix el postprocessador (no és ni un tall no desitjat dins de la peça ni una col·lisió).
- **Stock to leave** és l'excedent d'acabat.
- **Setups** traslladen el material en brut i el decalatge d'origen d'una estacada a l'altra (**Carry stock and WCS over**), i una estacada posterior pot veure el material que ha deixat una d'anterior. Vegeu [Estacades](@/guide/set-up/setups.md).

CamCraft no llegeix les toleràncies del model, i no comprova cap cota programada amb un plànol. El programa és una trajectòria cap a la geometria del model; si la peça compleix el plànol es decideix mesurant-la. La precisió de l'estacada entre una subjecció i la següent depèn de la vostra subjecció de la peça i de la presa de zero, no és una cosa que CamCraft pugui verificar.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
