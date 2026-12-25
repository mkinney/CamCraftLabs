+++
title = "Kvalitet površine i tolerancija"
description = "Razmak između prolaza i visina neravnina, dodatak za obradu pri završnoj obradi, postavke tolerancije i održavanje mjere kroz više postavki."
weight = 6
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Principi

**Visina neravnina.** Loptasti alat ili alat sa zaobljenim vrhom koji se pomjera preko zakrivljene površine ostavlja greben između prolaza. Za loptu radijusa `R` i razmak između prolaza `s` visina grebena je `h = R - sqrt(R^2 - (s/2)^2)`, približno `s^2 / (8R)`. Za postizanje ciljne visine razmak između prolaza je približno `sqrt(8 R h)`. Prepolovljen razmak između prolaza smanjuje greben na četvrtinu, uz dvostruko duže vrijeme rezanja. Na ravnom dnu s ravnim prstastim glodalom razmak između prolaza ne ostavlja greben, ali se prolazi i dalje moraju preklapati.

**Dodatak za obradu pri završnoj obradi.** Za prolaz završne obrade ostavite mali, ravnomjeran sloj i režite ga uz lagano, konstantno opterećenje. Ako je sloj premali, alat za završnu obradu trlja po neravnoj površini nakon grube obrade; ako je prevelik, alat se ugiba.

**Tolerancija na modelu u odnosu na putanju alata.** Model ima dimenzionalne tolerancije (ono što crtež dozvoljava). Putanja alata ima vlastitu toleranciju: najveću grešku koja nastaje aproksimacijom krivulja kratkim pokretima. Držite toleranciju putanje alata znatno unutar tolerancije dijela, recimo kao njen mali udio. Uža vrijednost daje veće programe i sporije kretanje na mašini.

**Održavanje tolerancije kroz više postavki.** Svako ponovno stezanje dodaje grešku položaja. Elemente koji moraju biti u tijesnom međusobnom odnosu najbolje je rezati u istoj postavci ili ih pozicionirati od zajedničke baze, kao što je rastočena rupa ili obrađena površina.

## Šta radi CamCraft

- **Cusp height** je postavka u operacijama glodanja. U vrstama 3D završne obrade to je ciljna vrijednost za završnu obradu: prema njoj se određuje razmak linija i nivoa, pa je visina neravnina približno jednaka zadanoj visini neravnina (nešto veća kod grubo zadane visine neravnina). Kada je razmak između prolaza **Auto**, CamCraft ga izračunava iz visine neravnina i alata po formuli za neravnine; izričito zadan razmak između prolaza ima prednost.
- **Chord tolerance** dostupna je na onim obrascima 3D završne obrade koji nude prilagođene linije i lukove. Ona ograničava grešku tetive kada ti pokreti prate model. **Auto** koristi četvrtinu visine neravnina. Time se upravlja aproksimacijom krivulja, odvojeno od visine grebena između prolaza.
- **Provjera neravnina** u 3D završnoj obradi prijavljuje greben koji izlazi izvan tolerancije. Prikazuje se i navodi na operaciji, ali je to napomena o kvalitetu i nikada ne sprečava rad postprocesora (to nije ni neželjeno zasijecanje alata u komad ni sudar).
- **Stock to leave** je dodatak za obradu pri završnoj obradi.
- **Setups** prenose pripremak i nultu tačku radnog predmeta između postavki (**Carry stock and WCS over**), a kasnija postavka može vidjeti materijal koji je ostavila ranija. Pogledajte [Postavke](@/guide/set-up/setups.md).

CamCraft ne čita tolerancije iz modela i ne provjerava programiranu mjeru prema crtežu. Program je putanja prema geometriji modela; da li dio odgovara crtežu utvrđuje se mjerenjem. Tačnost postavke pri ponovnim stezanjima zavisi od vašeg stezanja obratka i određivanja nulte tačke dodirom, to CamCraft ne može provjeriti.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
