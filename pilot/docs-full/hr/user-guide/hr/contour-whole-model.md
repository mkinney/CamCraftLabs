> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour na cijelom modelu

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

**2D Contour** bez odabranih ploha ili bridova reže oko cijelog dijela. Kada se dio ispod Top Z širi prema van (rame, stepenica, skošenje), konturno glodanje slijedi svaki niži, širi obris sve do Bottom Z.

## Novi obris reže se u koracima po dubini počevši od Top Z

Konturno glodanje ne poznaje obris pripremka. Pretpostavlja da materijal izvan dijela seže do Top Z, ili do vrha pripremka kada pripremak nadvisuje Top Z. Obris koji seže izvan svih prolaza izrezanih prije njega reže se od Top Z prema dolje, po jedna dubina po koraku. Prvi prolaz novog obrisa nikada nije ukopan u materijal na razini na kojoj se taj obris pojavljuje.

## Uska traka kod skošenja koje se sporo širi

Obris koji seže manje od 0.05 mm izvan prolaza izrezanih prije njega ne reže se u koracima po dubini od Top Z. Reže se samo na vlastitoj razini. Taj prolaz reže i usku traku izvan prethodnih prolaza, po punoj visini od Top Z do samog prolaza, u jednom rezu.

To se događa kod skošenja koje se sporo širi ili kod blagog nagiba stijenke: svaki dubinski pojas tada se proširi za manje od 0.05 mm. Izmjereni primjer: kružno skošenje koje se širi 0.02 mm po svakom mm dubine, uz dubinu po koraku od 2 mm, ostavlja trake široke 0.04 mm. Posljednji pojas reže svoju traku visoku 20 mm, od Top Z do Bottom Z.

Radijalni zahvat takvog reza manji je od 0.05 mm, kao kod laganog završnog prolaza, ali po cijeloj duljini rezne oštrice koja je u rezu. Ako vaš alat ili materijal to ne podnosi, upotrijebite manju dubinu po koraku ili skošenje izrežite zasebnom operacijom.

## Napomene koje daje konturno glodanje

- "the outline changes between Z a and Z b but has no floor level there" (obris se mijenja između dviju visina, ali ondje nema razinu dna): stijenka između dvaju dubinskih pojaseva nema razinu na kojoj alat može stajati bez dodira s dijelom. Ta se stijenka ne reže. Upotrijebite manju dubinu po koraku.
- "the ring at (x, y) has no floor level between Z a and Z b" (prsten na navedenom mjestu nema razinu dna između dviju visina): isto, ali za jedan obris pojasa koji reže druge obrise.
- "stock stays near (x, y) between the sweeps of two outlines" (materijal pripremka ostaje blizu navedenog mjesta između prolaza oko dvaju obrisa): konturno glodanje ne uklanja materijal pripremka između prolaza oko dvaju obrisa.
- "levels below skipped" (niže razine preskočene): obris završava na punom materijalu dijela i nijedan kasniji pojas ne reže razine ispod njega. Gdje se za dio ne može izraditi presjek, konturno glodanje umjesto toga ondje staje i to izričito navodi u poruci. Provrt koji se prema dolje sužava ne daje takvu napomenu: uži provrt reže se u sljedećem pojasu.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
