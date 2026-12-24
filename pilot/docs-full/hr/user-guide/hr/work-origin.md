> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Gdje je radno ishodište i kako ga promijeniti

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Svako stezanje ima jedno radno ishodište (WCS). To je točka koju program naziva X0 Y0 Z0 i točka koju na stroju određujete dodirivanjem. Ako nultočka na stroju i ishodište u CamCraftu nisu ista točka, program reže na pogrešnom mjestu, na primjer u zraku iznad dijela. Provjerite to prije prvog reza.

## Gdje CamCraft navodi položaj ishodišta

- **Stranica WCS** (kliknite redak **WCS** tog stezanja u pregledniku). Redak ispod naslova riječima navodi gdje se nalazi ishodište, na primjer `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Plan stezanja** sadrži isti opis u retku `origin:`, ispod WCS brojeva.
- **Grafički prikaz** crta ishodište kao trijadu osi WCS-a.

Opis određuje položaj ishodišta u odnosu na omeđujući kvadar pripremka ili, kada pripremka nema, u odnosu na granice modela. Lijevo i desno protežu se uzduž osi X, sprijeda i straga uzduž Y (vi stojite sprijeda, na -Y), a dolje i gore uzduž Z. Ishodište koje nije na uglu, na sredini brida ili u središtu kvadra umjesto toga se navodi kao udaljenosti od lijeve strane, prednje strane i vrha kvadra.

Opis uvijek imenuje pripremak onako kako stoji na stolu stroja, gledano s prednje strane stroja. To vrijedi i za stezanje u kojem je izradak poravnat ili ponovno stegnut (preokrenut ili zakrenut), kao i uz zakrenuto ishodište obratka: kvadar pripremka postavljen je na stol, a zakretanje ishodišta mijenja osi programa, a ne ugao na kojem se nalazi nultočka.

Ishodište novog stezanja nalazi se u globalnom ishodištu dok ga sami ne postavite.

## Kako ga promijeniti

Na stranici WCS možete učiniti jedno od sljedećeg:

- kliknite jednu od devet točaka **Anchor on** (nakon što odaberete njezinu razinu po Z), čime se ishodište odmah postavlja; ili
- upišite **X / Y / Z origin** i kutove, a zatim kliknite **Set origin** u dnu stranice, pokraj **Close**. Gumb je zasivljen dok nijedna upisana vrijednost ne čeka na primjenu.

Dok upisane vrijednosti još nisu primijenjene, u podnožju se prikazuje **Origin not applied**. Zatvaranjem stranice one se ne primjenjuju. Zakreti za četvrtinu okreta i **Level** primjenjuju se odmah.

Padajući izbornik za nultočku obratka (G54-G59) ispod stranice samo odabire riječ koju postprocesor zapisuje. Ne pomiče ishodište.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
