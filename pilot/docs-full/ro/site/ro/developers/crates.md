+++
title = "Harta crate-urilor"
description = "Crate-urile din workspace și dependențele dintre ele."
weight = 1
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

CamCraft este un workspace Cargo. Fiecare crate se ocupă de un singur domeniu.

| Crate | Pachet | Rol |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Caroiaje, secționare în felii, regiuni 2D, repararea caroiajelor |
| `crates/cl` | `camcraft-cl` | Fluxul de mișcări ale poziției sculei (CL, cutter location) |
| `crates/tools` | `camcraft-tools` | Biblioteca de scule și legile sculelor |
| `crates/motion` | `camcraft-motion` | Generatoare de trasee de sculă: 2D, 3D, găurire, prelucrare pe mai multe axe, strunjire |
| `crates/sim` | `camcraft-sim` | Simularea semifabricatului și verificatorul |
| `crates/simview` | `camcraft-simview` | Executabilul de sine stătător `camcraft-sim`: `cl` execută așchierea unui CLFile într-un semifabricat paralelipipedic; `check` evaluează un fișier G-code pe 3 axe generat de post-procesor în raport cu un fișier de mașină, un post-procesor și semifabricat. Funcționalitatea `window` adaugă `camcraft-sim-window`, care afișează acea verificare alături de program |
| `crates/post` | `camcraft-post` | Motorul de post-procesare `.cps` și executabilul de sine stătător `post` |
| `crates/kernel` | `camcraft-kernel` | Interfața de separare a nucleului B-rep: un trait `Kernel` subțire (primitive, operații booleene, offset, racordări și teșiri, măsurare) și bancul de test care compară motoarele candidate |
| `crates/gcode` | `camcraft-gcode` | Analizor de G-code pentru frezare pe 3 axe (RS-274/NGC, ISO 6983) care îl transformă în trasee de sculă CL |
| `crates/nclint` | `camcraft-nclint` | Verifică G-code-ul generat de post-procesor în raport cu regulile de dialect ale sistemului de control (date JSON care citează manualele sistemelor de control); comenzi lint tipizate și executabilul CLI `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Tipurile de etape ale unui planificator de traseu 2D (regiune, curbe de ghidare, controlul încărcării, ordine, legătură, intrare și ieșire) și legile lor |
| `crates/gpu` | `camcraft-gpu` | Interfața de separare pentru calculul pe GPU fără afișaj: politica privind dispozitivele, detectarea capabilităților, revenirea la CPU |
| `crates/i18n` | `camcraft-i18n` | Limbile interfeței: catalogul, analizorul acestuia și interfața de căutare `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Sistemul de design al interfeței aplicației: variabilele și fișierele de temă, verificările de contrast, executabilul `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Modelul de document pe o lume ECS Flecs, comenzi cu anulare/refacere, operații, post-procesare, executabilul `camcraft-cli` și serverul său MCP |
| `crates/ui` | `camcraft-ui` | Interfața desktop egui |
| `xtask` | `xtask` | Instrumentele proiectului: porțile de testare, pașii de împachetare și de lansare |

`assets/` conține post-procesoarele (`assets/posts/*.cps`), definițiile de mașini (`assets/machines/*.mch`), pictogramele interfeței, fonturile și temele. `testdata/` conține modelele de test.

## Stratificare

Stratificarea este strictă: **ui → app → flecs**. Panourile, widgeturile și dialogurile din interfață nu accesează niciodată direct lumea ECS; ele pun comenzi în coadă și numai comenzile și sistemele din stratul app fac apeluri Flecs directe. Componentele ECS sunt declarate într-un singur loc, `crates/app/src/schema.rs`, și sunt înregistrate pentru fiecare executabil la pornire.

## Structura codului

- Fișierele sursă rămân sub aproximativ 400 de linii; un fișier care crește este împărțit după limitele domeniului său. Scripturile post-procesoarelor sunt exceptate: un fișier `.cps` este un singur script pe care motorul de post-procesare îl rulează în întregime.
- Fiecare modul începe cu un comentariu de proveniență pe un singur rând: ce implementează și din ce sursă publică a fost scris.
- Fără presupuneri specifice unei platforme în codul de bază: aceeași sursă se compilează pe Windows, Linux și macOS.

## Niciodată cădere a programului, niciodată supraașchiere

Prima regulă a proiectului: rezultatul este corect sau este refuzat cu un diagnostic. `unwrap()`, `expect()` și `panic!()` nu se folosesc în afara testelor; erorile sunt tratate sau propagate. Datele de intrare degenerate (triunghiuri cu arie zero, fișiere STEP defecte, toleranțe absurde) produc un mesaj de eroare clar, nu o cădere sau o înghețare a programului. Orice element pe care o verificare a coliziunilor sau simularea îl semnalează ca nesigur blochează post-procesarea.

## Dezvoltare „clean room”

CamCraft reimplementează comportamentul vizibil pentru utilizator (tipuri de operații, parametri, flux de lucru) pe baza documentației publice, a standardelor G-code (RS-274, ISO 6983) și a manualelor de prelucrare. Nu se citesc și nu se copiază cod, texte, pictograme, biblioteci de scule sau post-procesoare ale producătorilor, iar algoritmii noi de trasee de sculă sunt scriși pe baza literaturii tehnice publicate. Protocolul complet se află în `AGENTS.md`.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
