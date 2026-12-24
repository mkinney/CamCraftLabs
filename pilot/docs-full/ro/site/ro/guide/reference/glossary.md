+++
title = "Glosar"
description = "Ce înseamnă termenii CamCraft, în cuvintele folosite de aplicație, cu pagina din ghid care tratează fiecare termen."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Fiecare intrare spune cum folosește CamCraft termenul și conține o legătură către pagina din ghid care îl tratează în detaliu. Termenii sunt enumerați în ordine alfabetică.

**Adaptive.** Un tip de operație de frezare 2D care face degroșarea unei zone prin treceri adaptive și, totodată, una dintre strategiile 3D Pocket. Consultați [Operații](@/guide/operations/_index.md).

**Capabilități.** Masca pe care un post-procesor `.cps` o declară în manifestul său: 1 pentru frezare și 2 pentru strunjire. Un post-procesor care nu declară nicio mască este considerat fără strunjire, astfel încât CamCraft nu ghicește niciodată ce poate interpreta un dialect. Consultați [Post-procesarea](@/guide/check-and-post/posting.md#post-processors).

**Semifabricat preluat.** Materialul pe care îl lasă în urmă o amplasare. O amplasare ulterioară îl poate lua ca sursă de semifabricat în locul semifabricatului brut, astfel încât verificarea și prelucrarea materialului rămas să vadă materialul deja îndepărtat. Amplasările noi pot prelua din amplasarea activă și semifabricatul și work offset-ul. Consultați [Amplasări](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Coliziune.** O mișcare care lovește un dispozitiv de prindere. Post-procesorul verifică întregul program pentru coliziuni și refuză să îl scrie când o mișcare lovește un astfel de dispozitiv. Consultați [Post-procesarea](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Date CL.** Date de poziție a sculei (cutter location): lista neutră de poziții ale sculei pe care CAM o produce înainte ca vreun post-procesor să o transforme în cod G. Consultați [De la model la mașină](@/guide/model-to-machine.md#the-five-steps).

**Dialect.** Varianta de cod G proprie comenzii CNC, pe care o scrie un script de post-procesor. Pagina Post oferă dialectele după nume. Consultați [Post-procesarea](@/guide/check-and-post/posting.md#post-processors).

**Rulare de probă.** Rularea unui program fără a tăia (o așchiere în gol), pentru a găsi în siguranță alarmele și mișcările greșite. Consultați [De la model la mașină](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Un convertor separat din fișiere CAD native în proiecte SolidCraft (`.sc`). Nu face parte din CamCraft. Consultați [De la model la mașină](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Calculează traseul sculei pentru o operație și îl verifică. O generare care nu poate crea un traseu sigur se oprește cu un mesaj care numește setarea sau geometria în cauză și nu lasă niciodată un traseu parțial. Consultați [Operații](@/guide/operations/_index.md#generating).

**Supraașchiere.** Material îndepărtat din piesă acolo unde programul taie în model, o așchiere nedorită. Post-procesorul refuză un program cu supraașchiere, iar Deviate arată unde se află aceasta. Consultați [Cum se citește un refuz](@/guide/reference/refusals.md#common-post-refusals).

**Portsculă.** Portscula care fixează scula așchietoare. Profilul unei portscule se desenează în editorul de scule sau se ia din biblioteca de portscule, iar o portsculă care lovește piesa este semnalată printr-un avertisment la operație. Ghidul oferă detalii în [Scule și biblioteci de scule](@/guide/set-up/tools.md#holders-and-profiles).

**Corpul portsculei.** Corpul portsculei, secțiunea de deasupra vârfului ei, pe care o desenează fila Body din editorul de scule. Este verificat față de piesă la fel ca restul portsculei. Consultați [Scule și biblioteci de scule](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Scule antrenate.** O sculă acționată din revolverul unui strung sau al unei mașini mill-turn. Când un traseu indică unghiuri C ale arborelui principal, este o prelucrare cu sculă antrenată: cuvântul S comandă scula antrenată, iar piesa se rotește numai pe C. Consultați [Amplasări](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` pune la dispoziție CamCraft ca server MCP, astfel încât un agent AI îl poate comanda fără interfață grafică, prin aceleași comenzi anulabile pe care le folosește fereastra. Consultați [Post-procesarea](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** În CamCraft, un strung (un centru de strunjire multitasking) care și frezează cu scule antrenate, de obicei pe o axă C, astfel încât frezează și strunjește într-o singură amplasare. Mill-turning din grupul Setup afișează atât grupurile de operații de frezare, cât și pe cele de strunjire. Mașina încorporată este `millturn.mch` (Multitasking 5-axis). Același termen este folosit uneori pentru strunjirea pe o mașină de frezat, care este o amplasare diferită: consultați acel articol. Consultați [Amplasări](@/guide/set-up/setups.md#machines).

**Model.** Un caroiaj 3D importat, un fișier STEP sau un proiect SolidCraft (STL, OBJ, STEP, `.sc` sau `.solidcraft`) care descrie piesa. Importați-l cu **Model** din grupul File. Consultați [Prima rulare](@/guide/getting-started/first-run.md#a-first-toolpath).

**Fișier nativ.** Fișierul propriu al unui program CAD (`.f3d`, `.sldprt`), cu istoricul său editabil de caracteristici. CamCraft nu îl deschide: exportați STEP sau convertiți-l cu Dutchman. Consultați [De la model la mașină](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operație.** Un pas de prelucrare: o sculă, o zonă de așchiere și modul în care se așchiază, setate în filele Geometry, Heights, Passes, Lead in / Lead out, Feeds și (la câteva tipuri) Machine. Consultați [Operații](@/guide/operations/_index.md).

**Piesă.** Obiectul fizic care se prelucrează. Modelele îl descriu, semifabricatul este adus prin așchiere la forma lui, iar Deviate compară semifabricatul prelucrat cu el. Consultați [Prima rulare](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Un post-procesor: un script `.cps` care transformă operațiile în programul NC al unei anumite comenzi CNC. O amplasare își alege post-procesorul în pagina Post sau îl încarcă pe al său cu **Load post (.cps)**. Consultați [Post-procesarea](@/guide/check-and-post/posting.md#post-processors).

**Fidelitate redusă.** Un model STEP importat cu un caroiaj mai grosier decât promite importatorul. Pagina modelului îl semnalează, iar poarta programului refuză post-procesarea pe baza unor verdicte pe care nu le poate garanta, până când modelul este importat din nou cu un buget de pași mai mare. Consultați [Prima rulare](@/guide/getting-started/first-run.md#a-first-toolpath).

**Refuz.** CamCraft respinge o acțiune pe care nu o poate face în condiții de siguranță. O post-procesare, o modificare sau o generare refuzată nu scrie nimic și își precizează motivul; nu este o cădere a aplicației. Consultați [Cum se citește un refuz](@/guide/reference/refusals.md).

**Material rămas.** Materialul încă neașchiat după operațiile anterioare, de la care pornesc operațiile ulterioare și prelucrarea materialului rămas. **Frame rest** duce vederea la cel mai nefavorabil loc neașchiat. Consultați [Operații](@/guide/operations/_index.md#checking).

**Amplasare.** Un mod în care piesa este fixată pe o mașină: semifabricatul, work offset-ul, mașina, post-procesorul, dispozitivele de prindere, sculele și operațiile sale. Consultați [Amplasări](@/guide/set-up/setups.md).

**Fișă de amplasare.** O pagină de text pentru o amplasare, care îi listează sculele în ordinea schimbării, cu lungimile de așchiere și de deplasare rapidă și cu timpul estimat. **Export setup sheets…** le scrie; post-procesarea nu le scrie. Consultați [Amplasări](@/guide/set-up/setups.md#setup-sheets).

**Single block.** Un mod al comenzii CNC care execută o singură frază, apoi așteaptă. Este modul sigur de a parcurge pas cu pas un program nou. Consultați [Verificarea la mașină](@/guide/fundamentals/proving-out.md).

**Perimată.** O operație al cărei traseu al sculei nu mai corespunde datelor de intrare: modelul, semifabricatul, scula, work offset-ul sau propriile setări s-au schimbat după ce a fost generat. O operație perimată blochează post-procesarea până când este generată din nou. Consultați [Operații](@/guide/operations/_index.md#generating).

**Adâncime de așchiere.** Adâncimea de așchiere la fiecare trecere, de-a lungul axei sculei, o setare din fila Passes. Consultați [Operații](@/guide/operations/_index.md#the-settings-tabs).

**Pas lateral.** Distanța pe lateral dintre trecerile alăturate, o setare din fila Passes. Auto aplică legea crestelor acolo unde tipul de operație o oferă. Consultați [Operații](@/guide/operations/_index.md#the-settings-tabs).

**Lungime în consolă.** Lungimea de la vârful sculei până la suprafața frontală din capătul portsculei: canalul elicoidal plus coada, așa cum apare în profilul portsculei sculei. Consultați [Scule și biblioteci de scule](@/guide/set-up/tools.md#holders-and-profiles).

**Semifabricat.** Blocul brut din care se taie piesa: un paralelipiped, un cilindru sau o copie a unui model, setat cu **Stock** din grupul Setup. Verificarea și simularea așchiază în el. Consultați [Amplasări](@/guide/set-up/setups.md).

**Adaos de lăsat.** Material lăsat pe piesă pentru a fi îndepărtat de o operație ulterioară, setat ca **Stock to leave** în fila Passes. Consultați [Operații](@/guide/operations/_index.md#the-settings-tabs).

**Numărul sculei.** Numărul `T` pe care îl apelează un program (numit și numărul locașului din magazia de scule). Trebuie să corespundă sculei încărcate în acel loc pe mașină și rândului sculei din tabelul de scule al comenzii CNC. Consultați [Scule și biblioteci de scule](@/guide/set-up/tools.md).

**Compensarea sculei.** Lungimea (`H`) și raza (`D`) măsurate ale unei scule, memorate în comanda CNC sub numărul sculei. Consultați [De la model la mașină](@/guide/model-to-machine.md#at-the-machine).

**Arborele principal al sculei.** Arborele principal care rotește scula așchietoare, spre deosebire de arborele principal al piesei, care poartă platoul cu bacuri. Cuvântul S al unui post-procesor de frezare îl comandă. Consultați [Amplasări](@/guide/set-up/setups.md#machines).

**Traseul sculei.** Mișcările sculei așchietoare pe care o operație le generează și le păstrează în cache la operație. **Paths** afișează simultan toate traseele păstrate în cache. Consultați [Operații](@/guide/operations/_index.md#generating).

**Strunjire pe mașina de frezat.** O mașină de frezat folosită ca strung: piesa se rotește în arborele principal al mașinii de frezat, sculele de strung stau pe masa mașinii și fiecare sculă are propriul work offset. Unele ateliere numesc și aceasta "mill-turn", dar nu este tipul Mill-turn din CamCraft (scule antrenate pe un strung). CamCraft are pentru aceasta un mod cu piesa în arborele principal, într-o amplasare pe mașina de frezat, care se setează numai prin MCP. Vârful bucșei elastice și sculele învecinate de pe masa mașinii nu sunt încă verificate pentru coliziuni: verificați singuri aceste spații libere.

**Verificare.** Controlul întregului program înainte de a fi scris: semifabricatul simulat nu are nicio supraașchiere, nicio mișcare nu lovește un dispozitiv de prindere și nicio mișcare nu depășește o limită indicată de mașina montată. Consultați [Post-procesarea](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Sistemul de coordonate al piesei în care este scris programul. Fiecare amplasare are unul propriu, iar post-procesorul îl notează G54 până la G59. Consultați [Amplasări](@/guide/set-up/setups.md#work-offset).

**Work offset.** Poziționarea WCS pe semifabricat, setată cu **Origin** din grupul Setup. Înălțimile măsurate de la work offset citesc offset-ul amplasării. Consultați [Amplasări](@/guide/set-up/setups.md#work-offset).

**Arborele principal al piesei.** Arborele principal care poartă platoul cu bacuri la un strung sau la o mașină mill-turn. O secțiune de strunjire se deschide pe el, iar o turație constantă (G97) peste valoarea admisă pentru platoul cu bacuri al amplasării este refuzată, nu plafonată. Consultați [Amplasări](@/guide/set-up/setups.md#machines).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
