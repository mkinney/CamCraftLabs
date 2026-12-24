+++
title = "Kvaliteta površine i tolerancija"
description = "Bočni pomak i visina šiljka, dodatak za obradu za završnu obradu, postavke tolerancije i održavanje mjere kroz više stezanja."
weight = 6
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Načela

**Visina šiljka.** Kuglasti alat ili alat sa zaobljenjem na vrhu koji se bočno pomiče po zakrivljenoj površini ostavlja greben između prolaza. Za kuglu polumjera `R` i bočni pomak `s` visina grebena je `h = R - sqrt(R^2 - (s/2)^2)`, približno `s^2 / (8R)`. Za postizanje ciljne visine bočni pomak je približno `sqrt(8 R h)`. Prepolovljeni bočni pomak smanjuje greben na četvrtinu, uz dvostruko dulje vrijeme rezanja. Na ravnom dnu s ravnim vretenastim glodalom bočni pomak ne ostavlja greben, ali se prolazi ipak moraju preklapati.

**Dodatak za obradu za završnu obradu.** Ostavite malen, ravnomjeran sloj za završni prolaz i režite ga uz lagano, stalno opterećenje. Ako ga je premalo, alat za završnu obradu trlja po neravnoj površini nakon grube obrade; ako ga je previše, alat se savija.

**Tolerancija modela i tolerancija putanje alata.** Model ima dimenzijske tolerancije (ono što crtež dopušta). Putanja alata ima vlastitu toleranciju: najveću pogrešku koja nastaje aproksimacijom krivulja kratkim kretnjama. Toleranciju putanje alata držite znatno unutar tolerancije dijela, recimo na jednom njezinu djeliću. Uža vrijednost daje veće programe i sporije gibanje na stroju.

**Održavanje tolerancije kroz više stezanja.** Svako ponovno stezanje dodaje pogrešku položaja. Značajke koje moraju biti u tijesnom međusobnom odnosu najbolje je rezati u istom stezanju ili ih pozicionirati od zajedničke baze, kao što je rastokareni provrt ili obrađena ploha.

## Što CamCraft radi

- **Cusp height** je postavka u operacijama glodanja. U vrstama 3D završne obrade to je dopuštena granica za završnu obradu: linije i razine razmiču se prema njoj, pa je visina šiljka približno jednaka zadanoj visini šiljka (nešto veća kada je zadana visina šiljka gruba). Gdje je bočni pomak **Auto**, CamCraft ga izračunava iz visine šiljka i alata prema zakonu visine šiljka; izričito zadani bočni pomak ima prednost.
- **Chord tolerance** (tolerancija tetive) dostupna je kod uzoraka putanje 3D završne obrade koji nude prilagođene linije i lukove. Ograničava pogrešku tetive kada te kretnje slijede model. **Auto** koristi četvrtinu visine šiljka. Time se upravlja aproksimacijom krivulja, odvojeno od visine grebena između prolaza.
- **Provjera šiljaka** u 3D završnoj obradi prijavljuje greben koji izlazi izvan tolerancije. On se prikazuje i navodi na operaciji, ali to je napomena o kvaliteti i nikada ne blokira postprocesiranje (nije ni neželjeno zarezivanje alata u dio ni sudar).
- **Stock to leave** je dodatak za obradu za završnu obradu.
- **Setups** prenose pripremak i nultočku obratka između stezanja (**Carry stock and WCS over**), pa se u kasnijem stezanju može vidjeti materijal koji je ostavilo ranije. Pogledajte [Stezanja](@/guide/set-up/setups.md).

CamCraft ne čita tolerancije iz modela i ne provjerava programiranu mjeru prema crtežu. Program je putanja alata prema geometriji modela; odgovara li dio crtežu utvrđuje se njegovim mjerenjem. Točnost stezanja pri ponovnim stezanjima ovisi o vašem steznom priboru i određivanju nultočke dodirom; to CamCraft ne može provjeriti.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
