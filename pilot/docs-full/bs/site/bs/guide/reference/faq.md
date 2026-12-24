+++
title = "Česta pitanja"
description = "Brzi odgovori i gdje pronaći pomoć."
weight = 7
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## CamCraft se ne pokreće u Windowsu ili mi se računar zamrzava. Šta da pokušam?

Počnite od stranice [Rješavanje problema u Windowsu](@/guide/reference/windows-troubleshooting.md). Ona objašnjava opcije grafičkog pozadinskog sistema, provjere za računar koji se zamrzava i šta navesti u prijavi problema. Ako CamCraft prikaže poruku o odbijanju, potražite je na stranici [Rješavanje problema](@/guide/reference/troubleshooting.md).

## Moj postprocesirani program izgleda pogrešno u online pregledniku G-koda

Prvo uporedite program s prikazom putanje alata u CamCraftu. Ako prikaz putanje alata izgleda ispravno, provjerite postavke svog preglednika prije nego što prijavite grešku postprocesora:

- **Način rada za strug ili prečnik**: isključite način rada za strug/prečnik za programe glodanja (na primjer, **Diameter Mode (Lathe)** u programu NC Viewer prepolovljuje X vrijednosti i izobličuje lukove).
- **Jedinice**: uskladite jedinice preglednika (`mm` ili `inch`) s izlazom svog postprocesora.
- **Način zadavanja središta luka**: uskladite `G90.1` (apsolutno) ili `G91.1` (inkrementalno) s onim što postprocesor ispisuje.

Ako program i nakon provjere tih postavki izgleda pogrešno, u prijavu greške uključite naziv postprocesora, datoteku projekta i postprocesirani G-kod.

<a id="support-camcraft"></a>

## Podržite CamCraft

Podržite CamCraft putem usluge [GitHub Sponsors](https://github.com/sponsors/NeoTech) ili uplatite [donaciju na Ko-fi](https://ko-fi.com/camcraft).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
