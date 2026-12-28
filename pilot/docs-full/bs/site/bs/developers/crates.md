+++
title = "Mapa crateova"
description = "Crateovi radnog prostora i kako zavise jedni od drugih."
weight = 1
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

CamCraft je Cargo radni prostor (workspace). Svaki crate pokriva jedno područje.

| Crate | Paket | Uloga |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Mreže, rezanje na slojeve, 2D regije, popravka mreže |
| `crates/cl` | `camcraft-cl` | Tok pomaka s položajima reznog alata (CL, cutter location) |
| `crates/tools` | `camcraft-tools` | Biblioteka alata i zakoni alata |
| `crates/motion` | `camcraft-motion` | Generatori putanja alata: 2D, 3D, bušenje, višeosna obrada, tokarenje |
| `crates/sim` | `camcraft-sim` | Simulacija pripremka i verifikator |
| `crates/simview` | `camcraft-simview` | Samostalni binarni program `camcraft-sim`: `cl` izvodi rez po CLFile datoteci u kvadru pripremka; `check` ocjenjuje 3-osnu G-kod datoteku koju je generisao postprocesor, u odnosu na datoteku mašine, postprocesor i pripremak. Opcija `window` dodaje `camcraft-sim-window`, koji tu provjeru prikazuje uz NC program |
| `crates/post` | `camcraft-post` | Mehanizam za `.cps` postprocesore i samostalni binarni program `post` |
| `crates/kernel` | `camcraft-kernel` | Spojni sloj prema B-rep kernelu: tanki trait `Kernel` (primitive, Booleove operacije, odmak, zaobljenja i skošenja, mjerenje) i testno okruženje koje poredi kandidatske mehanizme |
| `crates/gcode` | `camcraft-gcode` | Parser G-koda za 3-osno glodanje (RS-274/NGC, ISO 6983) u CL putanje alata |
| `crates/nclint` | `camcraft-nclint` | Provjerava G-kod koji je generisao postprocesor prema pravilima dijalekta upravljačke jedinice (JSON podaci koji se pozivaju na priručnike upravljačkih jedinica); tipizirane lint naredbe i CLI binarni program `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Tipovi faza jednog 2D planera putanje (regija, vodeće krive, kontrola opterećenja, redoslijed, povezni pomaci, ulaz i izlazak alata) i njihovi zakoni |
| `crates/gpu` | `camcraft-gpu` | Spojni sloj za GPU proračune bez prikaza: pravila za izbor uređaja, ispitivanje mogućnosti, rezervni rad na CPU-u |
| `crates/i18n` | `camcraft-i18n` | Jezici interfejsa: katalog, njegov parser i spojni sloj za pretragu `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Sistem dizajna ljuske aplikacije: tokeni i datoteke tema, provjere kontrasta, binarni program `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Model dokumenta na Flecs ECS svijetu, naredbe s poništavanjem i ponavljanjem, operacije, postprocesiranje, binarni program `camcraft-cli` i njegov MCP server |
| `crates/ui` | `camcraft-ui` | Desktop interfejs zasnovan na egui |
| `xtask` | `xtask` | Projektni alati: testne kapije, pakovanje i koraci izdavanja |

`assets/` sadrži postprocesore (`assets/posts/*.cps`), definicije mašina (`assets/machines/*.mch`), ikone interfejsa, fontove i teme. `testdata/` sadrži testne modele.

## Slojevitost

Slojevitost je stroga: **ui → app → flecs**. Paneli, widgeti i dijalozi korisničkog interfejsa nikada ne pristupaju ECS svijetu direktno; oni stavljaju naredbe u red, a samo naredbe i sistemi aplikacijskog sloja direktno pozivaju Flecs. ECS komponente deklarisane su na jednom mjestu, `crates/app/src/schema.rs`, i registruju se za svaki binarni program pri pokretanju.

## Oblik koda

- Izvorne datoteke ostaju ispod otprilike 400 linija; datoteka koja raste dijeli se po granici svog područja. Skripte postprocesora su izuzete: `.cps` datoteka je jedna skripta koju mehanizam postprocesora izvršava cijelu.
- Svaki modul počinje komentarom o porijeklu u jednoj liniji: šta implementira i iz kojeg je javnog izvora napisan.
- U jezgru koda nema pretpostavki specifičnih za platformu: isti izvorni kod gradi se na sistemima Windows, Linux i macOS.

## Nikada se ne rušiti, nikada ne zasjeći komad

Prvo pravilo projekta: izlaz je ispravan ili se odbija uz dijagnostičku poruku. `unwrap()`, `expect()` i `panic!()` ne koriste se izvan testova; greške se obrađuju ili prosljeđuju dalje. Degenerisani ulaz (trokuti nulte površine, oštećene STEP datoteke, besmislene tolerancije) daje jasnu grešku, a ne rušenje ili zamrzavanje programa. Sve što provjera kolizije ili simulacija označi kao nesigurno blokira izlaz postprocesora.

## Čista soba (clean room)

CamCraft ponovo implementira ponašanje vidljivo korisniku (tipove operacija, parametre, tok rada) na osnovu javne dokumentacije, standarda za G-kod (RS-274, ISO 6983) i priručnika za mašinsku obradu. Nikakav kod, tekst, ikone, biblioteke alata ni postprocesori proizvođača ne čitaju se niti kopiraju, a novi algoritmi za putanje alata pišu se na osnovu objavljene tehničke literature. Cijeli protokol nalazi se u `AGENTS.md`.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
