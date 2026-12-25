> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operācija Probe: kur katrs postprocesors saglabā rezultātu

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Operācija Probe pieskaras detaļai ar kontaktzondi un izmēra to. Režīmā **Bore** un **Boss** tā izmēra elementa centru pa X un Y, kā arī diametra kļūdu pa X un Y: izmērīto platumu mīnus nominālo diametru programmas mērvienībā (mm vai collās). Pozitīva kļūda nozīmē, ka elements ir lielāks par nominālo, negatīva kļūda – ka tas ir mazāks.

Programma katru vērtību saglabā vadības sistēmas parametrā. Tabulā ir nosaukti katra postprocesora parametri. Urbumam vai izcilnim centra novirzes ir pirmie divi parametri (X, pēc tam Y), un diametra kļūdas ir nākamie divi.

| Apstrāde ar postprocesoru | Centra novirze X, Y | Diametra kļūda X, Y | Kur nolasīt vērtības |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | `DEBUG` rinda katrai vērtībai, bez apturēšanas |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | `DEBUG` rinda katrai vērtībai, bez apturēšanas |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Tikai mērīšana: tos nosauc `#3006` apturēšanas ziņojums |
| Haas | `#190`, `#191` | `#192`, `#193` | Tikai mērīšana: tos nosauc `#3006` apturēšanas ziņojums |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Tikai mērīšana: tos nosauc `#3006` apturēšanas ziņojums |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Tikai mērīšana: tos nosauc `#3006` apturēšanas ziņojums |
| Mazak | `#190`, `#191` | `#192`, `#193` | Tikai mērīšana: tos nosauc apturēšanas komentārs pirms `M00` |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Tikai mērīšana: tos nosauc `MSG` pirms `M0` |

- Haas postprocesorā pirmais parametrs ir postprocesora opcija `probeResultVar` (190, ja tā nav iestatīta). Diametra kļūdas seko aiz novirzēm: ja `probeResultVar` ir 500, tās ir `#502` un `#503`. Ja vērtība nonāktu ārpus kopīgajiem mainīgajiem (`#100`-`#199`, `#500`-`#999`) vai uz zondes nostrādes mainīgā, postprocesora palaišanas brīdī tā tiek noraidīta.
- Fanuc tipa vadības sistēmas (Fanuc, Haas, Doosan DNM, Mach4, Mazak) un Siemens 840D rāda ziņojumu tikai kopā ar apstāšanos. Ja operācija iestata darba koordinātu sistēmas nulles punktu, programma neapstājas, lai parādītu vērtības: nolasiet parametrus vadības sistēmas mainīgo lapā.
- Diametra kļūda tiek tikai paziņota. Tai nav pielaides pārbaudes, un tā nemaina ne darba koordinātu sistēmas nulles punktu, ne instrumenta korekciju.
- Rievai vai taisnstūrim, ko mēra tikai pa vienu asi, ir viena novirze un viena diametra kļūda: Y rievai tās ir `#190` un `#191`.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
