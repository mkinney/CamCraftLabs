> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Gdje je radni koordinatni početak i kako ga promijeniti

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Svaka postavka ima jedan radni koordinatni početak (WCS). To je tačka koju program naziva X0 Y0 Z0 i tačka koju dodirom određujete na mašini. Ako nulta tačka radnog predmeta postavljena na mašini i koordinatni početak u CamCraftu nisu ista tačka, program reže na pogrešnom mjestu, na primjer u zraku iznad dijela. Provjerite to prije prvog reza.

## Gdje CamCraft navodi da se nalazi koordinatni početak

- **Stranica WCS (koordinatni sistem obratka)** (kliknite red **WCS** tog stezanja u pregledniku). Red ispod naslova riječima navodi gdje se nalazi koordinatni početak, na primjer `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Plan stezanja** sadrži isti opis u svom redu `origin:`, ispod brojeva za WCS (koordinatni sistem obratka).
- **Grafički prikaz** crta koordinatni početak kao trijadu osa koordinatnog sistema obratka (WCS).

Taj opis određuje položaj koordinatnog početka u odnosu na kvadar pripremka ili, kada nema pripremka, u odnosu na granice modela. Lijevo i desno idu duž X, naprijed i nazad duž Y (Vi stojite sprijeda, na -Y), a dolje i gore duž Z. Koordinatni početak koji nije u uglu, na sredini ivice ili u središtu kvadra umjesto toga se navodi kao udaljenosti od lijeve, prednje i gornje strane kvadra.

Taj opis uvijek imenuje pripremak onako kako stoji na radnom stolu mašine, gledano s prednje strane mašine. To vrijedi i za stezanje u kojem je dio poravnat ili ponovo stegnut (prevrnut ili zakrenut), kao i uz zakrenut koordinatni početak obratka: kvadar pripremka postavljen je na sto, a zakretanje koordinatnog početka mijenja ose programa, a ne to u kojem se uglu kvadra (na kojem vrhu) nalazi nulta tačka.

Koordinatni početak novog stezanja nalazi se u globalnom koordinatnom početku dok ga ne postavite.

## Kako ga promijeniti

Na stranici WCS (koordinatni sistem obratka) uradite jedno od sljedećeg:

- kliknite jednu od devet tačaka **Anchor on** (nakon što odaberete njen Z nivo), što odmah postavlja koordinatni početak; ili
- upišite **X / Y / Z origin** (koordinatni početak) i uglove, a zatim kliknite **Set origin** u podnožju stranice, pored **Close**. Dugme je zasivljeno dok nijedna upisana vrijednost ne čeka na primjenu.

Dok upisane vrijednosti još nisu primijenjene, podnožje prikazuje **Origin not applied**. Zatvaranje stranice ih ne primjenjuje. Zakreti za četvrtinu kruga i **Level** primjenjuju se odmah.

Padajući izbornik za nultu tačku radnog predmeta (G54-G59) ispod stranice samo bira riječ koju upisuje postprocesor. On ne pomjera koordinatni početak.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
