+++
title = "Redoslijed operacija"
description = "Kako odrediti redoslijed operacija jednog posla i kako vam CamCraft pomaže da provjerite taj redoslijed."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Redoslijed u programu je tehnološka odluka i jedna od glavnih vještina u CAM-u. Iste operacije drugačijim redoslijedom mogu rezati brže, bolje držati obradak, ostaviti ljepšu površinu nakon završne obrade ili slomiti alat. CamCraft postprocesorom ispisuje operacije redoslijedom kojim ih prikazuje preglednik, pa je redoslijed koji odaberete ujedno redoslijed kojim mašina radi.

## Principi i njihovi razlozi

- **Prvo čeona obrada.** Čeono glodanje daje jednu ravnu baznu površinu i poznati Z. Svaka dubina koja slijedi mjeri se od površine koju ste obradili rezom, a ne od grubo otpiljenog reza.
- **Gruba obrada prije završne obrade.** Gruba obrada uklanja većinu materijala i ostavlja ravnomjeran dodatak za obradu. Prolaz završne obrade zatim reže s malim, stalnim opterećenjem (lagan rez), što održava ujednačenim otklon i trošenje alata te daje ujednačenu površinu.
- **Teški rezovi dok je dio krut.** Glavninu materijala uklonite dok je pripremak još pun blok. Tanke stijenke, visoka rebra i mali ispusti idu posljednji, jer kada ostanu da stoje sami, savijaju se, vibriraju i mogu se pomjeriti pod rezom.
- **Prvo veliki alati, a zatim mali alati za ono što su veliki ostavili.** Veliko glodalo brzo uklanja materijal, ali ne može ući u uske uglove. Manje glodalo zatim čisti samo ono što je preostalo, pa kratko reže i manje se troši.
- **Rupe u fazama.** Prvo zabušite ili centrirajte da burgija krene bez bacanja, zatim izbušite, pa razvrtite, izradite provrt izbušivanjem, urežite navoj ureznikom ili ga izglodajte glodalom za navoje. Hoće li se bušiti prije ili poslije džepa na istom mjestu zavisi od odvođenja strugotine i od probijanja: ako se buši prvo, glodalo za džep dobija početnu rupu, a ako se buši poslije, burgija nailazi na ravno dno umjesto na isprekidano.
- **Skošenja i skidanje srha posljednji.** Ivicu oborite tek kada su površine koje je čine završno obrađene, inače sljedeći prolaz ostavlja novi srh ili uklanja skošenje.
- **Izmjene alata nasuprot grupisanju po elementima.** Ako se sve operacije za jedan alat urade zajedno, štede se izmjene alata. Ako se sve operacije za jedan element urade zajedno, može se uštedjeti na ponovnom pozicioniranju, a gruba obrada i završna obrada tog elementa ostaju vremenski blizu. Nijedan pristup ne pobjeđuje uvijek: dajte prednost manjem broju izmjena, osim ako se dio pomjera ili hladi između prolaza koji se moraju podudarati.
- **Grupišite po stezanju.** U prvom stezanju uradite sve što je drugom potrebno da drži i pozicionira dio: čistu baznu površinu, ivicu pod pravim uglom, provrt za pozicioniranje. Pogledajte [Stezanja](@/guide/set-up/setups.md).
- **Struganje.** Poravnajte čelo, izvedite grubu obradu vanjske strane, završnu obradu vanjske strane, žlijeb, navoj, a zatim odsijecite dio. Unutrašnju obradu (bušenje i izbušivanje) uradite prije nego što duboki žljebovi ili dugačak prepust oslabe dio.
- **Višeosna obrada.** Grupišite prolaze koji imaju isti ugao zakretanja ili indeksiranja i rasporedite indeksiranja po takvom redoslijedu da se obrtna osa pomjera što je manje moguće.

Ovo su navike, a ne zakoni. Tanak i dugačak dio možda je bolje završno obraditi usred programa kako bi ostao krut, a mekom materijalu možda uopće nije potrebna zasebna završna obrada. Birajte prema dijelu koji je pred vama.

## Kako CamCraft podržava redoslijed

### Promjena redoslijeda

Povucite operaciju u pregledniku da je premjestite ili pozovite MCP alat `reorder_operation` da jednu operaciju premjestite ispred ili iza druge operacije istog stezanja. Oba načina izvršavaju istu naredbu koja se može poništiti, pa jedno poništavanje vraća premještanje. Premještanje operacije u drugo stezanje se odbija: operacija pripada jednom stezanju, pa je umjesto toga kreirajte tamo.

Redoslijed se sprema s projektom i predstavlja jedini redoslijed programa. Čita ga postprocesiranje, a također simulacija i preostali materijal, pa je ono što vidite u pregledniku upravo ono što se postprocesira i simulira. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).

### Kasnije operacije vide ranije

O samim vrstama operacija pogledajte [Operacije](@/guide/operations/_index.md).

CamCraft izvodi rez po pripremku unaprijed, redoslijedom programa, tako da svaka operacija vidi materijal koji su ostavile ranije:

- **3D Pocket** ima opciju **Rest roughing**: završni niz nivoa koji izvodi rez na onome što su prolazi po nivoima ostavili, s upola manjim korakom.
- Provjere dohvata i držača za **Drill** čitaju površinu koju ostavljaju ranije operacije stezanja. Bušenje nakon džepa procjenjuje se prema dnu džepa, a ne prema prvobitnom vrhu pripremka.
- Novo stezanje može preuzeti svoj pripremak iz onoga što prethodno stezanje ostavi, pa verifikacija, obrada preostalog materijala i provjere stezne naprave tog stezanja vide obrađeni dio. Pogledajte [Prenošenje pripremka u sljedeće stezanje](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Zbog toga premještanje jedne operacije može promijeniti ono što radi druga. Nakon promjene redoslijeda ponovo generišite operacije iza nje i provjerite rezultat.

### Odbijanja koja zavise od redoslijeda

CamCraft radije odbija nego da napravi rez po lošem programu (pogledajte [Kako čitati odbijanje](@/guide/reference/refusals.md)). Neka odbijanja proizlaze iz redoslijeda, jer procjenjuju alat prema materijalu koji stoji u tom trenutku:

- Burgija čiji spiralni utor ne doseže dno rupe odbija se porukom kao što je "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (spiralni utor alata doseže ... mm; iza toga drška ulazi posmakom u neobrađeni materijal, što je sudar). Pošto ova provjera očitava pripremak koji ostavljaju ranije operacije, premještanje bušenja iza džepa koji je spustio površinu može otkloniti odbijanje, a premještanje ispred džepa može ga vratiti.
- Drška ili držač koji se nalazi u slobodnom prostoru, jer je ranija operacija u postavci tu uklonila materijal, ne proglašava se sudarom. CamCraft svaku presudu o sudaru drške ili držača ponovo provjerava prema onome što su ranije operacije ostavile, kao što to radi za brzi hod i aksijalna spuštanja alata u materijal. Presuda ostaje na snazi za brzi hod, za kretanje s nagnutim alatom i za prvo kretanje ciklusa, te svugdje gdje se raniji materijal ne može očitati. Držač iznad materijala koji još stoji i dalje se odbija.
- Ureznik se ocjenjuje prema jezgru navoja. Ureznik čiji je korak pregrub da ostavi jezgro odbija se porukom koja ga imenuje ("tap leaves no thread core").

Ocjenjuje se i redoslijed. Ureznik ili glodalo za navoje provjerava se prema pripremku koji ostavlja dio programa ispred njega: rupa koju nijedna ranija operacija u postavci nije otvorila dovoljno duboko odbija se porukom koja je imenuje ("the hole at (x, y) is not drilled yet"). Poredajte zabušivanje, bušenje, a zatim glodanje navoja ili urezivanje, i potvrdite simulacijom.

Prolazna rupa može izlaziti u slobodan prostor ispod dijela. Kada je burgija prošla kroz ušicu u međuprostor, kao što je međuprostor između dvije ušice viljuške ili slobodan prostor ispod prepusta, ureznik ili glodalo za navoje smije se spustiti u taj međuprostor. Provjera očitava materijal koji su ranije operacije stvarno ostavile iznad rupe, a ne samo gornju površinu. Pripremak koji nijedna burgija nije otvorila i dalje se odbija.

### Simulacija kao provjera

Prije postprocesiranja prođite korak po korak kroz **Simulate** redoslijedom programa, a pomoću **Deviate** pogledajte gdje je ostao materijal ili gdje je program zarezao u dio. Pogrešan redoslijed često se najprije tu pokaže: alat koji reže u prazno, završni prolaz koji nailazi na debelo rame, burgija koja ulazi u neobrađeni materijal.

## Urađeni primjer

Mala ravna ploča, 80 x 50 x 20 mm, s džepom, četiri prolazne rupe i skošenom vanjskom ivicom. Prvi nacrt, redoslijedom kojim su operacije napravljene:

| # | Operacija | Alat |
|---|---|---|
| 1 | Skošenje vanjske ivice | Glodalo za obaranje ivica od 90 stepeni |
| 2 | Džep (završna obrada, puna dubina) | 6 mm vretenasto glodalo |
| 3 | Bušenje četiri rupe | 8 mm burgija |
| 4 | Čeona obrada gornje strane | 50 mm glodalo za čeono glodanje |
| 5 | Džep (gruba obrada) | 12 mm vretenasto glodalo |

Nakon promjene redoslijeda pomoću preglednika (ili `reorder_operation`):

| # | Operacija | Alat |
|---|---|---|
| 1 | Čeona obrada gornje strane | 50 mm glodalo za čeono glodanje |
| 2 | Džep (gruba obrada) | 12 mm vretenasto glodalo |
| 3 | Džep (završna obrada) | 6 mm vretenasto glodalo |
| 4 | Bušenje četiri rupe | 8 mm burgija |
| 5 | Skošenje vanjske ivice | Glodalo za obaranje ivica od 90 stepeni |

Zašto je drugi redoslijed bolji:

- Čeono glodanje prelazi na početak, tako da se svaka kasnija dubina mjeri od obrađene gornje površine dobivene rezom.
- Džep je podijeljen na grubu obradu, a zatim završnu obradu. Veliki rezni alat skida glavninu materijala, a mali samo čisti i radi završnu obradu, umjesto da mali rezni alat radi sve.
- Rupe dolaze nakon džepa, tako da burgiju ne prekida stijenka džepa iz grube obrade, a njena korisna dužina alata provjerava se prema površini koja sada postoji.
- Skošenje ide posljednje, nakon što su završeni gornje lice i ivice džepa koje ono obara, tako da nijedan kasniji prolaz ne ostavlja srh na njemu.
- Veliki alati rade prvi, a osjetljiva završna obrada dolazi na kraju.

Da biste od prve liste došli do druge, premjestite "Čeona obrada gornje strane" i džep za grubu obradu na vrh, zatim džep za završnu obradu i bušenje, a "Skošenje vanjske ivice" na kraj. Zatim simulirajte i provjerite rezultat prije postprocesiranja.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
