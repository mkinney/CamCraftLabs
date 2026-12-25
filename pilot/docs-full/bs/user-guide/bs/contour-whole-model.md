> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour na cijelom modelu

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

**2D Contour** bez odabranih površina ili ivica pravi rez oko cijelog dijela. Kada se dio ispod Top Z širi prema van (rame, stepenica, skošenje), kontura prati svaku nižu, širu vanjsku konturu sve do Bottom Z.

## Nova vanjska kontura obrađuje se po dubinama od Top Z naniže

Konturna obrada ne poznaje vanjsku konturu pripremka. Ona uzima da materijal izvan dijela seže do Top Z, ili do vrha pripremka kada pripremak seže iznad Top Z. Vanjska kontura koja izlazi izvan svih rezova napravljenih prije nje reže se od Top Z naniže, po jednu dubinu rezanja. Prvi prolaz nove vanjske konture nikada nije ukopan u materijal na nivou na kojem se ta kontura pojavljuje.

## Tanka traka kod skošenja koje se sporo širi

Vanjska kontura koja izlazi manje od 0.05 mm izvan prolaza napravljenih prije nje ne obrađuje se po dubinama od Top Z. Reže se samo na vlastitom nivou. Taj prolaz u jednom rezu uklanja i tanku traku izvan ranijih prolaza, po punoj visini od Top Z naniže do tog prolaza.

To se dešava kod skošenja koje se sporo širi ili kod blagog tehnološkog nagiba: svaki dubinski pojas tada se proširi za manje od 0.05 mm. Izmjereni slučaj: okruglo skošenje koje se širi 0.02 mm na svaki mm dubine, uz dubinu rezanja od 2 mm, ostavlja trake širine 0.04 mm. Posljednji pojas reže svoju traku visine 20 mm, od Top Z naniže do Bottom Z.

Radijalni zahvat takvog reza manji je od 0.05 mm, kao kod laganog prolaza fine obrade, ali po cijeloj dužini reznog dijela koja je u rezu. Ako vaš alat ili materijal to ne mogu podnijeti, koristite manju dubinu rezanja ili skošenje obradite zasebnom operacijom.

## Napomene koje daje konturna obrada

- "the outline changes between Z a and Z b but has no floor level there" (vanjska kontura se mijenja između Z a i Z b, ali tu nema nivo dna): stijenka između dva dubinska pojasa nema nivo na kojem alat može stajati slobodno od dijela. Ta stijenka se ne reže, tj. na njoj nema reza. Koristite manju dubinu rezanja.
- "the ring at (x, y) has no floor level between Z a and Z b" (prsten na (x, y) nema nivo dna između Z a i Z b): isto to za jednu vanjsku konturu pojasa koji pravi rez po drugim vanjskim konturama.
- "stock stays near (x, y) between the sweeps of two outlines" (materijal pripremka ostaje blizu (x, y) između prolaza dviju vanjskih kontura): konturna obrada ne uklanja materijal pripremka između prolaza oko dviju vanjskih kontura.
- "levels below skipped" (niži nivoi su preskočeni): vanjska kontura završava na punom materijalu dijela i nijedan kasniji pojas ne pravi rez na nivoima ispod nje. Kada se dio ne može presjeći po nivou, konturna obrada se umjesto toga tu zaustavlja uz poruku koja to navodi po imenu. Provrt koji se prema dolje sužava ne daje takvu napomenu: uži provrt reže se u sljedećem pojasu.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
