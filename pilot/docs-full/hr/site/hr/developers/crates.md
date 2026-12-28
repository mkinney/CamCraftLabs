+++
title = "Karta crateova"
description = "Crateovi radnog prostora i kako ovise jedni o drugima."
weight = 1
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

CamCraft je Cargo radni prostor. Svaki crate pokriva jedno područje.

| Crate | Paket | Uloga |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Mreže, rezanje na slojeve, 2D područja, popravak mreže |
| `crates/cl` | `camcraft-cl` | Tok pomaka s položajima rezača (CL) |
| `crates/tools` | `camcraft-tools` | Biblioteka alata i zakonitosti alata |
| `crates/motion` | `camcraft-motion` | Generatori putanja alata: 2D, 3D, bušenje, višeosna obrada, tokarenje |
| `crates/sim` | `camcraft-sim` | Simulacija pripremka i verifikator |
| `crates/simview` | `camcraft-simview` | Samostalni izvršni program `camcraft-sim`: `cl` izvodi rezanje prema CLFile datoteci u kvadru pripremka; `check` ocjenjuje postprocesiranu G-kod datoteku za 3 osi u odnosu na datoteku s opisom stroja, postprocesor i pripremak. Opcija `window` dodaje `camcraft-sim-window`, koji tu provjeru prikazuje uz NC program |
| `crates/post` | `camcraft-post` | Pogon za `.cps` postprocesore i samostalni izvršni program `post` |
| `crates/kernel` | `camcraft-kernel` | Spojno mjesto prema B-rep jezgri: tanki trait `Kernel` (primitivi, booleove operacije, odmak, zaobljeni prijelazi, mjerenje) i ispitni stol koji uspoređuje moguće jezgre |
| `crates/gcode` | `camcraft-gcode` | Parser G-koda za glodanje s 3 osi (RS-274/NGC, ISO 6983) u CL putanje alata |
| `crates/nclint` | `camcraft-nclint` | Provjerava postprocesirani G-kod prema pravilima dijalekta upravljačke jedinice (JSON podaci koji navode priručnike upravljačkih jedinica); tipizirane lint naredbe i CLI izvršni program `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Tipovi faza jednog planera 2D putanje alata (područje, vodeće krivulje, kontrola opterećenja, redoslijed, spojni pomak, ulaz i izlaz) i njihove zakonitosti |
| `crates/gpu` | `camcraft-gpu` | Spojno mjesto za GPU izračune bez prikaza: pravila za uređaje, ispitivanje mogućnosti, pričuvni rad na CPU-u |
| `crates/i18n` | `camcraft-i18n` | Jezici sučelja: katalog, njegov parser i spojno mjesto za dohvat `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Sustav dizajna ljuske aplikacije: tokeni i datoteke tema, provjere kontrasta, izvršni program `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Model dokumenta na Flecs ECS svijetu, naredbe s poništavanjem i ponavljanjem, operacije, postprocesiranje, izvršni program `camcraft-cli` i njegov MCP poslužitelj |
| `crates/ui` | `camcraft-ui` | Desktop sučelje izrađeno u eguiju |
| `xtask` | `xtask` | Pomoćni programi projekta: testne provjere, koraci pakiranja i izdavanja |

`assets/` sadrži postprocesore (`assets/posts/*.cps`), definicije strojeva (`assets/machines/*.mch`), ikone sučelja, fontove i teme. `testdata/` sadrži testne modele.

## Slojevitost

Slojevitost je stroga: **ui → app → flecs**. Paneli, widgeti i dijalozi korisničkog sučelja nikad ne pristupaju izravno ECS svijetu; oni stavljaju naredbe u red, a izravne pozive prema Flecsu rade samo naredbe i sustavi aplikacijskog sloja. ECS komponente deklarirane su na jednom mjestu, `crates/app/src/schema.rs`, i registriraju se za svaki izvršni program pri pokretanju.

## Oblik koda

- Izvorne datoteke ostaju ispod otprilike 400 redaka; datoteka koja raste dijeli se po granici svojeg područja. Skripte postprocesora izuzete su: datoteka `.cps` jedna je skripta koju pogon postprocesora izvršava u cijelosti.
- Svaki modul počinje komentarom o podrijetlu u jednom retku: što implementira i prema kojem je javnom izvoru napisan.
- U jezgrenom kodu nema pretpostavki specifičnih za platformu: isti se izvorni kod prevodi na sustavima Windows, Linux i macOS.

## Nikad rušenje programa, nikad zarezivanje u dio

Prvo pravilo projekta: izlaz je ispravan ili se odbija uz dijagnostičku poruku. `unwrap()`, `expect()` i `panic!()` ne koriste se izvan testova; greške se obrađuju ili prosljeđuju dalje. Degenerirani ulaz (trokuti površine nula, oštećene STEP datoteke, besmislene tolerancije) daje jasnu grešku, a ne rušenje ili zamrzavanje programa. Sve što provjera sudara ili simulacija označi kao nesigurno blokira postprocesiranje.

## Čista soba (clean room)

CamCraft ponovno implementira ponašanje vidljivo korisniku (vrste operacija, parametre, tijek rada) prema javnoj dokumentaciji, standardima za G-kod (RS-274, ISO 6983) i strojarskim priručnicima za obradu. Ne čitaju se niti kopiraju kod, tekst, ikone, biblioteke alata ni postprocesori proizvođača, a novi algoritmi za putanje alata pišu se prema objavljenoj stručnoj literaturi. Cjeloviti protokol nalazi se u datoteci `AGENTS.md`.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
