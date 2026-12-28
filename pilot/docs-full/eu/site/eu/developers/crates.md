+++
title = "Crate-en mapa"
description = "Lan-eremuko crate-ak eta nola dauden elkarren mende."
weight = 1
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

CamCraft Cargo lan-eremu bat da. Crate bakoitzak ardura bakarra du.

| Crate | Paketea | Eginkizuna |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Sareak, geruzatan ebakitzea, 2D eskualdeak, sareen konponketa |
| `crates/cl` | `camcraft-cl` | Ebakitzailearen kokapenaren (CL) mugimendu-fluxua |
| `crates/tools` | `camcraft-tools` | Erreminten liburutegia eta erremintaren legeak |
| `crates/motion` | `camcraft-motion` | Erremintaren ibilbideen sortzaileak: 2D, 3D, zulaketa, ardatzaniztuna, torneaketa |
| `crates/sim` | `camcraft-sim` | Pieza gordinaren simulazioa eta egiaztatzailea |
| `crates/simview` | `camcraft-simview` | `camcraft-sim` bitar autonomoa: `cl` aginduak CLFile baten ebaketa egiten du kutxa formako pieza gordin batean; `check` aginduak post-prozesatutako 3 ardatzeko G kode fitxategi bat ebaluatzen du makina-fitxategi, postprozesatzaile eta pieza gordin baten arabera. `window` eginbideak `camcraft-sim-window` gehitzen du, egiaztapen hori CNC programaren ondoan erakusten duena |
| `crates/post` | `camcraft-post` | `.cps` postprozesatzaileen motorra eta `post` bitar autonomoa |
| `crates/kernel` | `camcraft-kernel` | B-rep nukleoaren juntura: `Kernel` trait mehe bat (primitiboak, eragiketa boolearrak, desplazamendua, gainazalen arteko trantsizio biribilduak (blends), neurketa) eta motor hautagaiak alderatzen dituen proba-bankua |
| `crates/gcode` | `camcraft-gcode` | 3 ardatzeko fresaketako G kodearen (RS-274/NGC, ISO 6983) analizatzailea, CL erremintaren ibilbide bihurtzen duena |
| `crates/nclint` | `camcraft-nclint` | Post-prozesatutako G kodea zenbakizko kontrolen dialektoen arauen arabera egiaztatzen du (kontrolen eskuliburuak aipatzen dituzten JSON datuak); lint komando tipatuak eta `nclint` CLI bitarra |
| `crates/pathkernel` | `camcraft-pathkernel` | 2D ibilbide-planifikatzaile baten etapa-motak (eskualdea, kurba gidariak, kargaren kontrola, ordena, lotura, sarrera eta irteera) eta haien legeak |
| `crates/gpu` | `camcraft-gpu` | Pantailarik gabeko GPU konputazioaren juntura: gailu-politika, gaitasunen detekzioa, CPUra itzultzea |
| `crates/i18n` | `camcraft-i18n` | Interfazearen hizkuntzak: katalogoa, haren analizatzailea eta `tr!` bilaketaren juntura |
| `crates/ui-kit` | `camcraft-ui-kit` | Aplikazio-inguratzailearen (shell) diseinu-sistema: gaiaren tokenak eta fitxategiak, kontraste-egiaztapenak, `ui-kit-gallery` bitarra |
| `crates/app` | `camcraft-app` | Dokumentu-eredua Flecs ECS mundu batean, desegin/berregin aukera duten komandoak, eragiketak, post-prozesatzea, `camcraft-cli` bitarra eta haren MCP zerbitzaria |
| `crates/ui` | `camcraft-ui` | egui mahaigaineko interfazea |
| `xtask` | `xtask` | Proiektuaren tresneria: proba-ateak, paketatze- eta argitalpen-urratsak |

`assets/` karpetak postprozesatzaileak (`assets/posts/*.cps`), makinen definizioak (`assets/machines/*.mch`), interfazearen ikonoak, letra-tipoak eta gaiak ditu. `testdata/` karpetak proba-ereduak ditu.

## Geruzak

Geruzen banaketa zorrotza da: **ui → app → flecs**. Interfazeko panelek, widgetek eta elkarrizketa-koadroek ez dute inoiz ECS mundua zuzenean ukitzen; komandoak ilaran jartzen dituzte, eta app geruzako komandoek eta sistemek soilik egiten dituzte Flecs dei gordinak. ECS osagaiak leku bakarrean deklaratzen dira, `crates/app/src/schema.rs` fitxategian, eta bitar guztietan erregistratzen dira abiaraztean.

## Kodearen egitura

- Iturburu-fitxategiek 400 lerro inguru baino gutxiago izaten dituzte; hazten ari den fitxategi bat bere domeinuaren junturatik zatitzen da. Postprozesatzaileen scriptak salbuetsita daude: `.cps` fitxategi bat postprozesatzaileen motorrak osorik exekutatzen duen script bakarra da.
- Modulu bakoitza jatorria adierazten duen lerro bakarreko iruzkin batekin hasten da: zer inplementatzen duen eta zein iturri publikotatik idatzi den.
- Nukleoko kodean ez dago plataformaren araberako suposiziorik: iturburu bera Windows, Linux eta macOS sistemetan konpilatzen da.

## Inoiz ez kraskatu, inoiz ez ebaki piezan nahi gabe

Proiektuaren lehen araua: irteera zuzena da, edo diagnostiko batekin baztertzen da. `unwrap()`, `expect()` eta `panic!()` ez dira probetatik kanpo erabiltzen; erroreak kudeatu edo hedatu egiten dira. Sarrera endekatuak (zero azalerako triangeluak, hondatutako STEP fitxategiak, zentzurik gabeko tolerantziak) errore garbi bat ematen du, ez kraskadura edo blokeorik. Talka-egiaztapen batek edo simulazioak ez-segurutzat markatzen duen edozerk post-prozesatzea blokeatzen du.

## Gela garbia

CamCraft-ek erabiltzaileak ikusten duen portaera (eragiketa motak, parametroak, lan-fluxua) berriro inplementatzen du dokumentazio publikotik, G kodearen estandarretatik (RS-274, ISO 6983) eta mekanizazio-eskuliburuetatik abiatuta. Ez da saltzaileen kode, testu, ikono, erreminta-liburutegi edo postprozesatzailerik irakurtzen edo kopiatzen, eta erremintaren ibilbideen algoritmo berriak argitaratutako literatura teknikotik abiatuta idazten dira. Protokolo osoa `AGENTS.md` fitxategian dago.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
