> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D kontūru frēzēšana visam modelim

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

**2D Contour**, kam nav izvēlētas skaldnes vai šķautnes, griež apkārt visai detaļai. Ja detaļa zem Top Z paplašinās uz āru (plecs, pakāpe, fāzīte), kontūru frēzēšana seko katrai zemākajai, platākajai kontūrai lejup līdz Bottom Z.

## Jauna kontūra tiek apstrādāta pakāpeniski no Top Z uz leju

Kontūru frēzēšana nezina sagataves kontūru. Tā pieņem, ka materiāls ārpus detaļas sniedzas līdz Top Z vai līdz sagataves augšai, ja sagatave ir augstāka par Top Z. Kontūru, kas iziet ārpus visiem pirms tās grieztajiem gājieniem, griež no Top Z uz leju, pa vienam pielikšanas dziļumam. Jaunās kontūras pirmajā gājienā instruments nekad nav dziļi iegremdēts materiālā tajā līmenī, kur šī kontūra parādās.

## Šaurā josla pie fāzītes, kas paplašinās lēni

Kontūru, kas iziet mazāk nekā 0.05 mm ārpus pirms tās grieztajiem gājieniem, neapstrādā pakāpeniski no Top Z. To griež tikai tās līmenī. Šis gājiens vienā griezumā nogriež arī šauro joslu ārpus iepriekšējiem gājieniem visā augstumā no Top Z līdz gājiena līmenim.

Tā notiek pie fāzītes, kas paplašinās lēni, vai neliela slīpuma gadījumā: tad katra dziļuma josla paplašinās par mazāk nekā 0.05 mm. Izmērīts gadījums: apaļa fāzīte, kas uz katru dziļuma mm paplašinās par 0.02 mm, ar pielikšanas dziļumu 2 mm atstāj 0.04 mm platas joslas. Pēdējā josla savu šauro materiāla joslu nogriež 20 mm augstumā, no Top Z līdz Bottom Z.

Šāda griezuma radiālā saskare ir mazāka par 0.05 mm, kā vieglā galapstrādes gājienā, taču visā griešanā iesaistītajā instrumenta darba garumā. Ja jūsu instruments vai materiāls to neiztur, izmantojiet mazāku pielikšanas dziļumu vai grieziet fāzīti ar atsevišķu operāciju.

## Kontūru frēzēšanas sniegtās piezīmes

- "the outline changes between Z a and Z b but has no floor level there" (kontūra mainās starp diviem Z līmeņiem, bet tur nav dibena līmeņa): sienai starp divām dziļuma joslām nav līmeņa, kurā instruments var stāvēt, neskarot detaļu. Šī siena netiek griezta. Izmantojiet mazāku pielikšanas dziļumu.
- "the ring at (x, y) has no floor level between Z a and Z b" (gredzenam nav dibena līmeņa starp diviem Z līmeņiem): tas pats attiecas uz vienu kontūru joslā, kas griež citas kontūras.
- "stock stays near (x, y) between the sweeps of two outlines" (starp divu kontūru gājieniem paliek sagataves materiāls): kontūru frēzēšana nenoņem sagataves materiālu starp gājieniem ap divām kontūrām.
- "levels below skipped" (zemākie līmeņi izlaisti): kontūra beidzas uz viengabalaina detaļas materiāla, un neviena vēlāka josla negriež zemākos līmeņus. Ja detaļai nevar izveidot šķērsgriezumu, kontūru frēzēšana tā vietā tur apstājas un ziņojumā to nosauc. Urbums, kas lejāk sašaurinās, šādu piezīmi nerada: šaurāko urbumu griež nākamajā joslā.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
