+++
title = "5-osna simultana"
description = "Swarf, strujna obrada, konturno glodanje i gruba obrada uz pomičnu os alata: prednji nagib, bočni nagib i granica nagiba."
weight = 4
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

U simultanoj 5-osnoj obradi **os alata pomiče se u odnosu na dio**, a linearne osi je prate. Stroj može zakretati glavu, izradak ili oboje. CamCraft za to ima osam operacija: 5-osno konturno glodanje, 5-osnu paralelnu obradu, 5-osnu strujnu obradu, Swarf, napredni Swarf, višeosnu grubu obradu, višeosno konturno glodanje i višeosno skidanje srha, sve u grupi **Multi-axis**. Postavke, zadane vrijednosti, prednji nagib, bočni nagib, maksimalni nagib, izbjegavanje sudara drške i razlozi odbijanja svake operacije nalaze se u referenci [Višeosne operacije](@/guide/multi-axis/operations-multiaxis.md). Ova stranica obuhvaća ono što ta referenca izostavlja: što stroj i postprocesor moraju omogućiti, provjere i jedan recept.

## Što je potrebno

- Stroj koji naginje u dva smjera: `tilthead.mch` jedina je isporučena datoteka s dvije nagibne rotacijske osi. Primjer nagibnog okretnog stola `ac-trunnion-mach4.mch` naginje s osi A i okreće dio s osi C, ali njegov postprocesor `mach4.cps` odbija simultani pomak. Datoteke za Doosan i microARC 4 imaju jedan stol s osi A, koji može postići položaj alata samo u ravnini poprečnoj na A; provjera stroja odbija položaj koji stroj ne može postići.
- Postprocesor koji zapisuje TCP: `fanuc.cps` ili `doosan-dnm.cps`. Nijedan drugi isporučeni postprocesor nema taj simultani 5-osni način rada. Postprocesori Tormach i Haas podržavaju kontinuiranu obradu s osi A oko X, što je drugačiji način rada. Postprocesor Mach4 podržava samo indeksiranu AC obradu. Postprocesor Haas zapisuje i simultani odsječak na nagibnom okretnom stolu s osima A B bez TCP-a: sam izračunava položaje osi i zapisuje ih u G93 s inverznim vremenom (vidi [Izvoz postprocesorom](@/guide/check-and-post/posting.md)).

## Checks

Vidi [Provjere](@/guide/multi-axis/checks.md). Ukratko: provjera stroja ocjenjuje pomake s nagnutim alatom u odnosu na hod rotacijskih osi, pravila dosega za nagnuti alat ocjenjuju dršku i držač alata u odnosu na dio i naprave, a simulacija pripremka ne ocjenjuje programe s nagnutim alatom.

## Recept: završna obrada pravčaste stijenke operacijom Swarf

1. Postavite `tilthead.mch` s postprocesorom `fanuc.cps` ili `doosan-dnm.cps`.
2. Uvezite dio s pravčastom stijenkom (bočna stijenka lopatice ili konusna bočna stijenka).
3. Dodajte **Swarf** s kuglastim glodalom. Prednji i bočni nagib ostavite na nuli, Max tilt postavite na 90, a **Stepover** ostavite prazno kako bi ga odredio Cusp height.
4. Pokrenite operaciju. Ako je model dvostruko zakrivljen, poruka o odbijanju to navodi; tada umjesto toga upotrijebite **5-Axis Parallel**.
5. Izvezite postprocesorom, zatim prije rezanja pročitajte provjeru stroja i sva upozorenja.

## Nije implementirano

- Opće izbjegavanje singulariteta za proizvoljne konfiguracije strojeva. Podržani rješavač za osi A/B zadržava svoje prethodno stanje i odbija preskoke grane rješenja tijekom rezanja, ali ne modelira dinamiku rotacijskih osi svake upravljačke jedinice.
- Potpuna simulacija sudara tijela stroja. Navedeno tijelo vretena sudjeluje u provjerama naprava; to ne dokazuje da postoji zračnost za svaku glavu stroja, stol, kabel ili drugu komponentu.
- Ocjenjivanje programa s nagnutim alatom u simulaciji pripremka.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
