+++
title = "Česta pitanja"
description = "Brzi odgovori i gdje pronaći pomoć."
weight = 7
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## CamCraft se ne pokreće na Windowsu ili se moje računalo zamrzava. Što da pokušam?

Počnite sa stranicom [Rješavanje problema u Windowsu](@/guide/reference/windows-troubleshooting.md). Ona objašnjava mogućnosti odabira sustava za grafički prikaz (graphics backend), provjere za računalo koje se zamrzava i što uključiti u prijavu problema. Ako CamCraft prikaže poruku o odbijanju, potražite je na stranici [Rješavanje problema](@/guide/reference/troubleshooting.md).

## Moj postprocesirani program izgleda pogrešno u internetskom pregledniku G-koda

Najprije usporedite program s prikazom putanje alata u CamCraftu. Ako prikaz putanje alata izgleda ispravno, provjerite postavke preglednika prije nego što prijavite pogrešku postprocesora:

- **Način rada tokarilice ili promjera**: za programe glodanja isključite način rada tokarilice/promjera (na primjer, **Diameter Mode (Lathe)** u programu NC Viewer prepolovljuje vrijednosti X i izobličuje lukove).
- **Jedinice**: uskladite jedinice preglednika (`mm` ili `inch`) s izlazom postprocesora.
- **Način zadavanja središta luka**: uskladite `G90.1` (apsolutno) ili `G91.1` (inkrementalno) s onim što postprocesor ispisuje.

Ako program i nakon provjere tih postavki izgleda pogrešno, u prijavu pogreške uključite naziv postprocesora, datoteku projekta i postprocesirani G-kod.

<a id="support-camcraft"></a>

## Podržite CamCraft

Podržite CamCraft putem usluge [GitHub Sponsors](https://github.com/sponsors/NeoTech) ili uplatite [donaciju na Ko-fi](https://ko-fi.com/camcraft).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
