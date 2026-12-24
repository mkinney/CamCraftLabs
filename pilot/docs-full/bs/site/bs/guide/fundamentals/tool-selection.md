+++
title = "Izbor alata i doseg"
description = "Izbor najkraćeg alata koji ima dovoljan doseg i način na koji CamCraft provjerava doseg i držače."
weight = 2
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Principi

**Najkraći alat koji ima dovoljan doseg.** Krutost alata opada s trećim stepenom njegove nepoduprte dužine. Koristite najkraći alat i najmanji prepust (dužinu od čela držača do vrha) koji dosežu najdublji element uz dovoljan razmak za držač. Pogledajte [Krutost](@/guide/fundamentals/rigidity.md).

**Prečnik u odnosu na dio.** Alat ne može izrezati unutrašnji ugao oštriji od vlastitog radijusa, pa najmanji radijus unutrašnjeg ugla ograničava najveći alat za završnu obradu tog ugla. Za grubu obradu može se koristiti veći alat; manji zatim očisti ono što je ostalo (obrada ostatka materijala, pogledajte [Strategija putanje alata](@/guide/fundamentals/toolpath-strategy.md)). U uskom džepu alat mora stati i u najmanju širinu, uz prostor za kretanje.

**Zubi i materijal.** Manji broj zuba ostavlja više prostora za strugotinu, što odgovara mekim, ljepljivim materijalima i dubokim kanalima. Veći broj zuba omogućava veći posmak pri istom posmaku po zubu i daje finiji kvalitet površine u tvrđem materijalu. Tvrdi metal radi brže i kruće od HSS-a, ali se lakše kruni pri udarnom opterećenju.

**Razmak za držač.** Držač je širi od reznog alata. Pri dosezanju niz stijenku ili u džep, držač ili drška mogu udariti u dio ili stegu prije nego vrh stigne do cilja.

## Šta radi CamCraft

Uz alat se pohranjuju njegov prečnik, dužina reznog dijela, prečnik i dužina drške, prečnik i dužina držača, broj zuba, materijal reznih ivica i podatak reže li preko centra. Držač može biti i modelirano tijelo, mreža poligona ili nacrtani profil, a provjere tada koriste to tijelo umjesto običnog cilindra.

- **Doseg se za bušenje provjerava pri generisanju.** Burgija ne smije ući u materijal dublje od korisne dužine svog spiralnog utora, a njen držač mora ostati slobodan od pripremka tokom svakog pokreta. Obje provjere odbijaju putanju i pritom poimenično navode problem, prije nego što putanja može doći do postprocesora.
- **Napomene o dosegu pri glodanju** ukazuju na džep, Adaptive, Offset ili 2D konturu koja reže dublje od dužine reznog dijela alata. Sama napomena ne zaustavlja postprocesor; o tome odlučuju provjere sudara drške i držača.
- **Sudari se provjeravaju na simuliranom programu.** Simulacija označava pokrete pri kojima drška ili držač prolaze kroz materijal, pokrete koji vode alat kroz steznu napravu i brzi hod koji prolazi kroz pripremak. Označeni pokreti obilježeni su u grafičkom prikazu, a označeni program ne prolazi kroz postprocesor. Pokret se provjerava na visini svake svoje tačke, uključujući lukove i spirale: helikoidno odmicanje alata ili glodalo za navoje koje se penje s dna rupe prijavljuje se poimenično tamo gdje njegova drška ili držač prolaze pored stijenke ispod vrha te stijenke, a luk koji se pored stijenke spušta tek nakon što ju je već prošao i oslobodio ne prijavljuje se.
- **Granice alata na mašini** (dužina i prečnik alata koje prihvata magacin alata) provjeravaju se prema montiranoj mašini kada ih ona navodi.

Ono što CamCraft nema je zaseban izvještaj o "the smallest inside radius in this part against your tool" (najmanjem unutrašnjem radijusu u ovom dijelu u odnosu na vaš alat). Alat koji je prevelik za neki ugao jednostavno tamo ostavlja materijal; **Deviate** prikazuje preostali materijal, a obrada ostatka materijala manjim alatom može ga ukloniti.

Za pojmove vezane za držač i prepust pogledajte [Operacije](@/guide/operations/_index.md) i [pojmovnik](@/guide/reference/glossary.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
