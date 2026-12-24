+++
title = "5-osna simultana"
description = "Swarf, flow, kontura i gruba obrada s pokretnom osom alata: prednji nagib, bočno zakretanje i granica zakretanja."
weight = 4
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Kod simultane 5-osne obrade **osa alata se pomiče u odnosu na dio** dok je linearne ose prate. Mašina može zakretati glavu, obradak ili oboje. CamCraft za to ima osam operacija: 5-osna kontura, 5-osna paralelna obrada, 5-osna obrada Flow, Swarf, napredni Swarf, višeosna gruba obrada, višeosna kontura i višeosno skidanje srha, sve u grupi **Multi-axis**. Postavke svake operacije, zadane vrijednosti, prednji nagib, bočno zakretanje, maksimalno zakretanje, izbjegavanje sudara drške i razlozi odbijanja nalaze se u referenci [Višeosne operacije](@/guide/multi-axis/operations-multiaxis.md). Ova stranica obuhvata ono što ta referenca izostavlja: šta mašina i postprocesor moraju omogućiti, provjere i recept.

## Šta je potrebno

- Mašina sa zakretanjem u dva smjera: `tilthead.mch` je jedina isporučena datoteka s dvije nagibne obrtne ose. Primjer nagibnog obrtnog stola `ac-trunnion-mach4.mch` izvodi zakretanje osom A, a dio okreće osom C, ali njegov postprocesor `mach4.cps` odbija simultani pomak. Datoteke za Doosan i microARC 4 imaju jedan A sto, koji može postići položaj samo u ravni poprečnoj na A; provjera mašine odbija položaj koji mašina ne može postići.
- Postprocesor koji ispisuje TCP: `fanuc.cps` ili `doosan-dnm.cps`. Nijedan drugi isporučeni postprocesor nema ovaj simultani 5-osni način rada. Postprocesori Tormach i Haas podržavaju kontinuiranu obradu s A oko X, što je drugačiji način rada. Postprocesor Mach4 podržava samo indeksiranu AC obradu. Postprocesor Haas također ispisuje simultanu sekciju na A B nagibnom obrtnom stolu bez TCP: sam izračunava položaje zglobova i ispisuje ih u G93 inverznom vremenu (pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md)).

## Checks

Pogledajte [Provjere](@/guide/multi-axis/checks.md). Ukratko: provjera mašine ocjenjuje pomake sa zadanom orijentacijom alata u odnosu na hod obrtnih osa, pravila dosega za nagnuti alat ocjenjuju dršku i držač u odnosu na dio i stezne naprave, a simulacija pripremka ne ocjenjuje programe sa zadanom orijentacijom alata.

## Recept: završna obrada pravčaste stijenke pomoću Swarf

1. Postavite `tilthead.mch` s `fanuc.cps` ili `doosan-dnm.cps`.
2. Uvezite dio s pravčastom stijenkom (bočna stijenka lopatice ili konusna bočna stijenka).
3. Dodajte **Swarf** s loptastim glodalom kao alatom. Ostavite prednji nagib i bočno zakretanje na nuli, postavite Max tilt na 90 i ostavite **Stepover** prazno, tako da ga određuje visina neravnina (Cusp height).
4. Pokrenite je. Ako je model dvostruko zakrivljen, poruka o odbijanju to navodi; umjesto toga koristite **5-Axis Parallel**.
5. Pokrenite postprocesor, a zatim prije rezanja pročitajte provjeru mašine i sva upozorenja.

## Nije implementirano

- Opće izbjegavanje singulariteta za proizvoljne konfiguracije mašine. Podržani rješavač A/B zglobova zadržava svoje prethodno stanje i odbija preskoke grane tokom rezanja, ali ne modelira dinamiku obrtnih osa svake upravljačke jedinice.
- Potpuna simulacija sudara s tijelom mašine. Navedeno tijelo vretena učestvuje u provjerama steznih naprava; to ne dokazuje da postoji siguran razmak za svaku glavu mašine, sto, kabl ili drugu komponentu.
- Ocjenjivanje programa sa zadanom orijentacijom alata u simulaciji pripremka.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
