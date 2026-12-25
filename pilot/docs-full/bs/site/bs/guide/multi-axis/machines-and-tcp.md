+++
title = "Mašine, kinematika i TCP"
description = "Mašine tipa sto-sto, glava-glava i s glavom za zakretanje, koja ograničenja osa vrijede i šta svaki postprocesor radi s pomacima sa zakretanjem."
weight = 1
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Šta datoteka s opisom mašine govori CamCraftu

Stablo `parts` u datoteci s opisom mašine navodi svaku osu redoslijedom kojim se pomjera. Obrtni dio ima smjer `axis` (pravac oko kojeg se okreće), `travel` u stepenima i dijelove ispod sebe. Iz toga slijede tri stvari:

- **Da li mašina zakreće alat?** CamCraft na to odgovara geometrijski. Mašina može izvoditi zakretanje ako neka obrtna osa navodi smjer koji nije Z kolona. C sto (osa duž Z) ne zakreće ništa. Za obrtnu osu bez navedenog smjera smatra se da ne zakreće ništa: sposobnost mora biti navedena, nikada se ne pretpostavlja.
- **Da li obrtna osa okreće obradak ili alat?** Obrtna osa ispod koje se u stablu nalazi glava okreće alat; ona bez glave okreće obradak. [Provjera zakretanja pri indeksiranju](@/guide/multi-axis/checks.md) odnosi se samo na obrtne ose koje okreću obradak.
- **Koja ograničenja vrijede?** Hod svake obrtne ose ocjenjuje se za svaki pomak, a linearne ose ocjenjuju se prema vlastitim hodovima.

## Mašine sa stolom, glavom i glavom za zakretanje

- **Sto-sto ili samo sto (nagibni obrtni sto oslonjen na obje strane ili sto 4. ose).** Obrtna osa okreće obradak. Isporučene datoteke `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` i `haas-vf2-hrt210.mch` imaju po jedan A sto oko X. Primjer nagibnog obrtnog stola `ac-trunnion-mach4.mch` ima A oko X koji nosi C ploču; njegovi brojevi su izmišljeni. Dio stoji na obrtnoj osi, pa nulta tačka radnog predmeta mora ležati na središnjici obrtne ose (pogledajte [Indeksirana obrada](@/guide/multi-axis/indexed.md)).
- **Glava-glava ili glava za zakretanje.** Obrtne ose nose vreteno, pa dio ostaje nepomičan. Takva je `tilthead.mch`: A oko X, zatim B oko Y, zatim glava, svaka ograničena na -120..120 stepeni.
- **Glodačko-strugarski centar (pogonjeni rotirajući alati).** `millturn.mch` ima osu C oko Z. To je obrtna osa vretena za rad s pogonjenim alatima i rotacijsku obradu, a ne zakretanje.

Zašto je to važno:

- **Doseg.** Provjera mašine ocjenjuje izračunate uglove obrtnih osa prema njihovim hodovima, a linearne pomake prema njihovim hodovima.
- **Koja ograničenja vrijede.** Mašina čija je jedina obrtna osa oko X ocjenjuje se preko ose alata: zadani položaj kao što je A0 B180 tumači se kao njegov A180. Za podržani lanac A-oko-X i B-oko-Y, CamCraft rješava uglove zglobova redoslijedom koji navodi datoteka s opisom mašine. Postprocesor, provjera hoda i reprodukcija koriste to isto rješenje.
- **Singulariteti i promjene grane.** Podržani A/B rješavač zadržava prethodno stanje zglobova i odbija rezni pomak koji zahtijeva prebacivanje na drugu granu. Ovo nije model dinamike obrtnih osa svake upravljačke jedinice. Provjerite program u simulaciji upravljačke jedinice i provjerite stvarna ograničenja mašine.

## TCP, RTCP i bez TCP-a

TCP (naziva se i RTCP ili TCPM) je režim upravljačke jedinice u kojem je programirana tačka vrh alata, a upravljačka jedinica pomjera linearne ose tako da vrh ostane na putanji dok se obrtne ose okreću. Bez njega program mora sadržavati kompenzacijske linearne pomake. `tormach.cps` i `haas.cps` izračunavaju ih za A sto oko X. `mach4.cps` podržava indeksiranu obradu na AC nagibnom obrtnom stolu; istovremeno kretanje obrtnih osa odbija.

Postprocesor čita `machine.rtcp` iz datoteke s opisom mašine (true kada obrtna osa navodi smjer izvan Z) i radi sljedeće:

| Pokretanje postprocesora | Pomaci sa zakretanjem |
|---|---|
| `fanuc.cps` | Kada je `machine.rtcp` true, aktivira `G43.4 H<tool>` jednom po alatu i modalno ispisuje riječi obrtnih osa. Odbija (upozorenje koje se broji, postprocesor blokiran) zakretanje na mašini bez obrtne ose za zakretanje, slovo za koje mašina ne navodi obrtnu osu, zakretanje unutar grupe fiksnog ciklusa i samostalnu obrtnu osu navedenu duž -X. |
| `doosan-dnm.cps` | Ista `G43.4` putanja kada je `machine.rtcp` true. Kada je false, putanja bez TCP-a indeksira samo A sto: potrebni su joj kodovi za stegu i otpuštanje stege obrtne ose, deklarisani u opcijama mašine ili postprocesora, a B ili C riječi odbija. |
| `tormach.cps` | Bez TCP-a. A sto oko X indeksira se između operacija; A osa koja se okreće unutar operacije zapisuje se u `G93` s X Y Z pomacima koje izračunava postprocesor. Pogledajte [Indeksirana obrada](@/guide/multi-axis/indexed.md) i [Kontinuirana obrada s 4 ose](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Bez TCP-a. A sto oko X indeksira se između operacija; A osa koja se okreće unutar operacije zapisuje se u `G93` s X Y Z pomacima koje izračunava postprocesor; svako drugo zakretanje se odbija. Pogledajte [Indeksirana obrada](@/guide/multi-axis/indexed.md) i [Kontinuirana obrada s 4 ose](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Bez TCP-a. Indeksira AC nagibni obrtni sto tipa sto-sto s izmjerenim podacima o tačkama okretanja. Istovremeno kretanje obrtnih osa odbija. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Odbijaju svaki pomak sa zakretanjem: ovi postprocesori nemaju RTCP izlaz. |
| `carvera.cps` | Odbija svaki pomak sa zakretanjem: postprocesor je 3-osni. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprocesori za strug; `fanuc-lathe.cps` obrađuje sekcije pogonjenih alata s C osom i odbija A/B riječi. |

Odbijeno zakretanje je upozorenje koje se broji i koje blokira postprocesor, tako da ne može neprimjetno dospjeti u datoteku.

### Kada vaša upravljačka jedinica nema TCP

Koristite postprocesor koji podržava stvarnu konfiguraciju mašine. Bez TCP-a, `tormach.cps` i `haas.cps` podržavaju kontinuiranu obradu A-oko-X, dok `mach4.cps` podržava samo indeksiranu AC obradu. Nemojte te režime proširivati na drugi raspored obrtnih osa.

Na putanji bez TCP-a u `doosan-dnm.cps`, prvo indeksiranje ispisuje se izričito čak i kada je A0, uključujući i nakon izmjene alata. Postprocesoru su potrebni deklarisani kodovi za stegu i otpuštanje stege obrtne ose. Provjerite zahtjeve odabranog postprocesora prije nego što upotrijebite njegov izlaz.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
