+++
title = "Crate karte"
description = "Darbvietas crate pakotnes un to savstarpējās atkarības."
weight = 1
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

CamCraft ir Cargo darbvieta. Katra crate pakotne atbild par vienu jomu.

| Crate | Pakotne | Uzdevums |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Režģi, sagriešana slāņos, 2D apgabali, režģu labošana |
| `crates/cl` | `camcraft-cl` | Griezēja pozīciju (CL) kustību plūsma |
| `crates/tools` | `camcraft-tools` | Instrumentu bibliotēka un instrumentu likumsakarības |
| `crates/motion` | `camcraft-motion` | Instrumenta trajektorijas ģeneratori: 2D, 3D, urbšana, daudzasu apstrāde, virpošana |
| `crates/sim` | `camcraft-sim` | Sagataves simulācija un verifikators |
| `crates/simview` | `camcraft-simview` | Atsevišķā programma `camcraft-sim`: `cl` apstrādā CLFile sagataves paralēlskaldnī; `check` novērtē postprocesora izvadītu 3 asu G koda failu, salīdzinot to ar darbgalda apraksta failu, postprocesoru un sagatavi. Funkcija `window` pievieno `camcraft-sim-window`, kas rāda šo pārbaudi blakus programmai |
| `crates/post` | `camcraft-post` | `.cps` postprocesoru dzinis un atsevišķā programma `post` |
| `crates/kernel` | `camcraft-kernel` | B-rep kodola saskarne: neliels `Kernel` trait (primitīvi, Būla operācijas, nobīde, noapaļojumi un pārejas, mērīšana) un testēšanas stends, kas salīdzina kandidātu dziņus |
| `crates/gcode` | `camcraft-gcode` | 3 asu frēzēšanas G koda (RS-274/NGC, ISO 6983) parsētājs, kas to pārvērš CL instrumenta trajektorijās |
| `crates/nclint` | `camcraft-nclint` | Pārbauda postprocesora izvadīto G kodu pēc vadības sistēmu dialektu noteikumiem (JSON dati ar atsaucēm uz vadības sistēmu rokasgrāmatām); tipizētas lint komandas un `nclint` komandrindas programma |
| `crates/pathkernel` | `camcraft-pathkernel` | Viena 2D trajektorijas plānotāja posmu tipi (apgabals, vadošās līknes, slodzes vadība, secība, savienojošās kustības, ieiešana un atvirzīšana) un to likumsakarības |
| `crates/gpu` | `camcraft-gpu` | GPU skaitļošanas saskarne bez grafiskā loga: ierīču izvēles politika, iespēju pārbaude, rezerves izpilde uz CPU |
| `crates/i18n` | `camcraft-i18n` | Saskarnes valodas: katalogs, tā parsētājs un `tr!` meklēšanas saskarne |
| `crates/ui-kit` | `camcraft-ui-kit` | Čaulas dizaina sistēma: motīvu mainīgie un faili, kontrasta pārbaudes, binārais fails `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Dokumenta modelis Flecs ECS pasaulē, komandas ar atsaukšanu un atkārtošanu, operācijas, postprocesēšana, programma `camcraft-cli` un tās MCP serveris |
| `crates/ui` | `camcraft-ui` | egui darbvirsmas saskarne |
| `xtask` | `xtask` | Projekta rīki: testu pārbaudes vārti, pakotņu veidošana un laidiena soļi |

`assets/` satur postprocesorus (`assets/posts/*.cps`), darbgaldu definīcijas (`assets/machines/*.mch`), UI ikonas, fontus un motīvus. `testdata/` satur testa modeļus.

## Slāņu uzbūve

Slāņu uzbūve ir stingra: **ui → app → flecs**. UI paneļi, logrīki un dialoglodziņi nekad tieši nepiekļūst ECS pasaulei; tie ievieto komandas rindā, un tiešus Flecs izsaukumus veic tikai lietotnes slāņa komandas un sistēmas. ECS komponentes ir deklarētas vienā vietā, `crates/app/src/schema.rs`, un startēšanas laikā tiek reģistrētas katrai programmai.

## Koda uzbūve

- Pirmkoda faili nepārsniedz aptuveni 400 rindas; augošu failu sadala pa tā tēmas robežu. Postprocesoru skripti ir izņēmums: `.cps` fails ir viens skripts, ko postprocesora dzinis izpilda veselu.
- Katrs modulis sākas ar vienas rindas komentāru par izcelsmi: ko tas īsteno un pēc kāda publiska avota tas uzrakstīts.
- Pamata kodā nav platformai specifisku pieņēmumu: viens un tas pats pirmkods tiek kompilēts operētājsistēmās Windows, Linux un macOS.

## Nekad neavarēt, nekad neiegriezties detaļā

Projekta pirmais noteikums: izvade ir pareiza vai arī tiek noraidīta ar diagnostikas ziņojumu. `unwrap()`, `expect()` un `panic!()` ārpus testiem neizmanto; kļūdas apstrādā vai nodod tālāk. Deģenerēti ievaddati (nulles laukuma trijstūri, bojāti STEP faili, bezjēdzīgas pielaides) izraisa skaidru kļūdas ziņojumu, nevis avāriju vai uzkāršanos. Viss, ko sadursmju pārbaude vai simulācija atzīmē kā nedrošu, bloķē postprocesēšanu ar postprocesoru.

## Tīrās telpas princips

CamCraft no jauna īsteno lietotājam redzamo darbību (operāciju tipus, parametrus, darba gaitu) pēc publiskas dokumentācijas, G koda standartiem (RS-274, ISO 6983) un mehāniskās apstrādes rokasgrāmatām. Ražotāju kods, teksts, ikonas, instrumentu bibliotēkas un postprocesori netiek ne lasīti, ne kopēti, un jaunus instrumenta trajektorijas algoritmus raksta pēc publicētas tehniskās literatūras. Pilns protokols ir failā `AGENTS.md`.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
