+++
title = "Alegerea sculei și capacitatea de a ajunge"
description = "Alegerea celei mai scurte scule care ajunge și modul în care CamCraft verifică capacitatea de a ajunge și portsculele."
weight = 2
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Principiile

**Cea mai scurtă sculă care ajunge.** Rigiditatea unei scule scade cu cubul lungimii sale nesprijinite. Folosiți cea mai scurtă sculă și cea mai mică lungime în consolă (lungimea de la suprafața frontală a portsculei până la vârf) cu care se ajunge la cel mai adânc element, cu un spațiu liber pentru portsculă. Consultați [Rigiditate](@/guide/fundamentals/rigidity.md).

**Diametrul în raport cu piesa.** O sculă nu poate așchia un colț interior mai ascuțit decât propria rază, astfel că cea mai mică rază de colț interior limitează cea mai mare sculă pentru finisarea acelui colț. La degroșare se poate folosi o sculă mai mare; una mai mică curăță apoi ce a rămas (prelucrarea resturilor, consultați [Strategia traseului sculei](@/guide/fundamentals/toolpath-strategy.md)). Într-un buzunar îngust, scula trebuie să încapă și în cea mai mică lățime, cu loc pentru mișcare.

**Canale elicoidale și material.** Mai puține canale elicoidale lasă mai mult loc pentru așchii, ceea ce se potrivește materialelor moi și lipicioase și canalelor adânci. Mai multe canale elicoidale permit un avans mai mare la același avans pe dinte și dau o finisare mai fină în materiale mai dure. Carbura lucrează mai rapid și este mai rigidă decât HSS, dar se ciobește mai ușor la șocuri.

**Spațiul liber al portsculei.** Portscula este mai lată decât scula așchietoare. Când se coboară de-a lungul unui perete sau într-un buzunar, portscula sau coada pot lovi piesa sau o bridă înaintea vârfului.

## Ce face CamCraft

O sculă memorează diametrul, lungimea canalului elicoidal, diametrul și lungimea cozii, diametrul și lungimea portsculei, numărul de canale elicoidale, materialul muchiei și dacă așchiază până în centru. O portsculă poate fi și un corp modelat, un caroiaj (mesh) sau un profil desenat, iar verificările citesc atunci acel corp în locul unui simplu cilindru.

- **La găurire, capacitatea de a ajunge este verificată în momentul generării.** Un burghiu nu are voie să pătrundă în material mai adânc decât canalul său elicoidal util, iar portscula sa trebuie să nu atingă semifabricatul pe parcursul niciunei mișcări. În ambele cazuri, refuzul indică numele elementului în cauză, înainte ca traseul să poată ajunge la post-procesor.
- **Notele privind capacitatea de a ajunge la frezare** identifică un buzunar, o operație Adaptive sau Offset ori un contur 2D care așchiază mai adânc decât lungimea canalului elicoidal al sculei. Nota nu oprește prin ea însăși post-procesarea; acest lucru îl decid verificările de coliziune pentru coadă și portsculă.
- **Coliziunile sunt verificate pe programul simulat.** Simularea semnalează mișcările în care coada sau portscula trece prin material, în care o mișcare duce scula prin dispozitivul de prindere și în care o deplasare rapidă trece prin semifabricat. Mișcările semnalate sunt marcate în fereastra de vizualizare, iar un program cu semnalări nu este post-procesat. O mișcare este citită la înălțimea fiecăruia dintre punctele sale, inclusiv în cazul arcelor și elicelor: o retragere elicoidală sau o freză de filetat care urcă de la fundul unei găuri este indicată cu nume acolo unde coada sau portscula trece pe lângă un perete sub partea de sus a acestuia, iar un arc care coboară dincolo de un perete abia după ce l-a depășit nu este indicat.
- **Limitele mașinii pentru scule** (lungimea și diametrul sculei acceptate de magazie) sunt verificate pentru mașina montată atunci când aceasta le declară.

Ceea ce CamCraft nu are este un raport separat privind „cea mai mică rază interioară din această piesă în raport cu scula dumneavoastră”. O sculă prea mare pentru un colț lasă pur și simplu material acolo; **Deviate** arată materialul rămas, iar prelucrarea resturilor cu o sculă mai mică îl poate îndepărta.

Consultați [Operații](@/guide/operations/_index.md) și [glosarul](@/guide/reference/glossary.md) pentru termenii privind portscula și lungimea în consolă.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
