+++
title = "Odabir alata i doseg"
description = "Odabir najkraćeg alata koji doseže i kako CamCraft provjerava doseg i držače alata."
weight = 2
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Načela

**Najkraći alat koji doseže.** Krutost alata opada s trećom potencijom njegove nepoduprte duljine. Koristite najkraći alat i najmanju duljinu izboja (duljinu od čela držača alata do vrha) koji dosežu najdublju značajku uz zračnost za držač alata. Pogledajte [Krutost](@/guide/fundamentals/rigidity.md).

**Promjer u odnosu na dio.** Alat ne može izrezati unutarnji kut oštriji od vlastitog polumjera, pa najmanji polumjer unutarnjeg kuta ograničava najveći alat za završnu obradu tog kuta. Za grubu obradu može se koristiti veći alat; manji zatim čisti ono što je ostalo (obrada ostataka materijala, pogledajte [Strategija putanje alata](@/guide/fundamentals/toolpath-strategy.md)). U uskom džepu alat mora stati i u najužu širinu, s prostorom za kretanje.

**Broj zubi i materijal.** Manji broj zubi ostavlja više mjesta za strugotinu, što odgovara mekom, ljepljivom materijalu i dubokim utorima. Veći broj zubi omogućuje veći posmak uz isti posmak po zubu i daje finiju površinu u tvrđem materijalu. Tvrdi metal radi brže i krući je od HSS-a, ali se lakše krza pri udarcima.

**Zračnost držača alata.** Držač alata širi je od reznog alata. Kad alat seže niz stijenku ili u džep, držač alata ili drška mogu udariti u dio ili stezaljku prije nego što to učini vrh.

## Što CamCraft radi

Uz alat se spremaju njegov promjer, duljina spiralnog utora, promjer i duljina drške, promjer i duljina držača alata, broj zubi, materijal rezne oštrice i podatak reže li do središta. Držač alata može biti i modelirano tijelo, mreža ili nacrtani profil, a provjere tada očitavaju to tijelo umjesto običnog valjka.

- **Za bušenje se doseg provjerava pri generiranju.** Svrdlo ne smije ući u materijal dublje od iskoristive duljine svojeg spiralnog utora, a njegov držač alata mora pri svakoj kretnji ostati izvan pripremka. Obje provjere odbijaju putanju alata i u poruci imenuju o čemu je riječ, prije nego što putanja alata može doći do postprocesora.
- **Napomene o dosegu pri glodanju** ukazuju na džep, operaciju Adaptive, Offset ili 2D glodanje konture koje reže dublje od duljine rezne oštrice alata. Napomena sama po sebi ne zadržava postprocesiranje; o tome odlučuju provjere sudara drške i držača alata.
- **Sudari se provjeravaju na simuliranom programu.** Simulacija označava kretnje pri kojima drška ili držač alata prolaze kroz materijal, pri kojima kretnja vodi alat kroz napravu i pri kojima brzi hod prolazi kroz pripremak. Označene kretnje istaknute su u prikazu, a označeni program ne prolazi postprocesiranje. Kretnja se očitava na visini svake svoje točke, uključujući lukove i zavojnice: zavojni povrat alata ili glodalo za navoje koje se penje s dna provrta navodi se ondje gdje njegova drška ili držač alata prolaze uz stijenku ispod vrha te stijenke, a luk koji se spušta pokraj stijenke tek nakon što ju je već zaobišao ne navodi se.
- **Granice alata na stroju** (duljina i promjer alata koje spremnik prihvaća) provjeravaju se prema postavljenom stroju kada ih on navodi.

Ono što CamCraft nema jest zasebno izvješće o „najmanjem unutarnjem polumjeru u ovom dijelu u odnosu na vaš alat“. Alat prevelik za neki kut jednostavno ondje ostavlja materijal; **Deviate** prikazuje preostali materijal, a obrada ostataka materijala manjim alatom može ga ukloniti.

Za pojmove o držaču alata i duljini izboja pogledajte [Operacije](@/guide/operations/_index.md) i [pojmovnik](@/guide/reference/glossary.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
