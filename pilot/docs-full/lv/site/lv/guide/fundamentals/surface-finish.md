+++
title = "Virsmas kvalitāte un pielaide"
description = "Sānu solis un grēdiņas augstums, tīrapstrādes uzlaide, pielaides iestatījumi un izmēra noturēšana starp uzstādījumiem."
weight = 6
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Principi

**Grēdiņas augstums.** Lodveida vai noapaļota gala instruments, ejot ar sānu soli pār liektu virsmu, starp gājieniem atstāj grēdiņu. Lodveida instrumentam ar rādiusu `R` un sānu soli `s` grēdiņas augstums ir `h = R - sqrt(R^2 - (s/2)^2)`, aptuveni `s^2 / (8R)`. Lai sasniegtu vēlamo augstumu, sānu solim jābūt aptuveni `sqrt(8 R h)`. Uz pusi samazinot sānu soli, grēdiņa samazinās līdz ceturtdaļai, bet griešanas laiks dubultojas. Plakanā dibenā ar plakanu gala frēzi sānu solis neatstāj grēdiņu, taču gājieniem tik un tā jāpārklājas.

**Tīrapstrādes uzlaide.** Atstājiet tīrapstrādes gājienam nelielu, vienmērīgu slāni un noņemiet to ar vieglu, nemainīgu slodzi. Ja slānis ir pārāk plāns, tīrapstrādes instruments berzējas pret nevienmērīgo rupjapstrādes virsmu; ja pārāk biezs, instruments izliecas.

**Modeļa pielaide un instrumenta trajektorijas pielaide.** Modelim ir izmēru pielaides (tas, ko atļauj rasējums). Instrumenta trajektorijai ir sava pielaide: lielākā kļūda, kas rodas, aproksimējot līknes ar īsām kustībām. Instrumenta trajektorijas pielaidei jābūt krietni mazākai par detaļas pielaidi, piemēram, tikai daļai no tās. Stingrāka vērtība rada lielākas programmas un lēnāku kustību darbmašīnā.

**Pielaides noturēšana starp uzstādījumiem.** Katra atkārtota iespīlēšana pievieno pozīcijas kļūdu. Elementus, kuriem savstarpēji jāietur stingra pielaide, vislabāk apstrādāt vienā uzstādījumā vai pozicionēt no kopīgas bāzes, piemēram, izvirpota urbuma vai apstrādātas skaldnes.

## Ko dara CamCraft

- **Cusp height** ir frēzēšanas operāciju iestatījums. 3D tīrapstrādes veidos tas ir tīrapstrādes budžets: pēc tā nosaka attālumu starp līnijām un līmeņiem, tāpēc starp gājieniem palikušās grēdiņas augstums ir aptuveni vienāds ar šo vērtību (pie lielas vērtības nedaudz lielāks). Ja sānu solis ir **Auto**, CamCraft to aprēķina no grēdiņas augstuma un instrumenta pēc grēdiņas likuma; tieši norādīts sānu solis ir noteicošais pār aprēķināto.
- **Chord tolerance** (hordas pielaide) ir pieejama tajos 3D tīrapstrādes trajektoriju veidos, kas piedāvā pieskaņotas taisnes un lokus. Tā ierobežo hordas kļūdu, kad šīs kustības seko modelim. **Auto** izmanto ceturtdaļu no grēdiņas augstuma. Tas nosaka līkņu aproksimāciju neatkarīgi no grēdiņas augstuma starp gājieniem.
- **Grēdiņu pārbaude** 3D tīrapstrādē ziņo par grēdiņu, kas pārsniedz pielaidi. Tā tiek parādīta un nosaukta pie operācijas, taču tā ir piezīme par kvalitāti un nekad nebloķē postprocesoru (tā nav ne nevēlama instrumenta iegriešanās detaļā, ne sadursme).
- **Stock to leave** ir tīrapstrādes uzlaide.
- **Setups** pārnes sagatavi un sagataves nulles punktu no viena uzstādījuma uz citu (**Carry stock and WCS over**), un vēlāks uzstādījums var redzēt materiālu, ko atstājis iepriekšējais. Skatiet [Uzstādījumi](@/guide/set-up/setups.md).

CamCraft nenolasa pielaides no modeļa un nepārbauda programmēto izmēru pret rasējumu. Programma ir trajektorija uz modeļa ģeometriju; to, vai detaļa atbilst rasējumam, nosaka, to izmērot. Uzstādījuma precizitāte pēc atkārtotas iespīlēšanas ir atkarīga no jūsu sagataves nostiprināšanas un pieskaršanās nulles noteikšanai, un CamCraft to nevar pārbaudīt.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
