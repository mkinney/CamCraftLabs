+++
title = "Depanare în Windows"
description = "Încercați alt backend grafic, verificați un PC care se blochează și alcătuiți un raport de problemă util."
weight = 6
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Aplicația nu pornește sau se închide imediat

Încercați alt backend grafic: calea pe care o folosește CamCraft pentru a-și desena fereastra. Închideți CamCraft, faceți clic dreapta pe comanda rapidă Windows a aplicației, selectați **Properties** și editați **Target**. Păstrați calea fișierului executabil între ghilimele și adăugați opțiunea după ghilimelele de închidere. De exemplu, înlocuind calea cu cea a instalării dumneavoastră:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Faceți clic pe **Apply** și porniți acea comandă rapidă. Încercați pe rând câte un backend:

- `--gpu-backend vulkan` folosește Vulkan. Pe un adaptor AMD integrat, CamCraft încearcă deja Vulkan înainte de Direct3D 12. Dacă ecranul devine negru la selecția automată, porniți cu această opțiune.
- `--gpu-backend dx12` folosește Direct3D 12, interfața grafică nativă a Windows. O placă video dedicată și un laptop hibrid încearcă în continuare mai întâi acest backend.
- `--gpu-backend gl` folosește OpenGL, o altă interfață grafică, care poate ajuta atunci când un driver are probleme cu celelalte backenduri.

Aceste opțiuni nu repară un driver și nu garantează că un backend funcționează pe PC-ul dumneavoastră. Notați care dintre ele pornesc cu succes. Eliminați opțiunea pentru a reveni la selecția automată. Pentru un mesaj de eroare anume, vedeți [Depanare](@/guide/reference/troubleshooting.md).

## Tot PC-ul se blochează sau pe ecran apare „zăpadă”

Un desktop înghețat sau o imagine coruptă pot indica o blocare a driverului grafic sau a hardware-ului, declanșată în timp ce CamCraft își desenează vederea 3D. Aceasta diferă de cazul în care se închide doar fereastra CamCraft. Simptomul singur nu poate identifica componenta defectă. Un raport a privit un PC desktop Ryzen 5 cu grafică Radeon integrată; aceasta nu dovedește că orice PC similar are aceeași problemă.

Salvați-vă lucrul înainte de testare. Încercați aceste verificări în ordine, schimbând un singur lucru o dată:

1. Instalați cel mai recent driver grafic potrivit de la [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) sau [NVIDIA](https://www.nvidia.com/en-us/drivers/), corespunzător hardware-ului grafic și versiunii de Windows. Reporniți și încercați din nou.
2. Grafica integrată folosește în comun memoria RAM principală a PC-ului. Dacă în BIOS este activat un profil de memorie **XMP** sau **EXPO**, încercați să îl dezactivați pentru a testa cu setările RAM standard. Notați setarea inițială ca să o puteți restaura. Dacă placa de bază oferă **UMA Frame Buffer Size**, punctul de pornire este setarea sa obișnuită **Auto**. Încercați o alocare manuală de 2–4 GB numai dacă producătorul plăcii o permite și aveți suficientă memorie RAM; opțiunile disponibile și dimensiunile potrivite depind de memoria RAM instalată. Aceasta este o încercare de diagnosticare, nu o soluție dovedită pentru blocare. Ea rezervă RAM pentru grafică și lasă mai puțină pentru Windows. Vedeți [îndrumările AMD despre UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Verificați pe pagina de asistență a producătorului PC-ului sau al plăcii de bază dacă există o actualizare de BIOS. Urmați instrucțiunile producătorului pentru modelul dumneavoastră exact și mențineți alimentarea conectată pe toată durata actualizării.
4. Verificați temperaturile procesorului și ale componentei grafice față de limitele producătorului hardware-ului. Opriți testarea dacă temperaturile depășesc aceste limite. Verificați răcirea și cereți asistență hardware dacă PC-ul rămâne instabil.

## Testarea PC-ului în sine

Mai întâi salvați lucrul și închideți celelalte aplicații. Testele de stres pot bloca sau reporni un PC instabil. Aceste scule software au ediții gratuite pentru uz personal; sunt menționate ca opțiuni de diagnosticare, nu sunt recomandate de CamCraft:

| Instrument | Ce verifică |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testează memoria RAM după pornirea de pe o unitate USB. Urmați instrucțiunile sale de pregătire a unității USB; scrierea imaginii de test șterge unitatea USB selectată. |
| [OCCT](https://www.ocbase.com/occt) | Testează stabilitatea procesorului, a memoriei RAM și a graficii, cu monitorizarea temperaturii. Rulați câte un singur test o dată. |
| [HWiNFO64](https://www.hwinfo.com/) | Afișează senzorii hardware, inclusiv temperaturile procesorului și ale componentei grafice; nu le supune el însuși unui test de stres. |

Un test trecut nu dovedește că fiecare componentă sau driver este în regulă. Notați erorile și temperaturile, în loc să forțați în mod repetat un PC care se blochează să treacă prin același test.

## Ce să ne trimiteți

Includeți **versiunea** CamCraft, versiunea de Windows, backendul pe care l-ați încercat și pasul exact la care a apărut eroarea. Spuneți dacă s-a închis doar CamCraft sau dacă întregul PC nu a mai răspuns. Includeți textul erorii și un proiect mic care o reproduce, dacă puteți trimite unul.

Apăsați **Windows+R**, tastați `dxdiag`, apăsați **Enter**, apoi alegeți **Save All Information**. Raportul descrie hardware-ul grafic și driverele dumneavoastră. El include **PC name**. Citiți raportul înainte de a-l trimite și eliminați informațiile personale pe care nu doriți să le publicați.

CamCraft păstrează un fișier jurnal, `%APPDATA%\camcraft\camcraft.log`, și scrie aceleași informații de diagnosticare în terminalul din care este pornit. Fiecare pornire adaugă în fișier. Pentru a-l găsi, apăsați **Windows+R**, tastați `%APPDATA%\camcraft` și apăsați **Enter**.

Pentru a încerca alt backend grafic, deschideți **Command Prompt** (`cmd.exe`) și rulați următoarea comandă, folosind calea fișierului executabil:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduceți problema și închideți CamCraft. Verificați dacă jurnalul conține informații personale înainte de a-l trimite. O blocare a întregului PC poate împiedica scrierea ultimelor mesaje.

Trimiteți raportul și jurnalul disponibil într-o [problemă pe GitHub](https://github.com/NeoTech/Camcraft/issues) sau pe [serverul Discord CamCraft](https://discord.gg/bBWjkAgX5). Rapoartele de acolo pot fi publice.

## Windows pe ARM și mașini virtuale

Versiunea pentru Windows este o compilare x64. Windows 11 pe ARM o rulează prin emulare x64, ceea ce adaugă un consum suplimentar de resurse. Mașinile virtuale depind și de adaptoarele grafice și de driverele pe care le pun la dispoziția sistemului Windows.

O mașină virtuală Parallels ARM raportată a rulat CamCraft folosind un randator software, care desenează pe CPU și a fost mai lent. Acesta este un rezultat raportat pentru acea configurație, nu o garanție de compatibilitate pentru alte mașini virtuale sau PC-uri ARM. Includeți în raport produsul de virtualizare, versiunea de Windows și adaptorul grafic.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
