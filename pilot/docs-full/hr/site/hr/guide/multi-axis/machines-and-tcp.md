+++
title = "Strojevi, kinematika i TCP"
description = "Strojevi tipa stol-stol, glava-glava i s nagibnom glavom, koje granice osi vrijede i što svaki postprocesor radi s gibanjima s nagibom."
weight = 1
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Što datoteka s opisom stroja govori CamCraftu

Stablo `parts` u datoteci s opisom stroja navodi svaku os redoslijedom kojim se giba. Rotacijski dio ima smjer `axis` (pravac oko kojeg se okreće), `travel` u stupnjevima i dijelove ispod sebe. Iz toga slijede tri stvari:

- **Naginje li stroj alat?** CamCraft na to odgovara geometrijski. Stroj može naginjati ako neka rotacijska os ima navedeni smjer koji nije stupac Z. Stol C (os uzduž Z) ne naginje ništa. Za rotacijsku os bez navedenog smjera smatra se da ne naginje ništa: sposobnost mora biti navedena, nikad se ne pretpostavlja.
- **Okreće li rotacijska os obradak ili alat?** Rotacijska os koja u stablu ispod sebe ima glavu okreće alat; ona bez glave okreće obradak. [Provjera zakretanja](@/guide/multi-axis/checks.md) primjenjuje se samo na rotacijske osi koje okreću obradak.
- **Koje granice vrijede?** Hod svake rotacijske osi ocjenjuje se za svako gibanje, a linearne osi ocjenjuju se prema vlastitim hodovima.

## Strojevi s rotacijskim osima u stolu, u glavi i s nagibnom glavom

- **Stol-stol ili samo stol (nagibni okretni stol ili stol 4. osi).** Rotacijska os okreće obradak. Isporučene datoteke `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` i `haas-vf2-hrt210.mch` imaju po jedan stol A oko X. Primjer nagibnog okretnog stola `ac-trunnion-mach4.mch` ima os A oko X koja nosi okretnu ploču C; njegovi su brojevi izmišljeni. Izradak sjedi na rotacijskoj osi, pa nultočka obratka mora ležati na središnjici rotacijske osi (vidi [Indeksirana obrada](@/guide/multi-axis/indexed.md)).
- **Glava-glava ili nagibna glava.** Rotacijske osi nose glavno vreteno, pa izradak miruje. Takav je `tilthead.mch`: A oko X, zatim B oko Y, zatim glava, a svaka je os ograničena na -120..120 stupnjeva.
- **Tokarsko-glodački centar (pogonjeni alati).** `millturn.mch` ima os C oko Z. To je rotacijska os vretena za rad s pogonjenim alatima i rotacijsku obradu, a ne nagib.

Zašto je to važno:

- **Doseg.** Provjera stroja ocjenjuje izračunate kutove rotacijskih osi prema njihovim hodovima, a linearna gibanja prema njihovim hodovima.
- **Koje granice vrijede.** Stroj čija je jedina rotacijska os oko X ocjenjuje se preko osi alata: zadana orijentacija kao što je A0 B180 čita se kao njegov A180. Za podržani lanac A oko X i B oko Y CamCraft izračunava kutove zglobova redoslijedom koji navodi datoteka s opisom stroja. Postprocesor, provjera hoda i reprodukcija koriste to isto rješenje.
- **Singulariteti i promjene grane rješenja.** Podržani algoritam za A/B zadržava prethodno stanje zglobova i odbija rezno gibanje koje zahtijeva prelazak na drugu granu rješenja. To nije model dinamike rotacijskih osi svake upravljačke jedinice. Isprobajte program u simulaciji upravljačke jedinice i provjerite stvarne granice stroja.

## TCP, RTCP i rad bez TCP-a

TCP (zvan i RTCP ili TCPM) način je rada upravljačke jedinice u kojem je programirana točka vrh alata, a upravljačka jedinica giba linearne osi tako da vrh ostane na putanji alata dok se rotacijske osi okreću. Bez toga program mora sadržavati kompenzacijska linearna gibanja. `tormach.cps` i `haas.cps` izračunavaju ih za stol A oko X. `mach4.cps` podržava indeksiranu obradu na nagibnom okretnom stolu AC; odbija istodobno rotacijsko gibanje.

Postprocesor čita `machine.rtcp` iz datoteke s opisom stroja (istinito kada rotacijska os ima navedeni smjer koji odstupa od Z) i radi sljedeće:

| Postprocesiranje | Gibanja s nagibom |
|---|---|
| `fanuc.cps` | Kada je `machine.rtcp` istinito, aktivira `G43.4 H<tool>` jednom po alatu i modalno zapisuje riječi rotacijskih osi. Odbija (upozorenje koje se broji, postprocesiranje blokirano) nagib na stroju bez nagibne rotacijske osi, slovo za koje stroj ne navodi rotacijsku os, nagib unutar skupine ugrađenog ciklusa obrade i jedinu rotacijsku os navedenu uzduž -X. |
| `doosan-dnm.cps` | Isti način rada s `G43.4` kada je `machine.rtcp` istinito. Kada je neistinito, način rada postprocesora bez TCP-a zakreće samo stol A: potrebni su mu kodovi za stezanje i otpuštanje rotacijske osi koje deklarira stroj ili koji su deklarirani u opcijama postprocesora, a riječi B ili C odbija. |
| `tormach.cps` | Nema TCP-a. Stol A oko X zakreće se na zadani kut između operacija; os A koja se okreće unutar operacije zapisuje se u `G93` s gibanjima X Y Z koja izračunava postprocesor. Vidi [Indeksirana obrada](@/guide/multi-axis/indexed.md) i [Kontinuirana obrada s 4 osi](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Nema TCP-a. Stol A oko X zakreće se na zadani kut između operacija; os A koja se okreće unutar operacije zapisuje se u `G93` s gibanjima X Y Z koja izračunava postprocesor; svaki drugi nagib odbija se. Vidi [Indeksirana obrada](@/guide/multi-axis/indexed.md) i [Kontinuirana obrada s 4 osi](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Nema TCP-a. Indeksira nagibni okretni stol AC tipa stol-stol s izmjerenim podacima o središtima zakretanja. Odbija istodobno rotacijsko gibanje. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Odbijaju svako gibanje s nagibom: ovi postprocesori nemaju RTCP izlaz. |
| `carvera.cps` | Odbija svako gibanje s nagibom: postprocesor je 3-osni. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprocesori za tokarilice; `fanuc-lathe.cps` obrađuje dijelove programa s pogonjenim alatom i osi C, a odbija riječi A/B. |

Odbijeni nagib upozorenje je koje se broji i blokira postprocesiranje, pa ne može neprimjetno završiti u datoteci.

### Kada vaša upravljačka jedinica nema TCP

Upotrijebite postprocesor koji podržava stvarnu konfiguraciju stroja. Bez TCP-a `tormach.cps` i `haas.cps` podržavaju kontinuiranu obradu s osi A oko X, a `mach4.cps` podržava samo indeksiranu obradu s osima AC. Nemojte te načine rada proširivati na drugačiji raspored rotacijskih osi.

U načinu rada bez TCP-a postprocesora `doosan-dnm.cps` prvo se zakretanje zapisuje izričito čak i kada je A0, uključujući i nakon izmjene alata. Postprocesoru trebaju deklarirani kodovi za stezanje i otpuštanje rotacijske osi. Prije upotrebe izlaza odabranog postprocesora provjerite njegove zahtjeve.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
